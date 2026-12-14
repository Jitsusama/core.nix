//! A paired thermostat as a source: what answering, silence and a
//! failure each say, and where its figures land.

use super::*;
use crate::homekit::thermostat::{self, Sensor, Writes};

const MAC: &str = "02:00:00:00:a0:30";
const NOW: u64 = 1_000;

/// The thermostat eero's golden record lists, answering at `read_at`.
pub fn answering(read_at: u64) -> Asked {
    Asked {
        mac: "02:00:00:00:00:0d".into(),
        now: Ok(reading(read_at)),
        earlier: None,
    }
}

fn reading(read_at: u64) -> Reading {
    Reading {
        thermostat: thermostat::Thermostat {
            name: Some("Living Room".into()),
            temperature_c: Some(21.9),
            humidity: Some(47.0),
            running: Some(Running::Heating),
            mode: Some(Mode::Heat),
            target_c: Some(22.0),
            heat_below_c: Some(20.0),
            cool_above_c: Some(25.0),
            fahrenheit: Some(false),
            sensors: vec![Sensor {
                name: "Bedroom".into(),
                temperature_c: Some(20.5),
                occupied: Some(false),
            }],
            writes: Writes::default(),
        },
        read_at,
    }
}

fn asked(now: Result<Reading, String>, earlier: Option<Reading>) -> Asked {
    Asked {
        mac: MAC.into(),
        now,
        earlier,
    }
}

#[test]
fn nothing_paired_says_no_source() {
    assert_eq!(
        read(Vec::new(), NOW),
        (None, Vec::new()),
        "a house with nothing paired said a source"
    );
}

#[test]
fn an_answering_thermostat_says_its_figures_in_its_own_words() {
    let (source, found) = read(vec![asked(Ok(reading(NOW)), None)], NOW);
    let source = source.expect("no source");
    assert_eq!(source.state, SourceState::Answering, "it isn't answering");
    assert_eq!(source.read_at, Some(NOW), "it wasn't read this minute");
    let said = &found[0].thermostat;
    assert!(said.answering, "it isn't said answering");
    assert_eq!(said.running.as_deref(), Some("heating"), "what it's doing");
    assert_eq!(said.mode.as_deref(), Some("heat"), "what it's set to");
    assert_eq!(said.target_c, Some(22.0), "its target");
    assert_eq!(said.humidity, Some(47.0), "its humidity");
    assert_eq!(
        said.sensors,
        [RoomSensor {
            name: "Bedroom".into(),
            temperature_c: Some(20.5),
            occupied: Some(false),
        }],
        "its room sensor"
    );
}

#[test]
fn a_silent_thermostat_keeps_its_last_reading_and_the_source_fails() {
    let (source, found) = read(
        vec![asked(Err("it broke off".into()), Some(reading(NOW - 60)))],
        NOW,
    );
    let source = source.expect("no source");
    assert_eq!(
        source.state,
        SourceState::Unreachable,
        "it's said answering"
    );
    assert_eq!(source.reason.as_deref(), Some("it broke off"), "why");
    assert_eq!(source.read_at, None, "a silent minute was said read");
    let said = &found[0].thermostat;
    assert!(!said.answering, "a silent thermostat is said answering");
    assert_eq!(said.read_at, Some(NOW - 60), "when it last read was lost");
    assert_eq!(said.temperature_c, Some(21.9), "its last reading was lost");
}

#[test]
fn a_thermostat_never_heard_says_only_the_failure() {
    let (source, found) = read(vec![asked(Err("it broke off".into()), None)], NOW);
    assert_eq!(
        source.map(|source| source.state),
        Some(SourceState::Unreachable),
        "a paired thermostat never heard isn't the source failing"
    );
    assert!(found.is_empty(), "figures were made up: {found:?}");
}

#[test]
fn its_figures_land_on_eeros_device_for_it() {
    let record: crate::model::Network =
        serde_json::from_str(include_str!("../../tests/network.json")).expect("the record");
    let mut client = record
        .devices
        .into_iter()
        .find(|device| device.roles == [Role::Client])
        .expect("the record has no client");
    client.id = format!("mac:{MAC}");
    let mut devices = vec![client];
    let (_, found) = read(vec![asked(Ok(reading(NOW)), None)], NOW);
    for one in found {
        hear(&mut devices, one);
    }
    assert_eq!(
        devices[0].roles,
        [Role::Thermostat],
        "it isn't a thermostat"
    );
    assert!(devices[0].thermostat.is_some(), "its figures aren't on it");
}
