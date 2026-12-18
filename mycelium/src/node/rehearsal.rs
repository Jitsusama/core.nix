//! Which starts are rehearsals, as the node itself says it of them.
//!
//! A start may say its session is a rehearsal
//! ([`crate::wire::Start::rehearsal`]): a run of the true road by
//! which a session asks the person, whose asks must never show to
//! them. The word rides the carriage the word that nobody attends a
//! session rides ([`super`]), by every road that one goes and for
//! the same cause: a rehearsal starts others, and each would put to
//! the person what its starter may not. So nothing here decides
//! where the word goes; this says only what the book and a carry's
//! line keep of it, for each road in [`super`] to read beside its
//! own word.
//!
//! The book's line is the one place that says which session is a
//! rehearsal. A session says it of itself nowhere: one that could
//! would hide its own asks, and one that could unsay it would put a
//! rehearsal's asks to the person.

use serde_json::Value;

use super::Shared;
use crate::carry::kept;
use crate::store::Store;
use crate::wire::{Rehearsal, Start};

/// The word a carry's line, a hold's line and a session's row keep
/// where the session is a rehearsal, one of this node's own on a
/// carry's line ([`super::OWN_WORDS`]).
pub(in crate::node) const REHEARSAL: &str = "rehearsal";

/// Whether the carry's line `kept` says its session is a rehearsal.
pub(super) fn left_a_rehearsal(kept: &kept::Kept) -> bool {
    kept.line.get(REHEARSAL) == Some(&Value::Bool(true))
}

impl<S: Store> Shared<S> {
    /// Whether this node's book keeps the start of the hold `held`
    /// here as a rehearsal's, or, of a hold it keeps no line of yet,
    /// the hold's id was minted under that word
    /// ([`crate::node::starts::Starts::says`]).
    pub(in crate::node) fn kept_a_rehearsal(&self, held: &str) -> bool {
        self.starts.says(held, &self.machine).rehearsal
    }

    /// Has `asked` say its session is a rehearsal where this node
    /// knows so, as it has it say nobody attends its session
    /// ([`Self::says_unattended`]): where its asker runs in `from`,
    /// a hold this node's book keeps so, and where it is the arrival
    /// of a carry this node kept whose line, `left`, says so. The
    /// log says each start the node so marked, and by which. One
    /// that says the word already is left as it is.
    pub(super) fn says_a_rehearsal(
        &self,
        asked: &mut Start,
        from: Option<&str>,
        left: Option<&(String, kept::Kept)>,
    ) {
        if asked.rehearsal.said() {
            return;
        }
        if let Some(held) = from.filter(|held| self.kept_a_rehearsal(held)) {
            said!(
                "a start asked from the hold {} is kept as a rehearsal, as that hold is",
                held.escape_debug()
            );
            asked.rehearsal = Rehearsal::Said;
        } else if let Some((session, _)) = left.filter(|(_, kept)| left_a_rehearsal(kept)) {
            said!(
                "the arrival of {} is kept as a rehearsal, as its carry's line says",
                session.escape_debug()
            );
            asked.rehearsal = Rehearsal::Said;
        }
    }
}
