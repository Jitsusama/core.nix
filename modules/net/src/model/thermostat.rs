//! What a thermostat says, as the record keeps it on its device: what the
//! house is now, what it's set to, and each room sensor it reports, in °C
//! whatever its own screen shows, read over `HomeKit` (src/homekit/).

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
}

/// A sensor in another room the thermostat reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoomSensor {
    pub name: String,
    pub temperature_c: Option<f64>,
    /// Whether someone is there, where it senses that.
    pub occupied: Option<bool>,
}
