//! A TV's power as net decides it before the TV is reached: what each
//! word comes to, when the TV is asked whether it's on, and what it says.

use super::super::tests::device;
use super::*;

#[test]
fn on_wakes_the_tv_without_asking_whether_it_is_on() {
    assert_eq!(
        step("on", || panic!("on asked whether the TV was on")),
        Some(Step::Wake)
    );
}

#[test]
fn standby_presses_the_power_key_only_while_the_tv_says_it_is_on() {
    assert_eq!(step("standby", || true), Some(Step::Press));
    assert_eq!(
        step("standby", || false),
        Some(Step::Leave),
        "a TV not saying it's on was pressed, which would turn it on"
    );
}

#[test]
fn a_word_that_isnt_a_power_is_refused_without_asking_the_tv() {
    for word in ["off", "On", "toggle", ""] {
        assert_eq!(
            step(word, || panic!("{word:?} asked whether the TV was on")),
            None,
            "{word:?} was taken as a power"
        );
    }
    let failure = unknown(&device("Living", &["television"], &[]), "off");
    assert_eq!(
        (failure.exit, failure.what.as_str(), failure.then.as_deref()),
        (
            Exit::Usage,
            "a TV's power is on or standby, not off",
            Some("home devices mac:02:00:00:00:00:90 power standby"),
        )
    );
}

#[test]
fn the_answer_says_the_device_its_power_and_whether_anything_was_sent_and_heard() {
    let tv = device("Living", &["television"], &[]);
    assert_eq!(
        powered_answer(&tv, "on", true, false),
        json!({
            "schema": "net.powered/1",
            "device": "mac:02:00:00:00:00:90",
            "power": "on",
            "sent": true,
            "heard": false,
        })
    );
}
