//! Pains said in a session the node's listing doesn't name, while routes
//! keep a cell apart: held for a blink, as the next listing may name it
//! kept apart, then judged as before cells were kept apart, and a pain
//! once known apart kept so whatever the listing names.

use super::*;

/// Listings that don't name the session a pain was said in: a node that
/// blinked and named no cells, and one that named others but not it yet.
pub(super) const UNPLACED: [(&str, &str); 2] = [
    ("", "named no cells"),
    (
        r#"{"Ok":{"Sessions":[{"id":"s-void","address":"VOID01","state":"idle"}]}}"#,
        "named other cells but not its session",
    ),
];

#[test]
fn a_session_never_named_is_held_while_no_cells_are_named_then_carried_once_others_are() {
    let (none, _) = UNPLACED[0];
    let (others, _) = UNPLACED[1];
    // Half an hour before the run, past the wait for a blink.
    let said = [user(
        "e1",
        "2026-11-16T19:30:00.000Z",
        "the budget sheet is broken again",
    )];
    let place = apart_place("never-named", &said);
    place.carrying("the budget sheet is broken again");
    // A blink that began after the pain was said tells nothing of its
    // session, however old the pain (#6842's round, F50).
    run(&place, none, true);
    assert!(
        place.heard().iter().all(|h| !h.carried),
        "a run whose node named no cells judged a pain half an hour old carried: {:?}",
        place.heard()
    );
    run(&place, others, true);
    assert!(
        place.heard().iter().any(|h| h.carried),
        "a pain half an hour old, said where the node named other cells but not its \
         session, wasn't carried by the ledger line quoting it: {:?}",
        place.heard()
    );
    // Named at last as a cell kept apart, its pain is its own cell's
    // again, not lost as carried (#6842's round, F74, F79).
    let (_, sent) = run(&place, CELLS, true);
    assert!(
        sent.iter()
            .any(|(to, text)| to == "ABC123" && text.contains("budget")),
        "a pain carried before its cell was found kept apart wasn't sent to it: {sent:?}"
    );
    // The line the run judging it as before wrote under the carrying
    // line's owner stays, so a landing still checks it: the cost of
    // judging a session no listing names past a blink as before cells
    // were kept apart, pinned so a change to it shows (#6842's round,
    // F86, F90).
    let misses = fs::read_to_string(place.root.join("misses.jsonl")).unwrap_or_default();
    let lines: Vec<Value> = misses
        .lines()
        .map(|line| serde_json::from_str(line).expect("a misses line"))
        .filter(|line: &Value| line["pain"] == "s-live/e1")
        .collect();
    assert!(
        lines.len() == 1 && lines[0]["owner"] == "Y",
        "the misses ledger didn't keep the one line written while the pain was carried: \
         {misses}"
    );
}

#[test]
fn a_run_not_naming_its_session_writes_no_pain_sent_to_a_cell_kept_apart() {
    for (n, (cells, how)) in UNPLACED.iter().enumerate() {
        // Ten minutes before the run, inside the wait for a blink.
        let said = [user("e1", "2026-11-16T19:50:00.000Z", "no, that's broken")];
        let place = apart_place(&format!("blink-after-apart-{n}"), &said);
        let (_, sent) = run(&place, CELLS, true);
        assert!(
            sent.iter().any(|(to, _)| to == "ABC123"),
            "the pain wasn't sent to its cell, so this case proves nothing: {sent:?}"
        );
        run(&place, cells, true);
        assert_eq!(
            fs::read_to_string(place.root.join("misses.jsonl")).unwrap_or_default(),
            "",
            "a run whose node {how} wrote a pain sent to a cell kept apart into the misses \
             ledger"
        );
    }
}

/// A pain first heard inside a blink, its session unnamed, is held then
/// and judged as before once the blink is past: carried by the line
/// quoting it, which the misses ledger then gains (#6842's round, F51,
/// F58).
#[test]
fn a_pain_held_through_a_blink_is_judged_as_before_once_the_blink_is_past() {
    let words = "the budget sheet is broken again";
    let place = apart_place(
        "held-then-judged",
        &[user("e1", "2026-11-16T19:50:00.000Z", words)],
    );
    place.carrying(words);
    let (others, _) = UNPLACED[1];
    run(&place, others, true);
    assert!(
        place.heard().iter().all(|h| !h.carried),
        "a pain ten minutes old was carried inside the blink: {:?}",
        place.heard()
    );
    run_at(&place, others, true, AT + 20 * 60_000);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && heard[0].carried,
        "a pain held through a blink wasn't carried once it was past: {heard:?}"
    );
    assert!(
        place.pains_ledgered().contains(r#""owner":"Y""#),
        "a pain held through a blink gained no misses line under its carrying owner"
    );
}

/// The hour goes on the keeper's card, and a run hands it its own test
/// of what it withholds: a pain said where the node didn't name its
/// session bears no mark, so only that test keeps it off the card. It
/// is counted open and neither quoted nor counted as said again until
/// the blink is past (round 000587).
#[test]
fn a_pain_held_through_a_blink_is_quoted_by_no_hour_until_the_blink_is_past() {
    let words = "no, i keep saying the budget sheet is broken";
    let place = apart_place(
        "held-unquoted",
        &[user("e1", "2026-11-16T19:50:00.000Z", words)],
    );
    let (others, _) = UNPLACED[1];
    let (hour, _) = run(&place, others, true);
    assert_eq!(
        (
            hour.worst.as_deref(),
            hour.again_latest.as_deref(),
            hour.again,
            hour.again_of.len(),
            hour.open
        ),
        (None, None, 0, 0, 1),
        "a pain the run held through a blink was quoted or counted as said again on the \
         keeper's card, or left the open count"
    );
    let card = fs::read_to_string(place.root.join("state/hour.json")).expect("the hour");
    assert!(
        !card.contains("budget sheet"),
        "the hour's file held the words of a pain the run withheld: {card}"
    );
    let (hour, _) = run_at(&place, others, true, AT + 20 * 60_000);
    assert_eq!(
        (
            hour.worst.as_deref(),
            hour.again_latest.as_deref(),
            hour.again
        ),
        (Some(words), Some(words), 1),
        "a pain held through a blink wasn't quoted once the blink was past, so the case \
         above proves nothing"
    );
}

/// An ordinary cell's pain held through a blink is carried, as before
/// cells were kept apart, once a run names its cell: holding it never
/// loses it to the cell kept apart (#6842's round, F34, F36, F44, F49).
#[test]
fn an_ordinary_cells_pain_held_through_a_blink_is_carried_once_its_cell_is_named() {
    let words = "the budget sheet is broken again";
    let place = apart_place("ordinary-held", &[]);
    place.log(
        "src",
        "s-other",
        Path::new("/home/j/src"),
        &[user("o1", "2026-11-16T19:55:00.000Z", words)],
    );
    place.carrying(words);
    let (none, _) = UNPLACED[0];
    run(&place, none, true);
    assert!(
        place.heard().iter().all(|h| !h.carried),
        "a pain no listing named was carried inside the blink, so this case proves nothing: \
         {:?}",
        place.heard()
    );
    let named = r#"{"Ok":{"Sessions":[
        {"id":"s-live","address":"ABC123","state":"busy"},
        {"id":"s-other","address":"GHI789","state":"busy"}]}}"#;
    let (_, sent) = run(&place, named, true);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && heard[0].carried && heard[0].apart_at.is_none(),
        "an ordinary cell's pain held through a blink wasn't carried once its cell was \
         named: {heard:?}"
    );
    assert!(
        !sent.iter().any(|(_, text)| text.contains("budget")),
        "a pain a ledger carries was sent once its cell was named: {sent:?}"
    );
}

/// A pain marked apart and never sent, its session named no more past a
/// blink, is kept apart by its mark alone: no ledger carries it and the
/// misses ledger gains no line of it (#6842's round, F61, F67).
#[test]
fn a_pain_marked_apart_unsent_is_kept_apart_by_its_mark_once_its_session_goes_unnamed() {
    let words = "the budget sheet is broken again";
    let place = apart_place(
        "marked-unsent-unnamed",
        &[user("e1", "2026-11-16T19:50:00.000Z", words)],
    );
    run(&place, CELLS, false);
    let heard = place.heard();
    assert!(
        heard.len() == 1
            && heard[0].apart_in.as_deref() == Some("ABC123")
            && heard[0].routed_at.is_none(),
        "the pain wasn't marked apart and left unsent, so this case proves nothing: {heard:?}"
    );
    place.carrying(words);
    let (others, _) = UNPLACED[1];
    run_at(&place, others, true, AT + 30 * 60_000);
    let heard = place.heard();
    assert!(
        heard.len() == 1 && !heard[0].carried,
        "a ledger carried a pain kept apart by its mark alone: {heard:?}"
    );
    assert_eq!(
        place.pains_ledgered(),
        "",
        "a pain kept apart by its mark alone was written into the misses ledger"
    );
}

#[test]
fn a_run_not_naming_its_session_leaves_a_pain_kept_apart_its_own_cells() {
    for (n, (cells, how)) in UNPLACED.iter().enumerate() {
        // Ten minutes before the run, inside the wait for a blink.
        let said = [user(
            "e1",
            "2026-11-16T19:50:00.000Z",
            "the budget sheet is broken again",
        )];
        let place = apart_place(&format!("blink-before-apart-{n}"), &said);
        place.carrying("the budget sheet is broken again");
        // Twice, so the second judges a pain already kept, not one new.
        run(&place, cells, true);
        run(&place, cells, true);
        assert!(
            place.heard().iter().all(|h| !h.carried),
            "a run whose node {how} marked a pain kept apart carried by another's ledger line"
        );
        let (_, sent) = run(&place, CELLS, true);
        assert!(
            place.heard().iter().all(|h| !h.carried),
            "a pain kept apart heard while its node {how} was carried once it named it"
        );
        assert!(
            sent.iter()
                .any(|(to, text)| to == "ABC123" && text.contains("budget")),
            "a pain kept apart heard while its node {how} wasn't sent to its own cell \
             after: {sent:?}"
        );
        assert_eq!(
            place.pains_ledgered(),
            "",
            "a pain kept apart heard while its node {how} was written into the misses ledger"
        );
    }
}
