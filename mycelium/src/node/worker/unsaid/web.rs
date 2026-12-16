//! A session's own web, as its node reads it when the session is
//! judged not presenting: the living sessions it started by the
//! book of starts, those that name it as their orchestrator, and
//! those of its own quest. They are who hears of it beside its
//! hold's starter and owner, and their count is what hangs on it,
//! said in its record so no reader guesses.
//!
//! A session that leads others names no orchestrator but itself, as
//! most sessions do, so the one cell a notice knew to tell was
//! nobody. A session's web is no wider than this: never a group
//! over many quests.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::Path;

use super::super::holding::Holding;
use super::address;
use super::judge::Counted;
use super::works::Found;
use crate::node::hyphae;
use crate::node::{Shared, stood};
use crate::record::State;
use crate::record::stuck::{FIRST_MOST, Stuck, Weight, Why};
use crate::store::{Presence, Reading, Store};

/// The most cells of a session's web told of it beside those the
/// book and its own word name: who writes a presence chooses the
/// quest and the orchestrator it names, so without a most any
/// session had the node write to as many as it liked.
const TOLD_MOST: usize = 32;

/// The living sessions of a session's web, each by its address, as
/// one reading of the presences holds them.
#[derive(Default)]
pub(super) struct Web {
    /// Those the book of starts says it started.
    started: BTreeSet<String>,
    /// Those that name it as their orchestrator.
    led: BTreeSet<String>,
    /// Those whose presence names its quest.
    quest: BTreeSet<String>,
    /// Its quest's priority, where this node's index of quests holds
    /// that quest.
    priority: Option<String>,
}

impl Web {
    /// The web of the session `answered` holds, by `reading`: each
    /// session other than itself that lives, or whose machine is out
    /// of reach, so may. Its own names are its id and each address
    /// its connection answered to; its quest is what its own
    /// presence there names. A presence that names this machine as
    /// where its session runs is no machine's word and is passed
    /// over ([`crate::mesh::session`]).
    pub(super) fn of<S: Store>(shared: &Shared<S>, reading: &Reading, answered: &Holding) -> Self {
        let machine = &shared.machine;
        let own: BTreeSet<String> = (answered.names.iter())
            .chain(answered.first.iter())
            .chain([&answered.session])
            .filter_map(|name| address(name))
            .collect();
        let read = |presence: &Presence| {
            (presence.elsewhere.as_ref() != Some(machine))
                .then(|| crate::mesh::session(presence, machine))
                .flatten()
        };
        let its = (reading.presences.iter())
            .find(|one| one.elsewhere.is_none() && one.session == answered.session)
            .and_then(read);
        let quest = its.and_then(|its| its.quest);
        let starters = shared.starts.starters();
        let begun: BTreeSet<(&str, &str)> = (own.iter())
            .flat_map(|name| starters.started_by(name))
            .collect();
        let mut web = Self {
            priority: quest.as_deref().and_then(|quest| priority(shared, quest)),
            ..Self::default()
        };
        for presence in &reading.presences {
            if presence.session == answered.session {
                continue;
            }
            let Some(other) = read(presence).filter(|other| other.state != State::Ended) else {
                continue;
            };
            let Some(cell) = address(&other.address).filter(|cell| !own.contains(cell)) else {
                continue;
            };
            let leads = (other.orchestrated_by.as_deref()).and_then(address);
            if leads.is_some_and(|lead| own.contains(&lead)) {
                web.led.insert(cell.clone());
            }
            let held = held_as(presence);
            if held.is_some_and(|held| begun.contains(&(other.machine.as_str(), held))) {
                web.started.insert(cell.clone());
            }
            if quest.is_some() && other.quest == quest {
                web.quest.insert(cell);
            }
        }
        web
    }

    /// The cells told of its session beside those the book and its
    /// own word name: those it started, then those it leads, then
    /// its quest's, [`TOLD_MOST`] at the most, and how many more
    /// there were.
    fn cells(&self) -> (BTreeSet<String>, usize) {
        let mut seen = BTreeSet::new();
        let all: Vec<&String> = (self.started.iter())
            .chain(&self.led)
            .chain(&self.quest)
            .filter(|cell| seen.insert(*cell))
            .collect();
        let more = all.len().saturating_sub(TOLD_MOST);
        (all.into_iter().take(TOLD_MOST).cloned().collect(), more)
    }

    /// Adds the cells of its web ([`Self::cells`]) to `cells`, says
    /// in the log how many more of it are told nothing `of` its
    /// session, and answers how many living sessions hang on that
    /// session: those it started and those it leads, each once.
    pub(super) fn told(&self, cells: &mut BTreeSet<String>, of: &str) -> usize {
        let (its, more) = self.cells();
        cells.extend(its);
        if more > 0 {
            said!("of its own web {more} more cells than {TOLD_MOST} are not told that {of}");
        }
        self.started.union(&self.led).count()
    }

    /// What hangs on its session, as its record says it.
    fn weight(&self) -> Weight {
        let count = |cells: &BTreeSet<String>| u32::try_from(cells.len()).unwrap_or(u32::MAX);
        Weight {
            started: count(&self.started),
            orchestrates: count(&self.led),
            quest: self.priority.clone(),
            first: (self.led.iter())
                .chain(self.started.difference(&self.led))
                .take(FIRST_MOST)
                .cloned()
                .collect(),
        }
    }
}

/// The id of the hold `presence` says its session is kept by: what a
/// link wrote of one another machine runs, and the hold this node
/// named as what wakes one of its own.
fn held_as(presence: &Presence) -> Option<&str> {
    if presence.elsewhere.is_some() {
        return presence.body.get(crate::mesh::HELD_AS)?.as_str();
    }
    let wake = presence.body.get("wake")?.as_str()?;
    Path::new(wake).file_stem().and_then(OsStr::to_str)
}

/// The priority of the quest `quest`, such as `driving`, where this
/// node's index of quests holds it as last looked at: no file is
/// read for it, so a node nobody asked of its quests says none.
fn priority<S: Store>(shared: &Shared<S>, quest: &str) -> Option<String> {
    let hyphae::Holding::Held(record) = shared.hyphae.holding(quest) else {
        return None;
    };
    (record.value()["priority"].as_str()).map(str::to_owned)
}

/// What the record of the session `answered` holds says of it, as
/// it is judged not presenting in the hold `wake` wakes by
/// `counted` and found as `found` says: since when its hold's
/// program has run so, the hold, how long and what that program was
/// found to use, and what hangs on it by `reading`.
pub(super) fn stuck<S: Store>(
    shared: &Shared<S>,
    reading: &Reading,
    answered: &Holding,
    wake: &str,
    (counted, found): (Counted, Found),
) -> Stuck {
    let held = Path::new(wake).file_stem().and_then(OsStr::to_str);
    let which = held
        .and_then(stood::repeated)
        .map_or_else(|| "its hold".to_owned(), |held| format!("the hold {held}"));
    let ran = counted.seconds();
    let of = match found {
        Found::Unread => format!("{which} has run a program {ran} s with nothing presenting"),
        Found::Still(still) => format!(
            "{which} has run a program {ran} s with nothing presenting, the last {still} s \
             using no processor"
        ),
        Found::Working => {
            format!("{which} is still working after {ran} s with nothing presenting")
        }
    };
    let weight = Web::of(shared, reading, answered).weight();
    Stuck::by_node(Why::NotPresenting, counted.at.as_millisecond(), Some(&of)).weighing(weight)
}
