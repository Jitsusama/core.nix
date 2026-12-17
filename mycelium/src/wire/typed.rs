//! What a session asking a start says the person typed to it, as a
//! start, its line and a sprout carry it, and how that is read.

use serde::{Deserialize, Serialize};

use super::words::Word;
use super::{Keys, OrNone, once, text};

/// Whether `said` is a SHA-256 as these words write one: 64 lowercase
/// hex digits.
pub(super) fn is_a_hash(said: &str) -> bool {
    said.len() == HASH_DIGITS
        && said
            .bytes()
            .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
}

/// How many hex digits a SHA-256 is written in.
const HASH_DIGITS: usize = 64;

/// What a session asking a start says the person typed to it, which
/// the start comes of: `{"line": HASH, "at": MILLISECONDS, "changes":
/// [CHANGE, ...]}`. `line` is the SHA-256 of the typed line, in 64
/// lowercase hex digits; `at` is when it was typed; `changes` are the
/// changes its harness read out of that line, each as it names one,
/// which no node reads. It is that session's word alone: a node
/// carries it beside its own reading of the asking hold ([`super::Asker`])
/// and judges nothing by it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Typed {
    /// The hash of the line typed.
    pub line: String,
    /// When it was typed, in milliseconds since the epoch.
    pub at: i64,
    /// The changes read out of it.
    pub changes: Vec<String>,
}

impl Typed {
    /// The most changes one names.
    pub const CHANGES_MOST: usize = 8;
    /// The most bytes one change is named in.
    pub const CHANGE_MOST: usize = 512;

    /// It where it could be so: a line hashed to 64 lowercase hex
    /// digits, typed at no time before the epoch, naming one change
    /// to [`Self::CHANGES_MOST`], each in one byte to
    /// [`Self::CHANGE_MOST`].
    #[must_use]
    pub fn fit(self) -> Option<Self> {
        let named = |change: &String| (1..=Self::CHANGE_MOST).contains(&change.len());
        let bounded = (1..=Self::CHANGES_MOST).contains(&self.changes.len());
        (is_a_hash(&self.line) && self.at >= 0 && bounded && self.changes.iter().all(named))
            .then_some(self)
    }

    /// What an ask says was typed: none where it says nothing, and
    /// none too where what it says isn't one as this build writes it
    /// ([`Self::fit`]) or says a word of its own twice, so that costs
    /// the ask this word alone and never the start. A key this build
    /// doesn't know is passed over.
    ///
    /// # Errors
    ///
    /// Only where what is said is held by no read at all, as
    /// [`super::Maker::or_none`] says.
    pub fn or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Self>, D::Error> {
        Ok(said
            .deserialize_any(OrNone::<TypedSaid>::default())?
            .and_then(Self::fit))
    }
}

/// What is said typed, read as [`Typed::or_none`] reads it.
pub(super) struct SaidTyped(pub(super) Option<Typed>);

impl<'de> Deserialize<'de> for SaidTyped {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        Typed::or_none(said).map(Self)
    }
}

/// What is said typed ([`Typed::or_none`]): one where `line`, `at` and
/// `changes` are each said once, as text, a whole number and a list
/// of text.
#[derive(Default)]
struct TypedSaid {
    line: Vec<Option<String>>,
    at: Vec<Option<i64>>,
    changes: Vec<Option<Vec<String>>>,
}

impl Keys for TypedSaid {
    type Made = Typed;
    const WHAT: &'static str = "what was typed";

    fn key<'de, A: serde::de::MapAccess<'de>>(
        &mut self,
        key: &str,
        said: &mut A,
    ) -> Result<(), A::Error> {
        let Word(value) = said.next_value()?;
        match key {
            "line" => self.line.push(text(value)),
            "at" => self.at.push(value.as_i64()),
            "changes" => self.changes.push(match value {
                serde_json::Value::Array(changes) => changes.into_iter().map(text).collect(),
                _ => None,
            }),
            _ => {}
        }
        Ok(())
    }

    fn made(self) -> Option<Typed> {
        Some(Typed {
            line: once(self.line)?,
            at: once(self.at)?,
            changes: once(self.changes)?,
        })
    }
}
