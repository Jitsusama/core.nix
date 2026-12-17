//! Which machines work fills, and the tightest of them fit to fill.

use super::{Judged, Weights, share};
use crate::balance::ROOM_PROCESSOR;
use crate::facts::{HeldFor, Machine};

impl Judged {
    /// Whether it may be the tightest machine taken: with space of
    /// every kind, minding nothing, and spending less of its
    /// processors than the share from which the balance says a
    /// machine takes no more ([`ROOM_PROCESSOR`]), so the fill and
    /// the balance go by one share. Its headroom is one sum, which
    /// idle processors alone lift past what a machine is to keep, and
    /// which each taint lowers as work would, so neither may make a
    /// machine the one to fill.
    pub(super) fn packs(&self) -> bool {
        let (processors, _) = self.spare;
        self.has_space() && processors > 1.0 - ROOM_PROCESSOR && self.rather_not.is_empty()
    }
}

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
/// ([`Judged::packs`]) that keep `keeps` or more: the one that keeps the
/// least and those within the band of `weights` above it, least first,
/// then by name. What a machine keeps is its headroom with its disk
/// counted as empty: a disk filling or nearly full is a taint of its own,
/// which no machine fit to fill carries, and weighed here as well it
/// leaves a machine nearly idle nothing to be filled into. A machine that
/// costs money is paid for by being up, so work fills the one with the
/// least space that still keeps enough, and another is left to empty and
/// be let go; none where no such machine keeps that much.
pub(super) fn tightest(
    alike: &[usize],
    machines: &[Machine],
    judged: &[Judged],
    keeps: f64,
    weights: &Weights,
) -> Vec<usize> {
    let kept = |at: usize| {
        let used = 1.0 - share(machines[at].disk_free, machines[at].disk);
        judged[at].headroom + weights.disk * used
    };
    let mut fits: Vec<usize> = alike
        .iter()
        .copied()
        .filter(|&at| fills(&machines[at]) && judged[at].packs() && kept(at) >= keeps)
        .collect();
    fits.sort_by(|&one, &other| {
        kept(one)
            .total_cmp(&kept(other))
            .then_with(|| judged[one].name.cmp(&judged[other].name))
    });
    let most = fits.first().map_or(keeps, |&at| kept(at)) + weights.near_best;
    fits.retain(|&at| kept(at) <= most);
    fits
}
