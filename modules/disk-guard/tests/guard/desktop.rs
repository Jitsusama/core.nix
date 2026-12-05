use disk_guard::desktop::{Buses, Notifier, patient, saver};
use disk_guard::notices::{Change, Notice, Urgency};
use disk_guard::serve::Desk;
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
    let (ours, theirs) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || {
        let builder = Builder::async_io_unix_stream(theirs)
            .server(zbus::Guid::generate())
            .unwrap()
            .p2p();
        serve(builder).build().unwrap()
    });
    let client = patient(Builder::async_io_unix_stream(ours).p2p()).unwrap();
    let server = server.join().unwrap();
    // The peer lives as long as the test, answering on its own threads.
    std::mem::forget(server);
    client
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
}

#[zbus::interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    #[expect(
        clippy::too_many_arguments,
        reason = "the specification's Notify takes eight arguments"
    )]
    fn notify(
        &self,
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
        let mut heard = self.heard.lock().unwrap();
        heard.push(Heard::Notify {
            replaces: replaces_id,
            summary: summary.to_owned(),
            body: body.to_owned(),
            urgency: hints
                .into_iter()
                .find(|(name, _)| name == "urgency")
                .and_then(|(_, value)| u8::try_from(&value).ok()),
        });
        if replaces_id == 0 {
            40 + u32::try_from(heard.len()).unwrap()
        } else {
            replaces_id
        }
    }

    fn close_notification(&self, id: u32) {
        self.heard.lock().unwrap().push(Heard::Close(id));
    }
}

/// A connection to a notification server, with what it heard.
fn notifications() -> (Connection, Arc<Mutex<Vec<Heard>>>) {
    let server = Notifications::default();
    let heard = server.heard.clone();
    let connection = peer(move |builder| {
        builder
            .serve_at("/org/freedesktop/Notifications", server)
            .unwrap()
    });
    (connection, heard)
}

fn show(summary: &str, urgency: Urgency) -> Change {
    Change::Show(Notice {
        summary: summary.to_owned(),
        body: "body".to_owned(),
        urgency,
    })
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
