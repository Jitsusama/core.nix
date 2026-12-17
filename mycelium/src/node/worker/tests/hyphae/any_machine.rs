//! A quest its node's index doesn't hold, asked for by a session on a
//! machine that is no worker: a lasting machine, or one that declares
//! nothing of itself. The realm bounds a read, and only machines of
//! one realm link, so such a machine asks the machines a link of its
//! reaches as a worker does, where it hangs from none and where the
//! machine it hangs from has no document of the quest to give. One
//! that hangs from none remembers a round that found none to hold
//! the quest as any does, and asks none of them again for a minute.

use std::fs;
use std::time::Duration;

use serde_json::json;

use super::super::super::super::Shared;
use super::super::beside::{a_machine, carry};
use super::super::far::{LATER, asking, dialled, heard, read_of};
use super::held_none::{NOR_LATELY, answers, has_none, linked, none_of, record};
use crate::declared::Declared;
use crate::store::memory::Memory;

/// A quest no machine's record names.
const OTHER: &str = "QEST-20261127-OTHER1";

/// Has `machine` declare `declared` of itself, or nothing where it
/// is none.
pub(super) fn declares(machine: &Shared<Memory>, declared: Option<&Declared>) {
    match declared {
        None => fs::remove_file(&machine.declared).expect("it is taken away"),
        Some(declared) => {
            let declared = serde_json::to_vec(declared).expect("a declaration");
            fs::write(&machine.declared, declared).expect("it is written");
        }
    }
}

/// What a session is told of `quest` on a machine that hangs from
/// none, and `more` of the machines it asked.
pub(super) fn alone(quest: &str, more: &str) -> serde_json::Value {
    json!({"Err": format!(
        "this node's index holds no {quest}, and it hangs from no machine{more}"
    )})
}

// Joel's word, that anything on one realm should have access to
// the same information. A machine that was no worker asked no
// machine for a quest its index lacked, so a session at home, or on
// a laptop, read nothing of a quest only a worker held.
#[tokio::test]
async fn a_machine_that_is_no_worker_reads_a_quest_from_a_machine_it_links() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = a_machine(dir.path());
    skiff.lends_from = None;
    let mut tern = dialled(&skiff, &carry("tern")).await;
    // One that declares nothing of itself, then a lasting machine.
    let lasting = Declared::default();
    for (quest, declared) in [(LATER, None), (OTHER, Some(&lasting))] {
        declares(&skiff, declared);
        let mut read = asking(&skiff, json!({"Hyphae": {"quest": quest}}));
        answers(&mut tern, &mut read, record(quest)).await;
        assert_eq!(
            read.await.expect("the reader's run"),
            read_of("tern", &record(quest)),
            "tern is asked for {quest}, and the session reads the record as tern answered it"
        );
    }
}

#[tokio::test]
async fn a_lasting_machine_asks_beside_what_the_machine_it_hangs_from_has_none_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, [mut osprey, mut tern, mut wren]) = linked(dir.path()).await;
    declares(&skiff, Some(&Declared::default()));
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    has_none(&mut osprey, &mut read, ("osprey", LATER)).await;
    has_none(&mut tern, &mut read, ("tern", LATER)).await;
    answers(&mut wren, &mut read, record(LATER)).await;
    assert_eq!(
        read.await.expect("the reader's run"),
        read_of("wren", &record(LATER)),
        "the machines beside are asked once osprey has none to give, and wren's record is read"
    );
}

// KP0L6A's bound on that: an id no machine asked held is not asked
// round again inside a minute. A machine that hangs from none asked
// every machine it links at each ask for such an id.
#[tokio::test]
async fn a_machine_that_hangs_from_none_asks_none_again_for_a_minute_where_they_held_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = a_machine(dir.path());
    skiff.lends_from = None;
    let mut tern = dialled(&skiff, &carry("tern")).await;
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    answers(&mut tern, &mut read, json!({"Err": none_of("tern", LATER)})).await;
    let none = "; nor did any machine beside it that a link here proves answer for it: 1 asked";
    assert_eq!(
        read.await.expect("the reader's run"),
        alone(LATER, none),
        "tern was asked, and held none"
    );

    // Inside the minute no machine is asked, and the session is told
    // why.
    let told = tokio::select! {
        biased;
        handed = heard(&mut tern.0) => panic!("tern was asked: {handed}"),
        told = asking(&skiff, json!({"Hyphae": {"quest": LATER}})) => told,
    };
    assert_eq!(
        told.expect("the reader's run"),
        alone(LATER, NOR_LATELY),
        "tern is not asked again, and the refusal says when it will be"
    );
    let whole = alone(LATER, NOR_LATELY)["Err"].as_str().map(str::len);
    assert!(
        whole.is_some_and(|letters| letters < 240),
        "and says it whole in a line a session reads: {whole:?} letters"
    );

    // The minute out, it is asked again.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(60)).await;
    tokio::time::resume();
    let mut read = asking(&skiff, json!({"Hyphae": {"quest": LATER}}));
    let second = answers(&mut tern, &mut read, record(LATER)).await;
    assert_eq!(
        (second, read.await.expect("the reader's run")),
        (json!(1), read_of("tern", &record(LATER))),
        "tern is asked for the quest again once the minute is out, and answers it"
    );
}
