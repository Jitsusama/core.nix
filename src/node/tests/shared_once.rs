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
