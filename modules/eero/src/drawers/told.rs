//! What a device's drawer says of what net tells (net/mod.rs), ahead of how
//! it's on the network: a thermostat's temperature, humidity, what it's
//! doing and what it's set to, each room sensor by its own name, and
//! when it was read where it didn't answer net's last ask; a TV's power
//! and the app on its screen.
//! Each is worded as its row words it (net/told.rs), so the two never differ.

use ready_rows::numbers::Numbers;
use ready_rows::time::{self as said_at, Form};
use serde_json::{Value, json};

use super::node::{fact, heading};
use crate::net::{self, told};
use crate::rows::{Words, fill};

/// The facts net tells of a device, under a heading saying what it is;
/// none for a device net reads nothing of.
pub fn facts(said: Option<&net::Device>, words: &Words, numbers: &Numbers) -> Vec<Value> {
    let Some(said) = said else {
        return Vec::new();
    };
    if let Some(thermostat) = &said.thermostat {
        return thermostat_facts(thermostat, words, numbers);
    }
    said.television
        .as_ref()
        .map(|television| {
            let power = if television.answering {
                told::power(television, words).to_owned()
            } else {
                words.say("eero:device", "notAnswering").to_owned()
            };
            [
                Some(heading(words, "eero:device:television")),
                fact(words, "eero:device:power", &power),
                fact(
                    words,
                    "eero:device:screen",
                    television.showing().unwrap_or_default(),
                ),
            ]
            .into_iter()
            .flatten()
            .collect()
        })
        .unwrap_or_default()
}

/// A thermostat's: its figures, then each room sensor by its own name,
/// then, where it didn't answer net's last ask, when it was read, so its
/// figures are known to be that old.
fn thermostat_facts(thermostat: &net::Thermostat, words: &Words, numbers: &Numbers) -> Vec<Value> {
    let now = thermostat
        .temperature_c
        .map_or_else(String::new, |celsius| {
            told::degrees(celsius, words, numbers)
        });
    let read = (!thermostat.answering)
        .then_some(thermostat.read_at)
        .flatten()
        .map(|at| {
            // The fact's name says "Read", so its time stands alone.
            let mut fact = said_at::said(at * 1000, Form::Moment, "{time}");
            fact["name"] = Value::from(words.name("eero:device:read"));
            fact
        });
    let humidity = thermostat.humidity.map_or_else(String::new, |humidity| {
        fill(
            words.say("eero:device", "percent"),
            &[("n", &numbers.whole(humidity))],
        )
    });
    let doing = if thermostat.answering {
        told::running(thermostat, words).to_owned()
    } else {
        words.say("eero:device", "notAnswering").to_owned()
    };
    [
        Some(heading(words, "eero:device:thermostat")),
        fact(words, "eero:device:temperature", &now),
        // The fact's name says "Humidity", so its figure stands alone.
        fact(words, "eero:device:humidity", &humidity),
        fact(words, "eero:device:running", &doing),
        fact(
            words,
            "eero:device:set",
            &told::set_to(thermostat, words, numbers),
        ),
    ]
    .into_iter()
    .flatten()
    .chain(thermostat.sensors.iter().filter_map(|sensor| {
        let said = told::sensor(sensor, words, numbers);
        let name = sensor.name.split_whitespace().collect::<Vec<_>>().join(" ");
        (!said.is_empty() && !name.is_empty()).then(|| json!({"name": name, "said": said}))
    }))
    .chain(read)
    .collect()
}
