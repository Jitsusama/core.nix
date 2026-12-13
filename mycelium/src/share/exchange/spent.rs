//! Whether a quest shared only as one above others is spent: none
//! left under it, here or at the other end, that may name it above.

use std::collections::BTreeSet;
use std::io;

use super::{Exchange, Ledgers, is_quest};

impl Exchange {
    /// Whether quest `id`, which this end shares, is spent as
    /// [`spent_above`](Self::spent_above) says, its ledger looked at only
    /// to read whether it is shared only for those under it.
    pub(super) fn spent_here(&self, ledgers: &Ledgers, id: &str) -> io::Result<bool> {
        let above = ledgers.look(id)?.above;
        self.spent_above(id, above)
    }

    /// Whether quest `id`, shared only as a quest above others if `above`,
    /// has none left under it: no quest shared in its own right, here or
    /// at the other end, may name it above, and the other end doesn't
    /// share it on its own. Quests shared only for those under them keep
    /// none, so parents naming each other can't keep each other.
    pub(super) fn spent_above(&self, id: &str, above: bool) -> io::Result<bool> {
        let Some(theirs) = self.theirs.as_ref().filter(|_| above) else {
            return Ok(false);
        };
        if theirs.quests.contains(id) && !theirs.above.contains(id) {
            return Ok(false);
        }
        let ledgers = self.places.ledgers();
        let here: BTreeSet<String> = ledgers.quests()?.into_iter().collect();
        let shared: BTreeSet<String> = here.union(&theirs.quests).cloned().collect();
        for quest in shared
            .iter()
            .filter(|quest| *quest != id && is_quest(quest))
        {
            let own = (theirs.quests.contains(quest) && !theirs.above.contains(quest))
                || (here.contains(quest) && !ledgers.look(quest)?.above);
            if own && self.places.may_name_above(quest, id, &shared) {
                return Ok(false);
            }
        }
        // Nor is it spent while a gift that stands keeps it above the
        // quest given, whatever that quest's README names since: read
        // only once nothing else keeps it, so most looks read no gift.
        Ok(!self.places.kept_above(id))
    }
}
