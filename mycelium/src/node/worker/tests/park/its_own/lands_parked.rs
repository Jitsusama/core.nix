//! A hold begun by an arrival that lands parked: the session that
//! arrival brings is the hold's own, so the program that lays it
//! names the hold's next start and marks the hold parked as that
//! session would, and the hold is told who asked its start as before.
//!
//! A session carried at rest lands by `pi-carry arrive` alone, which
//! starts no pi. It asks its node, as the process the kernel shows
//! below the hold's program, to name pi reopening the session as
//! what the hold starts next, and to mark the hold parked. A node
//! that read no session in that arrival's words would take the
//! naming as another's and tell the hold of no asker from then on.
//!
//! And what the record of such a hold says of the machine its
//! session left: that the machine that made this one made it too,
//! read off the node's own book of starts and its own record of
//! that machine, and left out wherever either says less.

use serde_json::{Value, json};

use super::super::super::asker::asked;
use super::super::super::reads::client_with;
use super::super::super::stands::records;
use super::super::{AT, booked};
use super::{marks_its_hold, record_of, started_by, still_told, told_once_named};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::node::worker::sprout::tests::beside::skiff_beside_machines;
use crate::node::worker::sprout::tests::named::{declares_a_worker, says_made_by};
use crate::store::memory::Memory;

/// The command that lands `session` parked on skiff from tern, as a
/// carry the cell 7WRKR1 ordered gives it.
fn landing(session: &str) -> Value {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: "7WRKR1".to_owned(),
        why: "tern is short of memory".to_owned(),
    };
    let start =
        crate::carry::parked_arriving("QEST-20261112-HARBOR", "tern", "skiff", &one, &ordered)
            .expect("a cell's order, with its reason, rides a parked arrival");
    json!(start.command)
}

// From a hold whose command is an
// arrival that lands parked, a naming of pi reopening the session it
// brings, by its record's path or by its id, is the hold's own and
// marks nothing, and the same program marks the hold parked.
#[tokio::test]
async fn a_hold_an_arrival_that_lands_parked_began_names_its_sessions_pi_and_parks_unmarked() {
    for named in [record_of("01a1"), "01a1".to_owned()] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = started_by(dir.path(), Some(landing("01a1")));
        let after = told_once_named(&skiff, &named).await;
        still_told(&skiff, &after, &format!("its session named as {named}"));
        let parking = json!({"ParkOwn": {}});
        let (_, parked) = asked(client_with(&skiff, &Holdings::default()), parking).await;
        assert_eq!(
            parked,
            json!({"Ok": "Parked"}),
            "named as {named}: the hold is marked parked for it"
        );
        assert!(
            crate::hold::parked(&skiff.held, "5e551011").exists(),
            "named as {named}: where its holder reads the mark"
        );
        assert!(
            !skiff.is_marked("5e551011"),
            "named as {named}: and parking marks it another's no more than the naming did"
        );
    }
}

// And the arrival's words are no way round the mark: a naming of a
// session that arrival doesn't bring marks the hold, as from a hold
// begun by any other command.
#[tokio::test]
async fn a_hold_an_arrival_that_lands_parked_began_is_marked_by_a_naming_of_another_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_by(dir.path(), Some(landing("01a1")));
    assert!(
        marks_its_hold(&skiff, &record_of("01a2")).await,
        "a session the arrival doesn't bring is none of the hold's own"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_by(dir.path(), Some(landing("01a1")));
    let after = told_once_named(&skiff, "01a1").await;
    still_told(&skiff, &after, "beside it, the one it brings");
}

/// The key a hold's record says where the machine its session left
/// was made by the machine that made this one.
const ALIKE: &str = "from_made_alike";

/// The command that lands `01a1` on skiff from `from`, as a carry
/// the cell 7WRKR1 ordered gives it: parked, or waking.
fn lands(from: &str, parked: bool) -> Value {
    let one = crate::carry::Done {
        session: "01a1".to_owned(),
        started_before: None,
    };
    let ordered = crate::carry::Ordered {
        by: "7WRKR1".to_owned(),
        why: "it is short of memory".to_owned(),
    };
    let quest = "QEST-20261112-HARBOR";
    let start = if parked {
        crate::carry::parked_arriving(quest, from, "skiff", &one, &ordered)
            .expect("a cell's order, with its reason, rides a parked arrival")
    } else {
        crate::carry::arriving(quest, from, "skiff", &one, Some(&ordered))
    };
    json!(start.command)
}

/// The line skiff's book keeps of an arrival `from` relayed over a
/// link its key proved, that machine's node saying it kept the
/// carry.
fn relayed_kept(from: &str) -> Value {
    json!({
        "at": AT,
        "by": {"Agent": "fence"},
        "started_by": null,
        "arrives": true,
        "relayed_from": from,
        "relay_proven": true,
        "arrival_kept": true,
    })
}

/// Skiff, a worker that reads kestrel for itself as the machine
/// that made it, its record of tern saying kestrel made tern too,
/// its hold 5e551011 keeping `command` and its book the start
/// `line` as that hold's, where one is given.
fn skiff_landed(dir: &std::path::Path, command: Value, line: Option<Value>) -> Shared<Memory> {
    let (skiff, _given, _book) = skiff_beside_machines(dir);
    declares_a_worker(&skiff);
    says_made_by(&skiff, "tern", &json!("kestrel"));
    records(&skiff.held.join("5e551011.json"), "command", command);
    if let Some(line) = line {
        booked(&skiff, line, "skiff", "5e551011");
    }
    skiff
}

/// What the record `skiff` answers a process in its hold 5e551011
/// says under [`ALIKE`], none where it says nothing there.
async fn says_alike(skiff: &Shared<Memory>) -> Option<Value> {
    let client = client_with(skiff, &Holdings::default());
    let (_, said) = asked(client, json!({"HeldOwn": {}})).await;
    let record = said.pointer("/Ok/HeldOwn").and_then(Value::as_object);
    let record = record.unwrap_or_else(|| panic!("its hold's record is answered: {said}"));
    assert_eq!(
        record.get("id"),
        Some(&json!("5e551011")),
        "the record is its own hold's, each key as its holder keeps it: {said}"
    );
    record.get(ALIKE).cloned()
}

/// Fails unless the record of the hold a parked arrival from tern
/// began says tern was made as skiff was: what each case below
/// then takes one thing away from.
async fn says_tern_was_made_alike() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_landed(dir.path(), lands("tern", true), Some(relayed_kept("tern")));
    assert_eq!(
        says_alike(&skiff).await,
        Some(json!(true)),
        "a parked arrival relayed from a machine its own maker made says so"
    );
}

/// What a case does to skiff's records before its hold is asked.
type Change = fn(&Shared<Memory>);

// The harness that wakes a session moved at rest reads whether the
// machine it left and the one it woke on have one maker, and holds
// the machine left only as a name in words a fenced command could
// have written. So its node says it: of the machine its book keeps
// as relaying the arrival, where its record of that machine names
// the maker it reads for itself. A machine that says another
// maker, or none, or is the maker or a person's own, is said
// nothing of, however it stands beside this one for a run.
#[tokio::test]
async fn a_parked_arrivals_hold_says_the_machine_it_left_was_made_as_this_one_only_where_it_was() {
    says_tern_was_made_alike().await;
    let unlike: [(&str, &str, Change); 5] = [
        ("tern", "its node says another machine made it", |skiff| {
            says_made_by(skiff, "tern", &json!("heron"));
        }),
        ("tern", "its node says no machine made it", |skiff| {
            says_made_by(skiff, "tern", &Value::Null);
        }),
        ("wren", "a worker beside that says no maker", |_| {}),
        ("kestrel", "the machine that made this one", |_| {}),
        ("osprey", "a machine a person works at", |_| {}),
    ];
    for (from, what, change) in unlike {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_landed(dir.path(), lands(from, true), Some(relayed_kept(from)));
        change(&skiff);
        assert_eq!(
            says_alike(&skiff).await,
            None,
            "left {from}, {what}: the key is left out"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    says_made_by(&skiff, "tern", &json!("kestrel"));
    let hold = skiff.held.join("5e551011.json");
    records(&hold, "command", lands("tern", true));
    booked(&skiff, relayed_kept("tern"), "skiff", "5e551011");
    assert!(
        skiff.reads_its_maker().is_err(),
        "a machine that declares no worker reads no maker for itself"
    );
    assert_eq!(
        says_alike(&skiff).await,
        None,
        "a node that reads no maker for itself says nothing of another's"
    );
}

// Only a hold whose start landed a carried session parked is said
// it of: one a carry woke its session in, and one no carry began,
// say nothing, whatever the book keeps of their start.
#[tokio::test]
async fn a_hold_no_parked_arrival_began_says_nothing_of_the_machine_its_session_left() {
    says_tern_was_made_alike().await;
    let others = [
        ("an arrival that woke its session", lands("tern", false)),
        ("a start no carry made", json!(["pi"])),
        (
            "pi reopening the session",
            json!(["pi", "--session", "01a1"]),
        ),
    ];
    for (what, command) in others {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_landed(dir.path(), command, Some(relayed_kept("tern")));
        assert_eq!(
            says_alike(&skiff).await,
            None,
            "{what}: the key is left out"
        );
    }
}

// The machine is the one the node's own book keeps as relaying the
// arrival with its carry kept, and never one the start's words
// name: whoever asks a start chooses its words. So a line that
// says no carry kept, as every line a node from before that word
// wrote, a line that names no relay, a book that keeps no line of
// the hold, and a line that names another machine than the words
// do, each leave the key out.
#[tokio::test]
async fn a_parked_arrivals_hold_says_it_only_by_the_books_line_of_a_relay_that_kept_the_carry() {
    says_tern_was_made_alike().await;
    let without = |key: &str| {
        let mut line = relayed_kept("tern");
        line.as_object_mut().expect("a line").remove(key);
        Some(line)
    };
    let lines = [
        (
            "a line from before a carry kept was said",
            without("arrival_kept"),
        ),
        ("a line that names no relay", without("relayed_from")),
        ("a book that keeps no line of the hold", None),
        (
            "a line that names wren, the words tern",
            Some(relayed_kept("wren")),
        ),
    ];
    for (what, line) in lines {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = skiff_landed(dir.path(), lands("tern", true), line);
        assert_eq!(
            says_alike(&skiff).await,
            None,
            "{what}: the key is left out"
        );
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_landed(dir.path(), lands("tern", true), None);
    booked(&skiff, relayed_kept("tern"), "tern", "5e551011");
    assert_eq!(
        says_alike(&skiff).await,
        None,
        "a line of a start another machine holds under the hold's id says nothing of it"
    );
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_landed(dir.path(), lands("tern", true), Some(relayed_kept("tern")));
    let newer = json!({"at": AT + 1, "by": "Person"});
    booked(&skiff, newer, "skiff", "5e551011");
    assert_eq!(
        says_alike(&skiff).await,
        None,
        "the hold's newest start here names no relay, whatever an older one did"
    );
}

// A hold marked as naming another's program is told nothing of its
// first start, since what the book keeps of that is no word of
// what runs there by then: nor is it said which machine a session
// left.
#[tokio::test]
async fn a_marked_hold_says_nothing_of_the_machine_its_session_left() {
    says_tern_was_made_alike().await;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_landed(dir.path(), lands("tern", true), Some(relayed_kept("tern")));
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "01a1"]}});
    let (_, named) = asked(client_with(&skiff, &Holdings::default()), naming).await;
    assert_eq!(
        named,
        json!({"Ok": {"Named": {"held": "5e551011"}}}),
        "the session the arrival brings is named"
    );
    assert_eq!(
        says_alike(&skiff).await,
        Some(json!(true)),
        "its own session named again marks nothing, so the key stands"
    );
    skiff.named_own("5e551011");
    assert!(skiff.is_marked("5e551011"), "the hold is marked");
    assert_eq!(
        says_alike(&skiff).await,
        None,
        "a marked hold: the key is left out"
    );
}
