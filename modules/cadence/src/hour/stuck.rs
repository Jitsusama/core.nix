//! The measures out of spec three days running, each with its owner, named
//! on the card once a day. Joel asked that nothing be out of spec in the
//! improvement loop; a measure the drag never reaches can stay out for
//! days unseen, so the hour keeps each one's unbroken run out of its
//! target and says which have run three days. Those out a whole week are
//! counted as a measure, held to at most 5: 1JQPPC's report of 26
//! November judged the loop by its reds falling week over week, not by
//! its merges, as about 40 stayed red on every card for hours.

use std::collections::BTreeMap;
use std::fmt::Write;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};

use super::card::{Kept, owner_or_none};
use super::lines::figure;
use super::measures::{Class, FINDINGS, Measure, count, wear};
use super::owing::by_owner;
use crate::DAY;

/// How long a measure stays out of spec before the card names it.
const RUNNING: i64 = 3 * DAY;

/// How far from the hour its timer may fire, so a run three days old but
/// for a few minutes is named on that hour rather than the next.
const SLACK: i64 = 10 * 60;

/// The key of the count of measures out a week running.
pub const A_WEEK_KEY: &str = "reds-a-week";

/// How long a measure is out before it counts as red all week.
const A_WEEK: i64 = 7 * DAY;

/// How many may be out a week running and the loop still judged in.
const A_WEEK_AT_MOST: f64 = 5.0;

/// A measure's run out of its target: when the hour first judged it out,
/// and when it last did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Out {
    pub since: i64,
    pub seen: i64,
}

/// Carries each measure's run out of spec to `now`. One judged past its
/// target starts a run or goes on with it; one judged within its target
/// ends its run. One the hour couldn't judge, or didn't read, leaves its
/// run as it was, since an hour that couldn't look says nothing of it;
/// though one unjudged for a whole day is let go, so a measure the card no
/// longer reads can't stay out for good. Two measures under one key are
/// one run, out while either is. A clock set back can't leave a run begun
/// or seen after `now`, which would never be named nor let go.
pub fn track(out: &mut BTreeMap<String, Out>, measures: &[Measure], now: i64) {
    let mut judged: BTreeMap<&str, bool> = BTreeMap::new();
    for m in measures.iter().filter(|m| m.target.is_some()) {
        *judged.entry(m.key.as_str()).or_default() |= m.past().is_some();
    }
    for (key, past) in judged {
        if past {
            out.entry(key.to_owned())
                .and_modify(|run| {
                    run.since = run.since.min(now);
                    run.seen = now;
                })
                .or_insert(Out {
                    since: now,
                    seen: now,
                });
        } else {
            out.remove(key);
        }
    }
    out.retain(|_, run| run.seen > now - DAY && run.seen <= now);
}

/// Carries `kept`'s runs to `now`, and names on `card` the measures out
/// three days running, on the day's first card that has one. The day is
/// kept once they are named, so a measure that turns three days later
/// that day is named the next. A day or more with no hour breaks them
/// all: the hour can't say any stayed out unseen, so it keeps them anew
/// from `now`, and the week is unjudged until a week of them is kept again
/// (#7498's round, F2). A week begun after `now`, by a clock set back,
/// begins at `now`, or it would stay unjudged past a week.
pub fn daily(card: &mut String, kept: &mut Kept, measures: &[Measure], now: i64, tz: &TimeZone) {
    if unseen(kept, now) {
        kept.out.clear();
        kept.out_from = None;
    }
    kept.out_from = Some(kept_from(kept).map_or(now, |from| from.min(now)));
    track(&mut kept.out, measures, now);
    let day = date(now, tz);
    if kept.out_told.as_deref() == Some(day.as_str()) {
        return;
    }
    let lines = named(&kept.out, measures, now, tz);
    if !lines.is_empty() {
        card.push_str(&lines);
        kept.out_told = Some(day);
    }
}

/// The count of measures judged out this hour that were out at every hour
/// `kept` judged them for a week, each with its owner, held to at most 5.
/// Until the runs have been kept a week, by when they began to be or by
/// the oldest run, it's shown unjudged, since a run can't yet be a week
/// long; two measures under one key are one run.
#[must_use]
pub fn a_week(kept: &Kept, measures: &[Measure], now: i64, tz: &TimeZone) -> Measure {
    let due = now - A_WEEK + SLACK;
    let mut out: BTreeMap<&str, String> = BTreeMap::new();
    // Runs from before a day with no hour are let go here too, since the
    // week is judged on last hour's before `daily` carries them on
    // (#7498's second round, F26).
    let gone = unseen(kept, now);
    // A worn drive stays red until it's replaced, so it would hold one of
    // the week's few for good.
    for m in measures
        .iter()
        .filter(|m| m.key != A_WEEK_KEY && m.key != wear::WORN && !gone)
    {
        let (Some(target), Some(_)) = (m.target, m.past()) else {
            continue;
        };
        let Some(run) = kept.out.get(&m.key).filter(|run| run.since <= due) else {
            continue;
        };
        out.entry(m.key.as_str()).or_insert_with(|| {
            format!(
                "{}: {} against at most {}, out since {} · {}",
                m.says,
                figure(m.now),
                figure(target),
                date(run.since, tz),
                whose(m)
            )
        });
    }
    let from = kept_from(kept).filter(|_| !gone);
    let judged = from.is_some_and(|from| from <= due);
    let count = count(out.len());
    let mut behind: Vec<String> = out.into_values().collect();
    if !judged {
        behind.push(from.map_or_else(
            || "unjudged until a week of runs is kept".to_owned(),
            |from| {
                format!(
                    "unjudged until a week of runs is kept; kept since {}",
                    date(from, tz)
                )
            },
        ));
    }
    Measure {
        key: A_WEEK_KEY.to_owned(),
        class: Class::Functional,
        says: "measures out of spec at every hour for a week".to_owned(),
        now: count,
        target: judged.then_some(A_WEEK_AT_MOST),
        owner: crate::KEEPER.to_owned(),
        behind,
    }
}

/// Whether the last hour `kept` ran a day or more before `now`: no hour
/// ran between, so no run is carried across (#7498's round, F2). It's
/// read from the hours kept, not the runs, since a lone run whose measure
/// went unread for most of a day says nothing of the hours, nor do no runs
/// at all; only with no hour kept, as from before hours were, do the runs
/// stand for them (#7498's third round, F42, F48, F54).
fn unseen(kept: &Kept, now: i64) -> bool {
    kept.red
        .iter()
        .map(|hour| hour.at)
        .max()
        .or_else(|| kept.out.values().map(|run| run.seen).max())
        .is_some_and(|at| at <= now - DAY)
}

/// Since when `kept` has kept the runs out, as far as it shows: when it
/// began to, or the oldest run's start where that's earlier.
fn kept_from(kept: &Kept) -> Option<i64> {
    let oldest = kept.out.values().map(|run| run.since).min();
    match (kept.out_from, oldest) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// The day `at` falls on where `tz` says, as `2026-11-14`.
fn date(at: i64, tz: &TimeZone) -> String {
    Timestamp::from_second(at)
        .map(|at| at.to_zoned(tz.clone()).date().to_string())
        .unwrap_or_default()
}

/// The card's lines naming each measure judged out this hour that has
/// been out three days running, with its owner, or none when no measure
/// has. Dates are the day each run began, where `tz` says. A worn drive
/// isn't named, as only replacing it moves it and no one is asked of it.
#[must_use]
pub fn named(out: &BTreeMap<String, Out>, measures: &[Measure], now: i64, tz: &TimeZone) -> String {
    let mut lines = String::new();
    let due = now - RUNNING + SLACK;
    for m in measures.iter().filter(|m| m.key != wear::WORN) {
        let (Some(target), Some(_)) = (m.target, m.past()) else {
            continue;
        };
        let Some(run) = out.get(&m.key).filter(|run| run.since <= due) else {
            continue;
        };
        let began = date(run.since, tz);
        // One line each, whatever a measure's words or its owners hold:
        // a break would start a line the card's reader takes for its own.
        let line = format!(
            "{}: {} against at most {}, out since {began}, {}",
            m.says,
            figure(m.now),
            figure(target),
            whose(m),
        );
        let _ = writeln!(lines, "  - {}", crate::card::one_line(&line));
    }
    if lines.is_empty() {
        return lines;
    }
    format!("{THREE_DAYS}\n{lines}")
}

/// The heading of the day's measures out three days running, the lines
/// under it each opening `  - `.
pub(super) const THREE_DAYS: &str = "Out of spec three days running, each with its owner:";

/// The most owners a run's line names before counting the rest: a cell
/// measure out three days running can hold every owner of a cell, and
/// one line naming them all is too long to read, as the card's claims
/// were (lines.rs; #7532's whole round, F77, F89).
const OWNERS_NAMED: usize = 3;

/// Who owns `m`, as its drag would be filed: each miss or finding by its
/// own owner, the lines of a clean or cell measure by the owners
/// `owing::by_owner` reads from them, at most
/// `OWNERS_NAMED` named and the rest counted, and any other by the
/// measure's owner.
fn whose(m: &Measure) -> String {
    let owners = by_owner(m);
    if m.class == Class::Miss {
        "each miss's owner".to_owned()
    } else if m.key == FINDINGS {
        "each finding's owner".to_owned()
    } else if owners.is_empty() {
        owner_or_none(&m.owner).to_owned()
    } else {
        let mut named: Vec<String> = owners.into_keys().collect();
        let rest = named.len().saturating_sub(OWNERS_NAMED);
        named.truncate(OWNERS_NAMED);
        if rest > 0 {
            named.push(format!("and {rest} more"));
        }
        named.join(", ")
    }
}

#[cfg(test)]
mod tests;
