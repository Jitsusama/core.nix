//! The tests of a door lock in Home: how it's found, said, listed and
//! shown, and which words its command takes for its own.

use terminal_kit::layout::Room;
use terminal_kit::{Environment, Pen};

use super::*;

/// A lock read a minute before `NOW`, locked, its battery `battery`.
fn lock(battery: &str) -> Lock {
    Lock {
        id: "mac:02:00:00:00:00:0a".to_owned(),
        name: "Front Door".to_owned(),
        answering: true,
        read_at: Some(NOW - 60),
        bolt: Some("locked".to_owned()),
        battery: Some(battery.to_owned()),
        mode: Some("normal".to_owned()),
        muted: Some(false),
        auto_lock_s: None,
        reason: None,
    }
}

const NOW: u64 = 1_800_000_000;

fn house(lock: Lock) -> Network {
    Network {
        locks: vec![lock],
        ..Network::default()
    }
}

#[test]
fn a_lock_is_found_by_its_name_in_any_case_its_address_or_its_id() {
    let network = house(lock("high"));
    for word in ["front door", "02:00:00:00:00:0A", "mac:02:00:00:00:00:0a"] {
        assert_eq!(
            named(&network, word).map(|lock| lock.name.as_str()),
            Some("Front Door"),
            "{word} names the lock"
        );
    }
    assert!(
        named(&network, "Back Door").is_none(),
        "no other name finds it"
    );
}

#[test]
fn a_locks_place_holds_its_bolt_as_its_one_control() {
    let lock = lock("high");
    let place = place(&lock);
    assert_eq!(place.kind, Kind::Lock, "a lock is a lock");
    assert_eq!(
        place.controls,
        vec![Control::Choice {
            name: "bolt",
            choices: vec!["locked", "unlocked"],
            now: Some("locked".to_owned()),
        }],
        "its bolt, locked or unlocked, standing where it was read"
    );
}

#[test]
fn a_lock_says_its_battery_only_where_its_low() {
    assert_eq!(
        now_said(&lock("medium")),
        "locked",
        "a medium battery goes unsaid"
    );
    assert_eq!(
        now_said(&lock("low")),
        "locked, battery low",
        "a low one is said"
    );
}

#[test]
fn a_locks_answer_holds_its_figures_and_no_entry_on_the_network() {
    let lock = lock("high");
    let said = said(&place(&lock), &lock);
    assert_eq!(said["kind"], "lock", "it's said as a lock");
    assert_eq!(
        said["figures"]["bolt"], "locked",
        "with its figures as the record has them"
    );
    assert!(said["network"].is_null(), "and no entry on the network");
}

#[test]
fn a_locks_page_says_its_bolt_its_figures_and_its_bluetooth_address() {
    let lock = lock("high");
    let page = view(&place(&lock), &lock, NOW, &Pen::plain(), Room::Unbounded);
    for words in [
        "Front Door",
        "locked, unlocked",
        "high",
        "normal",
        "1 m ago",
        "02:00:00:00:00:0A",
    ] {
        assert!(page.contains(words), "{words} is on the page:\n{page}");
    }
    assert!(
        page.contains("auto-lock") && page.contains("off"),
        "auto-lock off:\n{page}"
    );
}

/// What `command` makes of `words` over `network`, with no terminal: none
/// where it leaves them to the devices, else how it ended and what it said.
fn ran(network: Option<&Network>, words: &[&str]) -> Option<(Exit, String)> {
    let mut left = false;
    let ending = terminal_kit::run(
        &super::super::help(),
        "0",
        &Environment::of([false; 3], &[]),
        vec!["devices".to_owned()],
        |context| {
            let ended = command(context, words, || network.cloned());
            left = ended.is_none();
            ended.unwrap_or(Ok(()))
        },
    );
    (!left).then_some((ending.exit, ending.stderr))
}

#[test]
fn a_name_no_lock_goes_by_is_left_to_the_devices() {
    let network = house(lock("high"));
    assert!(
        ran(Some(&network), &["devices", "Hall"]).is_none(),
        "Hall is no lock"
    );
    assert!(
        ran(Some(&network), &["devices"]).is_none(),
        "nor is no name"
    );
    assert!(
        ran(None, &["devices", "Front Door"]).is_none(),
        "nor any name with no record"
    );
}

#[test]
fn unlocking_with_nobody_to_ask_is_refused_before_anything_is_sent() {
    let network = house(lock("high"));
    let (exit, said) = ran(Some(&network), &["devices", "Front Door", "unlock"]).expect("its own");
    assert_eq!(exit, Exit::Usage, "refused as a usage: {said}");
    assert!(said.contains("--yes"), "naming --yes: {said}");
}

#[test]
fn a_word_a_lock_doesnt_take_names_what_it_does() {
    let network = house(lock("high"));
    let (exit, said) = ran(Some(&network), &["devices", "Front Door", "mode"]).expect("its own");
    assert_eq!(exit, Exit::Usage, "refused as a usage: {said}");
    assert!(
        said.contains("read, locked, unlocked or set"),
        "saying what it takes: {said}"
    );
}

#[test]
fn a_setting_a_lock_doesnt_take_is_refused_before_anything_is_sent() {
    let network = house(lock("high"));
    let wrongs = [
        ("auto-lock", "soon", "seconds it waits"),
        ("auto-lock", "0", "seconds it waits"),
        ("beeps", "loud", "on or off"),
        ("colour", "red", "auto-lock and its beeps"),
    ];
    for (setting, value, says) in wrongs {
        let words = ["devices", "Front Door", "set", setting, value];
        let (exit, said) = ran(Some(&network), &words).expect("its own");
        assert_eq!(exit, Exit::Usage, "{setting} {value} is a usage: {said}");
        assert!(
            said.contains(says),
            "{setting} {value} says what it takes: {said}"
        );
    }
}

#[test]
fn each_setting_a_lock_takes_is_named() {
    let lock = lock("high");
    let settings = [
        ("auto-lock", "off", Setting::AutoLock(None)),
        ("auto-lock", "30", Setting::AutoLock(Some(30))),
        ("beeps", "on", Setting::Beeps(true)),
        ("beeps", "off", Setting::Beeps(false)),
    ];
    for (setting, value, named) in settings {
        let taken = setting_of(&lock, setting, value).map_err(|failure| failure.what);
        assert_eq!(taken, Ok(named), "{setting} {value} is named");
    }
}
