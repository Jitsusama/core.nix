//! The tests of the asks Home's rows send back: which are changes or
//! presses, and what one is answered where nothing can be changed. None
//! reaches a device: what's asked of a TV that would is refused first.

use super::*;

/// A change of `control` to `to` on the thermostat in the golden record.
fn set(control: &str, to: &str) -> Value {
    json!({
        "ask": "home", "do": "set", "device": "mac:02:00:00:00:00:0d",
        "control": control, "to": to,
    })
}

/// A key pressed on the TV in the golden record.
fn press(key: &str) -> Value {
    json!({"ask": "home", "do": "press", "device": TELEVISION, "key": key})
}

const TELEVISION: &str = "mac:02:00:00:00:00:90";

#[test]
fn a_change_a_row_offers_is_read_and_any_other_is_not() {
    let device = "mac:02:00:00:00:00:0d";
    let changed = |control, to| {
        Some(Asked::Set {
            device,
            control,
            to,
        })
    };
    let pressed = |key| {
        Some(Asked::Press {
            device: TELEVISION,
            key,
        })
    };
    for (asked, taken) in [
        (set("mode", "cool"), changed("mode", "cool")),
        (set("heat", "21.5"), changed("heat", "21.5")),
        (set("cool", "25"), changed("cool", "25")),
        (set("power", "standby"), changed("power", "standby")),
        (press("volume-up"), pressed("volume-up")),
        (press("pause"), pressed("pause")),
        // A key no row presses, the power key above all, is no ask of a
        // row's: power is set, as on or standby.
        (press("power"), None),
        (press("up"), None),
        (press(""), None),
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
    let answer = peered(gone.join("network.json"));
    // Asked on a connection of the case's own, so the asker read is it.
    let (stream, _other) = UnixStream::pair().expect("a connection to ask on");
    let asks = |asked: &Value| answer(asked, &stream);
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
fn a_device_of_another_kind_or_a_power_word_unknown_is_refused_before_anything_is_sent() {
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
    let refused = |asked: &Value, code: &str, said: &str| {
        assert_eq!(
            answered(&record, asked),
            json!({"error": {"code": code, "message": said, "said": said}}),
            "{asked} wasn't refused before anything was sent"
        );
    };
    let thermostat = "mac:02:00:00:00:00:0d";
    refused(
        &json!({
            "ask": "home", "do": "press", "device": thermostat, "key": "volume-up",
        }),
        "no-device",
        &format!("net knows no TV {thermostat}"),
    );
    refused(
        &json!({
            "ask": "home", "do": "set", "device": thermostat, "control": "power",
            "to": "on",
        }),
        "no-device",
        &format!("net knows no TV {thermostat}"),
    );
    refused(
        &json!({
            "ask": "home", "do": "set", "device": TELEVISION, "control": "power",
            "to": "off",
        }),
        "bad-ask",
        "a TV's power is on or standby, not off",
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_tv_in_standby_already_is_left_as_it_is() {
    let folder = std::env::temp_dir().join(format!("net-home-act-off-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("a folder for the record");
    let record = folder.join("network.json");
    let mut network: Network =
        serde_json::from_str(include_str!("../../tests/network.json")).expect("the record");
    for device in &mut network.devices {
        if let Some(television) = device.television.as_mut() {
            television.power = Some("standby".into());
        }
    }
    fs::write(
        &record,
        serde_json::to_string(&network).expect("the record written"),
    )
    .expect("the record");
    // Pressed, its power key would turn it on, which no case may do.
    assert_eq!(
        answered(
            &record,
            &json!({
                "ask": "home", "do": "set", "device": TELEVISION, "control": "power",
                "to": "standby",
            }),
        ),
        json!({"done": true}),
        "a TV already in standby wasn't left as it is"
    );
    let _ = fs::remove_dir_all(&folder);
}
