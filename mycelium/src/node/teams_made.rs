//! The swarm's teams as the node makes their records: of the
//! sessions it holds, titled and named by the quests it serves. The
//! teams are made again at each word a session says to them, and no
//! such word moves a quest, so the quests are kept by address as
//! they were last read, until their own watch is told of a change:
//! of each, only what the teams read of it ([`team::READ_OF_A_QUEST`]),
//! as a quest whole and parsed is many times that.

use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;

#[cfg(test)]
use super::{QUESTS_READ, TEAMS_MADE};
use super::{Shared, Telling, millis_at, millis_read, team};
use crate::daemon;
use crate::store::Store;

/// The quests a node serves, by address, as the teams are named by
/// them, with what the quests' watch had been told before they were
/// read. The served hold a kind's records and tell its watch of a
/// change to them as one, so those read after a count hold at least
/// what it counted, and stand while it does.
#[derive(Default)]
pub(super) struct Quests(Mutex<Option<(u64, Named)>>);

/// What the teams read of each quest, by the address the quest says.
type Named = Arc<BTreeMap<String, Value>>;

impl<S: Store> Shared<S> {
    /// The swarm's teams as the daemon interface holds them, titled and
    /// named by the quests it serves, where it serves them.
    pub(super) fn team_records(&self) -> BTreeMap<String, Value> {
        self.teams_of(&self.parks_here()).0
    }

    /// The teams' records as `telling` shares them: made of what the
    /// node holds now where no kind asked for them since it began,
    /// and the ones made then for every kind after.
    pub(super) fn teams_told(&self, telling: &Telling) -> Arc<BTreeMap<String, Value>> {
        let made = || {
            let (teams, timeless) = self.teams_of(&telling.parked);
            telling.unread(timeless);
            Arc::new(teams)
        };
        Arc::clone(telling.teams.get_or_init(made))
    }

    /// The quests the node serves, by address: the ones last read
    /// while the quests' watch has been told of nothing since, and
    /// else read now, every one parsed once and kept as the few
    /// fields the teams read. None is kept where it serves no quests.
    pub(super) fn quests_named(&self) -> Named {
        let told = self.served.told("quest").map(|told| *told.borrow());
        let mut kept = self.quests.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let (Some(told), Some((read_at, quests))) = (told, kept.as_ref())
            && *read_at == told
        {
            return Arc::clone(quests);
        }
        #[cfg(test)]
        QUESTS_READ.set(QUESTS_READ.get() + 1);
        let named = |quest: &daemon::Record| {
            let quest = quest.value();
            let address = quest.get("address")?.as_str()?.to_owned();
            let read = team::READ_OF_A_QUEST
                .iter()
                .filter_map(|field| Some(((*field).to_owned(), quest.get(*field)?.clone())));
            Some((address, Value::Object(read.collect())))
        };
        let quests = self.served.records("quest").unwrap_or_default();
        let quests: Named = Arc::new(quests.values().filter_map(named).collect());
        *kept = told.map(|told| (told, Arc::clone(&quests)));
        quests
    }

    /// The teams' records, the sessions in `parked` parked on this
    /// machine, and whether a time read for them couldn't be read,
    /// and so was said as now.
    fn teams_of(&self, parked: &HashSet<String>) -> (BTreeMap<String, Value>, bool) {
        #[cfg(test)]
        TEAMS_MADE.set(TEAMS_MADE.get() + 1);
        let quests = self.quests_named();
        let sessions = self.lock().state.shared_sessions();
        let each = sessions.iter().map(AsRef::as_ref);
        let timeless = std::cell::Cell::new(false);
        let heard = |time: &str| {
            millis_read(time).unwrap_or_else(|| {
                timeless.set(true);
                millis_at(time)
            })
        };
        let teams = team::teams(each, &quests, parked, &self.machine, heard)
            .into_iter()
            .map(|(id, heard, fields)| {
                let record = daemon::record(team::KIND, &id, heard, fields);
                (daemon::key(team::KIND, &id), record)
            })
            .collect();
        (teams, timeless.get())
    }
}
