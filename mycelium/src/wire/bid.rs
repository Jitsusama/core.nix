//! What the person bids on a change, as a surface asks the node to
//! keep it.

use serde::{Deserialize, Deserializer, Serialize};

use crate::record::bidding::Mode;

/// What the person bids of a post in their name on one change, for
/// [`super::Request::Bid`], as the surface they bid at asks it. It
/// names no person and no instant: the node that proves the surface
/// writes its person and stamps its own clock, and answers the
/// bidding as it keeps it ([`super::Response::Bidding`]).
///
/// The socket reads any text in `change`, `by` and `surface`. The
/// node refuses a change that isn't 1 to 300 letters or that holds a
/// letter that doesn't show or a blank at either end, a `by` that
/// isn't 1 to 64 letters or that holds such a letter or blank, and a
/// surface that isn't one word of lowercase letters, 32 at most, or
/// that it can't prove asks it. It reads any text in `showing` too,
/// where one is said, and the node refuses one that isn't exactly 64
/// lowercase hex letters. A node that knows no such ask refuses it
/// whole, as any it can't read, and so does one from before `showing`
/// a bid that names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bid {
    /// The change, by its address as the review tools name it, whole
    /// and as the row the person bid on gave it.
    pub change: String,
    /// Whether to post in their name, to show the review done and
    /// hold it for one act of theirs, or to decline.
    pub mode: Mode,
    /// What the person did to bid it, in one word, such as `press`.
    pub by: String,
    /// Which of the person's surfaces asks it, in one word, such as
    /// `launcher`.
    pub surface: String,
    /// The showing the press was made on, where the surface names
    /// one: the sum its harness made of what the row showed. Left
    /// out, the bid names none, and the bidding kept says none.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "text"
    )]
    pub showing: Option<String>,
}

/// A word that is said, where it is text: one said as nothing is no
/// ask, never a word left out.
fn text<'de, D: Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    String::deserialize(said).map(Some)
}

/// A bidding a link heard from the machine at its other end, for
/// [`super::Request::Bidden`], as the link's end hands it to its node:
/// answered the bidding the node then holds for that change and person
/// ([`super::Response::Bidding`]), which is this one where it was bid
/// later than the one held. The node takes it only from its own
/// process, where it keeps its links, and from the end of its link
/// with the machine that made it.
///
/// The socket reads any text in `from`, and the node refuses one that
/// is no machine's name. The socket reads anything in `bidding`. The
/// node reads it as a bidding, so one a later node writes in a shape
/// this one doesn't know is refused saying so, never as an ask that
/// can't be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bidden {
    /// The machine at the other end of the link that heard it.
    pub from: String,
    /// The bidding as that machine told it.
    #[serde(deserialize_with = "super::words::word")]
    pub bidding: serde_json::Value,
}
