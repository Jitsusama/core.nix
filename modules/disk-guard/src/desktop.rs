//! The desktop, over D-Bus: whether the person has asked to save power,
//! and the one notice the user daemon keeps them told with.

use crate::dial::Dialler;
use crate::notices::{Change, Urgency};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};
use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, MessageIterator};
use zbus::export::futures_core::Stream as _;
use zbus::message::Sequence;
use zbus::zvariant::{DynamicType, OwnedValue, Value};
use zbus::{Message, MessageStream};

/// How long any call waits for its answer. D-Bus calls otherwise wait for
/// ever, and a wedged desktop service would stop the daemon's loop, the
/// passes of a nearly full disk with it.
pub(crate) const PATIENCE: Duration = Duration::from_secs(2);

/// Connects as `builder` says, every call giving up after `PATIENCE`.
/// Every connection the guard makes goes through here. It bounds calls
/// alone, not the dial, which dial.rs's `Dialler` bounds.
pub fn patient(builder: Builder<'_>) -> zbus::Result<Connection> {
    builder.method_timeout(PATIENCE).build()
}

/// power-profiles-daemon's names for itself: the present one, then the
/// one it had before joining UPower, which older systems still use.
const PROFILES: [(&str, &str, &str); 2] = [
    (
        "org.freedesktop.UPower.PowerProfiles",
        "/org/freedesktop/UPower/PowerProfiles",
        "org.freedesktop.UPower.PowerProfiles",
    ),
    (
        "net.hadess.PowerProfiles",
        "/net/hadess/PowerProfiles",
        "net.hadess.PowerProfiles",
    ),
];

/// Whether power-profiles-daemon's profile is power-saver. The firmware's
/// own platform profile isn't read, since it can disagree with what the
/// person chose. No daemon to ask means no choice made, so nothing saved.
pub fn saver(system: &Connection) -> bool {
    profile(system) == Some(true)
}

/// Whether the profile is power-saver, as `saver` reads it, or nothing
/// when no call was answered by a reply on the bus, as on a connection
/// whose bus restarted or stopped answering, which is then dialled
/// afresh. A bus's word that no daemon has the name is a reply.
#[must_use]
pub fn profile(system: &Connection) -> Option<bool> {
    let mut replied = false;
    let read = PROFILES.iter().find_map(|&(name, path, interface)| {
        let reply = system.call_method(
            Some(name),
            path,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(interface, "ActiveProfile"),
        );
        replied |= matches!(&reply, Ok(_) | Err(zbus::Error::MethodError(..)));
        let reply = reply.ok()?;
        let value: OwnedValue = reply.body().deserialize().ok()?;
        String::try_from(value).ok()
    });
    if replied {
        Some(read.as_deref() == Some("power-saver"))
    } else {
        None
    }
}

/// How long a read power profile is trusted, since it changes only when
/// the person changes it and each step would otherwise ask.
const PROFILE_FRESH: Duration = Duration::from_secs(30);

/// The desktop over the real buses: the profile from the system bus, the
/// notice on the session bus when the config asks for notices, each
/// dialled by its own dialler. A bus that can't be reached, stops
/// answering the profile's reads or fails the notice is connected afresh
/// when next needed.
pub struct Buses {
    system: Option<Connection>,
    system_dial: Dialler,
    profile: Option<(Instant, bool)>,
    fresh: Duration,
    notify: bool,
    notifier: Option<Notifier>,
    session_dial: Dialler,
}

/// What the desktop is to its daemon, telling only when `notify`.
pub fn desk(notify: bool) -> Buses {
    Buses::new(notify)
}

impl Buses {
    pub fn new(notify: bool) -> Buses {
        Buses::by(notify, crate::dial::system_bus, crate::dial::session_bus)
    }

    /// The desktop over the buses `system` and `session` dial, as a
    /// test's own, telling only when `notify`.
    #[must_use]
    pub fn by(
        notify: bool,
        system: impl Fn() -> zbus::Result<Connection> + Send + Sync + 'static,
        session: impl Fn() -> zbus::Result<Connection> + Send + Sync + 'static,
    ) -> Buses {
        Buses {
            system: None,
            system_dial: Dialler::new("the system bus", system),
            profile: None,
            fresh: PROFILE_FRESH,
            notify,
            notifier: None,
            session_dial: Dialler::new("the session bus", session),
        }
    }

    /// The same desktop trusting a read profile for `fresh`, as a test's,
    /// so it can read again without waiting out the real half minute.
    #[must_use]
    pub fn trusting(self, fresh: Duration) -> Buses {
        Buses { fresh, ..self }
    }
}

impl crate::serve::Desk for Buses {
    fn heed(&mut self) -> Vec<String> {
        let notifier = self.notifier.as_mut();
        notifier.map(Notifier::heed).unwrap_or_default()
    }

    fn saving(&mut self) -> bool {
        if let Some((at, saving)) = self.profile
            && at.elapsed() < self.fresh
        {
            return saving;
        }
        if self.system.is_none() {
            self.system = self.system_dial.connect().ok();
        }
        let read = self.system.as_ref().and_then(profile);
        if read.is_none() {
            self.system = None;
        }
        let saving = read == Some(true);
        self.profile = Some((Instant::now(), saving));
        saving
    }

    fn tell(&mut self, change: &Change) -> Result<(), String> {
        if !self.notify {
            return Ok(());
        }
        if self.notifier.is_none() {
            self.notifier = Some(Notifier::new(self.session_dial.connect()?));
        }
        let told = self.notifier.as_mut().map(|notifier| notifier.tell(change));
        if let Some(Err(error)) = told {
            self.notifier = None;
            return Err(error.to_string());
        }
        Ok(())
    }
}

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";

/// The server's word that a notice closed, whoever's it was. A bus
/// hands on only what the name's owner says, so no other program's
/// word that the guard's notice was put away is heard there.
const CLOSED: &str = "type='signal',sender='org.freedesktop.Notifications',\
                      interface='org.freedesktop.Notifications',member='NotificationClosed'";

/// Why a server says a notice closed that its person put away.
const PUT_AWAY: u32 = 2;

/// What a notice told, a pass's figures aside.
type Told = (String, Urgency);

/// A notice the server said closed: its id, why, and where among all
/// the connection read.
type Closed = (u32, u32, Sequence);

/// The notice showing.
struct Shown {
    /// The id the server gave it.
    id: u32,
    told: Told,
    /// Its summary, by which the journal says it was put away.
    summary: String,
    /// Where the server's answer to its showing came among all the
    /// connection read. A server answers a notice replaced with the
    /// id it had, so a close read before that answer is of the one
    /// replaced, and no word on this.
    since: Sequence,
}

/// Wakes the thread that waits on the server's answer.
struct Waiting(std::thread::Thread);

impl Wake for Waiting {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Shows, replaces and withdraws one notice, so the person is never left
/// a pile of stale ones, and shows none again that they put away until
/// there is something else to tell: on a disk left critically full the
/// notice came back at each finished pass, a minute after it was put
/// away, with nothing changed but a pass's figures.
pub struct Notifier {
    connection: Connection,
    shown: Option<Shown>,
    /// The server's word of notices closed, listened for from the
    /// first telling it can be.
    closes: Option<MessageStream>,
    /// What the person put away since the last withdrawal: none of
    /// it is shown again, so a disk that goes between two states
    /// brings back neither notice once each was put away.
    put_away: Vec<Told>,
    /// The summary of each notice put away that the journal hasn't
    /// been given yet.
    unsaid: Vec<String>,
}

/// How many of the server's words of notices closed wait unread
/// before the connection reads nothing more.
const UNREAD: usize = 64;

/// What `heard` holds read of notices closed, added to `said`,
/// waiting for none: `context` is woken once it holds more.
fn taken(heard: Option<&mut MessageStream>, context: &mut Context<'_>, said: &mut Vec<Closed>) {
    let Some(heard) = heard else {
        return;
    };
    // A connection that failed says nothing more worth taking.
    while let Poll::Ready(Some(Ok(word))) = Pin::new(&mut *heard).poll_next(context) {
        if let Ok((id, why)) = word.body().deserialize::<(u32, u32)>() {
            said.push((id, why, word.recv_position()));
        }
    }
}

impl Notifier {
    pub fn new(connection: Connection) -> Notifier {
        Notifier {
            connection,
            shown: None,
            closes: None,
            put_away: Vec::new(),
            unsaid: Vec::new(),
        }
    }

    /// Takes in what the server said of notices closed, waiting for
    /// none. It is asked at each step and not only at a telling, so
    /// what every program's notices closing say doesn't wait unread
    /// on the bus between two tellings days apart. It answers the
    /// summary of each notice put away since it was last asked, a
    /// telling's own hearing included, for the journal to say once:
    /// a notice that stops coming otherwise reads as a guard that
    /// stopped telling.
    pub fn heed(&mut self) -> Vec<String> {
        self.hear();
        std::mem::take(&mut self.unsaid)
    }

    /// Takes in what the server said of notices closed, waiting for
    /// none.
    fn hear(&mut self) {
        let mut said = Vec::new();
        let mut context = Context::from_waker(Waker::noop());
        taken(self.closes.as_mut(), &mut context, &mut said);
        self.take(said);
    }

    /// Goes by what the server `said` closed: the guard's own notice,
    /// closed since it was shown, shows no longer, and one its person
    /// put away is kept as that.
    fn take(&mut self, said: Vec<Closed>) {
        for (id, why, at) in said {
            let ours = |shown: &Shown| shown.id == id && shown.since < at;
            if !self.shown.as_ref().is_some_and(ours) {
                continue;
            }
            let shown = self.shown.take();
            let news = |shown: &Shown| why == PUT_AWAY && !self.put_away.contains(&shown.told);
            if let Some(shown) = shown.filter(news) {
                self.put_away.push(shown.told);
                self.unsaid.push(shown.summary);
            }
        }
    }

    /// The server's answer to `method` asked with `body`, and what it
    /// said of notices closed while the answer was waited for. They
    /// are taken in all the while: every notice closed on the desktop
    /// is said to the guard, any program's, and the connection reads
    /// nothing more, this answer included, once more of them wait
    /// unread than it queues, so a burst of them failed the telling.
    fn asked<B>(&mut self, method: &str, body: &B) -> zbus::Result<(Message, Vec<Closed>)>
    where
        B: serde::Serialize + DynamicType,
    {
        let waker = Waker::from(Arc::new(Waiting(std::thread::current())));
        let mut context = Context::from_waker(&waker);
        let call = self.connection.inner().call_method(
            Some(NOTIFICATIONS),
            "/org/freedesktop/Notifications",
            Some(NOTIFICATIONS),
            method,
            body,
        );
        let mut call = std::pin::pin!(call);
        let mut said = Vec::new();
        loop {
            taken(self.closes.as_mut(), &mut context, &mut said);
            if let Poll::Ready(answer) = call.as_mut().poll(&mut context) {
                return answer.map(|answer| (answer, said));
            }
            std::thread::park();
        }
    }

    pub fn tell(&mut self, change: &Change) -> zbus::Result<()> {
        if self.closes.is_none() {
            // Telling is the duty and hearing a courtesy: a bus that
            // won't have the guard listen still shows its notice, as
            // before, and is asked again at the next telling.
            let closes = MessageIterator::for_match_rule(CLOSED, &self.connection, Some(UNREAD));
            self.closes = closes.ok().map(MessageIterator::into_inner);
        }
        self.hear();
        match change {
            Change::Show(notice) => {
                let told = (notice.matter.clone(), notice.urgency);
                if self.put_away.contains(&told) {
                    return Ok(());
                }
                let urgency: u8 = match notice.urgency {
                    Urgency::Normal => 1,
                    Urgency::Critical => 2,
                };
                let hints = HashMap::from([("urgency", Value::U8(urgency))]);
                let body = (
                    "Disk guard",
                    self.shown.as_ref().map_or(0, |shown| shown.id),
                    "drive-harddisk",
                    notice.summary.as_str(),
                    notice.body.as_str(),
                    Vec::<&str>::new(),
                    hints,
                    -1i32,
                );
                let (answer, said) = self.asked("Notify", &body)?;
                self.shown = Some(Shown {
                    id: answer.body().deserialize()?,
                    told,
                    summary: notice.summary.clone(),
                    since: answer.recv_position(),
                });
                self.take(said);
            }
            Change::Withdraw => {
                self.put_away.clear();
                if let Some(shown) = self.shown.take() {
                    self.asked("CloseNotification", &shown.id)?;
                }
            }
        }
        Ok(())
    }
}
