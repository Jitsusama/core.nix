//! The burn: spend running far above what a working hour spends, found
//! minute by minute from the logs, and the minutes a running daemon keeps
//! for it between its passes.

use super::{finding, go_to};
use crate::config::Config;
use crate::findings::{Finding, Severity};
use crate::history::{History, sql as fail};
use crate::money::{dollars, whole};
use crate::picture::Picture;
use crate::stats;
use crate::time::{DAY, Zone};
use std::collections::{BTreeMap, HashMap};

/// The days of history a burn's threshold is judged on: long enough that
/// its quantile is more than the largest day of a short window.
pub const BURN_DAYS: usize = 56;

/// Each minute's spend, and the session that spent most of it.
type ByMinute = BTreeMap<i64, (f64, String)>;

/// Spend by minute from the logs, at list prices, kept between a running
/// daemon's passes. Reading eight weeks of turns again took a sixth of each
/// pass on 7 November, so the hour under way is read every time, and of the
/// hours gone only those `hour_moves`, which every turn added or forgotten
/// moves, says changed, and those that ended since the last read. Summing
/// their `turn_hours` to tell whether one had changed read those rows back
/// off the disk each pass, 22 to 61 MB on 24 November, once the machine had
/// dropped them from memory. Reading every hour gone again whenever one
/// moved or a new hour began read 2.5 GB of a 3 GB history in the first
/// minute of each hour on 10 December.
#[derive(Debug, Default)]
pub struct Minutes {
    gone: Option<Gone>,
    /// How many times the hours gone were read whole.
    whole: usize,
    /// How many of the hours gone the last read read again.
    again: usize,
}

#[derive(Debug)]
struct Gone {
    /// The hours read, from `first` to before `split`.
    first: i64,
    split: i64,
    /// The last move of any hour when they were read.
    moved: i64,
    by_minute: ByMinute,
}

impl Gone {
    /// Every hour from `first` to before `split`, read whole. `moved` is
    /// the last move read before these rows, so a turn added between the
    /// two is read again next time rather than missed.
    fn whole(history: &History, first: i64, split: i64, moved: i64) -> Result<Gone, String> {
        Ok(Gone {
            first,
            split,
            moved,
            by_minute: minutes(
                history,
                crate::time::hour_start(first),
                crate::time::hour_start(split),
            )?,
        })
    }

    /// These hours brought on to run from `first` to before `split`, and
    /// how many hours were read to do it: each hour kept that moved since
    /// `self.moved`, and each that ended since these were read. What falls
    /// before `first` goes.
    fn onward(
        mut self,
        history: &History,
        first: i64,
        split: i64,
        moved: i64,
    ) -> Result<(Gone, usize), String> {
        let mut spans: Vec<(i64, i64)> = moved_since(history, self.moved, first, self.split)?
            .into_iter()
            .map(|hour| (hour, hour + 1))
            .collect();
        let mut hours = spans.len();
        // A window moved on past all that was kept reads none before it.
        let ended = self.split.max(first);
        if ended < split {
            spans.push((ended, split));
            hours += usize::try_from(split - ended).unwrap_or(usize::MAX);
        }
        let mut by_minute = self.by_minute.split_off(&(first * 60));
        for (from, to) in spans {
            by_minute.retain(|minute, _| !(from * 60..to * 60).contains(minute));
            by_minute.extend(minutes(
                history,
                crate::time::hour_start(from),
                crate::time::hour_start(to),
            )?);
        }
        self.first = first;
        self.split = split;
        self.moved = moved;
        self.by_minute = by_minute;
        Ok((self, hours))
    }
}

impl Minutes {
    /// Spend by minute since the minute `from` falls in.
    pub fn read(&mut self, history: &History, from: f64, now: f64) -> Result<ByMinute, String> {
        let start = crate::time::minute_of(from);
        let first = crate::time::hour_of(from);
        let split = crate::time::hour_of(now);
        let moved = last_move(history)?;
        // Hours kept from as early, read no later and at no later a move,
        // are brought on. A move lower than the one kept is a history taken
        // back or brought up again under a running daemon.
        let kept = match self.gone.take() {
            Some(gone) if gone.first <= first && gone.split <= split && gone.moved <= moved => {
                let (gone, hours) = gone.onward(history, first, split, moved)?;
                self.again = hours;
                gone
            }
            _ => {
                self.whole += 1;
                self.again = 0;
                Gone::whole(history, first, split, moved)?
            }
        };
        let mut out: ByMinute = kept
            .by_minute
            .range(start..)
            .map(|(minute, spent)| (*minute, spent.clone()))
            .collect();
        out.extend(minutes(history, crate::time::hour_start(split), f64::MAX)?);
        // A write rolled back hands its moves out again, so hours read
        // inside one not yet committed are read again next time.
        self.gone = history.db.is_autocommit().then_some(kept);
        Ok(out)
    }
}

/// The last move of any hour, which every turn added to or forgotten from
/// one raises.
fn last_move(history: &History) -> Result<i64, String> {
    history
        .db
        .query_row("SELECT COALESCE(MAX(move), 0) FROM hour_moves", [], |row| {
            row.get(0)
        })
        .map_err(fail)
}

/// The hours from `first` to before `to` that moved after the move `since`.
fn moved_since(history: &History, since: i64, first: i64, to: i64) -> Result<Vec<i64>, String> {
    let mut statement = history
        .db
        .prepare("SELECT hour FROM hour_moves WHERE move > ?1 AND hour >= ?2 AND hour < ?3")
        .map_err(fail)?;
    let rows = statement
        .query_map([since, first, to], |row| row.get(0))
        .map_err(fail)?;
    rows.collect::<Result<_, _>>().map_err(fail)
}

/// Spend by minute from the logs, at list prices, from `from` to before
/// `to`, each the start of a minute. Turns are kept a week and the burn
/// is judged on eight, so a minute whose turns were let go is read from
/// what was kept of it as they went, `aged_minutes`, under no session:
/// only the last hour's sessions are ever named.
fn minutes(history: &History, from: f64, to: f64) -> Result<ByMinute, String> {
    let held = "SELECT CAST(at / 60 AS INTEGER) AS minute, session, cost FROM turns
                WHERE at >= ?1 AND at < ?2";
    let gone = if crate::aged::keeps_minutes(history)? {
        "UNION ALL SELECT minute, '', cost FROM aged_minutes
         WHERE minute >= CAST(?1 / 60 AS INTEGER) AND minute < CAST(?2 / 60 AS INTEGER)"
    } else {
        ""
    };
    let mut statement = history
        .db
        .prepare(&format!(
            "SELECT minute, session, SUM(cost) FROM ({held} {gone}) GROUP BY 1, 2"
        ))
        .map_err(fail)?;
    let rows = statement
        .query_map([from, to], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, f64>(2)?,
            ))
        })
        .map_err(fail)?;
    let mut out = ByMinute::new();
    let mut most: HashMap<i64, f64> = HashMap::new();
    for row in rows {
        let (minute, session, spent) = row.map_err(fail)?;
        let entry = out.entry(minute).or_insert((0.0, String::new()));
        entry.0 += spent;
        let top = most.entry(minute).or_insert(f64::NEG_INFINITY);
        if spent > *top {
            *top = spent;
            entry.1 = session;
        }
    }
    Ok(out)
}

/// A burn: spend running far above what a working hour spends, found by
/// CUSUM minute by minute. Its allowance is twice a working hour's rate at
/// any time of day, since agents left working overnight are work, not a
/// fault; its threshold is set so that on the last `BURN_DAYS` days it
/// would have found one once in the configured run length. It's the
/// account's spend running hot, so it's one burn a day, whichever session
/// leads it, and names the one spending most now. It's a note to look at,
/// never told: the caps say when spending fast is about to cost access.
pub fn burn(
    picture: &Picture,
    history: &History,
    config: &Config,
    minutes: &mut Minutes,
) -> Result<Vec<Finding>, String> {
    let now = picture.now;
    let from = now - stats::count(BURN_DAYS) * DAY;
    let by_minute = minutes.read(history, from, now)?;
    if by_minute.is_empty() {
        return Ok(Vec::new());
    }
    let ratio = if picture.fed {
        picture.ratios.overall.as_ref().map_or(1.0, |r| r.ratio)
    } else {
        1.0
    };
    let zone = &picture.zone;
    let today = zone.day(now);
    let working = working_hour(
        &by_minute,
        crate::time::minute_of(zone.day_start(today)),
        ratio,
    );
    if !working.is_finite() || working <= 0.0 {
        return Ok(Vec::new());
    }
    // Twice a working hour's rate, whatever the hour.
    let allowance = |_minute: i64| 2.0 * working / 60.0;
    let first = crate::time::minute_of(from);
    let last = crate::time::minute_of(now);
    let mut score = 0.0;
    let mut daily_max: BTreeMap<i64, f64> = BTreeMap::new();
    let mut last_hour: Vec<(f64, String)> = Vec::new();
    for minute in first..=last {
        let (spent, session) = by_minute
            .get(&minute)
            .cloned()
            .unwrap_or((0.0, String::new()));
        let spent = spent * ratio;
        score = f64::max(0.0, score + spent - allowance(minute));
        let day = zone.day(crate::time::minute_start(minute));
        let entry = daily_max.entry(day).or_default();
        *entry = entry.max(score);
        if minute > last - 60 {
            last_hour.push((spent, session));
        }
    }
    // Only the days since the logs began, since a day before them scores
    // nothing for want of spend rather than for spending as usual, and two
    // weeks of those would make a day of logs a burn.
    let began = by_minute
        .keys()
        .next()
        .map_or(today, |minute| zone.day(crate::time::minute_start(*minute)));
    let past: Vec<f64> = daily_max
        .iter()
        .filter(|(day, _)| **day >= began && **day < today)
        .map(|(_, max)| *max)
        .collect();
    if past.len() < 14 {
        return Ok(Vec::new());
    }
    let rate = 1.0 / config.detectors.burn_run_length_days;
    // The threshold: what the daily maximum passed on that share of days,
    // and never below a working hour.
    let threshold = stats::quantile(&past, 1.0 - rate).max(working);
    if score <= threshold {
        return Ok(Vec::new());
    }
    // The score falls slowly once spending stops, so a burn is also the
    // last hour past what it allows, from a session that spent it.
    let spent_hour: f64 = last_hour.iter().map(|(spent, _)| spent).sum();
    let allowed_hour: f64 = (last - 59..=last).map(allowance).sum();
    if spent_hour <= allowed_hour {
        return Ok(Vec::new());
    }
    let mut by_session: HashMap<&str, f64> = HashMap::new();
    for (spent, session) in &last_hour {
        if !session.is_empty() && *spent > 0.0 {
            *by_session.entry(session.as_str()).or_default() += spent;
        }
    }
    let Some(top) = by_session
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(s, _)| s.to_owned())
    else {
        return Ok(Vec::new());
    };
    Ok(vec![burn_finding(
        picture,
        history,
        config,
        &top,
        (spent_hour, working),
    )])
}

/// A working hour: the median of the hours before `before`, a minute, that
/// spent at least a dollar, at the bill's ratio to list.
fn working_hour(by_minute: &BTreeMap<i64, (f64, String)>, before: i64, ratio: f64) -> f64 {
    let mut hours: BTreeMap<i64, f64> = BTreeMap::new();
    for (minute, (spent, _)) in by_minute.range(..before) {
        *hours.entry(minute / 60).or_default() += spent * ratio;
    }
    stats::median(
        &hours
            .into_values()
            .filter(|spent| *spent >= 1.0)
            .collect::<Vec<_>>(),
    )
}

/// The burn's note: the last hour's spend against a working hour's, named
/// for the session spending most, `top`, and its quest.
fn burn_finding(
    picture: &Picture,
    history: &History,
    config: &Config,
    top: &str,
    (spent_hour, working): (f64, f64),
) -> Finding {
    let today = picture.zone.day(picture.now);
    let rate = 1.0 / config.detectors.burn_run_length_days;
    let quest = history
        .db
        .query_row(
            "SELECT quest FROM turns WHERE session = ?1 ORDER BY at DESC LIMIT 1",
            [top],
            |row| row.get::<_, Option<String>>(0),
        )
        .ok()
        .flatten();
    let title_of = quest
        .as_ref()
        .and_then(|id| picture.quests.iter().find(|q| &q.id == id))
        .map(|q| q.title.clone());
    let mut f = finding(
        format!("burn:{}", Zone::iso_day(today)),
        "burn",
        Severity::Note,
        match &title_of {
            Some(title) => format!("a burn in {title}"),
            None => "a burn".into(),
        },
        format!(
            "{} in the last hour against {} in a working hour; past what eight weeks crossed once \
             a {}.",
            dollars(spent_hour),
            dollars(working),
            if config.detectors.burn_run_length_days >= 28.0 {
                "month".to_owned()
            } else {
                format!("{} days", config.detectors.burn_run_length_days)
            }
        ),
    );
    f.badge = format!("{}/h", whole(spent_hour));
    f.note = format!("a working hour is {}", whole(working));
    f.dollars = spent_hour;
    f.surprise = -(rate.log10());
    f.session = Some(top.to_owned());
    f.quest = quest;
    f.action = go_to(picture, top);
    f
}

#[cfg(test)]
#[path = "burn_tests.rs"]
mod tests;
