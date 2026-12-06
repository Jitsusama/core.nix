//! What a room is told of the units its own cells sense.
//!
//! A room, a machine this node made or holds as a worker, reads no
//! outside source. The machine that made it does, and the end of its
//! link to the room asks this node, for the room, what moved of the
//! units the room's cells sense
//! ([`Request::RoomSenses`](crate::wire::Request::RoomSenses)). The
//! ask proves nothing of who sends it, so it is answered only to the
//! node's own process, where the end of a link this node dialled
//! runs, as its link to a room it made does: any other client of
//! the socket could name a room and read what the table opens. A
//! link the other machine dialled runs in a process of its own, so
//! its end is refused as any client is, and why says which link is
//! answered.
//!
//! A line is told as the file at rest says it, every field whole: a
//! change's failed checks cross by name, which a cell of this
//! machine is told only where its sense names them. Which cell of
//! the room wants what isn't said here, so the cut is the room's
//! node's to make as it takes the line, as it cuts what its own
//! reader says. And a line carries no mark of whose word it is, so
//! a tray lanes say into ([`super::lanes`]), which holds their word
//! and never the source's own, tells a room nothing.
//!
//! A room's cells run in fences this node can't see, so a room is
//! told only of a unit the table opens to every cell, however fenced
//! ([`Open::opens`](crate::sense::Open::opens) of [`Kind::Strict`]),
//! and each other it asks of is answered as shut, for the room to
//! tell its cell so. What is told is each held unit beneath one
//! asked that moved after the count the room read to, lowest first,
//! cut to what one answer holds, with the count to ask after next:
//! the last line's where the answer was cut, and the node's own
//! where it wasn't. A unit moves at a count no other unit moved at,
//! so asking on from a cut misses none and tells none twice.
//!
//! The tray holds a unit only where a cell of this machine senses
//! it, so a room is told of none this machine's own cells don't
//! sense too. The ask is answered at once, and nothing of it or of
//! the room is kept.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::json;

use super::source::{Reads, shown};
use super::{Shared, Tray};
use crate::declared::Kind;
use crate::sense::Unit;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// The most units one ask names: the link's own bound, so the two
/// can't come apart.
const MOST_ASKED: usize = crate::link::SENSES_MOST;

/// The most lines one answer holds: the link's own bound.
const MOST_LINES: usize = crate::link::SENSED_MOST;

/// The longest an answer is written, in bytes, its line's end
/// counted: the link's own bound, past which it takes none of it.
const LONGEST: usize = crate::link::SENSED_LONGEST;

/// The units `said` names, each once, where every one is a unit of
/// `source`.
///
/// # Errors
///
/// When more are named than [`MOST_ASKED`], or one is no unit or is
/// another source's: why, and never the unit back.
fn asked(source: &str, said: &[String]) -> Result<BTreeSet<Unit>, String> {
    if said.len() > MOST_ASKED {
        return Err(format!(
            "a room asks of at most {MOST_ASKED} units at once, not {}",
            said.len()
        ));
    }
    let of_source = |unit: Unit| {
        if unit.source() == source {
            Ok(unit)
        } else {
            Err("it opens with another source".to_owned())
        }
    };
    let units = said.iter().map(|said| {
        Unit::parse(said)
            .and_then(of_source)
            .map_err(|why| format!("one asked is no unit of {source}: {why}"))
    });
    units.collect()
}

/// How many bytes `answer` is written in, its line's end counted.
fn written(answer: &Reply) -> usize {
    serde_json::to_string(answer).map_or(usize::MAX, |written| written.len() + 1)
}

impl Tray {
    /// What a room asking of `units` of `source` is told: each held
    /// unit beneath one of them the table opens to every cell that
    /// moved after the count `after`, lowest first, and all of them
    /// where `after` is past this node's own count, which then began
    /// again since the room read it; the count to ask after next; and
    /// each unit asked that the table doesn't open to every cell, as
    /// shut. Cut to [`MOST_LINES`] and to [`LONGEST`], the count is
    /// the last line's.
    ///
    /// # Errors
    ///
    /// When the node has yet to read its table, so can't say what it
    /// opens; when `source` is none it keeps anything of
    /// ([`Reads::of`]); when `units` aren't ones to ask of it
    /// ([`asked`]); or when lanes say into this tray, whose word a
    /// line here couldn't be marked as.
    pub(super) fn told_a_room(&self, source: &str, units: &[String], after: u64) -> Reply {
        let Some(open) = self.open.get() else {
            return Err(
                "this node has yet to read its table of senses, so it can't say what it \
                 opens to a room"
                    .to_owned(),
            );
        };
        Reads::of(source, Some(open))?;
        let (open, shut): (Vec<Unit>, Vec<Unit>) = asked(source, units)?
            .into_iter()
            .partition(|unit| open.opens(unit, Kind::Strict));
        let shut: Vec<String> = shut.iter().map(Unit::to_string).collect();
        let held = self.lock();
        if held.lanes {
            return Err(
                "this node's tray holds what its lanes say and never a source's own word, \
                 so it tells a room nothing of it"
                    .to_owned(),
            );
        }
        let after = if after > held.seq { 0 } else { after };
        // By the count each moved at, which no two share, so a unit
        // beneath two of those asked is told once.
        let mut moved = BTreeMap::new();
        for asked in &open {
            let beneath = held.units.range(asked..);
            let beneath = beneath.take_while(|(unit, _)| asked.holds(unit));
            let after = beneath.filter(|(_, kept)| kept.moved > after);
            moved.extend(after.map(|(unit, kept)| (kept.moved, (unit, kept))));
        }
        // What the answer costs before any line, its count written as
        // long as one can be.
        let bare = Response::RoomSensed {
            lines: Vec::new(),
            count: u64::MAX,
            shut: shut.clone(),
        };
        let mut room = LONGEST.saturating_sub(written(&Ok(bare)));
        let (mut lines, mut count, all) = (Vec::new(), held.seq, moved.len());
        for (at, (unit, kept)) in moved {
            let line = json!({
                "unit": unit.to_string(),
                "fields": shown(unit, &kept.fields),
                "ends": kept.ended,
            });
            // With the comma that sets it apart from the line before.
            let long = line.to_string().len() + 1;
            // The first is told however long, since an answer cut to
            // none would have its room ask the same again for good: a
            // line past what one answer holds is the link's to refuse.
            let cut = lines.len() == MOST_LINES || (long > room && !lines.is_empty());
            if cut {
                break;
            }
            room = room.saturating_sub(long);
            lines.push(line);
            count = at;
        }
        // Where every one was told, nothing else asked of moved up to
        // the node's own count, so that is the count to ask after.
        if lines.len() == all {
            count = held.seq;
        }
        Ok(Response::RoomSensed { lines, count, shut })
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// What `room` asking of `units` of `source` after the count
    /// `after` is told ([`Tray::told_a_room`]), asked over this node's
    /// socket: only by this node's own process, as a link it keeps in
    /// that process asks, never by another client, which could name
    /// a room and read what the table opens. The first refusal of a
    /// run is said in the log, naming the process that asked.
    pub(in crate::node) fn room_senses(
        &self,
        (_room, source): (&str, &str),
        units: &[String],
        after: u64,
    ) -> Reply {
        static SAID: AtomicBool = AtomicBool::new(false);
        let own = self
            .client
            .is_some_and(|pid| u32::try_from(pid).is_ok_and(|pid| pid == std::process::id()));
        if !own {
            if !SAID.swap(true, Ordering::Relaxed) {
                let who = self.client.map_or_else(
                    || "a process the kernel didn't name".to_owned(),
                    |pid| format!("process {pid}"),
                );
                said!(
                    "mycelium: {who}, a client of this node's socket and no end of a link the \
                     node keeps in its own process, asked what a room senses, which is \
                     refused, as each such ask is: this is said once a run"
                );
            }
            return Err(
                "what a room senses is told only to a link this node keeps in its own \
                 process, never to another client of its socket"
                    .to_owned(),
            );
        }
        self.sensing.tray.told_a_room(source, units, after)
    }
}
