//! Which of its node's quests say a need's words, asked through the
//! worker socket by a worker machine's session: a chemosense, answered
//! as the node's own socket answers one, to a hold that reads the
//! realm and to no other.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::presence;
use super::super::reads::{client_of, worker_below, worker_machine};
use crate::node::{Shared, document, hyphae};
use crate::store::memory::Memory;

/// kestrel's quest, whose README says why a repack is stopped.
const KESTRL: &str = "QEST-20261116-KESTRL";

/// osprey's quest, which says other things.
const OSPREY: &str = "QEST-20261117-OSPREY";

/// What kestrel's README says.
const STOPPED: &str = "---\nstatus: active\n---\n# Teach Kestrel to Hover\n\nThe night repack \
                       of world is stopped since the grant ran out.\n";

/// What osprey's README says.
const DIVES: &str = "# Ospreys Dive\n\nThey dive at night.\n";

/// `machine`, its node sharing a quest store under `dir` that holds
/// kestrel's quest and osprey's.
fn sharing(mut machine: Shared<Memory>, dir: &Path) -> Shared<Memory> {
    let store = dir.join("quests");
    for (quest, text) in [(KESTRL, STOPPED), (OSPREY, DIVES)] {
        fs::create_dir_all(store.join(quest)).expect("its folder");
        fs::write(store.join(quest).join("README.md"), text).expect("written");
    }
    let store = Some(store);
    let index = Arc::new(hyphae::Hyphae::at(store.clone()));
    machine.documents = Arc::new(document::Documents::of(store, Arc::clone(&index)));
    machine.hyphae = index;
    machine
}

/// What `machine` answers `asked`, the first and only ask of a
/// connection of its own.
async fn answered(machine: &Shared<Memory>, asked: Value) -> Value {
    let mut client = client_of(machine);
    tokio::task::spawn_blocking(move || client.ask(&asked))
        .await
        .expect("the asker's run")
}

/// An ask for the quests that say `words`, `most` rows at the most.
fn chemosense(words: &[&str], most: u64) -> Value {
    json!({"Chemosense": {"words": words, "most": most}})
}

// A session on a worker machine can't open its node's own socket, so
// the ask that names the quest whose record holds its context reached
// no cell there (Joel, 7 December 2026: «a clean mechanism to grab
// these without having direct file access and instead some sort of
// distributed querying mechanism»).
#[tokio::test]
async fn a_fenced_hold_is_answered_which_quests_say_its_words_as_the_nodes_own_socket_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());

    let reply = answered(&machine, chemosense(&["night", "repack"], 5)).await;

    assert_eq!(
        reply,
        json!({"Ok": {"Chemosense": {"machines": [{
            "machine": "skiff",
            "said": {
                "rows": [{
                    "quest": KESTRL, "title": "Teach Kestrel to Hover", "document": "README.md",
                    "passage": "--- status: active --- # Teach Kestrel to Hover The night \
                                repack of world is stopped since the grant ran out.",
                }],
                "kept_home": 0, "unread": 0, "quests": 2, "saying": [2, 1],
            },
        }]}}}),
        "its own machine's records, under its node's name, letter for letter"
    );
}

// What a strict session reads, a stranger's text may ask it to say, so
// it is refused a passage of any quest in the words it is refused a
// quest's document in; and a process in no hold is, too.
#[tokio::test]
async fn a_hold_that_reads_no_quest_is_refused_a_chemosense_in_the_words_a_quest_is_refused_in() {
    let (strict, loose) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("a temporary folder"),
    );
    let unheld = worker_below(loose.path(), Some("\"fence\""), None);
    for machine in [
        sharing(
            worker_machine(strict.path(), Some("\"strict\"")),
            strict.path(),
        ),
        sharing(unheld, loose.path()),
    ] {
        let quests = answered(&machine, json!({"Hyphae": {}})).await;
        assert!(quests.get("Err").is_some(), "it reads no quest: {quests}");

        let reply = answered(&machine, chemosense(&["night", "repack"], 5)).await;

        assert_eq!(reply, quests, "and is refused a chemosense in those words");
    }
}

#[tokio::test]
async fn a_chemosense_past_a_bound_is_refused_whole_through_the_worker_socket() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());

    let many = answered(&machine, chemosense(&["night"], 6)).await;
    let unknown = answered(
        &machine,
        json!({"Chemosense": {"words": ["night"], "most": 5, "quest": KESTRL}}),
    )
    .await;
    let unbounded = answered(&machine, json!({"Chemosense": {"words": ["night"]}})).await;

    assert_eq!(
        many,
        json!({"Err": "a chemosense asks 1 to 5 rows as `most`, and this one asks 6: ask again \
                       with `most` from 1 to 5"}),
        "more rows than a node says are refused, naming the bound"
    );
    for (reply, key) in [(&unknown, "`quest`"), (&unbounded, "`most`")] {
        let why = reply["Err"].as_str().unwrap_or_default();
        assert!(
            why.contains(key) && !why.contains("unknown variant"),
            "the ask is read as a chemosense and refused whole for {key}: {reply}"
        );
    }
}

// Nothing bounded how often one session asked, so one asking in a loop
// held the node's one turn from every other asker.
#[tokio::test]
async fn a_hold_is_answered_twelve_chemosenses_a_minute_and_told_when_to_ask_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());
    for nth in 1..=12 {
        let reply = answered(&machine, chemosense(&["night"], 1)).await;
        assert!(reply.get("Ok").is_some(), "ask {nth} is answered: {reply}");
    }
    // One refused for its own bounds is counted as none.
    let unread = answered(&machine, chemosense(&["night"], 6)).await;
    assert!(
        unread["Err"].as_str().unwrap_or_default().contains("rows"),
        "one past a bound is refused for the bound: {unread}"
    );

    let refused = answered(&machine, chemosense(&["night"], 1)).await;

    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.starts_with(
            "this node answers one asker 12 chemosenses a minute, and this is one more; ask \
             again in "
        ) && why.ends_with(" s"),
        "the thirteenth within the minute is refused, saying when to ask again: {refused}"
    );
}

#[tokio::test]
async fn a_chemosense_is_a_connections_first_and_only_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = sharing(worker_machine(dir.path(), Some("\"fence\"")), dir.path());
    let present = client_of(&machine);

    let refused = tokio::task::spawn_blocking(move || {
        let mut present = present;
        let taken = present.ask(&json!({"Presence": {"presence": presence("01c3", "7WRKR1")}}));
        assert!(taken.get("Ok").is_some(), "its presence is held: {taken}");
        present.ask(&chemosense(&["night"], 5))
    })
    .await
    .expect("the asker's run");

    assert_eq!(
        refused,
        json!({"Err": "a watch or a read is asked on a connection of its own"}),
        "a connection holding a presence is answered none"
    );
}
