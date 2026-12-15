//! What the person arranges with an author, as a surface asks the
//! node to keep it.

use serde::{Deserialize, Deserializer, Serialize};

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
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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

impl<'de> Deserialize<'de> for Arrange {
    fn deserialize<D: Deserializer<'de>>(_: D) -> Result<Self, D::Error> {
        todo!()
    }
}
