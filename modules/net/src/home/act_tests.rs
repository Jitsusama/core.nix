//! The tests of the asks Home's rows send back: which are changes, and
//! what one is answered where nothing can be changed.

use super::*;

/// A change of `control` to `to` on the thermostat in the golden record.
fn set(control: &str, to: &str) -> Value {
    json!({
        "ask": "home", "do": "set", "device": "mac:02:00:00:00:00:0d",
        "control": control, "to": to,
    })
}

#[test]
fn a_change_a_row_offers_is_read_and_any_other_is_not() {
    let device = "mac:02:00:00:00:00:0d";
    for (asked, taken) in [
        (set("mode", "cool"), Some((device, "mode", "cool"))),
        (set("heat", "21.5"), Some((device, "heat", "21.5"))),
        (set("cool", "25"), Some((device, "cool", "25"))),
        (set("fan", "on"), None),
        (set("heat", ""), None),
        (json!({"ask": "home", "do": "wake", "device": device}), None),
        (
            json!({"ask": "home", "do": "set", "control": "mode", "to": "off"}),
            None,
        ),
        (
            json!({"ask": "home", "do": "set", "device": 7, "control": "mode", "to": "off"}),
            None,
        ),
    ] {
        assert_eq!(parsed(&asked), taken, "{asked} was read wrongly");
    }
}

#[test]
fn only_homes_asks_are_answered_and_each_says_why_it_was_refused() {
    let gone = std::env::temp_dir().join(format!("net-home-act-{}", std::process::id()));
    let asks = own(gone.join("network.json"));
    assert_eq!(
        asks(&json!({"ask": "screen", "do": "set"})),
        None,
        "another daemon's ask was taken as Home's"
    );
    let refused = |code: &str, said: &str| {
        Some(json!({"error": {"code": code, "message": said, "said": said}}))
    };
    assert_eq!(
        asks(&set("fan", "on")),
        refused("bad-ask", "net doesn't know that change"),
        "a change no row offers wasn't refused as such"
    );
    assert_eq!(
        asks(&set("mode", "off")),
        refused("no-record", "net has no record of the house yet"),
        "a change with no record to find its device in wasn't refused as such"
    );
}

#[test]
fn a_device_that_is_no_thermostat_is_refused_before_anything_is_sent() {
    let folder = std::env::temp_dir().join(format!("net-home-act-tv-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("a folder for the record");
    let record = folder.join("network.json");
    fs::write(&record, include_str!("../../tests/network.json")).expect("the record");
    let television = json!({
        "ask": "home", "do": "set", "device": "mac:02:00:00:00:00:90",
        "control": "mode", "to": "off",
    });
    assert_eq!(
        answered(&record, &television),
        json!({"error": {
            "code": "no-device",
            "message": "net knows no thermostat mac:02:00:00:00:00:90",
            "said": "net knows no thermostat mac:02:00:00:00:00:90",
        }}),
        "a change asked of the TV wasn't refused as no thermostat"
    );
    let _ = fs::remove_dir_all(&folder);
}
