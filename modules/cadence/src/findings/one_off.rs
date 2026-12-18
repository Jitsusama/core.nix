//! Closes the lines the ledger opened for runs the day now leaves out:
//! a start of systemd-run's that nobody holds, or a one-off held only by
//! the session its name carries, each read at its own end by whoever
//! started it (`holders::Standing`). On 17 December the day sent eleven
//! lines holding 36 things, nine of them failures of such runs, and each
//! stayed open until someone laid `cadence owe --done` for it on the
//! machine that found it, which a session on another machine can't. So
//! the day that last found each open failure is read again by the rule as
//! it is now, and a line whose unit that read leaves out is closed with
//! why; the day's read does it, so no hand has to.

use std::collections::{BTreeMap, BTreeSet};

use super::Entry;
use crate::DAY;
use crate::day::Failures;

/// What a line the day filed for a run it now leaves out is closed with,
/// where its owner said no fix of its own.
pub const LEFT: &str = "expected: a one-off run, read at its own end by whoever started it, \
                        so the day no longer files its failure; one meant to stay up is \
                        started with a restart policy or by a timer, or held by an owner \
                        line, and is told";

/// How long after a day ended it is read again, in seconds: about what
/// a machine's journal keeps. A day the journal no longer holds reads
/// as no failure and no run, so it costs one empty read and closes
/// nothing.
const READ_AGAIN_FOR: i64 = 31 * DAY;

/// The unit `entry` is a failure of, where it is an open line of
/// cadence's own filing.
fn failure(entry: &Entry) -> Option<&str> {
    entry
        .key
        .strip_prefix("failed:")
        .filter(|_| entry.open && entry.kind.is_none())
}

/// When each day ended that last found an open failure of `ledger`, in
/// seconds, for those `now` may still read again.
#[must_use]
pub fn days(ledger: &[Entry], now: i64) -> BTreeSet<i64> {
    ledger
        .iter()
        .filter(|e| failure(e).is_some())
        .map(|e| e.last_to)
        .filter(|to| *to <= now && now - to <= READ_AGAIN_FOR)
        .collect()
}

/// Closes each open failure of `ledger` whose unit the day that last
/// found it, read `again` by when it ended, now leaves out as a run and
/// names no failure of, keeping a fix its owner already said. A day not
/// read again closes nothing, and neither does one whose journal is
/// gone, which leaves no run out. The keys closed, in the ledger's order.
pub fn close(ledger: &mut [Entry], again: &BTreeMap<i64, Failures>) -> Vec<String> {
    let mut closed = Vec::new();
    for entry in ledger.iter_mut() {
        let left = failure(entry).is_some_and(|unit| {
            again
                .get(&entry.last_to)
                .is_some_and(|read| read.left.contains(unit) && !read.named.contains_key(unit))
        });
        if left {
            entry.open = false;
            entry.fixed.get_or_insert_with(|| LEFT.to_owned());
            closed.push(entry.key.clone());
        }
    }
    closed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::findings::tests::{day, found};
    use crate::findings::update;

    /// A ledger the day of 17 December left: a one-off's failure, a
    /// standing unit's, one whose owner had said a fix, a must filed
    /// under a failure's key, and a failure found on a day long before.
    fn ledger(to: i64) -> Vec<Entry> {
        let mut ledger = Vec::new();
        let worse = [
            found("failed:pur3w9-asksh-q6msga-50782ed5.service"),
            found("failed:pur3w9-eleventh.service"),
            found("failed:xy9h5c-nodemin.service"),
            found("crashes:biome"),
        ];
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        update(&mut ledger, &day("2026-12-17", to), &worse, &owners, &known);
        ledger[2].fixed = Some("a probe that had to end".to_owned());
        let old = [found("failed:xubk2e-big-node.service")];
        let before = to - READ_AGAIN_FOR - 1;
        update(
            &mut ledger,
            &day("2026-12-09", before),
            &old,
            &owners,
            &known,
        );
        ledger.push(Entry {
            key: "failed:k205v7-approws-lay28.service".to_owned(),
            kind: Some("hole".to_owned()),
            ..ledger[0].clone()
        });
        ledger
    }

    /// A day read again that leaves `left` out and names `named`.
    fn read(left: &[&str], named: &[&str]) -> Failures {
        Failures {
            named: named.iter().map(|unit| ((*unit).to_owned(), 1)).collect(),
            left: left.iter().map(|unit| (*unit).to_owned()).collect(),
        }
    }

    #[test]
    fn a_line_filed_for_a_run_the_day_now_leaves_out_is_closed_with_why() {
        let to = 1_797_548_403;
        let mut ledger = ledger(to);
        assert_eq!(
            days(&ledger, to + DAY),
            BTreeSet::from([to]),
            "the day that last found the open failures wasn't the one to read again, \
             or one past its time, a crash's or a must's was"
        );
        let again = BTreeMap::from([(
            to,
            read(
                &[
                    "pur3w9-asksh-q6msga-50782ed5.service",
                    "xy9h5c-nodemin.service",
                    "xubk2e-big-node.service",
                    "k205v7-approws-lay28.service",
                    "biome",
                ],
                &["pur3w9-eleventh.service"],
            ),
        )]);
        let closed = close(&mut ledger, &again);
        assert_eq!(
            closed,
            [
                "failed:pur3w9-asksh-q6msga-50782ed5.service",
                "failed:xy9h5c-nodemin.service",
            ],
            "the one-offs' lines weren't the ones closed"
        );
        let said = |at: usize| (ledger[at].open, ledger[at].fixed.clone());
        assert_eq!(
            [said(0), said(1), said(2), said(3), said(4), said(5)],
            [
                (false, Some(LEFT.to_owned())),
                (true, None),
                (false, Some("a probe that had to end".to_owned())),
                (true, None),
                (true, None),
                (true, None),
            ],
            "a one-off's line stayed open or lost its owner's fix, or a standing \
             unit's, a crash's, a line of a day not read again or a must closed"
        );
    }

    #[test]
    fn a_line_closed_as_left_out_and_found_again_is_no_fix_that_came_back() {
        let to = 1_797_548_403;
        let mut ledger = ledger(to);
        let teller = "pur3w9-asksh-q6msga-50782ed5.service";
        close(&mut ledger, &BTreeMap::from([(to, read(&[teller], &[]))]));
        let again = [found(&format!("failed:{teller}"))];
        let (owners, known) = (BTreeMap::new(), BTreeSet::new());
        update(
            &mut ledger,
            &day("2026-12-19", to + 2 * DAY),
            &again,
            &owners,
            &known,
        );
        assert_eq!(
            (
                ledger[0].open,
                ledger[0].reopened,
                ledger[0].fixed.as_deref()
            ),
            (true, 0, None),
            "a line closed for a run the day left out didn't open when a later day found \
             its unit, kept why it closed, or was counted as a fix that didn't hold"
        );
    }

    #[test]
    fn a_run_that_also_failed_as_a_unit_or_a_day_unread_closes_nothing() {
        let to = 1_797_548_403;
        let mut ledger = ledger(to);
        let teller = "pur3w9-asksh-q6msga-50782ed5.service";
        for again in [
            BTreeMap::new(),
            BTreeMap::from([(to, Failures::default())]),
            BTreeMap::from([(to, read(&[teller], &[teller]))]),
            BTreeMap::from([(to - 1, read(&[teller], &[]))]),
        ] {
            assert_eq!(
                close(&mut ledger, &again),
                Vec::<String>::new(),
                "a line closed on a day not read, one whose journal held nothing, one \
                 that names its unit as failed too, or another day's read"
            );
        }
    }
}
