//! What a making reads again of what the node holds: only what
//! moved. A model of the cells and the networks is made of what the
//! networks read of every session, and a session's word changes what
//! they read of that session alone. The teams are named by the
//! quests the node serves, which no session's word changes. So a
//! making for one session's word reads that session anew, and
//! neither the others nor the quests.

use super::shared_once::{kelp_says, kelp_says_at, made_anew};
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

/// Whether `one` is the very record `other` is: the same bytes held
/// once, which bytes that only read the same are not.
fn the_very(one: &daemon::Record, other: &daemon::Record) -> bool {
    std::ptr::eq(one.as_str(), other.as_str())
}

/// The keys of `now` under which it holds the very record `before`
/// does.
fn kept_of<'a>(
    now: &'a BTreeMap<String, daemon::Record>,
    before: &BTreeMap<String, daemon::Record>,
) -> Vec<&'a str> {
    let kept = |key: &&String| {
        let was = before.get(*key);
        was.is_some_and(|was| the_very(was, &now[*key]))
    };
    now.keys().filter(kept).map(String::as_str).collect()
}

// A cell's record is the cell written as JSON, and a model made for
// one session's word makes most cells what the last model made
// them. So it writes the cell of the session that moved, and every
// other record is the very one the last making wrote, which a build
// after it keeps with none of its bytes compared.
#[tokio::test]
async fn a_model_made_for_one_sessions_word_writes_that_sessions_cell_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, store, _) = skiff_asked_of_both(dir.path());
    kelp_says(&shared, &store, "Counts the Kelp");
    let models = MODELS_MADE.get();
    let (before, _, _) = cells_and_networks(&shared, models);
    kelp_says(&shared, &store, "Counts the Kelp Again");
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 2, "a model is made for its word");
    assert_eq!(
        kept_of(&cells, &before),
        ["cell:REEF01", "cell:TERN01"],
        "every cell but KELP01's is the very record the last making wrote"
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

/// What skiff's node over `dir` gives of its networks once KELP01
/// has said one word at the first of `at` and another at the
/// second, a model made for each: the keys of the records that are
/// not the very ones the making between the two wrote, then of
/// those that hold KELP01. Every record is held to what a making of
/// them all gives.
fn written_for_two_words(dir: &Path, at: [jiff::Timestamp; 2]) -> [Vec<String>; 2] {
    let (shared, store, _) = skiff_asked_of_both(dir);
    kelp_says_at(&shared, &store, "Counts the Kelp", at[0]);
    let models = MODELS_MADE.get();
    let (_, before, _) = cells_and_networks(&shared, models);
    kelp_says_at(&shared, &store, "Counts the Kelp Again", at[1]);
    let (cells, networks, made) = cells_and_networks(&shared, models);
    assert_eq!(made, 2, "a model is made for its word");
    let kept = kept_of(&networks, &before);
    let holds_kelp = |key: &&str| {
        let cells = networks[*key].value()["cells"].take();
        let cells = cells.as_array();
        cells.is_some_and(|cells| cells.contains(&json!("KELP01")))
    };
    let names = || networks.keys().map(String::as_str);
    let written = names().filter(|key| !kept.contains(key));
    let written: Vec<String> = written.map(str::to_owned).collect();
    let its: Vec<String> = names().filter(holds_kelp).map(str::to_owned).collect();
    assert!(!kept.is_empty(), "some network holds no KELP01: {its:?}");
    assert_eq!(
        (cells, networks),
        made_anew(&shared),
        "and every record is the one a making of them all gives"
    );
    [written, its]
}

// A network's record is written as a cell's is, of a network the
// model makes whole each time. One session's word changes the
// networks that session is in, and when each was heard: here only
// when, since no network reads a session's title, so the two words
// are said at times a second apart, and not as the clock stood at
// each, which a fast build read the same twice.
#[tokio::test]
async fn a_model_made_for_one_sessions_word_writes_the_networks_it_is_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let again = first + jiff::SignedDuration::from_secs(1);
    let [written, its] = written_for_two_words(dir.path(), [first, again]);
    assert_eq!(
        written, its,
        "those it is in are written, and every other is the very record kept"
    );
}

// A network says when the latest of its cells was heard, to the
// millisecond, and a session's title changes nothing else of one.
// So two words heard at one time leave every network the very
// record kept, the ones that session is in too.
#[tokio::test]
async fn a_word_no_network_reads_heard_when_the_last_was_writes_no_network() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = jiff::Timestamp::now();
    let [written, its] = written_for_two_words(dir.path(), [first, first]);
    assert!(!its.is_empty(), "some network holds KELP01");
    assert!(written.is_empty(), "no network is written: {written:?}");
}

/// HARBOR's quest and QUAY01's, the second titled `title`.
fn quests_titled(title: &str) -> Value {
    json!({"quests": [{"id": "QEST-20261115-HARBOR", "address": "HARBOR",
            "orchestrator": null, "status": "active", "sessions": ["s-harbour"]},
           {"id": "QEST-20261115-QUAY01", "address": "QUAY01",
            "orchestrator": null, "status": "active", "title": title,
            "sessions": []}]})
}

// The quests are kept by address between their changes, for the
// teams made at every session's word. The teams read a quest's
// title and its name in the swarm, so that is all the node keeps of
// each: a quest kept whole and parsed is many times its file.
#[tokio::test]
async fn the_quests_kept_for_the_teams_hold_only_what_the_teams_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let led = json!({"orchestratedBy": "QUAY01"});
    let quests = quests_titled("Counts the Oars");
    let shared = easing_skiff_with(&socket, &["remote"], &led, &quests).await;
    let kept = shared.quests_named();
    assert_eq!(
        kept.iter().collect::<Vec<_>>(),
        [
            (&"HARBOR".to_owned(), &json!({})),
            (&"QUAY01".to_owned(), &json!({"title": "Counts the Oars"})),
        ],
        "each by its address, with its title where it has one, and no more"
    );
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
