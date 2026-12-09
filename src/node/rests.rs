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
//! session no presence does, and its harness no heavy run in hand,
//! running or waiting, which the pool places on the very rooms no
//! session lives on, where a room that says none of its runs is
//! kept as one that has some; it declares no leaving it means
//! ([`crate::handover::leaving`]), which its handover and its maker
//! read over the link; it tells the node of no session on a room
//! beside it that the node links no machine of, whose rows hang on
//! its link ([`crate::link::shown::Shown`]); and a room beside it
//! names it as one its own link stands with ([`Machine::stands`]),
//! so the node still hears that the room is there by another road
//! than the link it lets rest. Of the rooms that pass all of that,
//! the few with the most room are kept linked as ground
//! ([`GROUND`]), so that work placed from here always has a room
//! whose word is fresh.
//!
//! A word another room passes on decides nothing here but whether a
//! link would rest: no session, readiness or fact of the room named
//! is read from the room that names it. The namer is one this node
//! links itself and reaches as its worker, since only such a room's
//! way in is this node's own, and its word counts only while the
//! node hears it ([`HEARD_WITHIN`]): a room unheard for minutes may
//! have dropped each link it named.
//!
//! Only a room whose own link is kept, and heard, names another: for
//! what is on it, or as ground. A room that would itself rest takes
//! its word with its link, so two empty rooms that name only each
//! other are both kept. One that declares its leaving names still,
//! until it goes: what it named is judged again on each ask.
//!
//! Not weighed yet, and named as such by [`Rest::WEIGHS`] leaving
//! them out and by the line a person reads: a start on its way there,
//! a run this node handed on, a quest shared with the room, and a
//! program the room's node holds parked, which its count of those
//! running leaves out. No link rests until those are.

use std::collections::BTreeMap;

use super::business::Held;
use crate::facts::{Machine, Readiness};
use crate::wire::{Rest, Rests};

/// How many rooms that would otherwise rest are kept linked, those
/// with the most room first: the ground a start or a carry from this
/// node lands on. Three covers one carry and two rooms that refuse it
/// inside the half hour before one is asked again.
pub(super) const GROUND: usize = 3;

/// For how many seconds a machine's word of itself counts as fresh,
/// where it is the machine weighed and where it names a room beside
/// it: three of the minutes it says its machine by.
const HEARD_WITHIN: i64 = 180;

/// What the node itself has of one machine it links.
#[derive(Debug, Clone, Copy)]
pub(super) struct Seen {
    /// Whether it is a worker of the node's.
    pub(super) worker: bool,
    /// The sessions the node holds under it.
    pub(super) held: Held,
    /// How many sessions it tells the node of on rooms beside it
    /// that the node links no machine of.
    pub(super) tells: usize,
}

/// By how many seconds a machine's word of itself may be ahead of
/// this node's clock and still count: the two clocks' drift, and no
/// more, so a room whose clock runs far ahead reads as unheard, never
/// as fresh for longer than it is.
const AHEAD_MOST: i64 = 60;

/// Whether the node hears `one` as of `now`: it is in reach and
/// said itself within [`HEARD_WITHIN`], never where its time can't
/// be read, or is ahead of `now` by more than [`AHEAD_MOST`].
fn heard(one: &Machine, now: jiff::Timestamp) -> bool {
    let Ok(at) = one.measured_at.parse::<jiff::Timestamp>() else {
        return false;
    };
    let ago = now.as_second() - at.as_second();
    one.state == Readiness::Ready && (-AHEAD_MOST..=HEARD_WITHIN).contains(&ago)
}

/// How many of `stay`, the machines whose link the node keeps for
/// what is on them or as ground, name `machine` as one their own link
/// stands with: each a worker of the node's other than `machine`, by
/// its own record among `machines` where the node hears it. A room
/// whose own link would rest is none of them, since its word goes
/// with its link; nor is one kept only for want of a name, so that
/// what is said of one room never hangs on the order rooms are
/// judged in.
fn named_by(
    machine: &str,
    stay: &BTreeMap<&str, Seen>,
    machines: &[Machine],
    now: jiff::Timestamp,
) -> usize {
    let names = |one: &&Machine| {
        one.name != machine
            && stay.get(one.name.as_str()).is_some_and(|seen| seen.worker)
            && heard(one, now)
            && one.stands.iter().any(|stood| stood == machine)
    };
    machines.iter().filter(names).count()
}

/// What keeps the link with the machine `seen` is of, by the names of
/// [`Rest::WEIGHS`] in their order, but a name and its place as
/// ground: `own` is its record. A room that says no room of its own,
/// or none of the runs its harness has in hand, is kept as one with
/// a run: the loop that writes its queue's record may have ended
/// while runs go on, so no word of them is not told, never none. A
/// leaving is read from its record however old, since a machine
/// declares it once, and one from the
/// year 3000 on is a provider's word that it keeps the machine for
/// good, which nothing reads as a leaving.
fn kept(seen: Seen, own: Option<&Machine>, now: jiff::Timestamp) -> Vec<String> {
    if !seen.worker {
        return vec!["lasting".to_owned()];
    }
    let heard = own.filter(|one| heard(one, now));
    let in_hand = |one: &Machine| one.room.as_ref().and_then(|room| room.in_hand);
    let leaves = |one: &Machine| {
        crate::handover::leaving(one.declared.as_ref().and_then(|said| said.leaves_at))
    };
    let weighed = [
        ("sessions", seen.held.living > 0),
        ("parked", seen.held.parked > 0),
        ("unheard", heard.is_none()),
        (
            "holds",
            heard.is_some_and(|one| one.holds.is_none_or(|holds| holds > 0)),
        ),
        (
            "runs",
            heard.is_some_and(|one| {
                in_hand(one).is_none_or(|runs| runs.running > 0 || runs.waiting > 0)
            }),
        ),
        ("leaving", own.is_some_and(|one| leaves(one).is_some())),
        ("tells", seen.tells > 0),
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
/// Ground is laid first, of the rooms nothing on them keeps, so that
/// a room is named only by rooms whose links are kept
/// ([`named_by`]).
pub(super) fn of(
    linked: &BTreeMap<String, Seen>,
    machines: &[Machine],
    now: jiff::Timestamp,
) -> Rests {
    let own = |machine: &str| machines.iter().find(|one| one.name == machine);
    let mut rows: Vec<Rest> = linked
        .iter()
        .map(|(machine, seen)| Rest {
            machine: machine.clone(),
            keeps: kept(*seen, own(machine), now),
            ..Rest::default()
        })
        .collect();
    let mut ground: Vec<&mut Rest> = rows.iter_mut().filter(|one| one.keeps.is_empty()).collect();
    ground.sort_by_key(|one| as_ground(own(&one.machine)));
    for one in ground.into_iter().take(GROUND) {
        one.keeps.push("ground".to_owned());
    }
    let stays = |one: &&Rest| !one.keeps.is_empty();
    let stay: BTreeMap<&str, Seen> = (rows.iter().filter(stays))
        .filter_map(|one| linked.get_key_value(&one.machine))
        .map(|(machine, seen)| (machine.as_str(), *seen))
        .collect();
    for one in &mut rows {
        if linked.get(&one.machine).is_none_or(|seen| !seen.worker) {
            continue;
        }
        let named = named_by(&one.machine, &stay, machines, now);
        one.named_by = (named > 0).then_some(named);
        if named == 0 && one.keeps.last().is_none_or(|last| last != "ground") {
            one.keeps.push("unnamed".to_owned());
        }
        one.rests = one.keeps.is_empty();
    }
    Rests {
        says: said(&rows),
        weighs: Rest::WEIGHS.map(str::to_owned).to_vec(),
        machines: rows,
    }
}

/// What a node of this build weighs of no machine yet, as the line a
/// person reads says it, so that a count of links that would rest is
/// never read as a count of links safe to rest.
const UNWEIGHED: &str =
    "a start on its way, a run handed on, a quest shared, a program parked there";

/// `rows` in a line a person reads: how many machines, how many
/// links would rest, and how many are kept as ground, for what is on
/// them or unknown of them, for no room naming them alone, and as no
/// worker of the node's; and what is weighed of none yet.
fn said(rows: &[Rest]) -> String {
    let kept_by = |name: &str| {
        rows.iter()
            .filter(|one| one.keeps.first().is_some_and(|first| first == name))
            .count()
    };
    let (ground, unnamed, lasting) = (kept_by("ground"), kept_by("unnamed"), kept_by("lasting"));
    let rest = rows.iter().filter(|one| one.rests).count();
    format!(
        "machines this node links itself: {}; links it would let rest: {rest}; kept as \
         ground: {ground}; kept for what is there, or unknown of it: {}; unnamed by any \
         room beside: {unnamed}; no worker of its own: {lasting}; not weighed yet: {UNWEIGHED}",
        rows.len(),
        rows.len() - rest - ground - unnamed - lasting,
    )
}
