//! What a node's log says of an agents' machine past a bound on what
//! machines ask of, and what such an ask leaves standing, on the helpers of
//! `machines.rs` and `refusals.rs`.

use std::path::Path;
use std::time::Duration;

use super::machines::{asked_by_its_link, asked_under, asks_as, told_to};
use super::refusals::{FULL, SHARE, said_of, terns};
use super::*;

/// A repository whose changes the table of `asked_by_its_link`
/// shuts to an agents' machine.
const SKIFF: &str = "changes/git.example/jsama/skiff";

/// A unit of the source `threads` that [`of_two_sources`] opens.
const THREAD: &str = "threads/harbour/channels/C0123ABCD";

/// A node under `dir` asked by its own process, whose table opens
/// tern, of changes, and the threads of harbour to every cell.
fn of_two_sources(dir: &Path) -> Shared<Memory> {
    let table = json!({"open": ["threads/harbour", TERN], "sources": {"threads": {
        "units": [[["harbour"], ["channels"], "id"], [["harbour"], ["channels"], "id", "stamp"]],
        "fields": {"latest": "stamp", "replies": "count"},
    }}});
    asked_under(dir, &table)
}

/// `count` agents' machines a link in `shared`'s process reaches, by name.
fn reached(shared: &Shared<Memory>, count: u32) -> Vec<String> {
    let machines: Vec<String> = (1..=count)
        .map(|number| format!("rook{number:02}"))
        .collect();
    for machine in &machines {
        drop(shared.asks.taking_a_run(machine));
    }
    machines
}

#[tokio::test(start_paused = true)]
async fn each_machine_past_its_share_is_said_once_an_hour_whatever_another_asks() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = of_two_sources(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // `machine` asks of 1,024 changes, then of a thread, past its share.
    let refused = |machine: &str| {
        told_to(&shared, machine, &many, 0);
        let why = asks_as(&shared, machine, "threads", &[THREAD], 0);
        assert_eq!(why.expect_err("one too many"), SHARE);
    };
    let before = crate::lines::said().len();
    let said =
        |machine: &str| said_of(before, &format!("{machine} asked what a room senses")).len();

    refused("wren");
    refused("wren");
    tokio::time::advance(Duration::from_secs(10 * 60)).await;
    refused("heron");

    assert_eq!(
        said("wren"),
        1,
        "a room past its own share is said once, not each ask"
    );
    assert_eq!(
        said("heron"),
        1,
        "and another past its own within that hour is said too, so one room's asks \
         leave no other's unsaid"
    );
    for machine in ["wren", "dipper", "plover"] {
        told_to(&shared, machine, &many, 0);
    }
    asks_as(&shared, "siskin", "changes", &many[..1], 0).expect_err("one too many");
    assert_eq!(
        said("siskin"),
        1,
        "the rooms' bound is said apart from a room's own, within the hour of it"
    );
    tokio::time::advance(Duration::from_secs(49 * 60)).await;
    refused("wren");
    assert_eq!(
        said("wren"),
        1,
        "within an hour of its being said, a room past its share is not said again"
    );
    tokio::time::advance(Duration::from_secs(60)).await;
    refused("wren");
    assert_eq!(said("wren"), 2, "and an hour after it was, it is");
    tokio::time::advance(Duration::from_secs(60)).await;
    refused("wren");
    assert_eq!(
        said("wren"),
        2,
        "and the hour runs anew from that line, not on from the first"
    );
}

#[tokio::test(start_paused = true)]
async fn the_sixteenth_machine_past_its_share_in_an_hour_is_said_as_the_last() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = of_two_sources(dir.path());
    let machines = reached(&shared, 17);
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // `machine` asks of a thread, then of 1,024 changes, past its share.
    let refused = |machine: &str| {
        asks_as(&shared, machine, "threads", &[THREAD], 0).expect("it asks of one thread");
        let why = asks_as(&shared, machine, "changes", &many, 0);
        assert_eq!(why.expect_err("one too many"), SHARE);
    };
    let before = crate::lines::said().len();

    for machine in &machines {
        refused(machine);
    }

    let said = said_of(before, "asked what a room senses");
    assert_eq!(
        said.len(),
        16,
        "sixteen rooms past their share are said in an hour at most, so the rooms a \
         node reaches don't set how much its log says: {said:?}"
    );
    assert!(
        said[15].contains("rook16") && said[15].contains("the last of them"),
        "and the sixteenth is said as the last, so a log naming no later one isn't \
         read as none being past its share: {said:?}"
    );
    assert!(
        !said[14].contains("the last of them"),
        "which no line before it says: {said:?}"
    );
    tokio::time::advance(Duration::from_secs(60 * 60)).await;
    refused(&machines[16]);
    let said = said_of(before, "asked what a room senses");
    assert!(
        said.len() == 17 && said[16].contains("rook17") && !said[16].contains("the last"),
        "the sixteen are an hour's and not a run's: once that hour passed the \
         seventeenth is said, though none of the sixteen asked again: {said:?}"
    );
}

#[tokio::test]
async fn a_machine_past_its_share_and_the_machines_bound_at_once_is_told_its_share() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = of_two_sources(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    for machine in ["wren", "heron", "dipper", "plover"] {
        told_to(&shared, machine, &many, 0);
    }
    let before = crate::lines::said().len();

    let why = asks_as(&shared, "wren", "threads", &[THREAD], 0).expect_err("one too many");

    assert_eq!(
        why, SHARE,
        "a room's own share is judged first, so the rooms' bound is told only to a room \
         within its share, and its words say nothing of the others until they hold \
         three quarters of it"
    );
    let said = said_of(before, "wren asked");
    assert!(
        said.len() == 1 && said[0].contains("it would ask of 1025") && !said[0].contains("heron"),
        "and the log says it as one room's, naming no other: {said:?}"
    );
}

#[tokio::test]
async fn the_machines_bound_names_the_sixteen_machines_that_ask_of_most_and_counts_the_rest() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let machines = reached(&shared, 18);
    let many = terns(241);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // Sixteen machines ask of 240 each and the seventeenth of 241: 4,081
    // between them.
    for machine in &machines[..16] {
        told_to(&shared, machine, &many[..240], 0);
    }
    told_to(&shared, &machines[16], &many, 0);
    let before = crate::lines::said().len();

    asks_as(&shared, &machines[17], "changes", &many[..16], 0).expect_err("one too many");

    let said = said_of(before, "rook18 asked");
    let most = machines[..15]
        .iter()
        .map(|machine| format!("{machine} 240"));
    let named: Vec<String> = std::iter::once("rook17 241".to_owned())
        .chain(most)
        .collect();
    let named = format!("ask of: {}, and 1 more;", named.join(", "));
    assert!(
        said.len() == 1 && said[0].contains(&named),
        "the line names the sixteen rooms that ask of most, the most first, and counts \
         the rest, so the rooms a node reaches don't set its length: {said:?}"
    );
}

#[tokio::test]
async fn the_machines_bound_says_what_of_the_ask_is_open_and_whose_place_it_would_take() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    for machine in ["wren", "heron", "dipper"] {
        told_to(&shared, machine, &many, 0);
    }
    told_to(&shared, "plover", &many[..1018], 0);
    told_to(&shared, "siskin", &many[..2], 0);
    // Ten changes open to an agents' machine, one of them named twice, and
    // one shut to it.
    let mut asked = many[..10].to_vec();
    asked.extend([many[0], SKIFF]);
    let before = crate::lines::said().len();

    asks_as(&shared, "siskin", "changes", &asked, 0).expect_err("four too many");

    let said = said_of(before, "siskin asked");
    assert!(
        said.len() == 1
            && said[0].contains(
                "they would ask of 4100 with this ask's 10 open to a room in place of 2, \
                 and ask of: dipper 1024, heron 1024, wren 1024, plover 1018, siskin 2;"
            ),
        "the line says how many of the ask's units are open to a room, each once, and \
         how many of its room's it would take the place of, so its total and its \
         list can be held against each other: {said:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn an_ask_refused_leaves_its_machines_last_of_that_source_standing_until_it_lapses() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = of_two_sources(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    asks_as(&shared, "wren", "threads", &[THREAD], 0).expect("it asks of one thread");
    told_to(&shared, "wren", &many[..1023], 0);
    tokio::time::advance(Duration::from_secs(299)).await;
    let before = crate::lines::said().len();

    let why = asks_as(&shared, "wren", "changes", &many, 0).expect_err("one too many");

    assert_eq!(
        why, SHARE,
        "a room's ask of a source it asks of already is past its share by what it asks \
         of its others"
    );
    let said = said_of(before, "wren asked");
    assert!(
        said.len() == 1
            && said[0].contains(
                "it would ask of 1025 with this ask's 1024 open to a room in place of 1023;"
            ),
        "and the log says a room's own share with the same counts as the rooms' \
         bound: {said:?}"
    );
    let asked = [
        line(5, json!({"draft": "no"})),
        line(1023, json!({"draft": "no"})),
    ];
    let fed = found(&shared.sensing.tray, &asked, 2);
    assert_eq!(
        (fed.moved, fed.unwanted),
        (1, 1),
        "what it asked of that source before stands as it did, and no unit more"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(
        found(&shared.sensing.tray, &[line(6, json!({"draft": "no"}))], 3).unwanted,
        1,
        "and lapses five minutes from when it was asked: an ask refused renews nothing"
    );
}

#[tokio::test(start_paused = true)]
async fn an_ask_refused_at_the_machines_bound_leaves_its_machines_last_standing_until_it_lapses() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let many = terns(1034);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // Four machines ask of 4,094 between them, and siskin of two changes
    // none of them asks of.
    for machine in ["wren", "heron", "dipper"] {
        told_to(&shared, machine, &many[..1024], 0);
    }
    told_to(&shared, "plover", &many[..1022], 0);
    told_to(&shared, "siskin", &many[1024..1026], 0);
    tokio::time::advance(Duration::from_secs(299)).await;

    let why = asks_as(&shared, "siskin", "changes", &many[1024..], 0).expect_err("eight too many");

    assert_eq!(
        why, FULL,
        "a room's ask of a source it asks of already is past the rooms' bound by what \
         the others ask of"
    );
    let asked = [
        line(1025, json!({"draft": "no"})),
        line(1030, json!({"draft": "no"})),
    ];
    let fed = found(&shared.sensing.tray, &asked, 2);
    assert_eq!(
        (fed.moved, fed.unwanted),
        (1, 1),
        "what it asked of that source before stands as it did, and no unit more, at \
         the rooms' bound as at a room's own"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(
        found(
            &shared.sensing.tray,
            &[line(1024, json!({"draft": "no"}))],
            3
        )
        .unwanted,
        1,
        "and lapses five minutes from when it was asked: an ask refused renews nothing"
    );
}
