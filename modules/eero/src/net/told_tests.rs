//! What the Home Network's rows and drawers say of a device net reads
//! over its own interface: a thermostat answering, one gone quiet, and a
//! TV on and in standby, each in the launcher's words.

use ready_rows::numbers::Numbers;
use serde_json::{Value, json};

use crate::drawers;
use crate::net::Said;
use crate::rows::tests::{joined, model, told, words};
use crate::rows::{self, DOT};

/// The thermostat the contract's network lists.
const THERMOSTAT: &str = "02:00:00:00:00:0d";

/// The Samsung device it lists, which net tells is a TV.
const TV: &str = "02:00:00:00:00:15";

/// The row of the device at `mac`, made with what net tells.
fn row(net: &Said, mac: &str) -> Value {
    rows::rows(&model(), &words(), &Numbers::default(), None, net)
        .into_iter()
        .find(|row| row["thing"] == format!("eero:device:{mac}"))
        .unwrap_or_else(|| panic!("no row for {mac}"))
}

/// Every fact in the drawer of the device at `mac`, as its step lists
/// them, each as "Name: said" or "# Heading".
fn inside(net: &Said, mac: &str) -> Vec<String> {
    let records = drawers::records(&model(), net, &words(), &Numbers::default());
    let record = records
        .iter()
        .find(|record| record["key"] == drawers::device_key(mac))
        .unwrap_or_else(|| panic!("no drawer for {mac}"));
    record["drawer"]["inside"]
        .as_array()
        .expect("the drawer lists its facts")
        .iter()
        .map(|fact| match fact["heading"].as_str() {
            Some(heading) => format!("# {heading}"),
            None => format!(
                "{}: {}",
                fact["name"].as_str().unwrap_or("<time>"),
                fact["as"].as_str().map_or_else(
                    || fact["said"].as_str().unwrap_or("").to_owned(),
                    |form| { format!("<{form}>") }
                )
            ),
        })
        .collect()
}

/// net telling of the thermostat alone, quiet since it last read.
fn quiet() -> Said {
    Said::read(&json!({"devices": [
        {"name": "thermostat 1", "macs": [THERMOSTAT], "thermostat": {
            "answering": false, "read_at": 1_794_702_033_i64, "temperature_c": 21.9,
            "humidity": 47.0, "running": "heating", "mode": "auto", "target_c": null,
            "heat_below_c": 20.0, "cool_above_c": 25.0, "sensors": [],
        }},
    ]}))
}

/// net telling of the TV alone, at `power`.
fn tv(power: &str) -> Said {
    Said::read(&json!({"devices": [
        {"name": "Living Room", "macs": [TV], "television": {"power": power, "answering": true}},
    ]}))
}

/// net telling of the TV alone, on with Netflix on its screen, answering
/// as `answering` says.
fn showing(answering: bool) -> Said {
    Said::read(&json!({"devices": [
        {"name": "Living Room", "macs": [TV], "television": {
            "power": "on", "answering": answering,
            "app": {"id": "3201907018807", "name": "Netflix"},
        }},
    ]}))
}

#[test]
fn a_thermostat_says_its_temperature_and_what_its_doing_first() {
    let row = row(&told(), THERMOSTAT);
    assert_eq!(row["glyph"], "thermostat", "it wears a client's mark");
    assert_eq!(
        joined(&row["side"]),
        format!("21.9 °C{DOT}heating"),
        "its side isn't its temperature and what it's doing"
    );
    let note = joined(&row["note"]);
    assert!(
        note.starts_with(&format!("heat to 22.0 °C{DOT}47% humidity{DOT}")),
        "its note doesn't open with what it's set to and the humidity: {note}"
    );
    assert!(
        row["keywords"]
            .as_array()
            .is_some_and(|words| words.iter().any(|word| word == "thermostat")),
        "it isn't found as a thermostat"
    );
}

#[test]
fn a_quiet_thermostat_says_so_and_when_it_last_read() {
    let row = row(&quiet(), THERMOSTAT);
    assert_eq!(
        joined(&row["side"]),
        "not answering",
        "its side says an old temperature as if it were now"
    );
    let note = joined(&row["note"]);
    assert!(
        note.starts_with(&format!(
            "<came>{DOT}21.9 °C{DOT}auto, heats below 20.0 °C, cools above 25.0 °C{DOT}47% \
             humidity"
        )),
        "its note doesn't say when it read before what it read: {note}"
    );
}

#[test]
fn a_tv_says_its_power_by_the_name_net_gives_it() {
    let on = row(&tv("on"), TV);
    assert_eq!(on["name"], "Living Room", "it kept eero's name");
    assert_eq!(on["glyph"], "television", "it wears a client's mark");
    assert_eq!(joined(&on["side"]), "on", "its side isn't its power");
    assert_eq!(
        joined(&row(&tv("standby"), TV)["side"]),
        "standby",
        "standby isn't said"
    );
}

#[test]
fn a_tv_says_the_app_on_its_screen_under_its_power() {
    let on = row(&showing(true), TV);
    let note = joined(&on["note"]);
    assert_eq!(joined(&on["side"]), "on", "its side isn't its power");
    // A TV showing no app net knows says only how it's on the network,
    // which the app leads once there's one, and nothing else moves.
    let bare = joined(&row(&tv("on"), TV)["note"]);
    assert!(!bare.is_empty(), "a TV on says nothing of its network");
    assert_eq!(
        note,
        format!("Netflix{DOT}{bare}"),
        "the app doesn't lead what a TV showing no app says"
    );
    let quiet = row(&showing(false), TV);
    let note = joined(&quiet["note"]);
    assert_eq!(
        joined(&quiet["side"]),
        "not answering",
        "a quiet TV says it's on"
    );
    assert!(
        !note.contains("Netflix"),
        "a quiet TV says an old answer's app as if it were on now: {note}"
    );
}

#[test]
fn a_device_net_tells_nothing_of_is_eeros_alone() {
    let row = row(&told(), "02:00:00:00:00:16");
    assert_ne!(
        row["glyph"], "thermostat",
        "a client named thermostat took its mark"
    );
}

#[test]
fn a_thermostats_drawer_tells_its_figures_and_rooms_before_its_link() {
    let inside = inside(&told(), THERMOSTAT);
    assert_eq!(
        inside[..7],
        [
            "# Thermostat",
            "Temperature: 21.9 °C",
            "Humidity: 47%",
            "Doing: heating",
            "Set To: heat to 22.0 °C",
            &format!("Bedroom: 20.5 °C{DOT}empty"),
            "Signal: \u{2212}65 dBm",
        ]
        .map(str::to_owned),
        "its drawer opens otherwise: {inside:?}"
    );
}

#[test]
fn a_quiet_thermostats_drawer_says_when_it_read() {
    let inside = inside(&quiet(), THERMOSTAT);
    assert!(
        inside.contains(&"Doing: not answering".to_owned())
            && inside.contains(&"Read: <moment>".to_owned()),
        "it doesn't say it's quiet, and since when: {inside:?}"
    );
}

#[test]
fn a_tvs_drawer_tells_the_app_on_its_screen_after_its_power() {
    let drawer = inside(&showing(true), TV);
    assert_eq!(
        drawer[..3],
        ["# Television", "Power: on", "On Screen: Netflix"].map(str::to_owned),
        "its drawer opens otherwise: {drawer:?}"
    );
    let quiet = inside(&showing(false), TV);
    assert!(
        !quiet.iter().any(|fact| fact.contains("Netflix")),
        "a quiet TV's drawer says an old answer's app: {quiet:?}"
    );
}

#[test]
fn a_tvs_drawer_tells_its_power() {
    let inside = inside(&tv("standby"), TV);
    assert_eq!(
        inside[..2],
        ["# Television", "Power: standby"].map(str::to_owned),
        "its drawer opens otherwise: {inside:?}"
    );
}
