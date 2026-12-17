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
//! - `turned`: his answer reached its session and the session took
//!   nothing of it (`turned.rs`). The ask is as he answered it, so
//!   this is no `reworded` and takes the key.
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

use super::{ended, let_go};

/// The word for a why the node gave, known as the node's only where
/// its refusal was taken.
pub(super) const NODE: &str = "node";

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
        let_go::TURNED => Some("turned"),
        _ => None,
    }
}
