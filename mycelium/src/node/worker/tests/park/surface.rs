//! Which of the person's surfaces asked a hold's start, as the
//! session that runs in it is told beside who started the hold:
//! what a node proved and its book of starts keeps, and nothing of a
//! start whose line says a surface no node could have proved.

use serde_json::{Value, json};

use super::super::reads::worker_machine;
use super::{AT, booked, told};

/// When the node that counted the starts below says it did, in
/// milliseconds since the epoch.
const ASKED_AT: i64 = AT - 40;

/// Who asked a start, the person, as its counting node says it,
/// with `surface` beside it where it says one.
fn the_persons(surface: Option<Value>) -> Value {
    let mut asked = json!({"by": "person", "at": ASKED_AT, "words": "c0".repeat(32)});
    if let (Some(surface), Some(asked)) = (surface, asked.as_object_mut()) {
        asked.insert("surface".to_owned(), surface);
    }
    asked
}

/// The line a book keeps of the person's start that says `asked` of
/// who asked it, relayed from `from` where a machine relayed it.
fn kept_saying(asked: &Value, from: Option<&str>) -> Value {
    json!({"at": AT, "by": "Person", "started_by": null, "relayed_from": from, "asked": asked})
}

/// What a session in the hold of a start booked as `line` is told
/// of who asked it: null where it is told nothing.
async fn told_asked(line: Value) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    booked(&machine, line, "skiff", "5e551011");
    let told = told(&machine).await;
    let own = told.get("Ok").and_then(|said| said.get("StartedOwn"));
    own.and_then(|own| own.get("asked"))
        .cloned()
        .unwrap_or(Value::Null)
}

// Who asked alone is its asker's word, so a start this node counted
// tells its session of no asker for it. Nor does a surface no node
// could have proved change that: one in no word a surface is named
// by, or one said of a cell's ask.
#[tokio::test]
async fn a_start_its_own_node_counted_tells_of_no_asker_without_a_surface_it_proved() {
    let mut a_cells = the_persons(Some(json!("launcher")));
    let keys = a_cells.as_object_mut().expect("who asked is said in keys");
    keys.insert("by".to_owned(), json!({"cell": "OSPREY"}));
    for asked in [
        the_persons(None),
        the_persons(Some(json!("Launcher"))),
        the_persons(Some(json!(true))),
        a_cells,
    ] {
        assert_eq!(
            told_asked(kept_saying(&asked, None)).await,
            Value::Null,
            "wanted no asker told of a line saying {asked}"
        );
    }
}

// A session begun from the launcher acts for the person with no
// line typed only where its node says the person asked its start,
// which a node says of a start it counted by a surface it proved. A
// node that proved the launcher asked keeps that on the start's
// line, and the session reads it with who asked and the hash of its
// seed, naming no machine, since no other node said so.
#[tokio::test]
async fn a_session_is_told_the_surface_its_own_node_proved_asked_its_start() {
    let asked = the_persons(Some(json!("launcher")));
    assert_eq!(
        told_asked(kept_saying(&asked, None)).await,
        asked,
        "wanted who asked with the surface, and no machine named"
    );
}

// The same start relayed to another machine by the node that made
// it: that node proved the surface, and the session is told it with
// the machine that said so.
#[tokio::test]
async fn a_session_is_told_the_surface_its_makers_node_proved_and_which_machine_said_so() {
    let asked = the_persons(Some(json!("launcher")));
    let mut wanted = asked.clone();
    let keys = wanted.as_object_mut().expect("who asked is said in keys");
    keys.insert("from".to_owned(), json!("kestrel"));
    assert_eq!(
        told_asked(kept_saying(&asked, Some("kestrel"))).await,
        wanted,
        "wanted the surface beside who asked and the machine that said so"
    );
}
