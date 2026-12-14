//! A quest as the node that holds it answers an ask for it, and who
//! asked for it over a link.

use serde::{Deserialize, Serialize};

use super::{Cells, Open};

/// One quest, and one document of it where one was asked for, as the
/// node whose store holds it answers an ask for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hypha {
    /// The quest's record, as the node's index holds it: its hypha.
    pub record: serde_json::Value,
    /// The document asked for, or why it stays where it is; none where
    /// the record alone was asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
}

/// Who asked for a quest over a link, as the end of that link says to
/// its own node: words for the node's log alone, which nothing weighs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskedBy {
    /// The machine at the link's other end, whose node asked.
    pub machine: String,
    /// Who asked that machine's node, in its words.
    pub by: String,
}

/// A document asked of the node that holds it, or a view asked for by
/// its word where a document's name would stand ([`super::View`]). A later
/// build may answer a kind this one doesn't know, a view of its own
/// say, which this one reads as [`Document::Otherwise`] rather than
/// failing to read the answer: a link's end that can't read a frame
/// ends its link there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Document {
    /// What it says, whole and never cut.
    Said(String),
    /// It isn't sent, and why.
    Kept(Kept),
    /// The quest's open view ([`super::OPEN`]).
    Open(Box<Open>),
    /// The open view of a cell, or of a machine's ([`super::CELL`],
    /// [`super::CELLS`]).
    Cells(Box<Cells>),
    /// Of a kind this reader doesn't know, and nothing of what it said.
    Otherwise,
}

impl<'de> Deserialize<'de> for Document {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        /// The kinds this build reads, as they are written.
        #[derive(Deserialize)]
        enum Known {
            Said(String),
            Kept(Kept),
            Open(Box<Open>),
            Cells(Box<Cells>),
        }
        let said = serde_json::Value::deserialize(said)?;
        // A kind is written as its name alone, or as its name over
        // what it holds.
        let kind = match &said {
            serde_json::Value::String(kind) => Some(kind.as_str()),
            serde_json::Value::Object(held) if held.len() == 1 => {
                held.keys().next().map(String::as_str)
            }
            _ => None,
        };
        if kind.is_some_and(|kind| !matches!(kind, "Said" | "Kept" | "Open" | "Cells")) {
            return Ok(Self::Otherwise);
        }
        // One it knows whose body it can't read fails, as it did.
        Ok(
            match serde_json::from_value(said).map_err(serde::de::Error::custom)? {
                Known::Said(text) => Self::Said(text),
                Known::Kept(why) => Self::Kept(why),
                Known::Open(view) => Self::Open(view),
                Known::Cells(view) => Self::Cells(view),
            },
        )
    }
}

/// Why a document stays on the node that holds it. A later node may
/// give a reason this one doesn't know, which it reads as
/// [`Kept::Otherwise`] rather than failing to read the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kept {
    /// Its quest is marked to keep its documents home.
    Home,
    /// It holds something shaped like a token, by its name or its text.
    Token,
    /// It is longer than an answer may be.
    Long,
    /// For a reason this reader doesn't know.
    #[serde(other)]
    Otherwise,
}
