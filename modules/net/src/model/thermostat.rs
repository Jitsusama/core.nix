//! What a thermostat says, as the record keeps it on its device: what the
//! house is now, what it's set to, and each room sensor it reports, in °C
//! whatever its own screen shows, read over `HomeKit` (src/homekit/), and
//! what its last day says, worked out from net's own readings
//! (src/history.rs).

use serde::{Deserialize, Serialize};

/// A thermostat's own figures, on a device with the thermostat role.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Thermostat {
    /// Whether it answered this minute; one heard before keeps its last
    /// reading, said with `read_at`, while it's silent.
    pub answering: bool,
    /// When the figures were read: this minute while it answers.
    pub read_at: Option<u64>,
    pub temperature_c: Option<f64>,
    /// Relative humidity, in percent.
    pub humidity: Option<f64>,
    /// What it's doing this moment: idle, heating or cooling.
    pub running: Option<String>,
    /// What it's set to do: off, heat, cool or auto.
    pub mode: Option<String>,
    /// What it holds the house to while heating or cooling.
    pub target_c: Option<f64>,
    /// In auto, the temperature it heats below and the one it cools above.
    pub heat_below_c: Option<f64>,
    pub cool_above_c: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sensors: Vec<RoomSensor>,
    /// What its last day says, left out until net has read it before this
    /// minute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<Day>,
}

/// A thermostat's last day, from the readings net kept of it each minute
/// and the one now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    /// How far back its readings reach: a day, or less while net has read
    /// it for less.
    pub over_s: u64,
    /// The house's lowest and highest temperature, in °C, and when.
    pub temperature_c: Option<Span>,
    /// The lowest and highest relative humidity, in percent, and when.
    pub humidity: Option<Span>,
    /// How long it heated and cooled: a reading counts until the next,
    /// at most two minutes, so time net didn't see isn't counted.
    pub heating_s: u64,
    pub cooling_s: u64,
    /// Each setting it held, longest first, counted as heating is.
    pub settings: Vec<Held>,
}

/// A figure's lowest and highest over the day, each the first time it
/// read so.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Span {
    pub low: f64,
    pub low_at: u64,
    pub high: f64,
    pub high_at: u64,
}

/// A setting a thermostat held, its mode and the set points that mode
/// holds to, as its own figures name them, and for how long.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Held {
    pub mode: Option<String>,
    pub target_c: Option<f64>,
    pub heat_below_c: Option<f64>,
    pub cool_above_c: Option<f64>,
    pub held_s: u64,
}

/// A sensor in another room the thermostat reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoomSensor {
    pub name: String,
    pub temperature_c: Option<f64>,
    /// Whether someone is there, where it senses that.
    pub occupied: Option<bool>,
}
