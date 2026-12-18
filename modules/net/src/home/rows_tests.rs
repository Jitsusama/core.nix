//! The tests of Home's rows over the golden record, said in the launcher's
//! own words: which rows there are and where each sits, what a device's
//! row says, and what each value's act asks and draws.

use super::*;

/// The golden record, its thermostat heating to 22°C and its TV on.
fn network() -> Network {
    serde_json::from_str(include_str!("../../tests/network.json")).expect("the record reads")
}

/// The house's rows in the launcher's words.
fn made() -> Vec<Value> {
    rows(&network(), &Words::launchers())
}

/// The row of `key`.
pub(super) fn row(rows: &[Value], key: &str) -> Value {
    rows.iter()
        .find(|row| row["key"] == key)
        .cloned()
        .unwrap_or_else(|| panic!("no row {key} among {rows:#?}"))
}

/// What a row's side says, item by item.
pub(super) fn side(row: &Value) -> Vec<&str> {
    row["side"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["said"].as_str())
        .collect()
}

const THERMOSTAT: &str = "row:home:mac:02:00:00:00:00:0d";

#[test]
fn each_device_comes_first_then_each_control_then_its_values() {
    let rows = made();
    let laid: Vec<(&str, Option<&str>, u64)> = rows
        .iter()
        .map(|row| {
            let key = row["key"].as_str().unwrap_or_default();
            (
                key,
                row["parent"].as_str(),
                row["depth"].as_u64().unwrap_or(9),
            )
        })
        .collect();
    let mode = format!("{THERMOSTAT}:mode");
    let heat = format!("{THERMOSTAT}:heat");
    let mut expected = vec![
        (THERMOSTAT.to_owned(), None, 0),
        (mode.clone(), Some(THERMOSTAT), 1),
    ];
    for word in ["off", "heat", "cool", "auto"] {
        expected.push((format!("{mode}:{word}"), Some(mode.as_str()), 2));
    }
    expected.push((heat.clone(), Some(THERMOSTAT), 1));
    for tenths in (190..=250).step_by(5) {
        let level = format!("{}.{}", tenths / 10, tenths % 10);
        expected.push((format!("{heat}:{level}"), Some(heat.as_str()), 2));
    }
    let expected: Vec<(&str, Option<&str>, u64)> = expected
        .iter()
        .map(|(key, parent, depth)| (key.as_str(), *parent, *depth))
        .collect();
    assert_eq!(
        laid[..expected.len()],
        expected[..],
        "the thermostat's rows weren't laid device, mode and its words, then heat and its levels"
    );
    let cool = laid
        .iter()
        .filter(|(key, ..)| key.starts_with(&format!("{THERMOSTAT}:cool:")))
        .map(|(key, ..)| key.rsplit(':').next().unwrap_or_default())
        .collect::<Vec<_>>();
    assert_eq!(
        (cool.first().copied(), cool.last().copied(), cool.len()),
        (Some("22.0"), Some("28.0"), 13),
        "the cool point's levels weren't three degrees either side of 25.0"
    );
    let power = format!("{TELEVISION}:power");
    let mut tail = vec![
        (TELEVISION.to_owned(), None, 0),
        (power.clone(), Some(TELEVISION), 1),
        (format!("{power}:on"), Some(power.as_str()), 2),
        (format!("{power}:standby"), Some(power.as_str()), 2),
        // Its apps, none known yet in the golden record.
        (format!("{TELEVISION}:apps"), Some(TELEVISION), 1),
    ];
    for pressed in ["volume-down", "volume-up", "play", "pause"] {
        tail.push((format!("{TELEVISION}:{pressed}"), Some(TELEVISION), 1));
    }
    // Then each console away from the network, which holds no row inside.
    tail.push((AWAY.to_owned(), None, 0));
    let tail: Vec<(&str, Option<&str>, u64)> = tail
        .iter()
        .map(|(key, parent, depth)| (key.as_str(), *parent, *depth))
        .collect();
    assert_eq!(
        laid[laid.len() - tail.len()..],
        tail[..],
        "the TV's rows weren't laid last but for the console away: it, its power and its \
         words, its apps, then each key"
    );
}

const CONSOLE: &str = "row:home:mac:02:00:00:00:00:0f";
const AWAY: &str = "row:home:mac:02:00:00:00:00:18";

#[test]
fn a_console_is_on_or_away_and_says_when_it_was_last_on_with_nothing_to_set() {
    let rows = made();
    let (on, away) = (row(&rows, CONSOLE), row(&rows, AWAY));
    assert_eq!(
        (side(&on), side(&away)),
        (vec!["on"], vec!["away"]),
        "a console isn't said on, or away, by one light word"
    );
    assert_eq!(
        (&on["kind"], &on["glyph"]),
        (&json!("game console"), &json!("gamepad")),
        "a console isn't a game console drawn as a gamepad"
    );
    assert_eq!(
        on["thing"],
        json!("home:mac:02:00:00:00:00:0f"),
        "a console isn't a thing of its own, by its device's id"
    );
    assert_eq!(
        away["note"],
        json!({"at": 1_794_087_507_000_u64, "as": "ago", "said": "last on {time} ago"}),
        "the console away doesn't say when it was last on, for the shell to word"
    );
    for console in [&on, &away] {
        assert_eq!(
            console["acts"],
            json!([{"key": "verb:details", "step": "drawer"}]),
            "a console offers more than its details: {console:#}"
        );
    }
    assert!(
        !rows
            .iter()
            .any(|row| row["parent"] == CONSOLE || row["parent"] == AWAY),
        "a console holds a row inside it"
    );
    let facts = |row: &Value| row["drawer"]["facts"].clone();
    assert_eq!(
        (facts(&on), facts(&away)),
        (
            json!([
                {"name": "Model", "said": "Switch"},
                {"name": "Address", "said": "10.0.0.47"},
            ]),
            json!([{"name": "Model", "said": "Steam Deck"}]),
        ),
        "a console's drawer isn't its model, then its address only while it's on"
    );
}

const TELEVISION: &str = "row:home:mac:02:00:00:00:00:90";

#[test]
fn a_tv_sets_its_power_and_presses_its_keys_each_saying_whose() {
    let rows = made();
    let television = row(&rows, TELEVISION);
    assert_eq!(
        television["acts"][0],
        json!({"key": "verb:more", "step": "rows"}),
        "the TV's row didn't step into its controls first"
    );
    let standby = row(&rows, &format!("{TELEVISION}:power:standby"));
    assert_eq!(
        (
            &standby["name"],
            &standby["acts"][0]["ask"],
            side(&standby["acts"][0]["becomes"]),
        ),
        (
            &json!("Standby"),
            &json!({
                "ask": "home", "do": "set", "device": "mac:02:00:00:00:00:90",
                "control": "power", "to": "standby",
            }),
            vec!["Standby"],
        ),
        "standby wasn't asked as the TV's power set, drawn as it'll stand"
    );
    assert_eq!(
        side(&row(&rows, &format!("{TELEVISION}:power:on"))),
        vec!["chosen"],
        "the TV, on, didn't say its power stands on"
    );
    // Each key's row is named by one table and presses by another, so
    // every key the daemon presses is held to its name, its verb and the
    // words that find it, lest a row say one key and press another.
    for (pressed, name, verb, keywords) in [
        (
            "volume-up",
            "Louder",
            "verb:home-louder",
            "volume volume up",
        ),
        (
            "volume-down",
            "Quieter",
            "verb:home-quieter",
            "volume volume down",
        ),
        ("play", "Play", "verb:home-resume", "remote play"),
        ("pause", "Pause", "verb:home-pause", "remote pause"),
    ] {
        let press = row(&rows, &format!("{TELEVISION}:{pressed}"));
        assert_eq!(
            (
                &press["name"],
                &press["kind"],
                &press["acts"],
                &press["note"],
                &press["held"],
            ),
            (
                &json!(name),
                &json!("press"),
                &json!([{
                    "key": verb,
                    "ask": {
                        "ask": "home", "do": "press", "device": "mac:02:00:00:00:00:90",
                        "key": pressed,
                    },
                }]),
                &json!([{"said": "Living Room"}]),
                &json!({"keywords": keywords}),
            ),
            "{name} wasn't a press of {pressed}, found by its words, saying whose it is by its \
             device alone"
        );
    }
    assert_eq!(
        row(&rows, &format!("{THERMOSTAT}:mode:cool"))["note"],
        json!([{"said": "thermostat 1"}, {"said": "Mode"}]),
        "a mode's value didn't say whose it is"
    );
}

#[test]
fn a_devices_row_says_what_it_does_now_and_when_it_was_read() {
    let rows = made();
    let thermostat = row(&rows, THERMOSTAT);
    assert_eq!(
        (side(&thermostat), &thermostat["name"], &thermostat["glyph"]),
        (
            vec!["21.9 °C", "heating", "set to 22.0 °C"],
            &json!("thermostat 1"),
            &json!("thermostat"),
        ),
        "the thermostat's row said other than its temperature, its doing and its set point"
    );
    assert_eq!(
        thermostat["note"],
        json!({"at": 1_794_702_033_000_u64, "as": "ago", "said": "read {time} ago"}),
        "the thermostat's read time wasn't left for the shell to word"
    );
    assert_eq!(
        thermostat["acts"],
        json!([{"key": "verb:more", "step": "rows"}, {"key": "verb:details", "step": "drawer"}]),
        "the thermostat's row didn't step into its controls first"
    );
    assert_eq!(
        thermostat["drawer"]["facts"],
        json!([
            {"name": "Temperature", "said": "21.9 °C"},
            {"name": "Humidity", "said": "47% humidity"},
            {"name": "Bedroom", "said": "20.5 °C, nobody there"},
            {"name": "Address", "said": "10.0.0.30"},
        ]),
        "the thermostat's drawer didn't hold its figures"
    );
    let television = row(&rows, TELEVISION);
    assert_eq!(
        side(&television),
        vec!["on"],
        "the TV's row said other than on"
    );
    let mut network = network();
    for device in &mut network.devices {
        if let Some(thermostat) = &mut device.thermostat {
            thermostat.answering = false;
        }
    }
    let silent = row(&rows_of(&network), THERMOSTAT);
    assert_eq!(
        silent["side"][0],
        json!({"said": "not answering", "hue": "warning"}),
        "a thermostat gone silent didn't say so first"
    );
}

/// The rows of `network`, in the launcher's words.
fn rows_of(network: &Network) -> Vec<Value> {
    rows(network, &Words::launchers())
}

#[test]
fn a_thermostats_drawer_holds_its_day_after_its_figures_now_but_no_setting_held_under_a_minute() {
    let mut network = network();
    let span = |low, high| crate::model::Span {
        low,
        low_at: 1,
        high,
        high_at: 2,
    };
    let setting = |mode: &str, target_c, heat_below_c, cool_above_c, held_s| Held {
        mode: Some(mode.to_owned()),
        target_c,
        heat_below_c,
        cool_above_c,
        held_s,
    };
    for device in &mut network.devices {
        if let Some(thermostat) = &mut device.thermostat {
            thermostat.day = Some(Day {
                over_s: 86_400,
                temperature_c: Some(span(19.6, 22.4)),
                humidity: Some(span(41.0, 52.0)),
                heating_s: 8_040,
                cooling_s: 720,
                settings: vec![
                    setting("heat", Some(22.0), None, None, 64_800),
                    setting("auto", None, Some(20.0), Some(25.0), 18_000),
                    setting("off", None, None, None, 59),
                ],
            });
        }
    }
    let thermostat = row(&rows_of(&network), THERMOSTAT);
    assert_eq!(
        thermostat["drawer"]["facts"],
        json!([
            {"name": "Temperature", "said": "21.9 °C"},
            {"name": "Humidity", "said": "47% humidity"},
            {"name": "Past Day's Temperature", "said": "19.6 °C to 22.4 °C"},
            {"name": "Past Day's Humidity", "said": "41% to 52%"},
            {"name": "Past Day's Heating", "said": "2 h 14 min"},
            {"name": "Past Day's Cooling", "said": "12 min"},
            {"name": "Past Day's Settings", "said": "heat to 22.0 °C for 18 h"},
            {"name": "Past Day's Settings", "said": "auto, 20.0 °C to 25.0 °C for 5 h"},
            {"name": "Bedroom", "said": "20.5 °C, nobody there"},
            {"name": "Address", "said": "10.0.0.30"},
        ]),
        "the thermostat's drawer didn't hold its day in the launcher's words"
    );
}

const PRINTER: &str = "row:home:mac:02:00:00:00:00:70";

#[test]
fn a_printer_says_what_its_doing_its_ink_and_pages_with_nothing_to_set() {
    let rows = made();
    let printer = row(&rows, PRINTER);
    assert_eq!(
        (&printer["kind"], &printer["glyph"], side(&printer)),
        (
            &json!("printer"),
            &json!("printer"),
            vec!["out of paper", "saving power"]
        ),
        "a printer isn't a printer, drawn as one, saying what it's doing"
    );
    assert_eq!(
        printer["acts"],
        json!([{"key": "verb:details", "step": "drawer"}]),
        "a printer offers more than its details"
    );
    assert_eq!(
        printer["drawer"]["facts"],
        json!([
            {"name": "Ink", "said": "colour, 60% left"},
            {"name": "Ink", "said": "black, 50% left"},
            {"name": "Pages", "said": "1900 printed"},
            {"name": "Model", "said": "OfficeJet 3830 All-in-One Printer series"},
            {"name": "Address", "said": "10.0.0.70"},
        ]),
        "a printer's drawer isn't each cartridge, its pages, its model and its address"
    );
    let mut network = network();
    let block = network
        .devices
        .iter_mut()
        .find_map(|device| device.printer.as_mut())
        .expect("the record's printer");
    block.state = vec!["ready".to_owned(), "jammed".to_owned()];
    // Both cartridges low at once, one by the printer's other word for it,
    // so a side that says only the first it finds, or only "low" itself,
    // fails here.
    block.ink[0].state = Some("very low".to_owned());
    block.ink[1].state = Some("low".to_owned());
    let printer = row(&rows_of(&network), PRINTER);
    assert_eq!(
        printer["side"],
        json!([
            {"said": "ready"},
            {"said": "jammed"},
            {"said": "colour ink low", "hue": "warning"},
            {"said": "black ink low", "hue": "warning"},
        ]),
        "a printer's own word wasn't said as it is, or each low cartridge wasn't said to act on"
    );
}

#[test]
fn each_value_asks_its_change_and_draws_its_control_as_it_will_stand() {
    let rows = made();
    let heat = row(&rows, &format!("{THERMOSTAT}:mode:heat"));
    let cool = row(&rows, &format!("{THERMOSTAT}:mode:cool"));
    assert_eq!(
        (side(&heat), side(&cool), &cool["name"]),
        (vec!["chosen"], Vec::<&str>::new(), &json!("Cool")),
        "only the mode it's in wasn't said as chosen"
    );
    assert_eq!(
        cool["acts"][0]["ask"],
        json!({
            "ask": "home", "do": "set", "device": "mac:02:00:00:00:00:0d",
            "control": "mode", "to": "cool",
        }),
        "a mode's row didn't ask its change as the daemon takes it"
    );
    let becomes = &cool["acts"][0]["becomes"];
    assert_eq!(
        (&becomes["key"], side(becomes)),
        (&json!(format!("{THERMOSTAT}:mode")), vec!["Cool"]),
        "a mode's row didn't draw the mode as it'll stand"
    );
    let level = row(&rows, &format!("{THERMOSTAT}:heat:21.5"));
    assert_eq!(
        (
            &level["name"],
            &level["acts"][0]["key"],
            &level["acts"][0]["ask"]["to"]
        ),
        (&json!("21.5 °C"), &json!("verb:home-set"), &json!("21.5")),
        "a set point's level wasn't named and asked in degrees"
    );
    assert_eq!(
        (
            side(&level["acts"][0]["becomes"]),
            side(&row(&rows, &format!("{THERMOSTAT}:heat:22.0"))),
        ),
        (vec!["21.5 °C"], vec!["chosen"]),
        "a level didn't draw its point as it'll stand, or the point's own wasn't chosen"
    );
}

#[test]
fn a_set_points_levels_stay_on_its_steps_within_its_bounds() {
    let near_coldest = levels(5.0, 35.0, 0.5, Some(5.5));
    assert_eq!(
        (
            near_coldest.first(),
            near_coldest.get(1),
            near_coldest.len()
        ),
        (
            Some(&("5.0".to_owned(), false)),
            Some(&("5.5".to_owned(), true)),
            8
        ),
        "levels went below the coldest, or the point wasn't chosen"
    );
    let near_hottest = levels(5.0, 35.0, 0.5, Some(34.5));
    assert_eq!(
        (near_hottest.last(), near_hottest.len()),
        (Some(&("35.0".to_owned(), false)), 8),
        "levels went above the hottest"
    );
    let unsaid = levels(5.0, 35.0, 0.5, None);
    assert_eq!(
        (
            unsaid.first().map(|(level, _)| level.as_str()),
            unsaid.len()
        ),
        (Some("17.0"), 13),
        "an unsaid point's levels weren't about the middle"
    );
    assert!(
        unsaid.iter().all(|(_, chosen)| !chosen),
        "an unsaid point had a level chosen: {unsaid:?}"
    );
    let between = levels(5.0, 35.0, 0.5, Some(21.9));
    assert_eq!(
        (
            between.first().map(|(level, _)| level.as_str()),
            between.iter().any(|(_, chosen)| *chosen)
        ),
        (Some("19.0"), false),
        "a point between steps wasn't put on the nearest, chosen nowhere"
    );
}

#[test]
fn a_word_only_a_device_says_is_said_as_it_is_never_as_another_phrase() {
    let mut network = network();
    for device in &mut network.devices {
        if let Some(television) = device.television.as_mut() {
            television.power = Some("showing".to_owned());
        }
        if let Some(thermostat) = device.thermostat.as_mut() {
            thermostat.running = Some("occupied".to_owned());
        }
    }
    let listed = rows_of(&network);
    assert_eq!(
        (
            side(&row(&listed, TELEVISION)),
            side(&row(&listed, THERMOSTAT))[1]
        ),
        (vec!["showing"], "occupied"),
        "a device's own word picked a phrase of the launcher's"
    );
}

/// The golden record with its TV owning to two apps, the first on its
/// screen, and answering or not.
fn with_apps(answering: bool) -> Network {
    let app = |id: &str, name: &str| ScreenApp {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let mut network = network();
    for device in &mut network.devices {
        if let Some(television) = device.television.as_mut() {
            television.answering = answering;
            television.app = Some(app("3201907018807", "Netflix"));
            television.apps = vec![
                app("3201907018807", "Netflix"),
                app("111299001912", "YouTube"),
            ];
        }
    }
    network
}

#[test]
fn a_tvs_apps_open_by_return_and_the_one_on_screen_closes_too() {
    let listed = rows_of(&with_apps(true));
    let apps = format!("{TELEVISION}:apps");
    assert_eq!(
        (
            row(&listed, &apps)["name"].clone(),
            side(&row(&listed, &apps))
        ),
        (json!("Apps"), vec!["Netflix"]),
        "the Apps row didn't say what's on screen"
    );
    let netflix = row(&listed, &format!("{apps}:3201907018807"));
    let youtube = row(&listed, &format!("{apps}:111299001912"));
    let asked = |verb: &str, act: &str, app: &str| {
        json!({"key": verb, "ask": {
            "ask": "home", "do": act, "device": "mac:02:00:00:00:00:90", "app": app,
        }})
    };
    assert_eq!(
        (
            &netflix["name"],
            &netflix["kind"],
            side(&netflix),
            &netflix["note"],
            &netflix["parent"]
        ),
        (
            &json!("Netflix"),
            &json!("app"),
            vec!["chosen"],
            &json!([{"said": "Living Room"}]),
            &json!(apps)
        ),
        "the app on screen wasn't an app named, chosen and noted by its TV"
    );
    assert_eq!(
        (&netflix["acts"], &youtube["acts"], side(&youtube)),
        (
            &json!([
                asked("verb:home-open", "open", "3201907018807"),
                asked("verb:home-close", "close", "3201907018807"),
            ]),
            &json!([asked("verb:home-open", "open", "111299001912")]),
            Vec::<&str>::new()
        ),
        "Return didn't open each app, or Close was offered off the screen"
    );
}

/// A TV showing no app net knows, on an input or after a look that failed,
/// keeps its apps' rows to open, says nothing beside its Apps row rather
/// than that its apps aren't known, and offers no app as chosen or to
/// close.
#[test]
fn a_tv_showing_no_known_app_offers_each_to_open_alone() {
    let mut network = with_apps(true);
    for device in &mut network.devices {
        if let Some(television) = device.television.as_mut() {
            television.app = None;
        }
    }
    let listed = rows_of(&network);
    let apps = format!("{TELEVISION}:apps");
    let each = |id: &str| {
        let one = row(&listed, &format!("{apps}:{id}"));
        let acts: Vec<Value> = (one["acts"].as_array().into_iter().flatten())
            .map(|act| act["key"].clone())
            .collect();
        (side(&one).len(), acts)
    };
    let open = vec![json!("verb:home-open")];
    assert_eq!(
        (
            side(&row(&listed, &apps)).len(),
            each("3201907018807"),
            each("111299001912")
        ),
        (0, (0, open.clone()), (0, open)),
        "a TV showing no known app said its apps weren't known, lost a row, or offered one \
         as chosen or to close"
    );
}

/// A TV owning only to apps the act refuses offers none of them, so its
/// Apps row says they aren't known, as for a TV owning to none, or that
/// they're known once it's on in standby, and still names the one on
/// screen by its name, with nothing to close. Beside an app the act
/// takes, a refused one leaves the row saying nothing, or its name while
/// on screen; and one on screen the TV doesn't list is said only by an
/// id the act takes, so no unvetted id reaches the launcher as text.
#[test]
fn a_tv_owning_only_to_apps_the_act_refuses_says_so_and_names_the_one_on_screen() {
    let app = |id: &str, name: &str| ScreenApp {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let (odd, netflix) = (app("a:b", "Odd"), app("3201907018807", "Netflix"));
    let apps = format!("{TELEVISION}:apps");
    let (on, standby) = (Some("on"), Some("standby"));
    let cases = [
        (on, vec![odd.clone()], None, "not known yet", 0),
        (on, vec![odd.clone()], Some(&odd), "Odd", 0),
        (standby, vec![odd.clone()], None, "known once it's on", 0),
        (on, vec![netflix.clone(), odd.clone()], None, "", 1),
        (on, vec![netflix.clone(), odd.clone()], Some(&odd), "Odd", 1),
        (on, Vec::new(), Some(&odd), "not known yet", 0),
        (on, vec![odd.clone()], Some(&netflix), "3201907018807", 0),
    ];
    for (power, owned, on_screen, wanted, rows) in cases {
        let mut network = with_apps(true);
        for device in &mut network.devices {
            if let Some(television) = device.television.as_mut() {
                television.power = power.map(str::to_owned);
                television.apps.clone_from(&owned);
                television.app = on_screen.cloned();
            }
        }
        let listed = rows_of(&network);
        let offered = listed.iter().filter(|one| one["parent"] == apps.as_str());
        let asked_odd = listed
            .iter()
            .flat_map(|one| one["acts"].as_array().into_iter().flatten());
        let odd_asks = asked_odd
            .filter(|act| act["ask"]["app"] == odd.id.as_str())
            .count();
        assert_eq!(
            (
                side(&row(&listed, &apps)).join(" "),
                offered.count(),
                odd_asks
            ),
            (wanted.to_owned(), rows, 0),
            "a TV {power:?} owning to {owned:?} with {on_screen:?} on screen said otherwise, \
             or offered an app the act refuses"
        );
    }
}

/// The launcher keys each row it makes by its thing, so a house of two
/// thermostats, its TV's apps and keys among it, holds no thing twice;
/// what's done leads with its verb and what's read with the place.
#[test]
fn every_row_is_its_own_thing_two_thermostats_or_not() {
    let mut network = with_apps(true);
    for (holds, id, name) in [
        (
            (|device: &Device| device.thermostat.is_some()) as fn(&Device) -> bool,
            "mac:02:00:00:00:00:e0",
            "thermostat 2",
        ),
        (
            |device| device.television.is_some(),
            "mac:02:00:00:00:00:e1",
            "TV 2",
        ),
    ] {
        assert!(
            network.devices.iter().all(|device| device.id != id),
            "the record already holds {id}, so the second device wouldn't be its own"
        );
        let first = network
            .devices
            .iter()
            .find(|device| holds(device))
            .expect("the record holds a thermostat and a TV");
        let mut second = first.clone();
        id.clone_into(&mut second.id);
        name.clone_into(&mut second.name);
        network.devices.push(second);
    }
    // The things join their parts on bare colons, sound only while every
    // device in the house is `mac:` and six octets.
    for (place, _) in places(&network) {
        let octets: Vec<&str> = place
            .device
            .strip_prefix("mac:")
            .unwrap_or_default()
            .split(':')
            .collect();
        assert!(
            octets.len() == 6
                && octets
                    .iter()
                    .all(|octet| octet.len() == 2 && octet.chars().all(|c| c.is_ascii_hexdigit())),
            "{} isn't `mac:` and six octets, so its things could run into another's",
            place.device
        );
    }
    let rows = rows_of(&network);
    let things: Vec<&str> = rows
        .iter()
        .map(|one| one["thing"].as_str().unwrap_or_default())
        .collect();
    let mut once = things.clone();
    once.sort_unstable();
    once.dedup();
    assert_eq!(
        once.len(),
        things.len(),
        "a thing was served twice: {things:#?}"
    );
    for one in &rows {
        let acted = ["choice", "press", "app"].contains(&one["kind"].as_str().unwrap_or_default());
        let thing = one["thing"].as_str().unwrap_or_default();
        assert!(
            thing.starts_with(if acted { "verb:" } else { "home:" }),
            "{thing} doesn't lead as its row does: {one:#}"
        );
    }
    let second = row(&rows, "row:home:mac:02:00:00:00:00:e0:heat:21.5");
    assert_eq!(
        (&second["thing"], &second["acts"][0]["key"]),
        (
            &json!("verb:home-set:mac:02:00:00:00:00:e0:heat:21.5"),
            &json!("verb:home-set")
        ),
        "a level isn't its own thing, or its act isn't the verb the words read"
    );
    assert_eq!(
        second["acts"][0]["becomes"]["thing"],
        json!("home:mac:02:00:00:00:00:e0:heat"),
        "a level doesn't draw its own device's control"
    );
    for tv in ["90", "e1"] {
        let device = format!("mac:02:00:00:00:00:{tv}");
        let thing = |key: &str| row(&rows, &format!("row:home:{device}:{key}"))["thing"].clone();
        assert_eq!(
            (thing("volume-up"), thing("apps:3201907018807")),
            (
                json!(format!("verb:home-louder:{device}")),
                json!(format!("verb:home-open:{device}:3201907018807"))
            ),
            "a TV's key or app isn't a thing of its own device"
        );
    }
}

#[test]
fn a_tv_not_answering_in_standby_or_owning_to_no_app_says_so_and_offers_none() {
    let silent = rows_of(&with_apps(false));
    let apps = format!("{TELEVISION}:apps");
    assert_eq!(
        side(&row(&silent, &apps)),
        vec!["not answering"],
        "a silent TV's Apps row didn't say so"
    );
    assert!(
        !silent.iter().any(|one| one["parent"] == apps.as_str()),
        "a silent TV's apps were offered"
    );
    assert_eq!(
        side(&row(&made(), &apps)),
        vec!["not known yet"],
        "a TV owning to no app yet didn't say its apps aren't known"
    );
    let mut standby = network();
    for device in &mut standby.devices {
        if let Some(television) = device.television.as_mut() {
            television.power = Some("standby".to_owned());
        }
    }
    assert_eq!(
        side(&row(&rows_of(&standby), &apps)),
        vec!["known once it's on"],
        "a TV in standby said its apps aren't known, as if net never learned them"
    );
}
