//! A thermostat's block on its device's page (device.rs): what the house
//! is now, what it's doing, what it's set to and each room sensor, in °C
//! to a tenth; one that is silent says so, and when it last read, above
//! the figures it read then.

use terminal_kit::Pen;
use terminal_kit::layout::Room;

use super::ago;
use super::device::known_facts;
use crate::model::Thermostat;

/// A temperature as Joel reads it: Celsius to a tenth.
fn degrees(celsius: f64) -> String {
    format!("{celsius:.1}°C")
}

/// What it's set to do, in a few words: its mode and the set point that
/// mode holds to.
fn set_to(thermostat: &Thermostat) -> Option<String> {
    let mode = thermostat.mode.as_deref()?;
    let to = |point: Option<f64>| point.map(|point| format!(" to {}", degrees(point)));
    Some(match mode {
        "heat" | "cool" => format!("{mode}{}", to(thermostat.target_c).unwrap_or_default()),
        "auto" => match (thermostat.heat_below_c, thermostat.cool_above_c) {
            (Some(heat), Some(cool)) => {
                format!(
                    "auto, heats below {}, cools above {}",
                    degrees(heat),
                    degrees(cool)
                )
            }
            _ => "auto".to_owned(),
        },
        other => other.to_owned(),
    })
}

/// The thermostat's block, its label first.
pub fn block(thermostat: &Thermostat, now: u64, pen: &Pen, room: Room) -> Vec<String> {
    let silent = (!thermostat.answering).then(|| match thermostat.read_at {
        Some(read) => format!("{}, not answering now", ago(now, read)),
        None => "never, not answering now".to_owned(),
    });
    let here = thermostat.temperature_c.map(|celsius| {
        let humidity = thermostat
            .humidity
            .map(|humidity| format!(", {humidity:.0}% humidity"))
            .unwrap_or_default();
        format!("{}{humidity}", degrees(celsius))
    });
    let set = set_to(thermostat);
    let sensors: Vec<(String, Option<String>)> = thermostat
        .sensors
        .iter()
        .map(|sensor| {
            let there = match sensor.occupied {
                Some(true) => ", someone there",
                Some(false) => ", empty",
                None => "",
            };
            let said = sensor
                .temperature_c
                .map(|celsius| format!("{}{there}", degrees(celsius)));
            (sensor.name.clone(), said)
        })
        .collect();
    let mut facts = vec![
        ("read", silent.as_deref()),
        ("now", here.as_deref()),
        ("doing", thermostat.running.as_deref()),
        ("set to", set.as_deref()),
    ];
    facts.extend(
        sensors
            .iter()
            .map(|(name, said)| (name.as_str(), said.as_deref())),
    );
    let mut block = vec![pen.label("thermostat")];
    block.extend(known_facts(&facts, pen, room));
    block
}

#[cfg(test)]
#[path = "thermostat_tests.rs"]
mod tests;
