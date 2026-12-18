//! When a plan's window runs out. A share is never turned into dollars,
//! so its forecast is its own climb: how fast what's used rose over the
//! last fifth of its window, an hour at the least, carried on to the
//! whole. It's said only where that comes before the window resets: a
//! window read once since it began, one that isn't rising, one last read
//! too long ago to carry on from and one that resets first say nothing.
//! On 14 December a plan's window said how much was used and when it
//! reset, and nothing of whether it would last until then. On 18
//! December budgets.json said it and no row did, so it is said three
//! ways from the one reading: whole, for a notice (`said`); short, for
//! a row's side and for Health's Budgets in Agents, which reads the
//! same words (`brief`); and as a drawer's fact, which its name leads
//! (`fact`).

use crate::caps::Cap;
use crate::history::{History, sql as fail};
use crate::picture::{CapView, next_reset};
use crate::time::{HOUR, Zone};
use crate::tokens::Level;
use serde::Serialize;

/// The least two readings lie apart for a rate to be read from them.
const APART: f64 = 10.0 * 60.0;
/// How old a window's last reading may be before nothing is carried on
/// from it: two runs missed, as the dollar cap's outlook takes it.
const STALE: f64 = 2.5 * HOUR;

/// When a window runs out, as budgets.json says it beside the window:
/// when, how pressing that is, and the words for it whole and short.
/// Each holds still from pass to pass while the moment does, said to
/// the minute as a clock is.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RunsOut {
    pub at: String,
    pub level: Level,
    pub said: String,
    /// What a row says beside its standing: "runs out about 14:58".
    pub brief: String,
    /// What a drawer says of it under a name of its own, which the
    /// vocabulary gives by this id, `runs-out` or `ran-out`, and the
    /// words after that name: "about 14:58 at this rate". The launcher's
    /// alone, so budgets.json holds none of it.
    #[serde(skip)]
    pub fact: (&'static str, String),
}

impl RunsOut {
    /// The role its words are drawn in, as the tokens warning's are by
    /// the same levels: the alert's once it's out or minutes off, the
    /// warning's while it's an hour or hours off.
    pub fn role(&self) -> &'static str {
        match self.level {
            Level::Out | Level::Minutes => "alert",
            Level::Hour | Level::Hours | Level::Unread => "warning",
        }
    }
}

/// A share of a plan's window as its feed read it, or none used once it
/// has reset since, and when it runs out at the rate it climbed, if it
/// does before it resets.
pub fn view(history: &History, cap: Cap, now: f64) -> Result<CapView, String> {
    let resets = next_reset(&cap, now);
    let window = f64::from(cap.window_hours) * HOUR;
    let began = resets.map(|next| next - window);
    let since = began.filter(|began| cap.at >= *began);
    let used = match (began, since) {
        (Some(_), None) => Some(0.0),
        _ => cap.used,
    };
    let runs_out = match (since, resets) {
        (Some(began), Some(_)) if cap.state == "refused" => {
            Some(refused_since(history, &cap, began)?)
        }
        (Some(began), Some(next)) if now - cap.at <= STALE => {
            reaches(&readings(history, &cap, began)?, window, next)
        }
        _ => None,
    };
    Ok(CapView {
        budget: String::new(),
        owner: String::new(),
        spent: 0.0,
        used,
        clock: None,
        ends_at: None,
        resets,
        runs_out,
        cap,
    })
}

/// When a window whose feed says it refuses was first read so and has
/// been at every reading since, in this window: when it ran out, which
/// its latest reading, a later one at each pass, is not.
fn refused_since(history: &History, cap: &Cap, began: f64) -> Result<f64, String> {
    let first = history.db.query_row(
        "SELECT MIN(at) FROM caps WHERE feed = ?1 AND budget = ?2 AND name = ?3
         AND at >= ?4 AND at <= ?5 AND state = 'refused' AND at > COALESCE((
             SELECT MAX(at) FROM caps WHERE feed = ?1 AND budget = ?2 AND name = ?3
             AND at >= ?4 AND at <= ?5 AND state != 'refused'), ?4 - 1)",
        rusqlite::params![cap.feed, cap.budget, cap.name, began, cap.at],
        |row| row.get::<_, Option<f64>>(0),
    );
    Ok(first.map_err(fail)?.unwrap_or(cap.at))
}

/// Each reading of a share since its window began, oldest first, as when
/// it was read and how much was used.
fn readings(history: &History, cap: &Cap, began: f64) -> Result<Vec<(f64, f64)>, String> {
    let mut statement = history
        .db
        .prepare(
            "SELECT at, used FROM caps WHERE feed = ?1 AND budget = ?2 AND name = ?3
             AND at >= ?4 AND at <= ?5 AND used IS NOT NULL ORDER BY at",
        )
        .map_err(fail)?;
    let rows = statement
        .query_map(
            rusqlite::params![cap.feed, cap.budget, cap.name, began, cap.at],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(fail)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(fail)
}

/// When a share reaches the whole of its window at the rate it climbed
/// over the last fifth of the window, an hour at the least, or since its
/// first reading where none is that old; when it was first read as all
/// used, for one that is, to the second. None where that comes at or
/// after `resets`.
fn reaches(readings: &[(f64, f64)], window: f64, resets: f64) -> Option<f64> {
    let &(at, used) = readings.last()?;
    if used >= 1.0 {
        let first = readings.iter().find(|(_, used)| *used >= 1.0);
        return first.map(|(at, _)| *at);
    }
    let over = (window / 5.0).max(HOUR);
    let aged = readings.iter().rev().find(|(then, _)| at - then >= over);
    let &(from, before) = aged.or_else(|| readings.first())?;
    if at - from < APART || used <= before {
        return None;
    }
    let reached = (at + (1.0 - used) * (at - from) / (used - before)).round();
    (reached < resets).then_some(reached)
}

/// A window's run-out in words and how pressing it is, by the time left
/// as the dollar cap's levels count it: any time past an hour is hours.
pub fn said(view: &CapView, zone: &Zone, now: f64) -> Option<RunsOut> {
    let at = view.runs_out?;
    let out = view.used.is_some_and(|used| used >= 1.0) || view.cap.state == "refused";
    let left = at - now;
    let level = [Level::Minutes, Level::Hour]
        .into_iter()
        .find(|level| left < level.under())
        .unwrap_or(Level::Hours);
    let resets = view.resets.map_or_else(String::new, |resets| {
        format!("; resets {}", zone.clock(resets, now))
    });
    let clock = zone.clock(at, now);
    // One read as out ran out then, to the minute; any other is where
    // its climb leads, which is about then and only at this rate.
    let about = format!("about {clock} at this rate");
    let (level, brief, fact) = if out {
        let brief = format!("ran out at {clock}");
        (Level::Out, brief, ("ran-out", clock))
    } else if left <= 0.0 {
        (level, format!("ran out about {clock}"), ("ran-out", about))
    } else {
        (
            level,
            format!("runs out about {clock}"),
            ("runs-out", about),
        )
    };
    let said = if out {
        format!("{brief}{resets}")
    } else {
        format!("{brief} at this rate{resets}")
    };
    Some(RunsOut {
        at: crate::time::rfc3339(at),
        level,
        said,
        brief,
        fact,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BEGAN: f64 = 1_791_976_800.0; // 2026-10-14T11:20:00Z
    const WINDOW: f64 = 5.0 * HOUR;
    const MINUTE: f64 = 60.0;

    fn reached(readings: &[(f64, f64)]) -> Option<f64> {
        reaches(readings, WINDOW, BEGAN + WINDOW).map(|at| ((at - BEGAN) / MINUTE).round())
    }

    // A share that rose two fifths in an hour and stands at three fifths
    // reaches the whole an hour on, at the rate of that last hour and not
    // of the slower hours before it.
    #[test]
    fn a_share_runs_out_at_the_rate_it_last_climbed() {
        let climbed = [
            (BEGAN, 0.0),
            (BEGAN + 120.0 * MINUTE, 0.2),
            (BEGAN + 150.0 * MINUTE, 0.35),
            (BEGAN + 180.0 * MINUTE, 0.6),
        ];
        assert_eq!(
            reached(&climbed),
            Some(240.0),
            "a share at 60% that rose 40% in its last hour didn't run out an hour on"
        );
        // Read first an hour ago or less, it climbs from its first reading.
        assert_eq!(
            reached(&climbed[2..]),
            Some(228.0),
            "a share with no reading an hour old didn't climb from its first"
        );
    }

    // Nothing is said where nothing can be: one reading, readings too
    // close to tell a rate, a share that isn't rising, and a window that
    // resets before the share reaches the whole.
    #[test]
    fn a_share_that_lasts_or_can_t_be_told_says_nothing() {
        let said: Vec<Option<f64>> = [
            vec![(BEGAN + 60.0 * MINUTE, 0.9)],
            vec![(BEGAN + 60.0 * MINUTE, 0.5), (BEGAN + 65.0 * MINUTE, 0.9)],
            vec![(BEGAN + 60.0 * MINUTE, 0.5), (BEGAN + 120.0 * MINUTE, 0.5)],
            vec![(BEGAN + 60.0 * MINUTE, 0.1), (BEGAN + 120.0 * MINUTE, 0.2)],
        ]
        .iter()
        .map(|readings| reached(readings))
        .collect();
        assert_eq!(
            said,
            [None, None, None, None],
            "a window read once, read too close, not rising or resetting first ran out"
        );
    }

    // A share read as all used ran out when it was first read so, not
    // when it was last read.
    #[test]
    fn a_share_all_used_ran_out_when_first_read_so() {
        let used = [
            (BEGAN + 60.0 * MINUTE, 0.7),
            (BEGAN + 90.0 * MINUTE, 1.0),
            (BEGAN + 120.0 * MINUTE, 1.0),
        ];
        assert_eq!(
            reached(&used),
            Some(90.0),
            "a share all used didn't run out at its first reading as all used"
        );
    }
}
