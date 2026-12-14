//! The rows of game consoles eero lists as off the network: where each
//! sits, what it says, what finds it and which devices earn one.

use super::super::*;
use super::{made, model, named, side_and_note, told, words};

/// The names of `rows` in the place's order.
fn in_order(rows: &[Value]) -> Vec<&str> {
    rows.iter().filter_map(|row| row["name"].as_str()).collect()
}

fn keywords(row: &Value) -> Vec<&str> {
    row["keywords"]
        .as_array()
        .expect("a row's keywords are a list")
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

#[test]
fn a_game_console_away_is_a_row_after_the_devices_on_its_last_node() {
    let rows = made(&model());
    let names = in_order(&rows);
    let at = |name: &str| names.iter().position(|one| *one == name).expect(name);
    assert_eq!(
        at("game console 2") + 1,
        at("profile 1"),
        "the Deck, last on the Study, isn't after the Study's devices: {names:?}"
    );
    assert!(at("game console 2") > at("Study"), "{names:?}");
    let deck = named(&rows, "game console 2");
    assert_eq!(
        side_and_note(deck),
        ("away".into(), "<moment> · Steam Deck".into()),
        "it doesn't say it's away, since when and what it is"
    );
    assert_eq!(
        (&deck["note"][0]["said"], &deck["note"][0]["at"]),
        (&json!("last on {time}"), &json!(1_794_087_507_000_i64)),
        "its last on isn't eero's last active, in the launcher's words"
    );
    assert_eq!(
        (&deck["glyph"], &deck["depth"], &deck["held"]["node"]),
        (&json!("gamepad"), &json!(1), &json!("2002")),
        "it doesn't wear a console's mark inside its node"
    );
    assert_eq!(
        deck["drawer"], "drawer:eero:away:02:00:00:00:00:18",
        "it doesn't open what eero still says of it"
    );
    assert!(
        keywords(deck).contains(&"game console"),
        "it isn't found as a game console: {:?}",
        keywords(deck)
    );
    for gone in ["unknown computer 2", "phone 2"] {
        assert!(
            !names.contains(&gone),
            "{gone}, off and no console, is a row"
        );
    }
}

#[test]
fn consoles_away_sit_under_their_own_node_the_last_on_first() {
    // Both last on the Hall, the first node, so the place can't hold them
    // after every node instead; eero lists the Deck first, last on later.
    let mut model = model();
    model.devices_off[0].node = Some("2003".into());
    let second = &mut model.devices_off[1];
    second.kind = Some("game_console".into());
    second.name = Some("game console 3".into());
    second.node = Some("2003".into());
    let rows = made(&model);
    let names = in_order(&rows);
    let at = |name: &str| names.iter().position(|one| *one == name).expect(name);
    assert_eq!(
        &names[at("Hall")..at("Den")],
        [
            "Hall",
            "generic 3",
            "phone 1",
            "game console 2",
            "game console 3"
        ],
        "the consoles away aren't after the Hall's devices on, the last on first"
    );
}

#[test]
fn a_console_away_from_no_node_eero_lists_comes_after_every_node() {
    let mut model = model();
    model.devices_off[0].node = Some("gone".into());
    let rows = made(&model);
    let names = in_order(&rows);
    let at = |name: &str| names.iter().position(|one| *one == name).expect(name);
    assert_eq!(
        at("game console 2") + 1,
        at("profile 1"),
        "the console away from a node gone isn't last of the devices: {names:?}"
    );
    let deck: Vec<&Value> = rows
        .iter()
        .filter(|row| row["name"] == "game console 2")
        .collect();
    assert_eq!(deck.len(), 1, "it's a row other than once");
    // The row and its drawer come by two roads, by node and in all, and
    // only here do they part: the row must still name a drawer served.
    let served = crate::drawers::records(&model, &told(), &words(), &Numbers::default());
    assert!(
        served
            .iter()
            .any(|record| record["key"] == deck[0]["drawer"]),
        "its row names {} where no drawer is served",
        deck[0]["drawer"]
    );
}

#[test]
fn a_console_listed_both_on_and_off_is_on_alone() {
    let mut model = model();
    let on = model
        .devices
        .iter()
        .find(|device| device.kind.as_deref() == Some("game_console"))
        .expect("the contract has a console on")
        .mac
        .clone();
    model.devices_off[0].mac.clone_from(&on);
    let rows = made(&model);
    let thing = format!("eero:device:{on}");
    let away: Vec<&Value> = rows.iter().filter(|row| row["thing"] == thing).collect();
    assert_eq!(away.len(), 1, "the console on is two rows");
    assert_ne!(
        away[0]["side"],
        json!([{"said": "away"}]),
        "it reads as away"
    );
}

#[test]
fn a_steam_deck_eero_calls_generic_is_a_console_on_or_away() {
    let mut model = model();
    let deck = &mut model.devices[0];
    deck.kind = Some("generic".into());
    deck.hostname = Some("SteamDeck-hall".into());
    let on = deck.mac.clone();
    let off = &mut model.devices_off[0];
    off.kind = Some("generic".into());
    off.hostname = Some("steamdeck".into());
    let rows = made(&model);
    let row = |mac: &str| {
        rows.iter()
            .find(|row| row["thing"] == format!("eero:device:{mac}"))
            .unwrap_or_else(|| panic!("{mac} has no row"))
    };
    let off = row(&model.devices_off[0].mac);
    assert_eq!(
        row(&on)["glyph"],
        "gamepad",
        "the Deck on wears no console's mark"
    );
    assert_eq!(
        off["side"],
        json!([{"said": "away"}]),
        "the Deck off isn't away"
    );
    for (row, said) in [(row(&on), "on"), (off, "away")] {
        assert!(
            keywords(row).contains(&"game console"),
            "the Deck {said} isn't found as a game console: {:?}",
            keywords(row)
        );
    }
}

#[test]
fn a_host_name_makes_a_console_only_where_eero_knows_no_kind() {
    // The name a device gives itself is its own choice: it says a Deck
    // only where eero knows no better, and only as its start.
    let cases = [
        (Some("laptop_computer"), "steamdeck", false),
        (Some("phone"), "SteamDeck", false),
        (Some("generic"), "not-a-steamdeck", false),
        (Some("generic"), "steamdec\u{e9}k", false),
        (Some("generic"), "SteamDeck-hall", true),
        (Some("unknown_computer"), "steamdeck", true),
        (None, "steamdeck-2", true),
        (Some(""), "steamdeck", true),
    ];
    for (kind, hostname, console) in cases {
        let mut model = model();
        let off = &mut model.devices_off[0];
        off.kind = kind.map(str::to_owned);
        off.hostname = Some(hostname.into());
        let thing = format!("eero:device:{}", off.mac);
        let rows = made(&model);
        assert_eq!(
            rows.iter().any(|row| row["thing"] == thing),
            console,
            "a device off eero calls {kind:?}, named {hostname}, is taken otherwise"
        );
    }
}

#[test]
fn a_console_away_with_no_readable_last_on_says_none() {
    for last in [None, Some("yesterday-ish")] {
        let mut model = model();
        model.devices_off[0].last_active = last.map(str::to_owned);
        let rows = made(&model);
        assert_eq!(
            side_and_note(named(&rows, "game console 2")),
            ("away".into(), "Steam Deck".into()),
            "a last on eero gives as {last:?} is said"
        );
    }
}
