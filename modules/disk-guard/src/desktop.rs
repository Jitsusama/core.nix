//! The desktop, over D-Bus: whether the person has asked to save power,
//! and the one notice the user daemon keeps them told with.

use crate::dial::Dialler;
use crate::notices::{Change, Urgency};
use std::collections::HashMap;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};
use zbus::MessageStream;
use zbus::blocking::connection::Builder;
use zbus::blocking::{Connection, MessageIterator};
use zbus::export::futures_core::Stream as _;
use zbus::zvariant::{OwnedValue, Value};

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
    fn heed(&mut self) {
        if let Some(notifier) = &mut self.notifier {
            notifier.heed();
        }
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

/// The server's word that a notice closed, whoever's it was.
const CLOSED: &str =
    "type='signal',interface='org.freedesktop.Notifications',member='NotificationClosed'";

/// Why a server says a notice closed that its person put away.
const PUT_AWAY: u32 = 2;

/// What a notice told, a pass's figures aside.
type Told = (String, Urgency);

/// Shows, replaces and withdraws one notice, so the person is never left
/// a pile of stale ones, and shows none again that they put away until
/// there is something else to tell: on a disk left critically full the
/// notice came back at each finished pass, a minute after it was put
/// away, with nothing changed but a pass's figures.
pub struct Notifier {
    connection: Connection,
    /// The notice showing, by the id the server gave it, and what it
    /// told.
    shown: Option<(u32, Told)>,
    /// The server's word of notices closed, listened for from the
    /// first telling.
    closes: Option<MessageStream>,
    /// What the person put away, until something else is told or it
    /// is withdrawn.
    put_away: Option<Told>,
}

impl Notifier {
    pub fn new(connection: Connection) -> Notifier {
        Notifier {
            connection,
            shown: None,
            closes: None,
            put_away: None,
        }
    }

    /// Takes in what the server said of notices closed, waiting for
    /// none: one of the guard's that closed shows no longer, and one
    /// its person put away is kept as that. It is asked at each step
    /// and not only at a telling, since every notice closed on the
    /// desktop is said here, any program's, and the connection reads
    /// nothing more, an answer to the guard included, once more of
    /// them wait unread than it queues.
    pub fn heed(&mut self) {
        let Some(closes) = self.closes.as_mut() else {
            return;
        };
        let mut context = Context::from_waker(Waker::noop());
        while let Poll::Ready(Some(closed)) = Pin::new(&mut *closes).poll_next(&mut context) {
            // A connection that failed says nothing more worth taking.
            let Ok(closed) = closed else {
                break;
            };
            let Ok((id, why)) = closed.body().deserialize::<(u32, u32)>() else {
                continue;
            };
            if self.shown.as_ref().is_some_and(|(shown, _)| *shown == id) {
                let told = self.shown.take().map(|(_, told)| told);
                if why == PUT_AWAY {
                    self.put_away = told;
                }
            }
        }
    }

    pub fn tell(&mut self, change: &Change) -> zbus::Result<()> {
        if self.closes.is_none() {
            let closes = MessageIterator::for_match_rule(CLOSED, &self.connection, None)?;
            self.closes = Some(closes.into_inner());
        }
        self.heed();
        match change {
            Change::Show(notice) => {
                let told = (notice.matter.clone(), notice.urgency);
                if self.put_away.as_ref() == Some(&told) {
                    return Ok(());
                }
                let urgency: u8 = match notice.urgency {
                    Urgency::Normal => 1,
                    Urgency::Critical => 2,
                };
                let hints = HashMap::from([("urgency", Value::U8(urgency))]);
                let reply = self.connection.call_method(
                    Some(NOTIFICATIONS),
                    "/org/freedesktop/Notifications",
                    Some(NOTIFICATIONS),
                    "Notify",
                    &(
                        "Disk guard",
                        self.shown.as_ref().map_or(0, |(id, _)| *id),
                        "drive-harddisk",
                        notice.summary.as_str(),
                        notice.body.as_str(),
                        Vec::<&str>::new(),
                        hints,
                        -1i32,
                    ),
                )?;
                self.shown = Some((reply.body().deserialize()?, told));
                self.put_away = None;
            }
            Change::Withdraw => {
                self.put_away = None;
                if let Some((id, _)) = self.shown.take() {
                    self.connection.call_method(
                        Some(NOTIFICATIONS),
                        "/org/freedesktop/Notifications",
                        Some(NOTIFICATIONS),
                        "CloseNotification",
                        &id,
                    )?;
                }
            }
        }
        Ok(())
    }
}
