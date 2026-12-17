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
//!
//! It is served wherever the sentence is and nowhere else, so a
//! record with the sentence and no kind is a daemon's from before
//! it. The word is read from the sentence the keep holds, which is
//! this daemon's own constant for every kind but `node`, so it needs
//! no field of its own in the file and stands past a start. A why of
//! the daemon's own that names no word here reads as `node`: give
//! each new one its word.

use super::{ended, let_go};

/// The one word for the kind of `why`, a sentence an answer was let
/// go for as the keep holds it.
pub(super) fn by(why: &str) -> &'static str {
    match why {
        let_go::REWORDED => "reworded",
        let_go::OLD_YES => "aged",
        let_go::RAISED_ANEW => "raised",
        ended::ENDED => "ended",
        _ => "node",
    }
}
