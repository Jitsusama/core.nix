//! The words an end is refused in where the asker is neither the
//! session the hold runs nor the cell that started it, or is its
//! starter by a book that can't say so of a hold two sessions claim.
//!
//! A hold is ended by the person, by the session that runs in it or by
//! the cell this node's book names its starter ([`Shared::end`]). No
//! other session ends one, whatever it leads or says of itself, and a
//! starter's end passes to nobody once that starter has ended. Nor
//! does the book's starter end a hold more than one session claims,
//! since the book can't say which of them it started. Each refusal
//! names its machine first and ends on what the asker can do now: tell
//! the hold's session to end its own, or end the hypha, whose end ends
//! its holds.

use super::Shared;
use crate::hold::end::Orphaned;
use crate::record::Session;
use crate::store::Store;
use crate::wire::Reply;

/// What a refusal here ends on.
const INSTEAD: &str = "or end the hypha, whose end ends its holds; the person ends it too";

/// The most letters of a hold's id or of an address a refusal says
/// where the asker wrote them. No hold this node makes is longer; an
/// address may be, and is said by its first eight, so that a refusal
/// stays short whatever was written.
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

/// Why `machine` doesn't end `held` for the cell `address`, which its
/// book names the starter of a hold more than one session claims.
fn shared(machine: &str, held: &str, address: &str) -> String {
    format!(
        "{machine}'s node's book can't say which of the sessions that claim {held} {address} \
         started: tell the one that runs in it to end its own, {INSTEAD}"
    )
}

/// `word` as a refusal says one the asker wrote: cut, and then escaped,
/// so that what is said never ends on half an escape.
fn said_of(word: &str) -> String {
    let cut = word.chars().take(SAID_OF_A_WORD);
    cut.flat_map(char::escape_debug).collect()
}

impl<S: Store> Shared<S> {
    /// Whether the session `address`, which doesn't run in `held`, held
    /// here, ends it as its starter, and else why not, in the words it
    /// is refused in, the log saying which. The book is read once: what
    /// it names this cell, and what it names of a hold one of
    /// `sessions` alone claims ([`Self::started_here`]), are of one
    /// reading. A cell it names the starter of a hold two of them claim
    /// is told so, and the log names the claimants; any other cell is
    /// told it is neither the hold's session nor its starter.
    pub(super) fn ends_as_starter(
        &self,
        held: &str,
        address: &str,
        sessions: &[Session],
    ) -> Result<(), String> {
        let booked = self.starts.starters();
        let named = booked.of(&self.machine, held);
        if !named.is_some_and(|starter| starter.eq_ignore_ascii_case(address)) {
            said!("{address} asked to end {held:?}, refused: it neither runs in it nor started it");
            return Err(neither(&self.machine, held, address));
        }
        let alone = booked.clone().but_shared(super::claims(sessions));
        if alone.of(&self.machine, held).is_none() {
            said!(
                "{address} asked to end {held:?}, refused: {}, so this node's book can't say \
                 which of them it started",
                super::claimants(sessions, &self.machine, held)
            );
            return Err(shared(&self.machine, held, address));
        }
        Ok(())
    }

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
