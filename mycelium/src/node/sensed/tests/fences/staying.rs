//! A unit its source says stays on this machine, as a worker
//! machine is told of it: open to the worker as its fence opens it,
//! so the worker may ask of it, and a line of it told only where the
//! judge of what leaves answers for the session it names. Which
//! sessions that judge shows is its own cases'
//! (`node/tests/shown/sensed.rs`); the node of these cases lists no
//! session, so it shows none.

use super::super::machines::asked_under;
use super::*;
use crate::declared::Kind;
use crate::wire::Request;

/// A line typed here to a session, and one typed on skiff, whose
/// word the source leaves out of those that stay.
const STAYS: &str = "typed/kestrel/AB12CD";
const HELD_OPEN: &str = "typed/skiff/EF34GH";

/// A table that says the lines typed under two words, kestrel's
/// said to stay, each opened as `lists` says.
fn typed(lists: &Value) -> Value {
    let mut table = json!({"sources": {"typed": {
        "units": [[["kestrel", "skiff"], "id"]],
        "fields": {"at": "time", "chars": "count", "sha": "hex"},
        "stays": ["kestrel"],
    }}});
    let (Some(table), Some(lists)) = (table.as_object_mut(), lists.as_object()) else {
        panic!("a table and its lists are objects");
    };
    table.extend(lists.clone());
    Value::Object(table.clone())
}

/// A reader's line of a line typed, as `unit` names its session.
fn typed_line(unit: &str) -> Value {
    json!({"unit": unit, "fields": {"at": "2026-12-16T14:00:00Z", "chars": "5"}})
}

/// What `shared` answers wren asking of `units` of the lines typed,
/// each at the fence `fence` says, or with none said: its lines and
/// the units it says are shut.
fn asks_of_typed(
    shared: &Shared<Memory>,
    units: &[&str],
    fence: Option<Kind>,
) -> (Vec<Value>, Vec<String>) {
    let units: Vec<String> = units.iter().map(|unit| (*unit).to_owned()).collect();
    let asked = Request::MachineSenses(crate::wire::MachineSenses {
        machine: "wren".to_owned(),
        source: "typed".to_owned(),
        fences: (units.iter())
            .filter_map(|unit| Some((unit.clone(), fence?)))
            .collect(),
        units,
        after: 0,
        ask: 0,
        opened: 0,
    });
    match shared.answer(asked) {
        Ok(Response::MachineSensed { lines, shut, .. }) => (lines, shut),
        other => panic!("a worker machine's ask is answered what it senses: {other:?}"),
    }
}

// Home's table opens that the person typed a line there to its own
// cells, and so names it; a worker machine is told whatever home's
// table names, at the fence the worker says, and a worker's
// sessions can change what its node asks. So a source says which
// of its words stay. Shut to every worker whole, what stayed left
// no cell of the realm on one able to be told the person typed, of
// any session. So a unit that stays is open to a worker as its
// fence opens it, and what is held back is each line the judge of
// what leaves doesn't answer for.
#[tokio::test]
async fn a_unit_that_stays_is_open_to_a_worker_machine_by_its_fence_and_told_unjudged_never() {
    let table = typed(&json!({"open": ["typed/kestrel", "typed/skiff"]}));
    for fence in [
        None,
        Some(Kind::Strict),
        Some(Kind::Fence),
        Some(Kind::None),
    ] {
        let dir = tempfile::tempdir().expect("a folder");
        let shared = asked_under(dir.path(), &table);
        let asked = ["typed/kestrel", STAYS, HELD_OPEN];
        assert_eq!(
            asks_of_typed(&shared, &asked, fence),
            (Vec::new(), Vec::new()),
            "what stays is open to a worker machine where the table opens it to every \
             cell, by the word and by the unit beneath it, with the fence said as {fence:?}"
        );
        let taken = shared
            .sensing
            .tray
            .found("typed", &[typed_line(STAYS), typed_line(HELD_OPEN)], 2_000)
            .expect("lines of the lines typed");
        assert_eq!(
            (taken.moved, taken.unwanted, taken.refused),
            (2, 0, 0),
            "so each line is kept for the worker machine as it is said, and this node's \
             reader goes on reading what the worker asks of"
        );
        assert_eq!(
            asks_of_typed(&shared, &asked, fence),
            (vec![typed_line(HELD_OPEN)], Vec::new()),
            "and the worker is told the line of the word that doesn't stay, and never the \
             one that does of a session nothing shows to be the realm's work, which is \
             shut to it no more than told"
        );
    }
}

// What opens a unit that stays to a worker is its fence and nothing
// else, so a worker whose cell runs strictly fenced, or says no
// fence, is answered that it is shut where the table opens it only
// to cells in no fence: its cell is told so, nothing is kept for
// it, and no judge is asked of a session for a cell that may not
// sense the unit at all.
#[tokio::test]
async fn a_unit_that_stays_is_shut_to_a_worker_machine_whose_fence_the_table_shuts_it_to() {
    let table = typed(&json!({"unfenced": ["typed/kestrel"]}));
    for fence in [None, Some(Kind::Strict)] {
        let dir = tempfile::tempdir().expect("a folder");
        let shared = asked_under(dir.path(), &table);
        assert_eq!(
            asks_of_typed(&shared, &["typed/kestrel", STAYS], fence),
            (
                Vec::new(),
                vec!["typed/kestrel".to_owned(), STAYS.to_owned()]
            ),
            "what stays is shut to a worker machine where the table opens it to no cell \
             so fenced, by the word and by the unit beneath it, the fence said as {fence:?}"
        );
        let taken = shared
            .sensing
            .tray
            .found("typed", &[typed_line(STAYS)], 2_000)
            .expect("a line of the lines typed");
        assert_eq!(
            (taken.moved, taken.unwanted),
            (0, 1),
            "and nothing of it is kept for that worker"
        );
        assert!(
            !shared.carries.with_file_name("leaves").exists(),
            "nor is the judge of what leaves asked anything"
        );
    }
}

// The judge is of what leaves this machine. A cell here that senses
// a unit that stays is told each line of it, as the lists open it,
// whichever session the line names and whatever would show it.
#[tokio::test]
async fn a_cell_of_this_machine_is_told_a_unit_that_stays_with_the_judge_asked_nothing() {
    let table = typed(&json!({"open": ["typed/kestrel"]}));
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_under(dir.path(), &table);
    let tray = &shared.sensing.tray;
    tray.stand(&one(&["typed/kestrel"]), 1_000);
    let taken = tray.found("typed", &[typed_line(STAYS)], 2_000);
    assert_eq!(
        taken.map(|found| found.moved),
        Ok(1),
        "a line typed here is held for the cell here that senses it"
    );
    let told = read(tray, 0);
    assert_eq!(
        told[0]["told"][0]["unit"],
        json!(STAYS),
        "and told it, of a session this node lists on no hypha"
    );
    assert!(
        !shared.carries.with_file_name("leaves").exists(),
        "with the judge of what leaves asked nothing"
    );
}

// A sum of a line is kept from a worker machine, where a guess
// could be tried against it. A cell of the machine the line was
// typed on has the words there to read, so it is told the sum,
// which names that one line to it.
#[tokio::test]
async fn a_cell_of_this_machine_is_told_the_sum_of_a_line_of_a_unit_that_stays() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_under(dir.path(), &typed(&json!({"open": ["typed/kestrel"]})));
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[STAYS]), 1_000);
    let mut summed = typed_line(STAYS);
    summed["fields"]["sha"] = json!("0123456789abcdef");
    let taken = tray.found("typed", &[summed], 2_000);
    assert_eq!(
        taken.map(|found| found.moved),
        Ok(1),
        "a line typed here is held with its sum"
    );
    assert_eq!(
        read(tray, 0)[0]["told"][0]["fields"]["sha"],
        json!("0123456789abcdef"),
        "and the cell here that senses its session is told the sum"
    );
}
