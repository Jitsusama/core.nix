use disk_guard::daemon::Senses;
use disk_guard::desktop::{Buses, Notifier, patient, saver};
use disk_guard::moments::Power;
use disk_guard::notices::{Change, Notice, Urgency};
use disk_guard::serve::{Desk, steps};
use std::collections::HashMap;
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use zbus::blocking::Connection;
use zbus::blocking::connection::Builder;
use zbus::zvariant::OwnedValue;

/// A connection to a peer serving `serve`'s objects, kept alive with it.
fn peer(serve: impl FnOnce(Builder<'static>) -> Builder<'static> + Send + 'static) -> Connection {
    let (client, server) = served(serve);
    // The peer lives as long as the test, answering on its own threads.
    std::mem::forget(server);
    client
}

/// A connection to a peer serving `serve`'s objects, and the peer's own
/// end of it.
fn served(
    serve: impl FnOnce(Builder<'static>) -> Builder<'static> + Send + 'static,
) -> (Connection, Connection) {
    let (ours, theirs) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let builder = Builder::async_io_unix_stream(theirs)
            .server(zbus::Guid::generate())
            .unwrap()
            .p2p();
        serve(builder).build().unwrap()
    });
    let client = patient(Builder::async_io_unix_stream(ours).p2p()).unwrap();
    (client, server.join().unwrap())
}

struct Profiles(&'static str);

#[zbus::interface(name = "org.freedesktop.UPower.PowerProfiles")]
impl Profiles {
    #[zbus(property)]
    fn active_profile(&self) -> String {
        self.0.to_owned()
    }
}

struct OldProfiles(&'static str);

#[zbus::interface(name = "net.hadess.PowerProfiles")]
impl OldProfiles {
    #[zbus(property)]
    fn active_profile(&self) -> String {
        self.0.to_owned()
    }
}

fn upower(profile: &'static str) -> Connection {
    peer(move |builder| {
        builder
            .serve_at("/org/freedesktop/UPower/PowerProfiles", Profiles(profile))
            .unwrap()
    })
}

#[test]
fn saving_power_is_read_from_the_power_profile() {
    assert!(saver(&upower("power-saver")), "power-saver saves nothing");
    assert!(!saver(&upower("balanced")), "balanced saves power");
    let old = peer(|builder| {
        builder
            .serve_at("/net/hadess/PowerProfiles", OldProfiles("power-saver"))
            .unwrap()
    });
    assert!(saver(&old), "the older name is asked too");
}

#[test]
fn a_desktop_that_never_answers_is_given_up_on() {
    // Serving nothing, this peer never replies, as a wedged service wouldn't.
    let silent = peer(|builder| builder);
    let started = test_pace::Timed::start();
    assert!(!saver(&silent), "no answer saves nothing");
    let mut notifier = Notifier::new(silent);
    let told = notifier.tell(&show("filling", Urgency::Normal));
    told.expect_err("a desktop that never answers was told");
    assert!(
        started.within(std::time::Duration::from_secs(10)),
        "{}",
        started.said(std::time::Duration::from_secs(10))
    );
}

/// How a test's desktop dials a bus.
type Dial = Box<dyn Fn() -> zbus::Result<Connection> + Send + Sync>;

/// How long a held dial holds at most, far past the guard's patience, so
/// a test held for want of its release still ends.
const HELD_AT_MOST: Duration = Duration::from_secs(30);

/// How long a call over a held dial may take: one patience, with room.
const HELD_CALL: Duration = Duration::from_secs(3);

/// Calls `call` over a held dial, holding it to `HELD_CALL`, short of the
/// hold, which a call that waited it out would reach.
fn held_call<T>(call: impl FnOnce() -> T) -> T {
    let timed = test_pace::Timed::start().short_of(HELD_AT_MOST);
    let answer = call();
    assert!(
        timed.within(HELD_CALL),
        "a dial waited past its patience: {}",
        timed.said(HELD_CALL)
    );
    answer
}

/// A dial as a bus that takes the socket but answers nothing until the
/// test drops the other end of `held`, or for `HELD_AT_MOST`, and then
/// answers `then`; with a count of its dials. Dialled again, it refuses.
fn held(held: mpsc::Receiver<()>, then: zbus::Result<Connection>) -> (Dial, Arc<AtomicU32>) {
    let dials = Arc::new(AtomicU32::new(0));
    let counted = Arc::clone(&dials);
    let waiting = Mutex::new(Some((held, then)));
    let dial: Dial = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        let Some((held, then)) = waiting.lock().unwrap().take() else {
            return Err(zbus::Error::Failure("dialled again".to_owned()));
        };
        let _ = held.recv_timeout(HELD_AT_MOST);
        then
    });
    (dial, dials)
}

/// A dial answering each of `answers` in turn, and refusing once they're
/// spent; with a count of its dials.
fn answering(answers: Vec<zbus::Result<Connection>>) -> (Dial, Arc<AtomicU32>) {
    let dials = Arc::new(AtomicU32::new(0));
    let counted = Arc::clone(&dials);
    let answers = Mutex::new(answers.into_iter());
    let dial: Dial = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        let next = answers.lock().unwrap().next();
        next.unwrap_or_else(|| Err(zbus::Error::Failure("dialled again".to_owned())))
    });
    (dial, dials)
}

#[test]
fn a_bus_that_never_answers_its_dial_holds_neither_the_notice_nor_the_profile() {
    // Each dial is waited on its patience at most, so the guard gives up
    // before the hold ends: one that waited it out would read the power
    // saver it then answers, or be told it was released. A dial still
    // under way is waited on again rather than dialled afresh, the
    // profile's too, read again at once since it's trusted no time.
    let (session_hold, session_holds) = mpsc::channel();
    let (system_hold, system_holds) = mpsc::channel();
    let released = Err(zbus::Error::Failure("released".to_owned()));
    let (session, told_by) = held(session_holds, released);
    let (system, read_by) = held(system_holds, Ok(upower("power-saver")));
    let mut desk = Buses::by(true, system, session).trusting(Duration::ZERO);
    for _ in 0..2 {
        let saving = held_call(|| desk.saving());
        assert!(!saving, "the profile read past a dial's patience");
        let told = held_call(|| desk.tell(&show("filling", Urgency::Normal)));
        let why = told.expect_err("told over a bus that never answered its dial");
        assert!(why.contains("its patience"), "not its patience: {why}");
    }
    let dials = told_by.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "the session bus dialled while one was under way");
    let dials = read_by.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "the system bus dialled while one was under way");
    drop((session_hold, system_hold));
}

#[test]
fn a_held_bus_holds_only_what_it_carries() {
    // Each bus is dialled by its own dial: a session bus that never
    // answers leaves the profile read, and a system bus that never
    // answers leaves the notice told.
    let (session_hold, session_holds) = mpsc::channel();
    let released = Err(zbus::Error::Failure("released".to_owned()));
    let (session, _) = held(session_holds, released);
    let (system, _) = answering(vec![Ok(upower("power-saver"))]);
    let mut desk = Buses::by(true, system, session);
    let saving = desk.saving();
    assert!(saving, "the profile not read beside a held session bus");
    let told = held_call(|| desk.tell(&show("filling", Urgency::Normal)));
    let why = told.expect_err("told over a session bus that never answered its dial");
    let held_bus = "the session bus didn't connect within its patience";
    assert!(why.starts_with(held_bus), "not the session bus held: {why}");
    drop(session_hold);
    let (system_hold, system_holds) = mpsc::channel();
    let (system, _) = held(system_holds, Ok(upower("power-saver")));
    let (connection, heard) = notifications();
    let (session, _) = answering(vec![Ok(connection)]);
    let mut desk = Buses::by(true, system, session);
    let saving = held_call(|| desk.saving());
    assert!(!saving, "the profile read past a dial's patience");
    let told = desk.tell(&show("filling", Urgency::Normal));
    told.expect("the notice not told beside a held system bus");
    let notices = heard.lock().unwrap().len();
    assert_eq!(notices, 1, "the notice told not heard once");
    drop(system_hold);
}

#[test]
fn a_system_bus_that_stops_answering_is_dialled_afresh() {
    // A connection whose bus restarted answers no call, and kept, the
    // profile would read unsaved for good. A bus's word that no daemon
    // has the name is a reply, and its connection is kept.
    let silent = peer(|builder| builder);
    let (system, dialled) = answering(vec![Ok(silent), Ok(upower("power-saver"))]);
    let (session, _) = answering(vec![]);
    let mut desk = Buses::by(false, system, session).trusting(Duration::ZERO);
    assert!(!desk.saving(), "a bus that never answered read as saving");
    let saving = desk.saving();
    assert!(saving, "a bus that stopped answering not dialled afresh");
    assert!(desk.saving(), "a bus that answered not kept");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 2, "not dialled afresh once");
    let (connection, _) = notifications();
    let (system, dialled) = answering(vec![Ok(connection)]);
    let (session, _) = answering(vec![]);
    let mut desk = Buses::by(false, system, session).trusting(Duration::ZERO);
    for _ in 0..2 {
        let saving = desk.saving();
        assert!(!saving, "a bus with no profile daemon read as saving");
    }
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a bus that said no daemon dialled afresh");
}

#[test]
fn a_mute_system_bus_is_dialled_afresh_only_once_its_read_is_stale() {
    // A read that got no reply is trusted as long as any, so a bus gone
    // mute is dialled again once a trusted while, never every step.
    let silent = peer(|builder| builder);
    let (system, dialled) = answering(vec![Ok(silent), Ok(upower("power-saver"))]);
    let (session, _) = answering(vec![]);
    let mut desk = Buses::by(false, system, session);
    assert!(!desk.saving(), "a bus that never answered read as saving");
    let saving = desk.saving();
    assert!(!saving, "a read with no reply not trusted its while");
    let dials = dialled.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "a mute bus dialled afresh within its trust");
}

#[derive(Clone, Debug, PartialEq)]
enum Heard {
    Notify {
        replaces: u32,
        summary: String,
        body: String,
        urgency: Option<u8>,
    },
    Close(u32),
}

#[derive(Clone, Default)]
struct Notifications {
    heard: Arc<Mutex<Vec<Heard>>>,
    /// Why to say a notice replaced closed, before answering for the
    /// one that replaces it; nothing is said while it is zero.
    replaced: Arc<AtomicU32>,
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    #[expect(
        clippy::too_many_arguments,
        reason = "the specification's Notify takes eight arguments"
    )]
    async fn notify(
        &self,
        #[zbus(connection)] connection: &zbus::Connection,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
    ) -> u32 {
        // What the guard's notices never vary in is heard and let go.
        let _ = (app_name, app_icon, actions, expire_timeout);
        let heard = Heard::Notify {
            replaces: replaces_id,
            summary: summary.to_owned(),
            body: body.to_owned(),
            urgency: hints
                .into_iter()
                .find(|(name, _)| name == "urgency")
                .and_then(|(_, value)| u8::try_from(&value).ok()),
        };
        let why = self.replaced.load(Ordering::SeqCst);
        if why != 0 {
            let closed = (replaces_id, why);
            let said = connection.emit_signal(None::<&str>, AT, NOTIFICATIONS, CLOSED, &closed);
            said.await.unwrap();
        }
        let mut all = self.heard.lock().unwrap();
        all.push(heard);
        if replaces_id == 0 {
            40 + u32::try_from(all.len()).unwrap()
        } else {
            replaces_id
        }
    }

    fn close_notification(&self, id: u32) {
        self.heard.lock().unwrap().push(Heard::Close(id));
    }
}

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
const AT: &str = "/org/freedesktop/Notifications";
const CLOSED: &str = "NotificationClosed";

/// A connection to a notification server, with what it heard.
fn notifications() -> (Connection, Arc<Mutex<Vec<Heard>>>) {
    let (connection, heard, server) = closing();
    // The server lives as long as the test, answering on its own threads.
    std::mem::forget(server);
    (connection, heard)
}

/// A connection to a notification server, with what it heard and its
/// own end, which says a notice closed.
fn closing() -> (Connection, Arc<Mutex<Vec<Heard>>>, Connection) {
    let serving = Notifications::default();
    let heard = serving.heard.clone();
    let (connection, server) = served(move |builder| builder.serve_at(AT, serving).unwrap());
    (connection, heard, server)
}

/// Why a server says a notice closed: it lapsed, or its person put it
/// away.
const LAPSED: u32 = 1;
const PUT_AWAY: u32 = 2;

/// Has `server` say each of the notices `ids` closed for `why`, and
/// pings it over `client`, as any D-Bus peer may be: answered after
/// them, it returns once the client's end has read them all, so a case
/// waits on no clock. Its end reads no further than it queues, so a
/// ping past that goes unanswered.
fn closed(server: &Connection, client: &Connection, ids: impl IntoIterator<Item = u32>, why: u32) {
    said_closed(server, ids, why);
    client
        .call_method(
            Some(NOTIFICATIONS),
            AT,
            Some("org.freedesktop.DBus.Peer"),
            "Ping",
            &(),
        )
        .expect("the server's answer not read behind the closes it said");
}

/// Has `server` say each of the notices `ids` closed for `why`.
fn said_closed(server: &Connection, ids: impl IntoIterator<Item = u32>, why: u32) {
    for id in ids {
        let closed = (id, why);
        let said = server.emit_signal(None::<&str>, AT, NOTIFICATIONS, CLOSED, &closed);
        said.unwrap();
    }
}

fn show(summary: &str, urgency: Urgency) -> Change {
    about(summary, "body", urgency)
}

/// A notice about `matter`, said with a pass's `figures`.
fn about(matter: &str, figures: &str, urgency: Urgency) -> Change {
    asking(matter, matter, figures, urgency)
}

/// A notice about `matter` under `summary`, said with a pass's
/// `figures`.
fn asking(summary: &str, matter: &str, figures: &str, urgency: Urgency) -> Change {
    Change::Show(Notice {
        summary: summary.to_owned(),
        body: figures.to_owned(),
        urgency,
        matter: matter.to_owned(),
    })
}

/// A notice as the server heard it, shown in the place of `replaces`.
fn notified(replaces: u32, summary: &str, body: &str, urgency: u8) -> Heard {
    Heard::Notify {
        replaces,
        summary: summary.to_owned(),
        body: body.to_owned(),
        urgency: Some(urgency),
    }
}

#[test]
fn one_notice_is_replaced_in_place_and_withdrawn() {
    let (connection, heard) = notifications();
    let mut notifier = Notifier::new(connection);
    notifier.tell(&Change::Withdraw).unwrap();
    notifier.tell(&show("filling", Urgency::Normal)).unwrap();
    notifier.tell(&show("critical", Urgency::Critical)).unwrap();
    notifier.tell(&Change::Withdraw).unwrap();
    notifier.tell(&Change::Withdraw).unwrap();
    notifier.tell(&show("again", Urgency::Normal)).unwrap();
    let notify = |replaces, summary: &str, urgency| Heard::Notify {
        replaces,
        summary: summary.to_owned(),
        body: "body".to_owned(),
        urgency: Some(urgency),
    };
    assert_eq!(
        *heard.lock().unwrap(),
        [
            notify(0, "filling", 1),
            notify(41, "critical", 2),
            Heard::Close(41),
            notify(0, "again", 1),
        ]
    );
}

// On a disk left critically full the notice came back at each finished
// pass, a minute after its person put it away, with nothing changed but
// the pass's figures: the guard sent the next under the id of the one
// put away, which a server shows anew. What is put away stays away
// until the guard has something else to tell, or more urgently, and
// through other notices shown since: a disk that goes between two
// states brought each back at every turn. It goes by what a notice is
// about and not by its summary, which a pass that starts asking for
// help shares with one that rested.
#[test]
fn a_notice_put_away_is_shown_again_only_once_it_tells_something_else() {
    let (connection, heard, server) = closing();
    let mut notifier = Notifier::new(connection.clone());
    let (full, failing) = ("still critically full: nothing", "Clearing is failing");
    let mut tell = |matter: &str, figures: &str, urgency| {
        notifier.tell(&about(matter, figures, urgency)).unwrap();
    };
    tell(full, "1 GiB free", Urgency::Critical);
    closed(&server, &connection, [41], PUT_AWAY);
    tell(full, "2 GiB free", Urgency::Critical);
    tell(failing, "none cleared", Urgency::Normal);
    tell(full, "3 GiB free", Urgency::Critical);
    closed(&server, &connection, [42], PUT_AWAY);
    tell(failing, "still none", Urgency::Normal);
    tell(failing, "critical now", Urgency::Critical);
    tell(failing, "and again", Urgency::Critical);
    let asks = asking(
        full,
        "still critically full: delete",
        "delete something",
        Urgency::Critical,
    );
    notifier.tell(&asks).unwrap();
    assert_eq!(
        *heard.lock().unwrap(),
        [
            notified(0, full, "1 GiB free", 2),
            notified(0, failing, "none cleared", 1),
            notified(0, failing, "critical now", 2),
            notified(43, failing, "and again", 2),
            notified(43, full, "delete something", 2),
        ],
        "a notice put away came back for a pass's figures or after another was shown, or \
         one about something else, more urgent or never put away was kept back or shown \
         in a closed one's place"
    );
}

// A server answers a notice replaced with the id it had. So a close it
// said before that answer is of the one replaced, which its person put
// away as the guard replaced it, and no word on the one showing now:
// taken for it, what shows was held as put away, kept from every pass
// after and left on the desktop at a withdrawal.
#[test]
fn a_close_said_before_a_replacing_s_answer_is_no_word_on_what_replaced_it() {
    let serving = Notifications::default();
    let (heard, replaced) = (serving.heard.clone(), serving.replaced.clone());
    let (connection, _server) = served(move |builder| builder.serve_at(AT, serving).unwrap());
    let mut notifier = Notifier::new(connection);
    let mut tell = |figures: &str| {
        let told = about("nearly full", figures, Urgency::Normal);
        notifier.tell(&told).unwrap();
    };
    tell("3 GiB free");
    replaced.store(PUT_AWAY, Ordering::SeqCst);
    tell("2 GiB free");
    replaced.store(0, Ordering::SeqCst);
    tell("1 GiB free");
    notifier.tell(&Change::Withdraw).unwrap();
    assert_eq!(
        *heard.lock().unwrap(),
        [
            notified(0, "nearly full", "3 GiB free", 1),
            notified(41, "nearly full", "2 GiB free", 1),
            notified(41, "nearly full", "1 GiB free", 1),
            Heard::Close(41),
        ],
        "a close said before the answer to a replacing was taken for what replaced it"
    );
}

// Only its person's putting it away keeps a notice back, and only the
// guard's own: one that lapsed is shown again, as a notice anew since
// the one it would replace is gone, and another program's closing
// leaves the guard's replaced in place.
#[test]
fn a_notice_that_lapsed_is_shown_anew_and_anothers_closing_changes_nothing() {
    let (connection, heard, server) = closing();
    let mut notifier = Notifier::new(connection.clone());
    let mut tell = |figures: &str| {
        let told = about("nearly full", figures, Urgency::Normal);
        notifier.tell(&told).unwrap();
    };
    tell("3 GiB free");
    closed(&server, &connection, [7], PUT_AWAY);
    tell("2 GiB free");
    closed(&server, &connection, [41], LAPSED);
    tell("1 GiB free");
    assert_eq!(
        *heard.lock().unwrap(),
        [
            notified(0, "nearly full", "3 GiB free", 1),
            notified(41, "nearly full", "2 GiB free", 1),
            notified(0, "nearly full", "1 GiB free", 1),
        ],
        "another program's notice closing kept the guard's back, or one that lapsed \
         was kept back or sent in its own place"
    );
}

// A notice withdrawn is over: the server isn't asked to close one its
// person put away already, which it would refuse, and the same notice
// is shown the next time there is cause.
#[test]
fn a_notice_put_away_is_asked_closed_by_no_withdrawal_and_shown_at_the_next_cause() {
    let (connection, heard, server) = closing();
    let mut notifier = Notifier::new(connection.clone());
    let full = about("critically full", "1 GiB free", Urgency::Critical);
    notifier.tell(&full).unwrap();
    closed(&server, &connection, [41], PUT_AWAY);
    notifier.tell(&Change::Withdraw).unwrap();
    notifier.tell(&full).unwrap();
    let shown = notified(0, "critically full", "1 GiB free", 2);
    assert_eq!(
        *heard.lock().unwrap(),
        [shown.clone(), shown],
        "a notice put away was asked closed, or kept back after it was withdrawn"
    );
}

// Every notice closed on the desktop is said to the guard, any
// program's, and its connection reads nothing more once more of them
// wait unread than it queues, an answer to the guard included. So a
// telling takes them in while it waits for its answer: a burst of them
// between two looks failed the telling, and the guard dialled afresh
// and showed a second notice beside one it could no longer replace.
// The burst is more than twice what the connection queues and no
// more than a socket holds unread: nobody reads the guard's end past
// its queue until the telling, so a longer one would wait on it here.
#[test]
fn a_burst_of_closes_past_what_a_connection_queues_fails_no_telling() {
    let (connection, heard, server) = closing();
    let mut notifier = Notifier::new(connection);
    notifier.tell(&show("first", Urgency::Normal)).unwrap();
    said_closed(&server, 1000..1160, PUT_AWAY);
    notifier.tell(&show("second", Urgency::Normal)).unwrap();
    assert_eq!(
        *heard.lock().unwrap(),
        [
            notified(0, "first", "body", 1),
            notified(41, "second", "body", 1)
        ],
        "the guard's notice wasn't replaced in place after other programs' closed"
    );
}

// Between two tellings, which may be days apart, each step takes in
// what was said closed, so none of it waits unread on the bus: four
// batches under what the connection queues, `UNREAD` in desktop.rs,
// pass it together, and a question behind them is answered only where
// each was taken in.
#[test]
fn closes_said_between_two_tellings_are_taken_in_where_each_step_heeds() {
    let (connection, heard, server) = closing();
    let (session, _) = answering(vec![Ok(connection.clone())]);
    let (system, _) = answering(Vec::new());
    let mut desk = Buses::by(true, system, session);
    desk.tell(&show("first", Urgency::Normal)).unwrap();
    for batch in 0..4 {
        let others = (0..60).map(|other| 1000 + batch * 60 + other);
        closed(&server, &connection, others, PUT_AWAY);
        desk.heed();
    }
    desk.tell(&show("second", Urgency::Normal)).unwrap();
    assert_eq!(
        *heard.lock().unwrap(),
        [
            notified(0, "first", "body", 1),
            notified(41, "second", "body", 1)
        ],
        "the guard's notice wasn't replaced in place after other programs' closed"
    );
}

/// A desk that counts how often it is had take in what the desktop
/// said.
#[derive(Default)]
struct Heeding(usize);

impl Desk for Heeding {
    fn saving(&mut self) -> bool {
        false
    }

    fn tell(&mut self, _: &Change) -> Result<(), String> {
        Ok(())
    }

    fn heed(&mut self) -> Vec<String> {
        self.0 += 1;
        // Its person puts a notice away before the second step alone.
        let put_away = (self.0 == 2).then(|| "Disk nearly full".to_owned());
        put_away.into_iter().collect()
    }

    fn power(&mut self) -> Result<Power, String> {
        Ok(crate::daemon::CALM.power)
    }

    fn senses(&mut self, power: Power) -> Senses {
        Senses {
            power,
            ..crate::daemon::CALM
        }
    }
}

#[test]
fn the_loop_has_its_desk_take_in_what_the_desktop_said_at_each_step() {
    let home = crate::daemon::Home::new();
    let mut guard = home.guard(home.config("0%", "0%"));
    let (mut desk, mut left) = (Heeding::default(), 3);
    let stop = |_: Duration| {
        left -= 1;
        left == 0
    };
    let mut journal = Vec::<u8>::new();
    steps(&mut guard, Duration::ZERO, stop, &mut desk, &mut journal);
    assert_eq!(
        desk.0, 3,
        "the desk didn't take in the desktop's word once a step"
    );
    let journal = String::from_utf8(journal).unwrap();
    let said: Vec<&str> = journal
        .lines()
        .filter(|line| line.contains("put away"))
        .collect();
    assert_eq!(
        said,
        [
            "disk-guard: the notice \"Disk nearly full\" was put away on the desktop: it isn't \
          shown again until there is something else to tell"
        ],
        "the journal didn't say once that a notice was put away"
    );
}

// A notice that stops coming reads as a guard that stopped telling, so
// the journal is given each one its person put away, once and by its
// summary: not one that lapsed, which is shown anew, nor one already
// said.
#[test]
fn a_notice_put_away_is_answered_once_by_its_summary_and_one_that_lapsed_never() {
    let (connection, _, server) = closing();
    let mut notifier = Notifier::new(connection.clone());
    let nearly = asking(
        "Disk nearly full",
        "nearly full",
        "3 GiB free",
        Urgency::Normal,
    );
    notifier.tell(&nearly).unwrap();
    closed(&server, &connection, [41], LAPSED);
    assert_eq!(
        notifier.heed(),
        [""; 0],
        "a notice that lapsed was answered as put away"
    );
    notifier.tell(&nearly).unwrap();
    closed(&server, &connection, [42], PUT_AWAY);
    let critical = show("Disk critically full", Urgency::Critical);
    notifier.tell(&critical).unwrap();
    assert_eq!(
        notifier.heed(),
        ["Disk nearly full"],
        "a notice put away, heard as the next was told, wasn't answered by its summary"
    );
    assert_eq!(
        notifier.heed(),
        [""; 0],
        "a notice put away was answered again"
    );
}
