//! Whom a node refuses what an agents' machine senses, and what its log
//! says of it: a machine no link of the node's process reaches, a process
//! that isn't the node's, a tray lanes say into, and an ask past what one
//! machine or the machines between them may ask of, each said in a bounded
//! number of lines. What the log says of the bounds past that is in
//! `bounds.rs`.

use std::time::Duration;

use super::machines::{asked_by_its_link, asked_under, asks_as, refused, told_to};
use super::*;

/// `count` process ids from `from` on, none of them this process's
/// own, which a node answers.
fn strangers(from: i32, count: usize) -> Vec<i32> {
    let own = i32::try_from(std::process::id()).ok();
    let others = (from..).filter(|id| Some(*id) != own);
    others.take(count).collect()
}

/// Why an agents' machine past what the machines may ask of between them is
/// refused, whatever they ask of.
pub(super) const FULL: &str = "the rooms of this machine ask of at most 4096 units between them, and \
                    this ask would pass that";

/// Why an agents' machine past what one machine may ask of is refused,
/// whatever it asks of.
pub(super) const SHARE: &str = "one room asks of at most 1024 units over all its sources, \
                                and this ask would pass that";

/// Each of `count` changes of tern, from its first.
pub(super) fn terns(count: u32) -> Vec<String> {
    (0..count)
        .map(|number| format!("{TERN}/{number}"))
        .collect()
}

/// Each line this thread said from its `from`th on that holds
/// `word`.
pub(super) fn said_of(from: usize, word: &str) -> Vec<String> {
    let since = crate::lines::said().into_iter().skip(from);
    since.filter(|line| line.contains(word)).collect()
}

#[tokio::test]
async fn a_machine_no_link_of_the_nodes_process_reaches_is_told_and_kept_nothing() {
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
    let odd = strangers(7, 1)[0];
    for client in [None, Some(odd), Some(odd), None] {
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
        said[0].contains("a process the kernel didn't name")
            && said[1].contains(&format!("process {odd},")),
        "naming it, so a later stranger isn't hidden behind the first: {said:?}"
    );
    for client in strangers(100, 20) {
        shared.client = Some(client);
        refused(&shared, "changes", &[TERN]);
    }
    let said = said_of(before, "asked what a room senses");
    assert_eq!(
        said.len(),
        16,
        "and of sixteen processes at most, so a flood of askers writes no flood of lines"
    );
    assert!(
        said[15].contains("the last") && !said[14].contains("the last"),
        "the sixteenth saying it is the last named this run, so a log that names no \
         later stranger isn't read as none having asked: {said:?}"
    );
}

#[tokio::test]
async fn a_tray_lanes_say_into_says_so_once_naming_the_worker_machine_and_where_the_mark_rests() {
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
async fn an_ask_past_what_the_machines_may_ask_of_is_said_once_naming_the_worker_machine() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let many: Vec<String> = (0..1024).map(|number| format!("{TERN}/{number}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    for machine in ["wren", "heron", "dipper", "plover"] {
        told_to(&shared, machine, &many, 0);
    }
    let before = crate::lines::said().len();

    for _ in 0..2 {
        asks_as(&shared, "siskin", "changes", &many[..1], 0).expect_err("one too many");
    }

    let said = said_of(before, "siskin");
    assert_eq!(
        said.len(),
        1,
        "the refusal is said once, not each ask: {said:?}"
    );
    assert!(
        said[0].contains("at most 4096 units between them") && !said[0].contains(TERN),
        "naming the room and why, and no unit: {said:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn the_bound_reached_again_an_hour_on_is_said_again_with_what_each_machine_asks_of() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // The machines ask of 4,095 between them, and siskin of two more.
    let refused_again = || {
        for machine in ["wren", "heron", "dipper"] {
            told_to(&shared, machine, &many, 0);
        }
        told_to(&shared, "plover", &many[..1023], 0);
        asks_as(&shared, "siskin", "changes", &many[..2], 0).expect_err("one too many");
    };
    let before = crate::lines::said().len();
    refused_again();
    tokio::time::advance(Duration::from_secs(59 * 60)).await;
    refused_again();
    assert_eq!(
        said_of(before, "siskin").len(),
        1,
        "within an hour of its being said, the bound reached again is not said again"
    );
    tokio::time::advance(Duration::from_secs(60)).await;

    refused_again();

    let said = said_of(before, "siskin");
    assert_eq!(
        said.len(),
        2,
        "the bound comes and goes, so an hour after it was last said it is said again, \
         for whoever reads this node's log then: {said:?}"
    );
    assert!(
        said[1].contains("dipper 1024, heron 1024, wren 1024, plover 1023"),
        "with what each room asks of, the most first, so the log names who holds the \
         bound and not only whom it turned away: {said:?}"
    );
    tokio::time::advance(Duration::from_secs(60)).await;
    refused_again();
    assert_eq!(
        said_of(before, "siskin").len(),
        2,
        "and the hour runs anew from that line, not on from the first"
    );
}

#[tokio::test]
async fn a_machine_refused_at_the_machines_bound_is_told_the_bound_and_no_count() {
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    // Why siskin's ask of `asked` units is refused where three machines ask
    // of 1,024 each and plover of `plover`, and what a node's log says of
    // it.
    let refused_past = |plover: usize, asked: usize| {
        let dir = tempfile::tempdir().expect("a folder");
        let shared = asked_by_its_link(dir.path());
        for machine in ["wren", "heron", "dipper"] {
            told_to(&shared, machine, &many, 0);
        }
        told_to(&shared, "plover", &many[..plover], 0);
        let before = crate::lines::said().len();
        let why = asks_as(&shared, "siskin", "changes", &many[..asked], 0);
        (why.expect_err("one too many"), said_of(before, "siskin"))
    };

    let (why, said) = refused_past(1024, 1);
    let (other, _) = refused_past(1000, 30);

    assert_eq!(
        why, FULL,
        "a room is told the bound it is past and no count of what the rooms ask of, \
         which would say what the others hold"
    );
    assert_eq!(why, other, "in the same words whatever the others hold");
    assert!(
        said.len() == 1 && said[0].contains("4097"),
        "the count is this node's log's to say: {said:?}"
    );
}

#[tokio::test]
async fn one_machine_asks_of_1024_units_over_all_its_sources_at_most() {
    let channel = "threads/harbour/channels/C0123ABCD";
    let dir = tempfile::tempdir().expect("a folder");
    let table = json!({"open": ["threads/harbour", TERN], "sources": {"threads": {
        "units": [[["harbour"], ["channels"], "id"], [["harbour"], ["channels"], "id", "stamp"]],
        "fields": {"latest": "stamp", "replies": "count"},
    }}});
    let shared = asked_under(dir.path(), &table);
    let many = terns(1024);
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    told_to(&shared, "wren", &many, 0);
    let before = crate::lines::said().len();

    let why = asks_as(&shared, "wren", "threads", &[channel], 0).expect_err("one too many");

    assert_eq!(
        why, SHARE,
        "one room may not take the rooms' whole share, so its ask of another source \
         past its own is refused, with the bound and no unit or count back"
    );
    let said = said_of(before, "wren");
    assert!(
        said.len() == 1 && said[0].contains("1025"),
        "and the log says so, with how many it would ask of: {said:?}"
    );
    assert_eq!(
        found(&shared.sensing.tray, &[line(5, json!({"draft": "no"}))], 2).moved,
        1,
        "an ask refused takes no place of what the room asked of before, which stands \
         until it lapses"
    );
    asks_as(&shared, "heron", "threads", &[channel], 0).expect("another room may ask of it");
    // Heron asks of 1,024 over two sources, and two more machines of 1,024
    // each: 4,096 between them.
    told_to(&shared, "heron", &many[..1023], 0);
    for other in ["dipper", "plover"] {
        told_to(&shared, other, &many, 0);
    }
    let why = asks_as(&shared, "siskin", "threads", &[channel], 0).expect_err("one too many");
    assert!(
        why.contains("at most 4096 units between them"),
        "and the rooms' bound is over every source together, so a fifth room's one \
         unit of a source little is asked of is past it: {why}"
    );
}
