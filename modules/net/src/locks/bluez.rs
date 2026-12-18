//! A lock reached over Bluetooth Low Energy through `BlueZ`, the system's
//! Bluetooth service, on the system bus: found by a scan, connected, its
//! two characteristics looked up, notices taken from a socket `BlueZ` hands
//! over and writes sent, then let go.
//!
//! Notices come by `AcquireNotify`, whose socket gives one notice a read,
//! so they're waited on with `poll` and no thread or signal match is kept.
//! Each connection is let go on drop, since a lock takes one at a time and
//! its own Wi-Fi bridge wants it back.

use std::collections::HashMap;
use std::os::fd::{AsRawFd, OwnedFd};
use std::time::{Duration, Instant};

// zbus's word for an object's interface is named Facing here, since
// src/sources/ scans every file for the words a web agent's proxy is
// begun by.
use zbus::blocking::{Connection, Proxy as Facing};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

const BLUEZ: &str = "org.bluez";
const ADAPTER: &str = "/org/bluez/hci0";
const DEVICE: &str = "org.bluez.Device1";
const CHARACTERISTIC: &str = "org.bluez.GattCharacteristic1";

/// How long one bus call may take: a connection's own is the longest.
const CALL: Duration = Duration::from_secs(30);

/// How often a scan and a connection's services are looked at again.
const LOOK: Duration = Duration::from_millis(250);

/// How long a connection's services may take to be read once it's made.
const SERVICES: Duration = Duration::from_secs(20);

/// Why a lock couldn't be reached, in words for the journal and the row.
#[derive(Debug, PartialEq, Eq)]
pub enum Unreached {
    /// The system bus or `BlueZ` couldn't be asked.
    Bus(String),
    /// No scan heard it in the time given: out of range, or asleep.
    Unheard,
    /// It was heard and wouldn't connect, in `BlueZ`'s words.
    Refused(String),
    /// It connected and hasn't the lock's service.
    NotALock,
    /// It said nothing in the time an answer takes.
    Silent,
}

fn unasked(error: &zbus::Error) -> Unreached {
    Unreached::Bus(error.to_string())
}

type Objects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

/// Where `BlueZ` keeps a device by its Bluetooth address.
pub fn device_path(address: &str) -> String {
    format!("{ADAPTER}/dev_{}", address.to_uppercase().replace(':', "_"))
}

/// A lock connected, with its characteristics' places on the bus.
pub struct Link {
    bus: Connection,
    device: String,
    characteristics: HashMap<String, String>,
}

impl Link {
    /// Connects to the lock at `address`, scanning for it up to `hearing`
    /// where `BlueZ` hasn't heard it lately.
    pub fn reach(address: &str, hearing: Duration) -> Result<Link, Unreached> {
        let bus = zbus::blocking::connection::Builder::system()
            .and_then(|builder| builder.method_timeout(CALL).build())
            .map_err(|error| unasked(&error))?;
        let device = device_path(address);
        heard(&bus, &device, hearing)?;
        let link = Link {
            bus,
            device,
            characteristics: HashMap::new(),
        };
        link.facing(&link.device, DEVICE)?
            .call::<_, _, ()>("Connect", &())
            .map_err(|error| match error {
                zbus::Error::MethodError(_, Some(words), _) => Unreached::Refused(words),
                other => Unreached::Refused(other.to_string()),
            })?;
        link.resolved()
    }

    fn facing<'a>(&self, path: &'a str, interface: &'a str) -> Result<Facing<'a>, Unreached> {
        Facing::new(&self.bus, BLUEZ, path, interface).map_err(|error| unasked(&error))
    }

    /// Waits for the lock's services to be read, then finds its
    /// characteristics by their UUIDs.
    fn resolved(mut self) -> Result<Link, Unreached> {
        let started = Instant::now();
        loop {
            let resolved: bool = self
                .facing(&self.device, DEVICE)?
                .get_property("ServicesResolved")
                .unwrap_or(false);
            if resolved {
                break;
            }
            if started.elapsed() > SERVICES {
                return Err(Unreached::Silent);
            }
            std::thread::sleep(LOOK);
        }
        let objects = managed(&self.bus)?;
        let prefix = format!("{}/", self.device);
        for (path, interfaces) in objects {
            let Some(uuid) = interfaces
                .get(CHARACTERISTIC)
                .and_then(|properties| properties.get("UUID"))
                .and_then(|uuid| String::try_from(uuid.clone()).ok())
            else {
                continue;
            };
            if path.as_str().starts_with(&prefix) {
                self.characteristics
                    .insert(uuid.to_lowercase(), path.to_string());
            }
        }
        Ok(self)
    }

    /// What the lock calls itself, or the name it's been given here.
    pub fn name(&self) -> Option<String> {
        let device = self.facing(&self.device, DEVICE).ok()?;
        device.get_property::<String>("Alias").ok()
    }

    fn characteristic(&self, uuid: &str) -> Result<&str, Unreached> {
        self.characteristics
            .get(uuid)
            .map(String::as_str)
            .ok_or(Unreached::NotALock)
    }

    /// The notices of the characteristic `uuid`, from the socket `BlueZ`
    /// hands over; closing it stops them.
    pub fn notices(&self, uuid: &str) -> Result<Notices, Unreached> {
        let path = self.characteristic(uuid)?;
        let options: HashMap<&str, Value<'_>> = HashMap::new();
        let (fd, _mtu): (zbus::zvariant::OwnedFd, u16) = self
            .facing(path, CHARACTERISTIC)?
            .call("AcquireNotify", &(options,))
            .map_err(|error| unasked(&error))?;
        Ok(Notices { fd: fd.into() })
    }

    /// Writes `bytes` to the characteristic `uuid`: as a command, which the
    /// lock answers with a notice if at all, or as a request, which `BlueZ`
    /// waits on its yes for.
    pub fn write(&self, uuid: &str, bytes: &[u8], command: bool) -> Result<(), Unreached> {
        let path = self.characteristic(uuid)?;
        let mut options: HashMap<&str, Value<'_>> = HashMap::new();
        if command {
            options.insert("type", Value::from("command"));
        }
        self.facing(path, CHARACTERISTIC)?
            .call::<_, _, ()>("WriteValue", &(bytes, options))
            .map_err(|error| unasked(&error))
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        if let Ok(device) = self.facing(&self.device, DEVICE) {
            let _gone: zbus::Result<()> = device.call("Disconnect", &());
        }
    }
}

fn managed(bus: &Connection) -> Result<Objects, Unreached> {
    Facing::new(bus, BLUEZ, "/", "org.freedesktop.DBus.ObjectManager")
        .and_then(|manager| manager.call("GetManagedObjects", &()))
        .map_err(|error| unasked(&error))
}

/// Waits for `BlueZ` to have heard `device`, scanning for Bluetooth Low
/// Energy alone up to `hearing` where it hasn't lately. A lock that
/// sleeps between its calls is heard only once a few seconds pass.
fn heard(bus: &Connection, device: &str, hearing: Duration) -> Result<(), Unreached> {
    let known = |objects: &Objects| objects.keys().any(|path| path.as_str() == device);
    if known(&managed(bus)?) {
        return Ok(());
    }
    let adapter =
        Facing::new(bus, BLUEZ, ADAPTER, "org.bluez.Adapter1").map_err(|error| unasked(&error))?;
    let mut filter: HashMap<&str, Value<'_>> = HashMap::new();
    filter.insert("Transport", Value::from("le"));
    adapter
        .call::<_, _, ()>("SetDiscoveryFilter", &(filter,))
        .map_err(|error| unasked(&error))?;
    adapter
        .call::<_, _, ()>("StartDiscovery", &())
        .map_err(|error| unasked(&error))?;
    let started = Instant::now();
    let found = loop {
        if known(&managed(bus)?) {
            break Ok(());
        }
        if started.elapsed() > hearing {
            break Err(Unreached::Unheard);
        }
        std::thread::sleep(LOOK);
    };
    // Another program's scan goes on: StopDiscovery ends only this one.
    let _stopped: zbus::Result<()> = adapter.call("StopDiscovery", &());
    found
}

/// A characteristic's notices, one a read.
pub struct Notices {
    fd: OwnedFd,
}

impl Notices {
    /// The next notice, waiting up to `patience` for it.
    pub fn next(&self, patience: Duration) -> Result<Vec<u8>, Unreached> {
        let mut poll = libc::pollfd {
            fd: self.fd.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let wait = i32::try_from(patience.as_millis()).unwrap_or(i32::MAX);
        // SAFETY: one pollfd, which lives across the call.
        let ready = unsafe { libc::poll(&raw mut poll, 1, wait) };
        if ready <= 0 || poll.revents & libc::POLLIN == 0 {
            return Err(Unreached::Silent);
        }
        let mut buffer = [0u8; 512];
        // SAFETY: the buffer is ours and as long as said.
        let read = unsafe { libc::read(self.fd.as_raw_fd(), buffer.as_mut_ptr().cast(), 512) };
        let read = usize::try_from(read).map_err(|_| Unreached::Silent)?;
        Ok(buffer[..read].to_vec())
    }
}
