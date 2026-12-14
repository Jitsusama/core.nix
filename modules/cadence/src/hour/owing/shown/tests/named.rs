//! The ask of the named work's file gone unread: asked of cadence's
//! keeper apart, as the open-work counts' is, where it was ranked and
//! held as any red line (its round, F1, F2 and F18).

use super::*;
use crate::hour::measures::drag;
use crate::hour::measures::to_see::named::{FILE_UNREAD, file_read};

/// The ledger's key of the line.
fn key() -> String {
    format!("hour:{FILE_UNREAD}")
}

/// Files what an hour told of a file reads `hours` after [`NOW`], the
/// file `unread` or not, and asks; the questions sent, each stamped
/// forty seconds after its hour began, as a question is when sent.
fn hour(ledger: &mut Vec<Entry>, hours: i64, unread: bool) -> Vec<Message> {
    let now = NOW + hours * 3600;
    asks(file(ledger, &[file_read(unread)], "2027-01-15", now))
        .into_iter()
        .map(|(owner, text)| {
            let question = message(now + 40, "CADENCE", &owner, None, &text);
            crate::hour::put::mark_asked(ledger, &owner, now, &question.id);
            question
        })
        .collect()
}

/// Ranked with what works, a file of named work unread led every hour
/// over what Joel ships and took a place among the hour's first work,
/// which the open-work counts' line was kept from. Its keeper is still
/// asked, as of a measure past its target, and told the ask closes by
/// itself: the file reading again is the fix.
#[test]
fn named_work_unread_never_leads_and_its_keeper_is_still_asked() {
    let mut measures = vec![file_read(true)];
    assert!(
        measures[0].past().is_some() && drag(&measures).is_none(),
        "the named work's file unread, alone past its target, led the hour"
    );
    measures.push(measure("ship", Class::Ship, 90.0, Some(18.0)));
    assert_eq!(
        drag(&measures).map(|m| m.key.as_str()),
        Some("ship"),
        "the named work's file unread led the hour over what ships"
    );
    let mut ledger = Vec::new();
    let told = file(&mut ledger, &measures, "2027-01-15", NOW);
    let keeper = |(owner, text): &(String, String)| {
        owner == crate::KEEPER
            && text.contains("a measure past its target is yours")
            && text.contains("files of named work the hour was told of and couldn't read")
            && text.contains("It closes by itself once its figure is back in.")
            && !text.contains("cadence owe --done")
    };
    assert!(
        told.iter().any(keeper),
        "kept from the lead, the named work's file unread asked its keeper nothing, or \
         told it to name a fix: {told:?}"
    );
}

/// Held to a fix shown, the ask stayed open, marked back, once the file
/// read again, until its keeper named a fix or a week passed, though
/// the file reading is the fix. It is asked once while the file stays
/// unread, closes the hour the file reads, and is asked of again at the
/// next stop. A hand's hour handed no named work makes no such line,
/// which says nothing of the file: the ask stays as it was, open and
/// not marked back.
#[test]
fn the_named_works_ask_is_asked_once_closes_on_a_read_and_stays_through_a_hands_hour() {
    let mut ledger = Vec::new();
    let first = hour(&mut ledger, 0, true);
    assert!(
        first.len() == 1 && first[0].to == [format!("@{}", crate::KEEPER)],
        "the named work's file unread didn't ask cadence's keeper once: {first:?}"
    );
    let again = hour(&mut ledger, 1, true).len();
    let by_hand = file(&mut ledger, &[back("drift")], "2027-01-15", NOW + 2 * 3600);
    let stands = |ledger: &[Entry]| {
        let open: Vec<&Entry> = ledger.iter().filter(|e| e.open).collect();
        (
            open.len(),
            open.iter().all(|e| e.key == key() && e.back.is_none()),
        )
    };
    assert_eq!(
        (again, by_hand.len(), stands(&ledger)),
        (0, 0, (1, true)),
        "a file still unread asked again while its ask was open, or a hand's hour that \
         makes no such line closed the ask or marked it back: {ledger:?}"
    );
    let read = hour(&mut ledger, 3, false).len();
    assert_eq!(
        (read, stands(&ledger).0, tally(&ledger, NOW + 3 * 3600)),
        (0, 0, None),
        "the ask stayed open once the file read again, or was counted among the lines \
         held to a fix shown: {ledger:?}"
    );
    let relapse = hour(&mut ledger, 5, true).len();
    assert_eq!(
        (relapse, stands(&ledger)),
        (1, (1, true)),
        "a second stop inside the day of the first asked no one, or left no line open: \
         {ledger:?}"
    );
}

/// A file that reads one hour and not the next would ask its keeper
/// twelve times a day, so a day's stops are asked of three times, as
/// the open-work counts' are: the fourth is owed, its line open, and
/// says it was asked of no one.
#[test]
fn a_days_stops_of_the_named_work_are_asked_of_three_times_and_the_next_is_owed() {
    let mut ledger = Vec::new();
    let asks: Vec<usize> = (0..7)
        .map(|hours| hour(&mut ledger, hours, hours % 2 == 0).len())
        .collect();
    assert_eq!(
        asks,
        [1, 0, 1, 0, 1, 0, 0],
        "each stop after a read wasn't asked of once, or a fourth in the day was"
    );
    let open: Vec<&Entry> = ledger.iter().filter(|e| e.open).collect();
    assert!(
        open.len() == 1
            && open[0].unasked == Some(NOW + 6 * 3600)
            && open[0].words.ends_with("so owed and not asked again"),
        "the day's fourth stop left no line open, or was marked asked: {ledger:?}"
    );
}
