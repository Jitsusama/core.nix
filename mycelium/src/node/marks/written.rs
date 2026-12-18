//! The sessions this node itself saw the person write to, and when:
//! what an act held to the person's line is judged by
//! (`../acted/typed_within.rs`). A mark answers whether given words
//! were the person's; this answers only how lately they wrote to a
//! session at all, so it keeps one time for each address and no sum.
//!
//! A time is laid in three places and no other, each at what this
//! node saw itself or took from a process it proved. Where a session's own pi said a line typed at
//! the node's own socket and the node read that session's commands
//! as fenced away from its pi (`own.rs`): unfenced, a command could
//! have been the pi. And where the node told a session a steer it
//! took at its own socket, saw the person's own login say, proved
//! the surface of and laid `typed` on, once that steer was written
//! into an inbox here or answered as told by the link that took it
//! ([`Shared::steer_told`]). And where the program this machine
//! declares as handing the person's keys on said that keys went to
//! a cell this node lists (`keyed.rs`). A steer the node tells on the word of a
//! link's end is a carry, which never bears `typed`, so no time is
//! laid on another node's word; a line typed at a worker socket is
//! marked unfenced always, so none is laid there either.
//!
//! All of it is kept in memory alone, by the address the node holds
//! the session listed under and the machine it stood on, and timed
//! by this node's own clocks as it is laid: never by a time a
//! steer, a mark or a message bears. Two are read, since the one
//! that never runs back stands still while its machine sleeps, so
//! a line laid before a sleep of hours would read at the waking as
//! young as it was when the machine slept. The time of day is kept
//! beside it and the longer of the two ages is the line's: a sleep
//! then only refuses sooner, and a time of day set back changes
//! nothing. The newest takes the place of the older of its address,
//! so the bound is a count of addresses: past [`MOST`] the oldest
//! goes first. An address that stands on two machines so keeps the
//! time of the one written to last, which only refuses the other
//! sooner. A node that starts again holds none, and says since when
//! it has held any.

use std::collections::VecDeque;
use std::io;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use jiff::Timestamp;

use super::super::{Shared, sessions_going_by};
use super::{MOST, Marks};
use crate::steer::Steer;
use crate::store::Store;

/// One session the person wrote to, as this node saw it.
#[derive(Debug)]
struct Line {
    /// The address its session is listed by, in capitals.
    address: String,
    /// The machine that session stood on.
    machine: String,
    /// When this node saw the line, on its clock that never runs
    /// back and stands still while the machine sleeps.
    seen: Instant,
    /// The time of day it saw it, which a sleep doesn't stop.
    at: Timestamp,
}

impl Line {
    /// How long ago it was seen as of `now`: the longer of what the
    /// two clocks say, the time of day's only where `now` is past it.
    fn ago(&self, now: Timestamp) -> Duration {
        let by_day = Duration::try_from(now.duration_since(self.at)).unwrap_or_default();
        self.seen.elapsed().max(by_day)
    }
}

/// The sessions a node saw the person write to, oldest first, and
/// when it began to keep any.
#[derive(Debug)]
pub(super) struct Written {
    /// When this was made, as the node started.
    since: Timestamp,
    /// One line for each address, the oldest first.
    kept: Mutex<VecDeque<Line>>,
}

impl Default for Written {
    /// A node's own, made as the node starts.
    fn default() -> Self {
        Self {
            since: Timestamp::now(),
            kept: Mutex::default(),
        }
    }
}

impl Marks {
    /// Keeps that this node saw the person write, now, to the session
    /// listed as `address` on `machine`, in place of any time kept
    /// for that address, and lets the oldest go past [`MOST`].
    pub(in crate::node) fn wrote_to(&self, address: &str, machine: &str) {
        let address = address.to_ascii_uppercase();
        let mut kept = self.1.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.retain(|one| one.address != address);
        kept.push_back(Line {
            address,
            machine: machine.to_owned(),
            seen: Instant::now(),
            at: Timestamp::now(),
        });
        while kept.len() > MOST {
            kept.pop_front();
        }
    }

    /// How long ago this node saw the person write to the session
    /// listed as `address`, in any case, on one of `machines`, a
    /// sleep of this machine's counted: none where it holds no such
    /// line, as after it started again.
    pub(in crate::node) fn wrote_to_ago(
        &self,
        address: &str,
        machines: &[&str],
    ) -> Option<Duration> {
        let kept = self.1.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let line = kept.iter().find(|one| {
            one.address.eq_ignore_ascii_case(address) && machines.contains(&one.machine.as_str())
        })?;
        Some(line.ago(Timestamp::now()))
    }

    /// Since when this node has kept the lines it saw: its start.
    pub(in crate::node) fn written_since(&self) -> Timestamp {
        self.1.since
    }
}

impl<S: Store> Shared<S> {
    /// Keeps what became of `steer` once its session on `machine`
    /// is told, as [`Self::keep_told`] does, and that the person
    /// wrote to each session there that goes by the steer's address,
    /// as the steer was routed, where it is their own typed line as
    /// this node proved one: it saw their login say it (`checked`),
    /// laid `typed` on it, which it lays on the person's bare words
    /// alone and never on a carry told on a link's word, and `proved`
    /// the surface that asked. It is called only once the steer is in
    /// an inbox here or its link answered it told, so one refused
    /// keeps nothing. The sessions are read again here and not handed
    /// in: a time is kept by the address a session is listed under,
    /// so one that came or went since the routing costs nothing.
    pub(in crate::node) fn steer_told(
        &self,
        steer: &Steer,
        machine: &str,
        unopened: Option<io::Error>,
        (person, proved): (bool, bool),
    ) {
        self.keep_told(steer, machine, unopened, person);
        if proved && steer.checked && steer.asked_as().1 {
            let all = self.lock().state.sessions();
            let told = sessions_going_by(&all, &steer.address);
            for session in told.iter().filter(|one| one.machine == machine) {
                self.marks.wrote_to(&session.address, machine);
            }
        }
    }
}
