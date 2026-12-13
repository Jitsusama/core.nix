//! Whether a quest shared only as one above others is spent: none
//! left under it, here or at the other end, that may name it above.

use std::collections::BTreeSet;
use std::io;

use super::ended_here::unread;
use super::{Exchange, Ledgers, is_quest};

impl Exchange {
    /// Whether quest `id`, which this end shares, is spent as
    /// [`spent_above`](Self::spent_above) says, its ledger looked at only
    /// to read whether it is shared only for those under it.
    pub(super) fn spent_here(&self, ledgers: &Ledgers, id: &str) -> io::Result<bool> {
        let above = ledgers.look(id)?.above;
        self.spent(id, above, true)
    }

    /// Whether quest `id`, shared only as a quest above others if `above`,
    /// has none left under it: no quest shared in its own right, here or
    /// at the other end, may name it above, and the other end doesn't
    /// share it on its own. Quests shared only for those under them keep
    /// none, so parents naming each other can't keep each other.
    pub(super) fn spent_above(&self, id: &str, above: bool) -> io::Result<bool> {
        self.spent(id, above, false)
    }

    /// Whether quest `id` is spent ([`Self::spent_above`]), a quest
    /// here whose ledger is there and can't be read counting as one
    /// shared in its own right where a look is `passing` it by
    /// ([`above_here`]), and failing this as it did for any other
    /// asker: what is taken up of the other end's word is still
    /// refused while a ledger here can't say.
    fn spent(&self, id: &str, above: bool, passing: bool) -> io::Result<bool> {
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
                || (here.contains(quest) && !above_here(&ledgers, quest, passing)?);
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

/// Whether `quest`, which this machine shares, is shared here only as
/// a quest above others, as its ledger says. Where a look is
/// `passing` by a quest whose ledger is there and can't be read, that
/// one counts as shared in its own right, and its README as one that
/// hasn't come ([`Places::may_name_above`]): no look stops a quest
/// above as spent for a ledger that can't say.
///
/// [`Places::may_name_above`]: super::Places::may_name_above
fn above_here(ledgers: &Ledgers, quest: &str, passing: bool) -> io::Result<bool> {
    match ledgers.look(quest) {
        Ok(ledger) => Ok(ledger.above),
        Err(error) if passing && unread(quest, &error) => Ok(false),
        Err(error) => Err(error),
    }
}
