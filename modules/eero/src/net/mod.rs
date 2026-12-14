//! What net's record (modules/net) says of the devices eero lists that
//! eero itself can't know, since net asks them over their own interfaces:
//! a thermostat's figures and a TV's power, and the name each gives
//! itself. The rows and drawers say it beside what eero says, so the Home
//! Network shows a thermostat as one, with its temperature, rather than
//! as one more client.
//!
//! net may not run, or may not have read a device yet, so all of it is
//! optional: a device net says nothing of is drawn from eero alone, as
//! before.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use crate::model::HomeNetwork;

pub mod heard;
pub mod told;

/// How long net's record may stand unwritten, in seconds of the machine
/// awake, before what it says of a device is no longer taken as now: net
/// writes it each minute it's awake, so three minutes is two writes
/// missed.
pub const STALE_AFTER: u64 = 180;

/// What net says, each device by every hardware address net knows it by,
/// in lower case, as eero lists them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Said {
    devices: BTreeMap<String, Device>,
}

/// One device as net says it: the name it gives itself, and what net
/// read of it over its own interface.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Device {
    /// The name net calls it by: eero's nickname where Joel gave one,
    /// else the name the device gives itself.
    pub name: Option<String>,
    pub thermostat: Option<Thermostat>,
    pub television: Option<Television>,
}

/// A thermostat as net last read it over `HomeKit`, in °C whatever its
/// screen shows, with whether it answered net's last ask; one that
/// didn't keeps what it said last, and when.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Thermostat {
    pub answering: bool,
    /// When it was read, in seconds since 1970.
    pub read_at: Option<i64>,
    pub temperature_c: Option<f64>,
    /// Relative humidity, as a percentage.
    pub humidity: Option<f64>,
    /// What it's doing: `heating`, `cooling` or `idle`.
    pub running: Option<String>,
    /// What it's set to do: `off`, `heat`, `cool` or `auto`.
    pub mode: Option<String>,
    /// The one temperature it holds while heating or cooling.
    pub target_c: Option<f64>,
    /// In auto, it heats below this and cools above the next.
    pub heat_below_c: Option<f64>,
    pub cool_above_c: Option<f64>,
    #[serde(default)]
    pub sensors: Vec<Sensor>,
}

/// A room sensor of the thermostat's.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Sensor {
    pub name: String,
    pub temperature_c: Option<f64>,
    pub occupied: Option<bool>,
}

/// A TV as net last asked it: whether it's on, whether it answered, and
/// the app on its screen.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Television {
    /// The TV's own word: `on` or `standby`.
    pub power: Option<String>,
    pub answering: bool,
    /// None while it shows no app net knows, such as an input.
    #[serde(default)]
    pub app: Option<ScreenApp>,
}

/// An app on a TV's screen, by the name the TV gives it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ScreenApp {
    pub name: String,
}

impl Television {
    /// The app on its screen now: none while it isn't answering, since an
    /// old answer's app isn't on it now.
    pub fn showing(&self) -> Option<&str> {
        self.app
            .as_ref()
            .filter(|_| self.answering)
            .map(|app| app.name.as_str())
    }
}

impl Said {
    /// net saying nothing: not running, or reading no device itself.
    pub const NOTHING: Said = Said {
        devices: BTreeMap::new(),
    };

    /// What net's record `record` says of its devices; only those it read
    /// something of over their own interface, since the rest is eero's
    /// own. A device whose block won't read is left to eero, rather than
    /// the record refused, so one odd device costs only itself.
    pub fn read(record: &Value) -> Said {
        let mut devices = BTreeMap::new();
        for device in record["devices"].as_array().into_iter().flatten() {
            // net writes each block as null on a device it isn't.
            if device["thermostat"].is_null() && device["television"].is_null() {
                continue;
            }
            let Ok(said) = Device::deserialize(device) else {
                continue;
            };
            for mac in device["macs"].as_array().into_iter().flatten() {
                if let Some(mac) = mac.as_str() {
                    devices.insert(mac.to_ascii_lowercase(), said.clone());
                }
            }
        }
        Said { devices }
    }

    /// The same, with each device said as not answering: what a record
    /// net stopped writing says, since net isn't asking them, so a TV
    /// heard on doesn't stay on, with its app, while net is stopped.
    #[must_use]
    pub fn unanswering(mut self) -> Said {
        for device in self.devices.values_mut() {
            if let Some(television) = &mut device.television {
                television.answering = false;
            }
            if let Some(thermostat) = &mut device.thermostat {
                thermostat.answering = false;
            }
        }
        self
    }

    /// What net says of the device eero lists at `mac`, if anything.
    pub fn of(&self, mac: &str) -> Option<&Device> {
        self.devices.get(&mac.to_ascii_lowercase())
    }

    /// The network with each device net reads called by net's name for
    /// it, so its row, its drawer, its node's and its profile's say the
    /// one name `net` says too: a TV by the name it gives itself rather
    /// than eero's `samsung`. Borrowed whole where net renames nothing.
    pub fn named<'a>(&self, network: &'a HomeNetwork) -> Cow<'a, HomeNetwork> {
        let renamed = |mac: &str, name: &Option<String>| {
            self.of(mac)
                .and_then(|said| said.name.as_ref())
                .filter(|said| !said.trim().is_empty() && Some(*said) != name.as_ref())
                .cloned()
        };
        if !network
            .devices
            .iter()
            .any(|device| renamed(&device.mac, &device.name).is_some())
        {
            return Cow::Borrowed(network);
        }
        let mut network = network.clone();
        for device in &mut network.devices {
            if let Some(name) = renamed(&device.mac, &device.name) {
                device.name = Some(name);
            }
        }
        Cow::Owned(network)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_thermostat_and_a_tv_are_said_by_each_address() {
        let said = Said::read(&json!({"devices": [
            {"name": "Hall", "macs": ["02:00:00:00:A0:01"], "thermostat": {
                "answering": true, "read_at": 100, "temperature_c": 21.5,
                "humidity": 40.0, "running": "idle", "mode": "heat",
                "target_c": 21.0, "heat_below_c": 21.0, "cool_above_c": 25.0,
                "sensors": [{"name": "Den", "temperature_c": 20.0, "occupied": true}],
            }},
            {"name": "Den TV", "macs": ["02:00:00:00:a0:02"],
             "television": {"power": "standby", "answering": true}},
        ]}));
        let hall = said
            .of("02:00:00:00:a0:01")
            .expect("the thermostat is said");
        assert_eq!(hall.name.as_deref(), Some("Hall"), "its name was lost");
        let thermostat = hall.thermostat.as_ref().expect("its figures are read");
        assert_eq!(
            (thermostat.temperature_c, thermostat.sensors.len()),
            (Some(21.5), 1),
            "its figures read otherwise"
        );
        let tv = said
            .of("02:00:00:00:A0:02")
            .expect("the TV is said in any case");
        assert_eq!(
            tv.television.as_ref().and_then(|tv| tv.power.as_deref()),
            Some("standby"),
            "its power was lost"
        );
    }

    #[test]
    fn a_device_net_reads_nothing_of_itself_is_left_to_eero() {
        let said = Said::read(&json!({"devices": [
            {"name": "phone", "macs": ["02:00:00:00:a0:03"]},
            {"name": "laptop", "macs": ["02:00:00:00:a0:05"],
             "thermostat": null, "television": null},
            {"name": "odd", "macs": ["02:00:00:00:a0:04"], "thermostat": "warm"},
        ]}));
        assert_eq!(said, Said::default(), "a client or an odd block was said");
    }

    #[test]
    fn only_a_device_net_names_otherwise_is_renamed() {
        let network: HomeNetwork = serde_json::from_str(include_str!("../../home-network.json"))
            .expect("the model parses");
        assert!(
            matches!(Said::NOTHING.named(&network), Cow::Borrowed(_)),
            "with net saying nothing, the network was copied"
        );
        let said = Said::read(&json!({"devices": [
            {"name": "Living Room", "macs": ["02:00:00:00:00:15"],
             "television": {"power": "on", "answering": true}},
        ]}));
        let named = said.named(&network);
        let called = |mac: &str| {
            named
                .devices
                .iter()
                .find(|device| device.mac == mac)
                .and_then(|device| device.name.clone())
        };
        assert_eq!(
            called("02:00:00:00:00:15").as_deref(),
            Some("Living Room"),
            "the TV kept eero's name for it"
        );
        assert_eq!(
            called("02:00:00:00:00:0d").as_deref(),
            Some("thermostat 1"),
            "a device net doesn't name was renamed"
        );
    }

    #[test]
    fn a_record_net_stopped_writing_says_no_device_answering() {
        let record = json!({"devices": [
            {"name": "Den TV", "macs": ["02:00:00:00:a0:02"], "television": {
                "power": "on", "answering": true,
                "app": {"id": "3201907018807", "name": "Netflix"},
            }},
            {"name": "Hall", "macs": ["02:00:00:00:a0:03"], "thermostat": {
                "answering": true, "read_at": 100, "temperature_c": 21.5,
            }},
        ]});
        let said = Said::read(&record);
        let answering = |said: &Said| {
            (
                said.of("02:00:00:00:a0:02")
                    .and_then(|device| device.television.as_ref())
                    .and_then(Television::showing)
                    .map(str::to_owned),
                said.of("02:00:00:00:a0:03")
                    .and_then(|device| device.thermostat.as_ref())
                    .is_some_and(|thermostat| thermostat.answering),
            )
        };
        assert_eq!(
            answering(&said),
            (Some("Netflix".to_owned()), true),
            "a record read whole lost what its devices said"
        );
        assert_eq!(
            answering(&said.unanswering()),
            (None, false),
            "an old record's TV or thermostat is said to answer"
        );
    }

    #[test]
    fn no_record_says_nothing() {
        assert_eq!(
            Said::read(&json!({})),
            Said::default(),
            "a record with no devices said one"
        );
    }
}
