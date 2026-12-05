//! A finding whose owner isn't on it, once its owner has had the time to
//! answer, goes back to its subject's hub as a need, to the holder of
//! that subject who holds the fewest findings, rather than as a line to
//! the orchestrator, which made the orchestrator every late finding's
//! funnel. The node names a hub for each subject a
//! cell declares, read through subject-hubs, which pain-points reads them
//! through too; a finding whose key and axis take in every word of a
//! subject is that subject's. Each holder is given it once; one no hub
//! stands for, or with no live holder left to give it to, is told to the
//! orchestrator as before. Only cells this machine's mesh runs count as
//! live, since those are the cells cadence's message reaches. Each need is
//! kept as one line in the mesh's day file, in the harness's shape, as
//! subject-hubs keeps every sender's.

use std::collections::{BTreeMap, BTreeSet};

pub use subject_hubs::{Hub, Need, keep, listed, socket};
use subject_hubs::{taking, words};

use super::Entry;
use crate::DAY;
use crate::owe::{beats_an_outside_time, filed_by_a_session};

/// A late finding put to a hub: whose it was, the subject it went by, and
/// the holder it went to through which hub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Put {
    pub key: String,
    pub words: Vec<String>,
    pub hub: String,
    pub fit: String,
}

/// One finding of a line for the orchestrator, as Joel's order ranks it:
/// its key, and its owner while no hub round has moved it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Part {
    pub key: String,
    pub owner: Option<String>,
}

/// A line for the orchestrator of findings no hub took: what it says,
/// each finding it's of that Joel's order may rank it by, which is
/// one, or for the hour's red count each red line, or none for a must a
/// session filed itself, and how many findings its words count, which
/// is those and each such must among them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Late {
    pub parts: Vec<Part>,
    pub counts: usize,
    pub text: String,
}

/// The hub whose subject `entry` is of, standing while its cell does,
/// and the holder it names that `takes` work and hasn't had it, nor
/// holds it now, holding the fewest of `held`:
/// the subject of most words first, then the order the node names, so
/// `crashes:chrome` takes a chrome crash before `crashes` does.
fn holder_for<'a>(
    entry: &Entry,
    hubs: &'a [Hub],
    stands: &impl Fn(&str) -> bool,
    takes: &impl Fn(&str) -> bool,
    held: &BTreeMap<String, usize>,
) -> Option<(&'a Hub, &'a str, Vec<String>)> {
    let mut said = words(&entry.key);
    said.extend(words(&entry.axis));
    let had = |f: &str| entry.owner.as_deref() == Some(f) || entry.put_to.iter().any(|p| p == f);
    taking(&said, hubs, stands)
        .into_iter()
        .find_map(|(hub, subject)| {
            let fit = hub
                .fits
                .iter()
                .filter(|f| !had(f) && takes(f))
                .min_by_key(|f| held.get(f.as_str()).copied().unwrap_or_default())?;
            Some((hub, fit.as_str(), subject))
        })
}

/// Puts each open finding not yet put or told whose owner isn't on it at
/// `now`, once its time to answer has passed, to its subject's hub: its
/// holder takes it with a day to answer and is told with the day's
/// findings. One whose owner is on it stays with them however long it's
/// open, since Joel's order says what they take first, not a date (4
/// December); only a must's outside time, once passed, says it whatever,
/// as past that time rather than not on it. One said late whose owner is
/// back on it is said again should they leave it, so `late` reads as the
/// last day's word on them.
/// A hub `stands` by its cell, which passes nothing on, so a cell that
/// runs will do; only a holder that `takes` work is given it.
/// Those no hub takes are marked late and given back as the
/// orchestrator's lines, as before. A finding put to a hub whose holder
/// isn't on it either goes to the next holder that hasn't had it, and
/// once each has, to the orchestrator.
pub fn put_late(
    ledger: &mut [Entry],
    hubs: &[Hub],
    stands: impl Fn(&str) -> bool,
    takes: impl Fn(&str) -> bool,
    answers: impl Fn(&str) -> bool,
    now: i64,
) -> (Vec<Put>, Vec<Late>) {
    let mut held: BTreeMap<String, usize> = BTreeMap::new();
    for owner in ledger
        .iter()
        .filter(|e| e.open)
        .filter_map(|e| e.owner.clone())
    {
        *held.entry(owner).or_default() += 1;
    }
    for entry in ledger
        .iter_mut()
        .filter(|e| e.open && e.late && !past_outside(e, now) && on_it(e, &answers))
    {
        entry.late = false;
    }
    let mut put = Vec::new();
    let mut lines = Vec::new();
    let mut drags: BTreeSet<String> = BTreeSet::new();
    let mut dragged = 0;
    let mut red = Late::default();
    for entry in ledger
        .iter_mut()
        .filter(|e| sayable(e, now) && answer_by(e) < now && unsaid(e, &answers, now))
    {
        // A must its owner filed stays its owner's, so it's only ever late.
        let found = if entry.kind.is_none() {
            holder_for(entry, hubs, &stands, &takes, &held)
        } else {
            None
        };
        if let Some((hub, fit, words)) = found {
            if let Some(before) = entry.owner.as_ref().and_then(|o| held.get_mut(o)) {
                *before = before.saturating_sub(1);
            }
            *held.entry(fit.to_owned()).or_default() += 1;
            put.push(Put {
                key: entry.key.clone(),
                words,
                hub: hub.cell.clone(),
                fit: fit.to_owned(),
            });
            if let Some(owner) = entry.owner.take()
                && !entry.put_to.contains(&owner)
            {
                entry.put_to.push(owner);
            }
            entry.put_to.push(fit.to_owned());
            entry.owner = Some(fit.to_owned());
            entry.hub = Some(hub.subject.clone());
            entry.due = now + DAY;
            entry.told = None;
            continue;
        }
        entry.late = true;
        entry.said_past = past_outside(entry, now).then_some(entry.due);
        // The hour files every measure past its target, so its red lines
        // go late together; each is said as one count, which would
        // otherwise crowd the day's worse and better off its note. Which
        // keep a line each is listed once, at the hour's `owing::red`.
        if entry.red {
            dragged += 1;
            drags.insert(owner_said(entry.owner.as_deref()));
            red.parts.extend(ranked_by(entry));
            continue;
        }
        lines.push(said_late(entry));
    }
    if dragged > 0 {
        let with: Vec<String> = drags.into_iter().collect();
        red.counts = dragged;
        red.text = format!(
            "Not on it: {dragged} of the hour's red lines asked of their owners, with {}",
            with.join(", ")
        );
        lines.push(red);
    }
    (put, lines)
}

/// The orchestrator's line for `entry`, gone late with no hub to take it:
/// past its outside time, should it be, else not on it.
fn said_late(entry: &Entry) -> Late {
    let said = if entry.said_past.is_some() {
        "Past its outside time"
    } else {
        "Not on it"
    };
    Late {
        parts: ranked_by(entry).into_iter().collect(),
        counts: 1,
        text: format!(
            "{said}: {}, open since {}, with {}",
            entry.words,
            entry.first,
            owner_said(entry.owner.as_deref())
        ),
    }
}

/// What Joel's order ranks `entry` by: its key, and its owner while no
/// hub round has moved it. Once one has, its owner is a holder a hub
/// chose by load, as each it was put to before may be, and the ledger
/// can't tell which of them, if any, it first was with, so its key alone
/// ranks it. A must a session filed itself is ranked by nothing, as that
/// session chose its key and its owner, and could so choose its rank.
fn ranked_by(entry: &Entry) -> Option<Part> {
    (!filed_by_a_session(entry)).then(|| Part {
        key: entry.key.clone(),
        owner: entry.owner.clone().filter(|_| entry.put_to.is_empty()),
    })
}

/// Whether `entry` may go on at `now`, to a hub or the orchestrator: it's
/// open, and not back with its figure in, which waits only on its owner's
/// word of the fix, which it was asked for, so it goes to nobody else;
/// nor waiting only on the change its owner named going live here, which
/// is the switch's to do.
fn sayable(entry: &Entry, now: i64) -> bool {
    entry.open && entry.back.is_none() && !entry.shown.awaits_switch(now)
}

/// Says each open must in `ledger` past its outside time at `now` that
/// hasn't been said so, as [`put_late`] says it, judging no one's work:
/// the one time the day reads by the clock, so it's said on a day nobody
/// is at work too, and nothing else is.
pub fn past_outside_alone(ledger: &mut [Entry], now: i64) -> Vec<Late> {
    let mut lines = Vec::new();
    for entry in ledger
        .iter_mut()
        .filter(|e| sayable(e, now) && past_outside(e, now) && e.said_past != Some(e.due))
    {
        entry.late = true;
        entry.said_past = Some(entry.due);
        lines.push(said_late(entry));
    }
    lines
}

/// When `entry`'s owner was to have answered by: its window, or for a
/// must with an outside time, a day from its filing, should that come
/// first, so an owner not on it is said before the time it must beat.
fn answer_by(entry: &Entry) -> i64 {
    if beats_an_outside_time(entry) {
        entry.due.min(entry.last_to + DAY)
    } else {
        entry.due
    }
}

/// Whether `entry` has news for the orchestrator at `now` it hasn't had:
/// a must's outside time passed, said once, or else its owner not on it,
/// said once each time they leave it.
fn unsaid(entry: &Entry, answers: &impl Fn(&str) -> bool, now: i64) -> bool {
    if past_outside(entry, now) {
        entry.said_past != Some(entry.due)
    } else {
        !entry.late && !on_it(entry, answers)
    }
}

/// Whether `entry` is a must whose outside time has passed at `now`.
fn past_outside(entry: &Entry, now: i64) -> bool {
    beats_an_outside_time(entry) && entry.due < now
}

/// Whether `entry`'s owner, or the holder it was put to, is on it: their
/// session `answers`, by taking turns. Joel's lanes each work the most
/// important thing they hold until it lands, then the next (4 December),
/// so one held by a session at work waits its turn in that order, and one
/// held by none, or by a session gone, or quiet half a day, isn't on it.
/// No reply is read for it, as most asks have none the hour reads.
fn on_it(entry: &Entry, answers: &impl Fn(&str) -> bool) -> bool {
    entry.owner.as_deref().is_some_and(answers)
}

/// A late line's owner as its note says it: an owner is a peer's word, so
/// only one in an address's letters is said, never one carrying words.
fn owner_said(owner: Option<&str>) -> String {
    match owner {
        None => "no owner".to_owned(),
        Some(o) if !o.is_empty() && o.bytes().all(|b| b.is_ascii_alphanumeric()) => o.to_owned(),
        Some(_) => "an owner that reads as no address".to_owned(),
    }
}

/// Each of `put` as the need the mesh keeps, asked by `asker` at `at_ms`
/// in a realm of `cells`.
#[must_use]
pub fn needs(put: &[Put], asker: &str, at_ms: i64, cells: usize) -> Vec<Need> {
    put.iter()
        .enumerate()
        .map(|(n, p)| Need::put(asker, n, at_ms, p.words.clone(), (&p.hub, &p.fit), cells))
        .collect()
}

#[cfg(test)]
mod tests;
