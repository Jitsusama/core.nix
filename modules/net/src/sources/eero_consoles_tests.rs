//! The tests of how eero's consoles off are folded by time: which Wi-Fi
//! address a console docked since takes, and which console off a dock's
//! address goes with.

use super::tests::{beside_a_switch_off, laptop_record, switch_mac};
use super::*;

use serde_json::json;

/// A Wi-Fi row off of a console named `switch`, by its address's last
/// part, last on at `at`.
fn switch_off_at(last: &str, at: &str) -> Value {
    json!({
        "mac": switch_mac(last), "name": "switch", "kind": "game_console",
        "ethernet": false, "last_active": at
    })
}

/// A wired row off of a console named `switch`, as `switch_off_at`.
fn dock_off_at(last: &str, at: &str) -> Value {
    let mut row = switch_off_at(last, at);
    row["ethernet"] = json!(true);
    row
}

/// When 1c and 1b, of `switch_off_at`, were last on: 7 and 2 November.
const LATER: u64 = 1_794_087_507;
const EARLIER: u64 = LATER - 5 * 86_400;

/// The ids and times of the consoles listed off, and the addresses of
/// the one on.
type Folded = (Vec<(String, Option<u64>)>, Vec<String>);

/// What eero's record reads as with a console named `Switch` docked
/// since `joined`, where eero says, and `off` its rows off.
fn docked_since(joined: Option<&str>, off: Value) -> Folded {
    on_since(("Switch", "game_console", true), joined, off)
}

/// What eero's record reads as with a device on of a name and eero's
/// kind, by a wire where it says so, since `joined`, and `off` the rows
/// off.
fn on_since((name, kind, wired): (&str, &str, bool), joined: Option<&str>, off: Value) -> Folded {
    let mut record = beside_a_switch_off(name, kind, wired);
    record["devices"][0]["first_active"] = json!(joined);
    record["devices_off"] = off;
    let heard = read(Ok(record), 1_794_092_100, Some(0));
    let on = heard.devices.iter().find(|device| device.name == name);
    (
        heard
            .offline
            .iter()
            .map(|off| (off.id.clone(), off.since))
            .collect(),
        on.map(|device| device.macs.clone()).unwrap_or_default(),
    )
}

#[test]
fn a_docked_console_takes_the_wifi_address_last_on_latest_before_it_joined() {
    let off = |last: &str, since| (format!("mac:{}", switch_mac(last)), since);
    let docked = |last: &str| vec![switch_mac("01"), switch_mac(last)];
    let both = || {
        json!([
            switch_off_at("1c", "2026-11-07T21:38:27.775Z"),
            switch_off_at("1b", "2026-11-02T21:38:27.775Z"),
        ])
    };
    for (case, joined, rows, want) in [
        (
            "docked five days ago, a second put away since",
            Some("2026-11-02T21:40:00Z"),
            both(),
            (vec![off("1c", Some(LATER))], docked("1b")),
        ),
        (
            "a second put away five days ago, docked since",
            Some("2026-11-07T21:40:00Z"),
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "its Wi-Fi heard a moment after it docked",
            Some("2026-11-07T21:35:00Z"),
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "its Wi-Fi heard ten minutes after it docked, still its own",
            Some("2026-11-07T21:28:27Z"),
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "its Wi-Fi heard a second past ten minutes after, another's",
            Some("2026-11-07T21:28:26Z"),
            both(),
            (vec![off("1c", Some(LATER))], docked("1b")),
        ),
        (
            "no time it joined, so the latest",
            None,
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "a time it joined that won't read, so the latest",
            Some("not a time"),
            both(),
            (vec![off("1b", Some(EARLIER))], docked("1c")),
        ),
        (
            "a row with no time beside one timed",
            Some("2026-11-07T21:40:00Z"),
            json!([
                {"mac": switch_mac("1d"), "name": "switch", "kind": "game_console"},
                switch_off_at("1c", "2026-11-07T21:38:27.775Z"),
            ]),
            (vec![off("1d", None)], docked("1c")),
        ),
        (
            "a row with no time alone, taken whenever it joined",
            Some("2026-11-02T21:40:00Z"),
            json!([{"mac": switch_mac("1d"), "name": "switch", "kind": "game_console"}]),
            (vec![], docked("1d")),
        ),
        (
            "a dock last on before it joined, taken as its own",
            Some("2026-11-07T21:40:00Z"),
            json!([dock_off_at("1e", "2026-11-07T21:38:27.775Z")]),
            (vec![], docked("1e")),
        ),
        (
            "a dock last on past ten minutes after it joined, a second's on a wire beside it",
            Some("2026-11-02T21:40:00Z"),
            json!([dock_off_at("1e", "2026-11-07T21:38:27.775Z")]),
            (vec![off("1e", Some(LATER))], vec![switch_mac("01")]),
        ),
    ] {
        assert_eq!(
            docked_since(joined, rows),
            want,
            "{case}: the docked console took another's address, or the one off was said \
             by another's time"
        );
    }
}

#[test]
fn a_dock_off_goes_whenever_to_a_console_on_wifi_of_its_name_and_to_nothing_else_on() {
    // A Steam Deck's Wi-Fi may stay joined while it's docked, so its dock
    // is last on days after its Wi-Fi joined; only its name and kind tie
    // the dock to it. eero_tests holds the other way round, a phone or
    // another name on a wire beside a Wi-Fi row off.
    let kept_off = vec![(format!("mac:{}", switch_mac("1e")), Some(LATER))];
    for (case, name, kind, want) in [
        (
            "a console of its name",
            "Switch",
            "game_console",
            (vec![], vec![switch_mac("01"), switch_mac("1e")]),
        ),
        (
            "a phone of its name",
            "Switch",
            "phone",
            (kept_off.clone(), vec![switch_mac("01")]),
        ),
        (
            "a console of another name",
            "Switch 2",
            "game_console",
            (kept_off.clone(), vec![switch_mac("01")]),
        ),
    ] {
        let dock = json!([dock_off_at("1e", "2026-11-07T21:38:27.775Z")]);
        assert_eq!(
            on_since((name, kind, false), Some("2026-11-02T21:40:00Z"), dock),
            want,
            "{case} on Wi-Fi took a dock off that isn't its, or left its own listed"
        );
    }
}

#[test]
fn a_second_console_off_by_its_dock_and_wifi_stays_one_beside_one_on_a_wire() {
    // One Switch on a wire since 2 November took its Wi-Fi off just
    // before; a second, switched off, left Wi-Fi on 6 November and its
    // dock on 7 November. The second's two rows are one console off, said
    // by its dock's time.
    let off = json!([
        dock_off_at("1e", "2026-11-07T21:38:27.775Z"),
        switch_off_at("1c", "2026-11-06T21:38:27.775Z"),
        switch_off_at("1b", "2026-11-02T21:38:27.775Z"),
    ]);
    assert_eq!(
        docked_since(Some("2026-11-02T21:40:00Z"), off),
        (
            vec![(format!("mac:{}", switch_mac("1e")), Some(LATER))],
            vec![switch_mac("01"), switch_mac("1b")]
        ),
        "a second console off beside one on a wire was split, lost, or given away"
    );
}

#[test]
fn a_dock_off_joins_the_console_off_whose_wifi_it_followed() {
    // Two consoles left Wi-Fi, on 2 and 7 November. A console leaves Wi-Fi
    // as it docks, so a dock goes with the one last on Wi-Fi latest
    // before it, and one last on before both with the one nearest after.
    let at_seven = (vec![switch_mac("1e")], Some(LATER));
    let at_two = (vec![switch_mac("1d")], Some(EARLIER));
    for (case, dock, want) in [
        (
            "a dock last on after both",
            "2026-11-07T22:38:27.775Z",
            vec![
                (vec![switch_mac("1f"), switch_mac("1e")], Some(LATER + 3600)),
                at_two.clone(),
            ],
        ),
        (
            "a dock last on between the two",
            "2026-11-03T21:38:27.775Z",
            vec![
                at_seven.clone(),
                (
                    vec![switch_mac("1f"), switch_mac("1d")],
                    Some(EARLIER + 86_400),
                ),
            ],
        ),
        (
            "a dock last on before both",
            "2026-11-01T21:38:27.775Z",
            vec![
                at_seven.clone(),
                (vec![switch_mac("1d"), switch_mac("1f")], Some(EARLIER)),
            ],
        ),
    ] {
        let mut record = laptop_record();
        record["devices_off"] = json!([
            switch_off_at("1d", "2026-11-02T21:38:27.775Z"),
            switch_off_at("1e", "2026-11-07T21:38:27.775Z"),
            dock_off_at("1f", dock),
        ]);
        let heard = read(Ok(record), 1_794_092_100, Some(0));
        let off: Vec<(Vec<String>, Option<u64>)> = heard
            .offline
            .into_iter()
            .map(|off| (off.macs, off.since))
            .collect();
        assert_eq!(
            off, want,
            "{case}: the dock went with another console off, or they weren't listed last on \
             first"
        );
    }
}

#[test]
fn two_consoles_docked_of_one_name_each_take_the_wifi_address_left_before_joining() {
    // Without times each takes the latest left in eero's order; with them,
    // each takes the one last on before it joined, in either order.
    let early = Some("2026-11-02T21:40:00Z");
    let late = Some("2026-11-07T21:40:00Z");
    for (case, joined, want) in [
        ("neither timed", [None, None], [["01", "1c"], ["02", "1b"]]),
        (
            "the first docked first",
            [early, late],
            [["01", "1b"], ["02", "1c"]],
        ),
        (
            "the second docked first",
            [late, early],
            [["01", "1c"], ["02", "1b"]],
        ),
    ] {
        let mut record = beside_a_switch_off("Switch", "game_console", true);
        record["devices"][0]["first_active"] = json!(joined[0]);
        let mut second = record["devices"][0].clone();
        second["mac"] = json!(switch_mac("02"));
        second["first_active"] = json!(joined[1]);
        if let Some(devices) = record["devices"].as_array_mut() {
            devices.push(second);
        }
        record["devices_off"] = json!([
            switch_off_at("1c", "2026-11-07T21:38:27.775Z"),
            switch_off_at("1b", "2026-11-02T21:38:27.775Z"),
        ]);
        let heard = read(Ok(record), 1_794_092_100, Some(0));
        let docked: Vec<Vec<String>> = heard
            .devices
            .iter()
            .filter(|device| device.name == "Switch")
            .map(|device| device.macs.clone())
            .collect();
        let want: Vec<Vec<String>> = want
            .iter()
            .map(|pair| pair.iter().copied().map(switch_mac).collect())
            .collect();
        assert_eq!(
            (heard.offline.len(), docked),
            (0, want),
            "{case}: two consoles docked didn't each take their own Wi-Fi address off"
        );
    }
}

#[test]
fn a_console_eero_lists_off_twice_is_said_once_on_or_away() {
    // The first row is taken, by the console docked or as the one away,
    // so the second, in any case, is the same console listed again. Its
    // Wi-Fi was last on just before the console joined, as one docking,
    // or days after, which alone would be a second console's.
    let at = "2026-11-02T21:38:27.775Z";
    let later = "2026-11-07T21:38:27.775Z";
    let away = |last: &str, since| {
        (
            vec![(format!("mac:{}", switch_mac(last)), Some(since))],
            vec![switch_mac("01")],
        )
    };
    for (case, on, rows, want) in [
        (
            "its Wi-Fi twice, docked since",
            ("Switch", "game_console", true),
            json!([switch_off_at("1b", at), switch_off_at("1b", at)]),
            (vec![], vec![switch_mac("01"), switch_mac("1b")]),
        ),
        (
            "its Wi-Fi twice, once as it docked and once days after",
            ("Switch", "game_console", true),
            json!([switch_off_at("1b", later), switch_off_at("1b", at)]),
            (vec![], vec![switch_mac("01"), switch_mac("1b")]),
        ),
        (
            "its Wi-Fi twice in two cases, away beside a phone",
            ("laptop", "phone", false),
            json!([switch_off_at("1c", at), switch_off_at("1C", at)]),
            away("1c", EARLIER),
        ),
        (
            "its Wi-Fi twice at two times, away beside a phone",
            ("laptop", "phone", false),
            json!([switch_off_at("1c", at), switch_off_at("1c", later)]),
            away("1c", LATER),
        ),
        (
            "away by its dock and its Wi-Fi, its Wi-Fi twice",
            ("laptop", "phone", false),
            json!([
                dock_off_at("1e", later),
                switch_off_at("1c", at),
                switch_off_at("1c", at)
            ]),
            away("1e", LATER),
        ),
    ] {
        assert_eq!(
            on_since(on, Some("2026-11-02T21:40:00Z"), rows),
            want,
            "{case}: a console listed off twice was said off beside on, or away twice"
        );
    }
}
