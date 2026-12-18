//! The placers whose lists an armed node believes, as root's file
//! names them: a stand-in that reads no file and names none, laid
//! with the cases.

use std::collections::BTreeMap;
use std::path::Path;

use super::armed::Armed;

/// How many machines a placer's list keeps at the most.
pub(super) const LISTS_MOST: usize = 256;

/// How many placers' machines the file names at the most.
pub(super) const PLACERS_MOST: usize = 8;

/// The placers' machines root's file names, each with how many
/// machines its list keeps at the most.
pub(super) type Placers = BTreeMap<String, usize>;

/// What the file that names the placers says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ListedBy {
    /// No file: it names no placer.
    Off,
    /// A file that isn't taken, and why.
    Untaken(String),
    /// The placers' machines it names.
    On(Placers),
}

/// What the file at `file` says as `owner`'s: nothing yet.
pub(super) fn listed_by_as(_file: &Path, _owner: u32) -> ListedBy {
    ListedBy::Off
}

/// What the arming file and this one say together: the arming
/// file's word alone yet.
pub(super) fn taken(armed: Armed, _said: ListedBy) -> (Armed, Placers) {
    (armed, Placers::new())
}
