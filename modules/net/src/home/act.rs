//! The asks Home's rows send back to net's daemon (src/home/rows.rs): a
//! change, `{ "ask": "home", "do": "set", "device", "control", "to" }`,
//! or a key pressed, `{ "ask": "home", "do": "press", "device", "key" }`.
//! The device is found in the record the daemon last wrote, and the act
//! made as `home devices NAME ...` makes it: a thermostat's change through
//! its `HomeKit` pairing, and a TV's by running that very line, so a row
//! does what the command does, word for word. The daemon answers each on
//! a thread of its own, since a `HomeKit` write can wait seconds a step and
//! a TV's wake fifteen. Each is told to the daemon's journal with the
//! process that asked it and how it ended (told.rs).

use std::fs;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use daemon_serve::serve::{Peered, Shared};
use serde_json::{Value, json};
use terminal_kit::{Environment, Exit};

use super::{POWER, told};
use crate::homekit;
use crate::model::{Device, Network};
use crate::serve::DOMAIN;

/// What a row's act asks by, the daemon's own ask.
pub const ASK: &str = "home";

/// The controls a row may set: a thermostat's, as it declares them, and a
/// TV's power.
const CONTROLS: [&str; 4] = ["mode", "heat", "cool", "power"];

/// The keys a TV's rows press; the rest of its remote waits for a surface
/// of the launcher's own, since a row moves the launcher's cursor, not the
/// TV's.
pub const PRESSED: [&str; 4] = ["volume-up", "volume-down", "play", "pause"];

/// An act a row asks: a control set to a value, or a key pressed.
#[derive(Debug, PartialEq, Eq)]
enum Asked<'a> {
    Set {
        device: &'a str,
        control: &'a str,
        to: &'a str,
    },
    Press {
        device: &'a str,
        key: &'a str,
    },
}

/// What the daemon serves by: Home's asks are its only asks of its own,
/// made on the record at `record`; any other it refuses as unknown.
pub fn shared(record: PathBuf) -> Arc<Shared> {
    let shared = Shared::new(DOMAIN, Box::new(|_: &Value| None));
    shared.peered(&[ASK], peered(record));
    shared
}

/// Home's asks, each answered and told to the daemon's journal with the
/// process that asked it on its connection.
fn peered(record: PathBuf) -> Peered {
    Box::new(move |asked: &Value, stream: &UnixStream| {
        (asked["ask"] == ASK).then(|| {
            // Read before the act, which can take seconds, so the asker
            // is read while it still waits on its answer.
            let asker = who_asked::asker(stream);
            let answer = answered(&record, asked);
            eprintln!("{}", told::asked(asked, &asker, &answer));
            answer
        })
    })
}

/// What an act comes to: done, or refused with the words the row shows in
/// its place.
fn answered(record: &Path, asked: &Value) -> Value {
    match acted(record, asked) {
        Ok(()) => json!({"done": true}),
        Err((code, said)) => json!({"error": {"code": code, "message": said, "said": said}}),
    }
}

/// The act an ask names, or none where it isn't one a row offers.
fn parsed(asked: &Value) -> Option<Asked<'_>> {
    let field = |name: &str| asked[name].as_str().filter(|value| !value.is_empty());
    match (field("do")?, field("device")?) {
        ("set", device) => {
            let (control, to) = (field("control")?, field("to")?);
            CONTROLS.contains(&control).then_some(Asked::Set {
                device,
                control,
                to,
            })
        }
        ("press", device) => {
            let key = field("key")?;
            PRESSED
                .contains(&key)
                .then_some(Asked::Press { device, key })
        }
        _ => None,
    }
}

/// Makes the act asked, or says why not, by a code and in words.
fn acted(record: &Path, asked: &Value) -> Result<(), (&'static str, String)> {
    let act =
        parsed(asked).ok_or_else(|| ("bad-ask", "net doesn't know that change".to_owned()))?;
    let network = read(record)
        .ok_or_else(|| ("no-record", "net has no record of the house yet".to_owned()))?;
    match act {
        Asked::Set {
            device,
            control: "power",
            to,
        } => {
            let television = found(&network, device, "TV", |listed| listed.television.is_some())?;
            powered(television, to)
        }
        Asked::Set {
            device,
            control,
            to,
        } => {
            let thermostat = found(&network, device, "thermostat", |listed| {
                listed.thermostat.is_some()
            })?;
            homekit::set(thermostat, &[control, to])
                .map(|_| ())
                .map_err(|failure| ("refused", failure.what))
        }
        Asked::Press { device, key } => {
            let television = found(&network, device, "TV", |listed| listed.television.is_some())?;
            ran(&["devices", &television.id, "press", key])
        }
    }
}

/// The device `id` in `network`, where it's the kind `is` holds to.
fn found<'a>(
    network: &'a Network,
    id: &str,
    kind: &str,
    is: impl Fn(&Device) -> bool,
) -> Result<&'a Device, (&'static str, String)> {
    network
        .devices
        .iter()
        .find(|device| device.id == id && is(device))
        .ok_or_else(|| ("no-device", format!("net knows no {kind} {id}")))
}

/// Turns the TV on with its wake, or to standby with its power key, which
/// turns it either way, so it's pressed only while the TV says it's on: one
/// in standby already is left as it is.
fn powered(television: &Device, to: &str) -> Result<(), (&'static str, String)> {
    let on = television
        .television
        .as_ref()
        .is_some_and(|said| said.answering && said.power.as_deref() == Some("on"));
    match to {
        "on" => ran(&["devices", &television.id, "wake"]),
        "standby" if on => ran(&["devices", &television.id, "press", "power"]),
        "standby" => Ok(()),
        _ => Err((
            "bad-ask",
            format!("a TV's power is {}, not {to}", POWER.join(" or ")),
        )),
    }
}

/// Runs `home` with `words`, as typed at a terminal but with no terminal,
/// answering what it said of its failure where it failed.
fn ran(words: &[&str]) -> Result<(), (&'static str, String)> {
    let mut refused = None;
    let ending = terminal_kit::run(
        &super::help(),
        env!("CARGO_PKG_VERSION"),
        &Environment::of([false; 3], &[]),
        words.iter().map(|word| (*word).to_owned()).collect(),
        |context| {
            crate::run_home_untold(context, words)
                .inspect_err(|failure| refused = Some(failure.what.clone()))
        },
    );
    if ending.exit == Exit::Done {
        return Ok(());
    }
    // A refusal the kit made itself, before the body ran, is said by its
    // own first line.
    let said = refused.unwrap_or_else(|| {
        ending
            .stderr
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("net couldn't do it")
            .trim()
            .to_owned()
    });
    Err(("refused", said))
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
