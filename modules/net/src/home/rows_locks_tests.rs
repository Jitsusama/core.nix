//! The tests of a door lock's rows: what its own row says, and that
//! locking is one Return while unlocking asks to be sure first.

use super::*;

/// A house of one lock, locked, its battery `battery`, answering or not.
fn house(battery: &str, answering: bool) -> Network {
    Network {
        locks: vec![Lock {
            id: "mac:02:00:00:00:00:0a".to_owned(),
            name: "Front Door".to_owned(),
            answering,
            read_at: Some(1_800_000_000),
            bolt: Some("locked".to_owned()),
            battery: Some(battery.to_owned()),
            mode: Some("normal".to_owned()),
            muted: Some(false),
            auto_lock_s: Some(30),
            reason: None,
        }],
        ..Network::default()
    }
}

const LOCK: &str = "row:home:mac:02:00:00:00:00:0a";

fn made(network: &Network) -> Vec<Value> {
    rows(network, &Words::launchers())
}

fn row(rows: &[Value], key: &str) -> Value {
    rows.iter()
        .find(|row| row["key"] == key)
        .cloned()
        .unwrap_or_else(|| panic!("no row {key} among {rows:#?}"))
}

fn said(row: &Value) -> Vec<&str> {
    row["side"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["said"].as_str())
        .collect()
}

#[test]
fn a_lock_comes_first_then_its_bolt_then_each_way_it_stands_then_the_ask() {
    let rows = made(&house("high", true));
    let keys: Vec<&str> = rows.iter().filter_map(|row| row["key"].as_str()).collect();
    let bolt = format!("{LOCK}:bolt");
    assert_eq!(
        keys,
        [
            LOCK.to_owned(),
            bolt.clone(),
            format!("{bolt}:locked"),
            format!("{bolt}:unlocked"),
            format!("{bolt}:unlocked:sure"),
        ],
        "the lock, its bolt, locked, unlocked and its ask"
    );
    assert_eq!(
        rows[0]["thing"], "home:mac:02:00:00:00:00:0a",
        "a lock's own thing, by its address"
    );
    assert_eq!(
        rows[0]["glyph"],
        Words::launchers().glyph("home:lock"),
        "wearing a lock's mark"
    );
}

#[test]
fn a_locks_row_says_its_bolt_and_its_battery_only_where_its_low() {
    assert_eq!(
        said(&row(&made(&house("high", true)), LOCK)),
        ["locked"],
        "a full battery unsaid"
    );
    let low = row(&made(&house("low", true)), LOCK);
    assert_eq!(said(&low), ["locked", "battery low"], "a low one said");
    assert_eq!(low["side"][1]["hue"], "warning", "in the warning hue");
    let silent = row(&made(&house("high", false)), LOCK);
    assert_eq!(
        said(&silent)[0],
        "not answering",
        "a lock that didn't answer says so first"
    );
}

#[test]
fn a_locks_drawer_holds_its_battery_mode_and_auto_lock() {
    let drawer = row(&made(&house("high", true)), LOCK)["drawer"].clone();
    let facts: Vec<(&str, &str)> = drawer["facts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|fact| Some((fact["name"].as_str()?, fact["said"].as_str()?)))
        .collect();
    assert_eq!(
        facts,
        [
            ("Battery", "high"),
            ("Mode", "normal"),
            ("Auto-Lock", "after 30 s")
        ],
        "each figure, named"
    );
}

#[test]
fn locking_is_one_return_and_unlocking_steps_into_an_ask() {
    let rows = made(&house("high", true));
    let locked = row(&rows, &format!("{LOCK}:bolt:locked"));
    assert_eq!(
        locked["acts"][0]["ask"]["to"], "locked",
        "Locked's Return locks it"
    );
    let unlocked = row(&rows, &format!("{LOCK}:bolt:unlocked"));
    assert_eq!(
        unlocked["acts"][0]["step"], "rows",
        "Unlocked only steps in"
    );
    assert!(
        unlocked["acts"][0].get("ask").is_none(),
        "and sends nothing itself"
    );
    let sure = row(&rows, &format!("{LOCK}:bolt:unlocked:sure"));
    assert_eq!(sure["sure"], true, "the ask is a row to be sure of");
    assert_eq!(sure["name"], "Unlock Front Door Now", "named by the lock");
    assert_eq!(
        sure["acts"][0]["ask"],
        json!({"ask": "home", "do": "set", "device": "mac:02:00:00:00:00:0a",
               "control": "bolt", "to": "unlocked"}),
        "its Return alone unlocks the door"
    );
}
