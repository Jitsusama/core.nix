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
/// isn't 1 to 64 letters, and a surface that isn't one word of
/// lowercase letters, 32 at most, or that it can't prove asks it. A
/// node that knows no such ask refuses it whole, as any it can't read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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
}

impl<'de> Deserialize<'de> for Bid {
    fn deserialize<D: Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
        todo!()
    }
}
