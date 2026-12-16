//! What a worker machine is told of the units its own cells sense.
//!
//! A worker, a machine this node made or holds as one, reads no
//! outside source. The machine that made it does, and the end of its
//! link to the worker asks this node, for the worker, what moved of the
//! units the worker's cells sense
//! ([`Request::MachineSenses`](crate::wire::Request::MachineSenses)). The
//! ask proves nothing of who sends it, so it is answered only to the
//! node's own process, where the end of a link this node dialled
//! runs, as its link to a worker it made does: any other client of
//! the socket could name a worker and read what the table opens. A
//! link the other machine dialled runs in a process of its own, so
//! its end is refused as any client is, and why says which link is
//! answered. And the worker an ask names is its own word too, so it
//! is answered only for a machine a link this node keeps in its own
//! process reaches as it comes, by the name that link took,
//! whoever carries the node's asks of that machine meanwhile: a
//! link another process carries to the node proves at most the
//! end of a link, and never a worker, so it makes no machine a worker,
//! and an ask naming any other machine is told and kept nothing.
//!
//! A line is told as its source's reader says one, so the worker's
//! node takes it as it takes its own reader's, and every field
//! whole: a change's failed checks cross by name, which a cell of
//! this machine is told only where its sense names them. Which cell of
//! the worker wants what isn't said here, so the cut is the worker's
//! node's to make as it takes the line, as it cuts what its own
//! reader says. And a line carries no mark of whose word it is, so
//! a tray lanes say into ([`super::lanes`]), which holds their word
//! and never the source's own, tells a worker nothing.
//!
//! What is refused for good, or ask after ask, is said in the log
//! in a bounded number of lines ([`Refusals`]): each process that
//! isn't the node's once, for sixteen at most, the sixteenth saying
//! it is the last; the lanes' mark once a run, since it stands for
//! good; and each bound on what workers ask of as it comes and goes:
//! the workers' once an hour at most, with what the sixteen workers
//! that ask of most ask of, and a worker's own once an hour for each
//! worker, of sixteen workers an hour at most, so one worker's asks leave
//! no other's unsaid. A worker is told the bound it is past and no
//! count. That keeps the count out of the words and not out of a
//! worker's reach: whether an ask of so many units fits tells a worker
//! how near the others are to the workers' bound, once they hold
//! three quarters of it.
//!
//! A worker's cells run in fences this node can't see, and a fence
//! reaches on a worker what the worker lends it, which isn't what it
//! reaches here: a lane in an agent's fence there may hold the
//! worker's sign-in to a forge this machine's fenced cells lack. So
//! what such a cell may sense is the worker's own table's to judge,
//! as it does before it asks, and a unit asked for a cell the ask
//! says runs in an agent's fence or none is told where this node's
//! table names it in any list
//! ([`Open::names`](crate::sense::Open::names)): what this node
//! reads at all. The worker's word of the fence is taken as it comes,
//! so judging by it here would guard nothing a worker couldn't undo
//! by saying none. A cell that reads strangers' text is told no
//! more on a worker than here: a unit asked for a cell the ask says
//! runs strictly fenced, or with no fence said, as an older worker
//! asks, is judged at the strictest ([`Open::opens`](crate::sense::Open::opens)
//! of [`Kind::Strict`]). A unit its source says stays here is open to no worker at any
//! fence ([`Sources::stays`](crate::sense::Sources::stays)). Each unit not open so is
//! answered as shut, for the worker to tell its cell so. Only the end of a link this node
//! dialled by its own program, which releases the machine, and knew
//! its name before its hello, hands a fence on: a make of its booked
//! that very name, or the place the program was given, as by a line
//! of its links file, is that name, or a link over that way said it
//! before. Any other end's ask, and an older one's, says none, so
//! its worker is told only what the table opens to every cell. What
//! is told is each held unit beneath one
//! asked that moved after the count the worker read to, lowest first,
//! cut to what one answer holds, with the count to ask after next:
//! the last line's where the answer was cut, and the node's own
//! where it wasn't. A unit moves at a count no other unit moved at,
//! so asking on from a cut misses none and tells none twice.
//!
//! What a worker asks of a source is kept for five minutes past its
//! ask ([`Machines`]), in place of what it asked of that source before:
//! 1,024 units a worker over all its sources, so no one worker takes
//! what the workers may ask of between them, and 4,096 over all of
//! them. The ask that reached the node last is the one kept, which
//! of two sent close together may be the earlier; the worker's next
//! ask mends it.
//! A line a receptor says of it meanwhile is held though no cell of
//! this machine senses it. That is all the node keeps of a worker: it
//! tells by the count the ask says and marks nothing as told, so an
//! answer that never reaches the worker loses it nothing, the worker
//! asking again after the count it holds. What that count doesn't
//! cover is the asker's to know: a worker that comes to ask of a unit
//! it didn't ask of before, or whose link opened anew, asks after
//! nought, and is told all the node holds of what it asks of. The
//! five minutes pass as time awake does, so an asker asks more
//! often than that for what it asks of to go on being read. Nothing
//! of a worker rests. An ask that would tell nothing is held, over
//! the node's socket, until something it asks of moves, an hour at
//! most, and asked again each half of the five minutes meanwhile,
//! so what it waits on goes on being read while it is held
//! ([`Shared::machine_senses_held`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::watch;
use tokio::time::Instant;

use super::source::{Reads, shown};
use super::{Kept, Shared, Tray};
use crate::declared::Kind;
use crate::sense::{Open, Unit};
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

/// How long what a worker machine asked of is kept past its ask: five
/// minutes of time passed, which no setting of the clock moves. It runs
/// from the ask's arrival; an ask held ([`Shared::machine_senses_held`])
/// is asked again each half of it, so what it waits on never lapses while
/// it is held, and lapses at most this long after it ends.
const KEPT_FOR: Duration = Duration::from_secs(5 * 60);

/// How long a worker machine's ask of what hasn't moved is held at
/// most: the hour the link's end waits on it, less the minute that end
/// gives its answer to come.
const HELD_AT_MOST: Duration = Duration::from_secs(60 * 60);

/// The most units kept for every worker machine together.
const MOST_KEPT: usize = 4096;

/// The most units kept for one worker machine, over all its sources: a
/// quarter of [`MOST_KEPT`], so no one worker takes it whole.
const MOST_OF_A_MACHINE: usize = 1024;

/// The most processes whose refused ask the log names in a run.
const MOST_STRANGERS: usize = 16;

/// How long after the log said a bound on what worker machines ask of was
/// reached it says so again: an hour of time passed, whatever is
/// asked meanwhile, so an ask that fits brings it no sooner and no
/// asker has it said more often. The first ask refused past the
/// hour is the one said, as it stands then: which that is, is the
/// askers' doing.
const SAID_AGAIN_AFTER: Duration = Duration::from_secs(60 * 60);

/// The most worker machines one line of the log names what they ask of.
const MOST_NAMED: usize = 16;

/// A refusal of what a worker machine senses that the log says.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Refusal {
    /// Of an ask from a process that isn't the node's: the one of
    /// this id, or one the kernel didn't name.
    Stranger(Option<i32>),
    /// Of an ask of a tray lanes say into.
    Lanes,
    /// Of an ask past what the worker machines may ask of between them.
    Full,
    /// Of an ask past what one worker machine may ask of, which the log
    /// says a worker at a time ([`Refusals::share`]).
    Share,
}

/// What the log said of refusals this run.
#[derive(Default)]
struct Said {
    /// When it last said each.
    last: BTreeMap<Refusal, Instant>,
    /// When it last said each worker machine past its own share, of
    /// those it said within a [`SAID_AGAIN_AFTER`].
    shares: BTreeMap<String, Instant>,
}

/// The refusals of what a worker machine senses that the log said this
/// run, each with when it last did, kept with the tray, so each node
/// says its own.
#[derive(Default)]
pub(super) struct Refusals(Mutex<Said>);

impl Refusals {
    fn lock(&self) -> MutexGuard<'_, Said> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the log is to say `refusal`, one that stands for
    /// good: the first of it this run.
    fn first(&self, refusal: Refusal) -> bool {
        self.lock().last.insert(refusal, Instant::now()).is_none()
    }

    /// Which worker machine said past its own share within the hour
    /// `machine` is, counted from one, where the log is to say so: each
    /// worker once a [`SAID_AGAIN_AFTER`], whatever another asks, so no
    /// worker's asks leave another's unsaid, and [`MOST_NAMED`] workers
    /// in one at most.
    fn share(&self, machine: &str) -> Option<usize> {
        let now = Instant::now();
        let mut said = self.lock();
        let shares = &mut said.shares;
        shares.retain(|_, last| now.duration_since(*last) < SAID_AGAIN_AFTER);
        let new = shares.len() < MOST_NAMED && !shares.contains_key(machine);
        new.then(|| {
            shares.insert(machine.to_owned(), now);
            shares.len()
        })
    }

    /// Which stranger of this run the process `pid` is, counted from
    /// one, where the log is to say its refused ask: its first, while
    /// fewer than [`MOST_STRANGERS`] were said.
    fn stranger(&self, pid: Option<i32>) -> Option<usize> {
        let stranger = Refusal::Stranger(pid);
        let mut said = self.lock();
        let said = &mut said.last;
        let strangers = said
            .keys()
            .filter(|said| matches!(said, Refusal::Stranger(_)));
        let before = strangers.count();
        let new = before < MOST_STRANGERS && !said.contains_key(&stranger);
        new.then(|| {
            said.insert(stranger, Instant::now());
            before + 1
        })
    }

    /// Whether the log is to say `refusal`, one that comes and goes:
    /// where it said none this run, or said the last a
    /// [`SAID_AGAIN_AFTER`] ago or longer.
    fn again(&self, refusal: Refusal) -> bool {
        let now = Instant::now();
        let mut said = self.lock();
        let said = &mut said.last;
        let due = said
            .get(&refusal)
            .is_none_or(|last| now.duration_since(*last) >= SAID_AGAIN_AFTER);
        if due {
            said.insert(refusal, now);
        }
        due
    }
}

/// An ask past a bound on what worker machines ask of.
struct Past {
    /// Which bound.
    refusal: Refusal,
    /// Why it is refused, as its worker machine is told: the bound, and
    /// no count of what is asked of, which would say what other workers
    /// hold.
    why: String,
    /// How many would be asked of with it, for the log alone, as
    /// the two below are.
    would: usize,
    /// How many of its units the table opens to a worker machine, each
    /// once: what it asked to have kept, as the other counts are of.
    asked: usize,
    /// How many its worker machine asked of that source before, whose
    /// place it would take.
    stood: usize,
}

/// What one worker machine last asked of one source.
struct Asked {
    /// Each unit of it the table opens to every cell.
    units: BTreeSet<Unit>,
    /// When it asked.
    at: Instant,
    /// Which ask kept this run it was, counted from one.
    ask: u64,
}

/// What each worker machine last asked of each source, by the worker
/// and then the source, for a [`KEPT_FOR`] past its ask.
pub(super) struct Machines {
    /// What each worker machine asked of each source last.
    asked: BTreeMap<(String, String), Asked>,
    /// Told as a unit moves, which wakes each ask held
    /// ([`Shared::machine_senses_held`]) to ask again.
    moved: watch::Sender<u64>,
    /// How many asks were kept this run, which numbers each.
    asks: u64,
}

impl Default for Machines {
    fn default() -> Self {
        Self {
            asked: BTreeMap::new(),
            asks: 0,
            moved: watch::Sender::new(0),
        }
    }
}

impl Machines {
    /// Wakes each ask held where `moved` units moved, any at all.
    pub(super) fn moved(&self, moved: usize) {
        if moved > 0 {
            self.moved.send_modify(|count| *count += 1);
        }
    }

    /// Lets go of what each worker machine asked of a [`KEPT_FOR`] ago or
    /// longer.
    pub(super) fn let_go(&mut self) {
        let now = Instant::now();
        self.asked
            .retain(|_, asked| now.duration_since(asked.at) < KEPT_FOR);
    }

    /// Each unit some worker machine asks of, of every source, once a
    /// worker.
    fn units(&self) -> impl Iterator<Item = &Unit> + '_ {
        self.asked.values().flat_map(|asked| &asked.units)
    }

    /// Whether some worker machine asks of `unit`, or of one above it.
    pub(super) fn sense(&self, unit: &Unit) -> bool {
        self.units().any(|asked| asked.holds(unit))
    }

    /// What each worker machine asks of over all its sources, the most
    /// first and workers of as many by name: the [`MOST_NAMED`] that
    /// ask of most, and how many more workers there are.
    fn by_machine(&self) -> String {
        let mut machines: BTreeMap<&str, usize> = BTreeMap::new();
        for ((machine, _), asked) in &self.asked {
            *machines.entry(machine.as_str()).or_default() += asked.units.len();
        }
        let mut machines: Vec<(&str, usize)> = machines.into_iter().collect();
        machines.sort_by(|one, other| other.1.cmp(&one.1).then(one.0.cmp(other.0)));
        let named = machines.iter().take(MOST_NAMED);
        let named: Vec<String> = named
            .map(|(machine, units)| format!("{machine} {units}"))
            .collect();
        match machines.len().saturating_sub(MOST_NAMED) {
            0 => named.join(", "),
            more => format!("{}, and {more} more", named.join(", ")),
        }
    }

    /// Keeps `units` as what `machine` asks of `source` from now, in
    /// place of what it asked of it last, having let go of what
    /// lapsed. The ask that comes last is the one kept, whichever
    /// was sent first: a node that holds no ask orders none.
    ///
    /// # Errors
    ///
    /// When the worker machine's units over all its sources would be more
    /// than [`MOST_OF_A_MACHINE`], or every worker's together more than
    /// [`MOST_KEPT`]. What the worker asked of last then stands as it
    /// did, until it lapses: an ask refused renews nothing.
    fn keep(&mut self, (machine, source): (&str, &str), units: &[Unit]) -> Result<(), Past> {
        self.let_go();
        let key = (machine.to_owned(), source.to_owned());
        // What stands beside this ask, which takes the place of the
        // worker's last of the source: the worker's own, and every
        // worker's.
        let stood = self.asked.get(&key).map_or(0, |asked| asked.units.len());
        let past = |refusal, why, would| Past {
            refusal,
            why,
            would,
            asked: units.len(),
            stood,
        };
        let beside = self.asked.iter().filter(|(asked, _)| **asked != key);
        let (mut own, mut all) = (units.len(), units.len());
        for ((asker, _), asked) in beside {
            all += asked.units.len();
            if asker == machine {
                own += asked.units.len();
            }
        }
        if own > MOST_OF_A_MACHINE {
            let why = format!(
                "one room asks of at most {MOST_OF_A_MACHINE} units over all its sources, and \
                 this ask would pass that"
            );
            return Err(past(Refusal::Share, why, own));
        }
        if all > MOST_KEPT {
            let why = format!(
                "the rooms of this machine ask of at most {MOST_KEPT} units between them, \
                 and this ask would pass that"
            );
            return Err(past(Refusal::Full, why, all));
        }
        if units.is_empty() {
            self.asked.remove(&key);
        } else {
            let units = units.iter().cloned().collect();
            let (at, ask) = (Instant::now(), self.asks + 1);
            self.asks = ask;
            self.asked.insert(key, Asked { units, at, ask });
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

/// The line that tells a worker machine of `unit` as `kept` holds it,
/// as its source's reader says one: with whether it ended only where
/// `ends`, as a line of `changes` does and one of a source the table
/// says doesn't. That reader says no line whose state and ending
/// disagree ([`changes::said`](crate::sense::changes::said)): none open
/// and ended, as a change its reader ended with no state is held, with
/// the state it last had; and none merged or closed and going on, as
/// only a file at rest can have a node hold one. So a change held with
/// a state its ending disagrees with is told without that state, as its
/// ending was said.
fn told(unit: &Unit, kept: &Kept, ends: bool) -> Value {
    let mut fields = shown(unit, &kept.fields);
    // As that reader judges it: over where no state held is open.
    let state = kept.fields.get("state");
    let over = state.map(|state| state.iter().all(|state| state != "open"));
    if ends
        && over.is_some_and(|over| over != kept.ended)
        && let Some(fields) = fields.as_object_mut()
    {
        fields.remove("state");
    }
    let mut line = json!({"unit": unit.to_string(), "fields": fields});
    if ends {
        line["ends"] = json!(kept.ended);
    }
    line
}

/// Whether `open` tells a worker machine of `unit`, for the fence
/// `fences` says its cell runs in there, by the unit written as a unit
/// writes itself: where the table names it, for a cell in an agent's
/// fence or none, whose reach the worker's own table judged; and where
/// it opens it to the strictest, for a strict cell or one with no fence
/// said; and never one its source says stays here, at any fence.
fn opens_to_machine(open: &Open, fences: &BTreeMap<String, Kind>, unit: &Unit) -> bool {
    match fences.get(&unit.to_string()) {
        _ if open.sources().stays(unit) => false,
        Some(Kind::None | Kind::Fence) => open.names(unit),
        Some(Kind::Strict) | None => open.opens(unit, Kind::Strict),
    }
}

/// The answer that tells a worker machine each of `moved`, the units to
/// tell it by the count each moved at, lowest first, and `shut`: cut to
/// [`MOST_LINES`] and to [`LONGEST`], with the count to ask after next,
/// which is the last line's where it was cut and `seq`, the node's own,
/// where every one was told. A line says whether its unit ended only
/// where `ends`, as a line of `changes` does and one of a source the
/// table says doesn't.
fn answered(
    moved: BTreeMap<u64, (&Unit, &Kept)>,
    shut: Vec<String>,
    seq: u64,
    ends: bool,
) -> Response {
    // What the answer costs before any line, its count written as
    // long as one can be.
    let bare = Response::MachineSensed {
        lines: Vec::new(),
        count: u64::MAX,
        shut: shut.clone(),
    };
    let mut room = LONGEST.saturating_sub(written(&Ok(bare)));
    let (mut lines, mut count, all) = (Vec::new(), seq, moved.len());
    for (at, (unit, kept)) in moved {
        let line = told(unit, kept, ends);
        // With the comma that sets it apart from the line before.
        let long = line.to_string().len() + 1;
        // The first is told however long, since an answer cut to
        // none would have its worker ask the same again for good: a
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
    Response::MachineSensed { lines, count, shut }
}

impl Tray {
    /// What `machine` asking of `units` of `source` is told: each held
    /// unit beneath one of them the table opens to every cell that
    /// moved after the count `after`, lowest first, and all of them
    /// where `after` is past this node's own count, which then began
    /// again since the worker machine read it; the count to ask after
    /// next; and each unit asked that the table doesn't open to every
    /// cell, as shut. Cut to [`MOST_LINES`] and to [`LONGEST`], the
    /// count is the last line's. What the table opens of them is kept
    /// as what the worker asks of ([`Machines`]), and nothing of what
    /// it was told. A line is as its source's reader says one: of
    /// `changes` with whether the unit ended, and of a source the table
    /// says without, so the worker's node takes either as it takes its
    /// own reader's.
    ///
    /// # Errors
    ///
    /// When the node has yet to read its table, so can't say what it
    /// opens; when `source` is none it keeps anything of
    /// ([`Reads::of`]); when `units` aren't ones to ask of it
    /// ([`asked`]); when lanes say into this tray, whose word a line
    /// here couldn't be marked as; or when its workers would ask of
    /// more between them than it keeps ([`MOST_KEPT`]), or the worker
    /// of more than one may ([`MOST_OF_A_MACHINE`]). An ask refused
    /// keeps nothing, and the log says the lanes' mark once a run,
    /// the workers' bound once an hour at most and a worker's own once
    /// an hour a worker, naming the worker.
    pub(super) fn told_a_machine(
        &self,
        (machine, source): (&str, &str),
        units: &[String],
        after: u64,
        fences: &BTreeMap<String, Kind>,
    ) -> Reply {
        let Some(open) = self.open() else {
            return Err(
                "this node has yet to read its table of senses, so it can't say what it \
                 opens to a room"
                    .to_owned(),
            );
        };
        let ends = matches!(Reads::of(source, Some(&open))?, Reads::Changes);
        let (open, shut): (Vec<Unit>, Vec<Unit>) = asked(source, units)?
            .into_iter()
            .partition(|unit| opens_to_machine(&open, fences, unit));
        let shut: Vec<String> = shut.iter().map(Unit::to_string).collect();
        let mut held = self.lock();
        if held.lanes {
            drop(held);
            return Err(self.lanes_tell_no_machine(machine));
        }
        if let Err(past) = held.machines.keep((machine, source), &open) {
            let line = self.past_a_bound(machine, &past, &held.machines);
            drop(held);
            if let Some(line) = line {
                said!("{line}");
            }
            return Err(past.why);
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

    /// Each unit some worker machine asks of, having let go of what
    /// lapsed: what this node's receptors are to read for its workers,
    /// beside what its own cells sense, since a worker reads no source
    /// itself.
    pub(in crate::node) fn asked_by_machines(&self) -> BTreeSet<Unit> {
        let mut held = self.lock();
        held.machines.let_go();
        held.machines.units().cloned().collect()
    }

    /// The line the log is to say of `machine`'s ask `past` a bound on
    /// what worker machines ask of, where it is to say one: of the
    /// workers' bound, where an hour passed since it was last said or
    /// it never was, with what each of `machines` asks of, so the log
    /// names who holds it and not only whom it turned away; of a
    /// worker's own, where that worker wasn't said past it within the
    /// hour, nor sixteen others. Either says how many would be asked
    /// of, how many of the ask's units are open to a worker and how
    /// many its worker asked of that source before, so the counts can
    /// be held against each other. The worker is told the bound alone.
    fn past_a_bound(&self, machine: &str, past: &Past, machines: &Machines) -> Option<String> {
        let Past {
            refusal,
            why,
            would,
            asked,
            stood,
        } = past;
        let this = match stood {
            0 => format!("this ask's {asked} open to a room"),
            stood => format!("this ask's {asked} open to a room in place of {stood}"),
        };
        let counted = if matches!(refusal, Refusal::Share) {
            let last = match self.refusals.share(machine)? {
                MOST_NAMED => ", and this is the last of them, so another goes unnamed",
                _ => "",
            };
            format!(
                "it would ask of {would} with {this}; this is said once an hour a room, \
                 of {MOST_NAMED} rooms at most an hour{last}"
            )
        } else if self.refusals.again(*refusal) {
            let machines = machines.by_machine();
            format!(
                "they would ask of {would} with {this}, and ask of: {machines}; this is said \
                 once an hour at most"
            )
        } else {
            return None;
        };
        Some(format!(
            "mycelium: {machine} asked what a room senses and is refused, as each such ask \
             is while this stands: {why}: {counted}"
        ))
    }

    /// Why a tray lanes say into tells `machine` nothing, said in the log
    /// the first time a run with where the mark rests, since it stands
    /// for good and every worker machine is refused from then on.
    fn lanes_tell_no_machine(&self, machine: &str) -> String {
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
                "mycelium: {machine} asked what a room senses and is refused, as every room \
                 is from now: {why}. {rests}; this is said once a run"
            );
        }
        why.to_owned()
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// What `machine` asking of `units` of `source` after the count
    /// `after` is told ([`Tray::told_a_machine`]), asked over this node's
    /// socket: only by this node's own process, as a link it keeps in
    /// that process asks, never by another client, which could name
    /// a worker machine and read what the table opens. The first such
    /// ask of each process a run is said in the log, naming it, for
    /// [`MOST_STRANGERS`] processes at most, the last of them said as
    /// the last. And only for a machine a link this node keeps in its
    /// own process reaches as the ask comes
    /// ([`Asks::keeps`](crate::link::starts::Asks::keeps)), by the name
    /// that link took, whoever carries the node's asks of it meanwhile:
    /// the ask's own word of its worker proves nothing, and a link
    /// another process carries to the node proves at most the end of a
    /// link, and never a worker, so one naming any other machine is
    /// told and kept nothing, with no name back.
    pub(in crate::node) fn machine_senses(
        &self,
        (machine, source): (&str, &str),
        units: &[String],
        after: u64,
        fences: &BTreeMap<String, Kind>,
    ) -> Reply {
        let own = self
            .client
            .is_some_and(|pid| u32::try_from(pid).is_ok_and(|pid| pid == std::process::id()));
        if !own {
            let refusals = &self.sensing.tray.refusals;
            if let Some(nth) = refusals.stranger(self.client) {
                let who = self.client.map_or_else(
                    || "a process the kernel didn't name".to_owned(),
                    |pid| format!("process {pid}"),
                );
                let last = if nth == MOST_STRANGERS {
                    ", and this is the last of them, so a later such process goes unnamed"
                } else {
                    ""
                };
                said!(
                    "mycelium: {who}, a client of this node's socket and no end of a link the \
                     node keeps in its own process, asked what a room senses, which is \
                     refused, as each such ask is: this is said once a process, of \
                     {MOST_STRANGERS} processes at most a run{last}"
                );
            }
            return Err(
                "what a room senses is told only to a link this node keeps in its own \
                 process, never to another client of its socket"
                    .to_owned(),
            );
        }
        if !self.asks.keeps(machine) {
            return Err(
                "this node keeps no link in its own process to the machine this ask names \
                 as its room, so it tells and keeps nothing for it"
                    .to_owned(),
            );
        }
        let told = self
            .sensing
            .tray
            .told_a_machine((machine, source), units, after, fences);
        if told.is_ok() {
            let now = jiff::Timestamp::now().as_millisecond();
            self.sensing.machines_ask(now);
        }
        told
    }

    /// What `machine` asking of `units` of `source` after the count
    /// `after` is told ([`Self::machine_senses`]), held until it is
    /// told something: a unit it asks of moved past `after`, one is
    /// shut to it, or `after` is past this node's count, which began
    /// again since. Each unit that moves wakes it to ask again, as
    /// does each half of [`KEPT_FOR`], which keeps what it asks of;
    /// a refusal, as when the link that asks ended, is told at once.
    /// After [`HELD_AT_MOST`] it is told that nothing moved, and as
    /// soon as that machine's later ask of `source` takes its place,
    /// so it keeps nothing that one let go; an ask of nothing waits
    /// on nothing, and is told at once.
    pub(in crate::node) async fn machine_senses_held(
        &self,
        (machine, source): (&str, &str),
        units: &[String],
        after: u64,
        fences: &BTreeMap<String, Kind>,
    ) -> Reply {
        let tray = &self.sensing.tray;
        let mut moved = tray.lock().machines.moved.subscribe();
        let until = Instant::now() + HELD_AT_MOST;
        let key = (machine.to_owned(), source.to_owned());
        let kept = || tray.lock().machines.asked.get(&key).map(|it| it.ask);
        loop {
            let answer = self.machine_senses((machine, source), units, after, fences);
            let quiet = matches!(
                &answer,
                Ok(Response::MachineSensed { lines, count, shut })
                    if lines.is_empty() && shut.is_empty() && *count >= after
            );
            if !quiet || units.is_empty() {
                return answer;
            }
            let ours = kept();
            tokio::select! {
                gone = moved.changed() => if gone.is_err() {
                    return answer;
                },
                () = tokio::time::sleep(KEPT_FOR / 2) => {}
                () = tokio::time::sleep_until(until) => return answer,
            }
            if kept() != ours {
                return answer;
            }
        }
    }
}
