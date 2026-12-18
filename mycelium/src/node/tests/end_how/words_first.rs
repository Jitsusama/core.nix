//! A starter's end, which asks the lane's session for its own words
//! first. A hold ended for the cell that started it is signalled,
//! so the session in it writes nothing more: what it learnt and what
//! it left undone went unsaid, and a lane of hundreds of turns left
//! nothing a later cell reads. So the node holding the lane says the
//! ask a session ending with its hypha is said, as one question to
//! the session that runs in the hold, and ends the hold once that
//! session has ended a turn since, or its wait is over.

use super::*;

/// The lane's session, by its id.
const LANE: &str = "0f51";

/// What the lane's session says of itself, idle since `at`, in the
/// hold `e0d4` of `held`.
fn says(held: &Path, at: jiff::Timestamp) -> Value {
    json!({"session": LANE, "addresses": ["LANE01"], "groups": [],
           "busy": false, "state": "listening", "at": at.to_string(),
           "usage": {"turns": {"last": {"at": at.to_string()}}},
           "owner": {"pid": std::process::id()},
           "wake": held.join("e0d4.wake")})
}

/// Skiff's node over `dir`, holding as `e0d4` a start wren relayed
/// for HARBOR, with the lane's session standing in it where `stands`
/// and idle for an hour; and what to let go once the case is over.
fn holding(dir: &Path, store: &Memory, stands: bool) -> (Shared<Memory>, LetGo) {
    let at = jiff::Timestamp::now().as_millisecond();
    let started = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "HARBOR",
                         "machine": "skiff", "held": "e0d4", "relayed_from": "wren"});
    fs::write(dir.join("starts.jsonl"), format!("{started}\n")).expect("a book");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.client = Some(1);
    skiff.held = dir.join("held");
    let (holder, program) = holds_for_real(&skiff.held, "e0d4");
    if stands {
        let since = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
        store.start_here(LANE, says(&skiff.held, since), true);
    }
    skiff.read_sessions();
    (skiff, LetGo(vec![holder, program]))
}

/// Each question `store` holds that asks a session for its own words.
fn asked(store: &Memory) -> Vec<Message> {
    store
        .message_ids(0)
        .iter()
        .filter_map(|id| store.message(id))
        .filter_map(|body| mesh::message(&body))
        .filter(|one| {
            one.text
                .contains("\nnecromass: {\"learnt\": [...], \"undone\": [...]}\n")
        })
        .collect()
}

// Lanes of hundreds of turns, their hyphae still open, were ended
// by the cells that started them and left no word: a starter's end
// asked the lane nothing.
#[tokio::test]
async fn a_starters_end_asks_the_lanes_session_for_its_own_words_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, _let_go) = holding(dir.path(), &store, true);

    let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    let questions = asked(&store);
    assert_eq!(questions.len(), 1, "one question: {questions:?}");
    let question = &questions[0];
    assert_eq!(question.intent, Some(Intent::Question), "it starts a turn");
    let to: Vec<&str> = question.groups.iter().map(Group::as_str).collect();
    assert_eq!(to, ["peer.lane01"], "to the session in the hold alone");
    // Whatever reads a session's log for who asked its end reads this
    // opening at a line's start, as the harness's own ask opens.
    let opening = "\nThis session is being ended (HARBOR, which started it, through skiff's node). \
                   Before it ends, leave your necromass for the next cell on this hypha: ";
    assert!(question.text.contains(opening), "{}", question.text);
    let unanswered = crate::lines::said_holding("ended no turn within");
    assert_eq!(unanswered.len(), 1, "its wait ran out: {unanswered:?}");
    assert!(!skiff.held.join("e0d4.json").exists(), "and the hold ended");
}

// The wait is on the session, not on the clock: a turn it ended
// after it was asked is its answer, and the hold ends then.
#[tokio::test]
async fn a_lane_that_ended_a_turn_since_it_was_asked_is_ended_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, _let_go) = holding(dir.path(), &store, true);
    // Whether the end is over, so nothing waits on a question never asked.
    let over = std::cell::Cell::new(false);
    let ends = async {
        let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;
        over.set(true);
        ended
    };
    let answers = async {
        while asked(&store).is_empty() && !over.get() {
            tokio::task::yield_now().await;
        }
        let later = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(1);
        store.start_here(LANE, says(&skiff.held, later), true);
        skiff.read_sessions();
    };

    let (ended, ()) = tokio::join!(ends, answers);

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    let left = crate::lines::said_holding("ended a turn after it was asked for its own words");
    assert_eq!(left.len(), 1, "its turn's end was read: {left:?}");
    let unanswered = crate::lines::said_holding("ended no turn within");
    assert_eq!(unanswered, [""; 0], "and no wait ran out");
}

/// Has the hold `e0d4` in `held` say it began `seconds` ago.
fn began_ago(held: &Path, seconds: i64) {
    let record = held.join("e0d4.json");
    let kept = fs::read_to_string(&record).expect("its record reads");
    let mut kept: Value = serde_json::from_str(&kept).expect("its record is JSON");
    let since = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(seconds);
    kept["since"] = json!(since.to_string());
    fs::write(record, kept.to_string()).expect("its record is written");
}

// A start put right is ended at once: a lane a minute old that
// landed nothing has nothing to say, and asking it costs a turn.
#[tokio::test]
async fn a_lane_begun_a_minute_ago_that_landed_nothing_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, _let_go) = holding(dir.path(), &store, true);
    began_ago(&skiff.held, 60);

    let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    assert_eq!(asked(&store).len(), 0, "nothing is asked of it");
    assert!(!skiff.held.join("e0d4.json").exists(), "and the hold ended");
}

// A hold whose program parked before any session ran holds nobody
// to ask, and ends for its starter as it did.
#[tokio::test]
async fn a_hold_no_session_runs_in_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (skiff, _let_go) = holding(dir.path(), &store, false);

    let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    assert_eq!(asked(&store).len(), 0, "nobody is there to ask");
    assert!(!skiff.held.join("e0d4.json").exists(), "and the hold ended");
}
