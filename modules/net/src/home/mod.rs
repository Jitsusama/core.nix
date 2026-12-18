//! Home: each device in the house by what it is, with the controls made
//! for it and the figures it gives, drawn from net's record alone, as the
//! network's views are (../views). The network keeps what is about the
//! network: links, addresses and traffic. Home keeps what a device is for:
//! a thermostat's mode and set points, a TV's power, keys and apps, whether
//! a game console is here or away, a printer's ink and pages. Each place
//! names its device's id, its entry on the network, so the two link both
//! ways.
//!
//! A control is declared rather than drawn by hand: its kind, its bounds,
//! its choices or the keys it presses, and where it stands now, so the
//! command line, the launcher and the page each draw it alike from the one
//! declaration.
//!
//! ```text
//! home devices [NAME]              each device in the house, or one in full
//! home devices NAME mode WORD      set a thermostat's mode (homekit/)
//! home devices NAME heat|cool °C   set a thermostat's set point (homekit/)
//! home devices NAME read [history] ask a thermostat or lock now; a lock's log
//! home devices NAME pair|forget    pair a HomeKit accessory or Apple TV; unpair an accessory
//! home devices NAME press KEY      press a key on a TV's or Apple TV's remote
//! home devices NAME apps ...       a TV's apps, or open or close one; an Apple TV's, or open one
//! home devices NAME wake           wake a TV from standby
//! home devices NAME power WORD     set a TV or Apple TV on or to standby
//! home devices NAME lock|unlock    throw or draw a lock's bolt (locks.rs)
//! home devices NAME set WHAT VALUE set a lock's auto-lock or beeps (locks.rs)
//! ```
//!
//! The same commands answer as `net home`, so the network's help leads
//! here, and as `home`, the name net is installed under beside its own.
//!
//! The daemon serves the house to the launcher as ready rows too
//! (`rows.rs`), each control's values and a TV's keys a row whose ask it
//! takes (`act.rs`), in the launcher's own words (`words.rs`). A typed act
//! this process can't make itself, as in a fenced session, is asked of the
//! daemon as a row's is (`through.rs`); an unlock it takes only from
//! beside it, never from inside a fence (`fence.rs`).

pub mod act;
mod commands;
mod fence;
pub mod locks;
mod locks_history;
pub mod rows;
pub mod through;
pub mod told;
mod views;
pub mod words;

pub use commands::help;
pub use views::{device, devices, place_block};

use serde::Serialize;
use serde_json::{Value, json};
use terminal_kit::failure::shell_word;

use crate::companion;
use crate::homekit::thermostat::Mode;
use crate::homekit::{COLDEST, HOTTEST};
use crate::model::{Device, Ink, Network, Offline, Role, ScreenApp};
use crate::views::answered;

/// How far a set point moves at a step, in °C: half a degree, as a
/// thermostat's own buttons move it. A tenth typed is taken too.
pub const DEGREE_STEP: f64 = 0.5;

/// What a device in the house is, which decides the controls it's given.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Thermostat,
    Television,
    /// A device made for playing games, on the network or away from it,
    /// with no control yet: a Switch or a Steam Deck says only whether
    /// it's here.
    GameConsole,
    /// A printer, with no control yet: it says what it's doing, its ink
    /// and the pages it has printed, read from its own pages (hp).
    /// Printing or changing a setting waits on Joel's yes.
    Printer,
    /// A door lock, reached over Bluetooth rather than the network.
    Lock,
}

impl Kind {
    /// What a person calls it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Thermostat => "thermostat",
            Self::Television => "TV",
            Self::GameConsole => "game console",
            Self::Printer => "printer",
            Self::Lock => "lock",
        }
    }
}

/// One control of a device, declared: its name, what it takes, and where
/// it stands now, none where the device didn't say.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Control {
    /// One of a few words, as a thermostat's mode is.
    Choice {
        name: &'static str,
        choices: Vec<&'static str>,
        now: Option<String>,
    },
    /// A number from `least` to `most`, moved by `step`, in `unit`.
    Number {
        name: &'static str,
        least: f64,
        most: f64,
        step: f64,
        unit: &'static str,
        now: Option<f64>,
    },
    /// Keys pressed rather than set, as a TV's volume is: it says no level
    /// back, so nothing stands now.
    Keys {
        name: &'static str,
        keys: Vec<&'static str>,
    },
    /// Apps opened and closed, of those a TV owned to having, each by its
    /// id and the name `apps.txt` gives it, and the one on its screen now.
    Apps {
        name: &'static str,
        apps: Vec<ScreenApp>,
        now: Option<String>,
    },
}

/// The words a TV's power is set to, as it says them itself.
pub const POWER: [&str; 2] = ["on", "standby"];

/// A TV's keys, by the control each is in, as `press` names them
/// (src/television/mod.rs's `KEYS`, with power set rather than pressed).
const TELEVISION_KEYS: [(&str, &[&str]); 3] = [
    ("volume", &["volume-down", "mute", "volume-up"]),
    (
        "remote",
        &[
            "up", "down", "left", "right", "ok", "back", "home", "play", "pause",
        ],
    ),
    ("input", &["source"]),
];

/// An Apple TV's keys, by the control each is in, as its `press` names
/// them (src/companion/remote.rs's `KEYS`): its remote has no mute and no
/// source, and its power is set rather than pressed, as a TV's is.
const APPLE_TV_KEYS: [(&str, &[&str]); 2] = [
    ("volume", &["volume-down", "volume-up"]),
    (
        "remote",
        &[
            "up", "down", "left", "right", "ok", "back", "home", "play", "pause",
        ],
    ),
];

/// Its keys as the controls that press them.
fn keys(declared: &[(&'static str, &[&'static str])]) -> impl Iterator<Item = Control> {
    declared.iter().map(|&(name, keys)| Control::Keys {
        name,
        keys: keys.to_vec(),
    })
}

/// A device in the house, as Home shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Place<'a> {
    /// The device's id in net's record, its entry on the network.
    pub device: &'a str,
    pub name: &'a str,
    pub kind: Kind,
    /// Whether it answered this minute; one silent keeps what it last said.
    /// A game console is never asked, so it answers while it's on the
    /// network, and one away answers nothing.
    pub answering: bool,
    /// When what it says was read.
    pub read_at: Option<u64>,
    pub controls: Vec<Control>,
    /// Whether it's away from the network, as a game console put away is,
    /// kept in the record's `offline` rather than among its devices.
    pub away: bool,
    /// When one away was last on the network, as its source saw it.
    pub last_on: Option<u64>,
}

/// The device as a place in the house, a thermostat, a TV or an Apple
/// TV, a game console or a printer, or none for one that is only on the network, as
/// an eero or a laptop is.
#[must_use]
pub fn place(device: &Device) -> Option<Place<'_>> {
    let (kind, answering, read_at, controls) = if let Some(thermostat) = &device.thermostat {
        // A set point is the auto range's end, or the one target while the
        // mode is its own, as homekit's writes put it.
        let point = |name, end: Option<f64>| Control::Number {
            name,
            least: COLDEST,
            most: HOTTEST,
            step: DEGREE_STEP,
            unit: "°C",
            now: thermostat
                .target_c
                .filter(|_| thermostat.mode.as_deref() == Some(name))
                .or(end),
        };
        let controls = vec![
            Control::Choice {
                name: "mode",
                choices: Mode::ALL.map(Mode::word).to_vec(),
                now: thermostat.mode.clone(),
            },
            point("heat", thermostat.heat_below_c),
            point("cool", thermostat.cool_above_c),
        ];
        (
            Kind::Thermostat,
            thermostat.answering,
            thermostat.read_at,
            controls,
        )
    } else if let Some(television) = &device.television {
        let mut controls = vec![Control::Choice {
            name: "power",
            choices: POWER.to_vec(),
            now: television.power.clone().filter(|_| television.answering),
        }];
        // What's on screen stands only while the TV answers, as its power.
        controls.push(Control::Apps {
            name: "apps",
            apps: television.apps.clone(),
            now: (television.app.as_ref())
                .filter(|_| television.answering)
                .map(|app| app.id.clone()),
        });
        controls.extend(keys(&TELEVISION_KEYS));
        (
            Kind::Television,
            television.answering,
            device.read_at,
            controls,
        )
    } else if companion::is_apple_tv(device) {
        // It answered AirPlay this minute, or it wouldn't be one. Its power
        // is asked only as it's set, so none stands now; its apps are asked
        // only as they're listed, so its rows hold none.
        let mut controls = vec![Control::Choice {
            name: "power",
            choices: POWER.to_vec(),
            now: None,
        }];
        controls.extend(keys(&APPLE_TV_KEYS));
        (Kind::Television, true, device.read_at, controls)
    } else if device.roles.contains(&Role::GameConsole) {
        (Kind::GameConsole, true, device.read_at, Vec::new())
    } else if device.roles.contains(&Role::Printer) {
        // A printer's block is there only where it answered this minute.
        let answering = device.printer.is_some();
        (Kind::Printer, answering, device.read_at, Vec::new())
    } else {
        return None;
    };
    Some(Place {
        device: &device.id,
        name: &device.name,
        kind,
        answering,
        read_at,
        controls,
        away: false,
        last_on: None,
    })
}

/// Every device in the house on the network, in the record's order.
#[must_use]
pub fn places(network: &Network) -> Vec<(Place<'_>, &Device)> {
    network
        .devices
        .iter()
        .filter_map(|device| place(device).map(|place| (place, device)))
        .collect()
}

/// Every game console away from the network, in the record's order, each
/// with when it was last on, so one put away reads as away rather than
/// gone (src/model/offline.rs). One a device on the network holds
/// (`Offline::held_by`) is on, whatever eero's list of those off still
/// says. eero's fold drops one an eero device holds, and one listed
/// twice, where the record is made; this also hides one held by a device
/// another source names, which the fold never sees. The holder needn't
/// be a place, so on a doubt a console is hidden rather than listed
/// twice.
#[must_use]
pub fn away(network: &Network) -> Vec<(Place<'_>, &Offline)> {
    network
        .offline
        .iter()
        .filter(|off| off.roles.contains(&Role::GameConsole))
        .filter(|off| {
            !network
                .devices
                .iter()
                .any(|device| off.held_by(&device.id, &device.macs))
        })
        .map(|off| {
            let place = Place {
                device: &off.id,
                name: &off.name,
                kind: Kind::GameConsole,
                answering: false,
                read_at: None,
                controls: Vec::new(),
                away: true,
                last_on: off.since,
            };
            (place, off)
        })
        .collect()
}

/// The line that shows `device`'s place in the house, or none for a
/// device only on the network: the network's page and answer name it, as
/// a place names its entry on the network, so each leads to the other.
/// Each names the device by the word that finds it again
/// (`views::naming`), its name where that's safe and its id where not,
/// so a line an agent keeps and runs whole later reaches this device
/// alone.
#[must_use]
pub fn line(network: &Network, device: &Device) -> Option<String> {
    place(device).map(|_| format!("home devices {}", word(network, device)))
}

/// The line that shows `device`'s entry on the network.
fn entry(network: &Network, device: &Device) -> String {
    format!("net devices {}", word(network, device))
}

/// The word a line names `device` by, quoted for a shell.
fn word(network: &Network, device: &Device) -> String {
    shell_word(&crate::views::naming(network, device)).into_owned()
}

/// A place as an answer says it: the place, then the figures its device
/// gives in the record's own shape, under the name of its kind, then the
/// line that shows its entry on the network.
fn said(network: &Network, place: &Place, device: &Device) -> Value {
    let mut answer = json!(place);
    let figures = match place.kind {
        Kind::Thermostat => json!(device.thermostat),
        Kind::Television => device.television.as_ref().map_or_else(
            || made(device.vendor.as_deref(), device.model.as_deref()),
            |television| json!(television),
        ),
        Kind::GameConsole => made(device.vendor.as_deref(), device.model.as_deref()),
        Kind::Printer => json!(device.printer),
        Kind::Lock => Value::Null,
    };
    answer["figures"] = figures;
    answer["network"] = json!(entry(network, device));
    answer
}

/// Whether a printer judges a cartridge low, as it says low or very low,
/// the one thing of a printer's both the rows and the views say to act on.
fn ink_low(ink: &Ink) -> bool {
    ink.state
        .as_deref()
        .is_some_and(|state| state.ends_with("low"))
}

/// A game console's or an Apple TV's figures: who made it and what model
/// it is, which is all the network says of one.
fn made(vendor: Option<&str>, model: Option<&str>) -> Value {
    json!({"vendor": vendor, "model": model})
}

/// A console away as an answer says it: the place, its figures, and no
/// line to its entry, since the network holds none for it while it's away.
fn said_away(place: &Place, off: &Offline) -> Value {
    let mut answer = json!(place);
    answer["figures"] = made(off.vendor.as_deref(), off.model.as_deref());
    answer["network"] = Value::Null;
    answer
}

/// `home devices --json`, as `net.home/1`: those on the network, then
/// those away from it.
pub fn devices_json(network: &Network) -> Value {
    let mut places: Vec<Value> = places(network)
        .iter()
        .map(|(place, device)| said(network, place, device))
        .collect();
    places.extend(
        away(network)
            .iter()
            .map(|(place, off)| said_away(place, off)),
    );
    places.extend(
        locks::places(network)
            .iter()
            .map(|(place, lock)| locks::said(place, lock)),
    );
    answered(json!({
        "schema": "net.home/1",
        "collected_at": network.collected_at,
        "devices": places,
    }))
}

/// `home devices NAME --json`, as `net.home-device/1`.
pub fn device_json(network: &Network, place: &Place, device: &Device) -> Value {
    answered(json!({
        "schema": "net.home-device/1",
        "collected_at": network.collected_at,
        "device": said(network, place, device),
    }))
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
