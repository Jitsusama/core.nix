//! The asks Home's rows send back to net's daemon, each `{ "ask": "home",
//! "do": "set", "device", "control", "to" }` (src/home/rows.rs): the
//! device found in the record the daemon last wrote, and the change made
//! as `home devices NAME CONTROL TO` makes it, a thermostat's through its
//! `HomeKit` pairing. The daemon answers each on a thread of its own, since
//! a `HomeKit` write can wait seconds a step.

use std::fs;
use std::path::{Path, PathBuf};

use daemon_serve::serve::Own;
use serde_json::{Value, json};

use crate::homekit;
use crate::model::Network;

/// What a row's act asks by, the daemon's own ask.
pub const ASK: &str = "home";

/// The controls a row may set, as a thermostat declares them.
const CONTROLS: [&str; 3] = ["mode", "heat", "cool"];

/// The daemon's own asks: Home's, made on the record at `record`; none
/// for any other, which the daemon refuses as unknown.
pub fn own(record: PathBuf) -> Own {
    Box::new(move |asked: &Value| (asked["ask"] == ASK).then(|| answered(&record, asked)))
}

/// What a change comes to: done, or refused with the words the row shows
/// in its place.
fn answered(record: &Path, asked: &Value) -> Value {
    match changed(record, asked) {
        Ok(()) => json!({"done": true}),
        Err((code, said)) => json!({"error": {"code": code, "message": said, "said": said}}),
    }
}

/// The device, control and value an ask names, or none where it isn't a
/// change a row offers.
fn parsed(asked: &Value) -> Option<(&str, &str, &str)> {
    let field = |name: &str| asked[name].as_str().filter(|value| !value.is_empty());
    match (
        field("do")?,
        field("device")?,
        field("control")?,
        field("to")?,
    ) {
        ("set", device, control, to) if CONTROLS.contains(&control) => Some((device, control, to)),
        _ => None,
    }
}

/// Makes the change asked, or says why not, by a code and in words.
fn changed(record: &Path, asked: &Value) -> Result<(), (&'static str, String)> {
    let (id, control, to) =
        parsed(asked).ok_or_else(|| ("bad-ask", "net doesn't know that change".to_owned()))?;
    let network = read(record)
        .ok_or_else(|| ("no-record", "net has no record of the house yet".to_owned()))?;
    let device = network
        .devices
        .iter()
        .find(|device| device.id == id && device.thermostat.is_some())
        .ok_or_else(|| ("no-device", format!("net knows no thermostat {id}")))?;
    homekit::set(device, &[control, to])
        .map(|_| ())
        .map_err(|failure| ("refused", failure.what))
}

/// The record the daemon last wrote, or none.
fn read(record: &Path) -> Option<Network> {
    // A record missing or spoilt holds no device to change, which the
    // answer says as no record.
    let text = fs::read_to_string(record).ok()?;
    serde_json::from_str(&text).ok()
}

#[cfg(test)]
#[path = "act_tests.rs"]
mod tests;
