use super::*;
use crate::locks::wire::Status;

const ADDRESS: &str = "02:00:00:00:00:0A";

fn reading(bolt: Bolt) -> Reading {
    Reading {
        name: Some("Front".to_owned()),
        status: Status {
            bolt,
            battery: Some(Battery::Medium),
            mode: Some(Mode::Normal),
            muted: Some(false),
        },
        auto_lock_s: Some(30),
    }
}

#[test]
fn a_read_is_kept_by_the_ids_shape_with_its_figures_in_words() {
    let lock = of(ADDRESS, &Ok(reading(Bolt::Locked)), None, 100);
    assert_eq!(
        lock.id, "mac:02:00:00:00:00:0a",
        "mac: and six octets, as every place's"
    );
    assert_eq!(lock.name, "Front", "by what it calls itself");
    assert!(lock.answering, "it answered");
    assert_eq!(lock.read_at, Some(100), "read now");
    assert_eq!(lock.bolt.as_deref(), Some("locked"), "its bolt");
    assert_eq!(lock.battery.as_deref(), Some("medium"), "its battery");
    assert_eq!(lock.mode.as_deref(), Some("normal"), "its mode");
    assert_eq!(lock.muted, Some(false), "its beeps");
    assert_eq!(lock.auto_lock_s, Some(30), "its auto-lock");
    assert_eq!(lock.reason, None, "nothing failed");
}

#[test]
fn a_failed_try_keeps_what_it_said_before_and_says_why() {
    let earlier = of(ADDRESS, &Ok(reading(Bolt::Unlocked)), None, 100);
    let lock = of(
        ADDRESS,
        &Err(Failed::Unreached(Unreached::Unheard)),
        Some(earlier),
        200,
    );
    assert!(!lock.answering, "silent now");
    assert_eq!(lock.read_at, Some(100), "read when it last answered");
    assert_eq!(
        lock.bolt.as_deref(),
        Some("unlocked"),
        "where its bolt last was"
    );
    assert_eq!(
        lock.reason.as_deref(),
        Some("out of range, or asleep"),
        "why"
    );
}

#[test]
fn a_lock_never_read_says_nothing_but_its_address() {
    let lock = of(ADDRESS, &Err(Failed::CodeRefused), None, 200);
    assert_eq!(
        lock.name, ADDRESS,
        "named by its address till it says its name"
    );
    assert_eq!(lock.read_at, None, "never read");
    assert_eq!(lock.bolt, None, "its bolt unknown");
    assert_eq!(
        lock.reason.as_deref(),
        Some("it refused the owner's code"),
        "why"
    );
}

#[test]
fn a_bolt_it_hasnt_said_before_is_unknown_rather_than_guessed() {
    assert_eq!(bolt(Bolt::Other(9)), None, "an unknown byte");
    assert_eq!(bolt(Bolt::Jammed), Some("jammed"), "a jam is said");
}
