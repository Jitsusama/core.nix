//! The node's one table of who was given what ([`Whole`]), made
//! and read: one look reads every machine's marks into it, and
//! every link of the state looks its own hyphae up in it.
//!
//! The marks are the node's, and say the same to each link, so
//! what each link built of them for itself at every look that read
//! them, the machines given each hypha it serves and the hyphae
//! given to each machine, is made once and kept with what the
//! marks last said, to be forgotten as a gift is heard to move.
//! It answers as the marks themselves do, read as a link read
//! them: the same listing, and the same word of whether a mark
//! stands. Where no table may be kept, as the state's watch can't
//! say what moved or this process holds the gifts, a look reads
//! the marks itself as it always did, and the log says so once a
//! link.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use super::super::super::ledger::is_quest;
use super::super::super::moved::{Marks, Recalled, Whole, recalled_apart};
use super::super::{Exchange, Places, sibling_name};

/// Held by the look that makes a table: links that ask beside it
/// wait and take the one it made, so the marks are read into one
/// once and not once a link.
static MAKING: Mutex<()> = Mutex::new(());

impl Places {
    /// Who was given what under this state, whole: the table
    /// remembered, where it was made when the gifts had last moved
    /// at the time they are found to have now
    /// ([`Self::gifts_moved`]), and else one made now, which is
    /// remembered unless a gift moved as it was made. One made at
    /// another time is never answered: a gift may have ended
    /// since. The time is read before a mark is, so a gift that
    /// ends while they are read is found by the next ask. None
    /// where nothing of the marks may be answered from memory, as
    /// [`recalled_apart`] says: whoever asks reads the marks.
    pub(crate) fn given_whole(&self) -> Option<Arc<Whole>> {
        let _making = MAKING.lock().unwrap_or_else(PoisonError::into_inner);
        let stamp = self.gifts_moved();
        let kept = |marks: &Marks| marks.whole().filter(|whole| whole.stamp == stamp);
        match recalled_apart(&self.state, kept) {
            Recalled::Kept(whole) => Some(whole),
            Recalled::Disk => None,
            Recalled::Asked(asking) => {
                let whole = Arc::new(self.whole_read(stamp));
                asking.keep_gifts(|marks| marks.keep_whole(Arc::clone(&whole)));
                Some(whole)
            }
        }
    }

    /// Reads every machine's marks into a table, the gifts found
    /// last moved at `stamp`: each machine a worker would keep the
    /// name of ([`sibling_name`]), its marks listed once. A machine
    /// whose marks can't be listed whole is named unsure, and
    /// nothing is said of what it holds: names listed in part say
    /// nothing of a mark they lack. One whose marks were listed
    /// whole is named though they name no hypha, so whoever reads
    /// the table tells it from a machine the table never read.
    fn whole_read(&self, stamp: Option<SystemTime>) -> Whole {
        let mut whole = Whole {
            stamp,
            ..Whole::default()
        };
        let mut named = BTreeMap::new();
        let machines = self.given_machines().into_iter();
        for name in machines.filter(|name| sibling_name(name)) {
            let listed = self.marks_named(&name);
            let sure = listed.as_ref().is_ok_and(|listed| listed.unsaid.is_none());
            if !sure {
                whole.unsure.insert(name.clone());
            }
            let Ok(listed) = listed else {
                continue;
            };
            let quests = listed.said().filter(|id| is_quest(id));
            let quests: BTreeSet<String> = quests.map(str::to_owned).collect();
            let stands = |id: &&String| sure && self.gift_stands(&name, id);
            for id in quests.iter().filter(stands) {
                let holds = whole.holds.entry(id.clone()).or_default();
                holds.insert(name.clone());
            }
            if sure || !quests.is_empty() {
                named.insert(name, quests);
            }
        }
        whole.named = Arc::new(named);
        whole
    }
}

/// The hyphae given to each machine but the one at a link's other
/// end, by the machine's name, as [`Places::given_each`] says them:
/// the node's table read past that one machine, so a link builds no
/// sets of every machine's marks, or where no table was to be had,
/// the sets that link read for itself.
pub(in crate::share::exchange) struct EachGiven {
    /// The hyphae each machine's marks name.
    named: Arc<BTreeMap<String, BTreeSet<String>>>,
    /// The machine at the link's other end, which is passed over.
    other: String,
}

impl EachGiven {
    /// Each machine given a hypha with what it was given, in the
    /// order of their names.
    pub(in crate::share::exchange) fn iter(
        &self,
    ) -> impl Iterator<Item = (&String, &BTreeSet<String>)> {
        let named = self.named.iter();
        named.filter(|(name, given)| **name != self.other && !given.is_empty())
    }

    /// The machines, in the order of their names.
    pub(in crate::share::exchange) fn keys(&self) -> impl Iterator<Item = &String> {
        self.iter().map(|(name, _)| name)
    }

    /// What each machine was given, in the order of their names.
    pub(in crate::share::exchange) fn values(&self) -> impl Iterator<Item = &BTreeSet<String>> {
        self.iter().map(|(_, given)| given)
    }
}

impl Exchange {
    /// The other machines given each of `quests`, the other end
    /// aside, by the hypha's id, as [`Places::given_beside`] says
    /// them: each looked up in the node's table as this look takes
    /// it, which the look reads again for what each machine was
    /// given ([`Self::given_each`]). A machine the table is unsure
    /// of is asked of its marks. Where no table is to be had the
    /// marks are read as they were, which the log says once a link.
    pub(in crate::share::exchange) fn given_beside(
        &mut self,
        quests: &BTreeSet<String>,
    ) -> BTreeMap<String, BTreeSet<String>> {
        let whole = self.places.given_whole();
        if self.rest.looks.reads(whole.as_ref()) {
            said!(
                "who was given what is read by {}'s link itself at a look, since the one \
                 table every link reads it from was not to be had then: what moved under \
                 the state can't be said, or this process holds the gifts",
                self.other
            );
        }
        let Some(whole) = whole else {
            return self.places.given_beside(&self.other, quests);
        };
        let beside = |name: &&String| **name != self.other;
        let mut given = BTreeMap::new();
        for quest in quests {
            let held = whole.holds.get(quest).into_iter().flatten();
            let unsure = whole.unsure.iter().filter(beside);
            let unsure = unsure.filter(|name| self.places.given(name, quest));
            let names = held.filter(beside).chain(unsure);
            let names: BTreeSet<String> = names.cloned().collect();
            if !names.is_empty() {
                given.insert(quest.clone(), names);
            }
        }
        given
    }

    /// The hyphae given to each machine but the other end, as
    /// [`Places::given_each`] says them, by the table this look
    /// took ([`Self::given_beside`]) while that is remembered, and
    /// else by the marks as they were read.
    pub(in crate::share::exchange) fn given_each(&self) -> EachGiven {
        let named = match self.rest.looks.whole() {
            Some(whole) => Arc::clone(&whole.named),
            None => Arc::new(self.places.given_each(&self.other)),
        };
        EachGiven {
            named,
            other: self.other.clone(),
        }
    }
}
