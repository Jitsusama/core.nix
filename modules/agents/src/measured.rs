//! What the daemon holds of the realm's machines and of what the agents
//! take of this one, for the places of Machines, Health and Footprint:
//! the node's `machine` records, how its watch of them stands, each
//! held session's hold of this machine (holds.rs) and the busy share of
//! the whole's processors over its last readings.
//!
//! The node's machines are followed by daemon-serve, asking only for
//! the fields a row shows, so a measure that moves none of them is not
//! told. Nothing the old rows read moves by any of this, so an answer
//! makes no row of theirs again: it is told to the places' watching
//! (watching.rs), which makes again only what is watched.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::{Held, Stood, follow_standing};
use serde_json::{Value, json};

use crate::holds::{self, Reading, Wanted};
use crate::sources::Heard;
use crate::survey::{self, Hold};
use crate::watching::Watching;

/// The fields of a machine's record a place shows, which the node's
/// watch is told to tell of and no other: a machine is measured each
/// few seconds, and most of a measure moves nothing shown.
const SHOWN: [&str; 26] = [
    "state",
    "here",
    "cpu.cores",
    "cpu.busy",
    "cpu.model",
    "memory",
    "disk",
    "disk_free",
    "disk_band",
    "room.memory_available",
    "room.pressure",
    "room.over",
    "room.in_hand",
    "room.takes",
    "links",
    "model_name",
    "model",
    "system",
    "os",
    "arch",
    "worker",
    "declared",
    "power",
    "updated",
    "unreachable_since",
    "accelerators",
];

/// How many of the whole's busy shares are kept, and how far apart: a
/// hundred seconds of them draw Footprint's line.
const SHARES_KEPT: usize = 20;
const SHARES_APART: Duration = Duration::from_secs(5);

/// Where the kernel mounts the control groups, and where it says which
/// this daemon is in.
const CGROUPS: &str = "/sys/fs/cgroup";
const OWN_CGROUP: &str = "/proc/self/cgroup";

/// Something heard of the machines or of the agents' holds.
#[derive(Debug)]
pub enum Told {
    /// An answer to the node's watch of its machines.
    Machines(Value),
    /// How that watch stands.
    Stands(Stood),
    /// A reading of the agents' slice of this machine.
    Holds(Reading),
    /// What the slice's reader waits on, said once as it starts, so a
    /// maker that shows a hold keeps it reading.
    Reads(Arc<Wanted>),
}

/// What is held of the machines and of the agents' holds.
#[derive(Debug, Default)]
pub struct Measured {
    /// The node's `machine` records.
    pub machines: Held,
    /// Why the node's watch of them is away, while it is.
    pub away: Option<String>,
    /// The busy share of the reached machines' processors at each of the
    /// last readings, the newest last.
    pub busy_shares: Vec<f64>,
    /// What another machine's node says its sessions hold, by pi's id
    /// for each, and what the agents' slice takes of it, by its name.
    /// No node carries either yet, so both stay empty but in the cases.
    pub told_holds: HashMap<String, Hold>,
    pub told_slices: HashMap<String, Hold>,
    shared_at: Option<Instant>,
    read: Option<Reading>,
    held: HashMap<String, holds::Held>,
    slice: Option<holds::Held>,
    wanted: Arc<Wanted>,
}

impl Measured {
    /// Takes what was told at `now`. Nothing the old rows read moves by
    /// it, so it says nothing of whether they are made again.
    pub fn hear(&mut self, told: Told, now: Instant) {
        match told {
            Told::Machines(answer) => {
                self.machines.took(&answer);
                self.share(now);
            }
            Told::Stands(Stood::Away(why)) => self.away = Some(why),
            Told::Stands(Stood::Answers) => self.away = None,
            Told::Holds(reading) => self.read(reading),
            Told::Reads(wanted) => self.wanted = wanted,
        }
    }

    /// Keeps the whole's busy share now, where the last kept is old
    /// enough.
    fn share(&mut self, now: Instant) {
        let since = |last: Instant| now.saturating_duration_since(last);
        if self
            .shared_at
            .is_some_and(|last| since(last) < SHARES_APART)
        {
            return;
        }
        let reached = self.machines.records().map(|(_, machine)| machine);
        let (busy, cores) = reached.filter(|machine| survey::reached(machine)).fold(
            (0.0, 0.0),
            |(busy, all), machine| {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a machine's processors are far fewer than an f64 counts exactly"
                )]
                let cores = survey::cores(machine) as f64;
                (
                    busy + survey::busy(machine).unwrap_or(0.0) * cores,
                    all + cores,
                )
            },
        );
        if cores > 0.0 {
            self.busy_shares.push(busy / cores);
            let over = self.busy_shares.len().saturating_sub(SHARES_KEPT);
            self.busy_shares.drain(..over);
            self.shared_at = Some(now);
        }
    }

    /// Takes a reading of the slice, with the processors each scope kept
    /// busy since the reading before it.
    fn read(&mut self, reading: Reading) {
        let before = self.read.as_ref();
        let between = before.map(|before| reading.at.saturating_duration_since(before.at));
        let held = |counted: &holds::Counted, was: Option<&holds::Counted>| holds::Held {
            cores: was.zip(between).and_then(|(was, between)| {
                holds::cores(was.usage_usec, counted.usage_usec, between)
            }),
            counted: *counted,
        };
        self.held = reading
            .scopes
            .iter()
            .map(|(id, counted)| {
                let was = before.and_then(|before| before.scopes.get(id));
                (id.clone(), held(counted, was))
            })
            .collect();
        let was = before.and_then(|before| before.slice.as_ref());
        self.slice = reading.slice.as_ref().map(|counted| held(counted, was));
        self.read = Some(reading);
    }

    /// A maker shows a hold, so the slice is read on for a while.
    pub fn wants_holds(&self) {
        self.wanted.want(Instant::now());
    }

    /// What the session mycelium holds under `held` takes of this
    /// machine, where its scope was read.
    #[must_use]
    pub fn held(&self, held: &str) -> Option<holds::Held> {
        self.held.get(held).copied()
    }

    /// What a session's record says it holds of this machine, as the
    /// places sum it, once two readings say how busy it keeps processors.
    #[must_use]
    pub fn hold(&self, session: &Value) -> Option<Hold> {
        let held = self.held(session["held"].as_str()?)?;
        Some(Hold {
            cores: held.cores?,
            memory: held.counted.memory,
        })
    }

    /// What the agents' slice takes of this machine, once two readings
    /// say how busy it keeps processors.
    #[must_use]
    pub fn slice(&self) -> Option<Hold> {
        let slice = self.slice?;
        Some(Hold {
            cores: slice.cores?,
            memory: slice.counted.memory,
        })
    }

    /// The machine the node says this one is.
    #[must_use]
    pub fn here(&self) -> Option<&Value> {
        let mut machines = self.machines.records().map(|(_, machine)| machine);
        machines.find(|machine| machine["here"] == true)
    }
}

/// Follows the node at `node` for its machines and reads the agents'
/// slice while a place shows a hold, handing each to the loop that
/// hears `to` and telling `watching` the places have something to make
/// again.
pub fn follow(node: &Path, to: &Sender<Heard>, watching: &Arc<Watching>) {
    let (told, heard) = channel();
    let asked = json!({"kind": "machine", "when": SHOWN});
    follow_standing(
        node.to_owned(),
        asked,
        Told::Machines,
        Told::Stands,
        told.clone(),
    );
    // A file not there holds nothing: a machine without control groups
    // has no slice to read, and its holds stay unread.
    let slice = std::fs::read_to_string(OWN_CGROUP)
        .ok()
        .and_then(|own| holds::slice_under(Path::new(CGROUPS), &own));
    if let Some(slice) = slice {
        let wanted = Arc::new(Wanted::default());
        if told.send(Told::Reads(Arc::clone(&wanted))).is_ok() {
            read_holds(slice, wanted, told);
        }
    }
    let (to, watching) = (to.clone(), Arc::clone(watching));
    thread::spawn(move || {
        for told in heard {
            // Said first, so the loop finds the places owed a making as
            // it takes what was told.
            watching.moves();
            if to.send(Heard::Measured(told)).is_err() {
                return;
            }
        }
    });
}

/// Reads the slice on a thread of its own while a place shows a hold.
fn read_holds(slice: PathBuf, wanted: Arc<Wanted>, told: Sender<Told>) {
    thread::spawn(move || {
        holds::read_while_wanted(&slice, &wanted, |reading| {
            told.send(Told::Holds(reading)).is_ok()
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machines(records: &Value) -> Told {
        Told::Machines(json!({ "records": records }))
    }

    fn machine(name: &str, state: &str, cores: u64, busy: f64) -> Value {
        json!({
            "key": format!("machine:{name}"), "name": name, "state": state,
            "here": name == "harbour", "cpu": {"cores": cores, "busy": busy},
        })
    }

    #[test]
    fn the_nodes_machines_are_held_and_this_one_is_the_one_it_says_is_here() {
        let mut measured = Measured::default();
        let told = machines(&json!([
            machine("heron", "ready", 96, 1.0),
            machine("harbour", "ready", 16, 0.25),
        ]));
        measured.hear(told, Instant::now());
        assert_eq!(measured.machines.records().count(), 2);
        let here = measured.here().expect("the node says which this is");
        assert_eq!(here["name"], "harbour");
    }

    #[test]
    fn the_wholes_busy_share_is_kept_five_seconds_apart_twenty_at_the_most() {
        let mut measured = Measured::default();
        let told = |busy: f64| {
            machines(&json!([
                machine("heron", "ready", 96, busy),
                machine("skiff", "unreachable", 96, 1.0),
            ]))
        };
        let began = Instant::now();
        measured.hear(told(0.5), began);
        measured.hear(told(0.9), began + Duration::from_secs(2));
        assert_eq!(
            measured.busy_shares,
            [0.5],
            "one too soon after the last isn't kept"
        );
        for step in 1..=30 {
            measured.hear(told(0.25), began + SHARES_APART * step);
        }
        assert_eq!(measured.busy_shares.len(), 20, "the last twenty are kept");
        assert_eq!(
            measured.busy_shares[19], 0.25,
            "a machine out of reach is in no share"
        );
    }

    #[test]
    fn a_node_away_is_said_until_it_answers_again() {
        let mut measured = Measured::default();
        let now = Instant::now();
        measured.hear(
            Told::Stands(Stood::Away("ended: the daemon hung up".to_owned())),
            now,
        );
        assert_eq!(measured.away.as_deref(), Some("ended: the daemon hung up"));
        measured.hear(Told::Stands(Stood::Answers), now);
        assert_eq!(measured.away, None);
    }

    #[test]
    fn a_hold_says_its_cores_once_two_readings_are_five_seconds_apart() {
        let mut measured = Measured::default();
        let at = Instant::now();
        let counted = |usage_usec: u64| holds::Counted {
            usage_usec,
            memory: 1_500_000_000,
            ..holds::Counted::default()
        };
        let reading = |at: Instant, usage: u64| Reading {
            at,
            slice: Some(counted(usage * 2)),
            scopes: HashMap::from([("e97304ff".to_owned(), counted(usage))]),
        };
        let session = json!({"held": "e97304ff"});
        measured.hear(Told::Holds(reading(at, 1_000_000)), at);
        assert_eq!(measured.hold(&session), None, "one reading says no cores");
        assert_eq!(
            measured.held("e97304ff").map(|held| held.counted.memory),
            Some(1_500_000_000),
            "its memory is said from the first"
        );
        let later = at + Duration::from_secs(5);
        measured.hear(Told::Holds(reading(later, 11_000_000)), later);
        let hold = measured.hold(&session).expect("two readings say its cores");
        assert_eq!((hold.cores, hold.memory), (2.0, 1_500_000_000));
        assert_eq!(measured.slice().map(|slice| slice.cores), Some(4.0));
        assert_eq!(
            measured.hold(&json!({"held": "other"})),
            None,
            "a scope not read"
        );
        assert_eq!(
            measured.hold(&json!({})),
            None,
            "a session mycelium doesn't hold"
        );
    }
}
