//! The cases of the keep's pains (the crate's `pained.rs`): which
//! of the lines a making says are marked as one, and which sentence
//! each is counted by. A line unmarked is a line on stderr as it
//! was, so each case reads what the daemon's loop would say of the
//! lines a making gave it.

use std::collections::HashMap;
use std::fs;

use serde_json::json;

use super::tests::{
    AT, NOON, answered_unheard, asks, served, started_again, the_most, two_of_three_answered,
};
use super::ungiven::Ungiven;
use super::{BACK_FOR_MS, FILE, Gave, Heard, Kept, Listed};
use crate::pained::{self, Pain};

/// The pains among `lines`, which `kept` just gave: each one's line
/// and which pain it is, as the daemon's loop says them.
fn pains(kept: &mut Kept, lines: Vec<String>) -> Vec<(String, Pain)> {
    let _ = pained::said();
    pained::say(lines, &kept.pained());
    pained::said()
}

/// SKIFF's question kept, its session gone unheard and then heard
/// without it, a millisecond short of the time such an ask stands.
fn back_without() -> Kept {
    let mut kept = Kept::default();
    let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
    let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
    let within = kept.heard(&[], |_| Heard::Without, NOON + 2_000);
    assert_eq!(
        (within.clone(), pains(&mut kept, within)),
        (Vec::new(), Vec::new()),
        "an ask that stands its thirty seconds was said to have left, or as a pain"
    );
    kept
}

/// The line of SKIFF's question leaving for `how`.
fn left(how: &str) -> String {
    format!("agents: SKIFF's question at {AT} left: {how}")
}

/// K205V7's two firsts of 17 December 2026: a question, and an
/// approval, with no answer of the person's, each gone as its
/// session was carried or began again and asked anew minutes on.
#[test]
fn a_row_its_session_came_back_without_is_a_pain() {
    let mut kept = back_without();
    let lines = kept.heard(&[], |_| Heard::Without, NOON + 2_000 + BACK_FOR_MS);
    let line = left("its session came back without it");
    assert_eq!(
        lines,
        std::slice::from_ref(&line),
        "the lines of the ask leaving"
    );
    assert_eq!(
        pains(&mut kept, lines),
        [(line.clone(), Pain::CameBack)],
        "a row with no answer of the person's, gone as its session came back without it, \
         wasn't said as that pain"
    );
    assert_eq!(
        pains(&mut kept, vec![line]),
        [],
        "the line said as a pain once was one again at the next making"
    );
}

#[test]
fn a_row_another_session_began_under_the_address_of_and_never_asked_is_a_pain() {
    let mut kept = Kept::default();
    let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
    let _ = served(&mut kept, &[], Heard::Anew, NOON + 1_000);
    let lines = kept.heard(&[], |_| Heard::Without, NOON + 1_000 + BACK_FOR_MS);
    let line = left("its session came back without it");
    assert_eq!(
        pains(&mut kept, lines),
        [(line, Pain::CameBack)],
        "a row gone as another session began under its address and asked it no more \
         wasn't said as a pain"
    );
}

/// What is kept beside a first, to say only that the person
/// answered a thing, stood on no list of theirs: it leaves in a
/// line of its own with its record, and only the record's is a
/// pain.
#[test]
fn what_was_kept_beside_a_row_leaves_with_it_and_is_no_pain_of_its_own() {
    let (mut answered, ..) = two_of_three_answered();
    let (mut kept, ..) = started_again(&mut answered, "wants-pained-beside");
    let _ = served(&mut kept, &[], Heard::Unheard, NOON + 9_000);
    let _ = kept.heard(&[], |_| Heard::Without, NOON + 10_000);
    let lines = kept.heard(&[], |_| Heard::Without, NOON + 10_000 + BACK_FOR_MS);
    let first = left("its session came back without it");
    assert_eq!(
        (lines.len(), lines.first()),
        (2, Some(&first)),
        "the lines of a record and of what was kept beside it, each leaving"
    );
    assert_eq!(
        pains(&mut kept, lines),
        [(first, Pain::CameBack)],
        "what was kept beside a row was said as a pain of its own, or the row wasn't"
    );
}

/// A session out of reach ran on all the while, and may have
/// settled what it asked another way: nothing here tells that from
/// a question lost, so it is a pain, counted apart.
#[test]
fn a_row_kept_for_reach_its_session_came_back_without_is_a_pain_said_apart() {
    let mut kept = Kept::default();
    let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Unheard, NOON);
    kept.beyond(&["SKIFF".to_owned()]);
    let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1_000);
    let _ = kept.heard(&[], |_| Heard::Without, NOON + 2_000);
    let lines = kept.heard(&[], |_| Heard::Without, NOON + 2_000 + BACK_FOR_MS);
    let line = left("its session came back without it");
    assert_eq!(
        pains(&mut kept, lines),
        [(line, Pain::CameBackInReach)],
        "a row kept for reach, gone as its session came back in reach without it, wasn't \
         said as the pain of that"
    );
}

/// What a session, heard, asks no more fits the person's answer in
/// its window and a taking back alike, and what it puts another in
/// place of is its own to: neither is a pain, and neither is one
/// they answered.
#[test]
fn a_row_its_heard_session_drops_or_replaces_and_one_answered_are_no_pain() {
    let mut dropped = Kept::default();
    let _ = served(
        &mut dropped,
        &[asks("SKIFF", AT, "aa")],
        Heard::Without,
        NOON,
    );
    let no_more = dropped.heard(&[], |_| Heard::Without, NOON + 1);

    let mut replaced = Kept::default();
    let _ = served(
        &mut replaced,
        &[asks("SKIFF", AT, "aa")],
        Heard::Without,
        NOON,
    );
    let next = [asks("SKIFF", "2026-12-15T12:05:00.000Z", "bb")];
    let something_else = replaced.heard(&next, |_| Heard::Without, NOON + 1);

    let asked = [asks("SKIFF", AT, "aa")];
    let mut answered = answered_unheard("aa");
    let _ = served(&mut answered, &asked, Heard::Unheard, NOON + 3);
    let _ = answered.given("SKIFF", &Gave::Took);
    let taken = answered.heard(&[], |_| Heard::Without, NOON + 4);

    assert_eq!(
        [no_more.clone(), something_else.clone(), taken.clone()],
        [
            vec![left("its session asks it no more")],
            vec![left("its session asks something else now")],
            vec![left("answered by the person and taken")],
        ],
        "the line of each leaving"
    );
    assert_eq!(
        [
            pains(&mut dropped, no_more),
            pains(&mut replaced, something_else),
            pains(&mut answered, taken),
        ],
        [vec![], vec![], vec![]],
        "a row its heard session dropped, one it put another in place of, or one the \
         person answered, was said as a pain"
    );
}

/// The node took his answer while the row's session was heard, and
/// that session then went unheard and came back without the row: it
/// leaves by the road of a row no session brought back, and is one
/// he answered all the same.
#[test]
fn a_row_the_person_answered_whose_session_then_came_back_without_it_is_no_pain() {
    let mut kept = Kept::default();
    let _ = served(&mut kept, &[asks("SKIFF", AT, "aa")], Heard::Without, NOON);
    kept.took("SKIFF", &format!("question@{AT}"), None);
    let _ = served(&mut kept, &[], Heard::Unheard, NOON + 1);
    let _ = served(&mut kept, &[], Heard::Without, NOON + 2);
    let lines = kept.heard(&[], |_| Heard::Without, NOON + 2 + BACK_FOR_MS);
    assert_eq!(
        lines,
        [left("answered by the person and taken")],
        "the lines of the ask leaving"
    );
    assert_eq!(
        pains(&mut kept, lines),
        [],
        "a row the person answered, its session back without it, was said as a pain"
    );
}

#[test]
fn a_row_let_go_unanswered_past_the_most_kept_is_a_pain() {
    let mut kept = Kept::default();
    let _ = kept.heard(&the_most(), |_| Heard::Unheard, NOON);
    let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
    let heard = [asks("SKIFF", "2026-12-15T11:00:00.000Z", "aa")];
    let lines = kept.heard(&heard, |_| Heard::Unheard, NOON + 2);
    let line = "agents: let go what S0 asked at 2026-12-15T12:00:00.000Z, unanswered, and off \
        his list from now: the oldest of the asks kept, past the 64 kept at most";
    assert_eq!(lines, [line], "the lines of one past the most kept");
    assert_eq!(
        pains(&mut kept, lines),
        [(line.to_owned(), Pain::Dropped)],
        "a row dropped unanswered past the most kept wasn't said as that pain"
    );
}

/// One the person answered that goes past the most kept is no row
/// dropped unanswered: its answer reached nobody, which is said as
/// its record is made, and by that sentence.
#[test]
fn an_answered_row_let_go_past_the_most_kept_is_the_pain_of_its_answer_alone() {
    let mut kept = Kept::default();
    let _ = kept.heard(&the_most(), |_| Heard::Unheard, NOON);
    let _ = kept.heard(&[], |_| Heard::Unheard, NOON + 1);
    let answer = json!({"want": "question@2026-12-15T12:00:00.005Z", "value": "yes"});
    assert!(
        kept.answered("S5", &answer, NOON + 2),
        "the answer wasn't kept"
    );
    let _ = pained::said();
    let heard = [asks("SKIFF", "2026-12-15T11:00:00.000Z", "aa")];
    let lines = kept.heard(&heard, |_| Heard::Unheard, NOON + 3);
    let made = pained::said();
    let reached_nobody = "agents: an answer of the person's reached no session: what S5 asked \
        (question) at 2026-12-15T12:00:00.005Z, answered at 2026-12-15T12:00:00.002Z: \"more \
        than 64 answers were being kept and this was the oldest\"";
    assert_eq!(
        made,
        [(reached_nobody.to_owned(), Pain::Ungiven)],
        "the pain said as the record of an answer that reached nobody was made"
    );
    assert_eq!(
        (lines.len(), pains(&mut kept, lines)),
        (1, vec![]),
        "the line of an answer never given past the most kept was said as a row dropped \
         unanswered"
    );
}

#[test]
fn the_rows_kept_that_cant_be_read_at_a_start_are_a_pain() {
    let folder = std::env::temp_dir().join(format!("wants-pained-{}", std::process::id()));
    let path = folder.join(FILE);
    fs::create_dir_all(&folder).unwrap_or_else(|why| panic!("no folder was made: {why}"));
    fs::write(&path, "{\"v\": 1, \"asks\": [")
        .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
    let (mut cut, unread) = Kept::read(&path);
    fs::write(&path, "{\"v\": 1, \"asks\": []}")
        .unwrap_or_else(|why| panic!("the file wasn't written: {why}"));
    let (mut whole, read) = Kept::read(&path);
    let _ = fs::remove_dir_all(&folder);
    let (mut none, nothing) = Kept::read(&path);
    assert_eq!(unread.len(), 1, "the lines of a file cut short: {unread:?}");
    let opens = format!(
        "agents: can't read the asks kept, {}, so none stands: ",
        path.display()
    );
    let said = pains(&mut cut, unread);
    assert!(
        said.len() == 1 && said[0].0.starts_with(&opens) && said[0].1 == Pain::Unread,
        "a file of the rows kept that can't be read wasn't said as that pain: {said:?}"
    );
    assert_eq!(
        [pains(&mut whole, read), pains(&mut none, nothing)],
        [vec![], vec![]],
        "a file read whole, or one that isn't there, was said as a pain"
    );
}

/// SKIFF's yes kept for a session the listing reads as having
/// chosen its end, six minutes on, which lets it go with its ask:
/// the pains said as that is done, the keep's own lines of it and
/// how many records of an answer that reached nobody stand.
fn ended_six_minutes_on(kept: &mut Kept) -> (Vec<(String, Pain)>, Vec<String>, usize) {
    let listed = [Listed {
        address: "SKIFF".to_owned(),
        machine: "skiff".to_owned(),
        chose_end: true,
        near: true,
    }];
    let _ = kept.ended(true, &listed, &HashMap::new(), NOON + 1_000);
    let _ = pained::said();
    let lines = kept.ended(true, &listed, &HashMap::new(), NOON + 361_000);
    (pained::said(), lines, kept.ungiven().records().len())
}

/// Every let-go that leaves no ask to say so makes a record, and
/// each record made is one pain, whatever its why: here a yes kept
/// for a session that ended.
#[test]
fn an_answer_that_reached_nobody_is_a_pain_as_its_record_is_made() {
    let mut kept = answered_unheard("aa");
    let (made, lines, records) = ended_six_minutes_on(&mut kept);
    let line = format!(
        "agents: an answer of the person's reached no session: what SKIFF asked (question) \
         at {AT}, answered at 2026-12-15T12:00:00.002Z: \"its session ended\""
    );
    assert_eq!(
        (made, records),
        (vec![(line, Pain::Ungiven)], 1),
        "the pain said of a yes let go for a session that ended, and the records made"
    );
    assert_eq!(
        (lines.len(), pains(&mut kept, lines)),
        (1, vec![]),
        "the keep's own line of that let-go was a second pain"
    );
}

/// A record that can't be written is not made: its ask stands again
/// to say the answer was let go, so nothing went unsaid to the
/// person and no pain is counted.
#[test]
fn an_answer_whose_record_cant_be_written_stands_on_its_ask_and_is_no_pain() {
    let folder = std::env::temp_dir().join(format!("wants-pained-way-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap_or_else(|why| panic!("no folder was made: {why}"));
    // A file where the records' folder would be: nothing is written
    // under it.
    fs::write(folder.join("file"), "").unwrap_or_else(|why| panic!("no file in the way: {why}"));
    let mut kept = answered_unheard("aa");
    kept.ungiven = Ungiven::kept_at(&folder.join("file").join(FILE)).0;
    let (made, lines, records) = ended_six_minutes_on(&mut kept);
    let _ = fs::remove_dir_all(&folder);
    assert_eq!(
        (made, lines.len(), records),
        (vec![], 1, 0),
        "an answer whose record can't be written, as (the pains said, the keep's lines, \
         the records made)"
    );
}
