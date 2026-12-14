//! What net tells of a device (mod.rs), in the launcher's words, said one
//! way by its row and its drawer: a thermostat's temperature to a tenth,
//! as net's own command says it, what it's doing and what it's set to,
//! and a TV's power.

use ready_rows::numbers::Numbers;
use ready_rows::time::{self, Form};
use serde_json::{Value, json};

use crate::net::{self, Sensor, Television, Thermostat};
use crate::rows::{Words, fill};

/// The thing the words below are in.
const DEVICE: &str = "eero:device";

/// A temperature as Joel reads it: Celsius to a tenth.
pub fn degrees(celsius: f64, words: &Words, numbers: &Numbers) -> String {
    fill(
        words.say(DEVICE, "degrees"),
        &[("n", &numbers.fixed(celsius, 1))],
    )
}

/// The humidity, a whole percentage, as "47% humidity".
pub fn humidity(thermostat: &Thermostat, words: &Words, numbers: &Numbers) -> String {
    thermostat.humidity.map_or_else(String::new, |humidity| {
        fill(
            words.say(DEVICE, "humidity"),
            &[("n", &numbers.whole(humidity))],
        )
    })
}

/// What it's doing: heating, cooling or neither; nothing where it
/// didn't say, or said a word net doesn't know.
pub fn running<'a>(thermostat: &Thermostat, words: &'a Words) -> &'a str {
    match thermostat.running.as_deref() {
        Some("heating") => words.say(DEVICE, "heating"),
        Some("cooling") => words.say(DEVICE, "cooling"),
        Some("idle") => words.say(DEVICE, "resting"),
        _ => "",
    }
}

/// What it's set to do, in a few words: its mode and the set point that
/// mode holds to, as "heat to 22.0 °C", or in auto the range it holds.
pub fn set_to(thermostat: &Thermostat, words: &Words, numbers: &Numbers) -> String {
    let degrees = |celsius: f64| degrees(celsius, words, numbers);
    let to = |word, point: Option<f64>| match point {
        Some(point) => fill(words.say(DEVICE, word), &[("n", &degrees(point))]),
        None => String::new(),
    };
    match thermostat.mode.as_deref() {
        Some("heat") => to("heatTo", thermostat.target_c),
        Some("cool") => to("coolTo", thermostat.target_c),
        Some("auto") => match (thermostat.heat_below_c, thermostat.cool_above_c) {
            (Some(low), Some(high)) => fill(
                words.say(DEVICE, "autoBetween"),
                &[("low", &degrees(low)), ("high", &degrees(high))],
            ),
            _ => words.say(DEVICE, "auto").to_owned(),
        },
        Some("off") => words.say(DEVICE, "off").to_owned(),
        _ => String::new(),
    }
}

/// A room sensor: its temperature, and whether anyone is there.
pub fn sensor(sensor: &Sensor, words: &Words, numbers: &Numbers) -> String {
    let there = match sensor.occupied {
        Some(true) => words.say(DEVICE, "someoneThere"),
        Some(false) => words.say(DEVICE, "empty"),
        None => "",
    };
    sensor
        .temperature_c
        .map(|celsius| degrees(celsius, words, numbers))
        .into_iter()
        .chain((!there.is_empty()).then(|| there.to_owned()))
        .collect::<Vec<_>>()
        .join(crate::rows::DOT)
}

/// What a device's row says of what net tells: the mark it wears and the
/// word it's found by, what its side says in place of its signal, and
/// what its note says ahead of how it's on the network.
pub struct Row {
    pub glyph: &'static str,
    pub keyword: &'static str,
    pub side: Vec<Value>,
    pub note: Vec<Value>,
}

/// What a row says where net reads the device over its own interface:
/// a thermostat's temperature and what it's doing at its side, and what
/// it's set to and the humidity first in its note; a TV's power at its
/// side, and the app on its screen first in its note. One that didn't
/// answer net's last ask says so at its side, and its note says when it
/// last read before what it read then, so an old figure is never taken
/// for now. None for a device net reads nothing of.
pub fn row(said: Option<&net::Device>, words: &Words, numbers: &Numbers) -> Option<Row> {
    let said = said?;
    let say = |word| json!({"said": words.say(DEVICE, word)});
    let item = |said: String| json!({"said": said});
    if let Some(thermostat) = &said.thermostat {
        let now = thermostat
            .temperature_c
            .map_or_else(String::new, |celsius| degrees(celsius, words, numbers));
        let figures = [
            item(set_to(thermostat, words, numbers)),
            item(humidity(thermostat, words, numbers)),
        ];
        let (side, note) = if thermostat.answering {
            (
                vec![item(now), item(running(thermostat, words).to_owned())],
                figures.to_vec(),
            )
        } else {
            let read = thermostat
                .read_at
                .map(|at| time::said(at * 1000, Form::Came, words.say(DEVICE, "read")));
            (
                vec![say("notAnswering")],
                read.into_iter().chain([item(now)]).chain(figures).collect(),
            )
        };
        return Some(Row {
            glyph: "thermostat",
            keyword: "thermostat",
            side,
            note,
        });
    }
    let television = said.television.as_ref()?;
    let side = if television.answering {
        item(power(television, words).to_owned())
    } else {
        say("notAnswering")
    };
    Some(Row {
        glyph: "television",
        keyword: "television",
        side: vec![side],
        note: television
            .showing()
            .map(|app| item(app.to_owned()))
            .into_iter()
            .collect(),
    })
}

/// A TV's power: on, or in standby; nothing where it didn't say.
pub fn power<'a>(television: &Television, words: &'a Words) -> &'a str {
    match television.power.as_deref() {
        Some("on") => words.say(DEVICE, "on"),
        Some("standby") => words.say(DEVICE, "standby"),
        _ => "",
    }
}

#[cfg(test)]
#[path = "told_tests.rs"]
mod tests;
