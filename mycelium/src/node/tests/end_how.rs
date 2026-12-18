//! How the hold a session ended in ended, said with its end: as
//! asked, by its program's exit and the code it left, by a signal,
//! or before its program started. The node says it of the hold it
//! knows the session last stood in, and says which way it knew it;
//! of a hold it only reads the session's id in the command of, where
//! it knows none; and of nothing where no outcome it keeps is the
//! session's. What it once said of an end it never says otherwise.

use super::every_end::{began, ends, looks};
use super::every_end_known::{laid, minted, said_in, seen, worker_machine};
use super::told_lost::{ended_here, started};
use super::*;

// Who asked an end that was asked, said with it.
mod asked_by;
// Read of another machine, through the node asked.
mod asked_there;
// A lane elsewhere its machine couldn't say of yet, asked once more.
mod asked_twice;
// A lane elsewhere that ended well, which is told to nobody.
mod ended_well;
// And how the session itself said it ended, carried in its record.
mod said_itself;
// A starter's end, which asks the lane's session for its own words.
mod words_first;
// And of a lane parked, or in a turn as its wait runs out.
mod words_parked;

/// What the end skiff tells of `session` says of how its hold ended:
/// how, the code, the signal, and what the node knew its hold by.
fn how(skiff: &Shared<Memory>, session: &str) -> [Value; 4] {
    let kept = ends(skiff);
    let one = kept.get(session).cloned().unwrap_or_default();
    ["how", "code", "signal", "how_from"].map(|word| one[word].clone())
}

// On 11 December 2026 an end said that a session ended and when, and
// nothing of how: one whose program fell over read as one a person
// closed, and whoever showed it had to guess. The holder keeps how
// each hold ended for a week, and the node knows which hold it last
// saw each session running in.
#[tokio::test]
async fn an_end_says_how_the_hold_its_session_ran_in_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let ran = [
        ("0f11", "5e5f0011", json!({"code": 0, "asked": true})),
        ("0f12", "5e5f0012", json!({"code": 3})),
        ("0f13", "5e5f0013", json!({"signal": 9})),
        ("0f14", "5e5f0014", json!({})),
    ];
    for (id, hold, _) in &ran {
        let (holder, program) = holds_for_real(&held, hold);
        let_go.0.extend([holder, program]);
        let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": held.join(format!("{hold}.wake"))});
        store.start_here(id, says, true);
    }
    let skiff = started(dir.path(), &store);
    assert!(ends(&skiff).is_empty(), "none ended while it runs");
    for (id, hold, outcome) in &ran {
        fs::remove_file(held.join(format!("{hold}.json"))).expect("its record goes");
        ended_here(dir.path(), hold, 0, outcome);
        store.remove_own_presence(id).expect("its presence goes");
    }
    looks(&skiff);
    let none = Value::Null;
    let said = [
        ("0f11", [json!("asked"), none.clone(), none.clone()]),
        ("0f12", [json!("exited"), json!(3), none.clone()]),
        ("0f13", [json!("killed"), none.clone(), json!(9)]),
        ("0f14", [json!("unstarted"), none.clone(), none.clone()]),
    ];
    for (id, [how_said, code, signal]) in &said {
        assert_eq!(
            how(&skiff, id),
            [
                how_said.clone(),
                code.clone(),
                signal.clone(),
                json!("seen")
            ],
            "{id}: how its hold ended, the hold being the one it was last seen in"
        );
    }
    drop(skiff);

    // The command of each of those holds names no session, so a node
    // started again knows how each ended by its file alone.
    let again = started(dir.path(), &store);
    looks(&again);
    for (id, [how_said, code, signal]) in &said {
        assert_eq!(
            how(&again, id),
            [
                how_said.clone(),
                code.clone(),
                signal.clone(),
                json!("seen")
            ],
            "{id}: and a node started again says the same, by what was kept"
        );
    }
}

/// Keeps in `dir` how the hold `held`, begun `began` and started to
/// take up `session`, ended: its program left `code`.
fn resumed_here(dir: &Path, held: &str, (session, began): (&str, &str), code: i32) {
    let ended = json!({"code": code, "since": began,
                       "command": ["pi", "--session", session]});
    ended_here(dir, held, 0, &ended);
}

// An end noted by a node from before this, or by one that knew no
// hold of its session, is given its how once: by the newest hold
// begun before the end was noted whose command takes the session
// up, which it says is how it knew. Its times stand as they were,
// and nothing kept later says otherwise of it.
#[tokio::test]
async fn an_end_noted_with_no_how_is_given_one_once_and_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (early, late) = (minted(jiff::SignedDuration::from_hours(72), 31), seen(1));
    laid(
        dir.path(),
        &[
            json!({"began": seen(9)}),
            json!({"session": early, "since": late, "at": late, "why": "ended"}),
        ],
    );
    resumed_here(dir.path(), "5e5f0031", (&early, &seen(3)), 1);
    // Taken up by its log's path, as one started from its file is.
    let log = format!("/logs/2026-12-08T10-00-00-000Z_{early}.jsonl");
    resumed_here(dir.path(), "5e5f0032", (&log, &seen(2)), 2);
    // Begun after the end was noted: no end of what had ended.
    let after = jiff::Timestamp::now().to_string();
    resumed_here(dir.path(), "5e5f0033", (&early, &after), 9);
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    let told = ends(&skiff);
    assert_eq!(
        how(&skiff, &early),
        [json!("exited"), json!(2), Value::Null, json!("command")],
        "the newest hold begun before it that takes it up: {told:?}"
    );
    assert_eq!(
        (&told[&early]["since"], &told[&early]["at"]),
        (&json!(late), &json!(late)),
        "its times as they were noted: {told:?}"
    );

    // A hold kept later, begun before the end and newer than the one
    // taken, changes nothing of what was said.
    resumed_here(dir.path(), "5e5f0034", (&early, &seen(2)), 7);
    looks(&skiff);
    assert_eq!(
        how(&skiff, &early),
        [json!("exited"), json!(2), Value::Null, json!("command")],
        "what was said of it once stands"
    );
}

// How long a hold's outcome is kept is how long a how is looked for:
// an end noted longer ago than that is asked of no more, whatever
// hold is kept that names its session.
#[tokio::test]
async fn no_how_is_looked_for_of_an_end_older_than_an_outcome_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let old = jiff::SignedDuration::from_hours(24 * 20);
    let (week, month) = (minted(old, 41), minted(old, 42));
    let line = |session: &str, days: i64| json!({"session": session, "since": seen(days), "at": seen(days), "why": "ended"});
    laid(
        dir.path(),
        &[json!({"began": seen(29)}), line(&week, 6), line(&month, 8)],
    );
    resumed_here(dir.path(), "5e5f0041", (&week, &seen(10)), 4);
    resumed_here(dir.path(), "5e5f0042", (&month, &seen(10)), 4);
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    assert_eq!(
        how(&skiff, &week),
        [json!("exited"), json!(4), Value::Null, json!("command")],
        "one noted within the week is given its how"
    );
    assert_eq!(
        how(&skiff, &month),
        [Value::Null, Value::Null, Value::Null, Value::Null],
        "and one noted before it is told with none, as it was"
    );
    assert_eq!(
        ends(&skiff)[&month]["why"],
        "ended",
        "though it is told still"
    );
}

// On an agents' machine every presence is some program's word and a command
// is whatever a lane typed, so the hold a session ended in is its place and
// no other: a hold whose command names the session, ended after its
// place's, says nothing of how the session ended.
#[tokio::test]
async fn on_a_machine_an_end_says_how_its_sessions_hold_ended_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let session = minted(jiff::SignedDuration::from_secs(5), 51);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let skiff = worker_machine(dir.path(), &store);
    let said = (session.as_str(), &json!({}));
    said_in((&store, &held), ("5e5f0051", &["pi"]), said, &mut let_go);
    looks(&skiff);
    assert!(ends(&skiff).is_empty(), "it runs");
    fs::remove_file(held.join("5e5f0051.json")).expect("its record goes");
    ended_here(dir.path(), "5e5f0051", 0, &json!({"code": 3}));
    store
        .remove_own_presence(&session)
        .expect("its presence goes");
    resumed_here(dir.path(), "5e5f0052", (&session, &seen(1)), 9);
    looks(&skiff);
    assert_eq!(
        how(&skiff, &session),
        [json!("exited"), json!(3), Value::Null, json!("seat")],
        "how its own seat's hold ended: {:?}",
        ends(&skiff)
    );
}
