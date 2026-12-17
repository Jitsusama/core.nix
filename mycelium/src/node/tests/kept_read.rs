//! What a making reads again of what the node holds: only what
//! moved. A model of the cells and the networks is made of what the
//! networks read of every session, and a session's word changes what
//! they read of that session alone. The teams are named by the
//! quests the node serves, which no session's word changes. So a
//! making for one session's word reads that session anew, and
//! neither the others nor the quests.

use super::shared_once::{kelp_says, made_anew};
use super::*;

// A session's title is read by the networks, so a model is made as
// it moves: of that session as it says now, and of every other as
// the last model read it.
#[tokio::test]
async fn a_model_made_for_one_sessions_word_reads_that_session_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    kelp_says(&shared, &store, "Counts the Kelp");
    let models = MODELS_MADE.get();
    cells_and_networks(&shared, models);
    let read = LEANS_MADE.get();
    kelp_says(&shared, &store, "Counts the Kelp Again");
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(
        (made, LEANS_MADE.get() - read),
        (2, 1),
        "a model is made, of KELP01 read anew and of no other"
    );
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp Again"),
        "its cell says what it says now"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&shared),
        "and every record is the one a making of them all gives"
    );
}

// A model made though no session moved, as when a tree's network
// forms, reads no session anew.
#[tokio::test]
async fn a_model_made_though_no_session_moved_reads_no_session_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, models) = skiff_asked_of_both(dir.path());
    let read = LEANS_MADE.get();
    let holding = BTreeMap::from([("tree.github:harbour/oars:jsama/tides".to_owned(), 2)]);
    let now = jiff::Timestamp::now().as_millisecond();
    assert!(shared.formed.saw(&holding, now), "a tree's network forms");
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(
        (made, LEANS_MADE.get() - read),
        (1, 0),
        "a model is made, of every session as it was read"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&shared),
        "and every record is the one a making of them all gives"
    );
}

// A model holds a cell for each session, made of what the networks
// read of it, and a session's word changes what they read of that
// session alone. So a model made for one session's word makes that
// session's cell, and holds every other as it was last made.
#[tokio::test]
async fn a_model_made_for_one_sessions_word_makes_that_sessions_cell_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    kelp_says(&shared, &store, "Counts the Kelp");
    let models = MODELS_MADE.get();
    cells_and_networks(&shared, models);
    let read = crate::networks::OfSession::read_here();
    kelp_says(&shared, &store, "Counts the Kelp Again");
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(
        (made, crate::networks::OfSession::read_here() - read),
        (2, 1),
        "a model is made, of KELP01's cell made anew and of no other's"
    );
    assert_eq!(
        cells["cell:KELP01"].value()["title"],
        json!("Counts the Kelp Again"),
        "its cell says what it says now"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&shared),
        "and every record is the one a making of them all gives"
    );
}

// A model made though no session moved, as when a tree's network
// forms, makes no session's cell anew.
#[tokio::test]
async fn a_model_made_though_no_session_moved_makes_no_sessions_cell_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _store, models) = skiff_asked_of_both(dir.path());
    let read = crate::networks::OfSession::read_here();
    let holding = BTreeMap::from([("tree.github:harbour/oars:jsama/tides".to_owned(), 2)]);
    let now = jiff::Timestamp::now().as_millisecond();
    assert!(shared.formed.saw(&holding, now), "a tree's network forms");
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(
        (made, crate::networks::OfSession::read_here() - read),
        (1, 0),
        "a model is made, of every session's cell as it was made"
    );
    assert_eq!(
        (cells, networks),
        made_anew(&shared),
        "and every record is the one a making of them all gives"
    );
}

/// HARBOR's quest and QUAY01's, the second titled `title`.
fn quests_titled(title: &str) -> Value {
    json!({"quests": [{"id": "QEST-20261115-HARBOR", "address": "HARBOR",
            "orchestrator": null, "status": "active", "sessions": ["s-harbour"]},
           {"id": "QEST-20261115-QUAY01", "address": "QUAY01",
            "orchestrator": null, "status": "active", "title": title,
            "sessions": []}]})
}

// A team is titled by its orchestrator's quest. A session's word
// makes the teams again and moves no quest, so they are named by
// the quests as they were last read; a quests' file served anew is
// read once, and the teams say what it says.
#[tokio::test]
async fn the_teams_made_for_a_sessions_word_copy_no_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let led = json!({"orchestratedBy": "QUAY01"});
    let quests = quests_titled("Counts the Oars");
    let shared = easing_skiff_with(&socket, &["remote"], &led, &quests).await;
    let teams = || daemon::Holds::records(&shared, team::KIND).expect("its records");
    let titled = |title: &str| {
        teams()
            .values()
            .any(|team| team.value()["title"] == json!(title))
    };
    assert!(
        titled("Counts the Oars"),
        "titled by its quest: {:?}",
        teams()
    );
    let (made, read) = (TEAMS_MADE.get(), QUESTS_READ.get());
    let since = || (TEAMS_MADE.get() - made, QUESTS_READ.get() - read);
    let works = json!({"orchestratedBy": "QUAY01", "busy": true, "state": "working"});
    shared
        .store
        .start_here("s-harbour", harbour_with(&works), true);
    shared.read_sessions();
    assert!(titled("Counts the Oars"), "titled as it was: {:?}", teams());
    assert_eq!(
        since(),
        (1, 0),
        "made again of its session as it stands, by the quests as read"
    );
    let mut told = shared.served.told("quest").expect("it serves quests");
    told.borrow_and_update();
    serve_quests(&socket, &quests_titled("Mends the Oars"));
    tokio::time::timeout(PATIENCE, told.changed())
        .await
        .expect("its quests are read again in time")
        .expect("its quests are served");
    assert!(titled("Mends the Oars"), "titled anew: {:?}", teams());
    assert_eq!(since(), (2, 1), "by the quests read once more");
}
