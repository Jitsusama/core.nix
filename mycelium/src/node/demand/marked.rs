//! A machine held to its maker's word: what it reaches and refuses
//! as its maker marked it, whatever it says of itself.

use std::collections::{BTreeMap, BTreeSet};

use super::WORLD;
use crate::declared::{Declared, Effect, Taint};
use crate::facts;
use crate::made::Marks;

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
        taints: Vec::new(),
        cores: None,
        sessions_at_most: None,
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
    }
}
