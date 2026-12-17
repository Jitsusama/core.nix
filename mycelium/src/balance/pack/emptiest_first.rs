//! Which of the machines weighed could go, the emptiest first, and
//! how many of them together: what a reading says beside a verdict
//! of one fewer. So a reader that may not take the first takes the
//! next with the verdict still deciding, and one that empties
//! several abreast knows how many the rest would carry. And what a
//! reading says of the emptiest itself ([`Emptiest`]).
//!
//! A reader that acts, and may let only some machines go, reads
//! past the rest ([`read_past`]): a machine it passes is weighed as
//! any other and never the one to go, so the verdict is of the
//! first machine that reader may take, and a machine it may not
//! take holds back no other. The reading tells that reader which
//! it passed to name the emptiest ([`super::Pack::passed`]),
//! whatever its verdict: where the first it may take can't go, the
//! reader still knows a machine stood before it.

use serde::{Deserialize, Serialize};

use super::super::Reading;
use super::{Weighed, may_fill};
use crate::balance::ROOM_MEMORY;
use crate::facts::Machine;
use crate::record::Session;

/// The cores work on `machine` may use, as placement counts them: those
/// it declares, else those it shows.
pub(super) fn cores_of(machine: &Machine) -> Option<u32> {
    let declared = machine.declared.as_ref().and_then(|said| said.cores);
    declared.or(machine.cpu.cores)
}

/// Reads the realm's balance as [`super::super::read`] does, for a
/// reader that may let none of `passed` go: its pack is judged
/// with each of them weighed and none of them the one to go, and
/// says which it passed to name the emptiest. Passing none is the
/// plain reading. Where every machine that could go is passed it
/// names none and says they stay as they are, as a pack whose
/// every machine is kept does.
#[must_use]
pub fn read_past(
    machines: &[Machine],
    sessions: &[Session],
    now: jiff::Timestamp,
    passed: &[String],
) -> Reading {
    let mut reading = super::super::read(machines, sessions, now);
    if !passed.is_empty() {
        let pack = super::read(machines, sessions, &reading.machines, now, passed);
        reading.pack = pack.map(Box::new);
    }
    reading
}

/// Whether `machine` is kept: never software's to drain or stop, by
/// what it declares ([`crate::declared::Declared::kept`]). This is the
/// one place that reads it: a kept machine is weighed as any other
/// that doesn't refuse, named as kept whether it does or not, and
/// never the one to go. Its own word alone keeps it: a machine that
/// runs within it isn't weighed, and that one's word, which lapses
/// with its node and which any machine could say of another, keeps
/// no other.
#[must_use]
pub fn kept(machine: &Machine) -> bool {
    let declared = machine.declared.as_ref();
    declared.is_some_and(|said| said.kept == crate::declared::Kept::Yes)
}

/// Those of `weighed` that may be drained, as none named in `kept`
/// may, the one that would go first leading: the one holding the
/// fewest sessions, then with the fewest cores taken, then first by
/// name. None where fewer than two are weighed. None a reader
/// `passed` is among them, and with them are named those it passed
/// that stood before the first of the rest, in that order: the
/// machines passed to name that one, and none where none is left.
pub(super) fn ranked<'a, 'b>(
    weighed: &'b [Weighed<'a>],
    kept: &[String],
    passed: &[String],
) -> (Vec<&'b Weighed<'a>>, Vec<String>) {
    if weighed.len() < 2 {
        return (Vec::new(), Vec::new());
    }
    let drained = |one: &&Weighed| !kept.contains(&one.machine.name);
    let mut ranked: Vec<&Weighed> = weighed.iter().filter(drained).collect();
    ranked.sort_by(|one, other| {
        one.sessions
            .cmp(&other.sessions)
            .then(one.taken.total_cmp(&other.taken))
            .then_with(|| one.machine.name.cmp(&other.machine.name))
    });
    let is_passed = |one: &&Weighed| passed.contains(&one.machine.name);
    let before = ranked.iter().take_while(|one| is_passed(one));
    let before: Vec<String> = before.map(|one| one.machine.name.clone()).collect();
    ranked.retain(|one| !is_passed(one));
    let before = if ranked.is_empty() {
        Vec::new()
    } else {
        before
    };
    (ranked, before)
}

/// The cores of the two largest of `cores`, each a machine's: what
/// is set aside, two machines' worth. None of none.
pub(super) fn two_largest(cores: &[u32]) -> Option<u32> {
    let mut each = cores.to_vec();
    each.sort_unstable_by(|one, other| other.cmp(one));
    let two = each.iter().take(2);
    (!each.is_empty()).then(|| two.fold(0_u32, |sum, one| sum.saturating_add(*one)))
}

/// How many cores work may take of `cores`, each a machine's, with
/// those of the largest that doesn't say its figures, the `silent`:
/// the share a machine may spend of its own ([`may_fill`]), of what
/// is left of `cores` once the two largest of them all are set
/// aside, so two machines' worth stays free whatever is filled.
pub(super) fn fills(cores: impl Iterator<Item = u32>, silent: u32) -> f64 {
    let mut each: Vec<u32> = cores.collect();
    let all = each.iter().fold(0_u32, |sum, one| sum.saturating_add(*one));
    each.push(silent);
    may_fill(all.saturating_sub(two_largest(&each).unwrap_or(0)))
}

/// Whether `used` bytes fit in the share of `memory` a machine with
/// room may use, each weighed in mebibytes, which a double holds whole.
fn within(used: u64, memory: u64) -> bool {
    let mebibytes = |bytes: u64| f64::from(u32::try_from(bytes >> 20).unwrap_or(u32::MAX));
    mebibytes(used) <= ROOM_MEMORY * mebibytes(memory)
}

/// Whether the rest of `weighed` would carry the work of them all
/// with each of `gone` gone, and that of each of `going` beside it,
/// a machine being emptied and not among those weighed
/// ([`super::laden`]): two or more are left, the cores taken
/// and the `held`, those of runs machines hold unplaced, fit in
/// what the rest may fill ([`fills`]), the memory in use
/// fits in the share of the rest's that a machine may use, and one
/// of the rest has space by the reading's own lines. Where one of
/// `gone` or `going` takes sessions, that one with space takes them
/// too, and the memory in use on those that take sessions fits in
/// that share of the ones left: a session lands only where one may.
pub(super) fn carried(
    weighed: &[Weighed],
    gone: &[&Weighed],
    going: &[Weighed],
    silent: u32,
    held: f64,
) -> bool {
    let stays = |one: &&Weighed| !gone.iter().any(|gone| std::ptr::eq(*gone, *one));
    let rest = || weighed.iter().filter(stays);
    let leaves = || gone.iter().copied().chain(going);
    let sessions_go = leaves().any(|one| one.takes_sessions);
    let lands = |one: &&Weighed| one.takes_sessions || !sessions_go;
    let sum = |those: &mut dyn Iterator<Item = &Weighed>, of: fn(&Weighed) -> u64| {
        those.fold(0_u64, |sum, one| sum.saturating_add(of(one)))
    };
    let all = || weighed.iter().chain(going);
    let taken = all().map(|one| one.taken).sum::<f64>() + held;
    let used = |one: &Weighed| one.used;
    let memory = |one: &Weighed| one.memory;
    rest().count() >= 2
        && taken <= fills(rest().map(|one| one.cores), silent)
        && within(sum(&mut all(), used), sum(&mut rest(), memory))
        && rest().filter(lands).any(|one| one.space)
        && within(
            sum(&mut all().filter(lands), used),
            sum(&mut rest().filter(lands), memory),
        )
}

/// What a reading whose verdict is one fewer says beside it: the
/// names of those of `ranked` whose going alone the rest of
/// `weighed` would carry, in their order, and how many from the
/// front of those could go together, with the `held` cores of runs
/// unplaced and the work of each of `going` to carry too. Each
/// count is weighed with all
/// before it gone and ends at the first the rest wouldn't carry, so
/// the number is of the front of the list and of no other pick from
/// it.
pub(super) fn said(
    weighed: &[Weighed],
    ranked: &[&Weighed],
    going: &[Weighed],
    silent: u32,
    held: f64,
) -> (Vec<String>, Option<usize>) {
    let alone = |one: &&Weighed| carried(weighed, &[*one], going, silent, held);
    let alone: Vec<&Weighed> = ranked.iter().copied().filter(alone).collect();
    let together = |many: &usize| carried(weighed, &alone[..*many], going, silent, held);
    let fewer = (1..=alone.len()).take_while(together).count();
    let names = alone.iter().map(|one| one.machine.name.clone());
    (names.collect(), (fewer > 0).then_some(fewer))
}

/// The machine that would be drained first.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Emptiest {
    /// The machine.
    pub machine: String,
    /// The sessions it holds, which would move.
    pub sessions: usize,
    /// The cores work may use on it.
    pub cores: u32,
    /// How many of those are taken, in whole cores.
    pub cores_taken: f64,
    /// The heavy runs its node says it has in hand, running and
    /// waiting summed. A machine is weighed only where its node,
    /// heard lately, says that count, so a reading always says it,
    /// and none where a line was kept by a build from before it:
    /// which is no word that it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_hand: Option<u32>,
}

impl Emptiest {
    /// What a reading says of `one`, the emptiest of those weighed.
    pub(super) fn of(one: &Weighed) -> Self {
        Self {
            machine: one.machine.name.clone(),
            sessions: one.sessions,
            cores: one.cores,
            cores_taken: one.taken,
            in_hand: one.in_hand,
        }
    }
}
