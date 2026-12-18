//! What Home shows a person: every device in the house as a line, and one
//! in full, its controls first, then what it says now, then where it is
//! on the network. Each is a function of the record, the time now, a pen
//! and the room, as the network's views are (../views).

use terminal_kit::layout::{self, Align, ITEMS, Room};
use terminal_kit::{Pen, time};

use super::{Control, Kind, Place, away, entry, ink_low, line, places, word};
use crate::history::DAY;
use crate::model::{Day, Device, Held, Network, Printer, Span, Television, Thermostat};

/// When `then` was, for a person: `4 s ago`.
fn ago(now: u64, then: u64) -> String {
    format!("{} ago", time::span(now.saturating_sub(then)))
}

/// A temperature as Joel reads it: Celsius to a tenth.
fn degrees(celsius: f64) -> String {
    format!("{celsius:.1}°C")
}

/// When what a place says was read, and whether it's answering now.
pub(super) fn read(place: &Place, now: u64) -> String {
    match (place.answering, place.read_at) {
        (true, Some(at)) => ago(now, at),
        (false, Some(at)) => format!("{}, not answering now", ago(now, at)),
        (_, None) => "not answering".to_owned(),
    }
}

/// What a thermostat says the house is now, and what it's doing.
fn thermostat_now(thermostat: &Thermostat) -> String {
    let here = thermostat.temperature_c.map(degrees);
    [here, thermostat.running.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a TV says now: its power, and the app on its screen while it
/// answers, since an old answer's app isn't on it now.
fn television_now(television: &Television) -> String {
    if !television.answering {
        return "not answering as a TV".to_owned();
    }
    let power = television.power.clone();
    let app = television.app.as_ref().map(|app| app.name.clone());
    [power, app]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
}

/// What a printer is doing, then each cartridge it judges low: `ready,
/// black ink low`.
fn printer_now(printer: &Printer) -> String {
    let low = printer
        .ink
        .iter()
        .filter(|ink| ink_low(ink))
        .map(|ink| format!("{} ink low", ink.colour));
    printer
        .state
        .iter()
        .cloned()
        .chain(low)
        .collect::<Vec<_>>()
        .join(", ")
}

/// A printer's figures: what it's doing, each cartridge and what's left in
/// it, the pages it has printed, and what it is.
fn printer_figures(printer: &Printer, model: Option<&str>) -> Vec<(String, Option<String>)> {
    let mut figures = vec![("doing".to_owned(), Some(printer.state.join(", ")))];
    figures.extend(printer.ink.iter().map(|ink| {
        let left = ink.left_percent.map(|n| format!("{n}% left"));
        let said = [left, ink.state.clone()].into_iter().flatten();
        let said = said.collect::<Vec<_>>().join(", ");
        let said = Some(said).filter(|said| !said.is_empty());
        (format!("{} ink", ink.colour), said)
    }));
    let pages = printer.pages.as_ref().map(ToString::to_string);
    figures.push(("pages printed".to_owned(), pages));
    figures.push(("model".to_owned(), model.map(str::to_owned)));
    figures
}

/// What a control stands at now, in a few words.
fn standing(control: &Control) -> Option<String> {
    match control {
        Control::Choice { now, .. } => now.clone(),
        Control::Number { now, unit, .. } => now.map(|value| match *unit {
            "°C" => degrees(value),
            other => format!("{value} {other}"),
        }),
        Control::Keys { .. } => None,
        Control::Apps { apps, now, .. } => now.as_ref().map(|id| {
            let app = apps.iter().find(|app| &app.id == id);
            app.map_or_else(|| id.clone(), |app| app.name.clone())
        }),
    }
}

/// What a thermostat is set to, by the controls its mode holds to.
fn set_to(place: &Place) -> String {
    let at = |name: &str| {
        place
            .controls
            .iter()
            .find(|control| matches!(control, Control::Number { name: its, .. } if *its == name))
            .and_then(standing)
    };
    let mode = place.controls.iter().find_map(|control| match control {
        Control::Choice {
            name: "mode", now, ..
        } => now.clone(),
        _ => None,
    });
    match (mode.as_deref(), at("heat"), at("cool")) {
        (Some("auto"), Some(heat), Some(cool)) => format!("auto, {heat} to {cool}"),
        (Some(mode @ "heat"), Some(heat), _) => format!("{mode} to {heat}"),
        (Some(mode @ "cool"), _, Some(cool)) => format!("{mode} to {cool}"),
        (Some(mode), _, _) => mode.to_owned(),
        (None, _, _) => String::new(),
    }
}

/// `home devices`'s columns, and the order they give way in.
const DEVICES: [(&str, Align); 5] = [
    ("device", Align::Left),
    ("is", Align::Left),
    ("now", Align::Left),
    ("set to", Align::Left),
    ("read", Align::Right),
];
const DEVICES_GIVE_WAY: [usize; 3] = [4, 1, 3];

/// `home devices`: every device in the house as a line of a table, those
/// on the network first, then each game console away from it, saying when
/// it was last on where it's read.
pub fn devices(network: &Network, now: u64, pen: &Pen, room: Room) -> String {
    let mut rows: Vec<Vec<String>> = places(network)
        .iter()
        .map(|(place, device)| {
            let said = match (&device.thermostat, &device.television) {
                (Some(thermostat), _) => thermostat_now(thermostat),
                (None, Some(television)) => television_now(television),
                (None, None) if place.kind == Kind::GameConsole => "on".to_owned(),
                (None, None) => device
                    .printer
                    .as_ref()
                    .map_or_else(String::new, printer_now),
            };
            vec![
                place.name.to_owned(),
                place.kind.word().to_owned(),
                said,
                set_to(place),
                read(place, now),
            ]
        })
        .collect();
    rows.extend(away(network).iter().map(|(place, _)| {
        let last = place
            .last_on
            .map_or_else(String::new, |at| format!("last on {}", ago(now, at)));
        vec![
            place.name.to_owned(),
            place.kind.word().to_owned(),
            "away".to_owned(),
            String::new(),
            last,
        ]
    }));
    let locks = super::locks::places(network);
    rows.extend(
        locks
            .iter()
            .map(|(place, lock)| super::locks::line(place, lock, now)),
    );
    if rows.is_empty() {
        return layout::joined(vec![vec![
            pen.voice("No device in the house is known yet."),
            pen.voice("A thermostat joins once paired, and a TV once it answers."),
            pen.voice("A game console joins once eero has seen it on the network."),
        ]]);
    }
    layout::joined(vec![layout::table_in(
        &DEVICES,
        &rows,
        pen,
        room,
        &DEVICES_GIVE_WAY,
    )])
}

/// Facts with a value, each beside its label; a figure the device doesn't
/// give is left out rather than said as unknown.
pub(super) fn known(facts: &[(&str, Option<&str>)], pen: &Pen, room: Room) -> Vec<String> {
    let known: Vec<(&str, Option<&str>)> = facts
        .iter()
        .filter(|(_, value)| value.is_some())
        .copied()
        .collect();
    layout::facts(&known, "unknown", pen, room)
}

/// Each control: where it stands, then what it takes; keys, which stand
/// nowhere, by what each presses; and a TV's apps by their names, or,
/// while it has answered as none, by the line that asks it which it has,
/// naming it by `called`, the word that finds it again.
fn controls(place: &Place, called: &str, pen: &Pen, room: Room) -> Vec<String> {
    let said: Vec<(&str, String)> = place
        .controls
        .iter()
        .map(|control| {
            let now = standing(control).unwrap_or_else(|| "not said".to_owned());
            match control {
                Control::Keys { name, keys } => (*name, keys.join(", ")),
                Control::Apps { name, apps, .. } => {
                    let names: Vec<&str> = apps.iter().map(|app| app.name.as_str()).collect();
                    let has = if names.is_empty() {
                        format!("home devices {called} apps")
                    } else {
                        names.join(", ")
                    };
                    match standing(control) {
                        Some(app) => (*name, format!("{app}{ITEMS}{has}")),
                        None => (*name, has),
                    }
                }
                Control::Choice { name, choices, .. } => {
                    (*name, format!("{now}{ITEMS}{}", choices.join(", ")))
                }
                Control::Number {
                    name,
                    least,
                    most,
                    step,
                    ..
                } => (
                    *name,
                    format!(
                        "{now}{ITEMS}{} to {}, by {step}",
                        degrees(*least),
                        degrees(*most)
                    ),
                ),
            }
        })
        .collect();
    let facts: Vec<(&str, Option<&str>)> = said
        .iter()
        .map(|(name, value)| (*name, Some(value.as_str())))
        .collect();
    let mut block = vec![pen.label("controls")];
    block.extend(layout::facts(&facts, "unknown", pen, room));
    block
}

/// A thermostat's figures beyond its controls: the house now, what it's
/// doing and each room sensor.
fn thermostat_figures(thermostat: &Thermostat) -> Vec<(String, Option<String>)> {
    let here = thermostat.temperature_c.map(|celsius| {
        let humidity = thermostat
            .humidity
            .map(|humidity| format!(", {humidity:.0}% humidity"))
            .unwrap_or_default();
        format!("{}{humidity}", degrees(celsius))
    });
    let mut figures = vec![
        ("temperature".to_owned(), here),
        ("doing".to_owned(), thermostat.running.clone()),
    ];
    figures.extend(thermostat.sensors.iter().map(|sensor| {
        let there = match sensor.occupied {
            Some(true) => ", someone there",
            Some(false) => ", empty",
            None => "",
        };
        let said = sensor
            .temperature_c
            .map(|celsius| format!("{}{there}", degrees(celsius)));
        (sensor.name.clone(), said)
    }));
    figures
}

/// How long something lasted, for a person, or `not at all`.
fn lasted(seconds: u64) -> String {
    if seconds == 0 {
        return "not at all".to_owned();
    }
    time::span(seconds)
}

/// A figure's day, its lowest then its highest, each with how long ago it
/// first read so: `lowest 19.8°C 9 h ago, highest 22.4°C 2 h ago`.
fn ranged(span: &Span, now: u64, said: impl Fn(f64) -> String) -> String {
    format!(
        "lowest {} {}, highest {} {}",
        said(span.low),
        ago(now, span.low_at),
        said(span.high),
        ago(now, span.high_at)
    )
}

/// A setting it held, as `set_to` words what it's set to now, and for how
/// long: `heat to 21.0°C for 18 h`.
fn held(held: &Held) -> String {
    let point = |point: Option<f64>| point.map_or_else(|| "not said".to_owned(), degrees);
    let setting = match held.mode.as_deref() {
        Some(mode @ ("heat" | "cool")) => format!("{mode} to {}", point(held.target_c)),
        Some("auto") => format!(
            "auto, {} to {}",
            point(held.heat_below_c),
            point(held.cool_above_c)
        ),
        Some(mode) => mode.to_owned(),
        None => "no mode said".to_owned(),
    };
    format!("{setting} for {}", time::span(held.held_s))
}

/// How long net has been reading the house that it can say a day of, from
/// five minutes short of a day, since the day file reaches back a day at
/// most and a minute or two can be missed: within that it's a day.
const ALMOST_A_DAY: u64 = DAY - 5 * 60;

/// A thermostat's last day, from net's own readings: how far back they
/// reach, its temperature's and humidity's lowest and highest, how long
/// it heated and cooled, and each setting it held, longest first.
fn day_block(day: &Day, now: u64, pen: &Pen, room: Room) -> Vec<String> {
    let over = if day.over_s >= ALMOST_A_DAY {
        "the last day".to_owned()
    } else {
        format!("the last {}", time::span(day.over_s))
    };
    let temperature = day
        .temperature_c
        .as_ref()
        .map(|span| ranged(span, now, degrees));
    let humidity =
        (day.humidity.as_ref()).map(|span| ranged(span, now, |humidity| format!("{humidity:.0}%")));
    let heating = lasted(day.heating_s);
    let cooling = lasted(day.cooling_s);
    let settings: Vec<String> = day.settings.iter().map(held).collect();
    let mut facts = vec![
        ("over", Some(over.as_str())),
        ("temperature", temperature.as_deref()),
        ("humidity", humidity.as_deref()),
        ("heating", Some(heating.as_str())),
        ("cooling", Some(cooling.as_str())),
    ];
    facts.extend(settings.iter().map(|said| ("held", Some(said.as_str()))));
    let mut block = vec![pen.label("day")];
    block.extend(known(&facts, pen, room));
    block
}

/// `home devices NAME`: its controls first, then what it says now, then a
/// thermostat's day, then where it is on the network.
pub fn device(
    network: &Network,
    place: &Place,
    device: &Device,
    now: u64,
    pen: &Pen,
    room: Room,
) -> String {
    let mut blocks = vec![vec![format!(
        "{}{}",
        pen.title(place.name),
        pen.role("muted", &format!("{ITEMS}{}", place.kind.word()))
    )]];
    let called = word(network, device);
    let mut figures = match (place.kind, &device.thermostat, &device.television) {
        (Kind::Thermostat, Some(thermostat), _) => {
            blocks.push(controls(place, &called, pen, room));
            thermostat_figures(thermostat)
        }
        (Kind::Television, _, Some(television)) => {
            blocks.push(controls(place, &called, pen, room));
            // Its power stands among its controls; what's on is a figure.
            let app = television
                .app
                .as_ref()
                .filter(|_| television.answering)
                .map(|app| app.name.clone());
            vec![("on screen".to_owned(), app)]
        }
        // An Apple TV says nothing of itself but what it is; its power is
        // asked only as it's set.
        (Kind::Television, _, None) => {
            blocks.push(controls(place, &called, pen, room));
            vec![("model".to_owned(), device.model.clone())]
        }
        // A console holds no control: it says only that it's on, and what
        // it is.
        (Kind::GameConsole, _, _) => vec![
            ("doing".to_owned(), Some("on".to_owned())),
            ("model".to_owned(), device.model.clone()),
        ],
        // A printer holds no control yet: printing waits on Joel's yes.
        (Kind::Printer, _, _) => device.printer.as_ref().map_or_else(Vec::new, |printer| {
            printer_figures(printer, device.model.as_deref())
        }),
        _ => Vec::new(),
    };
    figures.push(("read".to_owned(), Some(read(place, now))));
    let facts: Vec<(&str, Option<&str>)> = figures
        .iter()
        .map(|(label, value)| (label.as_str(), value.as_deref()))
        .collect();
    let mut block = vec![pen.label("now")];
    block.extend(known(&facts, pen, room));
    blocks.push(block);
    let day = device
        .thermostat
        .as_ref()
        .and_then(|thermostat| thermostat.day.as_ref());
    if let (Kind::Thermostat, Some(day)) = (place.kind, day) {
        blocks.push(day_block(day, now, pen, room));
    }
    let shown = entry(network, device);
    let address = device.addresses.first().map(String::as_str);
    let mut block = vec![pen.label("network")];
    block.extend(known(
        &[("address", address), ("its entry", Some(shown.as_str()))],
        pen,
        room,
    ));
    blocks.push(block);
    layout::joined(blocks)
}

/// The block a device's page on the network ends its own figures with,
/// where the device is in the house: the line that shows its place, its
/// controls first; none for one only on the network.
pub fn place_block(
    network: &Network,
    device: &Device,
    pen: &Pen,
    room: Room,
) -> Option<Vec<String>> {
    let shown = line(network, device)?;
    let mut block = vec![pen.label("home")];
    block.extend(known(&[("its place", Some(shown.as_str()))], pen, room));
    Some(block)
}
