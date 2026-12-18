//! The doubles of the cells the networks hold: where more than one
//! living session works on one quest, each of their cells names the
//! others, and a line that draws one tells it apart from them. A
//! second session is refused where it is asked for (`crate::node`'s
//! sprouted); one that stands all the same is flagged here and never
//! ended. A node judges by the sessions it holds, so home, which holds
//! every session of the realm, says every double in it, and a worker
//! that hears no worker beside it says fewer.
//!
//! Doubled sessions say one title, their quest's, so a list of them
//! told nobody which was which. Each is drawn by what it says it
//! works on, where that is neither its title nor what a double of
//! its says; else by its title and the cell its machine's node's
//! book says started it, so the one the others were started by reads
//! bare.

use std::borrow::Cow;
use std::collections::HashMap;

use serde::{Serialize, Serializer};
use serde_json::Value;

use super::{Cell, Is};
use crate::swarm::Standing;

/// What a session's cell keeps of the quest it shares: the other
/// living sessions working on it, by id, the least first, which is
/// all a reader of its record is told; and the line it is told apart
/// from them by, where it says one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doubles {
    others: Vec<String>,
    /// What its session says it works on, where that is not its
    /// title: kept as its cell is made, and let go as the doubles
    /// are flagged unless it has doubles and none says the same.
    works: Option<Box<str>>,
}

impl Serialize for Doubles {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(&self.others)
    }
}

impl Doubles {
    /// What the cell of `session`, titled `title`, keeps until the
    /// doubles are flagged ([`flag`]): what it says it works on,
    /// where it names a quest and that line is not its title. Most
    /// cells are not doubled and keep nothing once that is known.
    pub(super) fn working(session: &Value, title: &str) -> Option<Box<Self>> {
        session["quest"].as_str()?;
        let works = session["working_on"].as_str();
        let works = works.filter(|works| *works != title)?;
        Some(Box::new(Self {
            others: Vec::new(),
            works: Some(works.into()),
        }))
    }
}

/// What a line draws `cell` titled: its title, but for a session
/// with doubles. That one is drawn by what it says it works on,
/// where no double of its says the same; else by its title and the
/// cell its machine's node's book says started it, where it says
/// one.
pub(super) fn titled(cell: &Cell) -> Cow<'_, str> {
    let title = cell.title.as_deref().unwrap_or_default();
    let kept = cell.doubles.as_deref();
    let Some(kept) = kept.filter(|kept| !kept.others.is_empty()) else {
        return Cow::Borrowed(title);
    };
    match (kept.works.as_deref(), cell.started_by.as_deref()) {
        (Some(works), _) => Cow::Borrowed(works),
        (None, Some(by)) if cell.started_by_from == Some("book") => {
            Cow::Owned(format!("{title} · started by {by}"))
        }
        (None, _) => Cow::Borrowed(title),
    }
}

/// What `cell` says it works on, as it was made keeping it.
fn works(cell: &Cell) -> Option<&str> {
    cell.doubles.as_deref()?.works.as_deref()
}

/// Tells each of `cells` that is a living session of a quest more than
/// one works on its doubles, and what it says it works on where none
/// of them says the same; every other is left keeping nothing.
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
    let mut flagged = Vec::new();
    for each in doubled {
        let mut ids: Vec<String> = each.iter().filter_map(|at| cells[*at].id.clone()).collect();
        ids.sort();
        for &at in &each {
            let own = cells[at].id.as_deref();
            let others: Vec<String> = ids
                .iter()
                .filter(|id| Some(id.as_str()) != own)
                .cloned()
                .collect();
            let said = works(&cells[at]);
            let alike = |other: &usize| *other != at && works(&cells[*other]) == said;
            let works = said.filter(|_| !each.iter().any(alike)).map(Box::from);
            if !others.is_empty() {
                flagged.push((at, Doubles { others, works }));
            }
        }
    }
    for cell in cells.iter_mut() {
        cell.doubles = None;
    }
    for (at, doubles) in flagged {
        cells[at].doubles = Some(Box::new(doubles));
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
