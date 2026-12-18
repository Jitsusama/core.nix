//! Home's rows, as net's daemon serves them to the launcher in the
//! ready-row form (../ready-rows): a row for each device in the house, a
//! row inside it for each control it declares, and inside each control a
//! row for each value it may be set to, whose ask the daemon takes
//! (src/home/act.rs); and a row for each key a TV's rows press, its volume
//! up and down, play and pause, the rest of its remote waiting for a
//! surface of the launcher's own. A value or a key found from outside says
//! whose it is in its note, and every row is a thing of its own, which the
//! launcher keys it by, so no two devices share one. Every word is the
//! launcher's own, handed to the daemon (src/home/words.rs), and no row
//! reads the clock: when a device was read goes as a time the shell words.

use serde_json::{Value, json};

use super::act::{ASK, PRESSED};
use super::words::Words;
use super::{Control, Kind, POWER, Place, away, ink_low, places};
use crate::model::{Day, Device, Held, Network, Offline, Printer, ScreenApp};
use crate::television::apps::plain_id;

/// The place Home's rows are in, as the launcher watches it.
pub const PLACE: &str = "home";

/// The verb a value's row sets its control to.
const SET: &str = "verb:home-set";

/// The verbs an app's row opens and closes it by, and the thing its
/// TV's Apps row is.
const OPEN: &str = "verb:home-open";
const CLOSE: &str = "verb:home-close";
const APPS: &str = "home:apps";

/// The verb a key's row presses it by, each as the launcher's media and
/// sound rows word theirs: a step of the volume, or play and pause.
const PRESSES: [(&str, &str); 4] = [
    ("volume-up", "verb:home-louder"),
    ("volume-down", "verb:home-quieter"),
    ("play", "verb:home-resume"),
    ("pause", "verb:home-pause"),
];

/// How many steps either side of where a set point stands its rows
/// offer: three degrees each way, at half a degree a step.
const LEVELS: i32 = 6;

/// The things a drawer's figures are labelled by: a thermostat's
/// temperature and humidity, and any device's address.
const TEMPERATURE: &str = "home:thermostat:temperature";
const HUMIDITY: &str = "home:thermostat:humidity";
/// The things a thermostat's day is labelled by in its drawer.
const DAY_TEMPERATURE: &str = "home:thermostat:day-temperature";
const DAY_HUMIDITY: &str = "home:thermostat:day-humidity";
const DAY_HEATING: &str = "home:thermostat:day-heating";
const DAY_COOLING: &str = "home:thermostat:day-cooling";
const DAY_SETTINGS: &str = "home:thermostat:day-settings";
const ADDRESS: &str = "home:address";
/// The thing a game console's model is labelled by in its drawer.
const MODEL: &str = "home:model";
const INK: &str = "home:printer:ink";
const PAGES: &str = "home:printer:pages";

/// Every row of the house, each device's followed by those inside it,
/// then each game console away from the network.
pub fn rows(network: &Network, words: &Words) -> Vec<Value> {
    let away_rows = away(network)
        .iter()
        .map(|(place, off)| away_row(place, off, words))
        .collect::<Vec<_>>();
    places(network)
        .iter()
        .flat_map(|(place, device)| {
            let mut rows = vec![device_row(place, device, words)];
            for control in &place.controls {
                match control {
                    Control::Keys { name, keys } => {
                        rows.extend(key_rows(place, name, keys, words));
                    }
                    Control::Apps { apps, now, .. } => {
                        rows.push(control_row(place, control, None, words));
                        rows.extend(app_rows(place, apps, now.as_deref(), words));
                    }
                    _ => rows.extend(control_rows(place, control, words)),
                }
            }
            rows
        })
        .chain(away_rows)
        .chain(locks::rows(network, words))
        .collect()
}

/// A row's key: the place's, then the device's id, then each of `more`.
fn key(place: &Place, more: &[&str]) -> String {
    [PLACE, place.device]
        .iter()
        .chain(more)
        .fold("row".to_owned(), |key, part| format!("{key}:{part}"))
}

/// The thing a row is, its own: `lead`, the device's id, then each of
/// `more`. The launcher keys a row it makes by its thing, holds a change
/// drawn on it by that key and learns what is picked by it, so two
/// thermostats, or two levels of a set point, are never one row; the id
/// is the device's, which never moves, as a leased address can. A value's,
/// a key's and an app's lead with their verb, since the launcher keys a
/// row by its thing (`KeysServed.js`) and draws one whose key opens
/// `verb:` as something to do (`Plate.js`'s `acts`). The parts are joined
/// on bare colons, which is sound only because every device in the house
/// is `mac:` and six octets, a fixed count of colons, and no control,
/// value or app id holds one; the rows' tests hold the ids to that shape.
/// What a row is said as is its kind's thing's words, below, never this.
fn own(lead: &str, place: &Place, more: &[&str]) -> String {
    std::iter::once(place.device)
        .chain(more.iter().copied())
        .fold(lead.to_owned(), |thing, part| format!("{thing}:{part}"))
}

/// The words' thing a device of this kind is.
const fn thing(kind: Kind) -> &'static str {
    match kind {
        Kind::Thermostat => "home:thermostat",
        Kind::Television => "home:television",
        Kind::GameConsole => "home:game-console",
        Kind::Printer => "home:printer",
        Kind::Lock => "home:lock",
    }
}

/// Degrees as the launcher says them, to a tenth.
fn degrees(words: &Words, celsius: f64) -> String {
    words.said(
        "home:thermostat",
        "degrees",
        &[("n", &format!("{celsius:.1}"))],
    )
}

/// A device's own row: its name, what it's doing beside it, when it was
/// read, and its figures in its drawer.
fn device_row(place: &Place, device: &Device, words: &Words) -> Value {
    let thing = thing(place.kind);
    let mut side = match place.kind {
        Kind::Thermostat => thermostat_side(place, device, words),
        Kind::Television => television_side(device, words),
        Kind::GameConsole => vec![json!({"said": words.said(thing, "on", &[])})],
        Kind::Printer => printer_side(device, words),
        // A lock is no device on the network: its own row is its own.
        Kind::Lock => Vec::new(),
    };
    if !place.answering {
        side.insert(
            0,
            json!({"said": words.said(thing, "silent", &[]), "hue": "warning"}),
        );
    }
    own_row(
        place,
        &side,
        ("read", place.read_at),
        &drawer(place, device, words),
        words,
    )
}

/// The row a device stands in, whether on the network or away from it:
/// its name, `side` beside it, beneath it the time `note` names said in
/// that phrase of its thing's, a time the shell words, and `drawer`; it
/// steps in only where it holds controls.
fn own_row(
    place: &Place,
    side: &[Value],
    (phrase, at): (&str, Option<u64>),
    drawer: &Value,
    words: &Words,
) -> Value {
    let thing = thing(place.kind);
    let mut acts = vec![json!({"key": "verb:details", "step": "drawer"})];
    if !place.controls.is_empty() {
        acts.insert(0, json!({"key": "verb:more", "step": "rows"}));
    }
    json!({
        "key": key(place, &[]),
        "thing": own(PLACE, place, &[]),
        "place": PLACE,
        "kind": place.kind.word(),
        "name": place.name,
        "glyph": words.glyph(thing),
        "hue": "machine",
        "depth": 0,
        "side": side,
        "note": at.map(|then| json!({
            "at": then.saturating_mul(1000),
            "as": "ago",
            "said": words.said(thing, phrase, &[]),
        })),
        "drawer": drawer,
        "held": {"device": place.device},
        "acts": acts,
    })
}

/// A thermostat's side: the temperature, what it's doing, what it's set to.
fn thermostat_side(place: &Place, device: &Device, words: &Words) -> Vec<Value> {
    let thing = thing(place.kind);
    let Some(thermostat) = &device.thermostat else {
        return Vec::new();
    };
    // Said by the word the thermostat runs by, idle, heating or cooling,
    // each a phrase of the launcher's words; any other is said as it is.
    let doing = thermostat
        .running
        .as_deref()
        .map(|running| phrased(words, thing, running, &RUNNING));
    [
        thermostat
            .temperature_c
            .map(|celsius| degrees(words, celsius)),
        doing,
        set_to(place, words),
    ]
    .into_iter()
    .flatten()
    .map(|said| json!({"said": said}))
    .collect()
}

/// What a thermostat is set to, as its mode and set points say: one point
/// while it heats or cools, its range in auto, none while it's off.
fn set_to(place: &Place, words: &Words) -> Option<String> {
    let thing = thing(place.kind);
    let point = |name: &str| {
        place.controls.iter().find_map(|control| match control {
            Control::Number {
                name: called, now, ..
            } if *called == name => *now,
            _ => None,
        })
    };
    let mode = place.controls.iter().find_map(|control| match control {
        Control::Choice {
            name: "mode", now, ..
        } => now.as_deref(),
        _ => None,
    });
    let to = |celsius: f64| words.said(thing, "setTo", &[("n", &degrees(words, celsius))]);
    match mode? {
        "heat" => point("heat").map(to),
        "cool" => point("cool").map(to),
        "auto" => {
            let (low, high) = (point("heat")?, point("cool")?);
            let between = words.said(
                thing,
                "between",
                &[
                    ("low", &degrees(words, low)),
                    ("high", &degrees(words, high)),
                ],
            );
            Some(words.said(thing, "setTo", &[("n", &between)]))
        }
        _ => None,
    }
}

/// A TV's side: whether it's on, and what it shows.
fn television_side(device: &Device, words: &Words) -> Vec<Value> {
    let thing = thing(Kind::Television);
    let Some(television) = &device.television else {
        return Vec::new();
    };
    let showing = television
        .app
        .as_ref()
        .filter(|app| !app.name.is_empty())
        .map(|app| words.said(thing, "showing", &[("app", &app.name)]));
    [
        television
            .power
            .as_deref()
            .map(|power| phrased(words, thing, power, &POWER)),
        showing,
    ]
    .into_iter()
    .flatten()
    .map(|said| json!({"said": said}))
    .collect()
}

/// A printer's side: what it's doing, then each cartridge it judges low,
/// in the warning hue, since that's the one thing to act on.
fn printer_side(device: &Device, words: &Words) -> Vec<Value> {
    let thing = thing(Kind::Printer);
    let Some(printer) = &device.printer else {
        return Vec::new();
    };
    let doing = printer.state.iter().map(|state| {
        let phrase = DOING
            .iter()
            .find(|(word, _)| *word == state.as_str())
            .map(|(_, phrase)| *phrase);
        let said = phrase.map_or_else(|| state.clone(), |phrase| words.said(thing, phrase, &[]));
        json!({"said": said})
    });
    let short = printer.ink.iter().filter(|ink| ink_low(ink)).map(|ink| {
        let said = words.said(thing, "inkLow", &[("colour", &ink.colour)]);
        json!({"said": said, "hue": "warning"})
    });
    doing.chain(short).collect()
}

/// A printer's facts: each cartridge, what's left in it, and the pages it
/// has printed in its life.
fn printer_facts(printer: &Printer, words: &Words) -> Vec<Value> {
    let thing = thing(Kind::Printer);
    let ink = printer.ink.iter().map(|ink| {
        let said = match (ink.left_percent, &ink.state) {
            (Some(n), _) => words.said(
                thing,
                "ink",
                &[("colour", &ink.colour), ("n", &n.to_string())],
            ),
            (None, Some(state)) => format!("{}, {state}", ink.colour),
            (None, None) => ink.colour.clone(),
        };
        json!({"name": words.name(INK, &[]), "said": said})
    });
    let pages = printer.pages.map(|n| {
        let said = words.said(thing, "pages", &[("n", &n.to_string())]);
        json!({"name": words.name(PAGES, &[]), "said": said})
    });
    ink.chain(pages).collect()
}

/// What a printer says it's doing, as its reader words it (hp), and the
/// phrase of the launcher's each is said as; any other is said as it is.
const DOING: [(&str, &str); 4] = [
    ("ready", "ready"),
    ("printing", "printing"),
    ("saving power", "saving"),
    ("out of paper", "noPaper"),
];

/// The words a thermostat runs by, each a phrase of its thing's.
const RUNNING: [&str; 3] = ["idle", "heating", "cooling"];

/// A device's own `word` said as the phrase of `thing` it names where it's
/// one of `known`, and as it is otherwise, so what answers at a device's
/// address can't pick any other phrase of the launcher's, such as one
/// with braces left to fill.
fn phrased(words: &Words, thing: &str, word: &str, known: &[&str]) -> String {
    if known.contains(&word) {
        words.said(thing, word, &[])
    } else {
        word.to_owned()
    }
}

/// A device's drawer: its figures, each named, and its address. A fact is
/// served as every ready row's is, a `name` and what it `said`, which the
/// launcher draws as a label and a value.
fn drawer(place: &Place, device: &Device, words: &Words) -> Value {
    let thing = thing(place.kind);
    // Each figure is labelled by a thing of its own, named as the
    // launcher names a part, since a label is a name and not a value.
    let fact = |label: &str, value: String| json!({"name": words.name(label, &[]), "said": value});
    let mut facts = Vec::new();
    if let Some(thermostat) = &device.thermostat {
        facts.extend(
            thermostat
                .temperature_c
                .map(|celsius| fact(TEMPERATURE, degrees(words, celsius))),
        );
        facts.extend(thermostat.humidity.map(|humidity| {
            let n = format!("{humidity:.0}");
            fact(HUMIDITY, words.said(thing, "humidity", &[("n", &n)]))
        }));
        if let Some(day) = &thermostat.day {
            facts.extend(day_facts(day, words));
        }
        for sensor in &thermostat.sensors {
            let presence = sensor.occupied.map(|occupied| {
                words.said(thing, if occupied { "occupied" } else { "empty" }, &[])
            });
            let said: Vec<String> = [
                sensor.temperature_c.map(|celsius| degrees(words, celsius)),
                presence,
            ]
            .into_iter()
            .flatten()
            .collect();
            facts.push(json!({"name": sensor.name, "said": said.join(", ")}));
        }
    }
    if let Some(printer) = &device.printer {
        facts.extend(printer_facts(printer, words));
    }
    if matches!(place.kind, Kind::GameConsole | Kind::Printer) {
        facts.extend(device.model.clone().map(|model| fact(MODEL, model)));
    }
    if let Some(address) = device.addresses.first() {
        facts.push(fact(ADDRESS, address.clone()));
    }
    json!({"title": place.name, "facts": facts})
}

/// How long something lasted, in the launcher's words, to the minute: `12
/// min`, `3 h`, `2 h 14 min`.
fn lasted(words: &Words, seconds: u64) -> String {
    let thing = thing(Kind::Thermostat);
    let (hours, minutes) = (seconds / 3_600, seconds % 3_600 / 60);
    let (h, m) = (hours.to_string(), minutes.to_string());
    match (hours, minutes) {
        (0, _) => words.said(thing, "minutes", &[("minutes", &m)]),
        (_, 0) => words.said(thing, "hours", &[("hours", &h)]),
        _ => words.said(thing, "hoursMinutes", &[("hours", &h), ("minutes", &m)]),
    }
}

/// A setting a thermostat held and for how long, as its mode words it.
fn held(held: &Held, words: &Words) -> String {
    let thing = thing(Kind::Thermostat);
    let time = lasted(words, held.held_s);
    let point = |point: Option<f64>| point.map(|celsius| degrees(words, celsius));
    match (held.mode.as_deref(), point(held.target_c)) {
        (Some("heat"), Some(n)) => words.said(thing, "heldHeat", &[("n", &n), ("time", &time)]),
        (Some("cool"), Some(n)) => words.said(thing, "heldCool", &[("n", &n), ("time", &time)]),
        (Some("auto"), _) => match (point(held.heat_below_c), point(held.cool_above_c)) {
            (Some(low), Some(high)) => words.said(
                thing,
                "heldAuto",
                &[("low", &low), ("high", &high), ("time", &time)],
            ),
            _ => words.said(thing, "heldOther", &[("mode", "auto"), ("time", &time)]),
        },
        // Off, or a mode its point wasn't said for, by its own word.
        (mode, _) => {
            let mode = mode.unwrap_or("?");
            words.said(thing, "heldOther", &[("mode", mode), ("time", &time)])
        }
    }
}

/// A thermostat's day in its drawer: its temperature's and humidity's
/// range, how long it heated and cooled, and each setting it held, longest
/// first. A setting held for less than a minute would read as held for no
/// time, which says nothing, so it is left out. When each low and high
/// came is the page's and the answer's.
fn day_facts(day: &Day, words: &Words) -> Vec<Value> {
    let thing = thing(Kind::Thermostat);
    let fact = |label: &str, value: String| json!({"name": words.name(label, &[]), "said": value});
    let between =
        |low: String, high: String| words.said(thing, "between", &[("low", &low), ("high", &high)]);
    let percent = |n: f64| words.said(thing, "percent", &[("n", &format!("{n:.0}"))]);
    let mut facts: Vec<Value> = [
        day.temperature_c.as_ref().map(|span| {
            let said = between(degrees(words, span.low), degrees(words, span.high));
            fact(DAY_TEMPERATURE, said)
        }),
        (day.humidity.as_ref())
            .map(|span| fact(DAY_HUMIDITY, between(percent(span.low), percent(span.high)))),
        Some(fact(DAY_HEATING, lasted(words, day.heating_s))),
        Some(fact(DAY_COOLING, lasted(words, day.cooling_s))),
    ]
    .into_iter()
    .flatten()
    .collect();
    facts.extend(
        day.settings
            .iter()
            .filter(|each| each.held_s >= 60)
            .map(|each| fact(DAY_SETTINGS, held(each, words))),
    );
    facts
}

/// A game console away from the network: its name, "away" beside it,
/// when it was last on beneath, a time the shell words, and its model in
/// its drawer, with no address, since one away holds none. It's read from
/// the network's record, never asked, so it's never said not to answer,
/// and it holds no control, so nothing steps into it.
fn away_row(place: &Place, off: &Offline, words: &Words) -> Value {
    let facts: Vec<Value> = off
        .model
        .iter()
        .map(|model| json!({"name": words.name(MODEL, &[]), "said": model}))
        .collect();
    own_row(
        place,
        &[json!({"said": words.said(thing(place.kind), "away", &[])})],
        ("lastOn", place.last_on),
        &json!({"title": place.name, "facts": facts}),
        words,
    )
}

/// Whose a row inside a device is, its device and its control, said in
/// its note, so one found from outside, beside the same of another
/// device, says which.
fn whose(place: &Place, control: &str, words: &Words) -> Value {
    json!([
        {"said": place.name},
        {"said": words.name(&format!("home:{control}"), &[])},
    ])
}

/// A row for each of `keys` a TV's rows press, each its own act, a step
/// in from the device: the volume's steps, and play and pause. Its note
/// is its device alone, since its keys stand in no row of their own that
/// a note could name. Its hidden words are its control's name and the
/// key's own, `volume volume up`, so what's typed for a key finds it.
fn key_rows(place: &Place, control: &str, keys: &[&str], words: &Words) -> Vec<Value> {
    keys.iter()
        .filter(|typed| PRESSED.contains(typed))
        .filter_map(|typed| {
            let (_, verb) = PRESSES.iter().find(|(pressed, _)| pressed == typed)?;
            Some(json!({
                "key": key(place, &[typed]),
                "thing": own(verb, place, &[]),
                "place": PLACE,
                "kind": "press",
                "name": words.name(verb, &[]),
                "hue": "action",
                "parent": key(place, &[]),
                "depth": 1,
                "note": [{"said": place.name}],
                "held": {"keywords": format!("{control} {}", typed.replace('-', " "))},
                "acts": [{
                    "key": verb,
                    "ask": {"ask": ASK, "do": "press", "device": place.device, "key": typed},
                }],
            }))
        })
        .collect()
}

/// What a TV's Apps row says: the app on its screen; that the TV isn't
/// answering, as its apps aren't then offered; that they're known once
/// it's on, as a TV in standby isn't looked at; or that which it has
/// isn't known yet, while it has answered as none of them, as before
/// its first look answers or past a few failed looks in a row.
fn apps_side(
    place: &Place,
    apps: &[ScreenApp],
    now: Option<&str>,
    words: &Words,
) -> Option<String> {
    if !place.answering {
        return Some(words.said(APPS, "silent", &[]));
    }
    // Only an app the act takes gets a row (`app_rows`), so only one counts
    // as known. A TV owning only to apps the act refuses borrows the words
    // for one owning to none, knowingly: nothing of net's own makes such a
    // TV, so a feed that does should give it words of its own. The app on
    // screen is said by its name where the TV lists it, else by its id
    // only where the act takes it, so an id nothing vetted never reaches
    // the launcher as text.
    let offered = apps.iter().any(|app| plain_id(&app.id));
    if !offered && standing_by(place) {
        return Some(words.said(APPS, "standby", &[]));
    }
    let shown = now.and_then(|id| match apps.iter().find(|app| app.id == id) {
        Some(app) => Some(app.name.clone()),
        None => plain_id(id).then(|| id.to_owned()),
    });
    shown.or_else(|| (!offered).then(|| words.said(APPS, "unknown", &[])))
}

/// Whether `place` is a TV whose power stands at standby.
fn standing_by(place: &Place) -> bool {
    let standby = |control: &Control| match control {
        Control::Choice { name, now, .. } => *name == "power" && now.as_deref() == Some("standby"),
        _ => false,
    };
    place.controls.iter().any(standby)
}

/// A row for each app a TV owned to having, a step into its Apps row,
/// none while it isn't answering. Return opens it, the one on screen
/// too, which brings it to the front; the one on screen is marked chosen,
/// as a choice's current value is, and closes as its second act, never
/// by Return. It's a kind of its own, `app`, since it's a thing opened
/// or closed, not a control's value, and the launcher makes its acts its
/// verbs. Its note is its device alone, as a key's is, and it's found by
/// its device's name too. An app whose id the act refuses (`plain_id`)
/// gets no row, since every act on it would come back refused. Net's own
/// looks ask only plain ids and the daemon reads no app back from its
/// record, so nothing of net's own reaches this: it holds the rows to the
/// act's test whatever feeds them later.
fn app_rows(place: &Place, apps: &[ScreenApp], now: Option<&str>, words: &Words) -> Vec<Value> {
    if !place.answering {
        return Vec::new();
    }
    apps.iter()
        .filter(|app| plain_id(&app.id))
        .map(|app| {
            let on_screen = now == Some(app.id.as_str());
            let asked = |verb: &str, act: &str| {
                let ask = json!({"ask": ASK, "do": act, "device": place.device, "app": app.id});
                json!({"key": verb, "ask": ask})
            };
            let mut acts = vec![asked(OPEN, "open")];
            if on_screen {
                acts.push(asked(CLOSE, "close"));
            }
            let side: Vec<Value> = on_screen
                .then(|| json!({"said": words.said("home:mode", "chosen", &[])}))
                .into_iter()
                .collect();
            json!({
                "key": key(place, &["apps", &app.id]),
                "thing": own(OPEN, place, &[&app.id]),
                "place": PLACE,
                "kind": "app",
                "name": app.name,
                "hue": "action",
                "parent": key(place, &["apps"]),
                "depth": 2,
                "side": side,
                "note": [{"said": place.name}],
                "held": {"keywords": format!("apps {} {}", app.name, place.name)},
                "acts": acts,
            })
        })
        .collect()
}

/// A control's row, then a row for each value it may be set to.
fn control_rows(place: &Place, control: &Control, words: &Words) -> Vec<Value> {
    let (name, values) = match control {
        Control::Choice { name, choices, now } => (
            *name,
            choices
                .iter()
                .map(|choice| ((*choice).to_owned(), now.as_deref() == Some(*choice)))
                .collect::<Vec<_>>(),
        ),
        Control::Number {
            name,
            least,
            most,
            step,
            now,
            ..
        } => (*name, levels(*least, *most, *step, *now)),
        Control::Keys { .. } | Control::Apps { .. } => return Vec::new(),
    };
    let mut rows = vec![control_row(place, control, None, words)];
    rows.extend(
        values
            .into_iter()
            .map(|(value, chosen)| value_row(place, control, name, &value, chosen, words)),
    );
    rows
}

/// The values a set point's rows offer, each with whether it's where the
/// point stands: `LEVELS` steps either side of it, on its steps and
/// within its bounds, or either side of the middle where it isn't said.
fn levels(least: f64, most: f64, step: f64, now: Option<f64>) -> Vec<(String, bool)> {
    let middle = now.unwrap_or(least.midpoint(most));
    let on_step = (middle / step).round() * step;
    let stands = now.map(|now| format!("{now:.1}"));
    (-LEVELS..=LEVELS)
        .map(|at| on_step + f64::from(at) * step)
        .filter(|level| (least..=most).contains(level))
        .map(|level| {
            let said = format!("{level:.1}");
            let chosen = stands.as_deref() == Some(said.as_str());
            (said, chosen)
        })
        .collect()
}

/// A control's row, standing where it does now, or at `to` once set.
fn control_row(place: &Place, control: &Control, to: Option<&str>, words: &Words) -> Value {
    let (name, said) = match control {
        Control::Choice { name, now, .. } => {
            let chosen = to.or(now.as_deref());
            (
                *name,
                chosen.map(|word| words.name(&format!("home:{name}:{word}"), &[])),
            )
        }
        Control::Number { name, now, .. } => {
            let celsius = to.and_then(|typed| typed.parse().ok()).or(*now);
            (*name, celsius.map(|celsius| degrees(words, celsius)))
        }
        Control::Keys { name, .. } => (*name, None),
        Control::Apps { name, apps, now } => (*name, apps_side(place, apps, now.as_deref(), words)),
    };
    json!({
        "key": key(place, &[name]),
        "thing": own(PLACE, place, &[name]),
        "place": PLACE,
        "kind": "control",
        "name": words.name(&format!("home:{name}"), &[]),
        "hue": "machine",
        "parent": key(place, &[]),
        "depth": 1,
        "side": said.map(|said| json!({"said": said})).into_iter().collect::<Vec<_>>(),
        "acts": [{"key": "verb:more", "step": "rows"}],
    })
}

/// A value's row, its act setting its control to it, the control's row
/// drawn as it will stand at once, and put back if the change is refused.
fn value_row(
    place: &Place,
    control: &Control,
    name: &str,
    value: &str,
    chosen: bool,
    words: &Words,
) -> Value {
    let named = match control {
        Control::Choice { .. } | Control::Keys { .. } | Control::Apps { .. } => {
            words.name(&format!("home:{name}:{value}"), &[])
        }
        Control::Number { .. } => degrees(words, value.parse().unwrap_or_default()),
    };
    let side: Vec<Value> = chosen
        .then(|| json!({"said": words.said("home:mode", "chosen", &[])}))
        .into_iter()
        .collect();
    json!({
        "key": key(place, &[name, value]),
        "thing": own(SET, place, &[name, value]),
        "place": PLACE,
        "kind": "choice",
        "name": named,
        "hue": "action",
        "parent": key(place, &[name]),
        "depth": 2,
        "side": side,
        "note": whose(place, name, words),
        "held": {
            "keywords": format!("{name} {value}"),
            "fill": {"control": name, "value": value},
        },
        "acts": [{
            "key": SET,
            "ask": {"ask": ASK, "do": "set", "device": place.device, "control": name, "to": value},
            "becomes": control_row(place, control, Some(value), words),
        }],
    })
}

#[path = "rows_locks.rs"]
mod locks;

#[cfg(test)]
#[path = "rows_tests.rs"]
mod tests;
