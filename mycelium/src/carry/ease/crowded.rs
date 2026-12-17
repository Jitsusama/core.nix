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

/// Since when a machine's looks have read half its cores busy.
#[derive(Debug, Default)]
pub(super) struct Crowd {
    /// When the first look of the run read so.
    since: Option<Timestamp>,
    /// Whether the latest look read fewer busy.
    lull: bool,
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

    /// What a carry's reason says of it, after the machine's load:
    /// nothing where the latest look read fewer busy.
    pub(super) fn said(&self) -> String {
        self.since().map_or_else(String::new, |since| {
            format!(" with half its cores busy since {since}")
        })
    }
}

impl History {
    /// Takes in `reading` ([`History::read`]) and, as of `now`,
    /// whether `here`'s node measured half its cores busy or more.
    /// Fewer where it says no share, or one that is no number.
    pub fn looked(&mut self, here: &Here, reading: &Reading, now: Timestamp) {
        self.read(here.name, reading);
        let own = here.machines.iter().find(|one| one.name == here.name);
        let share = own.and_then(|own| own.cpu.busy.filter(|busy| busy.is_finite()));
        self.crowd
            .note(share.is_some_and(|busy| busy >= ROOM_PROCESSOR), now);
    }
}

/// Whether half of `machine`'s cores or more are taken as of `now`, as
/// placement measures them, or none where it can't be told.
fn taken_half(machine: &Machine, now: Timestamp) -> Option<bool> {
    let (cores, taken) = placement::cores_taken(machine, now)?;
    Some(taken >= ROOM_PROCESSOR * f64::from(cores))
}

/// What `here` does of its `cells` where its pressure moves nothing,
/// for `why`: a carry, where its pressure can be felt
/// and half its cores have been busy for [`HOT_FOR`], or nothing,
/// saying beside `why` since when they have been where that is
/// shorter.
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
    match history.crowd.since().filter(|_| felt) {
        Some(_) if history.crowd.held(now) => carry(here, cells, reading, history, now),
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
/// half its cores have been busy for [`HOT_FOR`] ([`spare`]); peers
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
    let crowded = history.crowd.held(now);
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
