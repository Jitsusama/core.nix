//! The hours a span's waste and work are summed from, kept between a
//! running daemon's passes as `series::Hours` keeps the hours of spend,
//! so a pass reads again only the hours `hour_moves` says moved.
//!
//! Each figure of `waste` used to be a statement of its own over its
//! whole span: the week's waste, thirty days' work and seven periods'
//! shares read 1,374,600 pages of a history of the laptop's size on 16
//! December. They were kept ten minutes and then read whole again, so a
//! pass every five minutes read them every second time, and between two
//! reads they said the weeks as they had been up to ten minutes before.
//!
//! A span is its whole hours, from `waste_hours`, and the ragged edges
//! either side, from the turns themselves (`waste::Span`), as it always
//! was; what's new is that an hour is summed once and kept. The rows of
//! an hour are summed here, not by the history, in one order whichever
//! road reads them: an hour read among every other and an hour read
//! again alone are the same rows by the same key, so what a kept pass
//! says is what a whole read says at that instant, to the bit. A span's
//! figure is its hours' sums added in the order of the hours, its first
//! edge before them and its last after.
//!
//! A sum made here differs in its last bits from the one the history's
//! `SUM` made of the same rows, so a figure shown, or one held against a
//! threshold, can differ from before only where it stood exactly on a
//! rounding or on the threshold. The hours kept hold each session's
//! sums for thirty days, about 7 MB on the laptop's history.

use crate::history::{History, sql as fail};
use crate::name::{Name, Names};
use crate::time::{DAY, Zone, hour_of};
use crate::waste::{ROUNDING, Span, Waste, Work};
use rusqlite::{Connection, Row};
use std::collections::{BTreeMap, HashMap};

/// An hour's rows by the key they are kept under, so an hour read alone
/// sums them in the order it does read among the rest; a turn has one
/// row for each hour, session, quest, model, kind and cause, and the
/// row's own number settles any two the key doesn't.
const HOURS: &str = "SELECT hour, session, quest, kind, cause, turns, cost, cost_cache_write,
    rebuilt_cost, cache_read, prompt FROM waste_hours WHERE hour >= ?1 AND hour < ?2
    ORDER BY hour, session, quest, model, kind, cause, rowid";

/// An edge's turns, each a row of one turn, in the order they were spent.
const EDGE: &str = "SELECT 0, session, quest, kind, cause, 1, cost, cost_cache_write,
    rebuilt_cost, cache_read, input + cache_read + cache_write FROM turns
    WHERE at >= ?1 AND at < ?2 ORDER BY at, rowid";

/// What one session's turns of an hour sum to.
#[derive(Debug, Clone, PartialEq)]
struct Session {
    id: Name,
    /// Its agent turns' quest, the last by name where they name several.
    quest: Option<Name>,
    /// Whether any of its turns were an agent's own, which alone are
    /// its work: their count, dollars, cache read, prompt and what they
    /// rebuilt after a pause.
    agent: bool,
    turns: f64,
    dollars: f64,
    read: f64,
    prompt: f64,
    paused: f64,
    /// What every kind of its turns rebuilt after a pause, and for any
    /// cause but a fresh start.
    gaps: f64,
    wasted: f64,
}

/// What one hour's turns, or an edge's, sum to.
#[derive(Debug, Clone, Default, PartialEq)]
struct Hour {
    spent: f64,
    cache_write: f64,
    rebuilt: f64,
    /// Rebuilt for any cause but a fresh start.
    wasted: f64,
    /// That by cause, and each session's sums: kept only for the hours
    /// a week's waste and thirty days' work are read from.
    causes: Vec<(Name, f64)>,
    sessions: Vec<Session>,
}

impl Hour {
    /// Adds one row of `HOURS` or `EDGE`, its session and cause too
    /// where `detail` says they're kept. `at` is where each session of
    /// this hour is among its sessions.
    fn add(
        &mut self,
        row: &Row<'_>,
        detail: bool,
        (names, at): (&mut Names, &mut HashMap<Name, usize>),
    ) -> rusqlite::Result<()> {
        let cause: Option<String> = row.get(4)?;
        let (cost, rebuilt): (f64, f64) = (row.get(6)?, row.get(8)?);
        let wasted = cause.as_deref().is_some_and(|cause| cause != "fresh");
        self.spent += cost;
        self.cache_write += row.get::<_, f64>(7)?;
        self.rebuilt += rebuilt;
        if wasted {
            self.wasted += rebuilt;
        }
        if !detail {
            return Ok(());
        }
        let paused = cause.as_deref() == Some("gap");
        if let Some(cause) = cause.filter(|_| wasted) {
            match self.causes.iter_mut().find(|(known, _)| **known == *cause) {
                Some((_, dollars)) => *dollars += rebuilt,
                None => self.causes.push((names.of(&cause), rebuilt)),
            }
        }
        let id = names.of(&row.get::<_, String>(1)?);
        let place = *at.entry(id.clone()).or_insert(self.sessions.len());
        if place == self.sessions.len() {
            self.sessions.push(Session {
                id,
                quest: None,
                agent: false,
                turns: 0.0,
                dollars: 0.0,
                read: 0.0,
                prompt: 0.0,
                paused: 0.0,
                gaps: 0.0,
                wasted: 0.0,
            });
        }
        let session = &mut self.sessions[place];
        if paused {
            session.gaps += rebuilt;
        }
        if wasted {
            session.wasted += rebuilt;
        }
        if row.get::<_, String>(3)? == "agent" {
            let quest = row.get::<_, Option<String>>(2)?;
            let quest = quest.map(|quest| names.of(&quest));
            session.agent = true;
            session.quest = session.quest.take().max(quest);
            // A count of turns is an integer, which reads as an f64
            // just as a cast would make it.
            session.turns += row.get::<_, f64>(5)?;
            session.dollars += cost;
            session.read += row.get::<_, f64>(9)?;
            session.prompt += row.get::<_, f64>(10)?;
            if paused {
                session.paused += rebuilt;
            }
        }
        Ok(())
    }
}

/// The hours of `waste_hours` from the first read on, each summed, kept
/// between a running daemon's passes.
#[derive(Debug, Default)]
pub struct Wasted {
    /// The first hour kept, the first whose sessions are, and the last
    /// move read.
    read: Option<(i64, i64, i64)>,
    hours: BTreeMap<i64, Hour>,
    names: Names,
    /// Whether nothing but today's rebuilding is asked of it
    /// (`Wasted::spend_alone`).
    alone: bool,
    /// How many times every hour was read whole, how many hours the last
    /// refresh read again, and how many edges the last figures read from
    /// the turns.
    whole: usize,
    reread: usize,
    edges: usize,
}

/// What a picture says of waste and work, each as `waste` names it.
#[derive(Debug, Default, PartialEq)]
pub struct Said {
    /// The last seven days' waste, and the last thirty days' work.
    pub waste: Waste,
    pub work: Vec<Work>,
    /// The share rebuilt in each of the eight weeks before the last
    /// seven days that spent, the latest first.
    pub before: Vec<f64>,
    /// What each session rebuilt today.
    pub rebuilt_today: HashMap<String, f64>,
    /// Each period's share rebuilt, by its id, for those that spent.
    pub rebuilt: BTreeMap<&'static str, f64>,
}

impl Wasted {
    /// One that a picture read for its spend alone takes: no waste, no
    /// work and no share rebuilt are asked of it, which a period cut one
    /// way never reads, so it keeps today's hours and no others. They
    /// were four fifths of what a whole picture read off the disk, 15,600
    /// of 19,270 pages of the Mac's history on 28 November, so a cut
    /// read from the history with no watch to ask reads a fifth of it.
    pub fn spend_alone() -> Wasted {
        Wasted {
            alone: true,
            ..Wasted::default()
        }
    }

    /// Whether it was taken for a picture read for its spend alone.
    pub(crate) fn alone(&self) -> bool {
        self.alone
    }

    /// Brings every hour from `from` on up to date with the history, and
    /// each session's sums from `detail` on: the hours that moved since
    /// the last read, or every one when none was kept from as early. As
    /// `series::Hours::refresh` does, the last move is read before the
    /// rows, and moves read inside a write not yet committed aren't kept
    /// as read, so the next refresh reads every hour again.
    fn refresh(&mut self, db: &Connection, from: i64, detail: i64) -> Result<(), String> {
        let settled = db.is_autocommit();
        let latest: i64 = db
            .query_row("SELECT COALESCE(MAX(move), 0) FROM hour_moves", [], |row| {
                row.get(0)
            })
            .map_err(fail)?;
        let kept = self.read.filter(|(first, detailed, through)| {
            *first <= from && *detailed <= detail && *through <= latest
        });
        self.read = None;
        if let Some((_, _, through)) = kept {
            let mut moved = db
                .prepare("SELECT hour FROM hour_moves WHERE move > ?1 AND hour >= ?2")
                .map_err(fail)?;
            let moved = moved
                .query_map([through, from], |row| row.get(0))
                .map_err(fail)?
                .collect::<Result<Vec<i64>, _>>()
                .map_err(fail)?;
            self.reread = moved.len();
            for hour in moved {
                match self.summed(db, (hour, hour + 1), detail)?.remove(&hour) {
                    Some(summed) => self.hours.insert(hour, summed),
                    None => self.hours.remove(&hour),
                };
            }
            self.hours = self.hours.split_off(&from);
            // An hour the work's thirty days have left keeps its sums
            // and lets its sessions go, as one read now would have none.
            for (_, hour) in self.hours.range_mut(..detail) {
                hour.causes = Vec::new();
                hour.sessions = Vec::new();
            }
            self.names.drop_unborne();
        } else {
            self.whole += 1;
            self.hours = BTreeMap::new();
            self.names.clear();
            self.hours = self.summed(db, (from, i64::MAX), detail)?;
            self.reread = self.hours.len();
        }
        self.read = settled.then_some((from, detail, latest));
        Ok(())
    }

    /// The hours from `from` to before `to`, each summed from its rows
    /// in `HOURS`' order, with each session's sums from `detail` on.
    fn summed(
        &mut self,
        db: &Connection,
        (from, to): (i64, i64),
        detail: i64,
    ) -> Result<BTreeMap<i64, Hour>, String> {
        let mut statement = db.prepare_cached(HOURS).map_err(fail)?;
        let mut rows = statement.query([from, to]).map_err(fail)?;
        let mut hours: BTreeMap<i64, Hour> = BTreeMap::new();
        let (mut last, mut at) = (i64::MIN, HashMap::new());
        while let Some(row) = rows.next().map_err(fail)? {
            let hour: i64 = row.get(0).map_err(fail)?;
            if hour != last {
                (last, at) = (hour, HashMap::new());
            }
            let summed = hours.entry(hour).or_default();
            summed
                .add(row, hour >= detail, (&mut self.names, &mut at))
                .map_err(fail)?;
        }
        Ok(hours)
    }

    /// What `history` says of waste and work at `now`, each figure over
    /// the span it always had, its hours taken from the ones kept.
    pub fn said(&mut self, history: &History, zone: &Zone, now: f64) -> Result<Said, String> {
        let today = zone.day(now);
        let held = crate::aged::held_from(history)?;
        let span = |from: f64, to: f64| Span::held(held, from, to);
        let today_s = span(zone.day_start(today), now + 1.0);
        if self.alone {
            let first = hour_of(today_s.from);
            self.refresh(&history.db, first, first)?;
            let mut reader = Reader::of(self, &history.db);
            let rebuilt_today = reader.rebuilt_by_session(&today_s)?;
            self.edges = reader.edges.len();
            return Ok(Said {
                rebuilt_today,
                ..Said::default()
            });
        }
        let week = span(zone.day_start(today - 6), now + 1.0);
        let month = span(now - 30.0 * DAY, now + 1.0);
        let before: Vec<Span> = (1..=8)
            .map(|weeks| {
                let first = today - 6 - 7 * weeks;
                span(zone.day_start(first), zone.day_start(first + 7))
            })
            .collect();
        let periods = crate::report::Period::ALL.map(|period| {
            let (from, to) = period.days(zone, now);
            let end = zone.day_start(to + 1).min(now + 1.0);
            (period.id(), span(zone.day_start(from), end))
        });
        let spans = [&today_s, &week, &month].into_iter();
        let spans = spans
            .chain(&before)
            .chain(periods.iter().map(|(_, span)| span));
        let first = spans.map(|span| hour_of(span.from)).min().unwrap_or(0);
        let detail = hour_of(week.from.min(month.from));
        self.refresh(&history.db, first, detail)?;
        let mut reader = Reader::of(self, &history.db);
        let mut said = Said {
            waste: reader.waste(&week)?,
            work: reader.work(&month)?,
            rebuilt_today: reader.rebuilt_by_session(&today_s)?,
            ..Said::default()
        };
        for week in &before {
            said.before.extend(reader.share(week)?);
        }
        for (id, period) in &periods {
            if let Some(share) = reader.share(period)? {
                said.rebuilt.insert(id, share);
            }
        }
        self.edges = reader.edges.len();
        Ok(said)
    }

    /// How many times every hour was read whole, how many hours the last
    /// refresh read again and how many edges the last figures read from
    /// the turns: what the cases count, which time nothing.
    #[cfg(test)]
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.whole, self.reread, self.edges)
    }
}

/// The figures of one instant, read from the hours kept and the edges'
/// turns, each edge read once however many spans end on it: every span
/// that runs to now ends on the hour under way.
struct Reader<'a> {
    kept: &'a Wasted,
    db: &'a Connection,
    names: Names,
    edges: Vec<((u64, u64), Hour)>,
}

impl<'a> Reader<'a> {
    fn of(kept: &'a Wasted, db: &'a Connection) -> Reader<'a> {
        Reader {
            kept,
            db,
            names: Names::default(),
            edges: Vec::new(),
        }
    }

    /// Where the turns from `from` to before `to` are among the edges
    /// read, read now if they weren't; none where the edge is empty.
    fn edge(&mut self, from: f64, to: f64) -> Result<Option<usize>, String> {
        if from >= to {
            return Ok(None);
        }
        let key = (from.to_bits(), to.to_bits());
        if let Some(at) = self.edges.iter().position(|(known, _)| *known == key) {
            return Ok(Some(at));
        }
        let mut statement = self.db.prepare_cached(EDGE).map_err(fail)?;
        let mut rows = statement.query([from, to]).map_err(fail)?;
        let (mut summed, mut at) = (Hour::default(), HashMap::new());
        while let Some(row) = rows.next().map_err(fail)? {
            summed
                .add(row, true, (&mut self.names, &mut at))
                .map_err(fail)?;
        }
        self.edges.push((key, summed));
        Ok(Some(self.edges.len() - 1))
    }

    /// A span's sums in the order they are added in: its first edge, its
    /// whole hours in their order, its last edge.
    fn over(&mut self, span: &Span) -> Result<impl Iterator<Item = &Hour>, String> {
        let first = self.edge(span.from, span.start)?;
        let last = self.edge(span.end, span.to)?;
        let edge = |at: Option<usize>| at.map(|at| &self.edges[at].1);
        let hours = self.kept.hours.range(span.first..span.last);
        Ok(edge(first)
            .into_iter()
            .chain(hours.map(|(_, hour)| hour))
            .chain(edge(last)))
    }

    /// The share of a span's spend that went on rebuilding context a
    /// session already had, or none if it spent nothing.
    fn share(&mut self, span: &Span) -> Result<Option<f64>, String> {
        let (mut spent, mut wasted) = (0.0, 0.0);
        for hour in self.over(span)? {
            spent += hour.spent;
            wasted += hour.wasted;
        }
        Ok((spent >= 1.0).then(|| wasted / spent.max(wasted)))
    }

    /// Each session's sum of `of` over a span, by its id.
    fn by_session(
        &mut self,
        span: &Span,
        of: impl Fn(&Session) -> f64,
    ) -> Result<BTreeMap<&str, f64>, String> {
        let mut sums: BTreeMap<&str, f64> = BTreeMap::new();
        for session in self.over(span)?.flat_map(|hour| &hour.sessions) {
            *sums.entry(&session.id).or_default() += of(session);
        }
        Ok(sums)
    }

    /// What each session spent rebuilding context it already had in a
    /// span, by its whole id: a session that rebuilt nothing isn't named.
    fn rebuilt_by_session(&mut self, span: &Span) -> Result<HashMap<String, f64>, String> {
        let sums = self.by_session(span, |session| session.wasted)?;
        let named = sums.into_iter().filter(|(_, dollars)| *dollars > ROUNDING);
        Ok(named
            .map(|(id, dollars)| (id.to_owned(), dollars))
            .collect())
    }

    fn waste(&mut self, span: &Span) -> Result<Waste, String> {
        let (mut spent, mut cache_write, mut rebuilt) = (0.0, 0.0, 0.0);
        let mut causes: BTreeMap<&str, f64> = BTreeMap::new();
        for hour in self.over(span)? {
            spent += hour.spent;
            cache_write += hour.cache_write;
            rebuilt += hour.rebuilt;
            for (cause, dollars) in &hour.causes {
                *causes.entry(cause).or_default() += dollars;
            }
        }
        // The largest first, and of two alike the one whose name sorts
        // first, on either road.
        let mut causes: Vec<(String, f64)> = causes
            .into_iter()
            .filter(|(_, dollars)| *dollars > ROUNDING)
            .map(|(cause, dollars)| (cause.to_owned(), dollars))
            .collect();
        causes.sort_by(|one, other| other.1.total_cmp(&one.1));
        // The session that rebuilt most after pauses, and of two alike
        // the one whose id sorts first.
        let gaps = self.by_session(span, |session| session.gaps)?;
        let worst = gaps
            .into_iter()
            .filter(|(_, dollars)| *dollars > ROUNDING)
            .reduce(|most, next| if next.1 > most.1 { next } else { most })
            .map(|(id, dollars)| (id.to_owned(), dollars));
        Ok(Waste {
            spent,
            cache_write,
            rebuilt: causes.iter().map(|cause| cause.1).sum::<f64>().min(rebuilt),
            causes,
            worst,
        })
    }

    /// Each session's work in a span, by its agent turns, in the order
    /// of the sessions' ids.
    fn work(&mut self, span: &Span) -> Result<Vec<Work>, String> {
        let mut sessions: BTreeMap<&str, Work> = BTreeMap::new();
        let agents = self.over(span)?.flat_map(|hour| &hour.sessions);
        for session in agents.filter(|session| session.agent) {
            let work = sessions.entry(&session.id).or_insert_with(|| Work {
                session: session.id.to_string(),
                quest: None,
                turns: 0.0,
                dollars: 0.0,
                per_turn: 0.0,
                cached: 0.0,
                rebuilt_after_gaps: 0.0,
            });
            let quest = session.quest.as_deref().map(str::to_owned);
            work.quest = work.quest.take().max(quest);
            work.turns += session.turns;
            work.dollars += session.dollars;
            // The cache it read and its prompt, until every hour is in.
            work.per_turn += session.read;
            work.cached += session.prompt;
            work.rebuilt_after_gaps += session.paused;
        }
        Ok(sessions
            .into_values()
            .map(|work| {
                let (read, prompt) = (work.per_turn, work.cached);
                Work {
                    per_turn: work.dollars / work.turns.max(1.0),
                    cached: if prompt > 0.0 { read / prompt } else { 0.0 },
                    ..work
                }
            })
            .collect())
    }
}

/// A span's figures read whole, with nothing kept: what the cases of
/// `waste` hold against the turns themselves.
#[cfg(test)]
pub(crate) mod whole {
    use super::*;

    /// The span from `from` to before `to`, and its hours read whole.
    fn read(history: &History, from: f64, to: f64) -> Result<(Wasted, Span), String> {
        let span = Span::held(crate::aged::held_from(history)?, from, to);
        let mut kept = Wasted::default();
        kept.refresh(&history.db, hour_of(span.from), hour_of(span.from))?;
        Ok((kept, span))
    }

    pub(crate) fn share(history: &History, from: f64, to: f64) -> Result<Option<f64>, String> {
        let (kept, span) = read(history, from, to)?;
        Reader::of(&kept, &history.db).share(&span)
    }

    pub(crate) fn waste(history: &History, from: f64, to: f64) -> Result<Waste, String> {
        let (kept, span) = read(history, from, to)?;
        Reader::of(&kept, &history.db).waste(&span)
    }

    pub(crate) fn work(history: &History, from: f64, to: f64) -> Result<Vec<Work>, String> {
        let (kept, span) = read(history, from, to)?;
        Reader::of(&kept, &history.db).work(&span)
    }

    pub(crate) fn rebuilt_by_session(
        history: &History,
        from: f64,
        to: f64,
    ) -> Result<HashMap<String, f64>, String> {
        let (kept, span) = read(history, from, to)?;
        Reader::of(&kept, &history.db).rebuilt_by_session(&span)
    }
}

#[cfg(test)]
#[path = "wasted_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "wasted_pass_tests.rs"]
mod pass_tests;
