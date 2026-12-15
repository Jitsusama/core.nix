//! The cases for the Room Light's row, from the machine daemon's sensor
//! record as modules/machine's light.rs writes it; Displays.qml's row for
//! the same (its lightRows, with Power.js's roomLevel) moved here with it
//! on 2026-11-14.

use ready_rows::numbers::Numbers;
use serde_json::{Value, json};

use super::super::tests::{backlight, settled, told};
use super::super::{Held, Light, WATCH};
use super::*;

/// The room's sensor hearing `lux`, as light.rs says it; one saying no
/// lux says no count either, as the machine daemon's unheard leaves it.
fn sensing(lux: &Value) -> Value {
    let raw = if lux.is_null() {
        Value::Null
    } else {
        json!(1234)
    };
    json!({"key": "light:iio:device0", "kind": "light", "device": "iio:device0",
        "name": "als", "raw": raw, "scale": 0.1, "offset": 0, "lux": lux})
}

/// The Room Light inside eDP-1 from `records`, read as `read` says, in
/// its look's first second while that is still unread, its part named
/// by its id.
fn row_of(records: &[Value], read: Reading) -> Option<Value> {
    served(&Light::of(records), read, read == Reading::Waiting)
}

/// The Room Light inside eDP-1 as `held` stands.
fn held_row(held: &Held) -> Option<Value> {
    served(&held.light(), held.reading, held.early)
}

/// What a row says and what Return does on it.
fn told_of(row: Option<&Value>) -> Option<(&Value, &Value)> {
    row.map(|row| (&row["side"], &row["acts"]))
}

/// A row's key, what it says and what Return does on it.
fn placed(row: Option<&Value>) -> Option<(&Value, &Value, &Value)> {
    row.map(|row| (&row["key"], &row["side"], &row["acts"]))
}

/// A row saying `said`, which Return copies.
fn copied(said: &str) -> (Value, Value) {
    (
        json!([{"said": said}]),
        json!([{"key": "verb:copy", "copy": said}]),
    )
}

/// A row saying an ellipsis, which Return does nothing on.
fn unsaid() -> (Value, Value) {
    (json!([{"said": "\u{2026}"}]), json!([]))
}

/// The Room Light inside eDP-1 of `light`, read as `read` says, `early`
/// in its look's first second.
fn served(light: &Light, read: Reading, early: bool) -> Option<Value> {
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
        early,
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
fn a_lux_unsaid_in_a_looks_first_second_is_an_ellipsis_with_no_act() {
    // A look's first second, whatever is unsaid in it: nothing heard
    // yet, or the watch's first answer, which says no lux.
    let early = [
        (json!(123.4), Reading::Waiting, "held from the look before"),
        (Value::Null, Reading::Waiting, "its sensor saying none yet"),
        (Value::Null, Reading::Read, "read, its lux still to come"),
    ];
    for (lux, read, when) in early {
        let room = served(&Light::of(&[sensing(&lux)]), read, true);
        let (side, acts) = unsaid();
        assert_eq!(
            told_of(room.as_ref()),
            Some((&side, &acts)),
            "a light {when} isn't an ellipsis with no act in its first second: {room:?}"
        );
    }
}

#[test]
fn past_its_first_second_a_lux_unsaid_is_said_in_words_return_copies() {
    // Past the first second nothing is on its way, so the row says what
    // the drawer does and Return copies it: that the light isn't read,
    // the lux the backlight program last heard, or that none is heard.
    let program = settled(0.5, &json!(88), &Value::Null, true);
    let silent = settled(0.5, &Value::Null, &Value::Null, false);
    let late = [
        (
            vec![sensing(&json!(123.4))],
            Reading::Unread,
            "not read yet",
        ),
        (vec![sensing(&Value::Null)], Reading::Unread, "not read yet"),
        (vec![sensing(&Value::Null)], Reading::Read, "no light heard"),
        (
            vec![sensing(&Value::Null), silent],
            Reading::Read,
            "no light heard",
        ),
        (
            vec![sensing(&Value::Null), program],
            Reading::Read,
            "88.0 lx",
        ),
    ];
    for (records, read, says) in late {
        let room = served(&Light::of(&records), read, false);
        let (side, acts) = copied(says);
        assert_eq!(
            told_of(room.as_ref()),
            Some((&side, &acts)),
            "a light {read:?} past its first second doesn't say {says:?} and copy it: {room:?}"
        );
    }
    let records = [sensing(&Value::Null), program_at(88)];
    let heard = served(&Light::of(&records), Reading::Read, false).expect("no Room Light");
    let bar = heard["graph"]["values"][0].as_f64().unwrap_or(-1.0);
    assert!(
        (bar - level(88.0)).abs() < f64::EPSILON && bar > 0.0,
        "the bar isn't at the lux the row says the program last heard: {bar}"
    );
}

/// What the backlight program settled having last heard `lux`.
fn program_at(lux: u32) -> Value {
    settled(0.5, &json!(lux), &Value::Null, true)
}

/// A whole answer of the machine daemon's watch holding `records`.
fn answer(records: &[Value]) -> String {
    json!({"id": WATCH, "records": records}).to_string()
}

/// A change on the machine daemon's watch to `records`.
fn change(records: &[Value]) -> String {
    json!({"id": WATCH, "changed": records}).to_string()
}

/// The light held after one look that read `lux` and ended.
fn looked_once(lux: f64) -> Held {
    let mut held = Held::default();
    held.look(true);
    assert!(
        held.heard(&answer(&[backlight(), sensing(&json!(lux))])),
        "the first look's answer wasn't the light's"
    );
    held.look(false);
    held
}

#[test]
fn a_look_after_one_read_keeps_the_room_light_through_its_first_answer() {
    // The machine daemon lets go of each sensor's lux as its last watch
    // ends, so the answer a look's watch begins with says none, and the
    // lux comes in a change about a tenth of a second after. Every look
    // but the first begins holding the lux of the one before.
    let mut held = looked_once(123.4);
    let (side, acts) = copied("123 lx");
    let rested = held_row(&held);
    assert_eq!(
        told_of(rested.as_ref()),
        Some((&side, &acts)),
        "with nothing looking the row doesn't say the lux last read: {rested:?}"
    );
    let key = json!("row:displays:room:eDP-1");
    let (dots, none) = unsaid();
    held.look(true);
    let begun = held_row(&held);
    assert_eq!(
        placed(begun.as_ref()),
        Some((&key, &dots, &none)),
        "a look beginning over a lux held doesn't keep the row as an ellipsis: {begun:?}"
    );
    assert!(
        held.heard(&answer(&[backlight(), sensing(&Value::Null)])),
        "the watch's answer wasn't the light's"
    );
    let first = held_row(&held);
    assert_eq!(
        placed(first.as_ref()),
        Some((&key, &dots, &none)),
        "the Room Light left or changed at a look's first answer: {first:?}"
    );
    assert!(
        held.heard(&change(&[sensing(&json!(200))])),
        "the change wasn't the light's"
    );
    let (side, acts) = copied("200 lx");
    let read = held_row(&held);
    assert_eq!(
        placed(read.as_ref()),
        Some((&key, &side, &acts)),
        "the lux told after the first answer isn't what the row says and copies: {read:?}"
    );
    held.late(held.awaited());
    let after = held_row(&held);
    assert_eq!(
        told_of(after.as_ref()),
        Some((&side, &acts)),
        "the first second's end changed a lux already read: {after:?}"
    );
}

#[test]
fn a_first_answer_naming_no_sensor_keeps_the_one_held_until_its_second_ends() {
    // The machine daemon begins with no sensor listed and reads them
    // only once a watch is held (its main.rs's light_loop), so the first
    // watch after it starts is answered with no sensor at all, an empty
    // answer or the backlight alone, and the sensor comes in a change.
    for named in [vec![], vec![backlight()]] {
        let mut held = looked_once(123.4);
        held.look(true);
        assert!(
            held.heard(&answer(&named)),
            "the watch's answer wasn't the light's"
        );
        let (dots, none) = unsaid();
        let first = held_row(&held);
        assert_eq!(
            told_of(first.as_ref()),
            Some((&dots, &none)),
            "an answer naming {} records took the sensor held away, or said its old lux: \
             {first:?}",
            named.len()
        );
        assert!(
            held.heard(&change(&[sensing(&json!(50))])),
            "the change wasn't the light's"
        );
        held.late(held.awaited());
        let (side, acts) = copied("50.0 lx");
        let read = held_row(&held);
        assert_eq!(
            told_of(read.as_ref()),
            Some((&side, &acts)),
            "a sensor named again inside the first second left as that second ended: {read:?}"
        );
    }
}

#[test]
fn a_sensor_no_answer_names_by_its_looks_first_second_is_gone() {
    let mut held = looked_once(123.4);
    held.look(true);
    assert!(
        held.heard(&answer(&[backlight()])),
        "the watch's answer wasn't the light's"
    );
    held.late(held.awaited());
    assert_eq!(
        held_row(&held),
        None,
        "a sensor the machine daemon no longer names is served past the first second"
    );
    // One it says gone goes at once.
    let mut held = looked_once(123.4);
    held.look(true);
    assert!(
        held.heard(&answer(&[])),
        "the watch's answer wasn't the light's"
    );
    let gone = json!({"id": WATCH, "gone": ["light:iio:device0"]}).to_string();
    assert!(held.heard(&gone), "the change wasn't the light's");
    assert_eq!(held_row(&held), None, "a sensor said gone is still served");
}

#[test]
fn a_sensor_that_never_says_a_lux_is_said_so_once_the_first_second_ends() {
    let mut held = Held::default();
    held.look(true);
    assert!(
        held.heard(&answer(&[backlight(), sensing(&Value::Null)])),
        "the watch's answer wasn't the light's"
    );
    let (dots, none) = unsaid();
    let early = held_row(&held);
    assert_eq!(
        told_of(early.as_ref()),
        Some((&dots, &none)),
        "a lux still to come isn't an ellipsis: {early:?}"
    );
    held.late(held.awaited());
    let (side, acts) = copied("no light heard");
    let late = held_row(&held);
    assert_eq!(
        told_of(late.as_ref()),
        Some((&side, &acts)),
        "a sensor silent past the first second still reads as on its way: {late:?}"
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
