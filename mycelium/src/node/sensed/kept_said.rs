//! What the node reads of itself said to its tray
//! ([`crate::sense::kept`]): a line for each cell and each machine it
//! lists, as the sessions or the machines move and each minute
//! besides. A cell that senses one is told as its record moves, from
//! the node's own lists, so no place asks the node again and again to
//! learn a cell went idle; and the minute's saying keeps each unit the
//! tray holds, which it lets go of once nothing said it for a day.

use std::sync::Arc;
use std::time::Duration;

use serde_json::{Map, Value, json};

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
/// stands as `reach` says and runs `sessions` sessions.
fn machine(here: &str, name: &str, reach: Readiness, sessions: usize) -> Option<Value> {
    let mut fields = Map::new();
    fields.insert("reach".to_owned(), json!(reach));
    fields.insert("sessions".to_owned(), json!(sessions));
    line(format!("{MACHINES}/{here}/{name}"), fields)
}

/// Each line of `sessions` and of `machines` the node `here` lists,
/// by source: this machine is ready, being the one that says so, and
/// each counts the sessions on it that run.
fn lines(
    here: &str,
    sessions: &[Session],
    machines: &[facts::Machine],
) -> [(&'static str, Vec<Value>); 2] {
    let runs = |name: &str| {
        let on = |session: &&Session| session.machine == name;
        let live = |session: &&Session| matches!(session.state, State::Busy | State::Idle);
        sessions.iter().filter(on).filter(live).count()
    };
    let others = machines.iter().filter(|one| one.name != here);
    let reach = std::iter::once((here, Readiness::Ready))
        .chain(others.map(|one| (one.name.as_str(), one.state)));
    let machines = reach
        .filter_map(|(name, reach)| machine(here, name, reach, runs(name)))
        .collect();
    let cells = sessions
        .iter()
        .filter_map(|session| cell(here, session))
        .collect();
    [(CELLS, cells), (MACHINES, machines)]
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Says to the tray each line no receptor here reads, for as long
    /// as the node runs: what it reads of itself, and what its maker
    /// reads for it ([`Self::read_through_maker`]).
    pub(in crate::node) async fn say_unread(self) {
        tokio::join!(self.clone().say_kept(), self.read_through_maker());
    }

    /// Says what the node reads of itself to its tray as the sessions
    /// or the machines move, and each minute.
    async fn say_kept(self) {
        let mut sessions = self.said.sessions.subscribe();
        let mut machines = self.said.machines.subscribe();
        let mut every = ticking(SAID_EVERY);
        loop {
            tokio::select! {
                told = sessions.changed() => if told.is_err() { return },
                told = machines.changed() => if told.is_err() { return },
                _ = every.tick() => {}
            }
            self.say_kept_now().await;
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
        let mut asked = self.sensing.tray.kept_said.lock().await;
        if !stands(*asked, clock()) && self.say_kept_lists().await {
            *asked = Some(clock());
        }
    }

    /// Says each cell and machine the node lists now to its tray, once
    /// any saying under way has ended.
    async fn say_kept_now(&self) {
        let _turn = self.sensing.tray.kept_said.lock().await;
        self.say_kept_lists().await;
    }

    /// Says each cell and machine the node lists now to its tray, as
    /// the node's own word, on a thread of its own, saying where the
    /// tray refused any: a line the node says of itself is refused
    /// only by a fault of its own. Whether the lists were said, the
    /// thread saying them having run to its end.
    async fn say_kept_lists(&self) -> bool {
        let now = jiff::Timestamp::now().as_millisecond();
        let sessions = self.lock().state.sessions();
        let machines = self.as_heard(self.others());
        let lines = lines(&self.machine, &sessions, &machines);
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
        let [(cells, cells_said), (machines, machines_said)] = lines("tern", &sessions, &machines);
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
