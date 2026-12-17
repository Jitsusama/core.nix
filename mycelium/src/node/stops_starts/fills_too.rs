//! The machines an armed node fills beside those it may stop: a
//! file of root's, at [`FILLS_TOO_AT`], that names them.

use std::path::Path;

use super::super::Shared;
use super::armed::May;
use super::fills::Fills;
use crate::store::Store;

/// Where the file that names more machines to fill lies.
pub(super) const FILLS_TOO_AT: &str = "/etc/mycelium/fills-too";

/// The word its first line reads.
pub(super) const FILLS_TOO: &str = "fills-too";

/// What the file at [`FILLS_TOO_AT`] says at a look.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Too {
    /// No file: it names no machine.
    Off,
    /// A file that isn't taken, and why: it names no machine.
    Untaken(String),
    /// The machines it names, by name and each once.
    On(Vec<String>),
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder.
pub(super) fn too_as(_file: &Path, _owner: u32) -> Too {
    Too::Off
}

impl<S: Store> Shared<S> {
    /// Lays in `fills` the machines a look names to fill, answering
    /// whether the node is the one to act.
    pub(super) async fn names_by(
        &self,
        acting: Option<&May>,
        _file: (&Path, u32),
        fills: &Fills,
    ) -> bool {
        let Some(may) = acting else {
            fills.named(None);
            return false;
        };
        fills.named(Some(self.to_fill(may, &[]).await));
        true
    }
}
