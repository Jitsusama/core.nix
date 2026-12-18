//! The cell whose ask he has answered whole, its answer kept for its
//! session. The node says it needs him until that session takes the
//! answer, and the agents daemon says which asks those are
//! (reach/kept.rs): such a cell is counted out, passed by the key
//! that goes to the next cell that needs him and stood in a list as
//! answered, exactly while the daemon names its address and the
//! start of the wait read for it.

use super::passed::{NEXT, before_the_mirror_says, counted, points_at, waited};
use super::*;
use crate::reach::kept::Kept;

/// When the asks here were raised, as a harness writes a time.
const AT: &str = "2026-12-08T11:00:00.000Z";

/// A session as the node lists one that asks him a question since
/// `since`.
fn asks(id: &str, since: &str) -> Value {
    json!({"key": format!("session:{id}"), "wants": {"kind": "question",
        "since": since, "said": "Run it now?"}})
}

/// An ask as the agents daemon says one he answered whole: the
/// question the cell at `address` has asked since `since`.
fn held(address: &str, since: &str) -> Value {
    json!({"key": format!("answer-held:agents:{address}:question@{since}"),
        "kind": "answer-held", "address": address, "wants": "question", "since": since})
}

/// Hears the daemon's watch say `said`.
fn kept(opened: &mut Opened, said: Kept) {
    let heard = Told::Reach(Answered::Kept(said));
    opened.window.hear(heard).expect("it hears");
}

/// Hears the daemon's watch answer whole, with `records`.
fn keeps(opened: &mut Opened, records: &[Value]) {
    kept(opened, Kept::Says(json!({"id": 2, "records": records})));
}

/// How the mirror stands in a list.
fn mirror_stands(opened: &Opened) -> Standing {
    let all = opened.window.stood();
    let mirror = all.iter().find(|cell| cell.address == "MIRROR");
    mirror.expect("the mirror is held").standing
}

#[test]
fn a_cell_whose_ask_he_answered_is_counted_out_passed_and_listed_as_answered() {
    let (mut opened, pressed) = before_the_mirror_says();
    waited(&mut opened, &[asks("s2", AT)]);
    assert_eq!(counted(&opened), "W 1", "an ask he hasn't answered");
    // The daemon keeps an answer of his for another cell, and one
    // for what the mirror asked an hour before: neither is to what
    // the mirror asks now.
    let earlier = held("MIRROR", "2026-12-08T10:00:00.000Z");
    keeps(&mut opened, &[held("NEARBY", AT), earlier]);
    assert_eq!(counted(&opened), "W 1", "another ask's answer counted");
    let listed = mirror_stands(&opened);
    assert_eq!(listed, Standing::NeedsYou, "listed by another ask's answer");
    // It keeps his answer to that ask, its start written to the
    // second as the node's own examples write one.
    let answered = held("MIRROR", "2026-12-08T11:00:00Z");
    keeps(&mut opened, std::slice::from_ref(&answered));
    assert_eq!(counted(&opened), "", "an ask he answered was counted");
    let listed = mirror_stands(&opened);
    assert_eq!(listed, Standing::Answered, "how a list stands it");
    opened.struck_at(NEXT.0, NEXT.1, pressed);
    let none = "next asked for a cell whose ask he answered";
    assert_eq!(opened.asked(), [""; 0], "{none}");
    said_in_normal(&opened, "no other cell needs you");
    // The answer is the ask's no more, as one let go: the node
    // says the cell needs him still, and so it does.
    let gone = json!({"id": 2, "gone": [answered["key"]]});
    kept(&mut opened, Kept::Says(gone));
    assert_eq!(counted(&opened), "W 1", "an answer let go counted it out");
    let listed = mirror_stands(&opened);
    assert_eq!(listed, Standing::NeedsYou, "listed by an answer let go");
    opened.struck_at(NEXT.0, NEXT.1, pressed + Duration::from_secs(60));
    let stops = "next passed a cell whose answer was let go";
    assert_eq!(opened.asked(), ["join MIRROR"], "{stops}");
}

#[test]
fn the_list_puts_a_cell_whose_ask_he_answered_after_those_that_need_him_and_marks_it_so() {
    let mut opened = opened_in(ONCE, (80, 15));
    let marks = [("waitsOnJoel", "W"), ("pending", "P"), ("running", "R")];
    opened.window.theme = Theme::of(&[], &marks);
    opened.until("ready");
    node_says(
        &mut opened,
        &[says("NEARBY", "Lanes Are Woven", "needs-you")],
    );
    // The mirror has waited longest, for an answer he has given;
    // the lanes ask him a question still.
    let lanes = asks("NEARBY", "2026-12-08T12:00:00.000Z");
    waited(&mut opened, &[asks("s2", AT), lanes]);
    opened.finds();
    let unanswered = floated(&opened);
    let first = unanswered.iter().position(|row| row.contains("W "));
    let first = first.map(|at| unanswered[at].contains("The Mirror Builds"));
    assert_eq!(
        first,
        Some(true),
        "unanswered, it isn't first: {unanswered:?}"
    );
    // The daemon says so with the list open, which is laid again.
    keeps(&mut opened, &[held("MIRROR", AT)]);
    let rows = floated(&opened);
    let at = |name: &str| {
        let at = rows.iter().position(|row| row.contains(name));
        at.unwrap_or_else(|| panic!("no row lists {name}: {rows:?}"))
    };
    let (lanes, mirror) = (at("Lanes Are Woven"), at("The Mirror Builds"));
    assert!(
        lanes < mirror,
        "the cell he answered is listed before one that asks: {rows:?}"
    );
    assert!(
        rows[lanes].contains("W ") && !rows[mirror].contains("W "),
        "the one that asks isn't the one marked as waiting on him: {rows:?}"
    );
    assert!(
        rows[mirror].contains("P "),
        "{:?} isn't marked as one that waits on nothing of his",
        rows[mirror]
    );
}

#[test]
fn an_ask_raised_since_the_one_he_answered_is_counted_at_once() {
    let (mut opened, _) = before_the_mirror_says();
    waited(&mut opened, &[asks("s2", AT)]);
    keeps(&mut opened, &[held("MIRROR", AT)]);
    assert_eq!(counted(&opened), "", "an ask he answered was counted");
    // Its session asks something else, the daemon's record of the
    // older ask standing still: the wait read was that ask's.
    let mut anew = says("MIRROR", "The Mirror Builds", "needs-you");
    (anew["id"], anew["asks"]) = (json!("s2"), json!("And the tide?"));
    node_says(&mut opened, &[anew]);
    assert_eq!(counted(&opened), "W 1", "an ask raised since was left out");
    // Its own wait, read, began later than the one he answered.
    waited(&mut opened, &[asks("s2", "2026-12-08T11:05:00.000Z")]);
    assert_eq!(counted(&opened), "W 1", "left out by an older answer");
}

#[test]
fn the_cell_shown_that_asks_what_he_answered_is_counted_out_and_stands_answered() {
    let (mut opened, _) = before_the_mirror_says();
    let mut gate = says("GATE01", "Gate on a Room", "needs-you");
    gate["id"] = json!("s1");
    node_says(&mut opened, &[gate]);
    waited(&mut opened, &[asks("s1", AT), asks("s2", AT)]);
    assert_eq!(counted(&opened), "W 2", "two that ask");
    let stands = opened.window.shown_stands();
    assert_eq!(stands, Standing::NeedsYou, "the gate, unanswered");
    // The daemon names it in small letters: an address is one
    // whatever its case.
    keeps(&mut opened, &[held("gate01", AT)]);
    assert_eq!(counted(&opened), "W 1", "the cell shown, answered, counted");
    let stands = opened.window.shown_stands();
    assert_eq!(stands, Standing::Answered, "how the cell shown stands");
    // It comes to rest, the answer kept and its wait read still:
    // it stands as the node says it.
    let mut rests = says("GATE01", "Gate on a Room", "quiet");
    rests["id"] = json!("s1");
    node_says(&mut opened, &[rests]);
    let stands = opened.window.shown_stands();
    assert_eq!(stands, Standing::Quiet, "the cell shown, at rest");
}

#[test]
fn a_cell_at_rest_whose_answer_is_kept_still_stands_as_the_node_says_it() {
    let (mut opened, _) = before_the_mirror_says();
    waited(&mut opened, &[asks("s2", AT)]);
    keeps(&mut opened, &[held("MIRROR", AT)]);
    let listed = mirror_stands(&opened);
    assert_eq!(listed, Standing::Answered, "how a list stands it");
    // Its session took the answer and rests; the daemon's record
    // and the wait read for it are let go only later.
    let mut rests = says("MIRROR", "The Mirror Builds", "quiet");
    rests["id"] = json!("s2");
    node_says(&mut opened, &[rests]);
    let listed = mirror_stands(&opened);
    assert_eq!(listed, Standing::Quiet, "a cell at rest, its answer kept");
    assert_eq!(counted(&opened), "", "a cell at rest was counted");
}

#[test]
fn a_cell_that_only_shows_a_look_he_answered_is_counted_out_once() {
    let (mut opened, _) = before_the_mirror_says();
    node_says(
        &mut opened,
        &[says("NEARBY", "Lanes Are Woven", "needs-you")],
    );
    // The mirror wants him only to have seen a file, and the
    // daemon keeps his word that he has; the lanes ask a question.
    let seen = json!([{"value": "seen"}]);
    let there = points_at("s2", "file", "/work/notes/changed.md", &seen);
    waited(&mut opened, &[there, asks("NEARBY", AT)]);
    assert_eq!(counted(&opened), "W 1", "the lanes alone ask");
    keeps(&mut opened, &[held("MIRROR", "2026-12-08T11:00:00Z")]);
    assert_eq!(counted(&opened), "W 1", "one cell took two from the count");
    let listed = mirror_stands(&opened);
    assert_eq!(listed, Standing::Shows, "a look is there to open still");
}

#[test]
fn a_daemon_away_leaves_each_cell_as_the_node_says_it_and_the_journal_is_told_why_once() {
    let (heard, journal, folder) = journal::tests::listening("kept-away");
    let (mut opened, _) = before_the_mirror_says();
    opened.window.journal = journal;
    waited(&mut opened, &[asks("s2", AT)]);
    keeps(&mut opened, &[held("MIRROR", AT)]);
    assert_eq!(counted(&opened), "", "an ask he answered was counted");
    // The daemon hangs up: nothing says his answer is kept still.
    let hung = "the daemon hung up";
    kept(&mut opened, Kept::Away(hung.to_owned()));
    assert_eq!(counted(&opened), "W 1", "left out with no daemon to say so");
    // It answers again, whole, and the cell is left out again.
    keeps(&mut opened, &[held("MIRROR", AT)]);
    assert_eq!(counted(&opened), "", "an ask he answered was counted");
    // Away the same way again, and then four other ways: each way
    // is told once, and no more than four of them.
    for why in [hung, "refused: a", "refused: b", "refused: c", "refused: d"] {
        kept(&mut opened, Kept::Away(why.to_owned()));
    }
    let all = std::iter::from_fn(|| journal::tests::next(&heard));
    let told: Vec<String> = all
        .filter(|entry| entry.contains("PORTAL_ANSWERS=unwatched"))
        .collect();
    assert_eq!(told.len(), 4, "an entry for each way, to four: {told:?}");
    assert!(told[0].contains(hung), "the first way: {told:?}");
    assert!(told[3].contains("refused: c"), "the fourth way: {told:?}");
    journal::tests::gone(&folder);
}
