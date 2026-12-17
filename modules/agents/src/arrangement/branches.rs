//! Which cell each session's hypha branches from, as the node's `quest`
//! records say it: the harness's list of open hyphae, which the node
//! serves (modules/mycelium/serves.nix), each naming its `id`, the
//! `address` its cell goes by and, for a ramus, the `parent` it branches
//! from. A kept place names that cell (arrangement.rs's `now`), which the
//! shell reads as the workspace a session goes home to (Places.js's
//! homeOf). Nothing is worked out of an id's letters or of who a session
//! says leads it: where the records don't say, no cell is named, the
//! session goes back by its kept place alone, and the journal says why.
//!
//! A keep places anew only a session it finds in a window. One running
//! on here in none, as a host runs it until it is joined, keeps the
//! place an earlier keep left, so each keep says its cell there anew
//! ([`Arrangement::with_cells`]): a hypha may branch elsewhere, or come
//! to lead, while its session is drawn nowhere.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock, PoisonError};

use daemon_serve::watch::Held;
use serde_json::{Map, Value, json};

use super::{Arrangement, id_of};
use crate::address::{capitals, shaped, spelt_to};
use crate::session::{Lives, Session};

/// The most of a hypha's id, or of an address out of its shape, a line
/// shows: a `QEST-20261216-KUF9NA` whole, and no more of a longer word
/// than that.
const SHOWN_MOST: usize = 24;

/// The most reasons said, so hyphae ending one by one can't fill the
/// journal.
const SAID_MOST: usize = 64;

/// What each quest record says of its hypha: the address its cell goes
/// by, and the hypha it branches from, where it is a ramus.
struct Hypha<'a> {
    address: &'a str,
    parent: Option<&'a str>,
}

/// Every hypha the node's quest records name, by its id.
pub struct Branches<'a>(HashMap<&'a str, Hypha<'a>>);

impl<'a> Branches<'a> {
    /// What the node's `quests` say. A record naming no id is no hypha's.
    pub fn of(quests: &'a Held) -> Self {
        let said =
            |one: &'a Value, field: &str| one[field].as_str().filter(|said| !said.is_empty());
        let hyphae = quests.records().filter_map(|(_, one)| {
            let hypha = Hypha {
                address: said(one, "address").unwrap_or(""),
                parent: said(one, "parent"),
            };
            Some((said(one, "id")?, hypha))
        });
        Self(hyphae.collect())
    }

    /// The address, in capitals, of the cell the hypha `quest` branches
    /// from: none for no hypha at all and for one its record says
    /// branches from none, else why the records can't say, in words the
    /// journal takes.
    pub fn under(&self, quest: &str) -> Result<Option<String>, String> {
        if quest.is_empty() {
            return Ok(None);
        }
        let shown = |word: &str| spelt_to(word, SHOWN_MOST);
        if self.0.is_empty() {
            return Err("the node has said no hypha record".to_owned());
        }
        let Some(hypha) = self.0.get(quest) else {
            return Err(format!("no hypha record is of {}", shown(quest)));
        };
        // One said to branch from itself branches from none.
        let Some(parent) = hypha.parent.filter(|parent| *parent != quest) else {
            return Ok(None);
        };
        let Some(leading) = self.0.get(parent) else {
            return Err(format!(
                "{} branches from {}, which no hypha record is of",
                shown(quest),
                shown(parent)
            ));
        };
        if !shaped(leading.address) {
            return Err(format!(
                "{} branches from {}, whose hypha record gives {} as its cell, which is no \
                 address",
                shown(quest),
                shown(parent),
                shown(leading.address)
            ));
        }
        Ok(Some(capitals(leading.address)))
    }

    /// The cell `quest` branches from, as [`Self::under`] reads it, with
    /// why the records can't say put in the journal: a place is being
    /// kept that names no cell where one may be.
    pub fn under_or_said(&self, quest: &str) -> Option<String> {
        static SAID: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
        let why = match self.under(quest) {
            Ok(under) => return under,
            Err(why) => why,
        };
        let line = {
            let mut said = SAID
                .get_or_init(Mutex::default)
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            line_of(&mut said, &why)
        };
        if let Some(line) = line {
            eprintln!("{line}");
        }
        None
    }
}

/// What a keep's places say of their sessions' hyphae: the cell each
/// branches from, and which cells lead, having the hypha of a session
/// running or parked branch from their own.
pub struct Cells<'a> {
    branches: Branches<'a>,
    leaders: HashSet<String>,
}

impl<'a> Cells<'a> {
    /// Those of `sessions`, as the node's `quests` say them.
    pub fn of<'b>(sessions: impl Iterator<Item = Session<'b>>, quests: &'a Held) -> Self {
        let branches = Branches::of(quests);
        let leaders = sessions
            .filter(|one| matches!(one.lives(), Lives::Running | Lives::Parked))
            .filter_map(|one| branches.under(one.quest()).ok().flatten())
            .collect();
        Self { branches, leaders }
    }

    /// Says in `place`, the place of `one`, whether it leads and the cell
    /// its hypha branches from, so Reopen Them All puts it back on that
    /// one's workspace whatever number the workspace has after a boot
    /// (Sessions.qml's opensOn, Places.js's homeOf). A cell the place
    /// named before goes where the records name none now: a home nothing
    /// says is no home.
    pub fn said_in(&self, one: Session, place: &mut Map<String, Value>) {
        let leads = one
            .addresses()
            .any(|address| self.leaders.contains(&capitals(address)));
        place.insert("leads".into(), json!(leads));
        match self.branches.under_or_said(one.quest()) {
            Some(under) => place.insert("under".into(), json!(under)),
            None => place.remove("under"),
        };
    }
}

impl Arrangement {
    /// It with each of `boot`'s places whose session runs on here saying
    /// its hypha's cell anew, as `quests` say it of `sessions`: where it
    /// sits and how it is marked stay. A place of a session the node
    /// lists no more, or parked, ended or elsewhere, keeps what it had,
    /// as does every place while the node has said no quest record at
    /// all, as before its records are heard, and a marker of a window
    /// with no place stays one.
    #[must_use]
    pub fn with_cells<'a>(
        mut self,
        boot: &str,
        sessions: impl Iterator<Item = Session<'a>> + Clone,
        quests: &Held,
    ) -> Self {
        let cells = Cells::of(sessions.clone(), quests);
        let places = self.boots.get_mut(boot).and_then(Value::as_object_mut);
        let (Some(places), false) = (places, cells.branches.0.is_empty()) else {
            return self;
        };
        for one in sessions.filter(|one| one.here() && one.lives() == Lives::Running) {
            let place = id_of(one)
                .and_then(|id| places.get_mut(&id))
                .and_then(Value::as_object_mut)
                .filter(|place| place.get("unplaced").is_none());
            if let Some(place) = place {
                cells.said_in(one, place);
            }
        }
        self
    }
}

/// The journal's line for `why` a place is kept naming no cell, given
/// the reasons `said` before: each once, the first [`SAID_MOST`] of
/// them, the last saying that no more are said until the daemon starts
/// again.
fn line_of(said: &mut HashSet<String>, why: &str) -> Option<String> {
    if said.len() >= SAID_MOST || !said.insert(why.to_owned()) {
        return None;
    }
    let last = if said.len() == SAID_MOST {
        format!("; it is the last of {SAID_MOST} such reasons said until this daemon starts again")
    } else {
        String::new()
    };
    Some(format!(
        "<4>agents: {why}, so a kept place can't name the cell its session's hypha branches \
         from, and Reopen Them All puts that session back by its kept place alone{last}"
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn hyphae() -> Held {
        let mut hyphae = Held::default();
        hyphae.took(&json!({"records": [
            {"key": "quest:QEST-1-REEF01", "id": "QEST-1-REEF01", "address": "reef01"},
            {"key": "quest:QEST-1-KELP01", "id": "QEST-1-KELP01", "address": "KELP01",
             "parent": "QEST-1-REEF01", "orchestrator": "BUOY01"},
            {"key": "quest:QEST-1-WRACK1", "id": "QEST-1-WRACK1", "address": "WRACK1",
             "parent": "QEST-1-ENDED1"},
            {"key": "quest:QEST-1-ITSELF", "id": "QEST-1-ITSELF", "address": "ITSELF",
             "parent": "QEST-1-ITSELF"},
            {"key": "quest:QEST-1-LONGS1", "id": "QEST-1-LONGS1", "address": "\u{17f}kiff"},
            {"key": "quest:QEST-1-MATE01", "id": "QEST-1-MATE01", "address": "MATE01",
             "parent": "QEST-1-LONGS1"},
            {"key": "quest:unnamed", "address": "NOID01", "parent": "QEST-1-REEF01"}
        ]}));
        hyphae
    }

    #[test]
    fn a_ramus_branches_from_its_leading_hyphas_cell_and_no_other() {
        let held = hyphae();
        let branches = Branches::of(&held);
        assert_eq!(
            [
                branches.under("QEST-1-KELP01"),
                branches.under("QEST-1-REEF01"),
                branches.under("QEST-1-ITSELF"),
                branches.under(""),
            ],
            [Ok(Some("REEF01".to_owned())), Ok(None), Ok(None), Ok(None)],
            "a ramus names the cell of the hypha its record says it branches from, in the \
             capitals an address is matched by, whoever its record says orchestrates it; a \
             hypha branching from none or from itself, and a session on no hypha, name none"
        );
    }

    #[test]
    fn what_the_quest_records_cant_say_names_no_cell_and_says_why() {
        let held = hyphae();
        let branches = Branches::of(&held);
        assert_eq!(
            [
                branches.under("QEST-1-ABSENT"),
                branches.under("QEST-1-WRACK1"),
                branches.under("QEST-1-MATE01"),
                Branches::of(&Held::default()).under("QEST-1-KELP01"),
            ],
            [
                Err("no hypha record is of \"QEST-1-ABSENT\"".to_owned()),
                Err(
                    "\"QEST-1-WRACK1\" branches from \"QEST-1-ENDED1\", which no hypha \
                     record is of"
                        .to_owned()
                ),
                Err(
                    "\"QEST-1-MATE01\" branches from \"QEST-1-LONGS1\", whose hypha record \
                     gives \"\\u{17f}kiff\" as its cell, which is no address"
                        .to_owned()
                ),
                Err("the node has said no hypha record".to_owned()),
            ],
            "a hypha no record is of, one whose leading hypha no record is of, one whose \
             leading hypha's cell goes by no address, and any hypha while the node has said \
             no record, name no cell: none is worked out of an id or a long s read as an S"
        );
    }

    #[test]
    fn each_reason_a_place_names_no_cell_is_said_once_and_only_so_many() {
        let mut said = HashSet::new();
        let first = line_of(&mut said, "the node has said no hypha record");
        assert_eq!(
            (
                first.as_deref(),
                line_of(&mut said, "the node has said no hypha record")
            ),
            (
                Some(
                    "<4>agents: the node has said no hypha record, so a kept place can't \
                     name the cell its session's hypha branches from, and Reopen Them All \
                     puts that session back by its kept place alone"
                ),
                None
            ),
            "a reason is said as a warning, once"
        );
        let lines: Vec<String> = (0..SAID_MOST + 4)
            .filter_map(|at| line_of(&mut said, &format!("reason {at}")))
            .collect();
        assert_eq!(
            (
                lines.len(),
                lines
                    .last()
                    .map(|line| line.ends_with("until this daemon starts again"))
            ),
            (SAID_MOST - 1, Some(true)),
            "no more than {SAID_MOST} reasons are said, the last saying it is the last"
        );
    }
}
