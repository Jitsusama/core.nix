//! The game consoles off the network, as `net`, `net devices` and its
//! answer say them, and as a name asked for is refused, at every width.

use terminal_kit::layout::{self, Room};
use terminal_kit::{Exit, Pen};

use crate::model::{Network, Offline, SourceState};
use crate::views::tests::{ROOMS, network, now};
use crate::views::{census, devices, devices_json, find, find_at, home, home_json};

/// The golden record's Steam Deck, off the network seven days and two
/// hours before the record was put together, as each view says it.
const LAST_ON: &str = "7 d 2 h ago";

/// `text` with its words run together, so a width's wrapping doesn't
/// matter.
fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The golden record with a second console off beside its Steam Deck,
/// called `name`, last on `since`.
fn with_another_off(name: &str, since: Option<u64>) -> Network {
    let mut network = network();
    let deck = network.offline[0].clone();
    network.offline.push(Offline {
        id: "mac:02:00:00:00:00:1f".into(),
        name: name.into(),
        macs: vec!["02:00:00:00:00:1f".into()],
        since,
        ..deck
    });
    network
}

#[test]
fn net_names_each_console_off_the_network_and_when_it_was_last_on() {
    let network = network();
    for room in ROOMS {
        let text = home(&network, now(), &Pen::plain(), room);
        assert_eq!(layout::overrun(&text, room), None, "it runs over: {text}");
        let said = words(&text);
        let line = said
            .find(&format!(
                "Off the network: game console 2, last on {LAST_ON}."
            ))
            .unwrap_or_else(|| panic!("the console off isn't named with when: {text}"));
        let counted = said
            .find(&words(&census(&network.devices)))
            .expect("the census is said");
        let further = said.find("FURTHER").expect("the commands are said");
        assert!(
            counted < line && line < further,
            "the consoles off aren't said under the census: {text}"
        );
    }
}

#[test]
fn two_consoles_off_are_one_sentence_and_two_rows() {
    let network = with_another_off("switch", None);
    let text = home(&network, now(), &Pen::plain(), Room::Unbounded);
    assert!(
        text.contains(&format!(
            "Off the network: game console 2, last on {LAST_ON} and switch."
        )),
        "two off, one with no time, aren't one sentence: {text}"
    );
    let text = devices(&network, now(), &Pen::plain(), Room::Unbounded);
    let lines: Vec<&str> = text.lines().collect();
    let offline = lines
        .iter()
        .position(|line| line.starts_with("OFFLINE"))
        .expect("the consoles off have their labels");
    assert!(
        lines[offline + 1].starts_with("game console 2")
            && lines[offline + 2].starts_with("switch"),
        "two off aren't two rows in eero's order: {text}"
    );
    assert!(
        !lines[offline + 2].contains("ago"),
        "a console with no time is given one: {text}"
    );
}

#[test]
fn a_console_last_on_ahead_of_the_clock_is_said_last_on_0_s_ago() {
    let network = with_another_off("switch", Some(now() + 60));
    let text = home(&network, now(), &Pen::plain(), Room::Unbounded);
    assert!(
        text.contains("and switch, last on 0 s ago."),
        "a time ahead of the clock isn't said as now: {text}"
    );
}

#[test]
fn the_consoles_off_give_way_the_model_then_the_roles() {
    let network = network();
    for (cells, kept, dropped) in [(45, "ROLES", "MODEL"), (30, "LAST ON", "ROLES")] {
        let room = Room::Cells(cells);
        let text = devices(&network, now(), &Pen::plain(), room);
        let below = &text[text.find("OFFLINE").expect("the consoles off have labels")..];
        assert_eq!(layout::overrun(below, room), None, "it runs over: {below}");
        let labels = below.lines().next().unwrap_or_default();
        assert!(
            labels.contains(kept) && !labels.contains(dropped),
            "at {cells} cells the consoles off keep otherwise: {labels:?}"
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
fn a_console_on_is_said_a_game_console_in_its_row() {
    let network = network();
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
    for (answer, said) in [
        (home_json(&network), "net --json"),
        (devices_json(&network), "net devices --json"),
    ] {
        assert_eq!(
            answer["offline"],
            serde_json::json!([]),
            "{said} with nothing off doesn't say an empty list"
        );
    }
}

#[test]
fn a_console_off_asked_for_is_refused_as_off_and_since_when() {
    let mut network = network();
    network.offline[0].macs = vec!["02:00:00:00:00:1e".into()];
    for word in [
        "game console 2",
        "GAME CONSOLE 2",
        "mac:02:00:00:00:00:18",
        "02:00:00:00:00:1E",
        "mac:02:00:00:00:00:1e",
        "MAC:02:00:00:00:00:1E",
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
fn a_refusal_says_since_when_as_of_now_as_the_line_does_and_how_old_its_record_is() {
    let network = network();
    let later = network.collected_at + 3 * 3600;
    let failure = find_at(&network, "game console 2", later).expect_err("it's off");
    let line = home(&network, later, &Pen::plain(), Room::Unbounded);
    assert!(
        line.contains("game console 2, last on 7 d 5 h ago"),
        "the line counts otherwise: {line}"
    );
    assert_eq!(
        failure.why.as_deref(),
        Some("eero last saw it on the network 7 d 5 h ago, by net's record read 3 h ago"),
        "the refusal counts from the record's read, not now, or hides how old it is"
    );
    // Five minutes is a few of the daemon's rounds: a record no older is
    // news of now.
    for (after, old) in [(300, false), (301, true)] {
        let failure = find_at(&network, "game console 2", network.collected_at + after)
            .expect_err("it's off");
        assert_eq!(
            failure
                .why
                .is_some_and(|why| why.contains("net's record read")),
            old,
            "a record read {after} s ago was said otherwise"
        );
    }
}

#[test]
fn a_refusal_from_a_source_not_answering_says_when_it_last_did_under_a_fresh_record() {
    // eero's daemon stopped three hours ago while net's goes on writing
    // what it last listed: net's record is fresh, eero's news isn't.
    let mut network = network();
    let eero = network
        .sources
        .iter_mut()
        .find(|source| source.name == "eero")
        .expect("the golden record reads eero");
    eero.state = SourceState::Unreachable;
    eero.read_at = Some(network.collected_at - 3 * 3600);
    let failure = find(&network, "game console 2").expect_err("it's off");
    assert_eq!(
        failure.why.as_deref(),
        Some("eero last saw it on the network 7 d 2 h ago, as eero last answered 3 h ago"),
        "a refusal from a list eero stopped giving was said as news of now"
    );
}

#[test]
fn a_refusal_says_each_of_a_quiet_source_and_an_old_record_that_holds() {
    const HOUR: u64 = 3600;
    let golden = network();
    let at = golden.collected_at;
    for (case, quiet, state, read_at, after, said) in [
        (
            "eero unheard since its first answer",
            "eero",
            SourceState::Unreachable,
            None,
            0,
            "7 d 2 h ago, though eero isn't answering",
        ),
        (
            "eero signed out",
            "eero",
            SourceState::SignedOut,
            Some(at - 3 * HOUR),
            0,
            "7 d 2 h ago, as eero last answered 3 h ago",
        ),
        (
            "eero quiet under a record an hour old",
            "eero",
            SourceState::Unreachable,
            Some(at - 3 * HOUR),
            HOUR,
            "7 d 3 h ago, as eero last answered 4 h ago, by net's record read 1 h ago",
        ),
        (
            "eero unheard under a record an hour old",
            "eero",
            SourceState::Unreachable,
            None,
            HOUR,
            "7 d 3 h ago, though eero isn't answering, by net's record read 1 h ago",
        ),
        (
            "the modem quiet, eero answering",
            "modem",
            SourceState::Unreachable,
            Some(at - 3 * HOUR),
            0,
            "7 d 2 h ago",
        ),
    ] {
        let mut network = golden.clone();
        let source = network
            .sources
            .iter_mut()
            .find(|source| source.name == quiet)
            .expect("the golden record reads each source a case quiets");
        source.state = state;
        source.read_at = read_at;
        let failure = find_at(&network, "game console 2", at + after).expect_err("it's off");
        assert_eq!(
            failure.why,
            Some(format!("eero last saw it on the network {said}")),
            "{case} was said otherwise"
        );
    }
}

#[test]
fn a_device_on_named_for_an_off_consoles_address_doesnt_answer_for_it() {
    let mut network = network();
    network.devices[0].name = "02:00:00:00:00:18".into();
    let found = find(&network, "02:00:00:00:00:18").map(|device| &device.id);
    assert_eq!(
        found.map_err(|failure| failure.exit),
        Err(Exit::Unavailable),
        "a device on whose name spells a console off's address was taken for it"
    );
}

#[test]
fn a_console_on_answers_for_its_name_though_a_second_of_it_is_off() {
    let mut network = network();
    let at = network
        .devices
        .iter()
        .position(|device| device.name == "game console 1")
        .expect("the console on");
    network.devices[at].name = "game console 2".into();
    let found = find(&network, "game console 2").map(|device| device.id.clone());
    assert_eq!(
        found.map_err(|failure| failure.exit),
        Ok(network.devices[at].id.clone()),
        "a console on was refused as off for a second of its name off"
    );
}

#[test]
fn a_record_written_before_consoles_off_were_kept_reads_with_none() {
    let mut record = serde_json::to_value(network()).expect("the record writes");
    let had = record
        .as_object_mut()
        .and_then(|fields| fields.remove("offline"));
    let read: Network = serde_json::from_value(record).expect("it reads without them");
    assert!(
        had.is_some() && read.offline.is_empty(),
        "a record with no consoles off didn't read as none: {:?}",
        read.offline
    );
}

#[test]
fn two_consoles_off_by_one_name_are_refused_as_the_one_listed_first() {
    // The second last on an hour after the first, a list net's reading
    // of eero never makes, so the refusal is held to the record's order,
    // which that reading makes last on first, not to the times in it.
    let later = network().offline[0].since.map(|since| since + 3600);
    let network = with_another_off("game console 2", later);
    let failure = find(&network, "game console 2").expect_err("both are off");
    assert_eq!(
        failure.why,
        Some(format!("eero last saw it on the network {LAST_ON}")),
        "two off by one name aren't refused as the one listed first"
    );
}

#[test]
fn a_device_on_is_found_by_its_hardware_address_in_any_case() {
    let mut network = network();
    let at = network
        .devices
        .iter()
        .position(|device| device.name == "game console 1")
        .expect("the console on");
    // Docked, it's also its Wi-Fi address eero keeps off, which net once
    // gave as the id of a console off.
    network.devices[at].macs.push("02:00:00:00:00:1f".into());
    let console = &network.devices[at];
    let mac = console.macs[0].to_uppercase();
    for word in [
        mac.as_str(),
        "02:00:00:00:00:1F",
        "mac:02:00:00:00:00:1f",
        "MAC:02:00:00:00:00:1F",
    ] {
        assert_eq!(
            find(&network, word).map(|device| &device.name).ok(),
            Some(&console.name),
            "a device on isn't found by its hardware address {word}"
        );
    }
}

#[test]
fn a_name_shorter_than_the_ids_start_or_cut_inside_a_character_there_is_found() {
    let mut network = network();
    // "abcé" ends with a character of two bytes, the fourth and fifth.
    for word in ["tv", "abcé"] {
        network.devices[0].name = word.to_owned();
        assert_eq!(
            find(&network, word).map(|device| device.name.as_str()).ok(),
            Some(word),
            "a device named {word} isn't found by it"
        );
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
