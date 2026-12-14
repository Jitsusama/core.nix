//! A thermostat as `HomeKit` describes it: the `/accessories` answer's
//! Thermostat service read into what it is now and what it's set to, its
//! room sensors beside it, and the writes that change a set point or the
//! mode. Every type is HAP's own short UUID (its chapter 8): Apple's long
//! form, `0000004A-0000-1000-8000-0026BB765291`, is read as its short `4A`.

use serde_json::{Value, json};

/// HAP's service and characteristic types used here.
mod kind {
    pub const THERMOSTAT: &str = "4A";
    pub const TEMPERATURE_SENSOR: &str = "8A";
    pub const OCCUPANCY_SENSOR: &str = "86";
    pub const NAME: &str = "23";
    pub const RUNNING: &str = "F";
    pub const MODE: &str = "33";
    pub const TEMPERATURE: &str = "11";
    pub const TARGET: &str = "35";
    pub const UNITS: &str = "36";
    pub const HUMIDITY: &str = "10";
    pub const COOL_ABOVE: &str = "D";
    pub const HEAT_BELOW: &str = "12";
    pub const OCCUPIED: &str = "71";
}

/// The suffix every type of Apple's own carries in its long form.
const APPLE: &str = "-0000-1000-8000-0026BB765291";

/// `type` as HAP's short form, in capitals and without leading zeros:
/// Apple's long form loses its suffix too, and a vendor's own long type
/// is kept whole.
fn short(kind: &str) -> String {
    let upper = kind.to_ascii_uppercase();
    let head = match upper.strip_suffix(APPLE) {
        Some(head) => head,
        None if !upper.contains('-') => upper.as_str(),
        None => return upper,
    };
    let trimmed = head.trim_start_matches('0');
    if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// What a thermostat is set to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Off,
    Heat,
    Cool,
    Auto,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Off, Mode::Heat, Mode::Cool, Mode::Auto];

    fn from_value(value: u64) -> Option<Mode> {
        Mode::ALL.get(usize::try_from(value).ok()?).copied()
    }

    pub fn value(self) -> u8 {
        match self {
            Mode::Off => 0,
            Mode::Heat => 1,
            Mode::Cool => 2,
            Mode::Auto => 3,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Mode::Off => "off",
            Mode::Heat => "heat",
            Mode::Cool => "cool",
            Mode::Auto => "auto",
        }
    }

    pub fn from_word(word: &str) -> Option<Mode> {
        Mode::ALL
            .into_iter()
            .find(|mode| mode.word().eq_ignore_ascii_case(word))
    }
}

/// What a thermostat is doing this moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Running {
    Idle,
    Heating,
    Cooling,
}

impl Running {
    pub fn word(self) -> &'static str {
        match self {
            Running::Idle => "idle",
            Running::Heating => "heating",
            Running::Cooling => "cooling",
        }
    }
}

/// A room sensor the thermostat reports: what it reads, and whether
/// someone is there.
#[derive(Debug, Clone, PartialEq)]
pub struct Sensor {
    pub name: String,
    pub temperature_c: Option<f64>,
    pub occupied: Option<bool>,
}

/// Where a characteristic is written: its accessory and instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct At {
    pub aid: u64,
    pub iid: u64,
}

/// A thermostat as `HomeKit` says it now.
#[derive(Debug, Clone, PartialEq)]
pub struct Thermostat {
    pub name: Option<String>,
    pub temperature_c: Option<f64>,
    pub humidity: Option<f64>,
    pub running: Option<Running>,
    pub mode: Option<Mode>,
    /// The one temperature it holds to while heating or cooling.
    pub target_c: Option<f64>,
    /// In auto, it heats below this and cools above the next.
    pub heat_below_c: Option<f64>,
    pub cool_above_c: Option<f64>,
    /// Whether it shows Fahrenheit on its own screen.
    pub fahrenheit: Option<bool>,
    pub sensors: Vec<Sensor>,
    /// Where its mode and set points are written.
    pub writes: Writes,
}

/// Where each thing a thermostat can be told is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Writes {
    pub mode: Option<At>,
    pub target: Option<At>,
    pub heat_below: Option<At>,
    pub cool_above: Option<At>,
}

/// A service's characteristics by short type: each one's value and where.
fn characteristics(aid: u64, service: &Value) -> Vec<(String, At, Value)> {
    service
        .get("characteristics")
        .and_then(Value::as_array)
        .map(|all| {
            all.iter()
                .filter_map(|one| {
                    let kind = short(one.get("type")?.as_str()?);
                    let iid = one.get("iid")?.as_u64()?;
                    let value = one.get("value").cloned().unwrap_or(Value::Null);
                    Some((kind, At { aid, iid }, value))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn services(accessory: &Value) -> impl Iterator<Item = (String, &Value)> {
    accessory
        .get("services")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|service| Some((short(service.get("type")?.as_str()?), service)))
}

/// The thermostat `/accessories` answers with, if one is there.
pub fn read(accessories: &Value) -> Option<Thermostat> {
    let all = accessories.get("accessories")?.as_array()?;
    let (aid, service) = all.iter().find_map(|accessory| {
        let aid = accessory.get("aid")?.as_u64()?;
        services(accessory)
            .find(|(kind, _)| kind == kind::THERMOSTAT)
            .map(|(_, service)| (aid, service))
    })?;
    let mut thermostat = Thermostat {
        name: None,
        temperature_c: None,
        humidity: None,
        running: None,
        mode: None,
        target_c: None,
        heat_below_c: None,
        cool_above_c: None,
        fahrenheit: None,
        sensors: Vec::new(),
        writes: Writes::default(),
    };
    for (kind, at, value) in characteristics(aid, service) {
        match kind.as_str() {
            kind::NAME => thermostat.name = value.as_str().map(str::to_owned),
            kind::TEMPERATURE => thermostat.temperature_c = value.as_f64(),
            kind::HUMIDITY => thermostat.humidity = value.as_f64(),
            kind::RUNNING => {
                thermostat.running = match value.as_u64() {
                    Some(0) => Some(Running::Idle),
                    Some(1) => Some(Running::Heating),
                    Some(2) => Some(Running::Cooling),
                    _ => None,
                };
            }
            kind::MODE => {
                thermostat.mode = value.as_u64().and_then(Mode::from_value);
                thermostat.writes.mode = Some(at);
            }
            kind::TARGET => {
                thermostat.target_c = value.as_f64();
                thermostat.writes.target = Some(at);
            }
            kind::HEAT_BELOW => {
                thermostat.heat_below_c = value.as_f64();
                thermostat.writes.heat_below = Some(at);
            }
            kind::COOL_ABOVE => {
                thermostat.cool_above_c = value.as_f64();
                thermostat.writes.cool_above = Some(at);
            }
            kind::UNITS => thermostat.fahrenheit = value.as_u64().map(|units| units == 1),
            _ => {}
        }
    }
    thermostat.sensors = all.iter().filter_map(sensor).collect();
    Some(thermostat)
}

/// A room sensor among the accessories: one with a temperature or
/// occupancy sensor and no thermostat of its own.
fn sensor(accessory: &Value) -> Option<Sensor> {
    let aid = accessory.get("aid")?.as_u64()?;
    let mut found = Sensor {
        name: String::new(),
        temperature_c: None,
        occupied: None,
    };
    let mut any = false;
    for (kind, service) in services(accessory) {
        if kind == kind::THERMOSTAT {
            return None;
        }
        for (characteristic, _, value) in characteristics(aid, service) {
            match (kind.as_str(), characteristic.as_str()) {
                (_, kind::NAME) if found.name.is_empty() => {
                    value
                        .as_str()
                        .unwrap_or_default()
                        .clone_into(&mut found.name);
                }
                (kind::TEMPERATURE_SENSOR, kind::TEMPERATURE) => {
                    found.temperature_c = value.as_f64();
                    any = true;
                }
                (kind::OCCUPANCY_SENSOR, kind::OCCUPIED) => {
                    found.occupied = value.as_u64().map(|occupied| occupied == 1);
                    any = true;
                }
                _ => {}
            }
        }
    }
    any.then_some(found)
}

/// The `/characteristics` body writing `value` at each `At`.
pub fn written(values: &[(At, Value)]) -> Value {
    json!({
        "characteristics": values
            .iter()
            .map(|(at, value)| json!({"aid": at.aid, "iid": at.iid, "value": value}))
            .collect::<Vec<_>>()
    })
}

#[cfg(test)]
#[path = "thermostat_tests.rs"]
mod tests;
