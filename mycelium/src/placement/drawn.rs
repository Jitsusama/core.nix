//! Which machines a choice is drawn among: those that qualify in
//! their order, with a work disk filling as a tier of it, and the
//! best of them with those as good near it, or the tightest to fill.

use std::cmp::Reverse;

use super::disks::free_past_its_line;
use super::{
    DISK_FILLING, Judged, Kits, Weights, Work, fills, is_cordoned, kits_weighed, rank, tightest,
};
use crate::facts::Machine;

/// What a choice is drawn among.
pub(super) struct Drawn {
    /// The machines it is among, each by its place among those judged,
    /// most headroom first, or tightest first where machines are
    /// filled; none where no machine qualifies.
    pub near: Vec<usize>,
    /// Where it is among machines being filled, the headroom of the
    /// roomiest machine near the best that was passed for them.
    pub passed: Option<f64>,
    /// For each machine judged, the bytes free of its work disk where
    /// that disk ordered it after ([`after`]).
    pub after: Vec<Option<u64>>,
}

/// For each of `machines`, the bytes free of its work disk where that
/// disk orders it after every machine heard with room whose doesn't:
/// it qualifies, it is heard with room itself, its work disk is past
/// its first line, and the work minds [`DISK_FILLING`]. The line is
/// the work disk's alone: a home's disk its guard says is filling
/// lays the same key and only weighs, its guard clearing it, where
/// nothing clears a work disk but its keeper. A machine over,
/// saturated, kept lively or unheard is ordered as it was, the key a
/// weight of its headroom: a disk short of full is a softer line than
/// a machine that can't run the work, so it never sends work to one.
fn after(machines: &[Machine], judged: &[Judged]) -> Vec<Option<u64>> {
    (machines.iter().zip(judged))
        .map(|(machine, one)| {
            let minded = one.rather_not.iter().any(|taint| taint.key == DISK_FILLING);
            free_past_its_line(machine).filter(|_| minded && one.hard.is_empty() && rank(one) == 0)
        })
        .collect()
}

/// Which of `machines`, each as `judged` for `work`, the choice is
/// drawn among. Those that qualify are ordered by their rank first;
/// then those whose work disk orders them after ([`after`]) go last
/// of the machines heard with room, the most of it free first; then
/// by which preferences each meets, earliest most, then by how new
/// its kit is as the work weighs it of the `kits` heard, then those
/// not cordoned, then by the headroom it has, then by name. Of the
/// best and those as good but for headroom within the band, one is
/// drawn at random, so asks alike spread rather than herd, or the
/// tightest fit to fill where each of those is a machine to fill. A
/// machine its work disk ordered after is drawn among no others: the
/// first of them is the one with the most free, and a draw would send
/// some of a burst to a fuller disk.
pub(super) fn drawn(
    work: &Work,
    machines: &[Machine],
    judged: &[Judged],
    (kits, now): (&Kits, jiff::Timestamp),
    weights: &Weights,
) -> Drawn {
    let after = after(machines, judged);
    let filling = weights.keeps.is_some();
    let newness = kits_weighed(work, machines, judged, (kits, now), (filling, &after));
    let mut ranked: Vec<usize> = (0..judged.len())
        .filter(|&at| judged[at].hard.is_empty())
        .collect();
    ranked.sort_by(|&one, &other| {
        let newer = newness[other].cmp(&newness[one]);
        let disks = after[one].map(Reverse).cmp(&after[other].map(Reverse));
        let (one, other) = (&judged[one], &judged[other]);
        rank(one)
            .cmp(&rank(other))
            .then(disks)
            .then_with(|| other.preferred.cmp(&one.preferred))
            .then(newer)
            .then_with(|| is_cordoned(&one.rather_not).cmp(&is_cordoned(&other.rather_not)))
            .then_with(|| other.headroom.total_cmp(&one.headroom))
            .then_with(|| one.name.cmp(&other.name))
    });
    let (near, passed) = match ranked.first() {
        None => Default::default(),
        Some(&first) if after[first].is_some() => (vec![first], None),
        Some(&first) => {
            let best = &judged[first];
            // Those as good as the best but for headroom, most first.
            let alike: Vec<usize> = ranked
                .iter()
                .copied()
                .take_while(|&at| {
                    let one = &judged[at];
                    rank(one) == rank(best)
                        && after[at].is_none()
                        && one.preferred == best.preferred
                        && newness[at] == newness[first]
                        && is_cordoned(&one.rather_not) == is_cordoned(&best.rather_not)
                })
                .collect();
            let least = best.headroom - weights.near_best;
            let near: Vec<usize> = alike
                .iter()
                .copied()
                .take_while(|&at| judged[at].headroom >= least)
                .collect();
            // Only where every machine near the best is one to fill, so
            // one of the person's own keeps the share of the draw it had.
            let packed = weights
                .keeps
                .filter(|_| near.iter().all(|&at| fills(&machines[at])))
                .map(|keeps| tightest(&alike, machines, judged, keeps, weights))
                .filter(|fits| !fits.is_empty());
            // Those near the best are most first, so the first left out.
            let passed = packed.as_ref().and_then(|fits| {
                let left_out = near.iter().find(|at| !fits.contains(at))?;
                Some(judged[*left_out].headroom)
            });
            (packed.unwrap_or(near), passed)
        }
    };
    Drawn {
        near,
        passed,
        after,
    }
}
