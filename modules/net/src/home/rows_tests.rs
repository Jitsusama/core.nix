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
fn row(rows: &[Value], key: &str) -> Value {
    rows.iter()
        .find(|row| row["key"] == key)
        .cloned()
        .unwrap_or_else(|| panic!("no row {key} among {rows:#?}"))
}

/// What a row's side says, item by item.
fn side(row: &Value) -> Vec<&str> {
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
    assert_eq!(
        laid.last(),
        Some(&("row:home:mac:02:00:00:00:00:90", None, 0)),
        "the TV wasn't the last row, with nothing inside it"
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
            {"label": "Temperature", "value": "21.9 °C"},
            {"label": "Humidity", "value": "47% humidity"},
            {"label": "Bedroom", "value": "20.5 °C, nobody there"},
            {"label": "Address", "value": "10.0.0.30"},
        ]),
        "the thermostat's drawer didn't hold its figures"
    );
    let television = row(&rows, "row:home:mac:02:00:00:00:00:90");
    assert_eq!(
        (side(&television), &television["acts"]),
        (
            vec!["on"],
            &json!([{"key": "verb:details", "step": "drawer"}])
        ),
        "the TV's row said other than on, or offered controls it hasn't yet"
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
