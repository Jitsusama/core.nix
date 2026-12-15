//! The cases for the Room Light's row, from the machine daemon's sensor
//! record as modules/machine's light.rs writes it; Displays.qml's row for
//! the same (its lightRows, with Power.js's roomLevel) moved here with it
//! on 2026-11-14.

use ready_rows::numbers::Numbers;
use serde_json::{Value, json};

use super::super::tests::told;
use super::super::{Held, Light, WATCH};
use super::*;

/// The room's sensor hearing `lux`, as light.rs says it.
fn sensing(lux: &Value) -> Value {
    json!({"key": "light:iio:device0", "kind": "light", "device": "iio:device0",
        "name": "als", "raw": 1234, "scale": 0.1, "offset": 0, "lux": lux})
}

/// The Room Light inside eDP-1 from `records`, read as `read` says, its
/// part named by its id.
fn row_of(records: &[Value], read: Reading) -> Option<Value> {
    served(&Light::of(records), read)
}

/// The Room Light inside eDP-1 of `light`, read as `read` says.
fn served(light: &Light, read: Reading) -> Option<Value> {
    let numbers = Numbers::default();
    let named = |id: &str| id.to_owned();
    let inside = Inside {
        name: "eDP-1",
        screen: "row:displays:display:eDP-1",
        named: &named,
        numbers: &numbers,
        now: 0,
    };
    let seen = Seen {
        light,
        reading: read,
        early: read == Reading::Waiting,
        now: 0,
        looked: true,
    };
    row(&seen, &inside, &told())
}

#[test]
fn the_room_light_says_what_the_sensor_hears_and_copies_it() {
    let room = row_of(&[sensing(&json!(123.4))], Reading::Read).expect("no Room Light");
    assert_eq!(
        (
            &room["key"],
            &room["thing"],
            &room["parent"],
            &room["depth"]
        ),
        (
            &json!("row:displays:room:eDP-1"),
            &json!("displays:eDP-1:room"),
            &json!("row:displays:display:eDP-1"),
            &json!(1)
        ),
        "the Room Light isn't inside the screen: {room}"
    );
    assert_eq!(
        room["name"], "room",
        "the Room Light isn't named as its part"
    );
    assert_eq!(room["side"], json!([{"said": "123 lx"}]), "{room}");
    assert_eq!(
        room["acts"],
        json!([{"key": "verb:copy", "copy": "123 lx"}]),
        "Return doesn't copy what it says"
    );
    assert_eq!(
        room["note"], "as the screen's sensor hears it, from dark to daylight",
        "the note doesn't say what the bar runs between"
    );
    let bar = room["graph"]["values"][0].as_f64().unwrap_or(-1.0);
    assert!(
        (bar - 0.5237).abs() < 0.0005,
        "123 lx isn't half way from dark to daylight: {bar}"
    );
}

#[test]
fn the_bar_runs_from_the_dark_to_daylight_as_the_eye_sees_it() {
    assert!(level(0.0).abs() < f64::EPSILON, "the dark fills the bar");
    assert!(
        level(-3.0).abs() < f64::EPSILON,
        "less than dark fills the bar"
    );
    assert!(
        (level(10_000.0) - 1.0).abs() < f64::EPSILON,
        "daylight doesn't fill it"
    );
    assert!(
        (level(80_000.0) - 1.0).abs() < f64::EPSILON,
        "sunlight runs past it"
    );
    assert!(
        level(5.0) > 0.15,
        "a dim room barely moves it: {}",
        level(5.0)
    );
}

#[test]
fn in_its_first_second_it_says_an_ellipsis_and_copies_nothing() {
    let waiting = row_of(&[sensing(&json!(123.4))], Reading::Waiting).expect("no Room Light");
    assert_eq!(waiting["side"], json!([{"said": "\u{2026}"}]), "{waiting}");
    assert_eq!(waiting["acts"], json!([]), "Return copies a light not read");
    assert_eq!(waiting["graph"]["values"], json!([0.0]), "{waiting}");
}

#[test]
fn with_no_lux_read_it_keeps_its_place_with_an_ellipsis_and_copies_nothing() {
    // Each way the row has no lux to say: a look the machine daemon
    // hasn't answered past its first second, a sensor that says none
    // with the light read, which is the first answer of every look, and
    // the same sensor before and after that second.
    let unread = [
        (json!(123.4), Reading::Unread, "not read past its second"),
        (Value::Null, Reading::Read, "read, its sensor saying none"),
        (Value::Null, Reading::Waiting, "in its first second"),
        (Value::Null, Reading::Unread, "unread, its sensor silent"),
    ];
    for (lux, read, when) in unread {
        let room = row_of(&[sensing(&lux)], read);
        let said = room.as_ref().map(|row| (&row["side"], &row["acts"]));
        assert_eq!(
            said,
            Some((&json!([{"said": "\u{2026}"}]), &json!([]))),
            "a light {when} doesn't keep its row with an ellipsis and no act: {room:?}"
        );
    }
}

#[test]
fn the_first_answer_of_a_look_takes_no_room_light_away() {
    // The machine daemon lets go of each sensor's lux as its last watch
    // ends, so the answer a look's watch begins with says none, and the
    // lux comes in a change about a tenth of a second after.
    let mut held = Held::default();
    held.look(true);
    let begun = json!({"id": WATCH, "records": [sensing(&Value::Null)]}).to_string();
    assert!(held.heard(&begun), "the watch's answer wasn't the light's");
    let first = served(&held.light(), held.reading);
    assert_eq!(
        first.as_ref().map(|row| &row["side"]),
        Some(&json!([{"said": "\u{2026}"}])),
        "the Room Light left at a look's first answer, to come back a moment later: {first:?}"
    );
    let told = json!({"id": WATCH, "changed": [sensing(&json!(123.4))]}).to_string();
    assert!(held.heard(&told), "the change wasn't the light's");
    let read = served(&held.light(), held.reading).expect("no Room Light once its lux is told");
    assert_eq!(
        read["acts"],
        json!([{"key": "verb:copy", "copy": "123 lx"}]),
        "the lux told after the first answer isn't what Return copies"
    );
}

#[test]
fn a_dark_room_is_a_reading_and_copies() {
    let dark = row_of(&[sensing(&json!(0))], Reading::Read).expect("no Room Light");
    assert_eq!(
        dark["acts"][0]["key"], "verb:copy",
        "a room heard dark is taken for a sensor saying nothing: {dark}"
    );
}

#[test]
fn no_sensor_serves_no_room_light() {
    assert_eq!(
        row_of(&[], Reading::Read),
        None,
        "a Room Light is served where nothing hears the room"
    );
}
