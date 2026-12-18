//! Why an armed node stops no machine at a look: for each machine
//! root's file names, the one thing that keeps this node from
//! stopping it then ([`Why`]), said in the look's kept line beside
//! what the look found ([`Said`]). A machine that stands empty and
//! armed while nothing stops it is else explained only by reading a
//! node's log against a day of its lines.
//!
//! It is read from what the look already holds and asks nothing:
//! the look's own line, what the realm's balance said of each
//! machine before the watch took it ([`Weighing`]), and the count
//! the watch holds of one fewer ([`balance::Watch::fewer`]). It
//! says why no asking is due, never how an asking went: one that is
//! due says so, and the asking's own lines say the rest.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use serde::Serialize;

use super::armed::May;
use super::passes::{self, Passed, Passes};
use super::unstarted::Start;
use super::{Line, Looking, acts, is_none, keep, keep_as};
use crate::balance::{self, Act, Emptiest, Reading};

/// The one thing that keeps a node from stopping a machine at a
/// look: the first of these that is so, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Why {
    /// The node began to look too lately to be the one to act
    /// ([`Line::listening`]).
    Listening,
    /// It stands down to another node ([`Line::yields_to`]), or for
    /// an emptying to the node that empties
    /// ([`super::ToEmpty::yields_to`]).
    StandsDown,
    /// Another machine that looks is unknown still
    /// ([`Line::unknown`]).
    Unknown,
    /// The machine is the node's own.
    Own,
    /// Its way in says it is stopped.
    Stopped,
    /// It is kept by its own word.
    Kept,
    /// It refuses work, so it is none of those weighed.
    Refuses,
    /// The look's reading weighs no such machine, and the node
    /// keeps it as one another stopped that left its records
    /// ([`super::left`]): nothing proves it stopped.
    Left,
    /// The look's reading weighs no such machine.
    Unweighed,
    /// A placer root names lists it to place runs on, so the look
    /// read past it ([`passes::Why::Listed`]).
    Listed,
    /// It booted lately, by this node's own reading that it stood
    /// stopped, so the look read past it ([`passes::Why::Booted`]).
    Booted,
    /// The node's watch counts no one fewer.
    NoFewer,
    /// Its watch counts one fewer of another machine.
    Another,
    /// The machine is the one that would go first, with work in
    /// hand ([`balance::at_work`]): said beside the count where
    /// the watch carried it past this look, the one look alone at
    /// which its cores read taken and its node said no run.
    AtWork,
    /// Its watch counts one fewer of the machine and hasn't for
    /// long enough.
    Quiet,
    /// Its watch would stop or empty the machine at this look.
    Due,
}

/// What a look says of one machine root armed the node for.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Entry {
    /// The machine.
    machine: String,
    /// How many sessions it holds, as this node knows them.
    sessions: usize,
    /// How many heavy runs it says it has in hand: said only of the
    /// machine that would go first, where it says a count.
    #[serde(skip_serializing_if = "Option::is_none")]
    in_hand: Option<u32>,
    /// What keeps this node from stopping it.
    why: Why,
    /// What holds its start, where it reads stopped or left and the
    /// node read what it holds of its starts ([`Start`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<Start>,
    /// The machine that why is about, where it is about another:
    /// the node stood down to, the first one unknown, the one the
    /// watch counts one fewer of, or the one a start asks first.
    #[serde(skip_serializing_if = "Option::is_none")]
    of: Option<String>,
    /// For how many seconds the watch has counted one fewer of it,
    /// where that isn't yet long enough or this look says no act.
    #[serde(skip_serializing_if = "Option::is_none")]
    quiet: Option<i64>,
}

impl Entry {
    /// The machine it is of.
    pub(super) fn machine(&self) -> &str {
        &self.machine
    }

    /// Whether what keeps the node from stopping it is that it
    /// reads stopped.
    pub(super) fn stopped(&self) -> bool {
        self.why == Why::Stopped
    }

    /// Says it left the node's records, where the look's reading
    /// weighs no row of it and so it says nothing else: answers
    /// whether it says so now.
    pub(super) fn left(&mut self) -> bool {
        if self.why == Why::Unweighed {
            self.why = Why::Left;
        }
        self.why == Why::Left
    }

    /// Says what holds its start, and the machine asked first where
    /// that is another.
    pub(super) fn unstarted(&mut self, start: Start, of: Option<String>) {
        self.start = Some(start);
        self.of = of;
    }
}

/// What a look's reading says of the machines, taken before the
/// watch holds the reading: each machine's sessions, those stopped,
/// and the pack's own lists.
#[derive(Debug, Default)]
pub(super) struct Weighing {
    sessions: BTreeMap<String, usize>,
    stopped: BTreeSet<String>,
    weighed: Vec<String>,
    kept: Vec<String>,
    refusing: Vec<String>,
    emptiest: Option<Emptiest>,
    passed: Passes,
}

impl Weighing {
    /// What `reading` says of the machines.
    pub(super) fn of(reading: &Reading) -> Self {
        let rows = reading.machines.iter();
        let stopped = rows.clone().filter(|row| row.stopped.is_some());
        let pack = reading.pack.as_deref();
        let listed = |list: fn(&balance::Pack) -> &Vec<String>| {
            pack.map(|pack| list(pack).clone()).unwrap_or_default()
        };
        Self {
            sessions: rows
                .map(|row| (row.machine.clone(), row.busy.saturating_add(row.idle)))
                .collect(),
            stopped: stopped.map(|row| row.machine.clone()).collect(),
            weighed: listed(|pack| &pack.weighed),
            kept: listed(|pack| &pack.kept),
            refusing: listed(|pack| &pack.refusing),
            emptiest: pack.and_then(|pack| pack.emptiest.clone()),
            passed: Passes::new(),
        }
    }

    /// The same, of a look that read `past` these machines.
    pub(super) fn past(self, past: &Passes) -> Self {
        let passed = past.clone();
        Self { passed, ..self }
    }

    /// The machine that would go first, where it is `machine`.
    fn first(&self, machine: &str) -> Option<&Emptiest> {
        (self.emptiest.as_ref()).filter(|one| one.machine == machine)
    }
}

impl Looking {
    /// What the look that made `line` says of each machine the node
    /// `may` stop, in the order of their names, by what its reading
    /// said before the watch took it (`weighing`).
    pub(super) fn whys(&self, line: &Line, may: &May, weighing: &Weighing) -> Vec<Entry> {
        let counted = self.watch.fewer();
        (may.keys())
            .map(|machine| {
                let first = weighing.first(machine);
                let known = weighing.sessions.get(machine).copied().unwrap_or(0);
                let (why, of, quiet) = why(machine, line, may, weighing, counted);
                Entry {
                    machine: machine.clone(),
                    sessions: first.map_or(known, |one| one.sessions),
                    in_hand: first.and_then(|one| one.in_hand),
                    why,
                    start: None,
                    of,
                    quiet,
                }
            })
            .collect()
    }
}

/// What keeps the node whose look made `line` from stopping
/// `machine`, with the machine that is about and the seconds the
/// watch has `counted` one fewer of it, where either is said.
fn why(
    machine: &str,
    line: &Line,
    may: &May,
    weighing: &Weighing,
    counted: Option<(&str, i64)>,
) -> (Why, Option<String>, Option<i64>) {
    let of = |why, other: &str| (why, Some(other.to_owned()), None);
    let alone = |why| (why, None, None);
    let listed = |list: &[String]| list.iter().any(|one| one == machine);
    if line.listening {
        return alone(Why::Listening);
    }
    let due = |act| acts::due_to(line, may, act) == Some(machine);
    // A node that stands down from stops may still be the one to
    // empty, and says so of the machine it is to empty.
    if let Some(other) = line.yields_to.as_ref().filter(|_| !due(Act::Empty)) {
        return of(Why::StandsDown, other);
    }
    if let Some(other) = line.unknown.first() {
        return of(Why::Unknown, other);
    }
    if machine == line.machine {
        return alone(Why::Own);
    }
    if weighing.stopped.contains(machine) {
        return alone(Why::Stopped);
    }
    if listed(&weighing.kept) {
        return alone(Why::Kept);
    }
    if listed(&weighing.refusing) {
        return alone(Why::Refuses);
    }
    if !listed(&weighing.weighed) {
        return alone(Why::Unweighed);
    }
    // One the look read past for its placer's list or its boot is
    // weighed and never the one its watch counts.
    match weighing.passed.get(machine) {
        Some(passes::Why::Listed) => return alone(Why::Listed),
        Some(passes::Why::Booted) => return alone(Why::Booted),
        _ => {}
    }
    let at_work = || weighing.first(machine).is_some_and(balance::at_work);
    // The node that empties, where its watch would empty the
    // machine and this node stands down for emptyings. Where no
    // node empties, the machine is due as one to stop is: the log
    // says that no file has this node empty.
    let would_empty = (line.would.as_ref())
        .filter(|would| would.act == Act::Empty && would.machine.as_deref() == Some(machine));
    let other = would_empty.and(line.to_empty.yields_to.as_ref());
    let by_none = would_empty.is_some() && line.acts && !line.to_empty.empties;
    match (counted, other) {
        (Some((other, _)), _) if other != machine => of(Why::Another, other),
        (Some(_), _) if due(Act::Stop) || due(Act::Empty) => alone(Why::Due),
        (Some(_), Some(other)) => of(Why::StandsDown, other),
        (Some(_), None) if by_none => alone(Why::Due),
        (Some((_, quiet)), None) if at_work() => (Why::AtWork, None, Some(quiet)),
        (Some((_, quiet)), None) => (Why::Quiet, None, Some(quiet)),
        (None, _) if at_work() => alone(Why::AtWork),
        (None, _) => alone(Why::NoFewer),
    }
}

/// A look's line as it is kept: what the look found and, where root
/// armed the node, what it says of each machine it may stop and of
/// those its reading passed to name another ([`super::passes`]).
#[derive(Debug, Serialize)]
pub(super) struct Said {
    #[serde(flatten)]
    line: Line,
    machines: Vec<Entry>,
    /// The machines passed, [`super::NAMED_AT_MOST`] at the most.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    passed: Vec<Passed>,
    /// How many more were passed than `passed` names.
    #[serde(skip_serializing_if = "is_none")]
    passed_more: usize,
}

impl Said {
    /// The `line` of a look that says `machines`, none where the
    /// node only looks.
    pub(super) fn of(line: Line, machines: Vec<Entry>) -> Self {
        Self {
            line,
            machines,
            passed: Vec::new(),
            passed_more: 0,
        }
    }

    /// The same, of a look whose reading `passed` these to name
    /// another, and `more` unnamed.
    pub(super) fn past(self, passed: Vec<Passed>, more: usize) -> Self {
        Self {
            passed,
            passed_more: more,
            ..self
        }
    }

    /// Keeps it in `folder` as a look's line is kept ([`keep`]): one
    /// that says no machine and passed none is that line and nothing
    /// more.
    pub(super) fn keep(&self, folder: &Path) -> io::Result<bool> {
        if self.machines.is_empty() && self.passed.is_empty() {
            return keep(folder, &self.line);
        }
        keep_as(folder, &self.line.at, self)
    }
}
