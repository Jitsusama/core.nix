//! What the person arranges with an author, as a surface asks the
//! node to keep it, and as a link's end hands its node one another
//! machine told.

use serde::{Deserialize, Serialize};

use crate::record::arrangement::{Mode, State};

/// What the person arranges with one author for one repository of a
/// host, for [`super::Request::Arrange`], as the surface they arrange
/// it at asks it. It names no person and no instant: the node that
/// proves the surface writes its person and stamps its own clock, and
/// answers the arrangement as it keeps it
/// ([`super::Response::Arrangement`]).
///
/// The socket reads any text in the names, the paths, `by` and
/// `surface`. The node refuses a name or a path an arrangement doesn't
/// hold, a `by` that isn't 1 to 64 letters, and a surface that isn't
/// one word of lowercase letters, 32 at most, or that it can't prove
/// asks it. A node that knows no such ask refuses it whole, as any it
/// can't read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arrange {
    /// The host the author asks on, by its name.
    pub host: String,
    /// The author's login on that host.
    pub author: String,
    /// The one repository it covers, as its host names it.
    pub repository: String,
    /// The paths it is narrowed to, each from the repository's top;
    /// empty for the whole repository.
    pub paths: Vec<String>,
    /// Whether to post in their name, or to show each review done and
    /// hold it for one act of theirs.
    pub mode: Mode,
    /// Whether it stands, or ends the one kept.
    pub state: State,
    /// What the person did to arrange it, in one word, such as `press`.
    pub by: String,
    /// Which of the person's surfaces asks it, in one word, such as
    /// `launcher`.
    pub surface: String,
}

/// An arrangement a link heard from the machine at its other end, for
/// [`super::Request::Arranged`], as the link's end hands it to its
/// node: answered the arrangement the node then holds by its key
/// ([`super::Response::Arrangement`]), which is this one, with `from`,
/// where it takes the place of the one held. The node takes it only
/// from its own process, where it keeps its links, and from the end
/// of its link with the machine that made it.
///
/// The socket reads any text in `from`, and the node refuses one that
/// is no machine's name. The socket reads anything in `arrangement`.
/// The node reads it as an arrangement, so one a later node writes in
/// a shape this one doesn't know is refused saying so, never as an
/// ask that can't be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arranged {
    /// The machine at the other end of the link that heard it.
    pub from: String,
    /// The arrangement as that machine told it.
    #[serde(deserialize_with = "crate::heard::word")]
    pub arrangement: serde_json::Value,
}
