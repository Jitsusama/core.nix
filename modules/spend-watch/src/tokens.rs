//! When the tokens run out: the one warning, written into status.json for
//! the shell to raise, of when a cap that refuses the account is reached at
//! the last hour's rate, and when it's back under.
//!
//! A cap like the proxy's is enforced by a job that runs about hourly. It
//! counts the week's spend, and at the first run that finds it at the cap,
//! the account is refused until a later run finds it back under. So the
//! tokens run out at a run, never between, and the warning names that run.
//! The count a run makes trails the bill by some hours and catches up in
//! jumps: on 31 October its rises from run to run were -$106, $360, $160,
//! -$79, $524, $212 and then $584, refusing at 10:02, at about twice the
//! hour's rate. So each run ahead is taken to rise by the larger of the
//! hour's rate less what rolls out of the week and the largest rise of the
//! last six runs, and the warning names the soonest run that could refuse.
//!
//! The levels are by the time left, since what Joel can do (claim a raise,
//! pause the session spending most) takes minutes, and a run is an hour
//! apart: under four hours ("hours"), time to slow down; under an hour
//! ("hour"), the next run or the one after; under fifteen minutes
//! ("minutes"), the next run; and refused ("out"). Each level reached is a
//! new notice, and nothing else is: a level is left only once the time
//! left passes its own bound by half an hour, so a rate that wavers can't
//! raise it again and again.
//!
//! A cap limits one budget, so its rate, what rolls out of it, the
//! session spending most and a refusal are all that budget's alone: a
//! team's token spending fast says nothing of Joel's own cap.

use crate::budgets::Budgets;
use crate::caps::Cap;
use crate::history::{History, sql as fail};
use crate::money::whole;
use crate::time::{HOUR, Zone, hour_of, hour_start};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    // Ordered from the most pressing, so the lesser of two is the sooner.
    Out,
    Minutes,
    Hour,
    Hours,
    /// The cap couldn't be read lately, while its count stands close:
    /// said in the row, never raised as a notice.
    Unread,
}

impl Level {
    /// The time left under which a level holds, in seconds.
    fn under(self) -> f64 {
        match self {
            Level::Out => 0.0,
            Level::Minutes => 15.0 * 60.0,
            Level::Hour => HOUR,
            Level::Hours | Level::Unread => 4.0 * HOUR,
        }
    }
}

/// How much past a level's own bound the time left must rise before the
/// level is left, so it isn't raised again by a rate that wavers.
const LEAVE: f64 = 30.0 * 60.0;
/// How old the cap's reading may be before it's taken as not read: two
/// runs missed.
const STALE: f64 = 2.5 * HOUR;
/// How much of the cap its count must stand at now before a stale
/// reading is said.
const UNREAD_FROM: f64 = 0.75;
/// How many runs ahead are looked at for the cap to be reached, or left.
const AHEAD: usize = 7 * 24;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quiet {
    pub title: String,
    pub value: String,
    pub context: String,
    pub hint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Act {
    /// spends, to see what spends; pause, to pause a session.
    pub kind: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tokens {
    pub level: Level,
    /// Whether it's pressing enough to show over what Joel is doing.
    pub now: bool,
    pub title: String,
    pub value: String,
    pub context: String,
    pub hint: String,
    pub quiet: Quiet,
    pub actions: Vec<Act>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
    /// When the tokens run out, or ran out; for tests and the replay.
    #[serde(skip)]
    pub runs_out: Option<f64>,
    /// When it's back under, if spending stops when it runs out.
    #[serde(skip)]
    pub back: Option<f64>,
    /// The key of the cap it speaks for, whose own notices it replaces.
    #[serde(skip)]
    pub cap: String,
    /// The key of that cap's row as the spend collection lists it, so the
    /// launcher's Tokens row opens the same drawer rather than one of its
    /// own (X0G8U9, 2026-11-08).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub row: String,
}

/// What the outlook is worked out from, read from the history.
#[derive(Debug, Clone, PartialEq)]
pub struct Inputs {
    pub cap: Cap,
    /// Spent over the last hour, in dollars.
    pub rate: f64,
    /// What rolls out of the cap's window in each hour from now on, the
    /// first being the hour now.
    pub rolling: Vec<f64>,
    /// The session that spent most over the last hour, and its quest.
    pub top: Option<(String, Option<String>)>,
    /// How much the cap's count rose at each of its last runs.
    pub rises: Vec<f64>,
    /// When a provider last refused a session for being over a cap, if
    /// that's since the cap's reading and the session hasn't spent since.
    pub refused: Option<f64>,
    /// Whose count the cap's reading is, as its feed's label names it, so
    /// the figure says where it's from: the feed's name until the daemon
    /// gives the label.
    pub counter: String,
    /// Where the cap's count stands now, once its reading is stale and
    /// while its feed's bill is read: the reading, with what its budget
    /// was billed since and without what has left its window since, or a
    /// period's bill since its reset. The reading itself otherwise.
    pub stands: f64,
}

impl Inputs {
    /// Holds the count no lower than the cap's own row under Budgets
    /// draws it. The count takes the whole of the feed's bill, where the
    /// row scales the bill to the cap's share of it and falls back on
    /// the logs, so the row can say more: a cap the row puts near isn't
    /// then taken as far. A replay has no rows, and judges by the count.
    pub fn at_least(&mut self, rows: &[crate::picture::CapView]) {
        let own = rows.iter().find(|row| {
            row.cap.feed == self.cap.feed
                && row.cap.budget == self.cap.budget
                && row.cap.name == self.cap.name
        });
        if let Some(row) = own {
            self.stands = self.stands.max(row.spent);
        }
    }
}

/// What a cap is read against: the budget it limits, and every budget's
/// word on which that is.
struct Capped<'a> {
    budgets: &'a Budgets,
    budget: String,
}

impl Capped<'_> {
    fn is(&self, budget: &str) -> bool {
        budget == self.budget
    }

    /// Whether a turn on a provider, under what its log said, drew on it.
    fn spent_by(&self, provider: &str, logged: Option<&str>) -> bool {
        let budget = self.budgets.of_turn(provider, logged);
        self.is(budget.as_deref().unwrap_or(&self.budgets.default))
    }
}

/// The last refusal since the cap's reading that its session hasn't got
/// past, of a session drawing on the cap's budget as it was refused: the
/// tokens have run out whatever the forecast says, since the cap's next
/// reading is up to an hour off.
fn refused(history: &History, capped: &Capped, cap: &Cap, now: f64) -> Result<Option<f64>, String> {
    let mut statement = history
        .db
        .prepare(
            "SELECT r.at, (SELECT t.provider FROM turns t WHERE t.session = r.session
                 AND t.at <= r.at ORDER BY t.at DESC LIMIT 1),
             (SELECT t.budget FROM turns t WHERE t.session = r.session
                 AND t.at <= r.at ORDER BY t.at DESC LIMIT 1)
             FROM refusals r WHERE r.at > ?1 AND r.at <= ?2
             AND NOT EXISTS (SELECT 1 FROM turns t WHERE t.session = r.session
             AND t.at > r.at AND t.at <= ?2)",
        )
        .map_err(fail)?;
    let rows = statement
        .query_map(rusqlite::params![cap.at, now], |row| {
            Ok((
                row.get::<_, f64>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(fail)?;
    let mut last: Option<f64> = None;
    for row in rows {
        let (at, provider, logged) = row.map_err(fail)?;
        if capped.spent_by(provider.as_deref().unwrap_or(""), logged.as_deref()) {
            last = Some(last.map_or(at, |last| last.max(at)));
        }
    }
    Ok(last)
}

/// How many of the cap's last runs its rises are read from.
const RISES: i64 = 6;

/// How the cap's count rose from run to run over its last runs, a run an
/// hour, each its last reading, as they stood at `now`.
fn rises(history: &History, cap: &Cap, now: f64) -> Result<Vec<f64>, String> {
    let mut statement = history
        .db
        .prepare(
            "SELECT spent FROM caps c WHERE feed = ?1 AND budget = ?2 AND name = ?3
             AND at <= ?4 AND at > ?5
             AND at = (SELECT MAX(at) FROM caps d WHERE d.feed = c.feed
             AND d.budget = c.budget AND d.name = c.name
             AND CAST(d.at / 3600 AS INTEGER) = CAST(c.at / 3600 AS INTEGER) AND d.at <= ?4)
             ORDER BY at",
        )
        .map_err(fail)?;
    let since = now - HOUR * (crate::stats::count(usize::try_from(RISES).unwrap_or(6)) + 1.0);
    let counts = statement
        .query_map(
            rusqlite::params![cap.feed, cap.budget, cap.name, now, since],
            |row| row.get::<_, f64>(0),
        )
        .map_err(fail)?
        .collect::<Result<Vec<f64>, _>>()
        .map_err(fail)?;
    Ok(counts.windows(2).map(|pair| pair[1] - pair[0]).collect())
}

/// The cap to watch: the one with an allowance over the longest window,
/// since it's the one a refusal lasts longest under.
fn watched(caps: Vec<Cap>) -> Option<Cap> {
    caps.into_iter()
        .filter(|cap| cap.allowance.is_some_and(|allowance| allowance > 0.0))
        .max_by_key(|cap| cap.window_hours)
}

/// What a source billed the cap's budget in each hour from `from` to
/// `to`.
fn billed(
    history: &History,
    capped: &Capped,
    source: &str,
    from: i64,
    to: i64,
) -> Result<Vec<f64>, String> {
    let mut out = vec![0.0; usize::try_from(to - from).unwrap_or(0)];
    let mut statement = history
        .db
        .prepare(
            "SELECT hour, feed, budget, SUM(dollars) FROM billed WHERE source = ?1
             AND hour >= ?2 AND hour < ?3 GROUP BY hour, feed, budget",
        )
        .map_err(fail)?;
    let rows = statement
        .query_map(rusqlite::params![source, from, to], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, f64>(3)?,
            ))
        })
        .map_err(fail)?;
    for row in rows {
        let (hour, feed, budget, dollars) = row.map_err(fail)?;
        if !capped.is(&capped.budgets.of_record(&feed, &budget)) {
            continue;
        }
        if let Some(slot) = usize::try_from(hour - from)
            .ok()
            .and_then(|i| out.get_mut(i))
        {
            *slot += dollars;
        }
    }
    Ok(out)
}

/// Whether a cap's feed is reading its bill at `now`, so a count moved
/// by that bill can be believed: its warehouse stands fine, its meter
/// does where it has one, and the feed read some source within `STALE`.
/// A feed signed out, failing or gone bills nothing while a week still
/// rolls out, so a count moved by its bill could only fall while the
/// spend went on.
fn billing(history: &History, cap: &Cap, now: f64) -> Result<bool, String> {
    let mut statement = history
        .db
        .prepare(
            "SELECT source, state FROM health WHERE feed = ?1
             AND source IN ('warehouse', 'meter')",
        )
        .map_err(fail)?;
    let stand = statement
        .query_map([&cap.feed], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(fail)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(fail)?;
    let fine = stand.iter().any(|(source, _)| source == "warehouse")
        && stand.iter().all(|(_, state)| state == "fine");
    if !fine {
        return Ok(false);
    }
    let newest: Option<f64> = history
        .db
        .query_row(
            "SELECT MAX(at) FROM reads WHERE feed = ?1",
            [&cap.feed],
            |row| row.get(0),
        )
        .map_err(fail)?;
    Ok(newest.is_some_and(|at| now - at <= STALE))
}

/// Where a stale reading's count stands at `now`. A period that has
/// reset since the reading counts afresh: what its budget was billed
/// from the reset on. Else it's the reading, with what its budget was
/// billed in the hours wholly after it and, for a window that rolls,
/// without what the warehouse billed it in the hours that have left the
/// window since; never less than nothing. Each hour since is billed by
/// whichever of the warehouse and the meter says more, since the
/// warehouse's newest hours come late.
///
/// Its hours and its reset are those of the cap's row under Budgets
/// (`picture.rs`, `spent_now`); its bill isn't. This takes the whole of
/// the budget's bill by its feed, as the runs ahead do, where the row
/// scales the bill to the cap's share of it and falls back on the logs:
/// so the two figures can part, either way.
fn stands(history: &History, capped: &Capped, cap: &Cap, now: f64) -> Result<f64, String> {
    let hour = hour_of(now);
    let since = |from: i64| -> Result<f64, String> {
        let settled = billed(history, capped, "warehouse", from, hour + 1)?;
        let metered = billed(history, capped, "meter", from, hour + 1)?;
        Ok(settled
            .iter()
            .zip(&metered)
            .map(|(settled, metered)| settled.max(*metered))
            .sum())
    };
    let length = f64::from(cap.window_hours) * HOUR;
    let reset = crate::picture::next_reset(cap, now)
        .map(|next| next - length)
        .filter(|start| cap.at < *start);
    if let Some(start) = reset {
        return since(hour_of(start));
    }
    let after = hour_of(cap.at) + 1;
    let left: f64 = if cap.resets.is_none() {
        let window = i64::from(cap.window_hours);
        billed(
            history,
            capped,
            "warehouse",
            after - window,
            hour - window + 1,
        )?
        .iter()
        .sum()
    } else {
        0.0
    };
    Ok((cap.spent + since(after)? - left).max(0.0))
}

/// The session that spent most of the cap's budget over the last hour,
/// and its quest.
fn top(
    history: &History,
    capped: &Capped,
    hour: i64,
) -> Result<Option<(String, Option<String>)>, String> {
    let mut statement = history
        .db
        .prepare(
            "SELECT session, quest, provider, budget, SUM(cost) FROM turn_hours
             WHERE hour >= ?1 AND hour <= ?2 GROUP BY session, quest, provider, budget",
        )
        .map_err(fail)?;
    let rows = statement
        .query_map([hour - 1, hour], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, f64>(4)?,
            ))
        })
        .map_err(fail)?;
    let mut spent: std::collections::BTreeMap<String, (f64, Option<String>)> =
        std::collections::BTreeMap::new();
    for row in rows {
        let (session, quest, provider, logged, cost) = row.map_err(fail)?;
        if capped.spent_by(&provider, logged.as_deref()) {
            let entry = spent.entry(session).or_insert((0.0, None));
            entry.0 += cost;
            entry.1 = entry.1.take().or(quest);
        }
    }
    Ok(spent
        .into_iter()
        .max_by(|one, other| one.1.0.total_cmp(&other.1.0))
        .map(|(session, (_, quest))| (session, quest)))
}

/// How the last hour's rate is read: live, from the meter's hour so far
/// and the part of the hour before it still within the last sixty
/// minutes; or as a replay of a time gone by, from the last whole hour's
/// bill, since the meter's hour is kept only as it last stood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rate {
    Live,
    Replay,
}

/// What the history says, as it stood at `now` when replaying.
pub fn read(
    history: &History,
    budgets: &Budgets,
    now: f64,
    rate: Rate,
) -> Result<Option<Inputs>, String> {
    let caps = match rate {
        Rate::Live => crate::caps::latest(history)?,
        Rate::Replay => crate::caps::latest(history)?
            .into_iter()
            .filter_map(|cap| crate::caps::earlier_at(history, &cap, now).ok().flatten())
            .collect(),
    };
    let Some(cap) = watched(caps) else {
        return Ok(None);
    };
    let capped = Capped {
        budgets,
        budget: budgets.of_record(&cap.feed, &cap.budget),
    };
    let billed = |source: &str, from: i64, to: i64| billed(history, &capped, source, from, to);
    let hour = hour_of(now);
    let into = (now - hour_start(hour)) / HOUR;
    let rate = match rate {
        Rate::Live => {
            let meter = billed("meter", hour - 1, hour + 1)?;
            let before = if meter[0] > 0.0 {
                meter[0]
            } else {
                billed("warehouse", hour - 1, hour)?[0]
            };
            meter[1] + before * (1.0 - into)
        }
        Rate::Replay => {
            let last = billed("warehouse", hour - 1, hour)?[0];
            if last > 0.0 {
                last
            } else {
                billed("meter", hour - 1, hour)?[0]
            }
        }
    };
    let window = i64::from(cap.window_hours);
    let rolling = billed(
        "warehouse",
        hour - window,
        hour - window + i64::try_from(AHEAD).unwrap_or(0) + 1,
    )?;
    let top = top(history, &capped, hour)?;
    let rises = rises(history, &cap, now)?;
    let refused = refused(history, &capped, &cap, now)?;
    let counter = cap.feed.clone();
    let stands = if now - cap.at > STALE && billing(history, &cap, now)? {
        stands(history, &capped, &cap, now)?
    } else {
        cap.spent
    };
    Ok(Some(Inputs {
        cap,
        rate,
        rolling,
        top,
        rises,
        refused,
        counter,
        stands,
    }))
}

/// Where the count stands at each run from the cap's reading on: the
/// reading, then each run an hour after the one before, moved by the
/// larger of the rate less what rolls out in the hour it ends in and the
/// largest recent rise; after the run `stop`, nothing more is spent and
/// only what rolls out moves it.
fn counts(inputs: &Inputs, now: f64, stop: Option<usize>) -> Vec<(f64, f64)> {
    let cap = &inputs.cap;
    let mut count = cap.spent;
    let mut out = vec![(cap.at, count)];
    for run in 1..=AHEAD {
        let at = cap.at + HOUR * crate::stats::count(run);
        let rolled = usize::try_from(hour_of(at) - hour_of(now))
            .ok()
            .and_then(|k| inputs.rolling.get(k))
            .copied()
            .unwrap_or(0.0);
        let rise = if stop.is_some_and(|stop| run > stop) {
            -rolled
        } else {
            inputs
                .rises
                .iter()
                .copied()
                .fold(inputs.rate - rolled, f64::max)
        };
        count = (count + rise).max(0.0);
        out.push((at, count));
    }
    out
}

fn minutes(seconds: f64) -> String {
    let hours = seconds / HOUR;
    if hours >= 1.5 {
        format!("About {} Hours", hours.round())
    } else if hours >= 0.75 {
        "About an Hour".into()
    } else if seconds < 5.0 * 60.0 {
        // Not a count ticking to nothing, since the run comes when it does.
        "Under 5 Min".into()
    } else {
        let five = (seconds / 60.0 / 5.0).round() * 5.0;
        format!("About {five} Min")
    }
}

/// The start of the keys of the watched cap's findings, which the warning
/// speaks for.
#[must_use]
pub fn key(inputs: &Inputs) -> String {
    // A feed's cap is its feed's whatever the default budget is.
    format!(
        "cap:{}:{}:",
        crate::caps::owner(&inputs.cap, ""),
        inputs.cap.name
    )
}

/// The key the spend collection gives its cap's row (`collection.rs`,
/// `cap_line`), which differs from `key`: a row is one cap's, whoever's.
fn row(inputs: &Inputs) -> String {
    format!("cap:{}", inputs.cap.name)
}

/// What Joel can do: see what spends, and pause the session spending most.
fn acts(inputs: &Inputs) -> Vec<Act> {
    let mut acts = vec![Act {
        kind: "spends".into(),
        name: "See What Spends".into(),
        session: None,
        quest: None,
    }];
    if let Some((session, quest)) = &inputs.top {
        let short = quest
            .as_deref()
            .and_then(|quest| quest.rsplit('-').next())
            .unwrap_or("the session spending most");
        acts.push(Act {
            kind: "pause".into(),
            name: format!("Pause {short}"),
            session: Some(session.clone()),
            quest: quest.clone(),
        });
    }
    acts
}

/// Said in the row while the cap's reading is too old to project from.
fn unread(inputs: &Inputs, zone: &Zone, now: f64) -> Tokens {
    let since = format!("can't be read since {}", zone.clock(inputs.cap.at, now));
    Tokens {
        level: Level::Unread,
        now: false,
        title: "Tokens Can't Be Read".into(),
        value: String::new(),
        context: since.clone(),
        hint: format!("Tokens {since}"),
        quiet: Quiet {
            title: "Tokens Can't Be Read".into(),
            value: String::new(),
            context: since.clone(),
            hint: format!("Tokens {since}"),
            unread: Some(since.clone()),
        },
        actions: acts(inputs),
        unread: Some(since),
        runs_out: None,
        back: None,
        cap: key(inputs),
        row: row(inputs),
    }
}

/// The level for the time left, keeping one said before until the time
/// left rises past its own bound by half an hour, so a wavering rate
/// doesn't raise it again.
fn level(left: f64, before: Option<Level>) -> Option<Level> {
    let fresh = [Level::Minutes, Level::Hour, Level::Hours]
        .into_iter()
        .find(|level| left < level.under());
    let held = before
        .filter(|held| matches!(held, Level::Minutes | Level::Hour | Level::Hours))
        .filter(|held| left < held.under() + LEAVE);
    match (fresh, held) {
        (Some(fresh), Some(held)) => Some(fresh.min(held)),
        (fresh, held) => fresh.or(held),
    }
}

/// The outlook now, given the level said before, if any.
#[must_use]
pub fn outlook(inputs: &Inputs, before: Option<Level>, zone: &Zone, now: f64) -> Option<Tokens> {
    let cap = &inputs.cap;
    let allowance = cap.allowance?;
    let used = cap.spent / allowance;
    // The figure is the provider's own count at its last run, which is
    // what it refuses by, so it says whose count it is and when it ran:
    // anything else, such as its calendar-week meter, counts differently.
    let by = format!("by {}'s {} count", inputs.counter, zone.clock(cap.at, now));
    let count = format!("{} of {} {by}", whole(cap.spent), whole(allowance));
    let percent = format!("{:.0}% {by}", used * 100.0);
    let read_over = cap.state == "refused" || cap.spent >= allowance;
    let over = read_over || inputs.refused.is_some();
    if !over && now - cap.at > STALE {
        // A reading this old is judged by where its count stands now: a
        // feed's job may write no count for an account clear of its cap,
        // so the reading says nothing of a week that rolled out since.
        // Where the feed's bill isn't read either, that is the reading.
        let near = inputs.stands / allowance >= UNREAD_FROM;
        return near.then(|| unread(inputs, zone, now));
    }
    // The run at which it's reached, and the first after it and after now
    // back under if nothing more is spent from then. A refusal the cap's
    // reading doesn't show yet came from the run the forecast says, or
    // failing that the last run so far.
    let ahead = counts(inputs, now, None);
    let forecast = ahead
        .iter()
        .position(|&(at, count)| at > cap.at && count >= allowance);
    let reached = if read_over {
        Some(0)
    } else if over {
        forecast
            .filter(|&run| ahead[run].0 <= now + HOUR)
            .or_else(|| ahead.iter().rposition(|&(at, _)| at <= now))
    } else {
        forecast
    }?;
    let runs_out = inputs.refused.unwrap_or(ahead[reached].0);
    let back = counts(inputs, now, Some(reached))
        .into_iter()
        .skip(reached + 1)
        .find(|&(at, count)| at > now && count < allowance)
        .map(|(at, _)| at);
    let left = (runs_out - now).max(0.0);
    let level = if over {
        Level::Out
    } else {
        level(left, before)?
    };
    let resets = back.map_or_else(String::new, |at| format!("resets {}", zone.clock(at, now)));
    // The notice's summary, so it says the reset too.
    let then = back.map_or_else(String::new, |at| {
        format!("; they reset at {}", zone.clock(at, now))
    });
    let (title, hint) = if over {
        ("Tokens Ran Out".to_owned(), format!("Tokens ran out{then}"))
    } else {
        (
            format!("Tokens Run Out in {}", minutes(left)),
            format!(
                "Tokens run out in {} at this rate{then}",
                minutes(left).to_lowercase()
            ),
        )
    };
    let rate = if over {
        count
    } else {
        format!("{count} · {} an hour", whole(inputs.rate))
    };
    let quiet_rate = percent;
    Some(Tokens {
        level,
        now: matches!(level, Level::Out | Level::Minutes),
        title: title.clone(),
        value: resets.clone(),
        context: rate,
        hint: hint.clone(),
        quiet: Quiet {
            title,
            value: resets,
            context: quiet_rate,
            hint,
            unread: None,
        },
        actions: acts(inputs),
        unread: None,
        runs_out: Some(runs_out),
        back,
        cap: key(inputs),
        row: row(inputs),
    })
}

/// What the warning said from one instant of a replay until its words
/// changed: its level, hint and context, or nothing where it had nothing
/// to say.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Said {
    pub at: f64,
    pub level: Option<Level>,
    pub hint: Option<String>,
    pub context: Option<String>,
}

/// What the warning would have said every five minutes from `from` to
/// `to`, as the history stood each time, one a change of words.
pub fn replay(
    history: &History,
    budgets: &Budgets,
    zone: &Zone,
    from: f64,
    to: f64,
) -> Result<Vec<Said>, String> {
    let mut changes: Vec<Said> = Vec::new();
    let mut before = None;
    let mut at = from;
    while at <= to {
        let tokens = read(history, budgets, at, Rate::Replay)?
            .and_then(|inputs| outlook(&inputs, before, zone, at));
        before = tokens.as_ref().map(|tokens| tokens.level);
        let said = Said {
            at,
            level: before,
            hint: tokens.as_ref().map(|tokens| tokens.hint.clone()),
            context: tokens.as_ref().map(|tokens| tokens.context.clone()),
        };
        let same = changes.last().is_some_and(|last| {
            (&last.level, &last.hint, &last.context) == (&said.level, &said.hint, &said.context)
        });
        if !same {
            changes.push(said);
        }
        at += 300.0;
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A reading on Sat 31 Oct 2026 at 05:02:34 in Toronto, and two minutes on.
    const AT: f64 = 1_793_437_354.0;
    const NOW: f64 = AT + 120.0;

    fn toronto() -> Zone {
        Zone::named("America/Toronto").expect("a zone")
    }

    fn cap(spent: f64, at: f64, state: &str) -> Cap {
        Cap {
            feed: "proxy".into(),
            budget: String::new(),
            name: "weekly".into(),
            label: "Week".into(),
            unit: crate::caps::Unit::Dollars,
            allowance: Some(15_000.0),
            window_hours: 168,
            spent,
            warn: 0.9,
            fallback: None,
            state: state.into(),
            ends: None,
            ends_known: false,
            resets: None,
            used: None,
            at,
        }
    }

    fn inputs(spent: f64, rate: f64, rolled: f64) -> Inputs {
        Inputs {
            cap: cap(spent, AT, "ok"),
            rate,
            rolling: vec![rolled; AHEAD + 1],
            top: Some(("01a19269".into(), Some("QEST-20261025-5FWIUS".into()))),
            rises: Vec::new(),
            refused: None,
            counter: "the AI proxy".into(),
            stands: spent,
        }
    }

    // The Tokens row opens the drawer of its cap's row in the spend
    // collection, so it names that row by the key the collection gives it.
    #[test]
    fn the_outlook_names_its_caps_row() {
        let given = inputs(14_560.0, 300.0, 0.0);
        let tokens = outlook(&given, None, &toronto(), NOW).unwrap();
        assert_eq!(tokens.row, "cap:weekly");
        let unread = unread(&given, &toronto(), NOW);
        assert_eq!(unread.row, "cap:weekly");
    }

    #[test]
    fn a_refusal_is_out_whatever_the_forecast_says() {
        // The forecast says the run at 06:02, but a session was refused at
        // 05:30: out now, and back once what's counted at 06:02 rolls out.
        let mut given = inputs(14_800.0, 300.0, 400.0);
        given.rolling[1] = 0.0;
        given.refused = Some(AT + 1680.0);
        let now = AT + 1800.0;
        let tokens = outlook(&given, Some(Level::Hour), &toronto(), now).unwrap();
        assert_eq!(tokens.level, Level::Out);
        assert_eq!(tokens.title, "Tokens Ran Out");
        assert_eq!(tokens.runs_out, Some(AT + 1680.0));
        assert_eq!(tokens.back, Some(AT + 2.0 * HOUR));
        assert_eq!(tokens.value, "resets 07:02");
        // With nothing forecast to reach it, back at the first run after.
        let mut early = inputs(13_000.0, 300.0, 200.0);
        early.refused = Some(AT + 1680.0);
        let tokens = outlook(&early, None, &toronto(), now).unwrap();
        assert_eq!(tokens.back, Some(AT + HOUR));
    }

    #[test]
    fn under_five_minutes_it_says_under() {
        let tokens = outlook(&inputs(14_800.0, 300.0, 0.0), None, &toronto(), AT + 3420.0);
        assert_eq!(tokens.unwrap().title, "Tokens Run Out in Under 5 Min");
    }

    #[test]
    fn a_count_that_rose_in_a_jump_lately_is_taken_to_again() {
        // $440 left at $300 an hour would be the second run, but the count
        // rose $524 at a run lately, so it could be the first.
        let mut given = inputs(14_560.0, 300.0, 0.0);
        let later = outlook(&given, None, &toronto(), NOW).unwrap();
        assert_eq!(later.runs_out, Some(AT + 2.0 * HOUR));
        given.rises = vec![360.0, -79.0, 524.0, 212.0];
        let sooner = outlook(&given, None, &toronto(), NOW).unwrap();
        assert_eq!(sooner.runs_out, Some(AT + HOUR));
        assert_eq!(sooner.level, Level::Hour);
    }

    #[test]
    fn a_cap_far_off_says_nothing() {
        assert_eq!(
            outlook(&inputs(10_000.0, 300.0, 0.0), None, &toronto(), NOW),
            None
        );
    }

    #[test]
    fn it_names_the_run_the_cap_is_reached_at() {
        // $1,200 left at $300 an hour less $0 rolling out: the fourth run.
        let tokens = outlook(&inputs(13_800.0, 300.0, 0.0), None, &toronto(), NOW).unwrap();
        assert_eq!(tokens.level, Level::Hours);
        assert_eq!(tokens.runs_out, Some(AT + 4.0 * HOUR));
        assert_eq!(tokens.title, "Tokens Run Out in About 4 Hours");
        assert_eq!(tokens.hint, "Tokens run out in about 4 hours at this rate");
        assert_eq!(
            tokens.context,
            "$13,800 of $15,000 by the AI proxy's 05:02 count · $300 an hour"
        );
        assert_eq!(tokens.quiet.context, "92% by the AI proxy's 05:02 count");
        assert!(!tokens.now, "four hours off shouldn't press now");
    }

    #[test]
    fn what_rolls_out_slows_it() {
        // $1,200 left at $300 an hour less $100 rolling out: the sixth run.
        let tokens = outlook(&inputs(13_800.0, 300.0, 100.0), None, &toronto(), NOW);
        assert_eq!(tokens, None, "six hours off is past the first level");
        let tokens = outlook(&inputs(14_200.0, 300.0, 100.0), None, &toronto(), NOW).unwrap();
        assert_eq!(tokens.runs_out, Some(AT + 4.0 * HOUR));
        // Spending stopped then, $100 rolls out by the first run after.
        assert_eq!(tokens.back, Some(AT + 5.0 * HOUR));
        assert_eq!(tokens.value, "resets 10:02");
        assert_eq!(
            tokens.hint,
            "Tokens run out in about 4 hours at this rate; they reset at 10:02"
        );
    }

    #[test]
    fn the_next_run_is_pressing() {
        let now = AT + HOUR - 600.0;
        let tokens = outlook(&inputs(14_800.0, 300.0, 0.0), None, &toronto(), now).unwrap();
        assert_eq!(tokens.level, Level::Minutes);
        assert!(tokens.now, "ten minutes off should press now");
        assert_eq!(tokens.title, "Tokens Run Out in About 10 Min");
        assert_eq!(tokens.actions[1].name, "Pause 5FWIUS");
        assert_eq!(tokens.actions[1].session.as_deref(), Some("01a19269"));
    }

    #[test]
    fn a_wavering_rate_keeps_the_level_it_reached() {
        // Under an hour left, then a lull puts it at the second run, 70
        // minutes off: still "hour", since it's not yet past 90 minutes.
        let given = inputs(14_850.0, 75.0, 0.0);
        let now = AT + 3000.0;
        let fresh = outlook(&given, None, &toronto(), now).unwrap();
        assert_eq!(fresh.level, Level::Hours);
        let held = outlook(&given, Some(Level::Hour), &toronto(), now).unwrap();
        assert_eq!(held.level, Level::Hour);
        // 110 minutes off is past it, so it's left.
        let left = outlook(&given, Some(Level::Hour), &toronto(), AT + 600.0).unwrap();
        assert_eq!(left.level, Level::Hours);
        // And "hours" holds a little past four hours: the fifth run, 4 h 20
        // min off.
        let far = inputs(13_740.0, 300.0, 0.0);
        assert_eq!(outlook(&far, None, &toronto(), AT + 2400.0), None);
        let kept = outlook(&far, Some(Level::Hours), &toronto(), AT + 2400.0).unwrap();
        assert_eq!(kept.level, Level::Hours);
    }

    #[test]
    fn refused_it_says_when_it_is_back() {
        let mut given = inputs(15_144.0, 300.0, 200.0);
        given.cap.state = "refused".into();
        let tokens = outlook(&given, None, &toronto(), NOW).unwrap();
        assert_eq!(tokens.level, Level::Out);
        assert!(tokens.now, "a refusal should press now");
        assert_eq!(tokens.title, "Tokens Ran Out");
        assert_eq!(tokens.back, Some(AT + HOUR));
        assert_eq!(tokens.hint, "Tokens ran out; they reset at 06:02");
    }

    #[test]
    fn a_reading_gone_stale_near_the_cap_is_said_in_the_row() {
        let tokens = outlook(
            &inputs(14_000.0, 300.0, 0.0),
            None,
            &toronto(),
            AT + 3.0 * HOUR,
        )
        .unwrap();
        assert_eq!(tokens.level, Level::Unread);
        assert_eq!(tokens.unread.as_deref(), Some("can't be read since 05:02"));
        assert_eq!(tokens.quiet.unread, tokens.unread);
        assert!(!tokens.now, "a stale reading shouldn't press now");
        assert_eq!(
            outlook(
                &inputs(9_000.0, 300.0, 0.0),
                None,
                &toronto(),
                AT + 3.0 * HOUR
            ),
            None
        );
    }

    // A feed's job may write no count for an account clear of its cap, so
    // a reading goes days old while the week it counted rolls out: on 11
    // December 2026 a reading five days old at 83% of the cap was said
    // as not read, over a count standing at 24% of it.
    #[test]
    fn a_stale_reading_is_judged_by_where_its_count_stands_now() {
        let days = AT + 5.0 * 24.0 * HOUR;
        let rolled = Inputs {
            stands: 3_600.0,
            ..inputs(12_400.0, 30.0, 0.0)
        };
        assert_eq!(
            outlook(&rolled, None, &toronto(), days),
            None,
            "a count far under its cap now was said as not read"
        );
        let risen = Inputs {
            stands: 12_000.0,
            ..inputs(9_000.0, 30.0, 0.0)
        };
        assert_eq!(
            outlook(&risen, None, &toronto(), days).map(|tokens| tokens.level),
            Some(Level::Unread),
            "a count risen near its cap since a far reading wasn't said as not read"
        );
        let at = Inputs {
            stands: 11_250.0,
            ..inputs(9_000.0, 30.0, 0.0)
        };
        assert_eq!(
            outlook(&at, None, &toronto(), days).map(|tokens| tokens.level),
            Some(Level::Unread),
            "a count at three quarters of its cap wasn't said as not read"
        );
    }

    /// The cap's row under Budgets, or another cap's, standing at `spent`.
    fn row(name: &str, spent: f64) -> crate::picture::CapView {
        crate::picture::CapView {
            cap: Cap {
                name: name.into(),
                ..cap(0.0, AT, "ok")
            },
            budget: String::new(),
            owner: String::new(),
            spent,
            used: None,
            clock: None,
            ends_at: None,
            resets: None,
        }
    }

    // The count takes the feed's whole bill, so where the cap counts less
    // than its budget is billed and a week rolls out, it falls further
    // than the cap's row under Budgets: 65% beside a row at 77.5%.
    #[test]
    fn a_stale_count_stands_no_lower_than_its_row_under_budgets() {
        let days = AT + 5.0 * 24.0 * HOUR;
        let stood = |rows: &[crate::picture::CapView]| {
            let mut given = Inputs {
                stands: 9_750.0,
                ..inputs(13_500.0, 30.0, 0.0)
            };
            given.at_least(rows);
            let level = outlook(&given, None, &toronto(), days).map(|tokens| tokens.level);
            (given.stands, level)
        };
        let (stands, level) = stood(&[row("premium", 14_000.0), row("weekly", 11_625.0)]);
        assert!(
            (stands - 11_625.0).abs() < 1e-9,
            "beside its row at 11625, the count stands at {stands}"
        );
        assert_eq!(
            level,
            Some(Level::Unread),
            "a cap its own row puts at 77.5% wasn't said as not read"
        );
        for (what, rows) in [
            ("a row under it", vec![row("weekly", 2_000.0)]),
            ("another cap's row over it", vec![row("premium", 14_000.0)]),
            ("no row", Vec::new()),
        ] {
            let (stands, level) = stood(&rows);
            assert!(
                (stands - 9_750.0).abs() < 1e-9,
                "beside {what}, the count stands at {stands}, not 9750"
            );
            assert_eq!(
                level, None,
                "beside {what}, a count at 65% was said as not read"
            );
        }
    }

    /// The columns a cap's reading had before budgets.
    const CAPS: &str = "(feed, name, at, label, allowance, window_hours, spent, warn, \
        fallback, state, ends, ends_known, resets)";

    // The meter's hour, what rolls out and a refusal, each only the cap's
    // own budget's: a team's token billed beside it and refused says
    // nothing of it.
    #[test]
    fn it_reads_the_meter_and_what_rolls_out() {
        let history = History::memory();
        history
            .db
            .execute_batch(&format!(
                "INSERT INTO caps {CAPS} VALUES ('proxy', 'weekly', {AT}, 'weekly cap', 15000,
                 168, 14000, 0.9, NULL, 'ok', NULL, 0, NULL);
                 INSERT INTO caps {CAPS} VALUES ('proxy', 'premium', {AT}, 'premium day', 1000,
                 24, 0, 0.5, NULL, 'ok', NULL, 0, NULL);"
            ))
            .unwrap();
        let hour = hour_of(AT);
        let now = hour_start(hour) + 1800.0;
        let bill = |source: &str, hour: i64, dollars: f64, budget: &str| {
            history
                .db
                .execute(
                    "INSERT INTO billed VALUES ('proxy', ?1, ?2, 'pi', 'm', 'v', 's', 'a', 't',
                     0, 0, 0, 0, ?3, 0, 0, ?4)",
                    rusqlite::params![source, hour, dollars, budget],
                )
                .unwrap();
        };
        bill("meter", hour, 150.0, "");
        bill("meter", hour - 1, 240.0, "");
        bill("warehouse", hour - 168, 90.0, "");
        bill("meter", hour, 1000.0, "delta");
        bill("warehouse", hour - 168, 1000.0, "delta");
        history
            .db
            .execute_batch(&format!(
                "INSERT INTO refusals VALUES ('gone', {r}, 'm', 'over your weekly cap');
                 INSERT INTO refusals VALUES ('back', {r}, 'm', 'over your weekly cap');
                 INSERT INTO refusals VALUES ('team', {t}, 'm', 'over your weekly cap');",
                r = AT + 600.0,
                t = AT + 1200.0,
            ))
            .unwrap();
        let turn = |session: &str, at: f64, budget: Option<&str>| {
            history
                .db
                .execute(
                    "INSERT INTO turns (session, at, hour, model, provider, kind, input, output,
                     cache_read, cache_write, cache_write_long, cost, cost_cache_write,
                     cost_output, rebuilt, rebuilt_cost, budget) VALUES
                     (?1, ?2, 0, 'm', 'p', 'k', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, ?3)",
                    rusqlite::params![session, at, budget],
                )
                .unwrap_or_else(|error| panic!("a turn: {error}"));
        };
        turn("back", AT + 900.0, None);
        turn("team", AT + 300.0, Some("delta"));
        let read = read(&history, &Budgets::implicit(), now, Rate::Live)
            .unwrap()
            .unwrap();
        // One session got past its refusal and one didn't: out.
        assert_eq!(read.refused, Some(AT + 600.0));
        assert_eq!(read.cap.name, "weekly");
        // The half hour so far and the later half of the hour before.
        assert!(
            (read.rate - 270.0).abs() < 1e-9,
            "rate {}, not 270",
            read.rate
        );
        assert!(
            (read.rolling[0] - 90.0).abs() < 1e-9,
            "rolling out {}, not 90",
            read.rolling[0]
        );
        // The reading is of this hour, so it stands as it was read.
        assert!(
            (read.stands - 14_000.0).abs() < 1e-9,
            "a fresh reading stands at {}, not 14000",
            read.stands
        );
    }

    // A stale reading stands with what its own budget was billed in the
    // hours wholly after it, each by whichever of the warehouse and the
    // meter says more, and without what left its window in those hours.
    #[test]
    fn a_stale_reading_stands_with_what_came_and_went_since() {
        let history = History::memory();
        history
            .db
            .execute_batch(&format!(
                "INSERT INTO caps {CAPS} VALUES ('proxy', 'weekly', {AT}, 'weekly cap', 15000,
                 168, 14000, 0.9, NULL, 'ok', NULL, 0, NULL);"
            ))
            .unwrap();
        let read_hour = hour_of(AT);
        let hour = read_hour + 72;
        let bill = |source: &str, hour: i64, dollars: f64, budget: &str| {
            bill(&history, source, hour, dollars, budget);
        };
        // The reading's own hour is the reading's, coming or going.
        bill("warehouse", read_hour, 5_000.0, "");
        bill("warehouse", read_hour - 168, 5_000.0, "");
        // Since: an hour both have, where the warehouse says more; one
        // only the meter has yet; and the hour now, where both say and
        // the meter says more.
        bill("warehouse", read_hour + 1, 200.0, "");
        bill("meter", read_hour + 1, 50.0, "");
        bill("meter", hour - 1, 70.0, "");
        bill("warehouse", hour, 10.0, "");
        bill("meter", hour, 30.0, "");
        // Gone from the week since: its first and its last hour to leave.
        bill("warehouse", read_hour + 1 - 168, 9_000.0, "");
        bill("warehouse", hour - 168, 1_000.0, "");
        // Still in the week, and another budget's: neither moves it.
        bill("warehouse", hour + 1 - 168, 700.0, "");
        bill("warehouse", read_hour + 2, 4_000.0, "delta");
        let now = hour_start(hour) + 1800.0;
        feed(&history, "fine", "fine", now - 60.0);
        let read = read(&history, &Budgets::implicit(), now, Rate::Live)
            .unwrap()
            .unwrap();
        // 14,000 and 200, 70 and 30 since, less 9,000 and 1,000 gone.
        assert!(
            (read.stands - 4_300.0).abs() < 1e-9,
            "a stale reading stands at {}, not 4300",
            read.stands
        );
        assert_eq!(
            outlook(&read, None, &toronto(), now),
            None,
            "a reading at 93% of a cap its count is now at 29% of was said as not read"
        );
    }

    /// A row of a source's bill for an hour, to a budget.
    fn bill(history: &History, source: &str, hour: i64, dollars: f64, budget: &str) {
        history
            .db
            .execute(
                "INSERT INTO billed VALUES ('proxy', ?1, ?2, 'pi', 'm', 'v', 's', 'a', 't',
                 0, 0, 0, 0, ?3, 0, 0, ?4)",
                rusqlite::params![source, hour, dollars, budget],
            )
            .unwrap();
    }

    /// How the feed's bill is read: how its warehouse and its meter each
    /// stand, and when it last read a source.
    fn feed(history: &History, warehouse: &str, meter: &str, read: f64) {
        history
            .db
            .execute_batch(&format!(
                "INSERT INTO health VALUES
                 ('proxy', 'warehouse', '{warehouse}', '', NULL, {read}, {read});
                 INSERT INTO health VALUES ('proxy', 'meter', '{meter}', '', NULL, {read}, {read});
                 INSERT INTO reads VALUES ('proxy', 'caps', {read}, 0, 0, '');"
            ))
            .unwrap();
    }

    /// A week's cap read at 13,000 of 15,000, and a day on: nothing billed
    /// since, while 2,400 has left the week.
    fn quiet_since() -> (History, f64) {
        let history = History::memory();
        history
            .db
            .execute_batch(&format!(
                "INSERT INTO caps {CAPS} VALUES ('proxy', 'weekly', {AT}, 'weekly cap', 15000,
                 168, 13000, 0.9, NULL, 'ok', NULL, 0, NULL);"
            ))
            .unwrap();
        let hour = hour_of(AT) + 24;
        bill(&history, "warehouse", hour - 168, 2_400.0, "");
        (history, hour_start(hour) + 1800.0)
    }

    // A feed signed out, failing or gone bills nothing while the week
    // still rolls out, so a count moved by its bill could only fall while
    // the spend went on: the reading stands as it was read, and the row
    // says it can't be read.
    #[test]
    fn a_stale_reading_stands_as_read_where_its_feeds_bill_is_not_read() {
        let stood = |sources: Option<(&str, &str)>, read_ago: f64| {
            let (history, now) = quiet_since();
            if let Some((warehouse, meter)) = sources {
                feed(&history, warehouse, meter, now - read_ago);
            }
            let read = read(&history, &Budgets::implicit(), now, Rate::Live)
                .unwrap()
                .unwrap();
            let level = outlook(&read, None, &toronto(), now).map(|tokens| tokens.level);
            (read.stands, level)
        };
        for (what, sources, read_ago) in [
            ("signed out", Some(("signed-out", "fine")), 60.0),
            ("failing", Some(("error", "fine")), 60.0),
            ("stalled", Some(("stalled", "fine")), 60.0),
            ("metering nothing", Some(("fine", "error")), 60.0),
            ("read three hours ago", Some(("fine", "fine")), 3.0 * HOUR),
            ("never heard from", None, 0.0),
        ] {
            let (stands, level) = stood(sources, read_ago);
            assert!(
                (stands - 13_000.0).abs() < 1e-9,
                "with its feed {what}, a reading stands at {stands}, not 13000"
            );
            assert_eq!(
                level,
                Some(Level::Unread),
                "with its feed {what}, a reading at 87% wasn't said as not read"
            );
        }
        let (stands, level) = stood(Some(("fine", "fine")), 60.0);
        assert!(
            (stands - 10_600.0).abs() < 1e-9,
            "with its feed's bill read, a reading stands at {stands}, not 10600"
        );
        assert_eq!(
            level, None,
            "a count at 71% of its cap by a bill that's read was said as not read"
        );
    }

    // A period's cap that has reset since its reading counts afresh: it
    // stands at what was billed since the reset, as its row under Budgets
    // does, and not at the old period's count with all since.
    #[test]
    fn a_period_reset_since_its_reading_stands_at_its_bill_since() {
        let history = History::memory();
        let reset_hour = hour_of(AT) + 2;
        history
            .db
            .execute_batch(&format!(
                "INSERT INTO caps {CAPS} VALUES ('proxy', 'monthly', {AT}, 'month', 15000,
                 720, 14000, 0.9, NULL, 'ok', NULL, 0, {resets});",
                resets = hour_start(reset_hour),
            ))
            .unwrap();
        let hour = reset_hour + 30;
        // The hour before the reset is the old period's.
        bill(&history, "warehouse", reset_hour - 1, 500.0, "");
        bill(&history, "warehouse", reset_hour, 300.0, "");
        bill(&history, "meter", hour, 40.0, "");
        let now = hour_start(hour) + 1800.0;
        feed(&history, "fine", "fine", now - 60.0);
        let read = read(&history, &Budgets::implicit(), now, Rate::Live)
            .unwrap()
            .unwrap();
        assert!(
            (read.stands - 340.0).abs() < 1e-9,
            "a period reset since its reading stands at {}, not 340",
            read.stands
        );
        assert_eq!(
            outlook(&read, None, &toronto(), now),
            None,
            "a period that began again at nothing was said as not read"
        );
    }
}
