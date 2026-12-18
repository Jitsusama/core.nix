//! A machine held to its maker's word: what it reaches and refuses
//! as its maker marked it, whatever it says of itself, and what an
//! hour of it costs and what it is called as its maker says them.

use std::collections::{BTreeMap, BTreeSet};

use super::WORLD;
use crate::declared::{Declared, Effect, Taint};
use crate::facts;
use crate::made::{Made, Marks, Via};
use crate::offer::Costs;

/// Holds `machine` to its maker's word: it reaches [`WORLD`] only where
/// `marks` say so, whatever it says of itself, and carries the taints of
/// `marks` beside its own, since a taint only narrows what lands there.
/// Where its make is `doubted`, its marks unknown, it carries the world
/// taint, so nothing that doesn't name world lands on what may be a world
/// node. Once it carries the world taint, `world_tainted` keeps it, so it
/// carries it till it is let go, whatever it says since. That set lives
/// only in memory, so a restart forgets it: the taint of a machine marked
/// to reach world comes back from its marks, and one whose make was in
/// doubt carries it again while the doubt stands, so what is forgotten
/// is only a taint no mark or doubt gives.
pub fn marked(
    machine: &mut facts::Machine,
    marks: Option<&Marks>,
    doubted: bool,
    world_tainted: &mut BTreeSet<String>,
) {
    let marks = marks.filter(|_| !doubted);
    let adds_nothing = marks.is_none_or(|marks| marks.reach.is_empty() && marks.taints.is_empty())
        && !doubted
        && !world_tainted.contains(&machine.name);
    let declared = match &mut machine.declared {
        Some(declared) => declared,
        None if adds_nothing => return,
        None => machine.declared.insert(said_nothing()),
    };
    declared.reach.retain(|one| one != WORLD);
    declared.probes.remove(WORLD);
    if let Some(marks) = marks {
        for network in &marks.reach {
            if !declared.reach.contains(network) {
                declared.reach.push(network.clone());
            }
        }
        for taint in &marks.taints {
            if !declared.taints.contains(taint) {
                declared.taints.push(taint.clone());
            }
        }
    }
    // A machine its maker marks as reaching world carries the world taint
    // whatever its marks name, so only world work lands on it, and so
    // that taint comes back from its marks after a restart, which forgets
    // `world_tainted`.
    let reaches_world = marks.is_some_and(|marks| marks.reach.iter().any(|one| one == WORLD));
    if reaches_world && !declared.taints.iter().any(|taint| taint.key == WORLD) {
        declared.taints.push(Taint {
            key: WORLD.to_owned(),
            effect: Effect::Never,
            why: "its maker marked it as reaching world".to_owned(),
        });
    }
    if doubted {
        declared.taints.push(Taint {
            key: WORLD.to_owned(),
            effect: Effect::Never,
            why: "its make's line can't be read, so it may be a world machine".to_owned(),
        });
    }
    if declared.taints.iter().any(|taint| taint.key == WORLD) {
        world_tainted.insert(machine.name.clone());
    } else if world_tainted.contains(&machine.name) {
        declared.taints.push(Taint {
            key: WORLD.to_owned(),
            effect: Effect::Never,
            why: "it carried the world taint, which stays till it is let go".to_owned(),
        });
    }
}

/// A machine's word saying nothing of itself, to carry its maker's marks.
pub(super) fn said_nothing() -> Declared {
    Declared {
        reach: Vec::new(),
        probes: BTreeMap::new(),
        outlives: Vec::new(),
        costs_money: false,
        costs: None,
        called: None,
        taints: Vec::new(),
        cores: None,
        sessions_at_most: None,
        lends_with_sessions: crate::declared::Lends::default(),
        agents: BTreeMap::new(),
        leaves_at: None,
        within: None,
        hosts: Vec::new(),
        fence: None,
        pi_fences_itself: false,
        takes_carries: false,
        starts_carried: crate::declared::StartsCarried::No,
        arrives_fenced: crate::declared::ArrivesFenced::No,
        kept: crate::declared::Kept::No,
        basin: None,
        kept_lively: None,
        needs_in: Vec::new(),
        prefers_in: Vec::new(),
        trees: None,
        carry_takes: None,
        takes_bulk: crate::declared::TakesBulk::Unsaid,
        lands_parked: crate::declared::LandsParked::Unsaid,
        proves_surfaces: None,
        proves_keys: None,
        leaves_by: None,
    }
}

/// What a machine's maker says of it for a person to read: what an
/// hour of it costs, as its offer said or its `--via-marks` do, and
/// what it is called, where its make said.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Shown {
    costs: Option<Costs>,
    called: Option<String>,
}

impl Shown {
    /// What `made`'s make keeps of it.
    pub(super) fn of(made: &Made) -> Self {
        Self {
            costs: Some(made.costs.clone()),
            called: made.called.clone(),
        }
    }

    /// What `via`, a machine's `--via-marks`, says of it.
    pub(super) fn of_via(via: &Via) -> Self {
        Self {
            costs: via.costs.clone(),
            called: None,
        }
    }
}

/// Has `machine` say what an hour of it costs and what it is called
/// as its `maker` does, each over the machine's own word where the
/// maker says it, and the machine's own left where the maker says
/// none. Where its make is `doubted` it says neither, since whose
/// word would show isn't known. A machine that declares nothing as
/// this is asked is left so: what it declares stays unknown, never
/// made up to carry a cost. One [`marked`] has already made declare,
/// by a reach or a taint of its marks, carries its maker's word of
/// both.
pub(super) fn shown(machine: &mut facts::Machine, maker: Option<&Shown>, doubted: bool) {
    let Some(declared) = &mut machine.declared else {
        return;
    };
    if doubted {
        declared.costs = None;
        declared.called = None;
        return;
    }
    let Some(maker) = maker else {
        return;
    };
    if let Some(costs) = &maker.costs {
        declared.costs = Some(costs.clone());
    }
    if let Some(called) = &maker.called {
        declared.called = Some(called.clone());
    }
}
