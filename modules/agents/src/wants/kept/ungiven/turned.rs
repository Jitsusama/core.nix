//! The record of an answer its session turned back where no ask is
//! kept to say so.
//!
//! A session may lower its ask and only then read the person's
//! answer to it and take nothing of it. The ask left as answered
//! and taken, so they believe it given, and only the journal knew
//! otherwise (`turned.rs`, `turned/parted.rs`). It reached nobody
//! as surely as one let go, so it stands as a record of the same
//! kind, for them to read and clear (DM2UB0, 2026-12-18).
//!
//! It says the sentence a row says of a turning back
//! (`Stood::turned_why`) and no word of that why's kind
//! (`answerRefusedBy`): a record's row has one act, to clear it, and
//! the word `turned` gives a row the key that sends their words
//! again (`let_by.rs`).
//!
//! What it doesn't do, each known:
//! - Its session's own why is not in it: that text is the session's,
//!   and a record has no part for it. The journal counts its
//!   letters.
//! - An answer steered at once is kept by nobody: its record says
//!   what they answered only while the daemon that was told it
//!   runs (`Kept::gave`), and after a start says who asked, what
//!   and when.

use serde_json::Value;

use super::super::Stood;
use super::super::let_go;
use super::{Said, Ungiven};

impl Ungiven {
    /// Keeps that the answer to `was`, an ask kept no more, was
    /// turned back by its session, as read at `now_ms`. An answer
    /// kept says itself when it was given and what it was; one
    /// steered at once is as `gave` says, when and what, each
    /// where known, else given then and saying nothing. Never as
    /// one that may have gone (`Stood::ungiven`): its session said
    /// it took nothing.
    pub(in super::super) fn made_turned(
        &self,
        was: &Stood,
        (gave_at, gave): (Option<i64>, Option<&Value>),
        now_ms: i64,
    ) {
        let mut made = was.ungiven(was.turned_why(), now_ms);
        made.why = let_go::said_why(was.turned_why());
        if was.answer.is_none() {
            let choices = was.record["answers"]["choices"].as_array();
            made.answered_at = gave_at.unwrap_or(now_ms);
            made.said = gave.and_then(|answer| Said::of(answer, choices));
        }
        self.laid(made);
    }
}
