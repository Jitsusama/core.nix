//! Where a link reads a quest from on this machine, for a look
//! that has asked already whether the quest ended here.

use super::{Exchange, Ledger};
use crate::share::tree::Quest;

impl Exchange {
    /// Where this machine keeps quest `id` ([`Self::quest`]), for a
    /// look that has asked already whether it has `ended` here.
    pub(super) fn quest_as(&self, id: &str, ledger: &Ledger, ended: bool) -> Quest {
        let quest = self.places.quest_as(id, ledger, ended);
        if self.whole(id, ledger) {
            quest
        } else {
            quest.readme_alone()
        }
    }
}
