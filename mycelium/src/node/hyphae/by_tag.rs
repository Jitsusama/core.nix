//! A quest found in the index by the word an ask names it by: its
//! whole id, or its tag, the six letters or digits that id ends in
//! ([`tagged`]), which is all a session may know of a quest.
//!
//! An id is one lookup of the map the index holds. A tag doesn't say
//! the day its quest began, so each key held is looked at for it,
//! under the lock a look takes to swap what it found in: nothing is
//! copied but the one record found, and only an ask that names a
//! quest by a tag pays for it. Everything else that reads the index
//! by an id ([`Hyphae::holding`]) looks at one key, as it did.
//!
//! A tag names a quest only where one id this node holds ends in
//! it. Two that do are refused in words that name the machine and
//! them, the first few, since nothing says which was meant; and a
//! folder the last look left out counts as one that may be meant,
//! so a quest is never answered for a tag that another, unread,
//! might hold too.

use super::{Holding, Hyphae, KIND};
use crate::link::hyphae::tagged::{self, SAME_TAG};

/// The most ids a refusal names of the quests one tag ends.
const MOST_NAMED: usize = 4;

impl Hyphae {
    /// How the quest `asked` names stands in the index, as last
    /// looked at: by its id as [`Self::holding`] says, and where the
    /// index holds none by that word and it is shaped as a tag, by
    /// the one quest this node holds whose id ends in it, or why
    /// none is answered by it ([`Holding::Many`]).
    pub(in crate::node) fn named(&self, asked: &str) -> Holding {
        let held = self.held();
        if let Some(record) = held.get(&crate::daemon::key(KIND, asked)) {
            return Holding::Held(record.clone());
        }
        let left_out = self.kept.left_out();
        if left_out.contains(asked) {
            return Holding::LeftOut;
        }
        if !tagged::is_tag(asked) {
            return Holding::Unheld;
        }
        // A key that doesn't end in the tag is passed over by its
        // last letters alone, so a look through the index weighs
        // each of the others as little as it can.
        let ends = |id: &&str| id.ends_with(asked) && tagged::names(asked, id);
        let (mut one, mut found, mut named) = (None, 0_usize, Vec::new());
        for (key, record) in held.iter().filter(|(key, _)| key.ends_with(asked)) {
            let Some(id) = key.split_once(':').map(|(_, id)| id).filter(ends) else {
                continue;
            };
            (one, found) = (Some(record), found + 1);
            if named.len() < MOST_NAMED {
                named.push(id);
            }
        }
        for id in left_out.iter().map(String::as_str).filter(ends) {
            found += 1;
            if named.len() < MOST_NAMED {
                named.push(id);
            }
        }
        match (one, found) {
            (_, 0) => Holding::Unheld,
            (Some(record), 1) => Holding::Held(record.clone()),
            (None, _) => Holding::LeftOut,
            (Some(_), _) => {
                let more = match found - named.len() {
                    0 => String::new(),
                    more => format!(" and {more} more"),
                };
                let ids = named.join(", ");
                let named = format!(
                    "{} holds {found} {SAME_TAG} -{asked}: {ids}{more}. Ask for the one meant by \
                     its whole id",
                    self.here
                );
                Holding::Many(found, named)
            }
        }
    }
}
