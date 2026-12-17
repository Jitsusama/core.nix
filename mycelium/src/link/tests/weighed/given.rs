//! A lane a worker machine sprouts on the worker machine beside it,
//! of a quest that machine's node says it gives on its own word:
//! what skiff's end answers tern, which says `gives` in the start's
//! `asked`, of a quest the machine that made skiff said nothing of
//! to it.
//!
//! Until this the lane started at a quest skiff held no record of,
//! so its session could load none of it. Kestrel says nothing in any
//! case here: skiff keeps it as the machine that made it, and no
//! word of it for tern. The cases hold skiff's end to this: where
//! it holds nothing of the quest it keeps a mark of its own that the
//! quest came on tern's word, and no mark of a handover taken,
//! before its node is handed the start; it holds so many quests so
//! and no more, in the counts a carried session's quests are held
//! to; a quest it holds any of but on tern's word, or took back from
//! tern, starts no lane, and tern is told the same words whatever
//! skiff keeps; and a quest skiff shares in its own right, or a lane
//! that says no quest given, starts as it did, with no mark made.

use super::on_its_word::{asked_by_tern, holds_on_word, word_of};
use super::*;

/// Kestrel said nothing of tern to skiff, and skiff holds nothing of
/// [`CARRIED`].
const UNHELD: SessionOwn<'static> = SessionOwn::UNSAID;

/// The lane a session on tern sprouts on skiff, asked started under
/// `ask`, as tern's node sends it: asked by a cell, and saying the
/// quest tern gives skiff on its own word where `gives` names one.
fn lane(ask: u64, gives: Option<&str>) -> Value {
    let start = Frame::Start {
        ask,
        start: Box::new(makers::a_sprout()),
        within: None,
    };
    let mut said = serde_json::to_value(start).expect("a start is said");
    let mut asked = json!({"by": {"cell": "ORCH01"}, "at": 1, "words": "0a".repeat(32),
                           "asker": "01a1"});
    if let Some(quest) = gives {
        asked["gives"] = json!(quest);
    }
    said["Start"]["start"]["asked"] = asked;
    said
}

/// Whether `reply` says skiff's node started the lane.
fn began(reply: &Reply) -> bool {
    matches!(reply, Ok(Response::Started(started)) if started.held == "arrived")
}

/// Whether skiff's node was handed one start, relayed from tern,
/// proven, as no maker's and as no carry of the person's.
fn handed_once(handed: &[crate::wire::Request]) -> bool {
    let as_agents = |one: &crate::wire::Request| {
        matches!(
            one,
            crate::wire::Request::Relayed { from, start, proven: true, made: false }
                if from == "tern" && !start.carries
        )
    };
    handed.len() == 1 && handed.iter().all(as_agents)
}

/// Lays skiff's own mark that it holds [`CARRIED`] on tern's word.
fn held_on_terns_word(skiff: &Places) {
    let mark = word_of(skiff, "tern", CARRIED);
    std::fs::create_dir_all(mark.parent().expect("the pair's folder")).expect("made");
    std::fs::write(mark, "").expect("its mark");
}

// A quest held on tern's word already is let on it again, whatever
// the counts have come to since: its mark stands and no second place
// is drawn.
#[tokio::test]
async fn a_lane_given_of_a_quest_held_on_that_machines_word_starts_and_is_counted_once() {
    let laid = |skiff: &Places| {
        holds_on_word(skiff, "tern", 32);
        holds_on_word(skiff, "wren", 32);
        held_on_terns_word(skiff);
    };
    let asked = vec![lane(1, Some(CARRIED)), lane(2, Some(CARRIED))];
    let (answers, handed, (_dir, skiff)) = asked_by_tern(UNHELD, laid, asked).await;
    assert!(
        answers.len() == 2 && answers.iter().all(began),
        "each is started: {answers:?}"
    );
    assert_eq!(handed.len(), 2, "and handed on: {handed:?}");
    assert!(
        word_of(&skiff, "tern", CARRIED).is_file(),
        "its mark stands"
    );
    let held = std::fs::read_dir(skiff.state.join("siblings/tern")).expect("tern's folder");
    assert_eq!(held.count(), 33, "and no second place is drawn for it");
}

// A quest skiff shares in its own right, as one the machine that
// made it gave it, starts the lane as it did before a lane said any
// quest given: a session here loads it already, so nothing is taken
// on tern's word and no place among those counts is drawn.
#[tokio::test]
async fn a_lane_given_of_a_quest_a_machine_shares_in_its_own_right_starts_with_no_mark_made() {
    let shares = SessionOwn {
        own: Own::Shares,
        ..UNHELD
    };
    let asked = vec![lane(1, Some(CARRIED))];
    let (answers, handed, (_dir, skiff)) = asked_by_tern(shares, |_| {}, asked).await;
    assert!(
        answers.len() == 1 && answers.iter().all(began),
        "skiff's node starts it: {answers:?}"
    );
    assert!(handed_once(&handed), "handed on once: {handed:?}");
    assert!(
        !word_of(&skiff, "tern", CARRIED).exists(),
        "and skiff keeps no mark that it holds the quest on tern's word"
    );
}

// A lane that says no quest given, or says one that is no quest's
// id, starts as every start of a proven worker machine beside does,
// whatever skiff holds on tern's word: nothing is weighed of it.
#[tokio::test]
async fn a_lane_that_says_no_quest_given_starts_as_before_and_marks_nothing() {
    for gives in [None, Some("../QEST-20261124-SKIFF1"), Some("")] {
        let laid = |skiff: &Places| holds_on_word(skiff, "tern", 32);
        let asked = vec![lane(1, gives)];
        let (answers, handed, (_dir, skiff)) = asked_by_tern(UNHELD, laid, asked).await;
        assert!(
            answers.len() == 1 && answers.iter().all(began),
            "skiff's node starts it, saying {gives:?}: {answers:?}"
        );
        assert!(
            handed_once(&handed),
            "handed on once, saying {gives:?}: {handed:?}"
        );
        let held = std::fs::read_dir(skiff.state.join("siblings/tern")).expect("tern's folder");
        assert_eq!(held.count(), 32, "and nothing more is held on tern's word");
    }
}
