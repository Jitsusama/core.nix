//! The minute's ask of each paired accessory: which are asked, and what a
//! silent one keeps.

use super::*;
use crate::homekit::kept;
use crate::homekit::thermostat::Writes;
use serde_json::json;

/// The made-up thermostat's hardware address, and a phone's.
const THERMOSTAT: &str = "02:00:00:00:a0:30";
const PHONE: &str = "02:00:00:00:a0:31";

fn reading(temperature_c: f64, read_at: u64) -> Reading {
    Reading {
        thermostat: Thermostat {
            name: None,
            temperature_c: Some(temperature_c),
            humidity: None,
            running: None,
            mode: None,
            target_c: None,
            heat_below_c: None,
            cool_above_c: None,
            fahrenheit: None,
            sensors: Vec::new(),
            writes: Writes::default(),
        },
        read_at,
    }
}

/// eero's record listing the devices with hardware addresses `macs` on.
fn listing(macs: &[&str]) -> Value {
    let devices: Vec<Value> = macs
        .iter()
        .enumerate()
        .map(|(at, mac)| json!({"mac": mac, "address": format!("192.0.2.{}", at + 10)}))
        .collect();
    json!({ "devices": devices })
}

fn thermostat_paired(mac: &str) -> bool {
    mac == THERMOSTAT
}

/// A minute the thermostat answers with `temperature_c`.
fn answers(heard: &mut Heard, eero: &Value, temperature_c: f64) -> Vec<Asked> {
    ask(heard, Some(eero), thermostat_paired, |_, _, _| {
        Ok(reading(temperature_c, 100))
    })
}

#[test]
fn only_a_paired_accessory_is_asked_at_its_address() {
    let mut heard = Heard::default();
    let mut asked_at = Vec::new();
    let asked = ask(
        &mut heard,
        Some(&listing(&[PHONE, THERMOSTAT])),
        thermostat_paired,
        |_, mac, address| {
            asked_at.push((mac.to_owned(), address.to_owned()));
            Ok(reading(21.5, 100))
        },
    );
    assert_eq!(
        asked_at,
        [(THERMOSTAT.to_owned(), "192.0.2.11".to_owned())],
        "the phone was asked, or the thermostat wasn't asked at its address"
    );
    assert_eq!(asked.len(), 1, "an unpaired device was said: {asked:?}");
    assert_eq!(
        asked[0].now,
        Ok(reading(21.5, 100)),
        "its reading wasn't said"
    );
}

#[test]
fn a_silent_minute_keeps_the_last_reading() {
    let mut heard = Heard::default();
    let listed = listing(&[THERMOSTAT]);
    answers(&mut heard, &listed, 21.5);
    let asked = ask(&mut heard, Some(&listed), thermostat_paired, |_, _, _| {
        Err("it broke off".to_owned())
    });
    assert_eq!(
        asked[0].now,
        Err("it broke off".to_owned()),
        "why it was silent was lost"
    );
    assert_eq!(
        asked[0].earlier,
        Some(reading(21.5, 100)),
        "its last reading wasn't kept"
    );
}

#[test]
fn one_eero_stops_listing_is_said_silent_with_its_last_reading() {
    let mut heard = Heard::default();
    answers(&mut heard, &listing(&[THERMOSTAT]), 21.5);
    let asked = ask(
        &mut heard,
        Some(&listing(&[PHONE])),
        thermostat_paired,
        |_, _, _| panic!("a thermostat eero doesn't list on was asked"),
    );
    assert_eq!(asked.len(), 1, "the thermostat was dropped: {asked:?}");
    assert!(asked[0].now.is_err(), "it was said answering: {asked:?}");
    assert_eq!(
        asked[0].earlier,
        Some(reading(21.5, 100)),
        "its last reading wasn't kept"
    );
}

#[test]
fn a_pairing_gone_forgets_its_reading() {
    let mut heard = Heard::default();
    let listed = listing(&[THERMOSTAT]);
    answers(&mut heard, &listed, 21.5);
    let asked = ask(
        &mut heard,
        Some(&listed),
        |_| false,
        |_, _, _| panic!("an unpaired thermostat was asked"),
    );
    assert!(asked.is_empty(), "a forgotten pairing was said: {asked:?}");
}

#[test]
fn a_minute_eero_cant_be_read_asks_none_and_forgets_none() {
    let mut heard = Heard::default();
    let listed = listing(&[THERMOSTAT]);
    answers(&mut heard, &listed, 21.5);
    let asked = ask(&mut heard, None, thermostat_paired, |_, _, _| {
        panic!("a thermostat was asked without eero's record")
    });
    assert!(asked.is_empty(), "a minute without eero said: {asked:?}");
    let asked = ask(
        &mut heard,
        Some(&json!({})),
        thermostat_paired,
        |_, _, _| panic!("a thermostat was asked of a record listing no devices"),
    );
    assert!(
        asked.is_empty(),
        "a record listing no devices said who isn't on: {asked:?}"
    );
    let asked = ask(
        &mut heard,
        Some(&json!({"devices": []})),
        thermostat_paired,
        |_, _, _| panic!("a thermostat was asked of an empty device list"),
    );
    assert!(
        asked.is_empty(),
        "an empty device list said every thermostat gone: {asked:?}"
    );
    let asked = ask(&mut heard, Some(&listed), thermostat_paired, |_, _, _| {
        Err("it broke off".to_owned())
    });
    assert_eq!(
        asked[0].earlier,
        Some(reading(21.5, 100)),
        "its last reading was forgotten"
    );
}

/// A file's change time, made up: `at` seconds past the epoch.
fn changed_at(at: u64) -> Option<SystemTime> {
    SystemTime::UNIX_EPOCH.checked_add(std::time::Duration::from_secs(at))
}

fn never_opened() -> Result<Option<Pairing>, Unopened> {
    panic!("the pairing was opened again")
}

#[test]
fn a_pairing_is_opened_once_while_its_file_stays_as_it_was() {
    let mut heard = Heard::default();
    let kept = kept::tests::pairing();
    let first = opened(&mut heard, THERMOSTAT, changed_at(1), || {
        Ok(Some(kept.clone()))
    })
    .expect("it opens")
    .clone();
    assert_eq!(first, kept, "the pairing opened is the one kept");
    // Its file unchanged, the next minute uses the pairing held rather
    // than opening it again.
    let again = opened(&mut heard, THERMOSTAT, changed_at(1), never_opened)
        .expect("it's kept")
        .clone();
    assert_eq!(again, kept, "the next minute used the one it holds");
}

#[test]
fn a_pairing_made_anew_is_opened_the_next_minute() {
    let mut heard = Heard::default();
    let kept = kept::tests::pairing();
    opened(&mut heard, THERMOSTAT, changed_at(1), || {
        Ok(Some(kept.clone()))
    })
    .expect("it opens");
    // Forgotten and paired again between two minutes: another key.
    let anew = kept::tests::pairing();
    assert_ne!(anew, kept, "the pairing made anew is the old one");
    let used = opened(&mut heard, THERMOSTAT, changed_at(2), || {
        Ok(Some(anew.clone()))
    })
    .expect("it opens again")
    .clone();
    assert_eq!(used, anew, "the minute used the old pairing");
    let held = opened(&mut heard, THERMOSTAT, changed_at(2), never_opened)
        .expect("it's held")
        .clone();
    assert_eq!(
        held, anew,
        "the new pairing isn't held under its file's new time"
    );
}

#[test]
fn a_damaged_pairing_isnt_opened_again_until_its_file_changes() {
    let mut heard = Heard::default();
    let first = opened(&mut heard, THERMOSTAT, changed_at(1), || {
        Err(Unopened::Unsealed)
    })
    .expect_err("damaged");
    let again =
        opened(&mut heard, THERMOSTAT, changed_at(1), never_opened).expect_err("still damaged");
    assert_eq!(again, first, "the same file is said damaged as before");
    let kept = kept::tests::pairing();
    let mended = opened(&mut heard, THERMOSTAT, changed_at(2), || {
        Ok(Some(kept.clone()))
    })
    .expect("a changed file is opened")
    .clone();
    assert_eq!(mended, kept, "the pairing made anew is used");
    assert!(
        heard.damaged.is_empty(),
        "it's still held damaged: {:?}",
        heard.damaged
    );
}

#[test]
fn systemd_creds_not_answering_is_tried_again_the_next_minute() {
    let mut heard = Heard::default();
    let unserved = opened(&mut heard, THERMOSTAT, changed_at(1), || {
        Err(Unopened::Unserved)
    })
    .expect_err("unserved");
    assert!(
        heard.damaged.is_empty(),
        "{unserved} was held as a damaged file"
    );
    let mut tried = false;
    let kept = kept::tests::pairing();
    opened(&mut heard, THERMOSTAT, changed_at(1), || {
        tried = true;
        Ok(Some(kept.clone()))
    })
    .expect("it opens now");
    assert!(tried, "the same file wasn't tried again");
}
