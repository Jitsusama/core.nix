//! A starter's end of a lane that is parked, of one whose hypha has
//! ended, and of one in a turn as its wait runs out. The lanes a
//! starter ends most have sat idle long, and a session idle long
//! is parked: asked nothing, it left no word. A question wakes a
//! parked session, so it is asked as one that runs is. One whose
//! hypha has ended was asked as that ended and is not asked twice,
//! and one in a turn as its wait runs out has that turn waited on,
//! since a hold ended in a turn has paid for the turn and lost the
//! line.

use super::*;

/// The lane's session, by its id.
const LANE: &str = "0f51";

/// What the lane's session says of itself in the hold `e0d4` of
/// `held`, its last turn an hour gone, with each key of `more` laid
/// over it.
fn says(held: &Path, more: &Value) -> Value {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
    let mut said = json!({"session": LANE, "addresses": ["LANE01"], "groups": [],
                          "busy": false, "state": "listening", "at": at.to_string(),
                          "usage": {"turns": {"last": {"at": at.to_string()}}},
                          "owner": {"pid": std::process::id()},
                          "wake": held.join("e0d4.wake")});
    for (key, value) in more.as_object().into_iter().flatten() {
        said[key] = value.clone();
    }
    said
}

/// Skiff's node over `dir`, holding as `e0d4` a start wren relayed
/// for HARBOR, with the lane's session in it saying `more` of
/// itself, its program living where `lives`; and what to let go
/// once the case is over.
fn holding(dir: &Path, store: &Memory, more: &Value, lives: bool) -> (Shared<Memory>, LetGo) {
    let at = jiff::Timestamp::now().as_millisecond();
    let started = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "HARBOR",
                         "machine": "skiff", "held": "e0d4", "relayed_from": "wren"});
    fs::write(dir.join("starts.jsonl"), format!("{started}\n")).expect("a book");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.client = Some(1);
    skiff.held = dir.join("held");
    let (holder, program) = holds_for_real(&skiff.held, "e0d4");
    store.start_here(LANE, says(&skiff.held, more), lives);
    skiff.read_sessions();
    (skiff, LetGo(vec![holder, program]))
}

/// How many questions `store` holds that ask a session for its own
/// words.
fn asked(store: &Memory) -> usize {
    let ids = store.message_ids(0);
    let said = ids.iter().filter_map(|id| store.message(id));
    said.filter_map(|body| mesh::message(&body))
        .filter(|one| one.text.contains("\nnecromass: {\"learnt\""))
        .count()
}

// A lane parked in its hold read as no session running in it, so
// its starter's end asked it nothing and its words were lost.
#[tokio::test]
async fn a_lane_parked_in_its_hold_is_asked_for_its_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let parked = json!({"state": "parked"});
    let (skiff, _let_go) = holding(dir.path(), &store, &parked, false);

    let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    assert_eq!(asked(&store), 1, "the question that wakes it is said");
    assert!(!skiff.held.join("e0d4.json").exists(), "and the hold ended");
}

// No message wakes a session that parked paused, so a question to
// it buys no word and its wait would be for nothing.
#[tokio::test]
async fn a_lane_that_parked_paused_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let paused = json!({"state": "parked", "paused": true});
    let (skiff, _let_go) = holding(dir.path(), &store, &paused, false);

    let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    assert_eq!(asked(&store), 0, "nothing would wake it to answer");
    assert!(!skiff.held.join("e0d4.json").exists(), "and the hold ended");
}

// A session whose hypha has ended was asked for its own words as
// that ended: asked again by the node it pays a turn for words it
// gave.
#[tokio::test]
async fn a_lane_whose_hypha_has_ended_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let ended_hypha = json!({"questInfo": {"status": "concluded"}});
    let (skiff, _let_go) = holding(dir.path(), &store, &ended_hypha, true);

    let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    assert_eq!(asked(&store), 0, "it was asked as its hypha ended");
    assert!(!skiff.held.join("e0d4.json").exists(), "and the hold ended");
}

// A session woken by the question starts its program and reads all
// it missed first, so its turn may be under way as the wait runs
// out: ended then, it has paid for the turn and left no line.
#[tokio::test]
async fn a_lane_in_a_turn_as_its_wait_runs_out_has_that_turn_waited_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let busy = json!({"busy": true, "state": "busy"});
    let (skiff, _let_go) = holding(dir.path(), &store, &busy, true);
    // Whether the end is over, so nothing waits on a line never said.
    let over = std::cell::Cell::new(false);
    let ends = async {
        let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;
        over.set(true);
        ended
    };
    let answers = async {
        let waited_on = || !crate::lines::said_holding("is in a turn").is_empty();
        while !waited_on() && !over.get() {
            tokio::task::yield_now().await;
        }
        let later = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(1);
        let idle = json!({"at": later.to_string(),
                          "usage": {"turns": {"last": {"at": later.to_string()}}}});
        store.start_here(LANE, says(&skiff.held, &idle), true);
        skiff.read_sessions();
    };

    let (ended, ()) = tokio::join!(ends, answers);

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    let left = crate::lines::said_holding("ended a turn after it was asked for its own words");
    assert_eq!(left.len(), 1, "its turn's end was read: {left:?}");
    let unanswered = crate::lines::said_holding("ended no turn within");
    assert_eq!(unanswered, [""; 0], "and no wait ran out");
}
