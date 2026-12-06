//! Whom a node refuses what a room senses, and what its log says of
//! it: a room no link of the node's process reaches, a process that
//! isn't the node's, a tray lanes say into, and an ask past what
//! the rooms may ask of between them, each said once and in a
//! bounded number of lines.

use super::rooms::{asked_by_its_link, asks_as, refused, told_to};
use super::*;

/// Each line this thread said from its `from`th on that holds
/// `word`.
fn said_of(from: usize, word: &str) -> Vec<String> {
    let since = crate::lines::said().into_iter().skip(from);
    since.filter(|line| line.contains(word)).collect()
}

#[tokio::test]
async fn a_room_no_link_of_the_nodes_process_reaches_is_told_and_kept_nothing() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());

    let why = asks_as(&shared, "gannet", "changes", &[TERN], 0).expect_err("no link reaches it");

    assert!(
        why.contains("keeps no link in its own process to the machine") && !why.contains("gannet"),
        "a room is the name of a link the node keeps, never the ask's own word, so an ask \
         naming a machine no link here reaches is refused, with no name back: {why}"
    );
    assert_eq!(
        found(&shared.sensing.tray, &[line(12, json!({"draft": "no"}))], 2).unwanted,
        1,
        "and nothing it named is kept"
    );
}

#[tokio::test]
async fn an_ask_from_another_process_is_said_once_a_process_for_sixteen_at_most() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut shared = asked_by_its_link(dir.path());
    let before = crate::lines::said().len();
    for client in [None, Some(7), Some(7), None] {
        shared.client = client;
        refused(&shared, "changes", &[TERN]);
    }

    let said = said_of(before, "asked what a room senses");

    assert_eq!(
        said.len(),
        2,
        "each process that asks is said once: {said:?}"
    );
    assert!(
        said[0].contains("a process the kernel didn't name") && said[1].contains("process 7,"),
        "naming it, so a later stranger isn't hidden behind the first: {said:?}"
    );
    for client in 100..120 {
        shared.client = Some(client);
        refused(&shared, "changes", &[TERN]);
    }
    assert_eq!(
        said_of(before, "asked what a room senses").len(),
        16,
        "and of sixteen processes at most, so a flood of askers writes no flood of lines"
    );
}

#[tokio::test]
async fn a_tray_lanes_say_into_says_so_once_naming_the_room_and_where_the_mark_rests() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let twelve = format!("{TERN}/12");
    shared.sensing.tray.stand(&one(&[&twelve]), 1_000);
    let lines = vec![line(12, json!({"draft": "no"}))];
    let taken = shared.lanes_found("changes".to_owned(), lines).await;
    assert!(
        matches!(taken, Ok(Response::Found { moved: 1, .. })),
        "the lanes' find is taken: {taken:?}"
    );
    let before = crate::lines::said().len();

    refused(&shared, "changes", &[TERN]);
    refused(&shared, "changes", &[TERN]);

    let said = said_of(before, "lanes");
    assert_eq!(said.len(), 1, "the refusal is said once a run: {said:?}");
    let rests = dir.path().join("receptors").join(crate::receptor::RESTED);
    assert!(
        said[0].contains("wren") && said[0].contains(&rests.display().to_string()),
        "naming the room told nothing and the file the mark rests in, which nothing \
         but putting it away takes off: {said:?}"
    );
    assert_eq!(
        found(&shared.sensing.tray, &[line(13, json!({"draft": "no"}))], 3).unwanted,
        1,
        "and an ask so refused keeps nothing of what it named"
    );
}

#[tokio::test]
async fn an_ask_past_what_the_rooms_may_ask_of_is_said_once_naming_the_room() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let many: Vec<String> = (0..1024).map(|number| format!("{TERN}/{number}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    for room in ["wren", "heron", "dipper", "plover"] {
        told_to(&shared, room, &many, 0);
    }
    let before = crate::lines::said().len();

    for _ in 0..2 {
        asks_as(&shared, "siskin", "changes", &many[..1], 0).expect_err("one too many");
    }

    let said = said_of(before, "siskin");
    assert_eq!(said.len(), 1, "the refusal is said once a run: {said:?}");
    assert!(
        said[0].contains("at most 4096 units between them") && !said[0].contains(TERN),
        "naming the room and why, and no unit: {said:?}"
    );
}
