//! Every dollar in a window, as pieces: an hour, a tool, a model, a
//! session and what it served, its dollars and where they came from. Every
//! cut (by quest, model, agent, day) is a sum of these, so every report
//! agrees with every other.
//!
//! The best figure for an hour, in order:
//!
//! - a feed's warehouse, once it has settled the hour: exact by tool and
//!   model, and by session when it gives the split;
//! - a feed's live meter: billed to the cent, but only by model, so the
//!   hour's split across sessions follows the logs' shares;
//! - pi's logs priced at list, times each model's ratio of bill to list
//!   learned while there was a bill: an estimate, and said so;
//! - pi's logs at list prices, where no feed has ever billed anything.
//!
//! A session the warehouse bills that no log here and no run knows is
//! "elsewhere": another machine, a one-shot run that keeps no log.
//!
//! An agent's session is its own agent: a run's (a council's reviewer, a
//! judge) is shown as that run's work, under the session that started it
//! and in its quest, at the hours its log has turns in, and the run's own
//! total counts only what no log of it covers; a swarm's is its kind's,
//! named by its session.
//!
//! Every piece draws on a budget (budgets.rs): a turn's provider's, else
//! its log's, else, for a run's agent whose log says none, the budget its
//! session drew on at that hour by its log, else the default. Each
//! budget's hour is priced on its own: a feed's bill for a budget is
//! shared only among that budget's pieces, a budget no feed bills is
//! estimated from pi's logs, and a plan's turns cost nothing more
//! than its price, their list prices kept as what they're worth.

use crate::budgets::Budgets;
use crate::estimate::Ratios;

use crate::history::{History, sql as fail};
use crate::name::{Name, Names};
use rusqlite::Connection;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::LazyLock;

/// The tool every piece from pi's logs is.
static PI: LazyLock<Name> = LazyLock::new(|| Name::from("pi"));
/// What a meter's figure past pi's is: other tools' on its model.
static OTHER: LazyLock<Name> = LazyLock::new(|| Name::from("other"));
/// The session and kind of pi's spend no log here knows.
static ELSEWHERE: LazyLock<Name> = LazyLock::new(|| Name::from(crate::config::ELSEWHERE));
/// The kind of a session's own turns.
static AGENT: LazyLock<Name> = LazyLock::new(|| Name::from("agent"));

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Source {
    Warehouse,
    Meter,
    Estimated,
    List,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Warehouse => "billed",
            Source::Meter => "billed, live",
            Source::Estimated => "estimated",
            Source::List => "list prices",
        }
    }

    /// Whether its dollars are a guess at a bill, and so read "about".
    /// List prices are exactly what pi charges at list; where they stand
    /// in for a bill, the source line says so.
    pub fn estimated(self) -> bool {
        matches!(self, Source::Estimated)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub hour: i64,
    pub tool: Name,
    pub model: Name,
    /// The session that spent it, "elsewhere" for one no log knows, or
    /// empty for another tool's spend.
    pub session: Name,
    pub quest: Option<Name>,
    pub repo: Name,
    /// What kind of work: agent, compaction, side:<extension>,
    /// subagent:<kind>, or the tool's own word.
    pub kind: Name,
    pub persona: Name,
    /// The budget it drew on, by name, declared or not.
    pub budget: Name,
    /// The machine its session ran on where that's another than this
    /// one; empty for this one's, or for spend no log here knows.
    pub machine: Name,
    /// Whether it is a run's, shown under the session that started it:
    /// false for a session's own work, an agent's own turns among them,
    /// whose kind reads `subagent:` all the same.
    pub run: bool,
    pub dollars: f64,
    pub list: f64,
    pub source: Source,
}

/// What pi's side knows of one hour: list-priced pieces from the logs and
/// the runs.
#[derive(Debug, Clone, PartialEq)]
struct Known {
    /// The session it's shown under: the one that started a run, for a
    /// run's agents.
    session: Name,
    /// The session that spent it, which a bill names.
    own: Name,
    quest: Option<Name>,
    repo: Name,
    model: Name,
    kind: Name,
    persona: Name,
    /// The provider its turns went to, which may claim their budget.
    provider: Name,
    /// What its log said it drew on: none where nothing did, empty for
    /// the default.
    logged: Option<Name>,
    budget: Name,
    /// Whether it is a run's work, shown under the session that started
    /// the run, and none of that session's own.
    run: bool,
    list: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct BilledRow {
    source: String,
    tool: Name,
    model: Name,
    session: Name,
    /// The budget it was drawn from: the record's, else its feed's.
    budget: Name,
    dollars: f64,
}

/// What the history knows about one window, read once.
#[derive(Debug)]
pub struct Inputs {
    budgets: Budgets,
    known: BTreeMap<i64, Vec<Known>>,
    billed: BTreeMap<i64, Vec<BilledRow>>,
    /// Each source's settled hours: [first, through).
    settled: HashMap<String, (i64, i64)>,
    /// Sessions a log here knows.
    logged: HashSet<String, crate::folded::Fold>,
    /// The machine each session ran on, by its id, for those that ran on
    /// another than this one.
    machines: HashMap<String, Name, crate::folded::Fold>,
    /// A subagent's session, by id, to the run it was part of.
    subagents: HashMap<Name, Known, crate::folded::Fold>,
    /// The quest each session spent most on in each hour of the window
    /// it spent in, for what its own log names no quest for: a run it
    /// started, and its bill in an hour it has no turn in.
    served: Served,
    /// Each name this window read that the hours don't keep, once: a
    /// repo, a machine, a budget, a persona.
    names: Names,
    /// Whether any feed has ever billed anything.
    pub fed: bool,
    /// The budgets a feed bills: each feed's own, and any a record named.
    fed_budgets: HashSet<String>,
}

/// Every hour of `turn_hours` from the first read on, kept between a
/// running daemon's passes, so a pass rereads only the hours that moved
/// since (`hour_moves`). Each pass read every hour again before, which
/// took it back off the disk once the machine had dropped it from memory:
/// about 60 MB a pass on 24 November. A name repeated across rows is kept
/// once, since a session spends in many hours and a model in most.
#[derive(Debug, Default)]
pub struct Hours {
    /// The first hour kept, and the last move read.
    read: Option<(i64, i64)>,
    rows: BTreeMap<i64, Vec<HourRow>>,
    names: Names,
    /// How many times every hour was read whole.
    whole: usize,
    /// How many hours the last refresh read again.
    reread: usize,
}

/// One row of `turn_hours`, but for its hour and turns.
#[derive(Debug, Clone, PartialEq)]
struct HourRow {
    session: Name,
    quest: Option<Name>,
    model: Name,
    kind: Name,
    provider: Name,
    budget: Option<Name>,
    cost: f64,
}

impl Hours {
    /// Brings every hour from `from` on up to date with the history: the
    /// hours that moved since the last read, or every one when none was
    /// kept from as early. The last move is read before the rows, so a turn
    /// added between the two is read again next time rather than missed.
    ///
    /// A move is the highest yet plus one, so a write rolled back hands its
    /// numbers out again. Moves read inside a write not yet committed, as a
    /// failed commit can leave open, are therefore not kept as read: the
    /// next refresh reads every hour again, as it does when the last move
    /// is lower than the one kept, which only a history taken back or
    /// brought up again under a running daemon can make.
    pub fn refresh(&mut self, db: &Connection, from: i64) -> Result<(), String> {
        let settled = db.is_autocommit();
        let latest: i64 = db
            .query_row("SELECT COALESCE(MAX(move), 0) FROM hour_moves", [], |row| {
                row.get(0)
            })
            .map_err(fail)?;
        match self.read {
            Some((first, through)) if first <= from && through <= latest => {
                let moved: Vec<i64> = {
                    let mut statement = db
                        .prepare("SELECT hour FROM hour_moves WHERE move > ?1 AND hour >= ?2")
                        .map_err(fail)?;
                    let rows = statement
                        .query_map([through, from], |row| row.get(0))
                        .map_err(fail)?;
                    rows.collect::<Result<_, _>>().map_err(fail)?
                };
                self.reread = moved.len();
                for hour in moved {
                    let mut read = self.read_rows(db, hour, hour + 1)?;
                    match read.remove(&hour) {
                        Some(rows) => self.rows.insert(hour, rows),
                        None => self.rows.remove(&hour),
                    };
                }
                self.rows = self.rows.split_off(&from);
                // Names only the dropped rows held go with them, so a
                // forgotten session isn't kept for the daemon's whole life.
                self.names.drop_unborne();
            }
            _ => {
                // Nothing is marked as read until the read has worked, so
                // one that fails halfway leaves no mark over emptied hours
                // and the next refresh reads every hour again.
                self.read = None;
                self.whole += 1;
                self.rows = BTreeMap::new();
                self.names.clear();
                self.rows = self.read_rows(db, from, i64::MAX)?;
                self.reread = self.rows.len();
            }
        }
        self.read = settled.then_some((from, latest));
        Ok(())
    }

    /// How many times every hour was read whole, for tests that a kept
    /// picture reads its hours once.
    #[cfg(test)]
    pub(crate) fn whole(&self) -> usize {
        self.whole
    }

    /// The rows of the hours from `from` to before `to`, by the hour, in
    /// the order the picture splits them by.
    fn read_rows(
        &mut self,
        db: &Connection,
        from: i64,
        to: i64,
    ) -> Result<BTreeMap<i64, Vec<HourRow>>, String> {
        let mut statement = db
            .prepare(
                "SELECT hour, session, quest, model, kind, provider, budget, cost FROM turn_hours
                 WHERE hour >= ?1 AND hour < ?2
                 ORDER BY hour, session, quest, model, kind, provider, budget",
            )
            .map_err(fail)?;
        let rows = statement
            .query_map([from, to], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, f64>(7)?,
                ))
            })
            .map_err(fail)?;
        let mut out: BTreeMap<i64, Vec<HourRow>> = BTreeMap::new();
        for row in rows {
            let (hour, session, quest, model, kind, provider, budget, cost) = row.map_err(fail)?;
            // An id a log said as empty names no quest: kept as one, nine
            // dollars under it outweighed a named quest's one, and stood
            // in the way of a run's own where an agent's log said it
            // (#12483's round, F1, F8).
            let quest = quest.filter(|quest| !quest.is_empty());
            let row = HourRow {
                session: self.names.of(&session),
                quest: quest.map(|quest| self.names.of(&quest)),
                model: self.names.of(&model),
                kind: self.names.of(&kind),
                provider: self.names.of(&provider),
                budget: budget.map(|budget| self.names.of(&budget)),
                cost,
            };
            out.entry(hour).or_default().push(row);
        }
        // They're kept for the daemon's life, so without the room pushing
        // leaves spare.
        for rows in out.values_mut() {
            rows.shrink_to_fit();
        }
        Ok(out)
    }

    /// Each session's cost over every hour kept, which is what a run's
    /// sessions spent by their own logs. It's summed from the hours, which
    /// their triggers keep in step with every turn to within float rounding,
    /// rather than from the turns: on 21 November the 28,016 sessions runs
    /// named took 399 seconds and 412 MB of scattered reads from 41 million
    /// turns once the history fell out of memory.
    fn cost_by_session(&self) -> HashMap<Name, f64, crate::folded::Fold> {
        let mut costs: HashMap<Name, f64, crate::folded::Fold> = HashMap::default();
        for row in self.rows.values().flatten() {
            *costs.entry(row.session.clone()).or_default() += row.cost;
        }
        costs
    }

    /// The rows from hour `from` to before `to`, each beside its hour.
    fn between(&self, from: i64, to: i64) -> impl Iterator<Item = (i64, &HourRow)> {
        self.rows
            .range(from..to.max(from))
            .flat_map(|(hour, rows)| rows.iter().map(move |row| (*hour, row)))
    }
}

/// Each session's repo, by its id.
type Repos = HashMap<String, Name, crate::folded::Fold>;
/// An agent's session's kind and name, by its id: the kind as a run's
/// piece says it, `subagent:<kind>`.
type Agents = HashMap<String, (Name, Name), crate::folded::Fold>;
/// The quest a session served in each hour it spent in, by the session:
/// the named one it spent most on that hour, the one whose id sorts
/// last where two tie, as an hour's rows are read in their ids' order,
/// and none only where the hour named none. The hours don't say which
/// it had loaded at an instant.
type Served = HashMap<Name, BTreeMap<i64, Option<Name>>, crate::folded::Fold>;

/// The quest a session spent most on in an hour, as its rows are read.
/// An hour's rows come by quest, so each quest's are one run of them,
/// and a quest is weighed once, by the whole of its run. Spend on no
/// quest, or under an empty id, is weighed against none: a session
/// that spent six dollars before it loaded a quest and five after, in
/// one hour, started that hour's council for the quest (F1, F8).
#[derive(Default)]
struct Most {
    /// The named quest spent most on so far, and what was spent on it.
    named: Option<(Name, f64)>,
    summing: Option<Name>,
    sum: f64,
}

impl Most {
    fn add(&mut self, quest: Option<&Name>, cost: f64) {
        if self.summing.as_ref() != quest {
            self.weigh();
            self.summing = quest.cloned();
            self.sum = 0.0;
        }
        self.sum += cost;
    }

    /// Weighs the quest whose run of rows has ended against the most so
    /// far.
    fn weigh(&mut self) {
        let most = self.named.as_ref().map(|(_, spent)| *spent);
        if let Some(quest) = self.summing.take()
            && most.is_none_or(|most| self.sum >= most)
        {
            self.named = Some((quest, self.sum));
        }
    }

    /// The quest spent most on, once every row is read.
    fn quest(mut self) -> Option<Name> {
        self.weigh();
        self.named.map(|(quest, _)| quest)
    }
}

/// What each session's log said it drew on in each hour it spent, by the
/// session: the costliest word of the hour, beside its cost.
type LoggedAt = HashMap<Name, BTreeMap<i64, (f64, Option<Name>)>, crate::folded::Fold>;

impl Inputs {
    /// The window from hour `from` to before `to`, with every hour read
    /// afresh.
    #[cfg(test)]
    pub fn read(
        history: &History,
        budgets: &Budgets,
        from: i64,
        to: i64,
    ) -> Result<Inputs, String> {
        let mut hours = Hours::default();
        hours.refresh(&history.db, i64::MIN)?;
        Inputs::read_with(history, budgets, &hours, (from, to))
    }

    /// The window from hour `from` to before `to`, its turns read from the
    /// hours `hours` keeps, which hold every hour from `from` on: a run's
    /// sessions' cost is summed over all of them.
    pub fn read_with(
        history: &History,
        budgets: &Budgets,
        hours: &Hours,
        (from, to): (i64, i64),
    ) -> Result<Inputs, String> {
        let db = &history.db;
        let mut inputs = Inputs {
            budgets: budgets.clone(),
            known: BTreeMap::new(),
            billed: BTreeMap::new(),
            settled: HashMap::new(),
            logged: HashSet::default(),
            machines: HashMap::default(),
            subagents: HashMap::default(),
            served: Served::default(),
            names: Names::default(),
            fed: false,
            fed_budgets: HashSet::new(),
        };
        let (repos, agents) = inputs.read_sessions(db)?;
        let (served, logged_at) = Inputs::said(hours, from, to);
        inputs.served = served;
        inputs.read_runs(db, hours, (from, to), (&repos, &logged_at))?;
        // Each turn goes straight to its hour: a window's turns were held
        // twice over while they were labelled, some 46 MB of a pass over
        // 263,634 rows.
        for (hour, row) in hours.between(from, to) {
            let turn = inputs.turn(row, &repos);
            let known = inputs.labelled(hour, turn, &agents, &logged_at);
            inputs.known.entry(hour).or_default().push(known);
        }
        // Each hour's are by budget, so each budget's are a run of them.
        for known in inputs.known.values_mut() {
            known.sort_by(|one, other| one.budget.cmp(&other.budget));
        }
        inputs.read_billed(db, from, to)?;
        inputs.read_fed_budgets(db, &budgets.of_feeds())?;
        inputs.read_settled(db)?;
        inputs.fed = db
            .query_row("SELECT EXISTS (SELECT 1 FROM billed)", [], |row| row.get(0))
            .map_err(fail)?;
        Ok(inputs)
    }

    /// Every session a log here knows, with its repo, an agent's kind and
    /// name, by where its log was found, and the machine it ran on.
    fn read_sessions(&mut self, db: &Connection) -> Result<(Repos, Agents), String> {
        let mut repos = Repos::default();
        let mut agents = Agents::default();
        let mut statement = db
            .prepare("SELECT id, repo, kind, name, machine FROM sessions")
            .map_err(fail)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            })
            .map_err(fail)?;
        for row in rows {
            let (id, repo, kind, name, machine) = row.map_err(fail)?;
            self.logged.insert(id.clone());
            if let Some(machine) = machine {
                let machine = self.names.of(&machine);
                self.machines.insert(id.clone(), machine);
            }
            if let Some(kind) = kind {
                let kind = self.names.of(&format!("subagent:{kind}"));
                let name = self.names.of(&name.unwrap_or_default());
                agents.insert(id.clone(), (kind, name));
            }
            let repo = self.names.of(&repo);
            repos.insert(id, repo);
        }
        Ok((repos, agents))
    }

    /// The quest a session served and the budget its log said in each
    /// hour of the window, for its subagents.
    fn said(hours: &Hours, from: i64, to: i64) -> (Served, LoggedAt) {
        let mut most: HashMap<Name, BTreeMap<i64, Most>, crate::folded::Fold> = HashMap::default();
        let mut logged_at = LoggedAt::default();
        for (hour, row) in hours.between(from, to) {
            let spent = most.entry(row.session.clone()).or_default();
            spent
                .entry(hour)
                .or_default()
                .add(row.quest.as_ref(), row.cost);
            let said = logged_at.entry(row.session.clone()).or_default();
            let said = said.entry(hour).or_insert((f64::NEG_INFINITY, None));
            if row.cost > said.0 {
                *said = (row.cost, row.budget.clone());
            }
        }
        let served = most
            .into_iter()
            .map(|(session, hours)| {
                let hours = hours.into_iter().map(|(hour, most)| (hour, most.quest()));
                (session, hours.collect())
            })
            .collect();
        (served, logged_at)
    }

    /// The quest a session was on at an hour: the one it spent most on
    /// that hour, or in the last hour before it that it spent in, or
    /// none where the window holds no such hour. No session is named by
    /// an empty id: a run with no recorded starter is looked up so, and
    /// the turns of every log that has no header are kept under it, so
    /// read as a session's they put that run on a stranger's quest
    /// (round 000589, F14).
    fn session_quest(&self, session: &str, hour: i64) -> Option<Name> {
        if session.is_empty() {
            return None;
        }
        let hours = self.served.get(session)?;
        hours.range(..=hour).next_back()?.1.clone()
    }

    /// An hour's row as a turn pi's side knows, on the budget its
    /// provider claims, else its log's, else the default. Each name is
    /// the hours' own, borne again, never its text copied: a row is nine
    /// names, and a window many rows.
    fn turn(&mut self, row: &HourRow, repos: &Repos) -> Known {
        let budget = self
            .budgets
            .of_turn(&row.provider, row.budget.as_deref())
            .unwrap_or_else(|| self.budgets.default.clone());
        Known {
            repo: repos.get(row.session.as_str()).cloned().unwrap_or_default(),
            own: row.session.clone(),
            session: row.session.clone(),
            quest: row.quest.clone(),
            model: row.model.clone(),
            kind: row.kind.clone(),
            persona: Name::default(),
            budget: self.names.of(&budget),
            provider: row.provider.clone(),
            logged: row.budget.clone(),
            run: false,
            list: row.cost,
        }
    }

    /// The budget a session drew on by its log at an hour: what it said
    /// that hour, or at the last hour before that it spent in, or the
    /// default. An empty id names no session, as in `session_quest`.
    fn session_budget(&mut self, logged_at: &LoggedAt, session: &str, hour: i64) -> Name {
        let budget = logged_at
            .get(session)
            .filter(|_| !session.is_empty())
            .and_then(|hours| hours.range(..=hour).next_back())
            .and_then(|(_, (_, logged))| logged.as_deref())
            .map_or_else(
                || self.budgets.default.clone(),
                |logged| self.budgets.named(logged),
            );
        self.names.of(&budget)
    }

    /// Each run of subagents: the sessions that were its agents, and, at
    /// the hour it started, what of its cost no log of it covers.
    fn read_runs(
        &mut self,
        db: &Connection,
        hours: &Hours,
        (from, to): (i64, i64),
        (repos, logged_at): (&Repos, &LoggedAt),
    ) -> Result<(), String> {
        let mut statement = db
            .prepare("SELECT kind, model, persona, parent, started, cost, sessions FROM runs")
            .map_err(fail)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, f64>(4)?,
                    row.get::<_, f64>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })
            .map_err(fail)?;
        let logged_cost = hours.cost_by_session();
        for row in rows {
            let (kind, model, persona, parent, started, cost, sessions) = row.map_err(fail)?;
            let hour = crate::time::hour_of(started);
            let parent = self.names.of(&parent.unwrap_or_default());
            let known = Known {
                quest: self.session_quest(&parent, hour),
                // No session is named by an empty id, so none's repo is
                // a starterless run's, whatever row the logs with no
                // header left under that id (#12483's round, F9).
                repo: (repos.get(parent.as_str()).filter(|_| !parent.is_empty()))
                    .cloned()
                    .unwrap_or_default(),
                budget: self.session_budget(logged_at, &parent, hour),
                own: parent.clone(),
                session: parent,
                model: self.names.of(&model),
                kind: self.names.of(&format!("subagent:{kind}")),
                persona: self.names.of(&persona),
                provider: Name::default(),
                logged: None,
                run: true,
                list: cost,
            };
            // An agent named by an empty id is none: kept, every log
            // with no header would be read as that agent's (F10, F15).
            let mut ids: Vec<String> = serde_json::from_str(&sessions).unwrap_or_default();
            ids.retain(|id| !id.is_empty());
            for id in &ids {
                let own = self.names.of(id);
                self.subagents.insert(
                    own.clone(),
                    Known {
                        own,
                        list: 0.0,
                        ..known.clone()
                    },
                );
            }
            if !(from..to).contains(&hour) {
                continue;
            }
            // What the run's logs hold is counted at their own hours.
            let logged: f64 = ids
                .iter()
                .filter(|id| self.logged.contains(*id))
                .filter_map(|id| logged_cost.get(id.as_str()))
                .sum();
            let rest = known.list - logged;
            if rest > 1e-9 {
                self.known.entry(hour).or_default().push(Known {
                    list: rest,
                    ..known
                });
            }
        }
        Ok(())
    }

    /// What each hour billed, by source, tool, model, session and budget,
    /// each hour's by budget.
    fn read_billed(&mut self, db: &Connection, from: i64, to: i64) -> Result<(), String> {
        let mut statement = db
            .prepare(
                "SELECT hour, source, tool, model, session, feed, budget, SUM(dollars) FROM billed
                 WHERE hour >= ?1 AND hour < ?2
                 GROUP BY hour, source, tool, model, session, feed, budget",
            )
            .map_err(fail)?;
        let rows = statement
            .query_map([from, to], |row| {
                let text = |column| row.get::<_, String>(column);
                Ok((
                    row.get::<_, i64>(0)?,
                    text(5)?,
                    text(1)?,
                    [text(2)?, text(3)?, text(4)?, text(6)?],
                    row.get::<_, f64>(7)?,
                ))
            })
            .map_err(fail)?;
        for row in rows {
            let (hour, feed, source, [tool, model, session, budget], dollars) =
                row.map_err(fail)?;
            let budget = if budget.is_empty() {
                self.budgets.of_feed(&feed)
            } else {
                &budget
            };
            let billed = BilledRow {
                source,
                tool: self.names.of(&tool),
                model: self.names.of(&model),
                session: self.names.of(&session),
                budget: self.names.of(budget),
                dollars,
            };
            self.billed.entry(hour).or_default().push(billed);
        }
        for billed in self.billed.values_mut() {
            billed.sort_by(|one, other| one.budget.cmp(&other.budget));
        }
        Ok(())
    }

    /// The budgets a feed bills: each configured feed's own, and every
    /// budget a feed's record has named or a feed no longer configured
    /// billed.
    fn read_fed_budgets(&mut self, db: &Connection, feeds: &[String]) -> Result<(), String> {
        let mut statement = db
            .prepare("SELECT DISTINCT feed, budget FROM billed")
            .map_err(fail)?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(fail)?;
        for row in rows {
            let (feed, budget) = row.map_err(fail)?;
            let budget = if budget.is_empty() {
                self.budgets.of_feed(&feed).to_owned()
            } else {
                budget
            };
            self.fed_budgets.insert(budget);
        }
        self.fed_budgets.extend(feeds.iter().cloned());
        Ok(())
    }

    /// Each source's settled hours, from the first it billed.
    fn read_settled(&mut self, db: &Connection) -> Result<(), String> {
        let mut statement = db
            .prepare(
                "SELECT s.source, s.through, (SELECT MIN(hour) FROM billed b
                     WHERE b.source = s.source AND b.feed = s.feed) FROM settled s",
            )
            .map_err(fail)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                ))
            })
            .map_err(fail)?;
        for row in rows {
            let (source, through, first) = row.map_err(fail)?;
            let first = first.unwrap_or(through);
            let entry = self.settled.entry(source).or_insert((first, through));
            *entry = (entry.0.min(first), entry.1.max(through));
        }
        Ok(())
    }

    /// A turn as the work it was part of: a run's, shown as the run's under
    /// the session that started it, drawing on that session's budget at
    /// the hour where neither its provider nor its log says another; an
    /// agent's, as its kind's and named. A compaction or an extension's
    /// call stays what it is.
    fn labelled(&mut self, hour: i64, turn: Known, agents: &Agents, logged_at: &LoggedAt) -> Known {
        let agent = turn.kind == "agent";
        if let Some(run) = self.subagents.get(&turn.own).cloned() {
            let budget = match self.budgets.of_turn(&turn.provider, turn.logged.as_deref()) {
                Some(budget) => self.names.of(&budget),
                None => self.session_budget(logged_at, &run.session, hour),
            };
            return Known {
                session: run.session,
                quest: turn.quest.or(run.quest),
                repo: run.repo,
                kind: if agent { run.kind } else { turn.kind },
                persona: run.persona,
                budget,
                run: true,
                ..turn
            };
        }
        match agents.get(turn.own.as_str()) {
            Some((kind, name)) => Known {
                kind: if agent { kind.clone() } else { turn.kind },
                persona: name.clone(),
                ..turn
            },
            None => turn,
        }
    }

    fn settled(&self, source: &str, hour: i64) -> bool {
        self.settled
            .get(source)
            .is_some_and(|&(first, through)| hour >= first && hour < through)
    }

    /// What pi's logs priced each budget's work at in each hour from
    /// `from`, at list, each piece on the budget it drew on: what that
    /// budget's bill should come near. It's read before any bill is shared
    /// out, since a settled hour's pieces are its bill's shares, and a
    /// budget its bill left out has none.
    pub fn listed_since(&self, from: i64) -> Vec<(i64, String, f64)> {
        let mut out: BTreeMap<(i64, &str), f64> = BTreeMap::new();
        for (hour, pieces) in self.known.range(from..) {
            for piece in pieces {
                *out.entry((*hour, piece.budget.as_str())).or_default() += piece.list;
            }
        }
        out.into_iter()
            .map(|((hour, budget), list)| (hour, budget.to_owned(), list))
            .collect()
    }

    /// The list-priced pieces of the window, by model, for learning ratios
    /// against the warehouse's pi spend.
    pub fn learning(&self) -> Vec<(i64, String, f64, f64)> {
        let mut out = Vec::new();
        for (&hour, known) in &self.known {
            if !self.settled("warehouse", hour) {
                continue;
            }
            // Only what a feed bills is learned from: a budget it doesn't
            // isn't in its bill.
            let mut list: HashMap<&str, f64> = HashMap::new();
            for piece in known
                .iter()
                .filter(|piece| self.fed_budgets.contains(piece.budget.as_str()))
            {
                *list.entry(&piece.model).or_default() += piece.list;
            }
            let mut billed: HashMap<&str, f64> = HashMap::new();
            for row in self.billed.get(&hour).into_iter().flatten() {
                if row.source == "warehouse" && row.tool == "pi" {
                    *billed.entry(&row.model).or_default() += row.dollars;
                }
            }
            for (model, list) in list {
                out.push((
                    hour,
                    model.to_owned(),
                    list,
                    billed.get(model).copied().unwrap_or(0.0),
                ));
            }
        }
        out
    }

    pub fn pieces(&self, ratios: &Ratios) -> Vec<Piece> {
        let hours: std::collections::BTreeSet<i64> = self
            .known
            .keys()
            .chain(self.billed.keys())
            .copied()
            .collect();
        // Room for about what the window holds, asked for once, and what
        // is spare given back: a list grown a piece at a time can keep
        // twice the room its pieces fill, and a bill split by session has
        // a row for each session and makes no piece of its own.
        let known: usize = self.known.values().map(Vec::len).sum();
        let billed: usize = self.billed.values().map(Vec::len).sum();
        let mut out = Vec::with_capacity(known + billed);
        for hour in hours {
            self.hour_pieces(hour, ratios, &mut out);
        }
        // A piece is shown under the session that spent it or started its
        // run, which ran where its log was written, so its machine is
        // that session's, whichever way the piece was priced. Spend no
        // session claims, under no id or elsewhere, is no machine's, even
        // should a brought log name itself so.
        if !self.machines.is_empty() {
            for piece in &mut out {
                if piece.session.is_empty() || piece.session == crate::config::ELSEWHERE {
                    continue;
                }
                if let Some(machine) = self.machines.get(piece.session.as_str()) {
                    piece.machine.clone_from(machine);
                }
            }
        }
        out.shrink_to_fit();
        out
    }

    fn piece(hour: i64, known: &Known, dollars: f64, source: Source) -> Piece {
        Piece {
            hour,
            tool: PI.clone(),
            model: known.model.clone(),
            session: known.session.clone(),
            quest: known.quest.clone(),
            repo: known.repo.clone(),
            kind: known.kind.clone(),
            persona: known.persona.clone(),
            budget: known.budget.clone(),
            machine: Name::default(),
            run: known.run,
            dollars,
            list: known.list,
            source,
        }
    }

    /// Spend no log here knows the turns of: another tool's, a session's
    /// elsewhere, or what a bill holds past pi's.
    fn other(
        hour: i64,
        tool: &Name,
        model: &Name,
        session: &Name,
        budget: &Name,
        dollars: f64,
        source: Source,
    ) -> Piece {
        Piece {
            hour,
            tool: tool.clone(),
            model: model.clone(),
            session: session.clone(),
            quest: None,
            repo: Name::default(),
            kind: tool.clone(),
            persona: Name::default(),
            budget: budget.clone(),
            machine: Name::default(),
            run: false,
            dollars,
            list: 0.0,
            source,
        }
    }

    /// An hour the meter read: the meter is the whole bill, by model. pi's
    /// pieces on a model take their estimate, scaled to the model's figure
    /// when they'd pass it, and the rest of each model's is other tools'
    /// on it. Pieces on a model the meter doesn't name, as when it names a
    /// model differently, are drawn evenly from what's left over.
    fn metered(
        hour: i64,
        budget: &Name,
        known: &[Known],
        meter: &BTreeMap<&Name, f64>,
        estimate: impl Fn(&Known) -> Option<f64>,
        out: &mut Vec<Piece>,
    ) {
        let dollars = |piece: &Known| estimate(piece).unwrap_or(piece.list);
        let mut pi: HashMap<&str, f64> = HashMap::new();
        for piece in known {
            *pi.entry(piece.model.as_str()).or_default() += dollars(piece);
        }
        let mut left: Vec<(&Name, f64)> = Vec::new();
        for (&model, &figure) in meter {
            let logged = pi.get(model.as_str()).copied().unwrap_or(0.0);
            if figure > logged {
                left.push((model, figure - logged));
            }
        }
        let unnamed: f64 = known
            .iter()
            .filter(|piece| !meter.contains_key(&piece.model))
            .map(dollars)
            .sum();
        let over: f64 = left.iter().map(|(_, dollars)| dollars).sum();
        // How much of each piece on an unnamed model is kept, and how much
        // of what's left over stays other tools'.
        let (kept, stays) = if unnamed <= 0.0 {
            (1.0, 1.0)
        } else if unnamed <= over {
            (1.0, (over - unnamed) / over)
        } else {
            (over / unnamed, 0.0)
        };
        for piece in known {
            let scale = match meter.get(&piece.model) {
                Some(&figure) => {
                    let logged = pi[piece.model.as_str()];
                    if logged > figure && logged > 0.0 {
                        figure / logged
                    } else {
                        1.0
                    }
                }
                None => kept,
            };
            out.push(Self::piece(
                hour,
                piece,
                dollars(piece) * scale,
                Source::Meter,
            ));
        }
        for (model, dollars) in left {
            if dollars * stays > 0.0 {
                out.push(Self::other(
                    hour,
                    &OTHER,
                    model,
                    &Name::default(),
                    budget,
                    dollars * stays,
                    Source::Meter,
                ));
            }
        }
    }

    /// A settled hour's pieces, from the warehouse's bill: another tool's
    /// as its own, a session's to its pieces, and what came without a split
    /// to the pieces no session's bill covered.
    fn warehouse_pieces(
        &self,
        hour: i64,
        budget: &Name,
        known: &[Known],
        billed: &[BilledRow],
        out: &mut Vec<Piece>,
    ) {
        let rows: Vec<&BilledRow> = billed
            .iter()
            .filter(|row| row.source == "warehouse")
            .collect();
        let mut unsplit: HashMap<&Name, f64> = HashMap::new();
        let mut by_session: HashMap<&Name, f64> = HashMap::new();
        for row in &rows {
            if row.tool != "pi" {
                out.push(Self::other(
                    hour,
                    &row.tool,
                    &row.model,
                    &Name::default(),
                    budget,
                    row.dollars,
                    Source::Warehouse,
                ));
            } else if row.session.is_empty() {
                *unsplit.entry(&row.model).or_default() += row.dollars;
            } else {
                *by_session.entry(&row.session).or_default() += row.dollars;
            }
        }
        // A session's own bill goes to its pieces by their list shares.
        let mut covered: HashSet<&str> = HashSet::new();
        for (&session, dollars) in &by_session {
            let mine: Vec<&Known> = known.iter().filter(|piece| piece.own == *session).collect();
            let mine_list: f64 = mine.iter().map(|piece| piece.list).sum();
            if !mine.is_empty() && mine_list > 0.0 {
                covered.insert(session.as_str());
                for piece in mine {
                    out.push(Self::piece(
                        hour,
                        piece,
                        dollars * piece.list / mine_list,
                        Source::Warehouse,
                    ));
                }
            } else if let Some(run) = self.subagents.get(session) {
                // The bill says whose budget it drew on, whatever its
                // run's, and the agent's own log its quest, where it
                // named one by then, as its turns do.
                let own = self.session_quest(session, hour);
                out.push(Piece {
                    budget: budget.clone(),
                    quest: own.or_else(|| run.quest.clone()),
                    ..Self::piece(hour, run, *dollars, Source::Warehouse)
                });
            } else {
                let model = rows
                    .iter()
                    .find(|row| row.session == *session)
                    .map_or_else(Name::default, |row| row.model.clone());
                out.push(if self.logged.contains(session.as_str()) {
                    // Billed in an hour its log has no turn in, near an
                    // hour's edge, or none that lists at a price: the
                    // session's work still, on the quest it was on.
                    Piece {
                        quest: self.session_quest(session, hour),
                        ..Self::billed_alone(hour, &model, session, &AGENT, budget, *dollars)
                    }
                } else {
                    Self::elsewhere(hour, &model, budget, *dollars)
                });
            }
        }
        // What came without a split follows the shares of the uncovered
        // pieces on its model, and where no log names that model, every
        // uncovered piece's: a model's price differs, so its bill is its
        // own pieces'.
        let rest: Vec<&Known> = known
            .iter()
            .filter(|piece| !covered.contains(piece.own.as_str()))
            .collect();
        let mut unsplit: Vec<(&Name, f64)> = unsplit.into_iter().collect();
        unsplit.sort_by(|one, other| one.0.cmp(other.0));
        for (model, dollars) in unsplit.into_iter().filter(|(_, dollars)| *dollars > 0.0) {
            let on_model: Vec<&Known> = rest
                .iter()
                .copied()
                .filter(|piece| piece.model == *model && piece.list > 0.0)
                .collect();
            let shared = if on_model.is_empty() {
                &rest
            } else {
                &on_model
            };
            let list: f64 = shared.iter().map(|piece| piece.list).sum();
            if list > 0.0 {
                for piece in shared {
                    out.push(Self::piece(
                        hour,
                        piece,
                        dollars * piece.list / list,
                        Source::Warehouse,
                    ));
                }
            } else {
                out.push(Self::elsewhere(hour, model, budget, dollars));
            }
        }
    }

    /// pi's spend the warehouse billed that no log here has turns for.
    fn billed_alone(
        hour: i64,
        model: &Name,
        session: &Name,
        kind: &Name,
        budget: &Name,
        dollars: f64,
    ) -> Piece {
        Piece {
            kind: kind.clone(),
            ..Self::other(
                hour,
                &PI,
                model,
                session,
                budget,
                dollars,
                Source::Warehouse,
            )
        }
    }

    /// pi's spend no log here knows: another machine's, or a one-shot run's.
    fn elsewhere(hour: i64, model: &Name, budget: &Name, dollars: f64) -> Piece {
        Self::billed_alone(hour, model, &ELSEWHERE, &ELSEWHERE, budget, dollars)
    }

    /// An hour's pieces, each budget's priced on its own.
    fn hour_pieces(&self, hour: i64, ratios: &Ratios, out: &mut Vec<Piece>) {
        let known: &[Known] = self.known.get(&hour).map_or(&[], Vec::as_slice);
        let billed: &[BilledRow] = self.billed.get(&hour).map_or(&[], Vec::as_slice);
        let mut budgets: Vec<&Name> = known
            .iter()
            .map(|piece| &piece.budget)
            .chain(billed.iter().map(|row| &row.budget))
            .collect();
        budgets.sort_unstable();
        budgets.dedup();
        for budget in budgets {
            let known = of_budget(known, budget, |piece| &piece.budget);
            let billed = of_budget(billed, budget, |row| &row.budget);
            self.budget_pieces(hour, budget, known, billed, ratios, out);
        }
    }

    /// One budget's pieces in an hour: from a feed's bill for it where
    /// there is one, else estimated from pi's logs, and nothing for a
    /// plan's turns no bill counts.
    fn budget_pieces(
        &self,
        hour: i64,
        budget: &Name,
        known: &[Known],
        billed: &[BilledRow],
        ratios: &Ratios,
        out: &mut Vec<Piece>,
    ) {
        if self.fed_budgets.contains(budget.as_str()) && self.settled("warehouse", hour) {
            self.warehouse_pieces(hour, budget, known, billed, out);
            return;
        }
        let mut meter: BTreeMap<&Name, f64> = BTreeMap::new();
        for row in billed.iter().filter(|row| row.source == "meter") {
            *meter.entry(&row.model).or_default() += row.dollars;
        }
        let estimate = |piece: &Known| ratios.of(&piece.model).map(|ratio| piece.list * ratio);
        if !meter.is_empty() {
            Self::metered(hour, budget, known, &meter, estimate, out);
            return;
        }
        if self.budgets.is_plan(budget) {
            out.extend(
                known
                    .iter()
                    .map(|piece| Self::piece(hour, piece, 0.0, Source::List)),
            );
            return;
        }
        for piece in known {
            match (self.fed, estimate(piece)) {
                (true, Some(dollars)) => {
                    out.push(Self::piece(hour, piece, dollars, Source::Estimated));
                }
                _ => out.push(Self::piece(hour, piece, piece.list, Source::List)),
            }
        }
    }
}

/// The run of `items`, sorted by budget, that are `budget`'s.
fn of_budget<'a, T>(items: &'a [T], budget: &str, of: impl Fn(&T) -> &Name) -> &'a [T] {
    let first = items.partition_point(|item| of(item).as_str() < budget);
    let last = items.partition_point(|item| of(item).as_str() <= budget);
    &items[first..last]
}

/// Dollars summed by some key, largest first.
pub fn by<K: Into<String>, F: Fn(&Piece) -> K>(pieces: &[Piece], key: F) -> Vec<(String, f64)> {
    let mut sums: HashMap<String, f64> = HashMap::new();
    for piece in pieces {
        *sums.entry(key(piece).into()).or_default() += piece.dollars;
    }
    let mut out: Vec<(String, f64)> = sums.into_iter().collect();
    out.sort_by(|one, other| other.1.total_cmp(&one.1).then_with(|| one.0.cmp(&other.0)));
    out
}

pub fn total(pieces: &[Piece]) -> f64 {
    pieces.iter().map(|piece| piece.dollars).sum()
}

/// Whether any of a window's dollars are estimated rather than billed.
pub fn estimated(pieces: &[Piece]) -> bool {
    pieces
        .iter()
        .any(|piece| piece.source.estimated() && piece.dollars > 0.005)
}

/// The worst source among a window's pieces, by how far it is from a bill.
pub fn weakest(pieces: &[Piece]) -> Option<Source> {
    pieces
        .iter()
        .filter(|piece| piece.dollars > 0.005)
        .map(|piece| piece.source)
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed;

    pub(super) fn history() -> History {
        History::memory()
    }

    pub(super) fn read(history: &History, from: i64, to: i64) -> Result<Inputs, String> {
        Inputs::read(history, &Budgets::implicit(), from, to)
    }

    /// A proxy's cap the default, a Claude plan claiming its provider, and
    /// a team's token.
    fn declared() -> Budgets {
        let config: crate::config::Config = serde_json::from_value(serde_json::json!({
            "sessions": "/", "runs": "/", "registry": "/", "quests": "/", "state": "/",
            "budgets": [
                {"name": "proxy", "label": "Your proxy cap", "kind": "cap",
                 "whose": "employer", "default": true},
                {"name": "claude", "label": "Claude Pro", "kind": "plan",
                 "whose": "own", "providers": ["claude-code"]},
                {"name": "delta", "label": "Ridge team token", "kind": "team", "whose": "team"},
            ],
        }))
        .unwrap();
        Budgets::of(&config)
    }

    /// A turn on a provider, under what its log said of its budget.
    pub(super) fn budgeted(
        history: &History,
        session: &str,
        hour: i64,
        provider: &str,
        logged: Option<&str>,
        cost: f64,
    ) {
        history
            .db
            .execute(
                "INSERT INTO turns VALUES (?1, ?2, ?3, 'opus', ?4, 'agent', NULL,
                 0, 0, 0, 0, 0, ?5, 0, 0, NULL, 0, 0, NULL, ?6)",
                rusqlite::params![
                    session,
                    crate::time::hour_start(hour),
                    hour,
                    provider,
                    cost,
                    logged
                ],
            )
            .unwrap();
        history
            .db
            .execute(
                "INSERT OR IGNORE INTO sessions (id, cwd, repo, started) VALUES (?1, '/x', 'x', 0)",
                [session],
            )
            .unwrap();
    }

    // A running daemon's hours are read whole once, then only the hours
    // a turn moved since, and hold what a fresh read finds whether a turn
    // arrives late for an hour gone, an hour loses its last turn, a write
    // is rolled back, the first hour kept moves on, the moves go back, or a
    // whole read fails.
    #[test]
    fn kept_hours_are_read_again_only_where_a_turn_moved_them() {
        let history = history();
        let fresh = |from: i64| {
            let mut hours = Hours::default();
            hours.refresh(&history.db, from).unwrap();
            hours.rows
        };
        let sessions = |kept: &Hours| -> Vec<(i64, String)> {
            let mut all: Vec<_> = kept
                .between(i64::MIN, i64::MAX)
                .map(|(hour, row)| (hour, row.session.to_string()))
                .collect();
            all.sort();
            all
        };
        budgeted(&history, "s1", H, "anthropic", None, 1.0);
        budgeted(&history, "s2", H + 1, "anthropic", Some("delta"), 2.0);
        let mut kept = Hours::default();
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(
            sessions(&kept),
            [(H, "s1".to_owned()), (H + 1, "s2".to_owned())],
            "the first read missed an hour"
        );
        assert_eq!(kept.reread, 2, "the first read wasn't every hour");
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(kept.reread, 0, "an hour no turn moved was read again");
        budgeted(&history, "s3", H, "anthropic", None, 4.0);
        budgeted(&history, "s1", H + 2, "anthropic", None, 8.0);
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(kept.rows, fresh(H), "a late turn or a new hour was missed");
        assert_eq!(kept.reread, 2, "more than the two hours moved were read");
        assert!(
            std::ptr::eq(
                kept.rows[&H][0].model.as_ptr(),
                kept.rows[&(H + 1)][0].model.as_ptr()
            ),
            "a model read again wasn't kept once with the hours not read"
        );
        history
            .db
            .execute("DELETE FROM turns WHERE session = 's2'", [])
            .unwrap();
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(kept.rows, fresh(H), "an hour with no turns left was kept");
        assert_eq!(kept.reread, 1, "more than the hour emptied was read");
        assert!(!kept.names.holds("s2"), "a session forgotten kept its name");
        assert!(
            kept.names.holds("s1") && kept.names.holds("anthropic"),
            "a name still in use was dropped"
        );
        history.db.execute_batch("BEGIN").unwrap();
        budgeted(&history, "s4", H + 1, "anthropic", None, 16.0);
        kept.refresh(&history.db, H).unwrap();
        history.db.execute_batch("ROLLBACK").unwrap();
        budgeted(&history, "s5", H + 1, "anthropic", None, 32.0);
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(kept.rows, fresh(H), "a move handed out again was missed");
        assert_eq!(kept.whole, 2, "a write not committed was kept as read");
        kept.refresh(&history.db, H + 2).unwrap();
        assert_eq!(kept.rows, fresh(H + 2), "hours before the first were kept");
        assert_eq!(kept.whole, 2, "the hours were read whole again");
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(kept.rows, fresh(H), "an earlier first hour wasn't read");
        assert_eq!(
            kept.whole, 3,
            "an earlier first hour didn't read every hour"
        );
        history.db.execute_batch("DELETE FROM hour_moves").unwrap();
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(
            kept.whole, 4,
            "moves lower than the last kept didn't read every hour"
        );
        history
            .db
            .execute_batch("ALTER TABLE turn_hours RENAME TO hours_away")
            .unwrap();
        assert!(
            kept.refresh(&history.db, H - 1).is_err(),
            "a read of hours gone from the history worked"
        );
        history
            .db
            .execute_batch("ALTER TABLE hours_away RENAME TO turn_hours")
            .unwrap();
        kept.refresh(&history.db, H).unwrap();
        assert_eq!(kept.rows, fresh(H), "a whole read that failed was kept");
    }

    fn by_budget(pieces: &[Piece]) -> Vec<(String, f64)> {
        let mut sums = by(pieces, |piece| piece.budget.clone());
        sums.sort_by(|one, other| one.0.cmp(&other.0));
        sums
    }

    // A Claude plan's provider spends the plan whatever the log says, and
    // costs nothing past its price, though its list price is kept as what
    // it was worth; the log names the rest, its word for none being the
    // default, and a name nobody declared still counts, so the budgets sum
    // to the whole.
    #[test]
    fn each_turn_draws_on_its_provider_s_budget_then_its_log_s() {
        let history = history();
        budgeted(&history, "s1", H, "claude-code", Some("delta"), 1.0);
        budgeted(&history, "s2", H, "anthropic", Some("delta"), 2.0);
        budgeted(&history, "s3", H, "anthropic", Some(""), 4.0);
        budgeted(&history, "s4", H, "anthropic", None, 8.0);
        budgeted(&history, "s5", H, "anthropic", Some("probe"), 16.0);
        let pieces = Inputs::read(&history, &declared(), H, H + 1)
            .unwrap()
            .pieces(&Ratios::default());
        assert_eq!(
            by_budget(&pieces),
            [
                ("claude".into(), 0.0),
                ("delta".into(), 2.0),
                ("probe".into(), 16.0),
                ("proxy".into(), 12.0),
            ]
        );
        assert_eq!(total(&pieces), 30.0);
        let plan: f64 = pieces
            .iter()
            .filter(|p| p.budget == "claude")
            .map(|p| p.list)
            .sum();
        assert_eq!(plan, 1.0);
    }

    pub(super) fn fed_declared() -> Budgets {
        let config: crate::config::Config = serde_json::from_value(serde_json::json!({
            "sessions": "/", "runs": "/", "registry": "/", "quests": "/", "state": "/",
            "budgets": [
                {"name": "proxy", "label": "Your proxy cap", "kind": "cap",
                 "whose": "employer", "default": true},
                {"name": "delta", "label": "Ridge team token", "kind": "team", "whose": "team"},
            ],
            "feeds": [{"name": "proxy", "label": "the AI proxy", "command": ["f"]}],
        }))
        .unwrap();
        Budgets::of(&config)
    }

    // A bill that doesn't say its session is shared only among the pieces
    // of the budget it's for, the feed's own unless the record names one.
    #[test]
    fn an_unsplit_bill_is_shared_within_its_budget() {
        let history = history();
        budgeted(&history, "me", H, "anthropic", Some(""), 10.0);
        budgeted(&history, "team", H, "anthropic", Some("delta"), 30.0);
        billed(&history, "warehouse", H, "pi", "opus", None, 20.0);
        let line = serde_json::json!({
            "v": 1, "kind": "billed", "source": "warehouse", "hour": hour_text(H),
            "tool": "pi", "model": "opus", "budget": "delta", "dollars": 15.0,
        });
        fed(&history, &line.to_string());
        settle(&history, H + 1);
        let pieces = Inputs::read(&history, &fed_declared(), H, H + 1)
            .unwrap()
            .pieces(&Ratios::default());
        assert_eq!(
            by_budget(&pieces),
            [("delta".into(), 15.0), ("proxy".into(), 20.0)]
        );
    }

    // A budget no feed bills is priced from pi's logs, and the feed's bill
    // is still its own budget's alone.
    #[test]
    fn a_budget_no_feed_bills_is_estimated_from_the_logs() {
        let history = history();
        budgeted(&history, "me", H, "anthropic", Some(""), 10.0);
        budgeted(&history, "team", H, "anthropic", Some("delta"), 30.0);
        billed(&history, "warehouse", H, "pi", "opus", None, 20.0);
        settle(&history, H + 1);
        let ratios = Ratios::fixed(&[("opus", 0.5)]);
        let pieces = Inputs::read(&history, &fed_declared(), H, H + 1)
            .unwrap()
            .pieces(&ratios);
        assert_eq!(
            by_budget(&pieces),
            [("delta".into(), 15.0), ("proxy".into(), 20.0)]
        );
        let delta = pieces.iter().find(|piece| piece.budget == "delta").unwrap();
        assert_eq!(delta.source, Source::Estimated);
    }

    // A council's reviewer whose log says nothing draws on what the session
    // that asked for it drew on at that hour, and the run's total beyond
    // its logs on what the session drew on as it started.
    #[test]
    fn a_run_s_agent_draws_on_its_session_s_budget() {
        let history = history();
        budgeted(&history, "me", H, "anthropic", Some("delta"), 10.0);
        budgeted(&history, "me", H + 2, "anthropic", Some(""), 10.0);
        budgeted(&history, "r1", H + 1, "anthropic", None, 4.0);
        budgeted(&history, "r1", H + 2, "anthropic", None, 2.0);
        budgeted(&history, "r2", H + 1, "anthropic", Some("cistern"), 1.0);
        run(&history, "council", "me", H, 9.0, &["r1", "r2"]);
        let pieces = Inputs::read(&history, &declared(), H, H + 3)
            .unwrap()
            .pieces(&Ratios::default());
        let at = |hour: i64| -> Vec<(String, f64)> {
            let pieces: Vec<Piece> = pieces.iter().filter(|p| p.hour == hour).cloned().collect();
            by_budget(&pieces)
        };
        // The run's $9 less its logs' $7 stands at its start, as delta's.
        assert_eq!(at(H), [("delta".into(), 12.0)]);
        assert_eq!(at(H + 1), [("cistern".into(), 1.0), ("delta".into(), 4.0)]);
        assert_eq!(at(H + 2), [("proxy".into(), 12.0)]);
    }

    // A run's agents and its total beyond their logs are shown under the
    // session that started it, so they ran on that session's machine,
    // though no agent's own log was brought from there.
    #[test]
    fn a_run_s_agents_take_their_session_s_machine() {
        let history = history();
        budgeted(&history, "me", H, "anthropic", None, 10.0);
        budgeted(&history, "r1", H + 1, "anthropic", None, 4.0);
        budgeted(&history, "here", H + 1, "anthropic", None, 1.0);
        run(&history, "council", "me", H, 9.0, &["r1"]);
        history
            .db
            .execute("UPDATE sessions SET machine = 'teal' WHERE id = 'me'", [])
            .unwrap();
        let pieces = Inputs::read(&history, &declared(), H, H + 2)
            .unwrap()
            .pieces(&Ratios::default());
        let machines = by(&pieces, |piece| piece.machine.clone());
        assert_eq!(
            machines,
            vec![("teal".into(), 19.0), (String::new(), 1.0)],
            "a run's agents weren't counted on their session's machine"
        );
    }

    pub(super) fn turn(
        history: &History,
        session: &str,
        hour: i64,
        model: &str,
        cost: f64,
        quest: Option<&str>,
    ) {
        history
            .db
            .execute(
                "INSERT INTO turns VALUES (?1, ?2, ?3, ?4, 'anthropic', 'agent', ?5,
                 0, 0, 0, 0, 0, ?6, 0, 0, NULL, 0, 0, NULL, NULL)",
                rusqlite::params![
                    session,
                    crate::time::hour_start(hour),
                    hour,
                    model,
                    quest,
                    cost
                ],
            )
            .unwrap();
        history
            .db
            .execute(
                "INSERT OR IGNORE INTO sessions (id, cwd, repo, started) VALUES
                 (?1, '/src/github.com/me/thing', 'github.com/me/thing', 0)",
                [session],
            )
            .unwrap();
    }

    fn fed(history: &History, line: &str) {
        feed::store(history, "proxy", &feed::parse(line).unwrap(), 0.0).unwrap();
    }

    fn hour_text(hour: i64) -> String {
        crate::time::rfc3339(crate::time::hour_start(hour))
    }

    pub(super) fn billed(
        history: &History,
        source: &str,
        hour: i64,
        tool: &str,
        model: &str,
        session: Option<&str>,
        dollars: f64,
    ) {
        let line = serde_json::json!({
            "v": 1, "kind": "billed", "source": source, "hour": hour_text(hour), "tool": tool,
            "model": model, "session": session, "dollars": dollars,
        });
        fed(history, &line.to_string());
    }

    pub(super) fn settle(history: &History, through: i64) {
        fed(
            history,
            &format!(
                r#"{{"v":1,"kind":"settled","source":"warehouse","through":"{}"}}"#,
                hour_text(through)
            ),
        );
    }

    pub(super) const H: i64 = 490_000;

    #[test]
    fn logs_alone_are_list_prices() {
        let history = history();
        turn(&history, "s1", H, "opus", 10.0, Some("Q1"));
        let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
        assert_eq!(total(&pieces), 10.0);
        assert_eq!(weakest(&pieces), Some(Source::List));
    }

    #[test]
    #[expect(
        clippy::float_cmp,
        reason = "each session's bill goes whole to its one piece, so the sums are of whole \
                  dollars and exact"
    )]
    fn a_settled_hour_is_the_bill_split_by_session() {
        let history = history();
        turn(&history, "s1", H, "opus", 10.0, Some("Q1"));
        turn(&history, "s2", H, "opus", 30.0, Some("Q2"));
        billed(&history, "warehouse", H, "pi", "opus", Some("s1"), 8.0);
        billed(&history, "warehouse", H, "pi", "opus", Some("s2"), 25.0);
        billed(&history, "warehouse", H, "pi", "opus", Some("gone"), 3.0);
        billed(&history, "warehouse", H, "river", "opus", None, 1.0);
        settle(&history, H + 1);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
        assert_eq!(total(&pieces), 37.0);
        let quests = by(&pieces, |piece| piece.quest.clone().unwrap_or_default());
        assert_eq!(quests[0], ("Q2".into(), 25.0));
        assert!(
            pieces
                .iter()
                .any(|piece| piece.session == "elsewhere" && piece.dollars == 3.0),
            "a gone session's $3 isn't elsewhere: {pieces:?}"
        );
        assert!(
            !estimated(&pieces),
            "a settled hour's bill was called estimated: {pieces:?}"
        );
    }

    #[test]
    fn an_unsplit_bill_follows_the_logs_shares() {
        let history = history();
        turn(&history, "s1", H, "opus", 10.0, Some("Q1"));
        turn(&history, "s2", H, "opus", 30.0, Some("Q2"));
        billed(&history, "warehouse", H, "pi", "opus", None, 20.0);
        settle(&history, H + 1);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
        let quests = by(&pieces, |piece| piece.quest.clone().unwrap_or_default());
        assert_eq!(quests, vec![("Q2".into(), 15.0), ("Q1".into(), 5.0)]);
    }

    /// A run started from `parent` at `hour`, its agents' sessions `ids`.
    pub(super) fn run(
        history: &History,
        kind: &str,
        parent: &str,
        hour: i64,
        cost: f64,
        ids: &[&str],
    ) {
        history
            .db
            .execute(
                "INSERT INTO runs VALUES (?1, 'a1', ?2, 'opus', 'critic', ?3, ?4, NULL, ?5,
                 0, 0, 0, 0, ?6)",
                rusqlite::params![
                    format!("{kind}-1"),
                    kind,
                    parent,
                    crate::time::hour_start(hour),
                    cost,
                    serde_json::to_string(ids).unwrap()
                ],
            )
            .unwrap();
    }

    // A council whose reviewers keep logs counts once, at the hours they
    // worked, as the council's work under the session that asked for it.
    #[test]
    fn a_logged_council_is_counted_once_as_its_work() {
        let history = history();
        turn(&history, "me", H, "opus", 10.0, Some("Q1"));
        turn(&history, "r1", H + 1, "opus", 4.0, None);
        run(&history, "council", "me", H, 5.0, &["r1", "r2"]);
        let pieces = read(&history, H, H + 2).unwrap().pieces(&Ratios::default());
        assert!((total(&pieces) - 15.0).abs() < 1e-9, "{pieces:?}");
        let reviewer: Vec<&Piece> = pieces.iter().filter(|p| p.hour == H + 1).collect();
        assert_eq!(reviewer.len(), 1);
        assert_eq!(
            (
                reviewer[0].kind.as_str(),
                reviewer[0].persona.as_str(),
                reviewer[0].session.as_str(),
                reviewer[0].quest.as_deref(),
            ),
            ("subagent:council", "critic", "me", Some("Q1"))
        );
        let lump: f64 = pieces
            .iter()
            .filter(|p| p.hour == H && p.kind == "subagent:council")
            .map(|p| p.dollars)
            .sum();
        assert!((lump - 1.0).abs() < 1e-9, "{pieces:?}");
    }

    // An agent whose turns fall in several hours and models counts all of
    // them against its run, not only one hour's.
    #[test]
    fn a_council_agent_over_several_hours_is_taken_from_its_run_whole() {
        let history = history();
        turn(&history, "me", H, "opus", 10.0, Some("Q1"));
        turn(&history, "r1", H + 1, "opus", 3.0, None);
        turn(&history, "r1", H + 2, "opus", 0.5, None);
        turn(&history, "r1", H + 2, "haiku", 0.5, None);
        run(&history, "council", "me", H, 5.0, &["r1"]);
        let pieces = read(&history, H, H + 3).unwrap().pieces(&Ratios::default());
        assert!((total(&pieces) - 15.0).abs() < 1e-9, "{pieces:?}");
        let lump: f64 = pieces
            .iter()
            .filter(|p| p.hour == H && p.kind == "subagent:council")
            .map(|p| p.dollars)
            .sum();
        assert!(
            (lump - 1.0).abs() < 1e-9,
            "the run's lump should be its total less all its agent's hours: {pieces:?}"
        );
    }

    // A fleet keeps no logs, so its total stands where it started.
    #[test]
    fn a_fleet_without_logs_keeps_its_total() {
        let history = history();
        turn(&history, "me", H, "opus", 10.0, Some("Q1"));
        run(&history, "fleet", "me", H, 5.0, &["f1"]);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
        let sum = total(&pieces);
        assert!((sum - 15.0).abs() < 1e-9, "the hour came to {sum}, not 15");
        let fleet = by(&pieces, |piece| piece.kind.clone());
        assert!(fleet.contains(&("subagent:fleet".into(), 5.0)), "{fleet:?}");
        let quests = by(&pieces, |piece| piece.quest.clone().unwrap_or_default());
        assert_eq!(quests, vec![("Q1".into(), 15.0)]);
    }

    // A run whose list of agents can't be read names none, and the rest
    // still read: the history reads them all at once.
    #[test]
    fn a_run_whose_agents_cant_be_read_keeps_its_total() {
        let history = history();
        turn(&history, "me", H, "opus", 10.0, Some("Q1"));
        run(&history, "fleet", "me", H, 5.0, &["f1"]);
        history
            .db
            .execute("UPDATE runs SET sessions = 'not a list'", [])
            .unwrap();
        let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
        assert!((total(&pieces) - 15.0).abs() < 1e-9, "{pieces:?}");
    }

    // A swarm's agent is its own agent, named, in its quest, and takes its
    // share of a bill that came without a split.
    #[test]
    fn a_swarm_s_agent_takes_its_share() {
        let history = history();
        turn(&history, "me", H, "opus", 10.0, Some("Q1"));
        turn(&history, "acp", H, "sonnet", 30.0, Some("Q2"));
        history
            .db
            .execute(
                "UPDATE sessions SET kind = 'swarm', name = 'acp@team' WHERE id = 'acp'",
                [],
            )
            .unwrap();
        billed(&history, "warehouse", H, "pi", "opus", None, 5.0);
        billed(&history, "warehouse", H, "pi", "sonnet", None, 15.0);
        settle(&history, H + 1);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
        let agent = pieces.iter().find(|p| p.session == "acp").unwrap();
        assert_eq!(
            (
                agent.kind.as_str(),
                agent.persona.as_str(),
                agent.quest.as_deref()
            ),
            ("subagent:swarm", "acp@team", Some("Q2"))
        );
        let spent = agent.dollars;
        assert!(
            (spent - 15.0).abs() < 1e-9,
            "the agent spent {spent}, not 15"
        );
        let sum = total(&pieces);
        assert!((sum - 20.0).abs() < 1e-9, "the hour came to {sum}, not 20");
    }

    // A bill without a split goes to the pieces on its own model, since
    // models are priced apart; a model no log names follows every piece.
    #[test]
    fn an_unsplit_bill_stays_on_its_model() {
        let history = history();
        turn(&history, "s1", H, "opus", 10.0, Some("Q1"));
        turn(&history, "s2", H, "sonnet", 30.0, Some("Q2"));
        billed(&history, "warehouse", H, "pi", "opus", None, 8.0);
        billed(&history, "warehouse", H, "pi", "sonnet", None, 20.0);
        billed(&history, "warehouse", H, "pi", "other", None, 4.0);
        settle(&history, H + 1);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
        let quests = by(&pieces, |piece| piece.quest.clone().unwrap_or_default());
        assert_eq!(quests, vec![("Q2".into(), 23.0), ("Q1".into(), 9.0)]);
    }

    #[test]
    fn a_live_hour_is_the_meter_with_the_rest_other_tools() {
        let history = history();
        turn(&history, "s1", H, "opus", 10.0, None);
        billed(&history, "meter", H, "all", "opus", None, 12.0);
        let ratios = Ratios::fixed(&[("opus", 0.85)]);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&ratios);
        let sum = total(&pieces);
        assert!((sum - 12.0).abs() < 1e-9, "the hour came to {sum}, not 12");
        let tools = by(&pieces, |piece| piece.tool.clone());
        assert_eq!(tools[0].0, "pi");
        let pi = tools[0].1;
        assert!((pi - 8.5).abs() < 1e-9, "pi was given {pi}, not 8.5");
        assert_eq!(weakest(&pieces), Some(Source::Meter));
    }

    // The meter says each model's spend, so what pi's logs don't account
    // for keeps its model: a model no log names is other tools' on it, and
    // a model the meter doesn't name is drawn from what's left over.
    #[test]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a few dollars in rounded cents are far inside i64"
    )]
    fn a_live_hour_s_other_tools_keep_their_models() {
        let history = history();
        turn(&history, "s1", H, "opus", 10.0, None);
        turn(&history, "s2", H, "sonnet", 2.0, None);
        billed(&history, "meter", H, "all", "opus", None, 12.0);
        billed(&history, "meter", H, "all", "gemini", None, 5.0);
        let ratios = Ratios::fixed(&[("opus", 0.85), ("sonnet", 1.0)]);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&ratios);
        let sum = total(&pieces);
        assert!((sum - 17.0).abs() < 1e-9, "the hour came to {sum}, not 17");
        let mut models = by(&pieces, |piece| format!("{} {}", piece.tool, piece.model));
        models.sort_by(|one, other| one.0.cmp(&other.0));
        let rounded: Vec<(String, i64)> = models
            .into_iter()
            .map(|(name, dollars)| (name, (dollars * 100.0).round() as i64))
            .collect();
        assert_eq!(
            rounded,
            [
                // $8.50 left over, of which sonnet's $2 is drawn evenly.
                ("other gemini".into(), 382),
                ("other opus".into(), 268),
                ("pi opus".into(), 850),
                ("pi sonnet".into(), 200),
            ]
        );
    }

    #[test]
    fn after_the_bill_the_logs_are_estimated_by_the_ratio_learned() {
        let history = history();
        turn(&history, "s1", H, "opus", 10.0, None);
        billed(&history, "warehouse", H - 10, "pi", "opus", None, 1.0);
        settle(&history, H - 9);
        let ratios = Ratios::fixed(&[("opus", 0.8)]);
        let pieces = read(&history, H, H + 1).unwrap().pieces(&ratios);
        let sum = total(&pieces);
        assert!((sum - 8.0).abs() < 1e-9, "the hour came to {sum}, not 8");
        assert_eq!(weakest(&pieces), Some(Source::Estimated));
    }
}

#[cfg(test)]
#[path = "series_billed_tests.rs"]
mod billed_tests;

#[cfg(test)]
#[path = "series_run_quest_tests.rs"]
mod run_quest_tests;
