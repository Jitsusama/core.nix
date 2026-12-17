//! The cores taken on a machine and whether a run's fit there, by what
//! the machine measures where it costs money and by what its runs said
//! elsewhere.

use super::{ROOM_HEARD_WITHIN, cores_of, heard};
use crate::declared::Declared;
use crate::facts::Machine;
use crate::room::Room;

/// How many cores a run in hand takes at the least, where what a
/// machine measures says fewer: a run that sleeps is still in hand, and
/// a machine read as holding nothing is one to stop. The watch reads
/// work in hand from this very count, so the two can't part.
pub(crate) const HELD: f64 = 1.0;

/// How much longer than a start a run placed on a machine counted by
/// its load stays counted there ([`shows_after`]): with
/// [`super::A_START_SHOWS_AFTER`], the 180 s for which such a machine's
/// door counts a run at what it asked.
const USE_SHOWS_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_secs(150);

/// Whether `machine` has `asked` of its cores free as of `now`, or
/// unknown where what is taken of them is ([`cores_taken`]). That is
/// the rule by which a machine's own queue turns a run away, with the
/// cores busy where the queue reads its load, each counted whole, so a
/// run sent by this is seldom turned away there, and the queue's word
/// is still the last.
///
/// A machine counted by its load ([`by_load`]) has none free for a run
/// once the cores busy reach its line ([`line`]), however many the run
/// asks, as its door has none. It has none either for a run of more
/// than one core while a run waits there: a run waiting is the door's
/// own word that it lets none in now, for whatever it reads that this
/// doesn't, and the next sent would only wait behind it. What its room
/// says it would start (`takes`) is no such word: a door that lets in
/// by load writes there the cores its runs haven't asked, which says
/// nothing of its load. A run of one core is let in past the others'
/// line and past a run waiting, as that door lets it, so it is held to
/// its own line; that it asks one core is its asker's word, here as at
/// the door.
///
/// Taken besides are `placed`, the cores of the runs placed there that
/// its room doesn't yet show ([`super::Starts::ran`]): none where a
/// need is judged, which a machine's own word alone refuses, and those
/// counted where a machine is ranked ([`super::judge`]). Its room may
/// already show a run still counted, which is then counted twice, so
/// the count only ever sends a run elsewhere first and never keeps one
/// from a machine. Ranked, `placed` has those kept for sessions
/// ([`super::lends::counted`]).
pub(super) fn cores_free(
    machine: &Machine,
    asked: u32,
    placed: u32,
    now: jiff::Timestamp,
) -> Option<bool> {
    let (cores, taken) = cores_taken(machine, now)?;
    let fits = taken + f64::from(placed) + f64::from(asked) <= f64::from(cores);
    let waits = |room: &Room| room.in_hand.is_some_and(|in_hand| in_hand.waiting > 0);
    let waited = asked > 1 && machine.room.as_ref().is_some_and(waits);
    let full = by_load(machine, now).is_some_and(|busy| waited || busy >= line(cores, asked));
    Some(fits && !full)
}

/// Whether `machine` fills by the load it measures: one that costs
/// money, whose door lets a run in by its load and not by what the
/// runs in hand asked. A run asks three to six times the cores it
/// uses, so a count of what was asked reads such a machine full at a
/// fifth of its cores busy, and rents another. A machine that costs
/// nothing keeps a queue that counts what its runs said, and is
/// counted as that queue counts.
///
/// Every machine that costs money, and not only those held for agents
/// that work fills ([`super::fill::fills`]): the door comes with the
/// image a provider's machine is made from, whoever it is booked for.
/// One whose door still counts what was asked turns away some of what
/// this sends it, which costs that run a try and no more.
fn fills_by_load(machine: &Machine) -> bool {
    let paid = |said: &Declared| said.costs_money;
    machine.declared.as_ref().is_some_and(paid)
}

/// The cores busy on `machine` as of `now` where it is counted by
/// them: one that fills by its load ([`fills_by_load`]), says its cores
/// busy ([`busy_cores`]), none of them included, and whose room isn't
/// lent whole. A queue that lends its room turns every other run away
/// and says every core as held, whatever the one run there uses, so
/// such a machine is counted by what its runs said, as any other is.
fn by_load(machine: &Machine, now: jiff::Timestamp) -> Option<f64> {
    let lent = machine
        .room
        .as_ref()
        .is_some_and(|room| room.lent.is_some());
    busy_cores(machine, now).filter(|_| fills_by_load(machine) && !lent)
}

/// How long after a run is placed on `name`, of `machines`, its
/// machine's room must be said to show it as of `now`, for forgetting
/// it once it does ([`super::Starts::loads`]):
/// [`super::A_START_SHOWS_AFTER`], and [`USE_SHOWS_AFTER`] longer on a
/// machine counted by its load ([`by_load`]). A room shows what a run
/// asked as soon as it is said, and such a machine is counted by what
/// its runs use, which is nothing while a run evaluates and fetches: a
/// burst would rank it empty, and every run of it go to the one door.
///
/// Only where it is counted so now, and not every machine that costs
/// money: one lent whole, given a share of its host or measuring
/// nothing is counted by what its runs said, which its room shows as
/// soon as any other's, and a run kept longer would be counted twice
/// there for as long (council 000009 of #12755, F30). And a length,
/// where it was a later moment of placing: the five minutes a start
/// counts for at most are from its placing, however late it shows
/// (F32).
pub(super) fn shows_after(
    machines: &[Machine],
    name: &str,
    now: jiff::Timestamp,
) -> jiff::SignedDuration {
    let counted = |one: &&Machine| one.name == name && by_load(one, now).is_some();
    let longer = machines.iter().find(counted).map(|_| USE_SHOWS_AFTER);
    super::A_START_SHOWS_AFTER + longer.unwrap_or(jiff::SignedDuration::ZERO)
}

/// How many busy cores of `cores` turn away a run that asks `asked`:
/// half of them, and five sixths for a run of one core, each rounded
/// down as the door of a machine that costs money rounds them, and one
/// at the least, so a machine of one core takes a run while idle. Half,
/// since the cores such a machine says are threads, two to a core: past
/// half of them no run has a core to itself, and a session's command
/// there takes twice as long. A run of one core costs its neighbours
/// less than it would wait elsewhere, so its line is further.
fn line(cores: u32, asked: u32) -> f64 {
    let cores = u64::from(cores);
    let at = if asked == 1 { cores * 5 / 6 } else { cores / 2 };
    // No more than a count of cores, which a double holds whole.
    f64::from(u32::try_from(at.max(1)).unwrap_or(u32::MAX))
}

/// The cores work on `machine` may use and how many of them are taken
/// as of `now`, or unknown: where it says neither the cores work there
/// may use nor those it has, where its room, said within
/// [`ROOM_HEARD_WITHIN`], says no heavy runs in hand, or where some of
/// those runs said no cores and nothing covers them. One count, for
/// placing a run that names its cores and for weighing whether the
/// machines that cost money pack ([`crate::balance`]), so the two agree
/// on which machines may take a run; which of them a run is sent to
/// first also minds the runs just placed ([`cores_free`]).
///
/// Its cores are those it declares work may use, as
/// [`super::headroom`] counts them, else those it shows ([`cores_of`]).
///
/// On a machine counted by its load ([`by_load`]), taken are the
/// cores busy and those its runs waiting said: what its runs running
/// said counts for nothing, since the cores busy are what they use,
/// and its sessions' work is in the same measure. A run in hand still
/// takes [`HELD`] at the least. A run just started is busy on nothing
/// yet and so is counted as nothing more here until it is: the node
/// that placed it counts what it asked meanwhile ([`shows_after`]). A
/// node that didn't place it, or that was started again since, has no
/// such count and reads those cores free until they are busy; what it
/// then sends meets the machine's door, which counts each run it let
/// in at what it asked for as long, and has the last word.
///
/// On any other, taken are the greater of the cores its runs in hand
/// said, running and waiting, and the cores busy now, never their sum:
/// a run in hand isn't counted twice, while work nobody said still
/// counts. A run running that said no cores is covered by the cores
/// busy, which may all be its own, so there the two are summed, and it
/// is unknown where the cores busy are unsaid.
///
/// A run waiting uses nothing yet, so one that said none, or whose
/// cores its harness doesn't say, is covered by nothing on either.
pub(crate) fn cores_taken(machine: &Machine, now: jiff::Timestamp) -> Option<(u32, f64)> {
    let cores = cores_of(machine)?;
    let in_hand = machine
        .room
        .as_ref()?
        .in_hand
        .filter(|_| heard(machine, now))?;
    let waiting = match in_hand.waiting_cores {
        Some(waiting) if waiting.unsaid == 0 => f64::from(waiting.said),
        None if in_hand.waiting == 0 => 0.0,
        _ => return None,
    };
    let busy = busy_cores(machine, now);
    let said = f64::from(in_hand.cores.said) + waiting;
    let taken = match by_load(machine, now) {
        Some(busy) => {
            let held = in_hand.running > 0 || in_hand.waiting > 0;
            (busy + waiting).max(if held { HELD } else { 0.0 })
        }
        None if in_hand.cores.unsaid > 0 => said + busy?,
        None => said.max(busy.unwrap_or(0.0)),
    };
    Some((cores, taken))
}

/// How many of `machine`'s cores are busy as of `now`, counted whole as
/// a queue counts its load, so part of a busy core takes none: the share
/// busy of those it shows, one below none read as none busy, since a
/// share is a peer's word and less than none would give back cores its
/// runs said. The share is of the stretch since the machine measured
/// last, five seconds at the least ([`crate::busy::WINDOW`]), so it is
/// what its cores do now and no mean of minutes, as its door's load
/// is. None where it says no share, or one that is
/// no number, where it shows no cores, or where the share was measured
/// longer from now than a room is heard within ([`ROOM_HEARD_WITHIN`]),
/// either way, or at no time it says. None too of a machine that
/// declares its cores: it is given a share of its host, its busy share
/// is of the processors that host lists ([`crate::busy`]), and it says
/// only the cores it is given, so the share is of a count nobody says.
fn busy_cores(machine: &Machine, now: jiff::Timestamp) -> Option<f64> {
    let declares = |said: &Declared| said.cores.is_some();
    if machine.declared.as_ref().is_some_and(declares) {
        return None;
    }
    let measured = machine.measured_at.parse::<jiff::Timestamp>().ok()?;
    if now.duration_since(measured).abs() > ROOM_HEARD_WITHIN {
        return None;
    }
    let busy = machine.cpu.busy.filter(|busy| busy.is_finite())?;
    Some((busy * f64::from(machine.cpu.cores?)).floor().max(0.0))
}
