//! Who was given what as a link's look names it: the machines
//! given each hypha it serves, and the hyphae given to each
//! machine past its own other end, each read from the marks by
//! the link itself.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::super::super::moved::Whole;
use super::super::{Exchange, Places};

impl Places {
    /// Who was given what under this state, whole, where a table
    /// of it is to be had: none is made, so whoever asks reads the
    /// marks.
    pub(crate) fn given_whole(&self) -> Option<Arc<Whole>> {
        let _ = self;
        None
    }
}

/// The hyphae given to each machine but the one at a link's other
/// end, by the machine's name, as [`Places::given_each`] says them.
pub(in crate::share::exchange) struct EachGiven {
    /// The hyphae each machine's marks name.
    named: Arc<BTreeMap<String, BTreeSet<String>>>,
    /// The machine at the link's other end, which is passed over.
    other: String,
}

impl EachGiven {
    /// Each machine with what it was given, in the order of their
    /// names.
    pub(in crate::share::exchange) fn iter(
        &self,
    ) -> impl Iterator<Item = (&String, &BTreeSet<String>)> {
        let named = self.named.iter();
        named.filter(|(name, _)| **name != self.other)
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
    /// aside, by the hypha's id, as the marks say.
    pub(in crate::share::exchange) fn given_beside(
        &mut self,
        quests: &BTreeSet<String>,
    ) -> BTreeMap<String, BTreeSet<String>> {
        self.places.given_beside(&self.other, quests)
    }

    /// The hyphae given to each machine but the other end, as the
    /// marks say.
    pub(in crate::share::exchange) fn given_each(&self) -> EachGiven {
        EachGiven {
            named: Arc::new(self.places.given_each(&self.other)),
            other: self.other.clone(),
        }
    }
}
