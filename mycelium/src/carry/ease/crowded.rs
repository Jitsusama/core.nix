//! A machine eased for how busy its cores are.
//!
//! A machine's pressure says it is over once its work stalls, and a
//! machine fills before that: half its cores spent is as full as one
//! is packed ([`ROOM_PROCESSOR`]), and work started on it past that
//! crowds what is there while another machine idles. So each look
//! weighs, beside the reading, the share of its machine's cores its
//! node measured busy, and remembers since when that has been half
//! of them or more ([`Crowd`]).
//!
//! Where the machine's pressure moves nothing and its looks have read
//! half its cores busy for [`HOT_FOR`], the latest among them, it
//! carries one session, chosen and paced as any carry to ease it is
//! ([`super::carry`]), to a machine that takes work, has room in the
//! reading and has fewer than half its cores taken as placement
//! counts them ([`spare`]). It puts none to sleep for it, since a
//! sleep frees memory and no core. A machine whose pressure can't be
//! felt never eases itself, by this either: one within another
//! measures its host's cores.
//!
//! A machine with more work than cores doesn't wait those minutes.
//! Where its node judges its processors saturated, by a load of the
//! last minute at its cores with work stalled through half of it
//! ([`crate::room::felt`]), at [`SATURATED_FOR`] looks on end, it
//! carries one session the same way to a machine with the same
//! space: the load is a minute's already, and a machine so far past
//! its cores stalls what runs on it long before a pressure has
//! held. Where its kernel says no minute of its stalls the load is
//! judged alone, and its line says so.
//!
//! The share busy is the node's own measure of its machine, taken as
//! it looks, and no word of the reading's nor of its queue's record:
//! the reading says each machine's share spent with its pressure in
//! it, which runs held to their share raise while cores idle, and
//! the record is a file a session can write.

use jiff::Timestamp;

use super::{Cell, Choice, HOT_FOR, Here, History, carry, nothing, takes_from};
use crate::balance::{Flag, ROOM_PROCESSOR, Reading};
use crate::facts::Machine;
use crate::placement;
use crate::room::work_stalled;

/// How many looks on end a node judges its machine's processors
/// saturated before it carries a session for it.
const SATURATED_FOR: u32 = 2;

/// Since when a machine's looks have read half its cores busy, and
/// how many on end have judged its processors saturated.
#[derive(Debug, Default)]
pub(super) struct Crowd {
    /// When the first look of the run read so.
    since: Option<Timestamp>,
    /// Whether the latest look read fewer busy.
    lull: bool,
    /// How many looks on end, the latest among them, its node
    /// judged its processors saturated.
    saturated: u32,
    /// Whether the latest look judged them so by its load alone,
    /// its kernel saying no minute of its stalls.
    alone: bool,
}

impl Crowd {
    /// Takes in whether the look `at` read half the cores busy. A
    /// lone look reading fewer keeps the run, as a lone cool reading
    /// keeps a run over; a second in a row ends it.
    fn note(&mut self, busy: bool, at: Timestamp) {
        if busy {
            self.since.get_or_insert(at);
            self.lull = false;
        } else if std::mem::replace(&mut self.lull, true) {
            self.since = None;
        }
    }

    /// Since when half the cores have been busy, where the latest
    /// look read so too: nothing is done on a look that read fewer.
    fn since(&self) -> Option<Timestamp> {
        self.since.filter(|_| !self.lull)
    }

    /// Whether half the cores have been busy for [`HOT_FOR`] as of
    /// `now`.
    fn held(&self, now: Timestamp) -> bool {
        self.since()
            .is_some_and(|since| now.duration_since(since) >= HOT_FOR)
    }

    /// Takes in whether the look's node judged its processors
    /// saturated, and whether by its load `alone`: one that didn't
    /// starts the count of looks again.
    fn judged(&mut self, saturated: bool, alone: bool) {
        self.saturated = if saturated {
            self.saturated.saturating_add(1)
        } else {
            0
        };
        self.alone = saturated && alone;
    }

    /// Whether the machine carries a session for its cores as of
    /// `now`: half of them busy for [`HOT_FOR`], or more work than
    /// cores at [`SATURATED_FOR`] looks on end.
    fn carries(&self, now: Timestamp) -> bool {
        self.saturated >= SATURATED_FOR || self.held(now)
    }

    /// What a carry's reason says of it, after the machine's load:
    /// since when it has been over, `hot_since`, and that it has
    /// more work than cores where it goes for that, by its load
    /// alone where its stalls were unsaid; or, of one not
    /// over, since when half its cores have been busy, and nothing
    /// where the latest look read fewer busy.
    pub(super) fn said(&self, hot_since: Option<Timestamp>) -> String {
        let work = match (self.saturated >= SATURATED_FOR, self.alone) {
            (true, true) => " with more work than cores by its load alone",
            (true, false) => " with more work than cores",
            (false, _) => "",
        };
        match (hot_since, self.since()) {
            (Some(since), _) => format!(" since {since}{work}"),
            (None, Some(since)) => format!(" with half its cores busy since {since}"),
            (None, None) => String::new(),
        }
    }
}

impl History {
    /// Takes in `reading` ([`History::read`]) and, as of `now`,
    /// whether `here`'s node measured half its cores busy or more,
    /// and whether it judged its processors saturated, by its load
    /// alone where its room says no minute of its stalls. Fewer
    /// where it says no share, or one that is no number; not
    /// saturated where it felt no room.
    pub fn looked(&mut self, here: &Here, reading: &Reading, now: Timestamp) {
        self.read(here.name, reading);
        let own = here.machines.iter().find(|one| one.name == here.name);
        let share = own.and_then(|own| own.cpu.busy.filter(|busy| busy.is_finite()));
        self.crowd
            .note(share.is_some_and(|busy| busy >= ROOM_PROCESSOR), now);
        let room = own.and_then(|own| own.room.as_ref());
        let saturated = room.and_then(|room| room.saturated) == Some(true);
        let alone = room.is_some_and(|room| work_stalled(room).is_none());
        self.crowd.judged(saturated, alone);
    }
}

/// Whether half of `machine`'s cores or more are taken as of `now`, as
/// placement measures them, or none where it can't be told.
fn taken_half(machine: &Machine, now: Timestamp) -> Option<bool> {
    let (cores, taken) = placement::cores_taken(machine, now)?;
    Some(taken >= ROOM_PROCESSOR * f64::from(cores))
}

/// What `here` does of its `cells` where its pressure moves nothing,
/// for `why`: a carry, where its pressure can be felt and half its
/// cores have been busy for [`HOT_FOR`] or it has had more work
/// than cores at [`SATURATED_FOR`] looks on end, or nothing, saying
/// beside `why` how far short of either it is.
pub(super) fn choose(
    here: &Here,
    cells: &[Cell],
    reading: &Reading,
    history: &History,
    now: Timestamp,
    why: String,
) -> Choice {
    let felt = reading
        .machines
        .iter()
        .any(|load| load.machine == here.name && load.stall.is_some());
    let crowd = &history.crowd;
    if !felt {
        return nothing(why);
    }
    if crowd.carries(now) {
        return carry(here, cells, reading, history, now);
    }
    if crowd.saturated > 0 {
        return nothing(format!(
            "{why}; and it has had more work than cores for {} look, not {SATURATED_FOR} on end",
            crowd.saturated
        ));
    }
    match crowd.since() {
        Some(since) => nothing(format!(
            "{why}; and half its cores have been busy only since {since}, not {} minutes",
            HOT_FOR.as_mins()
        )),
        None => nothing(why),
    }
}

/// Whether `machine` has space for a session of a machine eased for
/// its busy cores: `reading` says it takes work and has room, and
/// fewer than half its cores are taken as placement counts them, its
/// runs in hand and waiting with its cores busy. One that doesn't say
/// what is taken of them has none.
fn spare(machine: &Machine, reading: &Reading, now: Timestamp) -> bool {
    let open = |load: &crate::balance::Load| load.ready && load.room;
    let said = reading
        .machines
        .iter()
        .any(|load| load.machine == machine.name && open(load));
    said && taken_half(machine, now) == Some(false)
}

/// The machines `here` may carry to: those with room while it is over,
/// as the watch holds it and in `reading` itself, or with space while
/// half its cores have been busy for [`HOT_FOR`] or it has more work
/// than cores ([`Crowd::carries`], [`spare`]); peers
/// or workers that declare they take carries and that `here` names,
/// whose facts in `reading` aren't too old to place by, and none a
/// session came from within the hour. [`carry`] then leaves out those
/// where no carried session starts, and [`super::carried`] the
/// person's own outside the cloud, those unheard, those cordoned that
/// refuse by nothing, and those whose work disk is nearly full. A
/// worker is where the person's load goes off their machines, so one
/// named that says it takes carries takes a session where their
/// ground in the cloud takes none; [`super::ground::firm`] still
/// keeps a strict session off it. A machine last heard minutes ago
/// may have filled up since, or its link may be down, so a carry
/// there may close a session here that it can't open there.
pub(super) fn peers(
    here: &Here,
    reading: &Reading,
    history: &History,
    now: Timestamp,
) -> Vec<Machine> {
    let cool = |flags: &[Flag], name: &str| {
        flags.iter().any(
            |flag| matches!(flag, Flag::HotWhileCool { hot, cool } if hot == here.name && cool == name),
        )
    };
    let stale = |name: &str| {
        reading
            .flags
            .iter()
            .any(|flag| matches!(flag, Flag::Stale { machine } if machine == name))
    };
    let held = reading.held.as_deref().unwrap_or_default();
    let crowded = history.crowd.carries(now);
    here.machines
        .iter()
        .filter(|machine| {
            let by_pressure = cool(held, &machine.name) && cool(&reading.flags, &machine.name);
            let by_use = crowded && spare(machine, reading, now);
            machine.name != here.name && (by_pressure || by_use) && !stale(&machine.name)
        })
        .filter(|machine| takes_from(here, machine))
        .filter(|machine| !history.came_from(here.name, &machine.name, now))
        .cloned()
        .collect()
}
