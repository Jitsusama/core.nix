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
//! answered. And the room an ask names is its own word too, so it
//! is answered only for a machine a link this node keeps in its own
//! process reaches as it comes, by the name that link took,
//! whoever carries the node's asks of that machine meanwhile: a
//! link another process carries to the node proves at most the
//! end of a link, and never a room, so it makes no machine a room,
//! and an ask naming any other machine is told and kept nothing.
//!
//! A line is told as its source's reader says one, so the room's
//! node takes it as it takes its own reader's, and every field
//! whole: a change's failed checks cross by name, which a cell of
//! this machine is told only where its sense names them. Which cell of
//! the room wants what isn't said here, so the cut is the room's
//! node's to make as it takes the line, as it cuts what its own
//! reader says. And a line carries no mark of whose word it is, so
//! a tray lanes say into ([`super::lanes`]), which holds their word
//! and never the source's own, tells a room nothing.
//!
//! What is refused for good, or ask after ask, is said in the log
//! in a bounded number of lines ([`Refusals`]): each process that
//! isn't the node's once, for sixteen at most, and the lanes' mark
//! and the bound on what rooms ask of once a run each.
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
//! What a room asks of a source is kept for five minutes past its
//! ask ([`Rooms`]), in place of what it asked of that source before.
//! A line a receptor says of it meanwhile is held though no cell of
//! this machine senses it. That is all the node keeps of a room: it
//! tells by the count the ask says and marks nothing as told, so an
//! answer that never reaches the room loses it nothing, the room
//! asking again after the count it holds. What that count doesn't
//! cover is the asker's to know: a room that comes to ask of a unit
//! it didn't ask of before, or whose link opened anew, asks after
//! nought, and is told all the node holds of what it asks of. The
//! five minutes pass as time awake does, so an asker asks more
//! often than that for what it asks of to go on being read. Nothing
//! of a room rests. The ask is answered at once.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde_json::json;
use tokio::time::Instant;

use super::source::{Reads, shown};
use super::{Kept, Shared, Tray};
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

/// How long what a room asked of is kept past its ask: five minutes
/// of time passed, which no setting of the clock moves.
const KEPT_FOR: Duration = Duration::from_secs(5 * 60);

/// The most units kept for every room together.
const MOST_KEPT: usize = 4096;

/// The most processes whose refused ask the log names in a run.
const MOST_STRANGERS: usize = 16;

/// A refusal of what a room senses that the log says once a run.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Refusal {
    /// Of an ask from a process that isn't the node's: the one of
    /// this id, or one the kernel didn't name.
    Stranger(Option<i32>),
    /// Of an ask of a tray lanes say into.
    Lanes,
    /// Of an ask past what the rooms may ask of between them.
    Full,
}

/// The refusals of what a room senses that the log said this run,
/// kept with the tray, so each node says its own.
#[derive(Default)]
pub(super) struct Refusals(Mutex<BTreeSet<Refusal>>);

impl Refusals {
    /// Whether the log is to say `refusal`: the first of its kind
    /// this run, which of a process that isn't the node's is that
    /// process's first, while fewer than [`MOST_STRANGERS`] such
    /// were said.
    fn first(&self, refusal: Refusal) -> bool {
        let stranger = |refusal: &Refusal| matches!(refusal, Refusal::Stranger(_));
        let mut said = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let strangers = said.iter().filter(|said| stranger(said)).count();
        let room = !stranger(&refusal) || strangers < MOST_STRANGERS;
        room && said.insert(refusal)
    }
}

/// What one room last asked of one source.
struct Asked {
    /// Each unit of it the table opens to every cell.
    units: BTreeSet<Unit>,
    /// When it asked.
    at: Instant,
}

/// What each room last asked of each source, by the room and then
/// the source, for a [`KEPT_FOR`] past its ask.
#[derive(Default)]
pub(super) struct Rooms(BTreeMap<(String, String), Asked>);

impl Rooms {
    /// Lets go of what each room asked of a [`KEPT_FOR`] ago or
    /// longer.
    pub(super) fn let_go(&mut self) {
        let now = Instant::now();
        self.0
            .retain(|_, asked| now.duration_since(asked.at) < KEPT_FOR);
    }

    /// Whether some room asks of `unit`, or of one above it.
    pub(super) fn sense(&self, unit: &Unit) -> bool {
        let mut asked = self.0.values().flat_map(|asked| &asked.units);
        asked.any(|asked| asked.holds(unit))
    }

    /// Keeps `units` as what `room` asks of `source` from now, in
    /// place of what it asked of it last, having let go of what
    /// lapsed.
    ///
    /// # Errors
    ///
    /// When every room's units together would be more than
    /// [`MOST_KEPT`]: what the room asked of last then stands.
    fn keep(&mut self, (room, source): (&str, &str), units: &[Unit]) -> Result<(), String> {
        self.let_go();
        let key = (room.to_owned(), source.to_owned());
        let last = self.0.get(&key).map_or(0, |asked| asked.units.len());
        let beside = self
            .0
            .values()
            .map(|asked| asked.units.len())
            .sum::<usize>()
            - last;
        if beside + units.len() > MOST_KEPT {
            return Err(format!(
                "the rooms of this machine ask of at most {MOST_KEPT} units between them, \
                 and with this ask they would of {}",
                beside + units.len()
            ));
        }
        if units.is_empty() {
            self.0.remove(&key);
        } else {
            let units = units.iter().cloned().collect();
            let at = Instant::now();
            self.0.insert(key, Asked { units, at });
        }
        Ok(())
    }
}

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

/// The answer that tells a room each of `moved`, the units to tell
/// it by the count each moved at, lowest first, and `shut`: cut to
/// [`MOST_LINES`] and to [`LONGEST`], with the count to ask after
/// next, which is the last line's where it was cut and `seq`, the
/// node's own, where every one was told. A line says whether its
/// unit ended only where `ends`, as a line of `changes` does and
/// one of a source the table says doesn't.
fn answered(
    moved: BTreeMap<u64, (&Unit, &Kept)>,
    shut: Vec<String>,
    seq: u64,
    ends: bool,
) -> Response {
    // What the answer costs before any line, its count written as
    // long as one can be.
    let bare = Response::RoomSensed {
        lines: Vec::new(),
        count: u64::MAX,
        shut: shut.clone(),
    };
    let mut room = LONGEST.saturating_sub(written(&Ok(bare)));
    let (mut lines, mut count, all) = (Vec::new(), seq, moved.len());
    for (at, (unit, kept)) in moved {
        let mut line = json!({"unit": unit.to_string(), "fields": shown(unit, &kept.fields)});
        if ends {
            line["ends"] = json!(kept.ended);
        }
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
        count = seq;
    }
    Response::RoomSensed { lines, count, shut }
}

impl Tray {
    /// What `room` asking of `units` of `source` is told: each held
    /// unit beneath one of them the table opens to every cell that
    /// moved after the count `after`, lowest first, and all of them
    /// where `after` is past this node's own count, which then began
    /// again since the room read it; the count to ask after next;
    /// and each unit asked that the table doesn't open to every
    /// cell, as shut. Cut to [`MOST_LINES`] and to [`LONGEST`], the
    /// count is the last line's. What the table opens of them is
    /// kept as what the room asks of ([`Rooms`]), and nothing of
    /// what it was told. A line is as its source's reader says one:
    /// of `changes` with whether the unit ended, and of a source the
    /// table says without, so the room's node takes either as it
    /// takes its own reader's.
    ///
    /// # Errors
    ///
    /// When the node has yet to read its table, so can't say what it
    /// opens; when `source` is none it keeps anything of
    /// ([`Reads::of`]); when `units` aren't ones to ask of it
    /// ([`asked`]); when lanes say into this tray, whose word a line
    /// here couldn't be marked as; or when its rooms would ask of
    /// more between them than it keeps ([`MOST_KEPT`]). An ask
    /// refused keeps nothing, and the log says the last two once a
    /// run each, naming the room.
    pub(super) fn told_a_room(
        &self,
        (room, source): (&str, &str),
        units: &[String],
        after: u64,
    ) -> Reply {
        let Some(open) = self.open.get() else {
            return Err(
                "this node has yet to read its table of senses, so it can't say what it \
                 opens to a room"
                    .to_owned(),
            );
        };
        let ends = matches!(Reads::of(source, Some(open))?, Reads::Changes);
        let (open, shut): (Vec<Unit>, Vec<Unit>) = asked(source, units)?
            .into_iter()
            .partition(|unit| open.opens(unit, Kind::Strict));
        let shut: Vec<String> = shut.iter().map(Unit::to_string).collect();
        let mut held = self.lock();
        if held.lanes {
            drop(held);
            return Err(self.lanes_tell_no_room(room));
        }
        if let Err(why) = held.rooms.keep((room, source), &open) {
            drop(held);
            if self.refusals.first(Refusal::Full) {
                said!(
                    "mycelium: {room} asked what a room senses and is refused, as each such \
                     ask is while this stands: {why}; this is said once a run"
                );
            }
            return Err(why);
        }
        let after = if after > held.seq { 0 } else { after };
        // By the count each moved at, which no two share, so a unit
        // beneath two of those asked is told once.
        let mut moved = BTreeMap::new();
        for asked in &open {
            let beneath = held.units.range(asked..);
            let beneath = beneath.take_while(|(unit, _)| asked.holds(unit));
            let untold = beneath.filter(|(_, kept)| kept.moved > after);
            moved.extend(untold.map(|(unit, kept)| (kept.moved, (unit, kept))));
        }
        Ok(answered(moved, shut, held.seq, ends))
    }

    /// Why a tray lanes say into tells `room` nothing, said in the
    /// log the first time a run with where the mark rests, since
    /// it stands for good and every room is refused from then on.
    fn lanes_tell_no_room(&self, room: &str) -> String {
        let why = "this node's tray holds what its lanes say and never a source's own word, \
                   so it tells a room nothing of it";
        if self.refusals.first(Refusal::Lanes) {
            let rests = self.file.as_deref().map_or_else(
                || "The mark rests nowhere, so it ends with this node".to_owned(),
                |file| {
                    format!(
                        "The mark rests in {}, and nothing but putting that file away \
                         takes it off",
                        file.display()
                    )
                },
            );
            said!(
                "mycelium: {room} asked what a room senses and is refused, as every room \
                 is from now: {why}. {rests}; this is said once a run"
            );
        }
        why.to_owned()
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// What `room` asking of `units` of `source` after the count
    /// `after` is told ([`Tray::told_a_room`]), asked over this node's
    /// socket: only by this node's own process, as a link it keeps in
    /// that process asks, never by another client, which could name
    /// a room and read what the table opens. The first such ask of
    /// each process a run is said in the log, naming it, for
    /// [`MOST_STRANGERS`] processes at most. And only for a machine
    /// a link this node keeps in its own process reaches as the ask
    /// comes ([`Asks::keeps`](crate::link::starts::Asks::keeps)), by
    /// the name that link took, whoever carries the node's asks of
    /// it meanwhile: the ask's own word of its room proves nothing, and a
    /// link another process carries to the node proves at most the
    /// end of a link, and never a room, so one naming any other
    /// machine is told and kept nothing, with no name back.
    pub(in crate::node) fn room_senses(
        &self,
        (room, source): (&str, &str),
        units: &[String],
        after: u64,
    ) -> Reply {
        let own = self
            .client
            .is_some_and(|pid| u32::try_from(pid).is_ok_and(|pid| pid == std::process::id()));
        if !own {
            let refusals = &self.sensing.tray.refusals;
            if refusals.first(Refusal::Stranger(self.client)) {
                let who = self.client.map_or_else(
                    || "a process the kernel didn't name".to_owned(),
                    |pid| format!("process {pid}"),
                );
                said!(
                    "mycelium: {who}, a client of this node's socket and no end of a link the \
                     node keeps in its own process, asked what a room senses, which is \
                     refused, as each such ask is: this is said once a process, of \
                     {MOST_STRANGERS} processes at most a run"
                );
            }
            return Err(
                "what a room senses is told only to a link this node keeps in its own \
                 process, never to another client of its socket"
                    .to_owned(),
            );
        }
        if !self.asks.keeps(room) {
            return Err(
                "this node keeps no link in its own process to the machine this ask names \
                 as its room, so it tells and keeps nothing for it"
                    .to_owned(),
            );
        }
        self.sensing.tray.told_a_room((room, source), units, after)
    }
}
