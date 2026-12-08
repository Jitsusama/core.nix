//! A judgement of the sessions makes again only those that moved. A
//! session is made from its presence, the hold found of it and what
//! the book of starts names it, and is then compared with the one
//! held. Each judgement did both for every presence, whichever had
//! moved, and a judgement is asked at every write of any session's
//! presence: on a home with five hundred of them that was most of
//! what its node did. One that stands as it was made is neither made
//! nor compared again, and each thing that shapes one makes it again
//! when it moves alone.

use super::said_held::holds;
use super::told_lost::started;
use super::*;

/// When each presence here says it was written.
const AT: &str = "2026-12-08T17:00:00Z";

/// What skiff's session `id` says: addressed `address`, titled
/// `title`, the process `pid`.
fn says(id: &str, address: &str, title: &str, pid: u32) -> Value {
    json!({"session": id, "addresses": [address], "groups": [], "busy": false,
           "state": "listening", "title": title, "at": AT, "owner": {"pid": pid}})
}

/// What skiff's second session says, titled `title`.
fn second(title: &str) -> Value {
    says("s-2", "OAR002", title, 7002)
}

/// Stands three sessions of skiff's in `store`: `s-1` to `s-3`,
/// addressed OAR001 to OAR003, the processes 7001 to 7003.
fn three(store: &Memory) {
    store.start_here("s-1", says("s-1", "OAR001", "Rowing", 7001), true);
    store.start_here("s-2", second("Rowing"), true);
    store.start_here("s-3", says("s-3", "OAR003", "Rowing", 7003), true);
}

/// Skiff's node over `dir`, its sessions in `store` judged once and
/// nothing counted yet.
fn judged(dir: &Path, store: &Memory) -> Shared<Memory> {
    let skiff = started(dir, store);
    judged_tally::taken();
    skiff
}

/// Has `skiff` judge its sessions again: how many it made from their
/// presences, and how many it gave the state to compare.
fn judged_again(skiff: &Shared<Memory>) -> (usize, usize) {
    judged_tally::taken();
    skiff.read_sessions();
    judged_tally::taken()
}

/// The session `id` as `skiff` holds it.
fn held_as(skiff: &Shared<Memory>, id: &str) -> Session {
    let sessions = skiff.lock().state.sessions();
    let found = sessions.into_iter().find(|session| session.id == id);
    found.expect("a session held by that id")
}

// K205V7's sample of a home's node, 8 December 2026: a judgement of
// the sessions was 6.5% of all it did, three quarters of that making
// a session of each of 502 presences, naming it by the book and
// comparing it with the one held, at every write of any of them.
#[tokio::test]
async fn a_judgement_makes_and_compares_only_the_session_whose_presence_moved() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    assert_eq!(judged_again(&skiff), (0, 0), "nothing moved");

    store.start_here("s-2", second("Bailing"), true);
    assert_eq!(judged_again(&skiff), (1, 1), "one of the three moved");
    let title = held_as(&skiff, "s-2").title;
    assert_eq!(title.as_deref(), Some("Bailing"), "and is held as it says");
    assert_eq!(judged_again(&skiff), (0, 0), "and then stands");
}

// Each thing that shapes a session makes it again where it moves
// alone, and no other session with it. First its presence's body: one
// written again as it was is read as a body of its own, so it is made
// and compared, and found the same.
#[tokio::test]
async fn a_presence_written_again_as_it_was_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    let before = held_as(&skiff, "s-2");

    store.start_here("s-2", second("Rowing"), true);
    assert_eq!(judged_again(&skiff), (1, 1), "its body is another");
    assert_eq!(held_as(&skiff, "s-2"), before, "which says the same");
}

// Whether it lives: its process ends and its presence stands as it
// was written.
#[tokio::test]
async fn a_session_whose_process_ended_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    assert_ne!(
        held_as(&skiff, "s-2").state,
        SessionState::Ended,
        "it lives"
    );

    store.ended(7002);
    assert_eq!(judged_again(&skiff), (1, 1), "its process ended");
    assert_eq!(
        held_as(&skiff, "s-2").state,
        SessionState::Ended,
        "so it ended"
    );
}

// The hold found of it: a holder here comes to hold its process.
#[tokio::test]
async fn a_session_newly_held_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);
    assert_eq!(held_as(&skiff, "s-2").held, None, "held by nothing");

    holds(dir.path(), "w2", 7002, &["pi"]);
    assert_eq!(judged_again(&skiff), (1, 1), "a hold is found of it");
    let held = held_as(&skiff, "s-2").held;
    assert_eq!(held.as_deref(), Some("w2"), "so it is held as that");

    holds(dir.path(), "w3", 7003, &["pi"]);
    assert_eq!(judged_again(&skiff), (1, 1), "and then of another alone");
}

// What the book of starts names it: its line comes to name its
// starter, its presence and its hold as they were.
#[tokio::test]
async fn a_session_the_book_newly_names_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    holds(dir.path(), "w2", 7002, &["pi"]);
    let skiff = judged(dir.path(), &store);
    assert_eq!(held_as(&skiff, "s-2").started_by, None, "started by none");

    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001"});
    let asked: starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = skiff.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "w2".to_owned());
    skiff.starts.keep(admitted, Ok(landed), 0);
    assert_eq!(judged_again(&skiff), (1, 1), "the book names its hold");
    let starter = held_as(&skiff, "s-2").started_by;
    assert_eq!(
        starter.as_deref(),
        Some("OAR001"),
        "so it names its starter"
    );
}

// The machine it runs on, and since when that is out of reach. No
// store moves either and leaves the body as it was, since a presence
// says both, so each is moved as a store moves it.
#[tokio::test]
async fn a_session_elsewhere_that_moves_or_falls_out_of_reach_is_made_again_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": AT});
    store.start_elsewhere("0e51", "tern", far.clone());
    let skiff = judged(dir.path(), &store);
    assert_eq!(held_as(&skiff, "0e51").machine, "tern", "it runs on tern");

    store.start_elsewhere("0e51", "wren", far);
    assert_eq!(judged_again(&skiff), (1, 1), "it runs on another");
    assert_eq!(held_as(&skiff, "0e51").machine, "wren", "and is held there");

    let since = jiff::Timestamp::now().as_millisecond() - 60_000;
    store.miss_unreachable("0e51", "wren", since, None);
    assert_eq!(judged_again(&skiff), (1, 1), "no link reaches it");
    let state = held_as(&skiff, "0e51").state;
    assert_eq!(state, SessionState::Unreachable, "so it is out of reach");
}

// Nothing is kept of a presence that is gone: what a judgement keeps
// is what it made of the presences it read, so a home that has seen
// ten thousand sessions holds what it made of those that stand.
#[tokio::test]
async fn a_judgement_keeps_nothing_of_a_presence_that_is_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let far = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                     "state": "idle", "at": AT});
    store.start_elsewhere("0e51", "tern", far);
    let skiff = judged(dir.path(), &store);
    assert_eq!(judged_tally::kept(), 4, "what it made of each is kept");

    store.remove_presence("0e51", "tern").expect("it goes");
    assert_eq!(judged_again(&skiff), (0, 0), "none of the rest moved");
    assert_eq!(judged_tally::kept(), 3, "and nothing is kept of it");
    let sessions = skiff.lock().state.sessions();
    let left: Vec<&str> = sessions.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(left, ["s-1", "s-2", "s-3"], "nor is it held");
}

// Whatever else set the sessions since a judgement kept what it made,
// the next gives the state every session, as each did before any was
// kept, so what it holds is what this judgement read.
#[tokio::test]
async fn a_judgement_after_the_sessions_were_set_by_another_hand_sets_them_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    three(&store);
    let skiff = judged(dir.path(), &store);

    skiff.lock().state.set_sessions(Vec::new());
    assert_eq!(judged_again(&skiff), (0, 3), "none made, each compared");
    assert_eq!(skiff.lock().state.sessions().len(), 3, "and each is held");
    assert_eq!(judged_again(&skiff), (0, 0), "and then they stand");
}
