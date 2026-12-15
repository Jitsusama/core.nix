//! The doubles of the cells the networks hold: where more than one
//! living session works on one quest, each of their cells names the
//! others, flagged and never refused. A node judges by the sessions it
//! holds, so home, which holds every session of the realm, says every
//! double in it, and a worker that hears no worker beside it says fewer.

use std::collections::HashMap;

use serde::Serialize;

use super::{Cell, Is};
use crate::swarm::Standing;

/// The other living sessions working on a cell's quest, by id, the
/// least first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Doubles(Vec<String>);

/// Tells each of `cells` that is a living session of a quest more than
/// one works on its doubles, and leaves every other as it was.
pub(super) fn flag(cells: &mut [Cell]) {
    let mut living: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, cell) in cells.iter().enumerate() {
        if let Some(quest) = cell.quest.as_deref().filter(|_| lives(cell)) {
            living.entry(quest).or_default().push(at);
        }
    }
    let doubled: Vec<Vec<usize>> = living
        .into_values()
        .filter(|cells| cells.len() > 1)
        .collect();
    for each in doubled {
        let mut ids: Vec<String> = each.iter().filter_map(|at| cells[*at].id.clone()).collect();
        ids.sort();
        for at in each {
            let own = cells[at].id.as_deref();
            let others: Vec<String> = ids
                .iter()
                .filter(|id| Some(id.as_str()) != own)
                .cloned()
                .collect();
            if !others.is_empty() {
                cells[at].doubles = Some(Box::new(Doubles(others)));
            }
        }
    }
}

/// Whether `cell` is a session that lives: one that runs, as each
/// session's cell is, and not dormant, as one parked is, nor out of
/// reach, of which nothing says whether it runs, nor one that parked
/// while paused, and says its id, by which a double is named.
fn lives(cell: &Cell) -> bool {
    let rests = [Standing::Dormant, Standing::Unreachable].map(Standing::counted);
    let parked = (cell.aside.as_deref()).is_some_and(super::Aside::parked);
    cell.is == Is::Session
        && cell.id.is_some()
        && !parked
        && (cell.standing).is_some_and(|standing| !rests.contains(&standing))
}
