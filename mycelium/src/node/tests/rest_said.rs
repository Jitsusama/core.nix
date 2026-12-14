//! What a node says of a machine whose link it let rest, to the
//! readers that would else read a lost machine: its health names it
//! stopped on the node's own word, never a refused source.

use super::rests_more::{MACHINES, linking};
use super::*;
use crate::link::at_rest::SAID;

/// Why the node lets a link rest, as the row's rest is asked.
const WHY: &str = "nothing is on it, and a room beside names it";

/// How often the log of this test's thread says `line`.
fn times_said(line: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|one| *one == line).count()
}

// Council 000018 on the head that lets links rest (F1, F30): health
// said every machine at rest a `refused` source, the state its own
// comment calls «read as broken», so a node doing what the flag is
// for listed dozens of broken sources and one truly lost was a line
// among them. A rest is never evidence.
#[tokio::test]
async fn health_says_a_machine_at_rest_stopped_on_the_nodes_word_and_no_refused_source() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, claims) = linking(dir.path(), &MACHINES);
    let mut claims: Vec<_> = claims.into_iter().map(Some).collect();
    let place = |machine: &str| {
        let place = MACHINES.iter().position(|one| *one == machine);
        place.expect("a room of the kit")
    };
    // Wren's link is let rest; tern's drops with nothing said of it.
    drop(claims[place("wren")].take());
    let marked = rest_marked(&skiff.store, "wren", 7000);
    assert_eq!(marked, "it reads out of reach, with no ending counted");
    assert!(skiff.at_rest.ask("wren", WHY), "its rest is asked");
    skiff.at_rest.taken("wren", 7).expect("and taken");
    drop(claims[place("tern")].take());
    store::out_of_reach(&skiff.store, "tern", 7000, None, i64::MAX);

    let health = daemon::Holds::health(&skiff);
    let source = |machine: &str| {
        let sources = health["sources"].as_array().expect("its sources");
        let one = sources.iter().find(|one| one["name"] == machine);
        one.cloned().expect("a source of it")
    };
    assert_eq!(
        source("wren"),
        json!({"name": "wren", "state": "stopped", "why": format!("{WHY}; {SAID}")}),
        "one at rest is stopped on the node's own word"
    );
    assert_eq!(
        source("tern")["state"],
        "refused",
        "and one that dropped is the source that is lost"
    );
}

// Council 000018 (F2, F28): only the first to name a machine at
// rest waited for its link. A start dialled wren, and one that named
// it seconds on read a machine plainly out of reach, its rest
// forgotten as it was dialled, and was refused where the first
// waited. Each that names it within a minute waits, the dial is said
// the once, and past the minute it is a machine out of reach as any.
#[tokio::test(start_paused = true)]
async fn a_start_that_names_a_machine_just_dialled_out_of_its_rest_waits_for_it_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, claims) = linking(dir.path(), &MACHINES);
    let mut claims: Vec<_> = claims.into_iter().map(Some).collect();
    let place = MACHINES.iter().position(|one| *one == "wren");
    drop(claims[place.expect("a room of the kit")].take());
    rest_marked(&skiff.store, "wren", 7000);
    assert!(skiff.at_rest.ask("wren", WHY), "its rest is asked");
    skiff.at_rest.taken("wren", 7).expect("and taken");

    // No ending of its link is counted, so only its rest is waited on.
    let since = 0;
    let awaited = Some("which was let rest");
    assert_eq!(skiff.start_awaits("wren", since), awaited, "the first");
    assert_eq!(
        skiff.start_awaits("wren", since),
        awaited,
        "a second waits for its link as the first does"
    );
    tokio::time::advance(Duration::from_secs(59)).await;
    assert_eq!(
        skiff.start_awaits("wren", since),
        awaited,
        "and one a moment before the minute is up"
    );
    assert_eq!(
        times_said("wren's link, let rest, is dialled again: a start names it"),
        1,
        "its dial is said the once: {:?}",
        crate::lines::said()
    );
    tokio::time::advance(Duration::from_secs(2)).await;
    assert_eq!(
        skiff.start_awaits("wren", since),
        None,
        "past that it is a machine out of reach as any other"
    );
}
