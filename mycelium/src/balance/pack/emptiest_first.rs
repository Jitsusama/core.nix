//! Which of the machines weighed could go, the emptiest first, and
//! how many of them together: what a reading says beside a verdict
//! of one fewer. So a reader that may not take the first takes the
//! next with the verdict still deciding, and one that empties
//! several abreast knows how many the rest would carry.

use super::{Weighed, may_fill, within};

/// Those of `weighed` that may be drained, as none named in `kept`
/// may, the one that would go first leading: the one holding the
/// fewest sessions, then with the fewest cores taken, then first by
/// name. None where fewer than two are weighed.
pub(super) fn ranked<'a, 'b>(weighed: &'b [Weighed<'a>], kept: &[String]) -> Vec<&'b Weighed<'a>> {
    if weighed.len() < 2 {
        return Vec::new();
    }
    let drained = |one: &&Weighed| !kept.contains(&one.machine.name);
    let mut ranked: Vec<&Weighed> = weighed.iter().filter(drained).collect();
    ranked.sort_by(|one, other| {
        one.sessions
            .cmp(&other.sessions)
            .then(one.taken.total_cmp(&other.taken))
            .then_with(|| one.machine.name.cmp(&other.machine.name))
    });
    ranked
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

/// Whether the rest of `weighed` would carry the work of them all
/// with each of `gone` gone: two or more are left, the cores taken
/// and the `held`, those of runs machines hold unplaced, fit in
/// what the rest may fill ([`fills`]), the memory in use
/// fits in the share of the rest's that a machine may use, and one
/// of the rest has space by the reading's own lines. Where one of
/// `gone` takes sessions, that one with space takes them too, and
/// the memory in use on those that take sessions fits in that
/// share of the ones left: a session lands only where one may.
pub(super) fn carried(weighed: &[Weighed], gone: &[&Weighed], silent: u32, held: f64) -> bool {
    let stays = |one: &&Weighed| !gone.iter().any(|gone| std::ptr::eq(*gone, *one));
    let rest = || weighed.iter().filter(stays);
    let sessions_go = gone.iter().any(|gone| gone.takes_sessions);
    let lands = |one: &&Weighed| one.takes_sessions || !sessions_go;
    let sum = |those: &mut dyn Iterator<Item = &Weighed>, of: fn(&Weighed) -> u64| {
        those.fold(0_u64, |sum, one| sum.saturating_add(of(one)))
    };
    let taken = weighed.iter().map(|one| one.taken).sum::<f64>() + held;
    let used = |one: &Weighed| one.used;
    let memory = |one: &Weighed| one.memory;
    rest().count() >= 2
        && taken <= fills(rest().map(|one| one.cores), silent)
        && within(sum(&mut weighed.iter(), used), sum(&mut rest(), memory))
        && rest().filter(lands).any(|one| one.space)
        && within(
            sum(&mut weighed.iter().filter(lands), used),
            sum(&mut rest().filter(lands), memory),
        )
}

/// What a reading whose verdict is one fewer says beside it: the
/// names of those of `ranked` whose going alone the rest of
/// `weighed` would carry, in their order, and how many from the
/// front of those could go together, with the `held` cores of runs
/// unplaced to carry too. Each count is weighed with all
/// before it gone and ends at the first the rest wouldn't carry, so
/// the number is of the front of the list and of no other pick from
/// it.
pub(super) fn said(
    weighed: &[Weighed],
    ranked: &[&Weighed],
    silent: u32,
    held: f64,
) -> (Vec<String>, Option<usize>) {
    let alone = |one: &&Weighed| carried(weighed, &[*one], silent, held);
    let alone: Vec<&Weighed> = ranked.iter().copied().filter(alone).collect();
    let together = |many: &usize| carried(weighed, &alone[..*many], silent, held);
    let fewer = (1..=alone.len()).take_while(together).count();
    let names = alone.iter().map(|one| one.machine.name.clone());
    (names.collect(), (fewer > 0).then_some(fewer))
}
