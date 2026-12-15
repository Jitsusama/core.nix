//! What each pi session spent over the spans the launcher's Agents says
//! of it: the last hour, today, this week and this month. Its today alone
//! was served, so a session's week, its month and what it was spending
//! now were said nowhere.

use super::Period;
use super::tallies::spent_of;
use crate::money::{dollars, maybe_about};
use crate::picture::Picture;
use crate::time::{HOUR, hour_of, hour_start};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// One span's spend of a session: its dollars, whether any of them was
/// estimated, and the two said as money, empty under a cent.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Figure {
    pub dollars: f64,
    pub estimated: bool,
    pub said: String,
}

impl Figure {
    fn of(spent: Option<&(f64, bool)>) -> Figure {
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

/// A session's spend over each span.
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
    let whole = |period: Period| {
        let (from, to) = period.days(&picture.zone, picture.now);
        spent_of(picture.between(from, to).iter().map(|piece| (piece, 1.0)))
    };
    let (hour, today) = (last_hour(picture), whole(Period::Today));
    let (week, month) = (whole(Period::ThisWeek), whole(Period::ThisMonth));
    let lately = spent_of(picture.pieces_week().iter().map(|piece| (piece, 1.0)));
    lately
        .iter()
        .chain(&month)
        .filter(|(_, (spent, _))| *spent >= 0.005)
        .map(|(session, _)| {
            let spans = Spans {
                hour: Figure::of(hour.get(session)),
                today: Figure::of(today.get(session)),
                week: Figure::of(week.get(session)),
                month: Figure::of(month.get(session)),
            };
            (session.clone(), spans)
        })
        .collect()
}

/// Each session's last sixty minutes. Spend is kept by the clock hour, so
/// it's this hour's whole and, of the hour before, the part of it the
/// sixty minutes reach into, as though that hour were spent evenly: an
/// estimate wherever that hour gives a cent, and said as one.
fn last_hour(picture: &Picture) -> HashMap<String, (f64, bool)> {
    let this = hour_of(picture.now);
    let part = 1.0 - (picture.now - hour_start(this)) / HOUR;
    let today = picture.zone.day(picture.now);
    let lately = picture.between(today - 1, today);
    let of = |hour: i64, part: f64| {
        spent_of(
            lately
                .iter()
                .filter(move |piece| piece.hour == hour)
                .map(move |piece| (piece, part)),
        )
    };
    let mut spent = of(this, 1.0);
    for (session, (before, estimated)) in of(this - 1, part) {
        let entry = spent.entry(session).or_insert((0.0, false));
        entry.0 += before;
        entry.1 |= estimated || (part < 1.0 && before >= 0.005);
    }
    spent
}
