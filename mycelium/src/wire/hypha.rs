//! A quest as a node is asked for it and as the node that holds it
//! answers, and who asked for it over a link; where a node keeps the hyphae it shares;
//! and the hyphae a node took up from the workers that began them,
//! as it answers whoever asks for them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::{Cells, Open};

/// One quest, and one document of it where one was asked for, as the
/// node whose store holds it answers an ask for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hypha {
    /// The quest's record, as the node's index holds it: its hypha.
    #[serde(deserialize_with = "super::words::word")]
    pub record: serde_json::Value,
    /// The document asked for, or why it stays where it is; none where
    /// the record alone was asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
}

/// One hypha as a machine beside the node answered it, said at the
/// node's own socket to a session in a hold there: what that machine
/// answered, and `from`, the machine, by the name the link that
/// answered knows it by. It is written as a hypha the node holds is,
/// with `from` beside the record, and never read back: where an
/// answer came from is the word of the node that asked for it, and
/// no line's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HyphaFrom {
    #[serde(flatten)]
    hypha: Hypha,
    from: String,
}

impl super::Response {
    /// What a node's own socket says of `hypha`, which the machine
    /// `from` answered for it ([`HyphaFrom`]).
    #[must_use]
    pub fn hypha_from(hypha: Hypha, from: String) -> Self {
        Self::HyphaFrom(Box::new(HyphaFrom { hypha, from }))
    }
}

/// What a refusal of a piece ends with wherever it is said, at a node's
/// socket, a worker socket or over a link: the ask that begins the read
/// again, by which a reader putting pieces together knows to.
pub const FROM_ITS_START: &str = "ask again with `begins` 0 and no `hash`";

/// One piece of a document too long for one answer, as the node that
/// holds it answers [`HyphaPiece`]: pieces that each begin where the
/// one before ended, under one `hash`, are the text whole once they
/// reach `of`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piece {
    /// The text from `begins` on, as much as one answer holds.
    pub text: String,
    /// How many bytes into the whole text this piece begins.
    pub begins: u64,
    /// How many bytes the whole text is.
    pub of: u64,
    /// A hash of the whole text and no time: two pieces that say one
    /// hash are of one text, and it says nothing of which text is
    /// newer.
    pub hash: String,
}

/// An ask for one piece of one document of a quest
/// ([`super::Request::HyphaPiece`]). The first piece is asked with
/// `begins` 0 and no `hash`; each after it says where the one before
/// ended and the `hash` the first gave, and is refused where the
/// document hashes otherwise by then.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HyphaPiece {
    /// The quest's id.
    pub quest: String,
    /// The document's name, as the hypha's `documents` name it.
    pub document: String,
    /// How many bytes into the text the piece asked for begins.
    pub begins: u64,
    /// The hash the first piece gave; left out by an ask for the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    /// Who asked, as the link's end handing on another machine's ask
    /// says, read and logged as [`super::Request::Hypha`]'s is.
    #[serde(
        default,
        deserialize_with = "asked_by",
        skip_serializing_if = "Option::is_none"
    )]
    pub asked_by: Option<AskedBy>,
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

/// Reads who asked ([`AskedBy`]), or nobody where it is said as JSON
/// of a shape this build doesn't read: it is for the log alone, so an
/// ask is never refused for its shape.
fn asked_by<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<AskedBy>, D::Error> {
    let said = crate::heard::word(said)?;
    Ok(serde_json::from_value(said).ok())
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
    /// One piece of it, asked for by [`super::Request::HyphaPiece`].
    Piece(Piece),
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
            Piece(Piece),
        }
        let said = crate::heard::word(said)?;
        // A kind is written as its name alone, or as its name over
        // what it holds.
        let kind = match &said {
            serde_json::Value::String(kind) => Some(kind.as_str()),
            serde_json::Value::Object(held) if held.len() == 1 => {
                held.keys().next().map(String::as_str)
            }
            _ => None,
        };
        if kind.is_some_and(|kind| !matches!(kind, "Said" | "Kept" | "Open" | "Cells" | "Piece")) {
            return Ok(Self::Otherwise);
        }
        // One it knows whose body it can't read fails, as it did.
        Ok(
            match serde_json::from_value(said).map_err(serde::de::Error::custom)? {
                Known::Said(text) => Self::Said(text),
                Known::Kept(why) => Self::Kept(why),
                Known::Open(view) => Self::Open(view),
                Known::Cells(view) => Self::Cells(view),
                Known::Piece(piece) => Self::Piece(piece),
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

/// Where a node keeps the quests it shares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shares {
    /// The quest store: a folder a quest.
    pub quests: PathBuf,
    /// The quests' scratch folders: one a quest, by its id.
    pub scratch: PathBuf,
    /// The account's home folder.
    pub home: PathBuf,
}

/// The hyphae a node took up from the workers that began them
/// ([`crate::wire::Request::TakenUp`]), by id. A hypha a worker's
/// session made stands on the machine that took it up as its README
/// says, whether any session works on it still or not, and nothing
/// in the hypha says which: this is what a reader that lists hyphae
/// tells one left behind by. The node judges none of them so. A
/// hypha it names none of is one it made itself or was given by a
/// person's act, and a later node may say more of each, which a
/// reader passes over.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakenUp {
    /// When the answer was made, in whole seconds: what the times in
    /// it are old by.
    pub made: String,
    /// Each hypha taken up whole, by its id; one whose taking up
    /// failed part way is not among them.
    pub quests: BTreeMap<String, Taken>,
}

/// One hypha a node took up from a worker that began it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taken {
    /// The worker that began it, by the name its link says.
    pub began_on: String,
    /// When the node took it up, in whole seconds.
    pub taken_up: String,
    /// When the node's ledger of it last moved, in whole seconds:
    /// the last time it or a machine it is shared with wrote in the
    /// hypha and the node heard. None where the node keeps no ledger
    /// of it, as of a hypha it shares no longer.
    pub last_write: Option<String>,
    /// The address of each session the node knows that names the
    /// hypha as the one it works on and lives or is parked, in
    /// order; none where no such session does. Always written, and
    /// read as none where a node says no word of it, as its last
    /// write is.
    #[serde(default)]
    pub named_by: Vec<String>,
}

/// One quest this node's store holds, and one document of it by the
/// name the quest's hypha lists it under, if one is named: answered
/// with [`super::Response::Hypha`], the quest's record and the document
/// whole or kept and why, and refused for a quest this node doesn't
/// hold or a document its hypha doesn't name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HyphaAsked {
    /// The quest's id.
    pub quest: String,
    /// The document's name, as the hypha's `documents` name it;
    /// none asks for the quest's record alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    /// Who asked, as the link's end handing the other machine's ask
    /// to this node says; absent where a client asks for itself.
    /// It is logged with the ask where the node takes its asker
    /// for a link's end, and decides nothing: said once, as JSON
    /// of any shape but its own, it is read as absent, never as
    /// an ask that can't be read.
    #[serde(
        default,
        deserialize_with = "asked_by",
        skip_serializing_if = "Option::is_none"
    )]
    pub asked_by: Option<AskedBy>,
}
