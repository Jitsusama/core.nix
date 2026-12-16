//! The file that arms a node: which machines it may stop by its
//! look, laid by root where no session of the node's own user can
//! write, and read whole at each look. A stand-in: its types whole
//! and each function's body left to do.

use std::collections::BTreeMap;
use std::path::Path;

/// Where the file that arms a node lies.
pub(super) const ARMED_AT: &str = "/etc/mycelium/stops-and-starts";

/// The word its first line reads.
pub(super) const ARMED: &str = "armed";

/// What the file says of a machine the node's book of makes doesn't
/// hold, in a book line's place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Outside {
    /// Where it is, in its provider's own words.
    pub(super) place: String,
    /// Whom it was made for, as its provider knows them, whom the
    /// provider is told asks.
    pub(super) asker: String,
}

/// The machines a node may stop, by name, each with what the file
/// says of one its book doesn't hold.
pub(super) type May = BTreeMap<String, Option<Outside>>;

/// What the arming file says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Armed {
    /// No file: the node acts on nothing.
    Off,
    /// A file that isn't taken, or couldn't be read at this look,
    /// and why: the node acts on nothing.
    Untaken(String),
    /// The machines the node may stop, none where it names none.
    On(May),
}

/// What a node's log was last told of its arming, so it is told
/// once as that changes and not at each look.
#[derive(Debug, Default)]
pub(super) struct Arming {
    /// What it was told: the names it may stop, or why it may stop
    /// none; nothing while no file was there and nothing was said.
    told: Option<Result<May, String>>,
}

impl Arming {
    /// Takes what the arming file says at a look, answering the
    /// machines the node may stop, none where it isn't armed, and
    /// what its log is told where that differs from the look
    /// before.
    pub(super) fn take(&mut self, read: Armed) -> (Option<May>, Option<String>) {
        todo!()
    }
}

/// What the file at `file` says, taken only as root's.
pub(super) fn armed(file: &Path) -> Armed {
    todo!()
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder: root, but for a test, which can lay
/// nothing as root.
pub(super) fn armed_as(file: &Path, owner: u32) -> Armed {
    todo!()
}
