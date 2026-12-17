//! A session a node keeps a line of, so that it comes back after
//! the machine starts again.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::declared::Kind;
use crate::record::{Begins, Cause};

/// A session a node keeps a line of, so that it comes back after a
/// boot, and how it stands now ([`super::Request::HoldsKept`]): what a hand
/// or a shell reads to know what a boot would bring back, and what
/// the boot before this one ended that is not back yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptHold {
    /// The session, by its own id.
    pub session: String,
    /// The address it goes by. Left out where it is `unkept` and
    /// stands in no hold, so none is known.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub address: String,
    /// The quest it said it is on, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quest: Option<String>,
    /// The hold it is in now, by the id `holds ID attach` takes: its
    /// line's own where it `stands`, the hold that holds it where it
    /// is `unkept`, and of one a boot ended the one hold here that
    /// names it and is no view, asked by its node or begun by
    /// another. Left out where none lies here, or more than one
    /// names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold: Option<String>,
    /// The hold a boot before this one ended it in. Left out where
    /// it `stands`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// The folder its hold's program started in.
    pub folder: PathBuf,
    /// Whether its hold was parked. Left out where it wasn't.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parked: bool,
    /// The boot its line was kept in. Left out where it is `unkept`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boot: Option<String>,
    /// What its line keeps of the node's last ask to begin it again,
    /// whole and as the line says it, with why it began nothing where
    /// it didn't. Left out where it was never asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "super::words::or_none")]
    pub again: Option<serde_json::Value>,
    /// How it stands, in one of five words: [`Self::STANDS`],
    /// [`Self::ASKED`], [`Self::WAITS`], [`Self::FAILED`] or
    /// [`Self::UNKEPT`]. A reader leaves alone one that says any
    /// other word, as a later build may.
    pub state: String,
    /// Who begins it again, of one a boot ended, as its row says
    /// it ([`crate::record::Returning::begins`]). Left out of any
    /// other.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::record::word_or_none"
    )]
    pub begins: Option<Begins>,
    /// Why no look of its node begins it, where a hand does.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::record::word_or_none"
    )]
    pub cause: Option<Cause>,
    /// The fence it ran in, said wherever `begins` is
    /// ([`crate::record::Returning::ran`]).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::record::word_or_none"
    )]
    pub ran: Option<Kind>,
}

impl KeptHold {
    /// It stands in its hold, in this boot.
    pub const STANDS: &'static str = "stands";
    /// A boot ended it and the node began it again in this one.
    pub const ASKED: &'static str = "asked";
    /// A boot ended it and the node has yet to begin it again: it
    /// isn't asked yet, or was refused for a cause that may pass and
    /// is asked again while this boot lasts.
    pub const WAITS: &'static str = "waits";
    /// A boot ended it and its start was refused for good in this
    /// boot, so nothing begins it again before the machine next
    /// boots.
    pub const FAILED: &'static str = "failed";
    /// A hold here holds it and the node keeps no line of that hold,
    /// so a boot would end it and nothing would begin it again.
    pub const UNKEPT: &'static str = "unkept";
}
