//! Freezing a runaway writer through systemd. The writer and every
//! process descended from it are moved into a transient scope of their
//! own, which is then frozen, so whatever started it, a terminal or an
//! agent, keeps running and can be used to see why. The cgroup freezer
//! stops the scope's processes where they stand, and thawing lets them
//! carry on as if nothing happened, which killing never could.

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

/// How many times a freeze is asked for before the guard gives up until its
/// next look. systemd cancels a freeze when the scope's cgroup events read
/// not yet frozen while it freezes, which a writer just moved in can bring:
/// in a VM it said "Unit now thawed" 4 ms after the scope started, while
/// the kernel went on to freeze it, and since systemd then heeds no freezer
/// event it didn't start, it called the scope running from there on. Asked
/// again it reads the kernel's state first, answering at once when frozen.
const FREEZE_TRIES: u32 = 3;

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

/// Thaws every scope the guard made, saying which, in order.
pub fn thaw_all(freezer: &Freezer) -> zbus::Result<Vec<String>> {
    let mut units = freezer.ours()?;
    units.sort();
    for unit in &units {
        freezer.thaw(unit)?;
    }
    Ok(units)
}

impl Freeze for Freezer {
    fn freeze(&mut self, unit: &str, pids: &[u32], description: &str) -> Result<(), String> {
        Freezer::freeze(self, unit, pids, description).map_err(|error| error.to_string())
    }

    fn thaw(&mut self, unit: &str) -> Result<(), String> {
        Freezer::thaw(self, unit).map_err(|error| error.to_string())
    }

    fn frozen(&mut self, unit: &str) -> Result<bool, String> {
        Freezer::frozen(self, unit).map_err(|error| error.to_string())
    }
}

/// The account's own service manager, on its session bus, connected when
/// first needed and again after a failed call, since the bus can go and
/// come back while the guard runs.
#[derive(Default)]
pub struct Session {
    freezer: Option<Freezer>,
}

impl Session {
    fn with<T>(&mut self, call: impl Fn(&Freezer) -> zbus::Result<T>) -> Result<T, String> {
        if self.freezer.is_none() {
            let builder = zbus::blocking::connection::Builder::session()
                .map_err(|error| error.to_string())?;
            let connection = crate::desktop::patient(builder).map_err(|error| error.to_string())?;
            self.freezer = Some(Freezer::new(connection));
        }
        let result = call(self.freezer.as_ref().expect("connected just now"));
        if result.is_err() {
            self.freezer = None;
        }
        result.map_err(|error| error.to_string())
    }
}

impl Freeze for Session {
    fn freeze(&mut self, unit: &str, pids: &[u32], description: &str) -> Result<(), String> {
        self.with(|freezer| freezer.freeze(unit, pids, description))
    }

    fn thaw(&mut self, unit: &str) -> Result<(), String> {
        self.with(|freezer| freezer.thaw(unit))
    }

    fn frozen(&mut self, unit: &str) -> Result<bool, String> {
        self.with(|freezer| freezer.frozen(unit))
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

    /// Moves `pids` into a new scope named `unit` and freezes it, or freezes
    /// it in place when a freeze systemd cancelled left it running.
    pub fn freeze(&self, unit: &str, pids: &[u32], description: &str) -> zbus::Result<()> {
        let state = self.property(unit, "ActiveState");
        if !state.is_ok_and(|state| state == "active") {
            self.start(unit, pids, description)?;
        }
        let mut tries = 1;
        loop {
            match self.manager("FreezeUnit", &unit) {
                Err(_) if tries < FREEZE_TRIES => {
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(100));
                }
                asked => return asked,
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

    /// Whether `unit` is frozen, or on its way there.
    pub fn frozen(&self, unit: &str) -> zbus::Result<bool> {
        let state = self.property(unit, "FreezerState")?;
        Ok(state == "frozen" || state == "freezing")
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
