//! What a machine's line says beside how its links reach it and the
//! sessions it runs: the commits its system and its harness were
//! built from, how its holds follow that harness, when its last
//! update ended, its node's build and start, and how full its disks
//! are, each read from the record the
//! node already keeps of the machine ([`facts::Machine`]). No reader
//! and no ask of the machine makes them: a cell that waits on an
//! update, a lay, a node's start or a disk senses the machine and is
//! told as its record moves.
//!
//! A field the record lacks is left unsaid, which the tray reads as
//! the field standing as it was. A word of the record in no shape its
//! field holds is left unsaid too, since the tray refuses whole a
//! line that holds one thing out of shape, and a machine's reach is
//! worth more than its commit.
//!
//! A lay is said whole or not at all: its state, the hold that went
//! first and why it stopped go together, the two names as no name
//! where the record says none, so a harness laid anew is said with
//! no hold and no cause standing over from the lay before.
//!
//! A disk is said as the hundredths of it in use, in steps of
//! [`STEP`], and its step moves only once the disk stands a whole
//! step from the one last said ([`step`]): a disk resting at a step's
//! edge is one line, not one each look. The step last said is kept
//! with the turn to say the lists ([`super::kept_said::Turn`]), so
//! whoever has them said, a move or a place that begins to sense,
//! settles a disk against the same one. A node that starts again
//! keeps none, so a machine's first reading settles against the step
//! its line rested at in the tray ([`Tray::steps_rested`]): a start
//! is no word of a disk that stood where it was, and one that moved
//! a whole step while the node was down is told as the node starts.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value, json};

use super::Tray;
use crate::facts::{self, Readiness};
use crate::sense::Unit;
use crate::sense::kept::{self, MACHINES};

/// The fields a machine's line says its disks in: its home's, then
/// its work disk's.
const DISKS: [&str; 2] = ["disk", "workdisk"];

/// How many hundredths apart the steps a disk is said in lie.
const STEP: u64 = 5;

/// How a machine stood when last read: how its links reach it, and
/// each field more its record gave its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stood {
    /// How its links reach it.
    pub(super) reach: Readiness,
    /// Each field more its line says, a disk at the step settled for
    /// it.
    pub(super) said: Map<String, Value>,
}

impl From<Readiness> for Stood {
    /// A machine reached as `reach` whose record gave its line no
    /// more.
    fn from(reach: Readiness) -> Self {
        let said = Map::new();
        Self { reach, said }
    }
}

impl Stood {
    /// How `machine` stands by its record, each disk settled against
    /// the step `steps` last said of it.
    pub(super) fn of(machine: &facts::Machine, steps: &mut Steps) -> Self {
        let commit = |built: &Option<facts::BuiltFrom>| {
            let built = built.as_ref()?;
            Some(json!(built.commit))
        };
        let updated = machine.updated.as_ref().and_then(|ended| ended.get("at"));
        let revision = machine.revision.and_then(|at| i64::try_from(at).ok());
        let started = machine.node.as_ref().map(|node| node.since);
        let home = machine.disk.zip(machine.disk_free);
        let work = (machine.work_disk.as_ref()).map(|disk| (disk.size, disk.free));
        let in_use = [home, work].map(|disk| disk.and_then(in_use));
        let [disk, workdisk] = steps.settled(&machine.name, in_use);
        let lay = machine.lay.as_deref();
        let fields = [
            ("system", commit(&machine.built_from)),
            ("harness", commit(&machine.starts_under)),
            ("lay", lay.map(|lay| json!(lay.state))),
            (
                "layhold",
                lay.map(|lay| json!(lay.hold.as_deref().unwrap_or_default())),
            ),
            (
                "laywhy",
                lay.map(|lay| lay.why.map_or_else(|| json!(""), |why| json!(why))),
            ),
            ("updated", updated.cloned()),
            ("revision", revision.and_then(time)),
            ("started", started.and_then(time)),
            (DISKS[0], disk.map(Value::from)),
            (DISKS[1], workdisk.map(Value::from)),
        ];
        let in_shape = |(field, value): (&str, Option<Value>)| {
            let value = value.filter(|value| kept::holds(MACHINES, field, value))?;
            Some((field.to_owned(), value))
        };
        let said = fields.into_iter().filter_map(in_shape).collect();
        let reach = machine.state;
        Self { reach, said }
    }

    /// This machine, said ready as the one saying so, with what its
    /// line says more.
    pub(super) fn ready(self) -> Self {
        let reach = Readiness::Ready;
        Self { reach, ..self }
    }
}

/// `second` as a line says a time, where a time holds it.
fn time(second: i64) -> Option<Value> {
    let at = jiff::Timestamp::from_second(second).ok()?;
    Some(json!(at.to_string()))
}

/// How many hundredths of a disk of `size` bytes are in use where
/// `free` of them may still be written: none of a disk of no size,
/// or one said to have more free than it holds.
fn in_use((size, free): (u64, u64)) -> Option<u64> {
    let used = u128::from(size.checked_sub(free)?);
    let hundredths = (used * 100).checked_div(u128::from(size))?;
    u64::try_from(hundredths).ok()
}

/// The step a disk `in_use` hundredths full is said at where `last`
/// was the step last said of it: the fives at or under it, but `last`
/// still while it stands less than a whole step from that, either
/// way.
fn step(in_use: u64, last: Option<u64>) -> u64 {
    match last {
        Some(last) if in_use < last + STEP && in_use + STEP > last => last,
        _ => in_use / STEP * STEP,
    }
}

/// The step each machine's disks were last said at, by its name: its
/// home's, then its work disk's.
#[derive(Debug, Default)]
pub(super) struct Steps(BTreeMap<String, [Option<u64>; 2]>);

impl Steps {
    /// The steps the disks of the machine `name` are said at now,
    /// each `in_use` hundredths full or unread, kept as the last
    /// said of it: the step of a disk unread this once stands as it
    /// was.
    fn settled(&mut self, name: &str, in_use: [Option<u64>; 2]) -> [Option<u64>; 2] {
        let last = self.0.get(name).copied().unwrap_or_default();
        let at = |disk: usize| in_use[disk].map(|in_use| step(in_use, last[disk]));
        let said = [at(0), at(1)];
        let kept = [said[0].or(last[0]), said[1].or(last[1])];
        self.0.insert(name.to_owned(), kept);
        said
    }

    /// Begins the machine `name`, where no step of it is kept, at
    /// the steps `rested` reads: what a node that starts again
    /// settles its first reading of the machine against.
    pub(super) fn begin(&mut self, name: &str, rested: impl FnOnce() -> [Option<u64>; 2]) {
        if !self.0.contains_key(name) {
            self.0.insert(name.to_owned(), rested());
        }
    }

    /// Keeps the steps of the machines `listed` alone, so those of
    /// one the node lists no more go with it.
    pub(super) fn keep(&mut self, listed: &BTreeSet<&str>) {
        self.0.retain(|name, _| listed.contains(&name[..]));
    }
}

impl Tray {
    /// The step each disk of the machine `name` was last said at in
    /// the line the node `here` says of it, where the tray holds
    /// that line and a step in it: none of a machine no sense was
    /// of, whose line nothing kept.
    pub(super) fn steps_rested(&self, here: &str, name: &str) -> [Option<u64>; 2] {
        let Ok(unit) = Unit::parse(&format!("{MACHINES}/{here}/{name}")) else {
            return [None; 2];
        };
        let held = self.lock();
        let fields = held.units.get(&unit).map(|kept| &kept.fields);
        DISKS.map(|disk| {
            let [step] = fields?.get(disk)?.as_slice() else {
                return None;
            };
            step.parse().ok()
        })
    }
}
