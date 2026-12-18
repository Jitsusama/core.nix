//! The file an act hands its asker, where its machine's row says it
//! hands one (`hands`): the folder its run is given, the line its
//! program names the file on, and whether the file lies there as
//! named.

use std::io;
use std::path::{Path, PathBuf};

/// The variable the run of an act that hands a file is given, the
/// only one it has: the folder it leaves the file in, by its whole
/// path.
pub const HANDS: &str = "MYCELIUM_ACT_HANDS";

/// The folder one run leaves its file in, until this is dropped:
/// then it goes, with all in it.
#[derive(Debug)]
pub struct Left(PathBuf);

impl Left {
    /// A folder of its own for one run, under the node's `state`.
    ///
    /// # Errors
    ///
    /// As the folder can't be made.
    pub fn under(state: &Path) -> io::Result<Self> {
        todo!("a run's folder under {}", state.display())
    }

    /// The folder, by its whole path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

/// The last line a run wrote to its standard output, kept as what
/// it writes is handed on.
#[derive(Debug, Default)]
pub struct Last;

impl Last {
    /// Notes `bytes`, which the run wrote next.
    pub fn heard(&mut self, bytes: &[u8]) {
        todo!("{} bytes more of what a run wrote", bytes.len())
    }

    /// The line, once the run has ended.
    #[must_use]
    pub fn line(self) -> Vec<u8> {
        todo!("the last line a run wrote")
    }
}

/// The file a run names as the one it hands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The file, a bare name in the run's folder.
    pub file: String,
    /// How many bytes it holds.
    pub bytes: u64,
    /// Its SHA-256, in lower-case hex.
    pub sha256: String,
}

impl Named {
    /// The file `line` names.
    #[must_use]
    pub fn read(line: &[u8]) -> Option<Self> {
        todo!("the file a line of {} bytes names", line.len())
    }

    /// Whether the file lies in `folder` as named.
    ///
    /// # Errors
    ///
    /// What is unlike.
    pub fn lies(&self, folder: &Path) -> Result<(), String> {
        todo!("whether {} lies in {}", self.file, folder.display())
    }
}
