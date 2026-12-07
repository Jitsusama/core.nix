//! The note the ledgers' keeper is asked of pains no owner has: what it
//! says, which pains it names, and how one kept from before its words
//! changed is known.

use super::*;

#[test]
fn the_ledgers_keeper_is_asked_to_steer_each_pain_no_owner_has_in_a_line() {
    let cells = cells(SESSIONS);
    let a = pain("s-live", "e1", "the bar is tight", 1);
    let b = pain("s-idle", "e2", "no window opened", 2);
    let note = ledger_note(&[&a, &b], &cells, 0);
    assert!(
        note.starts_with(
            "2 pains heard from Joel that no owner has; yours to steer: take each, or send \
             it on to its owner naming its #entry."
        ),
        "{note}"
    );
    assert!(note.contains("\"the bar is tight\""), "{note}");
    assert!(note.contains("GHI789"), "{note}");
    let one = ledger_note(&[&a], &cells, 0);
    assert!(
        one.starts_with("1 pain heard from Joel") && one.contains("steer: take it, or send"),
        "a note of one pain spoke of several: {one}"
    );
}

/// An answer to the note takes up each pain it names as the answerer's
/// (landed.rs), so an owner named in one was never sent the pain.
#[test]
fn the_keepers_note_asks_for_no_owner_named_in_an_answer_and_says_how_one_is_given_a_pain() {
    let cells = cells(SESSIONS);
    let a = pain("s-live", "e1", "the bar is tight", 1);
    let note = ledger_note(&[&a], &cells, 0);
    let first = note.lines().next().unwrap_or_default();
    assert!(
        !first.contains("name an owner")
            && first.contains("one that only names an owner reaches nobody")
            && first.contains("pain-points test --miss AT --owner CELL"),
        "the note still asked for an owner named in an answer, which sends the pain to \
         nobody, or didn't say how its misses line is given to one: {first}"
    );
    assert!(
        note.contains("\n1. 2026-11-16T18:55:00+00:00, mycelium:cell/ABC123#e1, "),
        "the pain's line lost the time --miss takes or the #entry a send on names: {note}"
    );
}

/// A note joins the thread of each pain it names, so the listener marks
/// as gone to the keeper those [`noted`] gives and no other.
#[test]
fn a_note_names_the_oldest_fifteen_and_says_the_rest_wait_for_their_own() {
    let cells = cells(SESSIONS);
    // Each said a minute before the one before it and hit once less, so
    // the two said last are among those he hit most; but the one said
    // longest ago he hit most of all, so the fifteen least hit would
    // leave it out, where it heads the note.
    let many: Vec<Heard> = (0..NOTED_AT_MOST + 2)
        .map(|n| {
            let hits = if n > NOTED_AT_MOST { 50 } else { 20 - n };
            let said = pain("s-live", &format!("e{n}"), "the bar is tight", hits);
            Heard {
                at: said.at - 60_000 * i64::try_from(n).expect("a small count"),
                ..said
            }
        })
        .collect();
    let all: Vec<&Heard> = many.iter().collect();
    let named: Vec<&str> = noted(&all).iter().map(|p| p.entry.as_str()).collect();
    assert_eq!(
        (
            named.len(),
            named[0],
            named[1],
            named.contains(&"e0"),
            named.contains(&"e1")
        ),
        (NOTED_AT_MOST, "e16", "e2", false, false),
        "the note's pains weren't the fifteen said longest ago, which have the least \
         time left to be asked of anyone, the worst of them first"
    );
    let note = ledger_note(&all, &cells, 0);
    assert!(
        note.starts_with("15 pains heard")
            && note.contains("\n15. ")
            && !note.contains("\n16. ")
            && note.ends_with(
                "\nAnd 2 more, in a note of their own after this one; until it comes they \
                 are in pain-points' heard.jsonl."
            ),
        "the note named more than it has room for, opened with a count it doesn't name, \
         or didn't say the rest follow and where they are meanwhile: {note}"
    );
    for entry in ["e0", "e1"] {
        assert!(
            !note.contains(&format!("#{entry},")),
            "the note named {entry}, which the listener leaves for the next: {note}"
        );
    }
}

#[test]
fn a_keepers_note_as_it_was_once_worded_is_known_by_its_first_line_alone() {
    let cells = cells(SESSIONS);
    let once = "for you to carry into asks or misses";
    assert!(
        noted_once(&format!("1 new pain heard from Joel, {once}: e1")),
        "a note kept from before its words changed wasn't known as the keeper's"
    );
    // He quotes the old note, as he did to have it stopped: his words sit
    // on a line after the listener's own, in a finding and in the note.
    let quoting = format!("stop sending me 1 new pain heard from Joel, {once}");
    let a = pain("s-live", "e1", &quoting, 1);
    for text in [finding(&[&a], &cells, 0), ledger_note(&[&a], &cells, 0)] {
        assert!(
            text.contains(once) && !noted_once(&text),
            "his words quoting the old note made a message read as one: {text}"
        );
    }
}
