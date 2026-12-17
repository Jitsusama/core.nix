//! What a hold's seat is told of the asking of its start: how the
//! hold it was asked from stood, what that hold's session said was
//! typed and whether it said the person is behind it, as the book's
//! line keeps them, and none of them of a hold that named another
//! program to start next.

use serde_json::{Value, json};

use super::super::asker::asked;
use super::super::reads::{client_with, worker_machine};
use super::{AT, booked, told};
use crate::node::worker::Holdings;

// The person's word, 11 December 2026: a seat a cell started to do a
// review he typed for waited for a second word from him. Its node
// tells it, with who started it, what the asking cell said he typed
// and how that cell's hold stood as the start was counted, so it can
// tell his terminal was on that cell then.
#[tokio::test]
async fn a_session_is_told_how_its_askers_hold_stood_and_what_that_asker_said_was_typed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    let typed = json!({"line": "7e".repeat(32), "at": AT - 9_000, "changes": ["harbour#12"]});
    let words = "0a".repeat(32);
    let since = "2026-12-11T15:38:00Z";

    // A sprout this node counted for a hold of its own.
    let here = json!({
        "at": AT, "by": {"Agent": "strict"}, "started_by": "OSPREY", "sprouted_from": "b0b0d1ce",
        "asked": {"by": {"cell": "OSPREY"}, "at": AT, "words": words,
                  "joined": 0, "unjoined_since": since, "typed": typed},
    });
    booked(&session, here.clone(), "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(own["by"], json!({"cell": "OSPREY"}), "{answer}");
    assert_eq!(own["typed"], typed, "the asking cell's word: {answer}");
    let stood = json!({"address": "OSPREY", "at": AT, "words": words,
                       "joined": 0, "unjoined_since": since});
    assert_eq!(own["asked_of"], stood, "the node's own reading: {answer}");
    assert_eq!(own.get("asked"), None, "no other node said it: {answer}");

    // Its maker's relay says which machine's node read the hold, and
    // nothing typed where that cell said none.
    let relayed = json!({
        "at": AT + 5, "by": "Person", "started_by": null, "relayed_from": "kestrel",
        "asked": {"by": {"cell": "HERON1"}, "at": AT + 1, "words": words, "joined": 2},
    });
    booked(&session, relayed, "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    let stood = json!({"address": "HERON1", "at": AT + 1, "words": words,
                       "joined": 2, "from": "kestrel"});
    assert_eq!(own["asked_of"], stood, "{answer}");
    assert_eq!(own.get("typed"), None, "{answer}");
    assert_eq!(
        own["asked"]["from"], "kestrel",
        "beside who asked: {answer}"
    );

    // A line that keeps who asked and no count of terminals says
    // nothing of a hold.
    let uncounted = json!({
        "at": AT + 6, "by": "Person", "started_by": null, "relayed_from": "kestrel",
        "asked": {"by": {"cell": "HERON1"}, "at": AT + 2, "words": words},
    });
    booked(&session, uncounted, "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(own["asked"]["by"], json!({"cell": "HERON1"}), "{answer}");
    assert_eq!((own.get("asked_of"), own.get("typed")), (None, None));

    // A hold that named another program to start next is told neither:
    // which program asks now is not the node's to tell.
    let mut newest = here;
    newest["at"] = json!(AT + 7);
    booked(&session, newest, "skiff", "5e551011");
    let answer = told(&session).await;
    assert_eq!(
        answer["Ok"]["StartedOwn"]["typed"], typed,
        "told until then"
    );
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "another"]}});
    let (_, named) = asked(client_with(&session, &Holdings::default()), naming).await;
    let answer = told(&session).await;
    let own: &Value = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        (own.get("asked_of"), own.get("typed")),
        (None, None),
        "once it named another ({named}): {answer}"
    );
}

// A session the person is behind may start another to publish what
// he asked for, and that one is held from it unless it is told he is
// behind its asker. Its node tells it that session's word that he
// is, beside how that session's hold stood as the start was counted
// and never without that reading, and tells nothing of it to a hold
// that named another program to start next.
#[tokio::test]
async fn a_session_is_told_its_asker_said_the_person_is_behind_it_beside_how_that_hold_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    let words = "0a".repeat(32);
    let here = |at: i64, behind: Option<bool>| {
        let mut asked = json!({"by": {"cell": "OSPREY"}, "at": at, "words": words, "joined": 1});
        if let Some(behind) = behind {
            asked["behind"] = json!(behind);
        }
        json!({"at": at, "by": {"Agent": "strict"}, "started_by": "OSPREY",
               "sprouted_from": "b0b0d1ce", "asked": asked})
    };

    // A sprout this node counted for a hold of its own, whose asker
    // said so.
    booked(&session, here(AT, Some(true)), "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        own.get("behind"),
        Some(&json!(true)),
        "the asking session's word: {answer}"
    );
    assert_eq!(
        own["asked_of"]["joined"], 1,
        "beside the node's own reading: {answer}"
    );

    // One whose asker said no, or nothing, is told no such key.
    for (later, unsaid) in [(1, Some(false)), (2, None)] {
        booked(&session, here(AT + later, unsaid), "skiff", "5e551011");
        let answer = told(&session).await;
        let own = &answer["Ok"]["StartedOwn"];
        assert_eq!(own.get("behind"), None, "said {unsaid:?}: {answer}");
        assert_eq!(
            own["asked_of"]["joined"], 1,
            "its asker's hold is told all the same: {answer}"
        );
    }

    // Its maker's relay carries the word with the reading it is of.
    let relayed = json!({
        "at": AT + 3, "by": "Person", "started_by": null, "relayed_from": "kestrel",
        "asked": {"by": {"cell": "HERON1"}, "at": AT + 3, "words": words,
                  "joined": 2, "behind": true},
    });
    booked(&session, relayed, "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        own.get("behind"),
        Some(&json!(true)),
        "as kestrel's node kept it: {answer}"
    );
    assert_eq!(
        own["asked_of"]["from"], "kestrel",
        "beside whose reading it is: {answer}"
    );

    // A line that keeps no count of terminals tells of no hold, so
    // it tells nothing of who is behind one.
    let uncounted = json!({
        "at": AT + 4, "by": "Person", "started_by": null, "relayed_from": "kestrel",
        "asked": {"by": {"cell": "HERON1"}, "at": AT + 4, "words": words, "behind": true},
    });
    booked(&session, uncounted, "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        (own.get("asked_of"), own.get("behind")),
        (None, None),
        "no reading of a hold, no word beside it: {answer}"
    );

    // A hold that named another program to start next is told
    // neither: which program asks now is not the node's to tell.
    booked(&session, here(AT + 5, Some(true)), "skiff", "5e551011");
    let answer = told(&session).await;
    assert_eq!(
        answer["Ok"]["StartedOwn"].get("behind"),
        Some(&json!(true)),
        "told until it names another: {answer}"
    );
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "another"]}});
    let (_, named) = asked(client_with(&session, &Holdings::default()), naming).await;
    let answer = told(&session).await;
    let own: &Value = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        (own.get("asked_of"), own.get("behind")),
        (None, None),
        "once it named another ({named}): {answer}"
    );
}

// A session's own pi starts another by a plain start, whose command
// hands the new session no seed, so its line keeps no hash of one.
// Its node tells it how its asker's hold stood and that asker's
// word that the person is behind it all the same, and tells no
// `words` rather than a hash of nothing.
#[tokio::test]
async fn a_session_whose_start_handed_it_no_seed_is_told_its_askers_hold_and_no_hash() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    let unseeded = json!({
        "at": AT, "by": {"Agent": "strict"}, "started_by": "OSPREY",
        "asked": {"by": {"cell": "OSPREY"}, "at": AT, "joined": 1, "behind": true},
    });
    booked(&session, unseeded, "skiff", "5e551011");

    let answer = told(&session).await;

    let own = &answer["Ok"]["StartedOwn"];
    let stood = json!({"address": "OSPREY", "at": AT, "joined": 1});
    assert_eq!(
        own["asked_of"], stood,
        "how its asker's hold stood, with no hash of a seed: {answer}"
    );
    assert_eq!(
        own.get("behind"),
        Some(&json!(true)),
        "and its asker's word beside it: {answer}"
    );

    // Its maker's relay of such a start is told the same, naming
    // the machine whose node read the hold, and no `asked`: that
    // is there to tell a seed by, and says no hash of nothing.
    let relayed = json!({
        "at": AT + 1, "by": "Person", "started_by": null, "relayed_from": "kestrel",
        "asked": {"by": {"cell": "HERON1"}, "at": AT + 1, "joined": 2, "behind": true},
    });
    booked(&session, relayed, "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    let stood = json!({"address": "HERON1", "at": AT + 1, "joined": 2, "from": "kestrel"});
    assert_eq!(
        own["asked_of"], stood,
        "as kestrel's node read it: {answer}"
    );
    assert_eq!(
        own.get("asked"),
        None,
        "and no word of a seed's hash where the line keeps none: {answer}"
    );
}

/// A line as a machine's book keeps a lane a worker beside relayed,
/// taken as an agent's: counted toward no cell here, relayed from
/// tern, `proven` or not by the link's key as its own end's, and
/// keeping `asked` of who asked it.
fn relayed_from_beside(proven: bool, who: &Value) -> Value {
    json!({
        "at": AT, "by": {"Agent": "fence"}, "started_by": null,
        "relayed_from": "tern", "relay_proven": proven,
        "made_by": {"cell": "HERON1"}, "asked": who,
    })
}

// A cell begun on a worker beside for another cell's need asked
// its node who started it and was told nobody: the answer said `by`
// unknown and no `asked`, so its hypha named no asker and its end
// was the person's to hear of. The line of a relay a machine takes
// as an agent's keeps the cell that asked only where the link's key
// proved the relay as its own end's and the relaying node named the
// session that asked. The session such a line began is told that
// cell, never the person, when this node counted the start, the
// hash of what it was handed and the machine whose node said so,
// and nothing of the asking hold or of which session asked. `by`
// stays what this node counted, and the record is drawn with no
// asker still.
#[tokio::test]
async fn a_session_a_worker_besides_proven_relay_began_is_told_which_cell_asked() {
    let words = "0a".repeat(32);
    let who = json!({"by": {"cell": "HERON1"}, "at": AT, "words": words, "asker": "01b2"});
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let line = relayed_from_beside(true, &who);
    booked(&machine, line, "skiff", "5e551011");

    let answer = told(&machine).await;
    assert_eq!(
        answer,
        json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": "unknown",
            "at": AT,
            "relayed_from": "tern",
            "asked": {"by": {"cell": "HERON1"}, "at": AT, "words": words, "from": "tern"},
        }}}),
        "wanted the cell tern's node said asked, and that tern said so"
    );
    let named = machine.starts.named();
    let drawn = named.of("skiff", "5e551011").expect("its line names it");
    assert_eq!(
        drawn.asked_by, None,
        "wanted its record drawn with no asker of an agent's relay"
    );
}

// What such a line is told rests on the link's key and on a session
// named: a line no key proved as its link's own end's, and one that
// names no session that asked, tell nothing of who asked, as a hand
// that wrote either into a book would find. A hold that named
// another program to start next is told nothing of it either.
#[tokio::test]
async fn a_relay_from_beside_unproven_or_naming_no_session_tells_nothing_of_who_asked() {
    let words = "0a".repeat(32);
    let named = json!({"by": {"cell": "HERON1"}, "at": AT, "words": words, "asker": "01b2"});
    let unnamed = json!({"by": {"cell": "HERON1"}, "at": AT, "words": words});
    for (proven, who) in [(false, &named), (true, &unnamed)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), None);
        let line = relayed_from_beside(proven, who);
        booked(&machine, line, "skiff", "5e551011");
        let answer = told(&machine).await;
        let own = &answer["Ok"]["StartedOwn"];
        assert_eq!(
            own["relayed_from"],
            json!("tern"),
            "wanted its own start told as the relay it is: {answer}"
        );
        assert_eq!(
            own.get("asked"),
            None,
            "proven {proven}, of {who}: wanted nothing told of who asked: {answer}"
        );
    }

    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    let line = relayed_from_beside(true, &named);
    booked(&session, line, "skiff", "5e551011");
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "another"]}});
    let (_, said) = asked(client_with(&session, &Holdings::default()), naming).await;
    let answer = told(&session).await;
    assert_eq!(
        answer["Ok"]["StartedOwn"].get("asked"),
        None,
        "wanted nothing told of who asked once it named another ({said}): {answer}"
    );
}
