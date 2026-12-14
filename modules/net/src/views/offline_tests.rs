//! The game consoles off the network, as `net`, `net devices` and its
//! answer say them, and as a name asked for is refused, at every width.

use terminal_kit::layout;
use terminal_kit::{Exit, Pen};

use crate::views::tests::{ROOMS, network, now};
use crate::views::{devices, devices_json, find, home};

/// The golden record's Steam Deck, off the network seven days and two
/// hours before the record was put together, as each view says it.
const LAST_ON: &str = "7 d 2 h ago";

/// `text` with its words run together, so a width's wrapping doesn't
/// matter.
fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn net_names_each_console_off_the_network_and_when_it_was_last_on() {
    let network = network();
    for room in ROOMS {
        let text = home(&network, now(), &Pen::plain(), room);
        assert_eq!(layout::overrun(&text, room), None, "it runs over: {text}");
        assert!(
            words(&text).contains(&format!(
                "Off the network: game console 2, last on {LAST_ON}."
            )),
            "the console off isn't named with when it was last on: {text}"
        );
    }
}

#[test]
fn net_devices_lists_each_console_off_below_the_devices_on() {
    let network = network();
    for room in ROOMS {
        let text = devices(&network, now(), &Pen::plain(), room);
        assert_eq!(layout::overrun(&text, room), None, "it runs over: {text}");
        let lines: Vec<&str> = text.lines().collect();
        let devices = lines
            .iter()
            .position(|line| line.starts_with("DEVICE"))
            .expect("the devices have their labels");
        let offline = lines
            .iter()
            .position(|line| line.starts_with("OFFLINE"))
            .expect("the consoles off have their labels");
        assert!(offline > devices, "the consoles off come first: {text}");
        let row = lines[offline + 1];
        assert!(
            row.starts_with("game console 2") && row.contains(LAST_ON),
            "the console off isn't a row with when it was last on: {text}"
        );
        if room == layout::Room::Unbounded {
            let past = &row["game console 2".len()..];
            assert!(
                past.contains("game console") && past.contains("Steam Deck"),
                "the console off doesn't say what it is: {row:?}"
            );
        }
    }
}

#[test]
fn every_console_on_or_off_is_said_a_game_console() {
    let network = network();
    let switch = find(&network, "game console 1").expect("the console on is found");
    assert_eq!(
        switch.roles,
        [crate::model::Role::GameConsole],
        "the console on isn't said one"
    );
    let text = devices(&network, now(), &Pen::plain(), layout::Room::Unbounded);
    let row = text
        .lines()
        .find(|line| line.starts_with("game console 1"))
        .expect("the console on has its row");
    assert!(
        row["game console 1".len()..].contains("game console"),
        "the console on isn't said a game console: {row:?}"
    );
}

#[test]
fn nothing_off_the_network_says_nothing_of_it() {
    let mut network = network();
    network.offline.clear();
    let text = home(&network, now(), &Pen::plain(), layout::Room::Unbounded);
    assert!(!text.contains("Off the network"), "{text}");
    let text = devices(&network, now(), &Pen::plain(), layout::Room::Unbounded);
    assert!(!text.contains("OFFLINE"), "{text}");
    assert_eq!(
        devices_json(&network)["offline"],
        serde_json::json!([]),
        "an answer with nothing off doesn't say an empty list"
    );
}

#[test]
fn a_console_off_asked_for_is_refused_as_off_and_since_when() {
    let network = network();
    for word in [
        "game console 2",
        "GAME CONSOLE 2",
        "mac:02:00:00:00:00:18",
        "02:00:00:00:00:18",
    ] {
        let failure = find(&network, word).expect_err("a console off has no page");
        assert_eq!(
            (failure.exit, failure.what.as_str()),
            (Exit::Unavailable, "game console 2 is off the network"),
            "{word} is refused otherwise: {failure:?}"
        );
        assert_eq!(
            failure.why,
            Some(format!("eero last saw it on the network {LAST_ON}")),
            "{word}'s refusal doesn't say since when: {failure:?}"
        );
        assert_eq!(failure.then.as_deref(), Some("net devices"), "{failure:?}");
    }
}

#[test]
fn the_answer_lists_each_console_off_with_when_in_rfc_3339() {
    let answer = devices_json(&network());
    let off = &answer["offline"][0];
    assert_eq!(off["name"], "game console 2", "{answer}");
    assert_eq!(off["roles"], serde_json::json!(["game-console"]), "{off}");
    assert_eq!(off["since"], "2026-11-07T21:38:27Z", "{off}");
}
