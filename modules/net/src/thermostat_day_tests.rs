//! The tests of a thermostat's day: its lows and highs at the first time
//! each read so, its heating and cooling counted only over minutes net
//! saw, each setting held once however the points its mode ignores moved,
//! and only the minutes it answered, on a made-up house.

use super::*;

use crate::history::{self, Moment};
use crate::room::tests::network;

const HALL: &str = "mac:02:00:00:00:00:0d";
const NOW: u64 = 1_800_000_000;

/// A thermostat answering at `celsius` and `humidity`, doing `running`,
/// heating to `heat` in heat mode.
fn thermostat(celsius: f64, humidity: f64, running: &str, heat: f64) -> Thermostat {
    Thermostat {
        answering: true,
        read_at: Some(NOW),
        temperature_c: Some(celsius),
        humidity: Some(humidity),
        running: Some(running.to_owned()),
        mode: Some("heat".to_owned()),
        target_c: Some(heat),
        heat_below_c: Some(20.0),
        cool_above_c: Some(25.0),
        sensors: Vec::new(),
        day: None,
    }
}

/// The day file's line at `at`, holding `thermostat` as read on `device`.
fn line(at: u64, device: &str, thermostat: &Thermostat) -> Moment {
    Moment {
        at,
        modem_started: None,
        lost: Vec::new(),
        busy: Vec::new(),
        thermostats: Reading::of(device, thermostat).into_iter().collect(),
    }
}

#[test]
fn no_day_is_said_until_the_day_holds_a_reading_of_it() {
    let now = thermostat(21.0, 40.0, "idle", 21.0);
    assert_eq!(day(HALL, &now, &[], NOW), None);
    let other = [line(NOW - 60, "mac:02:00:00:00:00:0e", &now)];
    assert_eq!(
        day(HALL, &now, &other, NOW),
        None,
        "another's readings aren't its"
    );
}

#[test]
fn its_lows_and_highs_are_each_the_first_time_it_read_so_now_included() {
    let lines = [
        line(NOW - 180, HALL, &thermostat(20.5, 44.0, "idle", 21.0)),
        line(NOW - 120, HALL, &thermostat(19.8, 46.0, "heating", 21.0)),
        line(NOW - 60, HALL, &thermostat(19.8, 38.0, "heating", 21.0)),
    ];
    let said = day(HALL, &thermostat(22.4, 41.0, "idle", 21.0), &lines, NOW).expect("a day");
    assert_eq!(said.over_s, 180, "it reaches back to its first reading");
    let temperature = said.temperature_c.expect("its temperature");
    assert_eq!(
        (temperature.low, temperature.low_at),
        (19.8, NOW - 120),
        "the first time it read lowest"
    );
    assert_eq!(
        (temperature.high, temperature.high_at),
        (22.4, NOW),
        "now is its highest"
    );
    let humidity = said.humidity.expect("its humidity");
    assert_eq!((humidity.low, humidity.low_at), (38.0, NOW - 60));
    assert_eq!((humidity.high, humidity.high_at), (46.0, NOW - 120));
}

#[test]
fn heating_and_cooling_count_until_the_next_reading_but_never_a_gap_net_didnt_see() {
    let lines = [
        // Heating, then a suspend of an hour: two minutes count, not sixty.
        line(NOW - 3_900, HALL, &thermostat(20.0, 40.0, "heating", 21.0)),
        line(NOW - 300, HALL, &thermostat(20.5, 40.0, "heating", 21.0)),
        line(NOW - 240, HALL, &thermostat(21.0, 40.0, "idle", 21.0)),
        line(NOW - 180, HALL, &thermostat(24.0, 40.0, "cooling", 21.0)),
        line(NOW - 60, HALL, &thermostat(23.0, 40.0, "idle", 21.0)),
    ];
    let said = day(HALL, &thermostat(23.0, 40.0, "heating", 21.0), &lines, NOW).expect("a day");
    assert_eq!(
        said.heating_s,
        120 + 60,
        "the gap's two minutes and the minute after"
    );
    assert_eq!(said.cooling_s, 120, "cooling held until the next reading");
}

#[test]
fn each_setting_is_held_once_whatever_the_points_its_mode_ignores_did() {
    let mut auto = thermostat(21.0, 40.0, "idle", 21.0);
    auto.mode = Some("auto".to_owned());
    let mut heat_moved_range = thermostat(21.0, 40.0, "idle", 21.0);
    heat_moved_range.heat_below_c = Some(18.0);
    let lines = [
        line(NOW - 300, HALL, &thermostat(21.0, 40.0, "idle", 21.0)),
        line(NOW - 240, HALL, &heat_moved_range),
        line(NOW - 180, HALL, &auto),
        line(NOW - 120, HALL, &thermostat(21.0, 40.0, "idle", 21.0)),
        line(NOW - 60, HALL, &thermostat(21.0, 40.0, "idle", 22.0)),
    ];
    let said = day(HALL, &thermostat(21.0, 40.0, "idle", 22.0), &lines, NOW).expect("a day");
    let held = |mode: &str, target_c, heat_below_c, cool_above_c, held_s| Held {
        mode: Some(mode.to_owned()),
        target_c,
        heat_below_c,
        cool_above_c,
        held_s,
    };
    assert_eq!(
        said.settings,
        [
            held("heat", Some(21.0), None, None, 180),
            held("auto", None, Some(20.0), Some(25.0), 60),
            held("heat", Some(22.0), None, None, 60),
        ],
        "longest first, a tie in the order first held"
    );
}

#[test]
fn a_silent_thermostat_keeps_its_day_to_its_last_answer() {
    let lines = [
        line(NOW - 120, HALL, &thermostat(20.0, 40.0, "heating", 21.0)),
        line(NOW - 60, HALL, &thermostat(21.0, 40.0, "heating", 21.0)),
    ];
    let mut silent = thermostat(25.0, 60.0, "heating", 21.0);
    silent.answering = false;
    let said = day(HALL, &silent, &lines, NOW).expect("a day");
    let temperature = said.temperature_c.expect("its temperature");
    assert_eq!(
        (temperature.low, temperature.high),
        (20.0, 21.0),
        "the carried reading isn't one"
    );
    assert_eq!(
        said.heating_s, 60,
        "its last answer holds until nothing after it"
    );
}

#[test]
fn the_day_file_keeps_only_a_thermostat_that_answered_and_reads_older_lines() {
    let mut record = network();
    let answering = Moment::of(&record);
    assert_eq!(
        answering
            .thermostats
            .iter()
            .map(|its| its.device.as_str())
            .collect::<Vec<_>>(),
        [HALL],
        "the made-up house's thermostat answered"
    );
    let kept = serde_json::to_string(&answering).expect("a line");
    let back: Moment = serde_json::from_str(&kept).expect("it reads back");
    assert_eq!(back, answering, "a line reads back whole");
    for device in &mut record.devices {
        if let Some(thermostat) = device.thermostat.as_mut() {
            thermostat.answering = false;
        }
    }
    let silent = serde_json::to_string(&Moment::of(&record)).expect("a line");
    assert!(
        !silent.contains("thermostats"),
        "none is kept while none answers: {silent}"
    );
    let older: Moment =
        serde_json::from_str(r#"{"at":1,"lost":[],"busy":[]}"#).expect("an older line reads");
    assert_eq!(older.thermostats, [], "an older line holds no thermostat");
}

#[test]
fn the_record_carries_each_thermostats_day_once_the_day_holds_one() {
    let mut record = network();
    let earlier = Moment {
        at: record.collected_at - 60,
        ..Moment::of(&record)
    };
    history::recall(&mut record, &[earlier]);
    let hall = record
        .devices
        .iter()
        .find(|device| device.id == HALL)
        .and_then(|device| device.thermostat.as_ref())
        .expect("the made-up house's thermostat");
    let said = hall.day.as_ref().expect("its day");
    assert_eq!(said.over_s, 60);
    assert_eq!(said.heating_s, 60, "it was heating a minute ago");
}
