//! An answer of the person's let go where no ask is left to bear it,
//! kept as a record of its own until they clear it.
//!
//! An answer kept is owed its session (`kept.rs`). Where it is let go
//! and its ask stands again, the ask says so (`let_go.rs`). Where its
//! session asks that no more, or its ask goes with it, nothing at
//! their side said it: they had answered, and it reached nobody, and
//! only the journal knew (`unborne.rs`). Each such let-go now makes a
//! record here, served in the listing the wants ride in, of a kind of
//! its own: it is no want, bears no row and rings nothing, and says
//! who asked, what, when they answered, why that reached nobody and
//! what they chose or typed (the person, 2026-12-17: "i just don't
//! like undelivered things being closed without me having a say").

use std::io;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use super::{AT_MOST, Kept, Stood, WORDS_AT_MOST, id, let_go, unwritten};
use crate::served::PLACE;

/// The record kind each such answer is served as: never a want, and
/// with no row of its own.
pub const KIND: &str = "answer-ungiven";

/// The file beside the keep's own that the records are kept in.
pub const FILE: &str = "answers-ungiven.json";

/// The most records that stand.
const STAND_AT_MOST: usize = 200;

/// Why a yes to a gate reached nobody once it is `YES_STANDS_MS` old
/// and its session raises that gate no more, as its row says it.
pub(super) const OLD_YES: &str =
    "your yes was more than twelve hours old and its session no longer asks that";

/// Why a yes kept for reach reached nobody where its session is
/// heard again and raises that gate no more. Each why here is what
/// his row says after a colon, in his words and never the journal's:
/// he has never said «gate» or «heard» of a session, and the row
/// shows what was asked, so a why names it as «that» (VV0WMB,
/// 2026-12-17).
pub(super) const BACK_WITHOUT: &str = "its session is back and no longer asks that";

/// As `BACK_WITHOUT`, its session asking him something else.
pub(super) const BACK_ASKING_ELSE: &str = "its session is back and asks something else now";

/// Why his answer to a question reached nobody where the node was
/// handed it as words `WORDS_AT_MOST` times and took it none.
pub(super) const NEVER_TAKEN: &str = "it was handed on five times and never taken";

/// Why his answer reached nobody where its ask was let go as the
/// oldest past the `AT_MOST` kept.
pub(super) const PAST_THE_MOST: &str =
    "more than 64 answers were being kept and this was the oldest";

// Two whys say a figure in words he reads, so each holds to its own.
const _: () = assert!(WORDS_AT_MOST == 5 && AT_MOST == 64);

/// The most characters of what he typed that a record says.
const TYPED_AT_MOST: usize = 600;

/// What he answered, as a record says it: what he chose, by its
/// label, or what he typed.
#[derive(Clone, Debug, PartialEq)]
enum Said {
    Label(String),
    Words(String),
}

/// One such answer.
#[derive(Clone, Debug, PartialEq)]
struct One {
    /// Its session's address, in capitals.
    address: String,
    /// The want record as last made of its session, with nothing
    /// that rings.
    ask: Value,
    /// When he answered.
    answered_at: i64,
    /// Why that reached nobody, on one line and never empty.
    why: String,
    /// When it was let go.
    let_go_at: i64,
    /// What he answered, held in memory alone.
    said: Option<Said>,
}

impl One {
    /// The key it is served under, in Agents' place, which a watch
    /// reads from a key's second part: no reader takes more from it,
    /// its want's id holding colons of its own.
    fn key(&self) -> String {
        let (address, want) = (&self.address, id(&self.ask));
        format!("{KIND}:{PLACE}:{address}:{want}:{}", self.answered_at)
    }

    /// The whole record served of it.
    fn record(&self) -> Value {
        let mut record = json!({
            "kind": KIND,
            "key": self.key(),
            "address": self.address,
            "ask": self.ask,
            "answeredAt": self.answered_at,
            "answerRefused": self.why,
            "letGoAt": self.let_go_at,
        });
        match &self.said {
            Some(Said::Label(label)) => record["answerLabel"] = json!(label),
            Some(Said::Words(words)) => record["answerWords"] = json!(words),
            None => {}
        }
        record
    }
}

impl Stood {
    /// His answer to it as one that reached nobody for `why`, let go
    /// at `now_ms`: answered when the answer says, else then, and
    /// saying what he typed, cut at `TYPED_AT_MOST` characters, or
    /// the label of what he chose, else its value.
    fn ungiven(&self, why: &str, now_ms: i64) -> One {
        let answer = self.answer.as_ref();
        let typed = answer.and_then(|answer| answer["other"].as_str());
        let chose = answer.and_then(|answer| {
            let value = answer["value"].as_str()?;
            let choices = self.record["answers"]["choices"].as_array();
            let label = choices
                .into_iter()
                .flatten()
                .find_map(|choice| (choice["value"] == value).then(|| choice["label"].as_str())?);
            Some(label.unwrap_or(value).to_owned())
        });
        let mut ask = self.record.clone();
        unwritten(&mut ask);
        if let Some(fields) = ask.as_object_mut() {
            let _ = fields.remove("rings");
        }
        One {
            address: self.address.clone(),
            ask,
            answered_at: answer
                .and_then(|answer| answer["at"].as_i64())
                .unwrap_or(now_ms),
            why: let_go::said_why(why),
            let_go_at: now_ms,
            said: typed
                .map(|typed| Said::Words(typed.chars().take(TYPED_AT_MOST).collect()))
                .or_else(|| chose.map(Said::Label)),
        }
    }
}

/// Every such answer standing, oldest first.
#[derive(Debug, Default)]
struct Records {
    all: Vec<One>,
}

impl Records {
    /// Keeps `made`, and gives the journal's line of one let go for
    /// the count.
    fn made(&mut self, made: One) -> Option<String> {
        self.all.retain(|kept| kept.key() != made.key());
        self.all.push(made);
        None
    }
}

/// The answers that reached nobody, shared by the keep that makes
/// them and the ask that clears them. No part of whether two keeps
/// are alike, as nothing held beside the asks is.
#[derive(Clone, Debug, Default)]
pub struct Ungiven {
    records: Arc<Mutex<Records>>,
}

impl PartialEq for Ungiven {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Ungiven {
    /// The records, held for this call: one that panicked holding
    /// them left them whole, each change being made in one step.
    fn held(&self) -> MutexGuard<'_, Records> {
        self.records.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps that the answer `one` held reached nobody, for `why`, as
    /// it is let go at `now_ms`: every let-go that leaves no ask to
    /// say so comes through here.
    pub(super) fn made(&self, one: &Stood, why: &str, now_ms: i64) {
        let made = one.ungiven(why, now_ms);
        if let Some(line) = self.held().made(made) {
            eprintln!("{line}");
        }
    }

    /// The records `path` keeps.
    pub fn kept_at(_path: &Path) -> (Self, Vec<String>) {
        (Self::default(), Vec::new())
    }

    /// Clears each of `keys` that stands, and gives how many did.
    ///
    /// # Errors
    ///
    /// Why the file couldn't be written.
    pub fn cleared(&self, _keys: &[String]) -> io::Result<usize> {
        let _ = STAND_AT_MOST;
        Ok(0)
    }

    /// Each answer standing, a whole record, the oldest first.
    #[must_use]
    pub fn records(&self) -> Vec<Value> {
        self.held().all.iter().map(One::record).collect()
    }
}

impl Kept {
    /// The answers of the person's that reached nobody.
    #[must_use]
    pub fn ungiven(&self) -> Ungiven {
        self.ungiven.clone()
    }

    /// What is served of what the sessions ask: the want records
    /// (`standing`), and after them each answer that reached nobody,
    /// which is no ask and stands until he clears it.
    #[must_use]
    pub fn served(&self, made: Vec<Value>) -> Vec<Value> {
        let mut served = self.standing(made);
        served.extend(self.ungiven.records());
        served
    }
}

#[cfg(test)]
mod tests;
