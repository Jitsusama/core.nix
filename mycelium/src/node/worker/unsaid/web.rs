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
//!
//! A session it started or leads that is parked waits on it as a
//! living one does, so it weighs in its record where its hypha
//! stands open: a lead whose helpers the idle clock has all parked
//! would else weigh nothing, and no row would say it isn't
//! answering. A parked one is weighed and told nothing, since a
//! notice would wake it. A record that weighs by parked sessions
//! alone is said in the log, and weighs nothing from the look that
//! finds nothing hanging on its session any more
//! ([`Holdings::weighs_parked_again`]).
//!
//! Known. Nothing the node reads says a hypha has something
//! undelivered, so an open one stands for it: a session that landed
//! and parked where it should have ended, or whose hypha rests
//! unsealed, weighs all the same. A parked session's own word of its
//! hypha is as its last presence had it, and a worker machine is
//! told none of another machine's session, so there one weighs only
//! where the index of quests holds its hypha.

use std::collections::{BTreeSet, HashSet};
use std::ffi::OsStr;
use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::super::Holdings;
use super::super::holding::Holding;
use super::super::stands::read_all;
use super::address;
use super::judge::Counted;
use super::works::Found;
use crate::node::hyphae;
use crate::node::{Shared, standing, stood};
use crate::record::stuck::{FIRST_MOST, Stuck, Weight, Why};
use crate::record::{Session, State};
use crate::store::{Presence, Reading, Store};

/// The most cells of a session's web told of it beside those the
/// book and its own word name: who writes a presence chooses the
/// quest and the orchestrator it names, so without a most any
/// session had the node write to as many as it liked.
const TOLD_MOST: usize = 32;

/// The statuses of a hypha that is sealed, which nothing waits on.
const SEALED: [&str; 2] = ["concluded", "retired"];

/// The sessions of a session's web, each by its address, as one
/// reading of the presences holds them: the living, and the parked
/// that wait on it.
#[derive(Default)]
pub(super) struct Web {
    /// Those the book of starts says it started.
    started: BTreeSet<String>,
    /// Those that name it as their orchestrator.
    led: BTreeSet<String>,
    /// Those whose presence names its quest.
    quest: BTreeSet<String>,
    /// Those parked that the book of starts says it started, whose
    /// hypha stands open ([`waits`]).
    parked_started: BTreeSet<String>,
    /// Those parked that name it as their orchestrator, whose hypha
    /// stands open.
    parked_led: BTreeSet<String>,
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
    /// over ([`crate::mesh::session`]). One that reads as ended is
    /// of its web only where it is parked and waits ([`waits`]), and
    /// then only as one it started or leads: it is told nothing, so
    /// it is none of its quest's to tell.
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
        // Read where a parked session is first met, and once.
        let mut parks = None;
        for presence in &reading.presences {
            if presence.session == answered.session {
                continue;
            }
            let Some(other) = read(presence) else {
                continue;
            };
            let parked = other.state == State::Ended;
            if parked && !waits(shared, &other, &mut parks) {
                continue;
            }
            let Some(cell) = address(&other.address).filter(|cell| !own.contains(cell)) else {
                continue;
            };
            let (led, started) = if parked {
                (&mut web.parked_led, &mut web.parked_started)
            } else {
                (&mut web.led, &mut web.started)
            };
            let leads = (other.orchestrated_by.as_deref()).and_then(address);
            if leads.is_some_and(|lead| own.contains(&lead)) {
                led.insert(cell.clone());
            }
            let held = held_as(presence);
            if held.is_some_and(|held| begun.contains(&(other.machine.as_str(), held))) {
                started.insert(cell.clone());
            }
            if !parked && quest.is_some() && other.quest == quest {
                web.quest.insert(cell);
            }
        }
        web
    }

    /// How many parked sessions hang on its session where none that
    /// lives does: none where a living one is one it started or
    /// leads, or no parked one is.
    fn by_parked_alone(&self) -> Option<usize> {
        let parked = self.parked_started.union(&self.parked_led).count();
        (self.started.is_empty() && self.led.is_empty() && parked > 0).then_some(parked)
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

    /// What hangs on its session, as its record says it: the living
    /// and the parked that wait on it in one count, each cell once.
    fn weight(&self) -> Weight {
        let count = |cells: &BTreeSet<&String>| u32::try_from(cells.len()).unwrap_or(u32::MAX);
        let led: BTreeSet<&String> = self.led.union(&self.parked_led).collect();
        let started: BTreeSet<&String> = self.started.union(&self.parked_started).collect();
        Weight {
            started: count(&started),
            orchestrates: count(&led),
            quest: self.priority.clone(),
            first: (led.iter())
                .chain(started.difference(&led))
                .take(FIRST_MOST)
                .copied()
                .cloned()
                .collect(),
        }
    }
}

/// Whether `other`, a session that reads as ended, is parked and
/// waits: its node says it stands parked, as the node says how any
/// session stands ([`standing::standing`]), by `parks`, the
/// sessions parked here, read where the first such session asks it;
/// it says no end; and its hypha stands open ([`open`]).
fn waits<S: Store>(
    shared: &Shared<S>,
    other: &Session,
    parks: &mut Option<Arc<HashSet<String>>>,
) -> bool {
    if other.presence["state"] != "parked" || !other.presence["ended"].is_null() {
        return false;
    }
    let parks = parks.get_or_insert_with(|| shared.parks_here());
    let here = other.machine == shared.machine;
    standing::standing(other, here, parks, &shared.boot) == Some("parked") && open(shared, other)
}

/// Whether the hypha `other` names as its quest stands open: its
/// status is said and is none a sealed one has ([`SEALED`]). The
/// status is this node's index of quests' word where it holds that
/// hypha and says one, as last looked at, and else what the
/// session's own presence said of that same hypha as it parked. A
/// session that names no quest, or of whose hypha neither says a
/// status, says nothing that it waits.
fn open<S: Store>(shared: &Shared<S>, other: &Session) -> bool {
    let Some(quest) = other.quest.as_deref() else {
        return false;
    };
    let indexed = match shared.hyphae.holding(quest) {
        hyphae::Holding::Held(record) => record.value()["status"].as_str().map(str::to_owned),
        _ => None,
    };
    let said = || {
        let info = other.presence.get("questInfo")?;
        (info.get("id").and_then(Value::as_str) == Some(quest))
            .then(|| info.get("status")?.as_str().map(str::to_owned))
            .flatten()
    };
    (indexed.or_else(said)).is_some_and(|status| !SEALED.contains(&status.as_str()))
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
    let web = Web::of(shared, reading, answered);
    let weight = web.weight();
    let alone = web.by_parked_alone();
    if let Some(parked) = alone {
        said!(
            "{} is judged not presenting with no living session hanging on it: its record \
             weighs by parked sessions alone, {parked} whose hypha stands open, the first {}",
            answered.session,
            weight.first.join(" and ")
        );
    }
    shared.weighs_by_parked(&answered.session, alone.is_some());
    Stuck::by_node(Why::NotPresenting, counted.at.as_millisecond(), Some(&of)).weighing(weight)
}

impl Holdings {
    /// Weighs again, as a look is made, each session whose record
    /// says it is not presenting and weighs by parked sessions alone
    /// ([`Shared::weighing_by_parked`]): where nothing hangs on it
    /// any more, parked or living, its record is said again weighing
    /// nothing, so a row that only parked sessions raised goes as
    /// the last of their hyphae closes, and nothing is put back
    /// after, whatever opens again, until it is judged anew. One a
    /// session still hangs on stands as it was read. The presences
    /// are read once, and only where such a record stands; a reading
    /// that came up short says nothing of who is gone, so it weighs
    /// nothing again.
    pub(in crate::node::worker) fn weighs_parked_again<S: Store>(&self, shared: &Shared<S>) {
        let raised = shared.weighing_by_parked();
        if raised.is_empty() {
            return;
        }
        let reading = shared.store.reading();
        if !read_all(&reading) {
            return;
        }
        for (session, stuck) in raised {
            let answered = (self.lock().connections.values())
                .filter_map(|connection| connection.holding.as_ref())
                .find(|holding| holding.session == session)
                .cloned();
            let Some(answered) = answered else {
                continue;
            };
            let weight = Web::of(shared, &reading, &answered).weight();
            if weight.started.saturating_add(weight.orchestrates) > 0 {
                continue;
            }
            said!(
                "no session, parked or living, hangs on it any more, so the record of \
                 {session} not presenting weighs nothing from here"
            );
            shared.weighs_by_parked(&session, false);
            shared.says_not_presenting(&session, Some(stuck.weighing(weight)));
        }
    }
}
