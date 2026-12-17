//! The words an end is refused in where the asker is neither the
//! session the hold runs nor the cell that started it.
//!
//! A hold is ended by the person, by the session that runs in it or by
//! the cell this node's book names its starter ([`Shared::end`]). No
//! other session ends one, whatever it leads or says of itself, and a
//! starter's end passes to nobody once that starter has ended. Each
//! refusal names its machine first and ends on what the asker can do
//! now: tell the hold's session to end its own, or end the hypha,
//! whose end ends its holds.

use super::Shared;
use crate::hold::end::Orphaned;
use crate::store::Store;
use crate::wire::Reply;

/// What a refusal here ends on.
const INSTEAD: &str = "or end the hypha, whose end ends its holds; the person ends it too";

/// The most letters of a hold's id or of an address a refusal says
/// where the asker wrote them: no hold this node makes and no address
/// is longer, and a refusal stays short whatever was written.
const SAID_OF_A_WORD: usize = 8;

/// What the node's own thread answers an end asked for a starter that
/// has ended, which is answered apart from it.
pub(super) const ORPHANS_BY: &str = "an end for an ended starter is answered by `end_orphan`";

/// Why `machine` doesn't end `held` for the session `address`, which
/// neither runs in it nor started it.
pub(super) fn neither(machine: &str, held: &str, address: &str) -> String {
    format!(
        "{machine} ends {held} for the session that runs in it or the cell that started it, \
         and {address} is neither: tell that session to end its own, {INSTEAD}"
    )
}

/// `word` as a refusal says one the asker wrote: escaped, and cut.
fn said_of(word: &str) -> String {
    word.escape_debug().take(SAID_OF_A_WORD).collect()
}

impl<S: Store> Shared<S> {
    /// Refuses the end of `held` that the node of `from` asks for the
    /// cell `orphaned` names as leading a starter that has ended. It is
    /// read as an ask of its own so that it is never taken for that
    /// starter's own end; nothing is read of the hold and no asker is
    /// judged, since nothing would be ended for any.
    pub(super) fn end_orphan(&self, held: &str, from: &str, orphaned: &Orphaned) -> Reply {
        said!("{from:?} asked to end {held:?} for {orphaned}, refused: an ended starter's end");
        Err(format!(
            "{} ends nothing for the orchestrator of a starter that has ended, so {} isn't \
             ended for {}: tell its session to end its own, {INSTEAD}",
            self.machine,
            said_of(held),
            said_of(&orphaned.ender),
        ))
    }
}
