//! What each pi session spent over the spans the launcher's Agents says
//! of it: the last hour, today, this week and this month. Its today alone
//! was served, so a session's week, its month and what it was spending
//! now were said nowhere. And what each quest's sessions spent over the
//! same spans: a cell outlives its sessions, so read by its newest
//! session's id alone a cell alive for weeks said its hour, its week
//! and its month as one figure on the day that session began.

use super::Period;
use super::tallies::{By, its_quest, its_session, spent_by};
use crate::money::{dollars, maybe_about};
use crate::picture::Picture;
use crate::time::{HOUR, hour_of, hour_start};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// One span's spend of a session or of a quest: its dollars, whether any of them was
/// estimated, and the two said as money, empty under a cent.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Figure {
    pub dollars: f64,
    pub estimated: bool,
    pub said: String,
}

impl Figure {
    pub(super) fn of(spent: Option<&(f64, bool)>) -> Figure {
        let (amount, estimated) = spent.copied().unwrap_or_default();
        let said = if amount < 0.005 {
            String::new()
        } else {
            maybe_about(dollars(amount), estimated)
        };
        Figure {
            dollars: amount,
            estimated,
            said,
        }
    }
}

/// What the day's model calls cost, whole, as today's row says it in
/// words: every piece of today's, whoever spent it.
pub fn spent_today(picture: &Picture) -> Figure {
    let (from, to) = Period::Today.days(&picture.zone, picture.now);
    let pieces = picture.between(from, to);
    let spent = (
        crate::series::total(pieces),
        crate::series::estimated(pieces),
    );
    Figure::of(Some(&spent))
}

/// A session's spend over each span, or a quest's.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Spans {
    /// The last sixty minutes.
    pub hour: Figure,
    pub today: Figure,
    /// Since Monday.
    pub week: Figure,
    /// Since the month's first day.
    pub month: Figure,
}

/// What each pi session that spent a cent or more this month, or in
/// the last seven days, spent over each span, by its whole id. Named
/// for the seven days alone, a session that spent earlier in the month
/// was left out, so a reader that sums a network's or a machine's
/// month couldn't tell it from one that spent nothing and said no
/// month while it held one (the agents daemon's word of 15 December).
/// The seven days stay, for a month's first days: they reach into the
/// month before. An older session is left out: the collection is
/// written whole each pass.
pub fn spans_by_session(picture: &Picture) -> BTreeMap<String, Spans> {
    spans_by(picture, its_session)
}

/// What each quest that spent a cent or more this month, or in the
/// last seven days, spent over each span, by its whole id: the sum of
/// what each session spent while on that quest, with the runs it
/// started then, whatever the sessions' ids or machines. It is the
/// quest's own spend, none of a quest under it. Spend on no quest is
/// no quest's: a turn is on the quest its log last named, and until it
/// names one on the quest whose workspace it began in, or on none. A
/// run's agent is on the quest its own log names, else on its
/// session's, as `its_quest` says, by the clock hour: a session that
/// changed quests inside the hour it started a run in can have the run
/// on the one it had left.
pub fn spans_by_quest(picture: &Picture) -> BTreeMap<String, Spans> {
    spans_by(picture, its_quest)
}

/// The spans of each one `by` names that spent a cent or more this
/// month or in the last seven days.
fn spans_by(picture: &Picture, by: By) -> BTreeMap<String, Spans> {
    let whole = |period: Period| {
        let (from, to) = period.days(&picture.zone, picture.now);
        let pieces = picture.between(from, to);
        spent_by(pieces.iter().map(|piece| (piece, 1.0)), by)
    };
    let (hour, today) = (last_hour(picture, by), whole(Period::Today));
    let (week, month) = (whole(Period::ThisWeek), whole(Period::ThisMonth));
    let lately = spent_by(picture.pieces_week().iter().map(|piece| (piece, 1.0)), by);
    lately
        .iter()
        .chain(&month)
        .filter(|(_, (spent, _))| *spent >= 0.005)
        .map(|(whose, _)| {
            let spans = Spans {
                hour: Figure::of(hour.get(whose)),
                today: Figure::of(today.get(whose)),
                week: Figure::of(week.get(whose)),
                month: Figure::of(month.get(whose)),
            };
            (whose.clone(), spans)
        })
        .collect()
}

/// The last sixty minutes of each one `by` names. Spend is kept by the clock hour, so
/// it's this hour's whole and, of the hour before, the part of it the
/// sixty minutes reach into, as though that hour were spent evenly: an
/// estimate wherever that hour gives a cent, and said as one.
fn last_hour(picture: &Picture, by: By) -> HashMap<String, (f64, bool)> {
    let this = hour_of(picture.now);
    let part = 1.0 - (picture.now - hour_start(this)) / HOUR;
    let today = picture.zone.day(picture.now);
    let lately = picture.between(today - 1, today);
    let of = |hour: i64, part: f64| {
        spent_by(
            lately
                .iter()
                .filter(move |piece| piece.hour == hour)
                .map(move |piece| (piece, part)),
            by,
        )
    };
    let mut spent = of(this, 1.0);
    for (whose, (before, estimated)) in of(this - 1, part) {
        let entry = spent.entry(whose).or_insert((0.0, false));
        entry.0 += before;
        entry.1 |= estimated || (part < 1.0 && before >= 0.005);
    }
    spent
}
