//! The thermostat's block, at every width, answering and silent.

use terminal_kit::Pen;
use terminal_kit::layout;

use crate::views::tests::{ROOMS, network, now};
use crate::views::{device, find};

/// The golden record's thermostat, as its page says it, its words run
/// together so a width's wrapping doesn't matter.
fn page(change: impl FnOnce(&mut crate::model::Thermostat)) -> Vec<(String, String)> {
    let mut network = network();
    let Some(thermostat) = network
        .devices
        .iter_mut()
        .find_map(|device| device.thermostat.as_mut())
    else {
        panic!("the record has no thermostat");
    };
    change(thermostat);
    let it = network
        .devices
        .iter()
        .find(|device| device.thermostat.is_some())
        .map(|device| device.name.clone())
        .expect("the thermostat");
    let it = find(&network, &it).expect("the thermostat is found by its name");
    ROOMS
        .into_iter()
        .map(|room| {
            let text = device(&network, it, now(), &Pen::plain(), room);
            assert_eq!(layout::overrun(&text, room), None, "it runs over: {text}");
            let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
            (text, words)
        })
        .collect()
}

#[test]
fn a_thermostat_shows_the_house_and_what_its_set_to() {
    for (text, words) in page(|_| {}) {
        assert!(
            text.contains("THERMOSTAT"),
            "its block has no label: {text}"
        );
        assert!(
            words.contains("now 21.9°C, 47% humidity"),
            "the house now isn't shown: {text}"
        );
        assert!(words.contains("doing heating"), "what it's doing: {text}");
        assert!(
            words.contains("set to heat to 22.0°C"),
            "its set point: {text}"
        );
        assert!(
            words.contains("Bedroom 20.5°C, empty"),
            "its sensor: {text}"
        );
        assert!(!words.contains("not answering"), "it's said silent: {text}");
    }
}

#[test]
fn a_silent_thermostat_says_when_it_last_read() {
    for (text, words) in page(|thermostat| {
        thermostat.answering = false;
        thermostat.read_at = Some(now() - 300);
    }) {
        assert!(
            words.contains("read 5 m ago, not answering now"),
            "its silence, or when it last read, isn't said: {text}"
        );
        assert!(
            words.contains("now 21.9°C"),
            "its last reading is lost: {text}"
        );
    }
}

#[test]
fn auto_says_both_ends_of_its_range() {
    for (text, words) in page(|thermostat| thermostat.mode = Some("auto".into())) {
        assert!(
            words.contains("set to auto, heats below 20.0°C, cools above 25.0°C"),
            "its range isn't said: {text}"
        );
    }
}
