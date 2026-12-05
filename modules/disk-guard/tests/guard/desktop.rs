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

/// A dial as a bus that takes the socket but answers nothing until the
/// test drops the other end of `held`, or for 30 s, far past the guard's
/// patience, and then answers `then`; with a count of its dials. Dialled
/// again, it refuses.
fn held(held: mpsc::Receiver<()>, then: zbus::Result<Connection>) -> (Dial, Arc<AtomicU32>) {
    let dials = Arc::new(AtomicU32::new(0));
    let counted = Arc::clone(&dials);
    let waiting = Mutex::new(Some((held, then)));
    let dial: Dial = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
        let Some((held, then)) = waiting.lock().unwrap().take() else {
            return Err(zbus::Error::Failure("dialled again".to_owned()));
        };
        let _ = held.recv_timeout(Duration::from_secs(30));
        then
    });
    (dial, dials)
}

#[test]
fn a_bus_that_never_answers_its_dial_holds_neither_the_notice_nor_the_profile() {
    // Each dial is waited on its patience at most, so the guard gives up
    // before the hold ends: one that waited it out would read the power
    // saver it then answers, or be told it was released. A dial still
    // under way is waited on again rather than dialled afresh.
    let (session_hold, session_holds) = mpsc::channel();
    let (system_hold, system_holds) = mpsc::channel();
    let released = Err(zbus::Error::Failure("released".to_owned()));
    let (session, told_by) = held(session_holds, released);
    let (system, read_by) = held(system_holds, Ok(upower("power-saver")));
    let mut desk = Buses::by(true, system, session);
    let saving = desk.saving();
    assert!(!saving, "the profile read past a dial's patience");
    for _ in 0..2 {
        let told = desk.tell(&show("filling", Urgency::Normal));
        let why = told.expect_err("told over a bus that never answered its dial");
        assert!(why.contains("its patience"), "not its patience: {why}");
    }
    let dials = told_by.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "the session bus dialled while one was under way");
    let dials = read_by.load(Ordering::SeqCst);
    assert_eq!(dials, 1, "the system bus dialled again");
    drop((session_hold, system_hold));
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

fn show(summary: &str, urgency: Urgency) -> Change {
    Change::Show(Notice {
        summary: summary.to_owned(),
        body: "body".to_owned(),
        urgency,
    })
}

#[test]
fn one_notice_is_replaced_in_place_and_withdrawn() {
    let server = Notifications::default();
    let heard = server.heard.clone();
    let mut notifier = Notifier::new(peer(move |builder| {
        builder
            .serve_at("/org/freedesktop/Notifications", server)
            .unwrap()
    }));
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
