//! A thermostat read from an `/accessories` answer laid out as an ecobee
//! lays its own: the thermostat first, with its occupancy, then a room
//! sensor as an accessory of its own; types in both of HAP's forms.

use serde_json::json;

use super::*;

fn ecobees() -> Value {
    json!({"accessories": [
        {"aid": 1, "services": [
            {"iid": 1, "type": "0000003E-0000-1000-8000-0026BB765291", "characteristics": [
                {"iid": 2, "type": "23", "value": "Living Room", "perms": ["pr"]}
            ]},
            {"iid": 16, "type": "4A", "characteristics": [
                {"iid": 17, "type": "0F", "value": 1, "perms": ["pr", "ev"]},
                {"iid": 18, "type": "33", "value": 3, "perms": ["pr", "pw", "ev"]},
                {"iid": 19, "type": "11", "value": 20.6, "perms": ["pr", "ev"]},
                {"iid": 20, "type": "35", "value": 21.0, "perms": ["pr", "pw", "ev"]},
                {"iid": 21, "type": "36", "value": 0, "perms": ["pr", "pw", "ev"]},
                {"iid": 22, "type": "0000000D-0000-1000-8000-0026BB765291", "value": 25.5},
                {"iid": 23, "type": "12", "value": 20.0},
                {"iid": 24, "type": "10", "value": 38},
                {"iid": 27, "type": "23", "value": "Living Room"}
            ]},
            {"iid": 56, "type": "86", "characteristics": [
                {"iid": 57, "type": "71", "value": 1}
            ]}
        ]},
        {"aid": 2, "services": [
            {"iid": 1, "type": "3E", "characteristics": [
                {"iid": 2, "type": "23", "value": "Bedroom"}
            ]},
            {"iid": 55, "type": "8A", "characteristics": [
                {"iid": 56, "type": "11", "value": 18.9}
            ]},
            {"iid": 57, "type": "86", "characteristics": [
                {"iid": 58, "type": "71", "value": 0}
            ]}
        ]}
    ]})
}

#[test]
fn an_ecobee_is_read_as_what_it_is_now_and_what_its_set_to() {
    let thermostat = read(&ecobees()).expect("a thermostat");
    assert_eq!(
        (
            thermostat.name.as_deref(),
            thermostat.temperature_c,
            thermostat.humidity,
            thermostat.running,
            thermostat.mode,
        ),
        (
            Some("Living Room"),
            Some(20.6),
            Some(38.0),
            Some(Running::Heating),
            Some(Mode::Auto)
        ),
        "its name, temperature, humidity, what it's doing and its mode"
    );
    assert_eq!(
        (
            thermostat.target_c,
            thermostat.heat_below_c,
            thermostat.cool_above_c,
            thermostat.fahrenheit
        ),
        (Some(21.0), Some(20.0), Some(25.5), Some(false)),
        "its set points, the long-form type read as its short one, and Celsius"
    );
}

#[test]
fn its_writes_are_where_each_set_point_and_the_mode_live() {
    let writes = read(&ecobees()).expect("a thermostat").writes;
    let at = |iid| Some(At { aid: 1, iid });
    assert_eq!(
        writes,
        Writes {
            mode: at(18),
            target: at(20),
            heat_below: at(23),
            cool_above: at(22),
        },
        "each write is the thermostat's accessory and that characteristic's instance"
    );
}

#[test]
fn a_room_sensor_is_its_own_accessory_and_the_thermostats_occupancy_isnt_one() {
    let sensors = read(&ecobees()).expect("a thermostat").sensors;
    assert_eq!(
        sensors,
        vec![Sensor {
            name: "Bedroom".to_owned(),
            temperature_c: Some(18.9),
            occupied: Some(false),
        }],
        "the bedroom's sensor, and not the thermostat's own"
    );
}

#[test]
fn accessories_with_no_thermostat_hold_none() {
    let lights = json!({"accessories": [{"aid": 1, "services": [{"iid": 1, "type": "43"}]}]});
    assert_eq!(read(&lights), None, "a light isn't a thermostat");
    assert_eq!(read(&json!({})), None, "nothing is no thermostat");
}

#[test]
fn types_are_read_in_either_of_haps_forms() {
    for (kind, said) in [
        ("0000004A-0000-1000-8000-0026BB765291", "4A"),
        ("0000004a-0000-1000-8000-0026bb765291", "4A"),
        ("0F", "F"),
        ("4a", "4A"),
        (
            "E863F10F-079E-48FF-8F27-9C2605A29F52",
            "E863F10F-079E-48FF-8F27-9C2605A29F52",
        ),
    ] {
        assert_eq!(short(kind), said, "{kind}");
    }
}

#[test]
fn a_write_names_each_accessory_and_instance() {
    let body = written(&[
        (At { aid: 1, iid: 20 }, json!(21.5)),
        (At { aid: 1, iid: 18 }, json!(1)),
    ]);
    assert_eq!(
        body,
        json!({"characteristics": [
            {"aid": 1, "iid": 20, "value": 21.5},
            {"aid": 1, "iid": 18, "value": 1}
        ]}),
        "HAP's write body"
    );
}

#[test]
fn modes_go_by_word_and_by_haps_number() {
    for mode in Mode::ALL {
        assert_eq!(Mode::from_word(mode.word()), Some(mode), "{}", mode.word());
        assert_eq!(
            Mode::from_value(u64::from(mode.value())),
            Some(mode),
            "{}",
            mode.word()
        );
    }
    assert_eq!(Mode::from_word("HEAT"), Some(Mode::Heat), "any case");
    assert_eq!(Mode::from_word("eco"), None, "no such mode");
}
