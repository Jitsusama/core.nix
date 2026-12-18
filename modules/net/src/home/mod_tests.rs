//! The tests of Home: which devices are in the house, the controls each is
//! declared with and where they stand, the answers, and the views at every
//! width, all over the golden record.
//!
//! Long because every device's place, its controls and its views share the
//! golden house, and a split would only copy it into each part.

use terminal_kit::Pen;
use terminal_kit::failure::shell_word;
use terminal_kit::layout::{self, Room};

use super::*;
use crate::model::{Day, Held, Network, Span};

/// The golden record, its thermostat heating to 22°C and its TV on.
fn network() -> Network {
    serde_json::from_str(include_str!("../../tests/network.json")).expect("the record reads")
}

/// Four seconds after the record was put together.
fn now(network: &Network) -> u64 {
    network.collected_at + 4
}

/// The widths every view is set at, as the network's views are.
const ROOMS: [Room; 4] = [
    Room::Cells(80),
    Room::Cells(100),
    Room::Cells(200),
    Room::Unbounded,
];

/// The text set at each width, held to fit it, and its words run together
/// so a width's wrapping doesn't matter.
fn set(view: impl Fn(Room) -> String) -> Vec<(String, String)> {
    ROOMS
        .into_iter()
        .map(|room| {
            let text = view(room);
            assert_eq!(layout::overrun(&text, room), None, "it runs over: {text}");
            let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
            (text, words)
        })
        .collect()
}

/// Where the golden record's TV stands among the house's places, after
/// its thermostat, its game console on the network, its printer and its
/// Apple TV.
const TV_AT: usize = 4;

/// Where the golden record's Apple TV stands among the house's places.
const APPLE_TV_AT: usize = 3;

/// Where the golden record's printer stands among the house's places.
const PRINTER_AT: usize = 2;

#[test]
fn the_house_holds_its_thermostats_tvs_consoles_and_printers_and_nothing_only_on_the_network() {
    let network = network();
    let house = places(&network);
    let kinds: Vec<(&str, Kind)> = house
        .iter()
        .map(|(place, _)| (place.name, place.kind))
        .collect();
    assert_eq!(
        kinds,
        vec![
            ("thermostat 1", Kind::Thermostat),
            ("game console 1", Kind::GameConsole),
            ("Printer", Kind::Printer),
            ("Apple TV", Kind::Television),
            ("Living Room", Kind::Television)
        ],
        "the house isn't its thermostat, its console, its printer, its Apple TV and its TV, in \
         the record's order"
    );
    let gone: Vec<(&str, Kind)> = away(&network)
        .iter()
        .map(|(place, _)| (place.name, place.kind))
        .collect();
    assert_eq!(
        gone,
        vec![("game console 2", Kind::GameConsole)],
        "the console off the network isn't in the house as one away"
    );
    let (place, device) = &house[0];
    assert_eq!(
        place.device, device.id,
        "a place doesn't name its device's entry on the network"
    );
}

#[test]
fn a_thermostat_is_declared_with_its_mode_and_set_points_and_their_bounds() {
    let network = network();
    let house = places(&network);
    let (place, _) = &house[0];
    let number = |name, now| Control::Number {
        name,
        least: 5.0,
        most: 35.0,
        step: 0.5,
        unit: "°C",
        now,
    };
    assert_eq!(
        place.controls,
        vec![
            Control::Choice {
                name: "mode",
                choices: vec!["off", "heat", "cool", "auto"],
                now: Some("heat".into()),
            },
            number("heat", Some(22.0)),
            number("cool", Some(25.0)),
        ],
        "heating to 22°C, its heat point isn't its one target, or a bound is off"
    );
}

#[test]
fn an_apple_tv_is_a_tv_of_the_house_with_its_power_and_the_keys_its_remote_presses() {
    let mut network = network();
    let house = places(&network);
    let (place, apple_tv) = &house[APPLE_TV_AT];
    let keys = |name, keys: &[&'static str]| Control::Keys {
        name,
        keys: keys.to_vec(),
    };
    assert_eq!(
        (place.answering, &place.controls),
        (
            true,
            &vec![
                Control::Choice {
                    name: "power",
                    choices: vec!["on", "standby"],
                    now: None,
                },
                keys("volume", &["volume-down", "volume-up"]),
                keys(
                    "remote",
                    &[
                        "up", "down", "left", "right", "ok", "back", "home", "play", "pause"
                    ]
                ),
            ]
        ),
        "the Apple TV, answering AirPlay, isn't declared with its power unsaid and its keys"
    );
    let pressed: Vec<&str> = crate::companion::remote::KEYS
        .iter()
        .map(|(word, _)| *word)
        .chain(["pause"])
        .collect();
    for (_, keys) in APPLE_TV_KEYS {
        for key in keys {
            assert!(
                pressed.contains(key),
                "{key} is declared, but an Apple TV's press has no key by that word"
            );
        }
    }
    let one = device_json(&network, place, apple_tv);
    assert_eq!(
        one["device"]["figures"],
        json!({"vendor": "Apple, Inc.", "model": "Apple TV 4K (1st generation)"}),
        "an Apple TV's figures aren't who made it and its model"
    );
    let view = device(
        &network,
        place,
        apple_tv,
        now(&network),
        &Pen::plain(),
        Room::Unbounded,
    );
    assert!(
        view.contains("volume-down, volume-up") && view.contains("Apple TV 4K"),
        "an Apple TV's view doesn't give its keys and its model: {view}"
    );
    // Heard by eero but not answering AirPlay, it's only on the network.
    let id = apple_tv.id.clone();
    let listed = network
        .devices
        .iter_mut()
        .find(|listed| listed.id == id)
        .expect("the record has the Apple TV");
    listed.detail.remove("airplay");
    assert!(
        places(&network)
            .iter()
            .all(|(place, _)| place.name != "Apple TV"),
        "an Apple TV silent to AirPlay is still in the house"
    );
}

#[test]
fn a_tv_is_declared_with_its_power_and_the_keys_it_presses() {
    let mut network = network();
    let house = places(&network);
    let (place, _) = &house[TV_AT];
    let keys = |name, keys: &[&'static str]| Control::Keys {
        name,
        keys: keys.to_vec(),
    };
    assert_eq!(
        place.controls,
        vec![
            Control::Choice {
                name: "power",
                choices: vec!["on", "standby"],
                now: Some("on".into()),
            },
            Control::Apps {
                name: "apps",
                apps: Vec::new(),
                now: None,
            },
            keys("volume", &["volume-down", "mute", "volume-up"]),
            keys(
                "remote",
                &[
                    "up", "down", "left", "right", "ok", "back", "home", "play", "pause"
                ]
            ),
            keys("input", &["source"]),
        ],
        "the TV, on, isn't declared with its power standing on, its apps and its keys"
    );
    for (_, keys) in TELEVISION_KEYS {
        for key in keys {
            assert!(
                crate::television::code(key).is_some(),
                "{key} is declared, but press has no key by that word"
            );
        }
    }
    for device in &mut network.devices {
        if let Some(television) = device.television.as_mut() {
            television.answering = false;
        }
    }
    let house = places(&network);
    assert_eq!(
        house[TV_AT].0.controls[0],
        Control::Choice {
            name: "power",
            choices: vec!["on", "standby"],
            now: None,
        },
        "a silent TV's power was said to stand where it last did"
    );
}

#[test]
fn in_auto_each_set_point_stands_at_its_end_of_the_range() {
    let mut network = network();
    let thermostat = network
        .devices
        .iter_mut()
        .find_map(|device| device.thermostat.as_mut())
        .expect("the record has a thermostat");
    thermostat.mode = Some("auto".into());
    let house = places(&network);
    let (place, _) = &house[0];
    let stands: Vec<Option<f64>> = place
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Number { now, .. } => Some(*now),
            Control::Choice { .. } | Control::Keys { .. } | Control::Apps { .. } => None,
        })
        .collect();
    assert_eq!(
        stands,
        vec![Some(20.0), Some(25.0)],
        "in auto, heat and cool don't stand at the range's two ends"
    );
}

#[test]
fn the_answer_declares_each_control_and_gives_the_figures_in_the_records_shape() {
    let network = network();
    let answer = devices_json(&network);
    assert_eq!(answer["schema"], "net.home/1", "it isn't net.home/1");
    let thermostat = &answer["devices"][0];
    assert_eq!(
        thermostat["controls"][1],
        json!({
            "kind": "number", "name": "heat", "least": 5.0, "most": 35.0, "step": 0.5,
            "unit": "°C", "now": 22.0,
        }),
        "the heat point isn't declared whole"
    );
    assert_eq!(
        thermostat["controls"][0]["kind"], "choice",
        "the mode isn't declared as a choice"
    );
    assert_eq!(
        thermostat["figures"]["temperature_c"], 21.9,
        "the house's temperature isn't among its figures"
    );
    assert!(
        thermostat["read_at"]
            .as_str()
            .is_some_and(|at| at.contains('T')),
        "when it was read isn't said as a time: {}",
        thermostat["read_at"]
    );
    assert_eq!(
        answer["devices"][TV_AT]["figures"]["power"], "on",
        "the TV's power isn't among its figures"
    );
    assert_eq!(
        (&thermostat["network"], &answer["devices"][TV_AT]["network"]),
        (
            &json!("net devices 'thermostat 1'"),
            &json!("net devices 'Living Room'")
        ),
        "a place's answer didn't name the line to its entry on the network"
    );
    let house = places(&network);
    let (place, device) = &house[TV_AT];
    let one = device_json(&network, place, device);
    assert_eq!(
        (&one["schema"], &one["device"]["network"]),
        (
            &json!("net.home-device/1"),
            &json!("net devices 'Living Room'")
        ),
        "one device isn't net.home-device/1 leading back to its entry on the network"
    );
}

/// The golden record with its TV renamed `name`, and the line to its
/// place and to its entry, each with the word it names it by.
fn renamed(name: &str) -> (Network, String, String) {
    let mut network = network();
    let at = network
        .devices
        .iter()
        .position(|device| device.id == TELEVISION)
        .expect("the TV");
    network.devices[at].name = name.to_owned();
    let tv = &network.devices[at];
    let home = line(&network, tv).expect("its place");
    let entry = entry(&network, tv);
    (network, home, entry)
}

/// The golden record's TV, by its id.
const TELEVISION: &str = "mac:02:00:00:00:00:90";

#[test]
fn each_line_finds_its_own_device_again_whatever_the_device_calls_itself() {
    let plain = "a".repeat(32);
    // 31 cells with its space, 33 quoted: one past the room.
    let spaced = format!("{} {}", "a".repeat(15), "b".repeat(15));
    // Fifteen letters two cells wide, 32 quoted, and one more, 34.
    let wide = "客".repeat(15);
    let wider = "客".repeat(16);
    // Each name, and the word its lines name it by as a shell hands it
    // on: its name where that finds it alone and draws as written, else
    // its id.
    for (name, by) in [
        ("Living Room", "Living Room"),
        ("Lounge", "Lounge"),
        ("Joel's TV", "Joel's TV"),
        ("TV'", "TV'"),
        ("back\\slash", "back\\slash"),
        (plain.as_str(), plain.as_str()),
        ("Café", "Café"),
        ("Łódź", "Łódź"),
        ("Ångström", "Ångström"),
        ("Øre ÿ", "Øre ÿ"),
        ("Āra đ", "Āra đ"),
        ("Ĵo", "Ĵo"),
        ("Ŀ Ő Ŕ Ŧ ž", "Ŀ Ő Ŕ Ŧ ž"),
        ("いま", "いま"),
        ("コーヒー", "コーヒー"),
        ("\u{3400}", "\u{3400}"),
        ("テレビ", "テレビ"),
        ("거실", "거실"),
        (wide.as_str(), wide.as_str()),
        ("Den", TELEVISION),
        ("den", TELEVISION),
        ("--json", TELEVISION),
        ("10.0.0.30", TELEVISION),
        ("mac:02:00:00:00:00:0d", TELEVISION),
        ("Living\u{7}Room", TELEVISION),
        ("Living\u{200b}Room", TELEVISION),
        ("Living\u{200d}Room", TELEVISION),
        ("Living\u{ad}Room", TELEVISION),
        ("Living\u{a0}Room", TELEVISION),
        ("Living\u{202f}Room", TELEVISION),
        ("Living Room\u{fe0f}", TELEVISION),
        ("Living\u{2800}Room", TELEVISION),
        ("Living\u{3164}Room", TELEVISION),
        ("Living\u{115f}Room", TELEVISION),
        ("Living\u{ffa0}Room", TELEVISION),
        ("TV \u{e000}", TELEVISION),
        ("TV \u{10fffd}", TELEVISION),
        ("TV \u{378}", TELEVISION),
        ("Living R\u{43e}\u{43e}m", TELEVISION),
        ("Living R\u{3bf}om", TELEVISION),
        ("\u{212a}itchen", TELEVISION),
        ("Joel\u{2019}s TV", TELEVISION),
        ("\u{132}ssel", TELEVISION),
        ("Liv\u{131}ng", TELEVISION),
        ("\u{138}itchen", TELEVISION),
        ("\u{149}", TELEVISION),
        ("\u{17f}oo", TELEVISION),
        ("2\u{d7}4", TELEVISION),
        ("\u{f7}", TELEVISION),
        ("\u{ff34}\u{ff36}", TELEVISION),
        ("Joe\u{13e}s TV", TELEVISION),
        ("\u{13d}", TELEVISION),
        ("\u{10f}", TELEVISION),
        ("\u{110}en", TELEVISION),
        ("S\u{153}ur", TELEVISION),
        ("\u{152}", TELEVISION),
        ("T\u{165}", TELEVISION),
        ("か\u{3099}", TELEVISION),
        ("EERO:2003", TELEVISION),
        ("MODEM", TELEVISION),
        ("10.0.0.90", TELEVISION),
        ("10.0.0.250", TELEVISION),
        ("FE80::99", TELEVISION),
        ("mac:02:00:00:00:00:ee", TELEVISION),
        ("02:00:00:00:00:EE", TELEVISION),
        (" Living Room", TELEVISION),
        ("Living Room ", TELEVISION),
        ("Cafe\u{301}", TELEVISION),
        ("ห้องนั่งเล่น", TELEVISION),
        ("Living  Room", TELEVISION),
        (wider.as_str(), TELEVISION),
        (spaced.as_str(), TELEVISION),
        (&"a".repeat(33), TELEVISION),
    ] {
        let (network, home, entry) = renamed(name);
        let quoted = shell_word(by);
        assert_eq!(
            (home.as_str(), entry.as_str()),
            (
                format!("home devices {quoted}").as_str(),
                format!("net devices {quoted}").as_str()
            ),
            "a TV called {name:?} wasn't named by a word that finds it alone"
        );
        let found = crate::views::find(&network, by);
        assert_eq!(
            found.map(|device| device.id.as_str()).ok(),
            Some(TELEVISION),
            "{by:?} didn't find the TV called {name:?} again"
        );
    }
}

#[test]
fn the_house_is_a_line_each_saying_what_it_is_does_and_is_set_to() {
    let network = network();
    for (text, words) in set(|room| devices(&network, now(&network), &Pen::plain(), room)) {
        assert!(
            words.contains("thermostat 1") && words.contains("Living Room"),
            "a device in the house is missing: {text}"
        );
        assert!(
            !words.contains("Study"),
            "a device only on the network is in the house: {text}"
        );
    }
    let wide = devices(&network, now(&network), &Pen::plain(), Room::Unbounded);
    let words = wide.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("21.9°C, heating heat to 22.0°C"),
        "the thermostat's line doesn't say the house now and what it's set to: {wide}"
    );
}

#[test]
fn an_empty_house_says_so_and_how_a_device_joins_it_in_lines_that_end() {
    let mut network = network();
    for device in &mut network.devices {
        device.thermostat = None;
        device.television = None;
        device.roles.clear();
        device.detail.remove("airplay");
    }
    network.offline.clear();
    for (text, words) in set(|room| devices(&network, now(&network), &Pen::plain(), room)) {
        assert!(
            words.contains("No device in the house is known yet.")
                && words.contains("A thermostat joins once paired, and a TV once it answers.")
                && words.contains("A game console joins once eero has seen it on the network.")
                && text.ends_with('\n'),
            "the empty house wasn't said as three whole lines: {text:?}"
        );
    }
}

#[test]
fn a_thermostat_shows_its_controls_then_the_house_then_its_place_on_the_network() {
    let network = network();
    let house = places(&network);
    let (place, device) = &house[0];
    for (text, words) in
        set(|room| super::device(&network, place, device, now(&network), &Pen::plain(), room))
    {
        let at = |what: &str| {
            words
                .find(what)
                .unwrap_or_else(|| panic!("{what} isn't shown: {text}"))
        };
        assert!(
            at("CONTROLS") < at("NOW") && at("NOW") < at("NETWORK"),
            "its controls, the house now and its place on the network aren't in that order: \
             {text}"
        );
        at("mode heat · off, heat, cool, auto");
        at("heat 22.0°C · 5.0°C to 35.0°C, by 0.5");
        at("temperature 21.9°C, 47% humidity");
        at("Bedroom 20.5°C, empty");
        at("its entry net devices 'thermostat 1'");
    }
}

/// The golden record with its thermostat's day as `over_s` of net's
/// readings say it: lowest at 19.6°C eight hours before `now`, heating
/// 2 h 14 m, never cooling, heating to 22°C for 18 h, then in auto.
fn with_a_day(over_s: u64) -> Network {
    let mut network = network();
    let now = now(&network);
    let thermostat = (network.devices.iter_mut())
        .find_map(|device| device.thermostat.as_mut())
        .expect("the record has a thermostat");
    thermostat.day = Some(Day {
        over_s,
        temperature_c: Some(Span {
            low: 19.6,
            low_at: now - 8 * 3_600,
            high: 22.4,
            high_at: now - 2 * 3_600,
        }),
        humidity: Some(Span {
            low: 41.0,
            low_at: now - 6 * 3_600,
            high: 52.0,
            high_at: now - 3_600,
        }),
        heating_s: 8_040,
        cooling_s: 0,
        settings: vec![
            Held {
                mode: Some("heat".into()),
                target_c: Some(22.0),
                heat_below_c: None,
                cool_above_c: None,
                held_s: 18 * 3_600,
            },
            Held {
                mode: Some("auto".into()),
                target_c: None,
                heat_below_c: Some(20.0),
                cool_above_c: Some(25.0),
                held_s: 5 * 3_600 + 59 * 60,
            },
        ],
    });
    network
}

#[test]
fn a_thermostat_shows_its_day_after_the_house_now_and_before_the_network() {
    let network = with_a_day(86_400);
    let house = places(&network);
    let (place, device) = &house[0];
    for (text, words) in
        set(|room| super::device(&network, place, device, now(&network), &Pen::plain(), room))
    {
        let at = |what: &str| {
            words
                .find(what)
                .unwrap_or_else(|| panic!("{what} isn't shown: {text}"))
        };
        assert!(
            at("NOW") < at("DAY") && at("DAY") < at("NETWORK"),
            "its day isn't between the house now and the network: {text}"
        );
        at("over the last day");
        at("temperature lowest 19.6°C 8 h ago, highest 22.4°C 2 h ago");
        at("humidity lowest 41% 6 h ago, highest 52% 1 h ago");
        at("heating 2 h 14 m");
        at("cooling not at all");
        at("held heat to 22.0°C for 18 h held auto, 20.0°C to 25.0°C for 5 h 59 m");
    }
    let network = with_a_day(3 * 3_600);
    let house = places(&network);
    let (place, device) = &house[0];
    let text = super::device(
        &network,
        place,
        device,
        now(&network),
        &Pen::plain(),
        Room::Unbounded,
    );
    assert!(
        text.contains("the last 3 h"),
        "a short day doesn't say how far it reaches: {text}"
    );
}

#[test]
fn a_thermostat_net_hasnt_read_before_shows_no_day() {
    let network = network();
    let house = places(&network);
    let (place, device) = &house[0];
    let text = super::device(
        &network,
        place,
        device,
        now(&network),
        &Pen::plain(),
        Room::Unbounded,
    );
    assert!(
        !text.contains("DAY"),
        "a day was shown without readings: {text}"
    );
}

#[test]
fn the_answer_carries_a_thermostats_day_among_its_figures() {
    let network = with_a_day(86_400);
    let house = places(&network);
    let (place, device) = &house[0];
    let answer = device_json(&network, place, device);
    let day = &answer["device"]["figures"]["day"];
    assert_eq!(
        (
            &day["over_s"],
            &day["heating_s"],
            &day["temperature_c"]["low"]
        ),
        (&json!(86_400), &json!(8_040), &json!(19.6)),
        "net.home-device/1 doesn't carry the day: {answer}"
    );
    assert_eq!(
        day["settings"][0],
        json!({
            "mode": "heat", "target_c": 22.0, "heat_below_c": null, "cool_above_c": null,
            "held_s": 64_800,
        }),
        "its longest setting isn't said whole"
    );
}

#[test]
fn a_tv_shows_its_power_its_keys_and_its_apps() {
    let network = network();
    let house = places(&network);
    let (place, device) = &house[TV_AT];
    for (text, words) in
        set(|room| super::device(&network, place, device, now(&network), &Pen::plain(), room))
    {
        for shown in [
            "power on · on, standby",
            "volume volume-down, mute, volume-up",
            "input source",
            "apps home devices 'Living Room' apps",
        ] {
            assert!(words.contains(shown), "{shown} isn't shown: {text}");
        }
        // Each heading must be found, since a missing one would read as
        // coming first.
        let at = |what: &str| {
            words
                .find(what)
                .unwrap_or_else(|| panic!("{what} isn't shown: {text}"))
        };
        assert!(
            at("CONTROLS") < at("NOW"),
            "its controls don't come before what it says now: {text}"
        );
    }
}

#[test]
fn a_tvs_apps_show_by_name_beside_the_one_on_screen_only_while_it_answers() {
    let app = |id: &str, name: &str| ScreenApp {
        id: id.to_owned(),
        name: name.to_owned(),
    };
    let apps = vec![
        app("3201907018807", "Netflix"),
        app("111299001912", "YouTube"),
    ];
    // One on screen that isn't among its apps stands by its id.
    for (answering, on_screen, shown) in [
        (true, "3201907018807", "apps Netflix · Netflix, YouTube"),
        (true, "99", "apps 99 · Netflix, YouTube"),
        (false, "3201907018807", "apps Netflix, YouTube"),
    ] {
        let mut network = network();
        for device in &mut network.devices {
            if let Some(television) = device.television.as_mut() {
                television.answering = answering;
                television.app = Some(app(on_screen, on_screen));
                television.apps.clone_from(&apps);
            }
        }
        let house = places(&network);
        let (place, device) = &house[TV_AT];
        assert_eq!(
            place.controls[1],
            Control::Apps {
                name: "apps",
                apps: apps.clone(),
                now: answering.then(|| on_screen.to_owned()),
            },
            "a TV's apps, or the one on its screen while it answers, weren't declared"
        );
        for (text, words) in
            set(|room| super::device(&network, place, device, now(&network), &Pen::plain(), room))
        {
            assert!(words.contains(shown), "{shown} isn't shown: {text}");
        }
    }
}

#[test]
fn a_tvs_page_names_it_in_every_line_by_the_word_that_finds_it_again() {
    let widest = "a".repeat(32);
    for (name, by, rooms) in [
        ("Den", TELEVISION, &ROOMS[..]),
        // The widest name kept stays on one row down to 61 cells.
        (widest.as_str(), widest.as_str(), &[Room::Cells(61)][..]),
    ] {
        let (network, ..) = renamed(name);
        let house = places(&network);
        let (place, device) = house
            .iter()
            .find(|(_, device)| device.id == TELEVISION)
            .expect("the TV");
        for &room in rooms {
            let text = super::device(&network, place, device, now(&network), &Pen::plain(), room);
            assert_eq!(layout::overrun(&text, room), None, "it runs over: {text}");
            for shown in [
                format!("home devices {by} apps"),
                format!("net devices {by}"),
            ] {
                assert!(
                    text.lines().any(|row| row.ends_with(&shown)),
                    "a TV called {name:?} has no row ending {shown} at {room:?}: {text}"
                );
            }
        }
    }
}

#[test]
fn a_printer_says_what_its_doing_its_ink_and_pages_and_holds_no_control() {
    let network = network();
    let house = places(&network);
    let (place, device) = &house[PRINTER_AT];
    assert_eq!(
        (place.kind, place.answering, place.controls.len()),
        (Kind::Printer, true, 0),
        "the printer isn't a printer that answers with no control"
    );
    for (text, words) in
        set(|room| super::device(&network, place, device, now(&network), &Pen::plain(), room))
    {
        for shown in [
            "doing out of paper, saving power",
            "colour ink 60% left, ok",
            "black ink 50% left, ok",
            "pages printed 1900",
            "model OfficeJet 3830",
            "its entry net devices Printer",
        ] {
            assert!(words.contains(shown), "{shown} isn't shown: {text}");
        }
        assert!(
            !words.contains("CONTROLS"),
            "a printer showed controls: {text}"
        );
    }
    let one = device_json(&network, place, device);
    assert_eq!(
        (&one["device"]["kind"], &one["device"]["figures"]),
        (&json!("printer"), &json!(device.printer)),
        "a printer's answer isn't a printer with its block in the record's shape"
    );
    let wide = devices(&network, now(&network), &Pen::plain(), Room::Unbounded);
    let words = wide.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("Printer printer out of paper, saving power"),
        "the printer's line doesn't say what it's doing: {wide}"
    );
}

#[test]
fn a_printer_says_a_low_cartridge_and_one_that_didnt_answer_says_so() {
    let mut network = network();
    let printer = network
        .devices
        .iter_mut()
        .find_map(|device| device.printer.as_mut())
        .expect("the record's printer");
    printer.state = vec!["ready".to_owned()];
    printer.ink[1].state = Some("very low".to_owned());
    let wide = devices(&network, now(&network), &Pen::plain(), Room::Unbounded);
    let words = wide.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("Printer printer ready, black ink low"),
        "a low cartridge isn't said on the printer's line: {wide}"
    );
    for device in &mut network.devices {
        device.printer = None;
    }
    let house = places(&network);
    let (place, _) = &house[PRINTER_AT];
    assert_eq!(
        (place.kind, place.answering),
        (Kind::Printer, false),
        "a printer whose pages didn't answer this minute was said to answer"
    );
}

#[test]
fn a_console_on_the_network_is_on_with_no_control_and_says_what_it_is() {
    let network = network();
    let house = places(&network);
    let (place, device) = &house[1];
    assert_eq!(
        (place.answering, place.away, place.controls.len()),
        (true, false, 0),
        "a console on the network isn't on and here with no control"
    );
    for (text, words) in
        set(|room| super::device(&network, place, device, now(&network), &Pen::plain(), room))
    {
        for shown in [
            "doing on",
            "model Switch",
            "its entry net devices 'game console 1'",
        ] {
            assert!(words.contains(shown), "{shown} isn't shown: {text}");
        }
        assert!(
            !words.contains("CONTROLS"),
            "a console showed controls: {text}"
        );
    }
    let one = device_json(&network, place, device);
    assert_eq!(
        (&one["device"]["kind"], &one["device"]["figures"]),
        (
            &json!("game-console"),
            &json!({"vendor": "Nintendo Co.,Ltd", "model": "Switch"})
        ),
        "a console's answer isn't a game console with who made it and its model"
    );
}

#[test]
fn a_console_away_says_when_it_was_last_on_and_holds_no_address() {
    let network = network();
    let answer = devices_json(&network);
    let listed = answer["devices"]
        .as_array()
        .expect("the answer lists devices");
    // Whole, so a null `network` is told from a missing one, and no key
    // beyond the place's own, its figures and its entry can carry an
    // address; its time is RFC 3339, as every time in an answer is.
    assert_eq!(
        listed.last(),
        Some(&json!({
            "device": "mac:02:00:00:00:00:18",
            "name": "game console 2",
            "kind": "game-console",
            "answering": false,
            "read_at": null,
            "controls": [],
            "away": true,
            "last_on": "2026-11-07T21:38:27Z",
            "figures": {"vendor": "AzureWave Technology Inc.", "model": "Steam Deck"},
            "network": null,
        })),
        "the console away isn't listed last, whole and as itself"
    );
    for (text, words) in set(|room| devices(&network, now(&network), &Pen::plain(), room)) {
        assert!(
            words.contains("game console 2") && words.contains("away"),
            "the console away isn't in the house at every width: {text}"
        );
    }
    let wide = devices(&network, now(&network), &Pen::plain(), Room::Unbounded);
    let words = wide.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        words.contains("game console 1 game console on")
            && words.contains("game console 2 game console away last on 7 d 2 h ago"),
        "a console isn't said on, or away and when it was last on: {wide}"
    );
}

#[test]
fn a_console_is_away_once_and_never_while_a_device_on_the_network_holds_it() {
    let mut network = network();
    let gone = network.offline[0].clone();
    let off = |id: &str, mac: &str, role: Role| Offline {
        id: id.to_owned(),
        macs: vec![mac.to_owned()],
        roles: vec![role],
        ..gone.clone()
    };
    network.offline.extend([
        // The console on, by its id in another case, though the row was
        // given an address no device holds.
        off(
            "mac:02:00:00:00:00:0F",
            "02:00:00:00:00:3f",
            Role::GameConsole,
        ),
        // A console given the console on's address too, as a dock's, but
        // whose id names its own, which nothing on the network holds.
        Offline {
            name: "game console 3".to_owned(),
            macs: vec![
                "02:00:00:00:00:1f".to_owned(),
                "02:00:00:00:00:0f".to_owned(),
            ],
            ..off(
                "mac:02:00:00:00:00:1f",
                "02:00:00:00:00:1f",
                Role::GameConsole,
            )
        },
        // A device off with no console's role.
        off(
            "mac:02:00:00:00:00:2f",
            "02:00:00:00:00:2f",
            Role::Television,
        ),
    ]);
    let listed: Vec<(&str, &str, Option<u64>)> = away(&network)
        .iter()
        .map(|(place, _)| (place.device, place.name, place.last_on))
        .collect();
    assert_eq!(
        listed,
        [
            ("mac:02:00:00:00:00:18", "game console 2", gone.since),
            ("mac:02:00:00:00:00:1f", "game console 3", gone.since),
        ],
        "a console on, one away given a dock's address, or a device that's no console \
         was listed wrong, or out of the record's order"
    );
    let answer = devices_json(&network);
    let ids: Vec<String> = answer["devices"]
        .as_array()
        .expect("the answer lists devices")
        .iter()
        .map(|place| place["device"].as_str().unwrap_or("").to_ascii_lowercase())
        .collect();
    for id in &ids {
        assert_eq!(
            ids.iter().filter(|each| *each == id).count(),
            1,
            "a place was answered twice: {ids:?}"
        );
    }
    // A device a source other than eero names by an id that names no
    // address holds an away row of that id, and one whose id names an
    // address it holds, each in any case.
    let mut renamed = self::network();
    let held = renamed
        .devices
        .iter_mut()
        .find(|device| device.id == "mac:02:00:00:00:00:0f")
        .expect("the made-up house has its console on");
    held.id = "homekit:Deck".to_owned();
    renamed.offline.extend([
        off("HOMEKIT:deck", "02:00:00:00:00:4f", Role::GameConsole),
        off(
            "mac:02:00:00:00:00:0F",
            "02:00:00:00:00:3f",
            Role::GameConsole,
        ),
    ]);
    let listed: Vec<&str> = away(&renamed)
        .iter()
        .map(|(place, _)| place.device)
        .collect();
    assert_eq!(
        listed,
        ["mac:02:00:00:00:00:18"],
        "a console a device on holds by its id, or the address its id names, was listed away"
    );
}

#[test]
fn a_console_away_its_source_never_saw_on_answers_no_time() {
    let mut network = network();
    network.offline[0].since = None;
    let answer = devices_json(&network);
    assert_eq!(
        answer["devices"]
            .as_array()
            .expect("the answer lists devices")
            .last()
            .map(|place| &place["last_on"]),
        Some(&Value::Null),
        "a console away with no time answered one"
    );
}
