//! Freezing a runaway writer through systemd. The writer and every
//! process descended from it are moved into a transient scope of their
//! own, which is then frozen, so whatever started it, a terminal or an
//! agent, keeps running and can be used to see why. The cgroup freezer
//! stops the scope's processes where they stand, and thawing lets them
//! carry on as if nothing happened, which killing never could.

use crate::dial::Dialler;
pub use crate::freeze::{Freeze, unit_for};
use std::time::{Duration, Instant};
use zbus::blocking::Connection;
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

const SYSTEMD: &str = "org.freedesktop.systemd1";
const MANAGER_PATH: &str = "/org/freedesktop/systemd1";
const MANAGER: &str = "org.freedesktop.systemd1.Manager";
const UNIT: &str = "org.freedesktop.systemd1.Unit";

/// The scopes the guard makes, which are the only ones it ever thaws.
pub const PATTERN: &str = "disk-guard-freeze-*.scope";

/// How long a new scope may take to start before it's frozen.
const STARTING: Duration = Duration::from_secs(2);

/// How many times a freeze systemd cancels is asked for before the guard
/// gives up until a later look. systemd cancels a freeze when the scope's
/// cgroup events read not yet frozen while it freezes, which a writer just
/// moved in can bring: in a VM it said "Unit now thawed" 4 ms after the
/// scope started, while the kernel went on to freeze it, and since systemd
/// then heeds no freezer event it didn't start, it called the scope running
/// from there on. Asked again it reads the kernel's state first, answering
/// at once when frozen. Any other failure is final for the look, as asking
/// again would only stall the guard's loop on a critically full disk: a
/// freeze still under way is refused, and systemd answers one only once
/// the kernel has frozen the scope, which can take longer than the guard
/// waits for a reply.
const FREEZE_TRIES: u32 = 3;

/// What systemd answers a freeze it cancelled with.
const FREEZE_CANCELLED: &str = "org.freedesktop.systemd1.FreezeCancelled";

/// What systemd answers a question about a unit it doesn't have with.
const NO_SUCH_UNIT: &str = "org.freedesktop.systemd1.NoSuchUnit";

/// Whether `error` is systemd cancelling a freeze.
fn cancelled(error: &zbus::Error) -> bool {
    matches!(error, zbus::Error::MethodError(name, ..) if name.as_str() == FREEZE_CANCELLED)
}

/// A unit as `ListUnitsByPatterns` lists it.
type Listed = (
    String,
    String,
    String,
    String,
    String,
    String,
    OwnedObjectPath,
    u32,
    String,
    OwnedObjectPath,
);

/// How many patiences a command waits on its dial. A person thaws on a
/// nearly full machine, where a bus is slowest to answer, and a dial
/// the command gave up on is taken up by nobody, so it waits on its dial
/// a few patiences rather than one, and still never hangs.
pub const COMMAND_PATIENCES: u32 = 5;

/// What a thaw came to: the scopes thawed, in order; each the manager
/// refused to thaw and may still have frozen, with its refusal; each it
/// refused but calls running or no longer has, with its refusal, kept
/// as the daemon keeps one since the refusal is the only sign a thaw was
/// tried if systemd's word proves wrong; the ask the manager left
/// unanswered, which ended the thaw, if one did; and the scopes sorted
/// after that ask, which were never asked.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Thawing {
    pub thawed: Vec<String>,
    pub unthawed: Vec<(String, String)>,
    pub not_frozen: Vec<(String, String)>,
    pub unanswered: Option<String>,
    pub unasked: Vec<String>,
}

/// Whether a scope in `state`, or gone where `None`, is known not to be
/// frozen: only one systemd calls running. Any state else counts as
/// frozen, one this code never names included, as a thaw is its remedy:
/// thawing is a thaw under way, or stuck where the kernel keeps a frozen
/// parent's cgroup frozen, and asking again costs one more thaw that
/// then meets running, where read as done it would hide a writer still
/// stopped.
fn known_unfrozen(state: Option<&str>) -> bool {
    matches!(state, None | Some("running"))
}

/// Thaws every scope the guard made, over the service manager `dial`
/// connects to, saying which; or why the manager couldn't be asked.
pub fn thaw_by(
    dial: impl Fn() -> zbus::Result<Connection> + Send + Sync + 'static,
) -> Result<Thawing, String> {
    let mut dialler = Dialler::new("the session bus", dial);
    let freezer = Freezer::new(dialler.connect_within(COMMAND_PATIENCES)?);
    thaw_all(&freezer).map_err(|error| error.to_string())
}

/// Thaws every scope the guard made, in order, saying which; or why the
/// manager couldn't be asked for the list. A refusal by reply is the
/// manager's word on one scope, so those after it are still asked, and
/// one refused keeps none sorted after it frozen, on this thaw or the
/// next; one the manager no longer has, or calls running, was refused
/// but isn't frozen, so it's no miss, though it's kept with its refusal.
/// Anything short of a reply is the manager's silence, and each ask
/// after it would wait out a patience too, so it ends the thaw, as the
/// daemon's look stops at its first unanswered ask; what was answered
/// before it is kept, so a retry that meets the same silence still
/// learns of a scope refused, and the scopes after it are named as
/// never asked, so none listed is in no list.
pub fn thaw_all(freezer: &Freezer) -> zbus::Result<Thawing> {
    let mut units = freezer.ours()?;
    units.sort();
    let mut thawing = Thawing::default();
    let mut units = units.into_iter();
    for unit in units.by_ref() {
        let refused = match freezer.thaw(&unit) {
            Ok(()) => {
                thawing.thawed.push(unit);
                continue;
            }
            Err(refused @ zbus::Error::MethodError(..)) => refused.to_string(),
            Err(silence) => {
                thawing.unanswered = Some(format!("thawing {unit}: {silence}"));
                break;
            }
        };
        match freezer.state(&unit) {
            Ok(state) if known_unfrozen(state.as_deref()) => {
                thawing.not_frozen.push((unit, refused));
            }
            Ok(_) | Err(zbus::Error::MethodError(..)) => thawing.unthawed.push((unit, refused)),
            Err(silence) => {
                thawing.unanswered = Some(format!("asking after {unit}: {silence}"));
                thawing.unthawed.push((unit, refused));
                break;
            }
        }
    }
    thawing.unasked = units.collect();
    Ok(thawing)
}

impl Freeze for Freezer {
    fn freeze(&mut self, unit: &str, pids: &[u32], description: &str) -> Result<(), String> {
        Freezer::freeze(self, unit, pids, description).map_err(|error| error.to_string())
    }

    fn freeze_in_place(&mut self, unit: &str) -> Result<(), String> {
        Freezer::freeze_in_place(self, unit).map_err(|error| error.to_string())
    }

    fn thaw(&mut self, unit: &str) -> Result<(), String> {
        Freezer::thaw(self, unit).map_err(|error| error.to_string())
    }

    fn frozen(&mut self, unit: &str) -> Result<bool, String> {
        Freezer::frozen(self, unit).map_err(|error| error.to_string())
    }

    fn may_be_frozen(&mut self, unit: &str) -> Result<bool, String> {
        Freezer::may_be_frozen(self, unit).map_err(|error| error.to_string())
    }

    fn ours(&mut self) -> Result<Vec<String>, String> {
        Freezer::ours(self).map_err(|error| error.to_string())
    }
}

/// The account's own service manager, connected by its dialler when
/// first needed and again after a call failed short of a reply, as the
/// bus can go and come back while the guard runs; and whether its last
/// call failed by a reply on the bus.
pub struct Session {
    freezer: Option<Freezer>,
    dialler: Dialler,
    replied: bool,
}

impl Default for Session {
    /// A session on the account's own session bus.
    fn default() -> Session {
        Session::by(crate::dial::session_bus)
    }
}

impl Session {
    /// A session over `freezer`, connected already, as to a test's own
    /// manager, which once a call fails short of a reply connects again
    /// by `dial`, so a test's session never reaches the real bus.
    #[must_use]
    pub fn over(
        freezer: Freezer,
        dial: impl Fn() -> zbus::Result<Connection> + Send + Sync + 'static,
    ) -> Session {
        Session {
            freezer: Some(freezer),
            ..Session::by(dial)
        }
    }

    /// A session not yet connected, which connects by `dial` at its
    /// first call.
    #[must_use]
    pub fn by(dial: impl Fn() -> zbus::Result<Connection> + Send + Sync + 'static) -> Session {
        Session {
            freezer: None,
            dialler: Dialler::new("the session bus", dial),
            replied: false,
        }
    }

    fn with<T>(&mut self, call: impl Fn(&Freezer) -> zbus::Result<T>) -> Result<T, String> {
        self.replied = false;
        if self.freezer.is_none() {
            // A call's patience starts only once it's connected, so the
            // dial is waited on one patience of its own (dial.rs).
            let connection = self.dialler.connect()?;
            self.freezer = Some(Freezer::new(connection));
        }
        let result = call(self.freezer.as_ref().expect("connected just now"));
        self.replied = by_reply(&result);
        // A reply says the connection still carries answers, so it's kept;
        // any other failure may be a connection gone stale, which the next
        // call makes afresh.
        if result.is_err() && !self.replied {
            self.freezer = None;
        }
        result.map_err(|error| error.to_string())
    }
}

/// Whether `result` failed by a reply on the bus, the manager's refusal
/// or the bus's own word for a manager gone, which comes within the
/// call's patience though not always at once. A call that runs out its
/// patience fails as an I/O error that timed out, never as a method
/// error, which only a reply brings.
fn by_reply<T>(result: &zbus::Result<T>) -> bool {
    matches!(result, Err(zbus::Error::MethodError(..)))
}

impl Freeze for Session {
    fn freeze(&mut self, unit: &str, pids: &[u32], description: &str) -> Result<(), String> {
        self.with(|freezer| freezer.freeze(unit, pids, description))
    }

    fn freeze_in_place(&mut self, unit: &str) -> Result<(), String> {
        self.with(|freezer| freezer.freeze_in_place(unit))
    }

    fn thaw(&mut self, unit: &str) -> Result<(), String> {
        self.with(|freezer| freezer.thaw(unit))
    }

    fn replied(&self) -> bool {
        self.replied
    }

    fn frozen(&mut self, unit: &str) -> Result<bool, String> {
        self.with(|freezer| freezer.frozen(unit))
    }

    fn may_be_frozen(&mut self, unit: &str) -> Result<bool, String> {
        self.with(|freezer| freezer.may_be_frozen(unit))
    }

    fn ours(&mut self) -> Result<Vec<String>, String> {
        self.with(Freezer::ours)
    }
}

/// A service manager, the account's or the machine's.
pub struct Freezer {
    connection: Connection,
}

impl Freezer {
    pub fn new(connection: Connection) -> Freezer {
        Freezer { connection }
    }

    /// Moves `pids` into a new scope named `unit` and freezes it.
    pub fn freeze(&self, unit: &str, pids: &[u32], description: &str) -> zbus::Result<()> {
        self.start(unit, pids, description)?;
        self.freeze_in_place(unit)
    }

    /// Freezes `unit` where it stands, asking again while systemd cancels.
    /// Given up on, a unit systemd calls frozen or freezing counts as
    /// frozen, as a freeze slower than the guard's patience still lands,
    /// and thawing it would undo it every time. Any other is thawed, one
    /// thawing among them, which is on its way to running: the kernel may
    /// finish a freeze systemd called cancelled, which would stop the
    /// writer with nothing saying so and nothing ever thawing it, where
    /// running it can be tried again.
    pub fn freeze_in_place(&self, unit: &str) -> zbus::Result<()> {
        let mut tries = 1;
        loop {
            match self.manager("FreezeUnit", &unit) {
                Err(error) if cancelled(&error) && tries < FREEZE_TRIES => {
                    say!("disk-guard: systemd cancelled freezing {unit}, so it's asked again");
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(error) => {
                    if let Ok(true) = self.frozen(unit) {
                        say!("disk-guard: freezing {unit} failed ({error}), but it's freezing");
                        return Ok(());
                    }
                    return match self.thaw(unit) {
                        Ok(()) => Err(error),
                        Err(thawing) => Err(zbus::Error::Failure(format!(
                            "{error}, and thawing it after failed too: {thawing}"
                        ))),
                    };
                }
                Ok(()) => return Ok(()),
            }
        }
    }

    /// Moves `pids` into a new scope named `unit`, and waits for it to start.
    fn start(&self, unit: &str, pids: &[u32], description: &str) -> zbus::Result<()> {
        let properties: Vec<(&str, Value)> = vec![
            ("PIDs", Value::from(pids.to_vec())),
            ("Description", Value::from(description)),
            // Gone once its processes are, frozen or not.
            ("CollectMode", Value::from("inactive-or-failed")),
        ];
        let aux: Vec<(&str, Vec<(&str, Value)>)> = Vec::new();
        self.manager("StartTransientUnit", &(unit, "fail", properties, aux))?;
        let started = Instant::now();
        while self.property(unit, "ActiveState")? != "active" {
            if started.elapsed() > STARTING {
                return Err(zbus::Error::Failure(format!("{unit} never started")));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    }

    pub fn thaw(&self, unit: &str) -> zbus::Result<()> {
        self.manager("ThawUnit", &unit)
    }

    /// Whether `unit` is frozen, or on its way there, which a freeze and
    /// an adoption ask. One systemd no longer has, as a scope whose
    /// processes all ended, isn't: any other failure says nothing either
    /// way.
    pub fn frozen(&self, unit: &str) -> zbus::Result<bool> {
        let state = self.state(unit)?;
        Ok(state.is_some_and(|state| state == "frozen" || state == "freezing"))
    }

    /// Whether `unit` may be frozen, which a refused thaw asks: in any
    /// state but running, as the command's thaw reads one, so a scope
    /// thawing, or in a state this code never names, is kept and thawed
    /// again rather than let go frozen for good. One systemd no longer has
    /// isn't: any other failure says nothing either way.
    pub fn may_be_frozen(&self, unit: &str) -> zbus::Result<bool> {
        let state = self.state(unit)?;
        Ok(!known_unfrozen(state.as_deref()))
    }

    /// `unit`'s freezer state as systemd names it, or `None` for one it no
    /// longer has.
    pub fn state(&self, unit: &str) -> zbus::Result<Option<String>> {
        match self.property(unit, "FreezerState") {
            Ok(state) => Ok(Some(state)),
            Err(zbus::Error::MethodError(name, ..)) if name.as_str() == NO_SUCH_UNIT => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// The scopes the guard made that the manager still has.
    pub fn ours(&self) -> zbus::Result<Vec<String>> {
        let reply = self.connection.call_method(
            Some(SYSTEMD),
            MANAGER_PATH,
            Some(MANAGER),
            "ListUnitsByPatterns",
            &(Vec::<&str>::new(), vec![PATTERN]),
        )?;
        let units: Vec<Listed> = reply.body().deserialize()?;
        Ok(units.into_iter().map(|unit| unit.0).collect())
    }

    fn manager<B>(&self, method: &str, body: &B) -> zbus::Result<()>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
    {
        self.connection
            .call_method(Some(SYSTEMD), MANAGER_PATH, Some(MANAGER), method, body)?;
        Ok(())
    }

    fn property(&self, unit: &str, name: &str) -> zbus::Result<String> {
        let reply = self.connection.call_method(
            Some(SYSTEMD),
            MANAGER_PATH,
            Some(MANAGER),
            "GetUnit",
            &unit,
        )?;
        let path: OwnedObjectPath = reply.body().deserialize()?;
        let reply = self.connection.call_method(
            Some(SYSTEMD),
            path.as_str(),
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(UNIT, name),
        )?;
        let value: OwnedValue = reply.body().deserialize()?;
        String::try_from(value).map_err(zbus::Error::from)
    }
}
