//! A `HomeKit` accessory paired with this machine as a source: the
//! thermostat as it read this minute over its encrypted session
//! (src/homekit/heard.rs), on the device eero lists by its hardware
//! address. The device becomes a thermostat, and its figures its own, in
//! °C whatever its screen shows; one that is silent keeps its last
//! reading with when it was read, said as not answering.
//!
//! Only accessories paired here are asked, so the source is in the record
//! only once one is. A thermostat is never asleep, so one paired and
//! silent while none answers is the source failing, unlike a TV in
//! standby.

use crate::homekit::heard::{Asked, Reading};
use crate::homekit::thermostat::{Mode, Running};
use crate::model::{Device, Role, RoomSensor, Source, SourceState, Thermostat};

/// The source's name.
pub const NAME: &str = "homekit";

/// What a paired thermostat said, for the device eero lists by `mac`.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub mac: String,
    pub thermostat: Thermostat,
}

/// The record's thermostat from a reading, answering this minute or not.
#[must_use]
pub fn figures(reading: &Reading, answering: bool) -> Thermostat {
    let said = &reading.thermostat;
    Thermostat {
        answering,
        read_at: Some(reading.read_at),
        temperature_c: said.temperature_c,
        humidity: said.humidity,
        running: said.running.map(Running::word).map(Into::into),
        mode: said.mode.map(Mode::word).map(Into::into),
        target_c: said.target_c,
        heat_below_c: said.heat_below_c,
        cool_above_c: said.cool_above_c,
        sensors: said
            .sensors
            .iter()
            .map(|sensor| RoomSensor {
                name: sensor.name.clone(),
                temperature_c: sensor.temperature_c,
                occupied: sensor.occupied,
            })
            .collect(),
        // The day is worked out beside the record, from net's own readings.
        day: None,
    }
}

/// Each paired thermostat as it read, or as it last read while it's
/// silent, and the source, or none when none is paired and asked. The
/// source is unreachable only while none answers.
pub fn read(asked: Vec<Asked>, now: u64) -> (Option<Source>, Vec<Found>) {
    if asked.is_empty() {
        return (None, Vec::new());
    }
    let mut found = Vec::new();
    let mut answering = false;
    let mut failing = None;
    for one in asked {
        match (one.now, one.earlier) {
            (Ok(reading), _) => {
                answering = true;
                found.push(Found {
                    mac: one.mac,
                    thermostat: figures(&reading, true),
                });
            }
            (Err(why), earlier) => {
                failing = failing.or(Some(why));
                if let Some(earlier) = earlier {
                    found.push(Found {
                        mac: one.mac,
                        thermostat: figures(&earlier, false),
                    });
                }
            }
        }
    }
    let failing = if answering { None } else { failing };
    let source = Source {
        name: NAME.into(),
        what: "the HomeKit accessories paired with this machine, read each minute".into(),
        state: if failing.is_none() {
            SourceState::Answering
        } else {
            SourceState::Unreachable
        },
        read_at: answering.then_some(now),
        since: failing.is_some().then_some(now),
        reason: failing,
        carrying: false,
    };
    (Some(source), found)
}

/// Puts what a thermostat said on eero's device for it: it's a thermostat
/// rather than a client, and its figures are its own. One eero no longer
/// lists is left out, since eero's device is what places it.
pub fn hear(devices: &mut [Device], found: Found) {
    let id = format!("mac:{}", found.mac);
    let Some(device) = devices.iter_mut().find(|device| device.id == id) else {
        return;
    };
    device.roles = vec![Role::Thermostat];
    device.thermostat = Some(found.thermostat);
}

/// The tests, and the thermostat the collector's tests share.
#[cfg(test)]
#[path = "homekit_tests.rs"]
pub mod tests;
