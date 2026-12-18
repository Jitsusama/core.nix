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
//! Nothing here ends, rests or dials a link: a node started saying
//! so acts on it ([`super::rested`]), and no other does.
//!
//! A link would rest where the machine is a worker of this node's;
//! the node holds no session there, living or parked
//! ([`super::business`]); the machine's own word of itself is fresh
//! and says its node holds no program running, which counts a fenced
//! session no presence does, and its harness no heavy run in hand,
//! running or waiting, which the pool places on the very machines no
//! session lives on, where a machine that says none of its runs is kept by
//! a name of its own; it declares no leaving it means
//! ([`crate::handover::leaving`]), which its handover and its maker read
//! over the link; it tells the node of no session on a machine beside it
//! that the node links no machine of, whose rows hang on its link
//! ([`crate::link::shown::Shown`]); no start this node placed is on its way
//! there, no run it handed on runs there or is on its way, and no carry it
//! asked has the machine in hand ([`Marks`]); and a machine beside it names
//! it as one its own link stands with ([`Machine::stands`]), so the node
//! still hears that the machine is there by another road than the link it
//! lets rest. Of the machines nothing on them keeps, named or not, the few
//! with the most room are kept linked as ground ([`GROUND`]) before any
//! name is read, so that work placed from here always has a machine whose
//! word is fresh.
//!
//! A word another machine passes on decides nothing here but whether a link
//! would rest: no session, readiness or fact of the machine named is read
//! from the machine that names it. The namer is one this node links itself
//! and reaches as its worker, since only such a machine's way in is this
//! node's own, and its word counts only while the node hears it
//! ([`HEARD_WITHIN`]): a machine unheard for minutes may have dropped each
//! link it named.
//!
//! Only an agents' machine whose own link is kept, and heard, names
//! another: for what is on it, or as ground. A machine that would itself
//! rest takes its word with its link, so two empty machines that name only
//! each other are both kept. One that declares its leaving names still,
//! until it goes: what it named is judged again on each ask.
//!
//! A quest shared with a room keeps no link while nothing of it
//! moves: its mark says the room may hold the quest's record, and
//! with no session or program there nothing reads that copy (G2E0EI,
//! 9 December 2026). What strands is a carry in flight, which is
//! weighed.
//!
//! A row is said as soon as its link holds its machine's claim,
//! which may be before that machine's sessions are heard
//! ([`super::business`]): an agents' machine linked for the first time may
//! read as one to rest for the moment before it says who lives there, so
//! whatever acts on a verdict asks again first.
//!
//! Not weighed yet, and named as such by [`Rest::WEIGHS`] leaving
//! them out and by the line a person reads: a carry asked back of
//! the machine, whose handover is marked as taken home; a lend that goes
//! through the machine; a program the machine's node holds parked, which
//! its count of those running leaves out; and the machine's own load, since
//! its harness's count holds only the runs that went through its door. No
//! node is to be started letting links rest until those are.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::business::Held;
use crate::facts::{Machine, Readiness};
use crate::share::exchange::Places;
use crate::wire::{Rest, Rests};

/// How many agents' machines that would otherwise rest are kept linked,
/// those with the most room first: the ground a start or a carry from this
/// node lands on. Three covers one carry and two machines that refuse it
/// inside the half hour before one is asked again.
pub(super) const GROUND: usize = 3;

/// For how many seconds a machine's word of itself counts as fresh,
/// where it is the machine weighed and where it names a machine beside it:
/// three of the minutes it says its machine by.
const HEARD_WITHIN: i64 = 180;

/// What the node itself has of one machine it links.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Seen {
    /// Whether it is a worker of the node's.
    pub(super) worker: bool,
    /// The sessions the node holds under it.
    pub(super) held: Held,
    /// How many sessions it tells the node of on machines beside it that
    /// the node links no machine of.
    pub(super) tells: usize,
    /// Whether a start the node placed there is still on its way
    /// ([`crate::placement::Starts::placed_on`]).
    pub(super) starting: bool,
    /// How many runs the node handed on to it still run.
    pub(super) handed: usize,
    /// Whether a carry the node asked has it in hand, by what the
    /// node holds of its asks or by a mark ([`Marks::name`]), or the
    /// marks can't be read.
    pub(super) carried: bool,
}

/// The marks a carry this node asked lays under the folders it
/// shares quests by, where its ask gave a session: those of the carries
/// asked and not answered, listed once for an answer, so each machine is
/// judged by the same. They outlast the node, so a carry asked before it
/// started again is still weighed; an ask that gave no session lays none,
/// and is weighed by what the node holds of it instead
/// ([`super::Shared::carries_out`]).
pub(super) struct Marks<'a> {
    /// The folders, where the node shares quests: one that shares
    /// none lays no mark.
    places: Option<&'a Places>,
    /// The machine carried to and the machine asked of each carry asked and
    /// not answered; none where they can't be listed.
    asking: Option<Vec<(String, String)>>,
}

impl<'a> Marks<'a> {
    /// The marks under `places` as they stand.
    pub(super) fn read(places: Option<&'a Places>) -> Self {
        let listed = |places: &Places| {
            let asking = places.carries_asking().ok()?;
            let named = |(to, _, asked)| (to, asked);
            Some(asking.into_iter().map(named).collect())
        };
        Self {
            places,
            asking: places.and_then(listed),
        }
    }

    /// Whether a mark says a carry has `machine` in hand: one asked
    /// and not answered names it, as the machine carried to or the one
    /// asked, or it holds a session on a quest given for a carry. Marks
    /// that can't be listed say that one may, so its link is kept.
    pub(super) fn name(&self, machine: &str) -> bool {
        let Some(places) = self.places else {
            return false;
        };
        let Some(asking) = &self.asking else {
            return true;
        };
        let Ok(given) = places.given_named(machine) else {
            return true;
        };
        asking
            .iter()
            .any(|(to, asked)| to == machine || asked == machine)
            || given
                .iter()
                .any(|quest| places.given_a_session_for_a_carry(machine, quest))
    }
}

/// By how many seconds a machine's word of itself may be ahead of
/// this node's clock and still count: the two clocks' drift, and no
/// more, so an agents' machine whose clock runs far ahead reads as unheard,
/// never as fresh for longer than it is.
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

/// Whether `one`'s own word of itself says a session started there
/// would lack nothing: it says what one would lack, and that is
/// nothing. A word that says none of it is no such word.
pub(super) fn lacks_nothing(one: &Machine) -> bool {
    let lacks = one.room.as_ref().and_then(|room| room.lacks.as_ref());
    lacks.is_some_and(Vec::is_empty)
}

/// How many of `stay`, the machines whose link the node keeps for
/// what is on them or as ground, name `machine` as one their own link
/// stands with: each a worker of the node's other than `machine`, by
/// its own record among `machines` where the node hears it. An agents'
/// machine whose own link would rest is none of them, since its word goes
/// with its link; nor is one kept only for want of a name, so that what is
/// said of one machine never hangs on the order machines are judged in.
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

/// Whether `machine`, whose link the node let rest, is named still by
/// an agents' machine among `linked` whose own link `said`, the node's
/// judgement of those it links now, keeps for what is on it or as ground
/// ([`named_by`]). One that none names is dialled again: nothing
/// tells the node it is there.
pub(super) fn named_at_rest(
    machine: &str,
    linked: &BTreeMap<String, Seen>,
    said: &Rests,
    machines: &[Machine],
    now: jiff::Timestamp,
) -> bool {
    let kept = |one: &&Rest| one.keeps.iter().any(|name| name != "unnamed");
    let stay: BTreeMap<&str, Seen> = (said.machines.iter().filter(kept))
        .filter_map(|one| linked.get_key_value(&one.machine))
        .map(|(machine, seen)| (machine.as_str(), *seen))
        .collect();
    named_by(machine, &stay, machines, now) > 0
}

/// How many of `said` are kept linked as ground.
pub(super) fn ground(said: &Rests) -> usize {
    let as_ground = |one: &&Rest| one.keeps.last().is_some_and(|last| last == "ground");
    said.machines.iter().filter(as_ground).count()
}

/// What keeps the link with the machine `seen` is of, by the names of
/// [`Rest::WEIGHS`] in their order, but a name and its place as
/// ground: `own` is its record. An agents' machine that says no room of its
/// own, or none of the runs its harness has in hand, is kept as `untold`:
/// the loop that writes its queue's record may have ended while runs go on,
/// or never run there, so no word of them is not told, never none, and a
/// name apart from `runs` tells a reader which agents' machines want a word
/// of their runs and which less work. A leaving is read from its record
/// however old, since a machine declares it once, and one from the year
/// 3000 on is a provider's word that it keeps the machine for good, which
/// nothing reads as a leaving.
pub(super) fn kept(seen: Seen, own: Option<&Machine>, now: jiff::Timestamp) -> Vec<String> {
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
                in_hand(one).is_some_and(|runs| runs.running > 0 || runs.waiting > 0)
            }),
        ),
        ("untold", heard.is_some_and(|one| in_hand(one).is_none())),
        ("leaving", own.is_some_and(|one| leaves(one).is_some())),
        ("tells", seen.tells > 0),
        ("starting", seen.starting),
        ("handed", seen.handed > 0),
        ("carries", seen.carried),
    ];
    let keeps = weighed.iter().filter(|(_, keeps)| *keeps);
    keeps.map(|(name, _)| (*name).to_owned()).collect()
}

/// How `one` ranks as ground, the least first: an agents' machine that says
/// it has room, under its limits and its processors not saturated, before
/// one that doesn't; then the more memory free; then by name.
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
/// Ground is laid first, of the machines nothing on them keeps, so that an
/// agents' machine is named only by machines whose links are kept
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
        link_looks: BTreeMap::new(),
    }
}

/// `said` with how many looks this process's link with each machine
/// it names made at what the node shares, under `places`, by what
/// each look was ([`Places::looks_linked`]): for whoever asks the
/// node's rests, since nothing of a look is logged. Counts alone,
/// read from memory: the judgement stands as it was said, and what
/// acts on it ([`super::rested`]) is handed none of them. What was
/// counted of a machine `said` doesn't name, one this process
/// links none of, is forgotten with the asking, so a node that
/// links new machines by the hour keeps counts of those it links
/// alone. A node that shares nothing says none.
pub(super) fn looked(mut said: Rests, places: Option<&Arc<Places>>) -> Rests {
    if let Some(places) = places {
        let linked = said.machines.iter().map(|one| one.machine.as_str());
        said.link_looks = places.looks_linked(linked);
    }
    said
}

/// What a node of this build weighs of no machine yet, as the line a
/// person reads says it, so that a count of links that would rest is
/// never read as a count of links safe to rest.
const UNWEIGHED: &str = "a carry asked back of it, a lend, a program parked there, its own load";

/// `rows` in a line a person reads: how many machines, how many
/// links would rest, and how many are kept as ground, for what is on
/// them or unknown of them, for no machine naming them alone, and as no
/// worker of the node's; what is weighed of none yet; and how many
/// nothing keeps but that they say none of their runs.
fn said(rows: &[Rest]) -> String {
    let kept_by = |name: &str| {
        rows.iter()
            .filter(|one| one.keeps.first().is_some_and(|first| first == name))
            .count()
    };
    let (ground, unnamed, lasting) = (kept_by("ground"), kept_by("unnamed"), kept_by("lasting"));
    let rest = rows.iter().filter(|one| one.rests).count();
    let alone = |one: &&Rest| {
        let mut kept = one.keeps.iter().filter(|name| *name != "unnamed");
        kept.next().is_some_and(|name| name == "untold") && kept.next().is_none()
    };
    let untold = rows.iter().filter(alone).count();
    format!(
        "machines this node links itself: {}; links it would let rest: {rest}; kept as \
         ground: {ground}; kept for what is there, or unknown of it: {}; unnamed by any \
         room beside: {unnamed}; no worker of its own: {lasting}; not weighed yet: \
         {UNWEIGHED}; kept by nothing but saying none of its runs: {untold}",
        rows.len(),
        rows.len() - rest - ground - unnamed - lasting,
    )
}
