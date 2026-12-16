//! Which of the machines weighed could go, the emptiest first, and
//! how many of them together: what a reading says beside a verdict
//! of one fewer. So a reader that may not take the first takes the
//! next with the verdict still deciding, and one that empties
//! several abreast knows how many the rest would carry.

use super::{Weighed, within};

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

/// Whether the rest of `weighed` would carry the work of them all
/// with each of `gone` gone: one of the rest has space by the
/// reading's own lines, the cores taken and those kept free, the
/// cores of the largest of the rest or of the `silent`, fit in the
/// rest's cores, and the memory in use fits in the share of theirs
/// that a machine may use.
pub(super) fn carried(weighed: &[Weighed], gone: &[&Weighed], silent: u32) -> bool {
    let stays = |one: &&Weighed| !gone.iter().any(|gone| std::ptr::eq(*gone, *one));
    let rest = || weighed.iter().filter(stays);
    let cores = rest().fold(0_u32, |sum, one| sum.saturating_add(one.cores));
    let memory = rest().fold(0_u64, |sum, one| sum.saturating_add(one.memory));
    let taken: f64 = weighed.iter().map(|one| one.taken).sum();
    let used = weighed
        .iter()
        .fold(0_u64, |sum, one| sum.saturating_add(one.used));
    let kept_free = rest().map(|one| one.cores).max().unwrap_or(0).max(silent);
    rest().any(|one| one.space)
        && taken + f64::from(kept_free) <= f64::from(cores)
        && within(used, memory)
}

/// What a reading whose verdict is one fewer says beside it: the
/// names of those of `ranked` whose going alone the rest of
/// `weighed` would carry, in their order, and how many from the
/// front of those could go together. Each count is weighed with all
/// before it gone and ends at the first the rest wouldn't carry, so
/// the number is of the front of the list and of no other pick from
/// it.
pub(super) fn said(
    weighed: &[Weighed],
    ranked: &[&Weighed],
    silent: u32,
) -> (Vec<String>, Option<usize>) {
    let alone = |one: &&Weighed| carried(weighed, &[*one], silent);
    let alone: Vec<&Weighed> = ranked.iter().copied().filter(alone).collect();
    let together = |many: &usize| carried(weighed, &alone[..*many], silent);
    let fewer = (1..=alone.len()).take_while(together).count();
    let names = alone.iter().map(|one| one.machine.name.clone());
    (names.collect(), (fewer > 0).then_some(fewer))
}
