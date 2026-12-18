//! A finding of cadence's own that was no finding is withdrawn by
//! cadence's keeper, with `cadence owe --withdraw` on the machine that
//! found it: it closes at once with its why, the day's note says it once
//! as withdrawn, and nothing counts it as a fix, since nothing was
//! fixed. Until this, only `--done` closed one, which says a fix and
//! waits for its figure to be back two days: on 17 December three lines
//! stood open on optimus that way, each the keeper's to take back and
//! none anyone's to fix. A reply on the mesh withdraws nothing: only the
//! command does, at home.

use serde::{Deserialize, Serialize};

use super::Entry;
use crate::DAY;

/// Why and when a finding was withdrawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawn {
    /// Why it was no finding, as its keeper said it.
    pub why: String,
    /// When it was withdrawn, in seconds since the epoch.
    pub at: i64,
    /// The date of the day's note that said it, so it is said once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noted: Option<String>,
}

/// Withdraws the open finding of cadence's own filed as `key` at `now`,
/// in seconds, with `why` it was no finding: it closes at once, whatever
/// its figure, and keeps a fix its owner had said as it was. Whether
/// such a finding was open.
pub fn withdraw(ledger: &mut [Entry], key: &str, why: &str, now: i64) -> bool {
    let Some(entry) = ledger
        .iter_mut()
        .rev()
        .find(|e| e.open && e.kind.is_none() && e.key == key)
    else {
        return false;
    };
    entry.open = false;
    entry.withdrawn = Some(Withdrawn {
        why: why.to_owned(),
        at: now,
        noted: None,
    });
    true
}

/// Whether `entry` stays closed as withdrawn though the day that ended
/// at `to` found it again: it does while each day goes on finding it,
/// by the same day and a half the ledger reads two days apart with, so
/// a read that was wrong and still is tells its owner nothing more. A
/// day that finds it after one that didn't opens it again.
#[must_use]
pub fn holds(entry: &Entry, to: i64) -> bool {
    !entry.open && entry.withdrawn.is_some() && to - entry.last_to < 2 * DAY - DAY / 2
}

/// What the note of the day dated `date` says of the findings withdrawn
/// since the last note, a line each with no stop at its end, each then
/// marked as said by that date where `mark` is set, so a run again that
/// day says it too and no later day does. A typed run marks none, so
/// the day's own note still says it.
pub fn noted(ledger: &mut [Entry], date: &str, mark: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for entry in ledger.iter_mut().filter(|e| !e.open) {
        let key = &entry.key;
        let Some(withdrawn) = entry
            .withdrawn
            .as_mut()
            .filter(|w| w.noted.as_deref().is_none_or(|noted| noted == date))
        else {
            continue;
        };
        // The why is typed by hand, so none of it reaches the note as a
        // control character.
        let why = withdrawn.why.replace(char::is_control, " ");
        lines.push(format!(
            "{key} was withdrawn as no finding, and counts as no fix: {}",
            why.trim().trim_end_matches('.')
        ));
        if mark {
            withdrawn.noted = Some(date.to_owned());
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;
    use crate::findings::tests::{day, found};
    use crate::findings::{fixed, tell, update};

    const KEY: &str = "launcher.drawers.presented";

    /// A ledger whose one finding the days `found_on` found, each a day
    /// after the one before, told to nobody.
    fn ledger(found_on: &[&str]) -> Vec<Entry> {
        let mut ledger = Vec::new();
        for (nth, date) in (1..).zip(found_on) {
            found_by(&mut ledger, date, nth, &[KEY]);
        }
        ledger
    }

    /// Brings `ledger` up to the day dated `date` that ended `nth` days
    /// in, which found `keys`.
    fn found_by(ledger: &mut Vec<Entry>, date: &str, nth: i64, keys: &[&str]) {
        let worse: Vec<_> = keys.iter().map(|key| found(key)).collect();
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        update(ledger, &day(date, nth * DAY), &worse, &owners, &known);
    }

    #[test]
    fn a_finding_withdrawn_closes_at_once_with_its_why_and_no_fix() {
        let mut ledger = ledger(&["d1"]);
        assert!(
            withdraw(&mut ledger, KEY, "a thin day read as a slowdown.", DAY + 60),
            "an open finding of cadence's own wasn't withdrawn"
        );
        let entry = &ledger[0];
        assert_eq!(
            (entry.open, entry.fixed.as_deref(), entry.back.as_deref()),
            (false, None, None),
            "a finding withdrawn stayed open, waited on its figure or took a fix: {entry:?}"
        );
        assert!(
            entry.closed_unfixed(),
            "a finding withdrawn reads as one something fixed"
        );
        assert!(
            !withdraw(&mut ledger, KEY, "again", DAY + 120),
            "a finding already closed was withdrawn again"
        );
        assert_eq!(
            fixed(&mut ledger, KEY, "core #1"),
            None,
            "a finding withdrawn took a fix after"
        );
    }

    #[test]
    fn a_must_or_a_key_not_filed_is_never_withdrawn() {
        let mut ledger = ledger(&["d1"]);
        ledger[0].kind = Some("hole".to_owned());
        for key in [KEY, "launcher.drawers"] {
            assert!(
                !withdraw(&mut ledger, key, "why", DAY + 60),
                "{key} was withdrawn, though it is a must or no key the ledger holds"
            );
        }
        assert!(ledger[0].open, "a must closed as withdrawn");
    }

    #[test]
    fn the_days_note_says_a_withdrawal_once() {
        let mut ledger = ledger(&["d1"]);
        withdraw(
            &mut ledger,
            KEY,
            "a thin day read as a slowdown.\n",
            DAY + 60,
        );
        let said = "launcher.drawers.presented was withdrawn as no finding, and counts as no \
                    fix: a thin day read as a slowdown";
        assert_eq!(
            noted(&mut ledger, "d2", false),
            [said],
            "a typed run didn't say the withdrawal, or said it with its stop or a line break"
        );
        assert_eq!(
            [
                noted(&mut ledger, "d2", true),
                noted(&mut ledger, "d2", true),
                noted(&mut ledger, "d3", true),
            ],
            [vec![said.to_owned()], vec![said.to_owned()], Vec::new()],
            "the day's note after a typed run, and a run again that day, didn't say the \
             withdrawal, or the next day's said it again"
        );
    }

    #[test]
    fn a_withdrawn_finding_found_each_day_stays_closed_and_is_told_to_nobody() {
        let mut ledger = ledger(&["d1", "d2"]);
        withdraw(
            &mut ledger,
            KEY,
            "the measure reads a thin day",
            2 * DAY + 60,
        );
        found_by(&mut ledger, "d3", 3, &[KEY]);
        found_by(&mut ledger, "d4", 4, &[KEY]);
        let entry = &ledger[0];
        assert_eq!(
            (
                entry.open,
                entry.reopened,
                entry.last.as_str(),
                ledger.len()
            ),
            (false, 0, "d4", 1),
            "a withdrawn finding the days went on finding reopened, was counted as a fix \
             that came back, lost the day that last found it or took a second line"
        );
        assert_eq!(
            tell(&mut ledger, "d4", Some("W")),
            Vec::new(),
            "a withdrawn finding still found was told again"
        );
    }

    #[test]
    fn a_withdrawn_finding_found_after_a_day_without_it_opens_again_uncounted() {
        let mut ledger = ledger(&["d1"]);
        withdraw(&mut ledger, KEY, "the measure reads a thin day", DAY + 60);
        found_by(&mut ledger, "d2", 2, &[]);
        found_by(&mut ledger, "d3", 3, &[KEY]);
        let entry = &ledger[0];
        assert_eq!(
            (entry.open, entry.reopened, entry.withdrawn.as_ref()),
            (true, 0, None),
            "a withdrawn finding found again after a day without it stayed closed, kept \
             its withdrawal or was counted as a fix that came back: {entry:?}"
        );
        assert_eq!(
            tell(&mut ledger, "d3", Some("W")).len(),
            1,
            "a finding open again after its withdrawal wasn't told"
        );
    }
}
