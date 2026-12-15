//! Which machines work fills, and the tightest of them fit to fill.

use super::Judged;
use crate::facts::{HeldFor, Machine};

/// Whether `machine` is one to fill: a machine held for agents to share
/// that declares it costs money while it is up. The person's own
/// machine in the cloud costs money too, and is never emptied and let
/// go, so filling it would only slow the person.
pub(super) fn fills(machine: &Machine) -> bool {
    machine.held_for == HeldFor::Agents
        && machine
            .declared
            .as_ref()
            .is_some_and(|declared| declared.costs_money)
}

/// Of `alike`, the machines to fill ([`fills`]) with space of every kind
/// ([`Judged::packs`]) with `keeps` of headroom or more: the tightest and
/// those within `band` above it, tightest first, then by name. A machine
/// that costs money is paid for by being up, so work fills the one with
/// the least space that still keeps enough, and another is left to empty
/// and be let go; none where no such machine keeps that much.
pub(super) fn tightest(
    alike: &[usize],
    machines: &[Machine],
    judged: &[Judged],
    keeps: f64,
    band: f64,
) -> Vec<usize> {
    let mut fits: Vec<usize> = alike
        .iter()
        .copied()
        .filter(|&at| {
            let one = &judged[at];
            fills(&machines[at]) && one.packs() && one.headroom >= keeps
        })
        .collect();
    fits.sort_by(|&one, &other| {
        let (one, other) = (&judged[one], &judged[other]);
        one.headroom
            .total_cmp(&other.headroom)
            .then_with(|| one.name.cmp(&other.name))
    });
    let most = fits.first().map_or(keeps, |&at| judged[at].headroom) + band;
    fits.retain(|&at| judged[at].headroom <= most);
    fits
}
