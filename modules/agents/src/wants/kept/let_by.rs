//! The kind of why his answer was let go for, as one word beside the
//! sentence.
//!
//! An ask that stands again says why his answer could not be given
//! in a sentence for him to read (`answerRefused`, `let_go.rs`). What
//! his row offers him then differs by that why: words he gave to an
//! ask that changed since are his to read against what it asks now,
//! never to send with one key. A row's acts can't hang on a sentence
//! matched letter for letter in another program, so the ask bears
//! the why's kind too (`answerRefusedBy`), one word of a closed set:
//!
//! - `reworded`: what it asks changed after he answered.
//! - `aged`: his yes to a gate was more than twelve hours old.
//! - `raised`: the gate was raised again after his yes.
//! - `ended`: its session ended.
//! - `node`: the node refused it, in the node's own sentence or with
//!   none.
//! - `turned`: his answer reached its session, or one begun in its
//!   place, and that session took nothing of it (`turned.rs`). The
//!   ask is as he answered it, so this is no `reworded` and takes
//!   the key.
//! - `sent`: the node was handed it and nothing says it arrived.
//!
//! `sent` is the only one of the seven where nothing says whether
//! the answer reached its session, so it is no refusal. It is said
//! only on a record of an answer that reached nobody (`ungiven.rs`),
//! and only where the daemon did hand the answer to the node, never
//! of one lost with a daemon (KP0L6A, 2026-12-17). No ask stands
//! again for that why, so no row bears it; one that came to bear it
//! must not be given the key below, which could deliver his words
//! twice.
//!
//! A kind is said only where it is known. His row gives every kind
//! but `reworded` the one key that sends his words again, so a
//! sentence taken for the wrong kind could send words to a question
//! nothing proves they were typed to (DM2UB0, 2026-12-17): a
//! sentence that is none of this daemon's own bears no kind, and his
//! row then lays his words in for him to read. So a why added later
//! is safe until it is given its word here, not after.
//!
//! The daemon's own sentences are its constants, so their kind is
//! read from the sentence the keep holds and stands past a start
//! with no field of its own in the file. The node's sentence is free
//! text that no words tell from another's: it is known as the
//! node's only at the arm that takes the node's refusal
//! (`Kept::given`), which marks the handing so (`Handing`, held in
//! memory alone). Past a start a node's sentence read from the file
//! bears no kind, but where the node gave none: that reads as the
//! daemon's own «no reason was given».

use super::{ended, let_go, turned, ungiven};

/// The word for a why the node gave, known as the node's only where
/// its refusal was taken.
pub(super) const NODE: &str = "node";

/// The word for an answer that may have gone, which a shell reads on
/// its record in place of the sentence.
pub(super) const SENT: &str = "sent";

/// The one word for the kind of `why`, a sentence an answer was let
/// go for as the keep holds it, where it is one of this daemon's own
/// and so known; none for any other.
pub(super) fn by(why: &str) -> Option<&'static str> {
    match why {
        let_go::REWORDED => Some("reworded"),
        let_go::OLD_YES => Some("aged"),
        let_go::RAISED_ANEW => Some("raised"),
        ended::ENDED => Some("ended"),
        let_go::NO_REASON => Some(NODE),
        let_go::TURNED | turned::BY_NEW => Some("turned"),
        ungiven::MAY_HAVE_GONE => Some(SENT),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::ungiven::MAY_HAVE_GONE;
    use super::by;

    /// The why of an answer that may have gone has its word in the
    /// set, the one a record of it serves (`ungiven.rs`), so the
    /// set names every word said under the field and no second
    /// place says one (KP0L6A, 2026-12-17).
    #[test]
    fn an_answer_that_may_have_gone_has_the_sets_word_sent() {
        assert_eq!(
            by(MAY_HAVE_GONE),
            Some("sent"),
            "the why of an answer that may have gone bears another word than `sent`, or none"
        );
    }
}
