//! What the node reads of itself said to its tray
//! ([`crate::sense::kept`]): a line for each cell and each machine it
//! lists, as the sessions or the machines move and each minute
//! besides. A cell that senses one is told as its record moves, from
//! the node's own lists, so no place asks the node again and again to
//! learn a cell went idle; and the minute's saying keeps each unit the
//! tray holds, which it lets go of once nothing said it for a day.
//!
//! Only what moved is read. A session's move reads no machine: each
//! is said as it stood when last read, with the sessions it runs
//! now. A machine's move that names it ([`Shared::machine_moved`])
//! reads that machine and says its line alone. Every machine is
//! read where a move named none and each minute, so how a machine
//! stands by something no move tells of, a link let in or left to
//! rest, is said within the minute.
//!
//! A machine's line says what its record holds of its system, its
//! harness, its node and its disks too ([`super::machine_said`]),
//! this machine's from its own minute's measure.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::machine_said::{Steps, Stood};
use crate::facts::{self, Readiness};
use crate::node::{Shared, ticking};
use crate::record::{Session, State};
use crate::sense::Unit;
use crate::sense::changes::MOST_AT_ONCE;
use crate::sense::kept::{CELLS, MACHINES};
use crate::store::Store;

/// How often every line is said again where nothing moved.
const SAID_EVERY: Duration = Duration::from_secs(60);

/// How long what the node ended saying of its lists for a place
/// stands for any that begins to sense, itself asking again among
/// them, in milliseconds: so places that ask again and again have
/// the lists said once a second past each saying at the most, while
/// a move of them is said as it comes whatever is asked.
const SAID_STANDS: i64 = 1_000;

/// Whether what the node ended saying of its lists at `last`, if it
/// has, still stands at `now`, each in milliseconds since the epoch.
fn stands(last: Option<i64>, now: i64) -> bool {
    last.is_some_and(|last| (0..SAID_STANDS).contains(&now.saturating_sub(last)))
}

/// `unit` and `fields` as a line, where `unit` is one a line may be
/// of: a session or a machine whose name no unit holds is said of by
/// no line, rather than one the tray refuses each minute.
fn line(unit: String, fields: Map<String, Value>) -> Option<Value> {
    Unit::parse(&unit).ok()?;
    let mut line = Map::new();
    line.insert("unit".to_owned(), Value::String(unit));
    line.insert("fields".to_owned(), Value::Object(fields));
    Some(Value::Object(line))
}

/// The line of `session`, as the node `here` lists it.
fn cell(here: &str, session: &Session) -> Option<Value> {
    let mut fields = Map::new();
    fields.insert("state".to_owned(), json!(session.state));
    fields.insert("machine".to_owned(), json!(session.machine));
    if let Some(quest) = &session.quest {
        fields.insert("quest".to_owned(), json!(quest));
    }
    if let Some(title) = &session.title {
        fields.insert("title".to_owned(), json!(title));
    }
    let unit = format!("{CELLS}/{here}/{}/{}", session.machine, session.address);
    line(unit, fields)
}

/// The line of the machine `name`, as the node `here` lists it, which
/// stands as `stood` says and runs `sessions` sessions.
fn machine(here: &str, name: &str, stood: &Stood, sessions: usize) -> Option<Value> {
    let mut fields = stood.said.clone();
    fields.insert("reach".to_owned(), json!(stood.reach));
    fields.insert("sessions".to_owned(), json!(sessions));
    line(format!("{MACHINES}/{here}/{name}"), fields)
}

/// The line of each of `sessions` the node `here` lists.
fn cell_lines(here: &str, sessions: &[Session]) -> Vec<Value> {
    let said = sessions.iter().filter_map(|session| cell(here, session));
    said.collect()
}

/// The line of each machine of `reach`, by its name, as the node
/// `here` lists it: each counts those of `sessions` on it that run.
fn machine_lines<'a>(
    here: &str,
    sessions: &[Session],
    reach: impl Iterator<Item = (&'a str, &'a Stood)>,
) -> Vec<Value> {
    let runs = |name: &str| {
        let on = |session: &&Session| session.machine == name;
        let live = |session: &&Session| matches!(session.state, State::Busy | State::Idle);
        sessions.iter().filter(on).filter(live).count()
    };
    reach
        .filter_map(|(name, reach)| machine(here, name, reach, runs(name)))
        .collect()
}

/// Each line of `sessions` and of `machines` the node `here` lists,
/// by source: this machine is ready, being the one that says so, and
/// each counts the sessions on it that run. Each disk is settled
/// against the step `steps` last said of it.
fn lines(
    here: &str,
    sessions: &[Session],
    machines: &[facts::Machine],
    steps: &mut Steps,
) -> [(&'static str, Vec<Value>); 2] {
    whole(here, sessions, &read_as(machines, steps))
}

/// How each of `machines` stands by its record, by its name, each
/// disk settled against the step `steps` last said of it.
fn read_as(machines: &[facts::Machine], steps: &mut Steps) -> Reach {
    let stood = |one: &facts::Machine| (one.name.clone(), Stood::of(one, steps));
    machines.iter().map(stood).collect()
}

/// How each machine the node lists stood when last read, by its
/// name: each other one, and this one where its measure was read.
pub(super) type Reach = BTreeMap<String, Stood>;

/// The turn to say each cell and machine the node lists: when a
/// saying for a place that began to sense last ended, in
/// milliseconds since the epoch, and the step each machine's disks
/// were last said at, which whoever holds the turn settles them
/// against.
#[derive(Debug, Default)]
pub(super) struct Turn {
    asked: Option<i64>,
    steps: Steps,
}

/// The machines whose moves named them since the node last said its
/// lists, with how many moves named one. Every move of a machine
/// wakes the one saying the lists by a count alone, so where that
/// count grew by more than this one some move named no machine.
#[derive(Debug, Default)]
pub(super) struct Named {
    machines: BTreeSet<String>,
    moves: u64,
}

impl Named {
    /// Counts a move that named `machine`.
    pub(super) fn name(&mut self, machine: String) {
        self.machines.insert(machine);
        self.moves += 1;
    }
}

/// What moved, that the node says its lists again.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Moved {
    /// The sessions, and no machine.
    Sessions,
    /// These machines alone, each named by its move.
    Machines(BTreeSet<String>),
    /// Anything: some move named no machine, or the minute came.
    Anything,
}

/// What moved over `moves` moves of the machines, `named` being
/// those that named one: the machines named where every move did,
/// and anything where one didn't.
pub(super) fn owed(named: Named, moves: u64) -> Moved {
    if named.moves == moves {
        Moved::Machines(named.machines)
    } else {
        Moved::Anything
    }
}

/// Each cell of `sessions`, this machine and each machine of
/// `reach` as lines of the node `here`, by source: this machine is
/// ready, being the one that says so, with what its measure gave its
/// line where that was read.
fn whole(here: &str, sessions: &[Session], reach: &Reach) -> [(&'static str, Vec<Value>); 2] {
    let own = reach.get(here).cloned();
    let own = own.unwrap_or_else(|| Readiness::Ready.into()).ready();
    let others = reach.iter().filter(|(name, _)| *name != here);
    let others = others.map(|(name, stood)| (name.as_str(), stood));
    let all = std::iter::once((here, &own)).chain(others);
    let machines = machine_lines(here, sessions, all);
    [(CELLS, cell_lines(here, sessions)), (MACHINES, machines)]
}

/// Each line the node `here` says as `moved` did, by source, of
/// `sessions` and of the other machines, keeping in `reach` how each
/// stood when last read. `read` reads how the machines it is given
/// the names of stand, or every one given none, and is asked only for
/// what moved. A session's move reads none: each machine is said as it
/// last stood, with the sessions it runs now. A machine's move reads
/// that machine and says its line alone, or nothing of one the node
/// lists no more. Every machine is read where anything may have
/// moved, or none was read yet.
pub(super) fn said_at(
    here: &str,
    moved: Moved,
    reach: &mut Option<Reach>,
    sessions: &[Session],
    read: impl FnOnce(Option<&BTreeSet<String>>) -> Reach,
) -> [(&'static str, Vec<Value>); 2] {
    let Some(kept) = reach.as_mut().filter(|_| moved != Moved::Anything) else {
        let kept = reach.insert(read(None));
        return whole(here, sessions, kept);
    };
    let Moved::Machines(named) = moved else {
        return whole(here, sessions, kept);
    };
    let mut read = read(Some(&named));
    read.retain(|name, _| named.contains(name));
    kept.retain(|name, _| !named.contains(name));
    let stand = read.iter().map(|(name, stood)| (name.as_str(), stood));
    let machines = machine_lines(here, sessions, stand);
    kept.append(&mut read);
    [(CELLS, Vec::new()), (MACHINES, machines)]
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Says to the tray each line no receptor here reads, for as long
    /// as the node runs: what it reads of itself, and what its maker
    /// reads for it ([`Self::read_through_maker`]).
    pub(in crate::node) async fn say_unread(self) {
        tokio::join!(self.clone().say_kept(), self.read_through_maker());
    }

    /// Takes in that the store told the machine `name` moved: it is
    /// named for the one saying the lists, which then reads it alone.
    pub(in crate::node) fn machine_moved(&self, name: String) {
        let named = self.sensing.tray.named.lock();
        named.unwrap_or_else(PoisonError::into_inner).name(name);
        self.said.machines_moved();
    }

    /// The other machines the node lists, as heard: those of `named`,
    /// asked for by name so that no other is read, or every one where
    /// none is named.
    fn others_heard(&self, named: Option<&BTreeSet<String>>) -> Vec<facts::Machine> {
        let others = named.map_or_else(|| self.others(), |named| self.others_named(named));
        self.as_heard(others)
    }

    /// The machines the node lists as their lines read them: this
    /// one as its minute's measure found it, once there has been one,
    /// said ready as the one saying so, and each other one as heard.
    /// Those of `named` alone, or every one where none is named.
    fn machines_said(&self, named: Option<&BTreeSet<String>>) -> Vec<facts::Machine> {
        let own = named.is_none_or(|named| named.contains(&self.machine));
        let measured = self.measured.lock();
        let measured = measured.unwrap_or_else(PoisonError::into_inner).clone();
        let ready = |mut own: facts::Machine| {
            own.state = Readiness::Ready;
            own
        };
        let own = measured.filter(|_| own).map(ready);
        own.into_iter().chain(self.others_heard(named)).collect()
    }

    /// How the machines the node lists stand by their records
    /// ([`Self::machines_said`]), by name: those of `named` alone, or
    /// every one where none is named, the steps of any other then
    /// kept no longer.
    fn machines_read(&self, named: Option<&BTreeSet<String>>, steps: &mut Steps) -> Reach {
        let machines = self.machines_said(named);
        if named.is_none() {
            steps.keep(&machines.iter().map(|one| &one.name[..]).collect());
        }
        self.steps_begun(&machines, steps);
        read_as(&machines, steps)
    }

    /// Begins in `steps` each of `machines` it keeps no step of at
    /// the steps its line rested at in the tray, so the first
    /// reading of a machine since the node started settles against
    /// what the node before it last said.
    fn steps_begun(&self, machines: &[facts::Machine], steps: &mut Steps) {
        let tray = &self.sensing.tray;
        for one in machines {
            steps.begin(&one.name, || tray.steps_rested(&self.machine, &one.name));
        }
    }

    /// The sessions a saying as `moved` did counts or says: every one,
    /// but at a move of machines already read those on the machines
    /// named alone, whose lines are all it says. Many machines make
    /// many such moves a minute, and a copy of every session at each
    /// costs the whole of each.
    fn sessions_said(&self, moved: &Moved, read: bool) -> Vec<Session> {
        let node = self.lock();
        match moved {
            Moved::Machines(named) if read => {
                let on = |session: &&Session| named.contains(&session.machine);
                node.state.each_session().filter(on).cloned().collect()
            }
            Moved::Machines(_) | Moved::Sessions | Moved::Anything => node.state.sessions(),
        }
    }

    /// Says what the node reads of itself to its tray as the sessions
    /// or the machines move, and each minute, reading only what moved
    /// ([`said_at`]).
    async fn say_kept(self) {
        let mut sessions = self.said.sessions.subscribe();
        let mut machines = self.said.machines.subscribe();
        let mut every = ticking(SAID_EVERY);
        let (mut reach, mut seen) = (None, *machines.borrow_and_update());
        loop {
            let moved = tokio::select! {
                told = sessions.changed() => {
                    if told.is_err() { return }
                    Moved::Sessions
                }
                told = machines.changed() => {
                    if told.is_err() { return }
                    let before = std::mem::replace(&mut seen, *machines.borrow_and_update());
                    let named = self.sensing.tray.named.lock();
                    let named = std::mem::take(&mut *named.unwrap_or_else(PoisonError::into_inner));
                    owed(named, seen.wrapping_sub(before))
                }
                _ = every.tick() => Moved::Anything,
            };
            self.say_kept_moved(moved, &mut reach).await;
        }
    }

    /// Says each cell and machine the node lists now to its tray for a
    /// place that begins to sense, so its first line holds how things
    /// stand: unless a saying for any place, itself among them, ended
    /// within the second stands for it. A place asking while one is
    /// under way waits for it to end, so of places asking at once only
    /// the first has the lists said. A saying of the node's own, at a
    /// move or each minute, stands for none, since it may be of the
    /// lists before the node knew its own machine.
    pub(super) async fn say_kept_for_one_asking(&self) {
        self.say_kept_asking_by(|| jiff::Timestamp::now().as_millisecond())
            .await;
    }

    /// As [`Self::say_kept_for_one_asking`], by the time `clock` reads,
    /// in milliseconds since the epoch, as the saying begins and ends.
    pub(super) async fn say_kept_asking_by(&self, clock: impl Fn() -> i64) {
        let mut turn = self.sensing.tray.kept_said.lock().await;
        if !stands(turn.asked, clock()) && self.say_kept_lists(&mut turn.steps).await {
            turn.asked = Some(clock());
        }
    }

    /// Says what the node lists to its tray as `moved` did, once any
    /// saying under way has ended, keeping in `reach` how each other
    /// machine stood when last read.
    async fn say_kept_moved(&self, moved: Moved, reach: &mut Option<Reach>) {
        let mut turn = self.sensing.tray.kept_said.lock().await;
        let sessions = self.sessions_said(&moved, reach.is_some());
        let steps = &mut turn.steps;
        let read = |named: Option<&BTreeSet<String>>| self.machines_read(named, steps);
        let lines = said_at(&self.machine, moved, reach, &sessions, read);
        self.say_lines(lines).await;
    }

    /// Says each cell and machine the node lists now to its tray,
    /// each disk settled against the step `steps` last said of it.
    /// Whether they were said ([`Self::say_lines`]).
    async fn say_kept_lists(&self, steps: &mut Steps) -> bool {
        let sessions = self.lock().state.sessions();
        let machines = self.machines_said(None);
        steps.keep(&machines.iter().map(|one| &one.name[..]).collect());
        self.steps_begun(&machines, steps);
        let lines = lines(&self.machine, &sessions, &machines, steps);
        self.say_lines(lines).await
    }

    /// Says `lines`, by source, to the tray as the node's own word, on
    /// a thread of its own, saying where the tray refused any: a line
    /// the node says of itself is refused only by a fault of its own.
    /// Whether they were said, the thread saying them having run to
    /// its end.
    async fn say_lines(&self, lines: [(&'static str, Vec<Value>); 2]) -> bool {
        let now = jiff::Timestamp::now().as_millisecond();
        let sensing = Arc::clone(&self.sensing);
        let taken = tokio::task::spawn_blocking(move || {
            let mut why = Vec::new();
            for (source, lines) in &lines {
                for some in lines.chunks(MOST_AT_ONCE) {
                    match sensing.tray.found(source, some, now) {
                        Ok(found) => why.extend(found.why),
                        Err(refused) => why.push(refused),
                    }
                }
            }
            (why, sensing.tray.rested())
        });
        let Ok((why, unrested)) = taken.await else {
            return false;
        };
        if let Some(why) = why.first() {
            said!("the tray refused what the node says of its cells and machines: {why}");
        }
        if let Some(line) = unrested {
            said!("{line}");
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A session of `machine` at `address` that stands as `state`.
    fn session(machine: &str, address: &str, state: State) -> Session {
        let mut session: Session = serde_json::from_value(json!({
            "id": address.to_lowercase(), "address": address, "machine": machine,
            "groups": [], "state": "busy", "at": "2026-12-04T19:00:00Z",
        }))
        .expect("a session");
        session.state = state;
        session
    }

    /// A machine named `name` that stands as `reach`.
    fn machine_of(name: &str, reach: Readiness) -> facts::Machine {
        let mut machine = facts::measure(name, &facts::Sources::nowhere());
        machine.state = reach;
        machine
    }

    // A place told of the network reads each cell and machine from the
    // node that lists it: this machine always ready, each counting the
    // sessions on it that run, and a name no unit holds left unsaid.
    #[test]
    fn each_cell_and_machine_the_node_lists_is_a_line_of_its_own() {
        let sessions = [
            session("tern", "AAAAAA", State::Busy),
            session("skiff", "BBBBBB", State::Idle),
            session("skiff", "CCCCCC", State::Ended),
            session("a skiff", "DDDDDD", State::Idle),
        ];
        let machines = [
            machine_of("tern", Readiness::Unreachable),
            machine_of("skiff", Readiness::Stopped),
        ];
        let steps = &mut Steps::default();
        let [(cells, cells_said), (machines, machines_said)] =
            lines("tern", &sessions, &machines, steps);
        assert_eq!(
            (cells, machines),
            (CELLS, MACHINES),
            "each source's lines are said under its name"
        );
        assert_eq!(
            cells_said.len(),
            3,
            "a machine named as no unit is says no cell"
        );
        assert_eq!(
            cells_said[1],
            json!({"unit": "cells/tern/skiff/BBBBBB", "fields": {
                "state": "idle", "machine": "skiff",
            }}),
            "a cell is said under the machine it runs on, with no quest or title it lacks"
        );
        assert_eq!(
            machines_said,
            [
                json!({"unit": "machines/tern/tern", "fields": {"reach": "ready", "sessions": 1}}),
                json!({"unit": "machines/tern/skiff", "fields": {
                    "reach": "stopped", "sessions": 1,
                }}),
            ],
            "this machine is ready, as the one saying so, and an ended session runs nowhere"
        );
        for (source, said) in [(CELLS, &cells_said), (MACHINES, &machines_said)] {
            for line in said {
                assert!(crate::sense::kept::said(line).is_ok(), "{source}: {line}");
            }
        }
    }

    // A place that asks again and again has the node's lists said once
    // a second at the most: a saying stands for a second from when it
    // ended, and not at all where the clock reads before it.
    #[test]
    fn what_was_said_of_the_lists_stands_a_second_for_one_asking() {
        assert!(!stands(None, 5_000), "nothing said yet stands");
        assert!(stands(Some(5_000), 5_000), "a saying ended now stands");
        assert!(stands(Some(5_000), 5_999), "a saying stands for a second");
        assert!(
            !stands(Some(5_000), 6_000),
            "a second on, the lists are said again"
        );
        assert!(
            !stands(Some(5_000), 4_000),
            "a clock set back has them said again"
        );
    }
}
