//! Which of the machines this node links itself it would let its link
//! with rest, said to whoever asks at its socket
//! ([`crate::wire::Request::Rests`]).
//!
//! Joel on 8 December 2026: «we should not be relying on my laptop, it
//! is heavily loaded». His node dialled every room, and half held no
//! living session. A link to a room with nothing on it can rest, and
//! be dialled again on need, but only where it is safe: this is the
//! judgement, made and said before any link rests by it, so that the
//! number, and what keeps each link that stays, is read at home first.
//! Nothing here ends, rests or dials a link.
//!
//! A link would rest where the machine is a worker of this node's;
//! the node holds no session there, living or parked
//! ([`super::business`]); the machine's own word of itself is fresh
//! and says its node holds no program running, which counts a fenced
//! session no presence does; and a room beside it names it as one its
//! own link stands with ([`Machine::stands`]), so the node still
//! hears that the room is there by another road than the link it
//! lets rest. Of the rooms that pass all of that, the few with the
//! most room are kept linked as ground ([`GROUND`]), so that work
//! placed from here always has a room whose word is fresh.
//!
//! A word another room passes on decides nothing here but whether a
//! link would rest: no session, readiness or fact of the room named
//! is read from the room that names it. The namer is one this node
//! links itself and reaches as its worker, since only such a room's
//! way in is this node's own, and its word counts only while fresh
//! ([`NAMED_WITHIN`]): the names are a room's reading of its marks
//! within the minutes before it said them.
//!
//! Not weighed yet, and named as such by [`Rest::WEIGHS`] leaving
//! them out: a start or a run on its way there, a quest shared with
//! the room, the sessions it tells of rooms beside it, and a leaving
//! it declares. No link rests until those are.

use std::collections::BTreeMap;

use super::business::Held;
use crate::facts::{Machine, Readiness};
use crate::wire::{Rest, Rests};

/// How many rooms that would otherwise rest are kept linked, those
/// with the most room first: the ground a start or a carry from this
/// node lands on. Three covers one carry and two rooms that refuse it
/// inside the half hour before one is asked again.
pub(super) const GROUND: usize = 3;

/// For how many seconds a machine's word of itself counts as fresh
/// where it is the machine weighed: three of the minutes it says its
/// machine by.
const HEARD_WITHIN: i64 = 180;

/// For how many seconds a room's word counts where it names a room
/// beside it: the five minutes its names reach back, and a minute for
/// the word to come.
const NAMED_WITHIN: i64 = 360;

/// What the node itself has of one machine it links.
#[derive(Debug, Clone, Copy)]
pub(super) struct Seen {
    /// Whether it is a worker of the node's.
    pub(super) worker: bool,
    /// The sessions the node holds under it.
    pub(super) held: Held,
}

/// Whether `one` said itself within `seconds` before `now`, in reach:
/// never where its time can't be read, or is ahead by more than that.
fn fresh(one: &Machine, now: jiff::Timestamp, seconds: i64) -> bool {
    let Ok(at) = one.measured_at.parse::<jiff::Timestamp>() else {
        return false;
    };
    one.state == Readiness::Ready && (now.as_second() - at.as_second()).abs() <= seconds
}

/// How many of `linked` name `machine` as one their own link stands
/// with: each a worker of the node's other than `machine`, by its own
/// record among `machines` where that is fresh.
fn named_by(
    machine: &str,
    linked: &BTreeMap<String, Seen>,
    machines: &[Machine],
    now: jiff::Timestamp,
) -> usize {
    let names = |one: &&Machine| {
        one.name != machine
            && linked.get(&one.name).is_some_and(|seen| seen.worker)
            && fresh(one, now, NAMED_WITHIN)
            && one.stands.iter().any(|stood| stood == machine)
    };
    machines.iter().filter(names).count()
}

/// What keeps the link with the machine `seen` is of, by the names of
/// [`Rest::WEIGHS`] in their order, but its place as ground: `own` is
/// its record, and `named` how many rooms beside it name it.
fn kept(seen: Seen, own: Option<&Machine>, named: usize, now: jiff::Timestamp) -> Vec<String> {
    if !seen.worker {
        return vec!["lasting".to_owned()];
    }
    let heard = own.filter(|one| fresh(one, now, HEARD_WITHIN));
    let weighed = [
        ("sessions", seen.held.living > 0),
        ("parked", seen.held.parked > 0),
        ("unheard", heard.is_none()),
        (
            "holds",
            heard.is_some_and(|one| one.holds.is_none_or(|holds| holds > 0)),
        ),
        ("unnamed", named == 0),
    ];
    let keeps = weighed.iter().filter(|(_, keeps)| *keeps);
    keeps.map(|(name, _)| (*name).to_owned()).collect()
}

/// How `one` ranks as ground, the least first: a room that says it
/// has room, under its limits and its processors not saturated,
/// before one that doesn't; then the more memory free; then by name.
fn as_ground(one: Option<&Machine>) -> (bool, std::cmp::Reverse<u64>) {
    let room = one.and_then(|one| one.room.as_ref());
    let clear = room.is_some_and(|room| {
        room.saturated != Some(true) && room.over.as_ref().is_some_and(Vec::is_empty)
    });
    let free = room.map_or(0, |room| room.memory_available);
    (!clear, std::cmp::Reverse(free))
}

/// Which of `linked`, the machines whose claim the node's own process
/// holds with what it has of each, it would let its link with rest as
/// of `now`, by each machine's record among `machines`: each in the
/// order of their names with what keeps it, and the whole in a line.
pub(super) fn of(
    linked: &BTreeMap<String, Seen>,
    machines: &[Machine],
    now: jiff::Timestamp,
) -> Rests {
    let own = |machine: &str| machines.iter().find(|one| one.name == machine);
    let mut rows: Vec<Rest> = linked
        .iter()
        .map(|(machine, seen)| {
            let named = if seen.worker {
                named_by(machine, linked, machines, now)
            } else {
                0
            };
            Rest {
                machine: machine.clone(),
                keeps: kept(*seen, own(machine), named, now),
                named_by: (named > 0).then_some(named),
            }
        })
        .collect();
    let mut ground: Vec<&mut Rest> = rows.iter_mut().filter(|one| one.keeps.is_empty()).collect();
    ground.sort_by_key(|one| as_ground(own(&one.machine)));
    for one in ground.into_iter().take(GROUND) {
        one.keeps.push("ground".to_owned());
    }
    Rests {
        says: said(&rows),
        weighs: Rest::WEIGHS.map(str::to_owned).to_vec(),
        machines: rows,
    }
}

/// `rows` in a line a person reads: how many machines, how many
/// links would rest, and how many are kept as ground, for what is on
/// them or unknown of them, for no room naming them alone, and as no
/// worker of the node's.
fn said(rows: &[Rest]) -> String {
    let kept_by = |name: &str| {
        rows.iter()
            .filter(|one| one.keeps.first().is_some_and(|first| first == name))
            .count()
    };
    let (ground, unnamed, lasting) = (kept_by("ground"), kept_by("unnamed"), kept_by("lasting"));
    let rest = rows.iter().filter(|one| one.keeps.is_empty()).count();
    format!(
        "machines this node links itself: {}; links it would let rest: {rest}; kept as \
         ground: {ground}; kept for what is there, or unknown of it: {}; unnamed by any \
         room beside: {unnamed}; no worker of its own: {lasting}",
        rows.len(),
        rows.len() - rest - ground - unnamed - lasting,
    )
}
