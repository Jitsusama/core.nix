//! What the kinds a watch is sent are made of, read once for all of
//! them until the node tells of a change: the teams, which their own
//! records and the model of the cells and the networks are made of,
//! and the sessions that model is made of, with how each stands,
//! which the cells and the networks share.

use super::*;

/// Has KELP01 say `title` in `store` and `shared` read it, which
/// tells every watch of the sessions, the cells and the networks.
fn kelp_says(shared: &Shared<Memory>, store: &Memory, title: &str) {
    let said = json!({"session": "s-kelp", "addresses": ["KELP01"], "groups": [],
           "busy": true, "state": "working", "title": title,
           "at": jiff::Timestamp::now().to_string()});
    store.start_here("s-kelp", said, true);
    shared.read_sessions();
}

// A read of a busy node, 8 December: a quarter of it built the
// records its watches are sent, every kind at each telling, and the
// teams were made three times for one telling: for their own
// records, and again for the cells' and for the networks', each
// making reading every session and every quest.
#[tokio::test]
async fn the_teams_are_made_once_for_the_kinds_built_at_one_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let asked = |kind: &str| daemon::Holds::records(&shared, kind).expect("its records");
    kelp_says(&shared, &store, "Counts the Kelp");
    let before = TEAMS_MADE.get();
    let made = || TEAMS_MADE.get() - before;
    let teams = asked(team::KIND);
    cells_and_networks(&shared, 0);
    assert_eq!(
        made(),
        1,
        "one making serves the teams, the cells and the networks"
    );
    assert_eq!(asked(team::KIND), teams, "which says the same to each");
    cells_and_networks(&shared, 0);
    assert_eq!(made(), 1, "and stands until something is told");
    kelp_says(&shared, &store, "Counts the Kelp Again");
    cells_and_networks(&shared, 0);
    let told = asked(team::KIND);
    assert_eq!(
        made(),
        2,
        "once more at the next telling, whichever kind is built first"
    );
    // A get or a list is no watch: it is told of nothing, so it
    // reads what the node holds as it asks, and shares none of it.
    let read = daemon::Holds::read_records(&shared, team::KIND);
    assert_eq!(read, Some(told), "a get reads the same");
    assert_eq!(made(), 3, "made anew for it");
}

// The same read: the sessions the model is made of, every one with
// how it stands and the teams made of them, were read once for the
// cells and again for the networks at each telling, and the second
// reading compared whole with the first to find it the same.
#[tokio::test]
async fn the_models_sessions_are_read_once_for_the_cells_and_the_networks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    kelp_says(&shared, &store, "Counts the Kelp");
    let before = MODEL_READ.get();
    let read = || MODEL_READ.get() - before;
    let models = MODELS_MADE.get();
    let (cells, _, made) = cells_and_networks(&shared, models);
    assert_eq!((read(), made), (1, 1), "one reading and one model for both");
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp"),
        "made of what the node held once it told of it"
    );
    cells_and_networks(&shared, models);
    assert_eq!(read(), 1, "which stands until something is told");
    kelp_says(&shared, &store, "Counts the Kelp Again");
    let (cells, _, made) = cells_and_networks(&shared, models);
    assert_eq!((read(), made), (2, 2), "and is read once more then");
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp Again"),
        "so nothing told is missed"
    );
}

// Our council 000162's read of the cut above: what the kinds share
// stood only while every count the node tells by did, so on a node
// that talks a message kept or a weaving moved between two of the
// three builds began another telling, and the teams were made and
// the sessions read again though no session, quest or carry moved.
#[tokio::test]
async fn a_message_kept_between_two_builds_begins_no_other_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    let asked = |kind: &str| daemon::Holds::records(&shared, kind).expect("its records");
    kelp_says(&shared, &store, "Counts the Kelp");
    let (teams, read) = (TEAMS_MADE.get(), MODEL_READ.get());
    asked(team::KIND);
    shared.said.messages_moved();
    let cells = asked(cell::KIND);
    shared.said.woven_moved(false);
    asked(network::KIND);
    assert_eq!(
        (TEAMS_MADE.get() - teams, MODEL_READ.get() - read),
        (1, 1),
        "one making of the teams and one reading of the sessions for the three"
    );
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp"),
        "made of what the node held once it told of it"
    );
}

// The same council: a reading found the same as the last making's by
// comparing every session was not kept as the very one, so the next
// kind built at that telling compared every session again.
#[tokio::test]
async fn a_reading_found_the_same_is_kept_as_the_very_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, models) = skiff_asked_of_both(dir.path());
    // The sessions told of, each as it was: a judgement that found
    // one changed and changed back.
    shared.said.sessions_moved();
    let read = MODEL_READ.get();
    let (_, _, made) = cells_and_networks(&shared, models);
    assert_eq!(
        (MODEL_READ.get() - read, made),
        (1, 0),
        "read once more, and no model made of the same"
    );
    assert!(
        the_reading_kept_is_the_one_shared(&shared),
        "kept as the very reading, which the next kind built knows by sight"
    );
}

/// Whether the reading the last making is kept by is the very one
/// the kinds built now share, so one of them built next knows it
/// without comparing a session.
fn the_reading_kept_is_the_one_shared(shared: &Shared<Memory>) -> bool {
    let telling = shared.telling();
    let last = shared.made_once.last.lock().expect("unpoisoned");
    let kept = last.as_ref().map(|made| &made.of.from);
    kept.zip(telling.model.get())
        .is_some_and(|(kept, shared)| Arc::ptr_eq(kept, shared))
}
