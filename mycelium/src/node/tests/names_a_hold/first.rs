//! The first session that names a start's hold, as a node keeps it
//! at a judgement and tells the cell that asked for the start: once,
//! with the address the session goes by, and only of a start that
//! began new work a cell asked for. The link's presence is written
//! by hand, and no holder runs.

use super::super::carry_failed::said_to;
use super::*;
use crate::node::book_said::stands_said;
use crate::node::starts::{FirstSession, Stood};

/// The key the start of [`STARTED`] is listed by.
const KEY: &str = "start:tern/7e4a0b12";

/// The quest the session that names [`STARTED`] says it works in.
const QUEST: &str = "QEST-20261116-HARBOR";

/// A start OAR001 asked now of a cell called "Nets Mended", saying
/// `more` besides, as the book keeps one.
fn oars(more: &Value) -> Value {
    let mut line = asked_now(
        &json!({"Agent": "fence"}),
        &json!({"started_by": "OAR001", "title": "Nets Mended"}),
    );
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    line
}

/// Skiff's node and its store, its book holding `start` as the start
/// of [`STARTED`] on tern.
fn skiff_that_began(dir: &Path, start: Value) -> (Shared<Memory>, Memory) {
    let (skiff, store) = skiff_woven(dir, &[]);
    began(&skiff, start, (TERN, STARTED));
    (skiff, store)
}

/// Has tern's link write `session`'s presence in `store`, at
/// `address`, naming [`STARTED`] as its hold and [`QUEST`] as the
/// quest it works in.
fn names_it_in_its_quest(store: &Memory, session: &str, address: &str) {
    let mut presence = carried(session, address, (TERN, STARTED, "OAR001"));
    presence["quest"] = json!(QUEST);
    store.start_elsewhere(session, TERN, presence);
}

/// Each thing skiff's node told OAR001, whole.
fn told_oar(skiff: &Shared<Memory>) -> Vec<String> {
    (said_to(skiff, "OAR001").into_iter())
        .map(|said| said.text)
        .collect()
}

/// What the `start` kind's record of [`STARTED`] says of its first
/// session.
fn first_listed(skiff: &Shared<Memory>) -> Value {
    let listed = skiff.starts.records();
    let one = listed.get(KEY).expect("the start is listed");
    one["first_session"].clone()
}

/// The start of a hold on tern OAR001 asked for at eight o'clock,
/// called "Nets Mended", which WREN01's session named `after`
/// milliseconds on.
fn stood(held: &str, after: i64) -> Stood {
    let asked_at = 1_800_000_000_000;
    Stood {
        machine: TERN.to_owned(),
        held: held.to_owned(),
        first: FirstSession {
            session: "s-wren".to_owned(),
            address: "WREN01".to_owned(),
            at: asked_at + after,
        },
        asked_at,
        asked_by: Some("OAR001".to_owned()),
        title: Some("Nets Mended".to_owned()),
    }
}

// A cell that asked for a cell was answered once its holder held,
// and heard no more: whether a session ever stood in that hold, and
// the address to reach it by, it could only ask of every session.
// The node tells it as the first session names the hold, and at no
// judgement after.
#[tokio::test]
async fn the_cell_that_asked_for_a_cell_is_told_once_which_session_stands_in_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_began(dir.path(), oars(&json!({})));
    skiff.read_sessions();
    assert_eq!(
        told_oar(&skiff),
        Vec::<String>::new(),
        "nothing is told before a session names the hold"
    );

    names_it_in_its_quest(&store, "s-wren", "WREN01");
    skiff.read_sessions();
    names_it_in_its_quest(&store, "s-reed", "REED02");
    skiff.read_sessions();

    let told = told_oar(&skiff);
    let [one] = &told[..] else {
        panic!("its asker is told once: {told:?}");
    };
    let begins = format!(
        "WREN01 stands on {TERN} as the cell you asked for, \"Nets Mended\": held there as \
         {STARTED}, in {QUEST}, "
    );
    assert!(
        one.starts_with(&begins) && one.contains(" s after you asked at "),
        "by the address, the machine, the hold and the quest, and how long after: {one}"
    );
    let first = first_listed(&skiff);
    assert_eq!(
        (first["session"].clone(), first["address"].clone()),
        (json!("s-wren"), json!("WREN01")),
        "and the start's record says the same session: {first}"
    );
}

// The person's own start has no cell to tell: its record alone says
// which session stands in its hold, for a launcher or a command to
// read.
#[tokio::test]
async fn a_start_the_person_asked_tells_no_cell_and_its_record_says_who_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = skiff_that_began(dir.path(), the_persons());

    names_it_in_its_quest(&store, "s-wren", "WREN01");
    skiff.read_sessions();

    let said: Vec<String> = (skiff.store.message_ids(0).iter())
        .filter_map(|id| skiff.store.message(id))
        .filter_map(|body| mesh::message(&body))
        .map(|said| said.text)
        .filter(|text| text.contains(" as the cell you asked for"))
        .collect();
    assert_eq!(said, Vec::<String>::new(), "nobody is told who stands");
    let first = first_listed(&skiff);
    assert_eq!(
        first["address"],
        json!("WREN01"),
        "and the record says who stands: {first}"
    );
}

// A start that brings a session back began no cell anybody waits to
// hear of: the cell that asked it is told nothing of who names its
// hold, though its record says who does.
#[tokio::test]
async fn a_start_that_brings_a_session_back_tells_its_asker_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let back = oars(&json!({"reopens": "s-wren"}));
    let (skiff, store) = skiff_that_began(dir.path(), back);

    names_it_in_its_quest(&store, "s-wren", "WREN01");
    skiff.read_sessions();

    assert_eq!(
        told_oar(&skiff),
        Vec::<String>::new(),
        "its asker is told nothing"
    );
    let first = first_listed(&skiff);
    assert_eq!(
        first["address"],
        json!("WREN01"),
        "and the record says who stands: {first}"
    );
}

// The words whole, each part by what the start and the session say:
// the title where the start named one, the quest where it could be a
// quest's id, the hold where it could be a hold's.
#[test]
fn the_telling_says_the_address_the_machine_the_hold_and_how_long_after_the_asking() {
    let whole = stands_said(&stood(STARTED, 14_000), Some(QUEST));
    assert_eq!(
        whole,
        format!(
            "WREN01 stands on {TERN} as the cell you asked for, \"Nets Mended\": held there \
             as {STARTED}, in {QUEST}, 14 s after you asked at 08:00:00Z."
        ),
        "of a start that named a title, by a session that says a quest"
    );

    let mut bare = stood("no hold's id!", -1);
    bare.title = None;
    let least = stands_said(&bare, Some("a quest/elsewhere"));
    assert_eq!(
        least,
        format!(
            "WREN01 stands on {TERN} as the cell you asked for: held there under what is no \
             id, 0 s after you asked at 08:00:00Z."
        ),
        "of one that named none, held as no id, by a session whose quest could be none"
    );
}
