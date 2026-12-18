//! The two asks a carry's hands put to their machine's node for a
//! session's scratch parts: the send of them to the machine carried
//! to, and how each part fares. The node sends them itself, by the
//! bulk road, so these hands hold nothing of a send but its answer.
//! How many parts a done file names they read themselves, of their
//! own handover, so a carry asks no send of a session that names
//! none.

use super::Through;
use crate::bulk::done::parts_said;
use crate::bulk::ground::Folder;
use crate::wire::{BulkAsked, BulkPart, Request, Response};

impl Through {
    /// What the node answers the bulk ask `ask` makes of `session`'s
    /// parts and the machine `to`: each part as it fares.
    ///
    /// # Errors
    ///
    /// The node's refusal, in its words; that it gave no answer; or
    /// what it answered where that is no answer to a bulk ask.
    pub(super) fn bulk_asked(
        &self,
        ask: fn(BulkAsked) -> Request,
        quest: &str,
        session: &str,
        to: &str,
    ) -> Result<Vec<BulkPart>, String> {
        let asked = BulkAsked {
            quest: quest.to_owned(),
            session: session.to_owned(),
            to: to.to_owned(),
            // A carry sends its done file's parts, and no pass ahead.
            pass: None,
        };
        match self.ask(&ask(asked))? {
            Response::BulkFared(fared) => Ok(fared.parts),
            other => Err(format!("the node answered {other:?} for a bulk ask")),
        }
    }

    /// How many scratch parts the done file of `session` in this
    /// machine's handover names, read as the node reads it for a
    /// send ([`parts_said`]): none where it names none, or isn't one
    /// to read.
    pub(super) fn parts_in_done(&self, session: &str) -> usize {
        let named = || {
            let here = self.handover.file_name()?.to_str()?;
            let quest = Folder::at(self.handover.parent()?.parent()?).ok()?;
            parts_said(&quest, here, session)
        };
        named().map_or(0, |parts| parts.len())
    }
}
