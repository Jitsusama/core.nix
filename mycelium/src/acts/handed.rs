//! The file an act hands its asker, where its machine's row says it
//! hands one (`hands`): the folder its run is given, the line its
//! program names the file on, and whether the file lies there as
//! named.
//!
//! An act answers in what it writes, which crosses a link a line at
//! a time, so it can't answer in a file of any size. A row that says
//! `hands` has its run given a folder of its own, named whole in the
//! one variable such a run has ([`HANDS`]). The program leaves one
//! file there and names it on the last line it writes to its
//! standard output, one JSON object ([`Named`]); the node sends that
//! file to the machine that asked the act, by the bulk road
//! ([`crate::bulk::sends::Sends::hand`]). The folder is the run's
//! alone and goes, with all in it, once the send is over or nothing
//! is sent ([`Left`]).

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use serde::Deserialize;
use sha2::Digest as _;

use crate::bulk::ground::{Folder, Unopened};
use crate::bulk::lines::{hex, is_name, is_sum};

/// The variable the run of an act that hands a file is given, the
/// only one it has: the folder it leaves the file in, by its whole
/// path.
pub const HANDS: &str = "MYCELIUM_ACT_HANDS";

/// The folder, within the node's own state, each such run's folder
/// lies in.
const FOLDER: &str = "handed";

/// The most of the last line a run writes that is kept: one line of
/// a bulk stream's own length holds every name and sum there is.
const LINE_MOST: usize = crate::bulk::LINE_MOST;

/// The most of an error's own words said of a file that couldn't
/// be read, as a bulk stream's refusal says one.
const WHY_MOST: usize = 60;

/// How much of a file is hashed at once.
const HASHED_AT_ONCE: usize = 1024 * 1024;

/// The folders this process's runs hold, so none of them is taken
/// for one a node that ended left.
static HELD: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// How many folders this process has made, so each has a name of
/// its own.
static MADE: AtomicU64 = AtomicU64::new(0);

/// The folder one run leaves its file in, until this is dropped:
/// then it goes, with all in it.
#[derive(Debug)]
pub struct Left(PathBuf);

impl Left {
    /// A folder of its own for one run, under the node's `state`,
    /// which the node's account alone reads and writes. Every folder
    /// there that no run of this process holds is taken away first:
    /// what a node that ended with no time to take them away left.
    ///
    /// # Errors
    ///
    /// As the folder can't be made.
    pub fn under(state: &Path) -> io::Result<Self> {
        let all = state.join(FOLDER);
        let mut private = fs::DirBuilder::new();
        private.recursive(true).mode(0o700).create(&all)?;
        let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        for one in fs::read_dir(&all)? {
            let path = one?.path();
            if !held.contains(&path) {
                // One that stays is tried again as the next is made.
                let _ = fs::remove_dir_all(&path);
            }
        }
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let folder = all.join(format!("{}.{made}", std::process::id()));
        private.recursive(false).create(&folder)?;
        held.insert(folder.clone());
        Ok(Self(folder))
    }

    /// The folder, by its whole path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Left {
    fn drop(&mut self) {
        let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        held.remove(&self.0);
        // One that stays is taken away as the next is made.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The last line a run wrote to its standard output, kept as what
/// it writes is handed on: the last that holds anything, whether or
/// not a newline ends it.
#[derive(Debug, Default)]
pub struct Last {
    /// The last whole line that held anything.
    whole: Vec<u8>,
    /// The line being written.
    now: Vec<u8>,
}

impl Last {
    /// Notes `bytes`, which the run wrote next.
    pub fn heard(&mut self, bytes: &[u8]) {
        for byte in bytes {
            if *byte == b'\n' {
                if !self.now.is_empty() {
                    self.whole = std::mem::take(&mut self.now);
                }
            } else if self.now.len() <= LINE_MOST {
                // One byte past the most is kept, so a line too long
                // reads as none and never as its own beginning.
                self.now.push(*byte);
            }
        }
    }

    /// The line, once the run has ended.
    #[must_use]
    pub fn line(self) -> Vec<u8> {
        if self.now.is_empty() {
            self.whole
        } else {
            self.now
        }
    }
}

/// The file a run names as the one it hands: the keys of its last
/// line this reads, any other read past.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Named {
    /// The file, a bare name in the run's folder.
    pub file: String,
    /// How many bytes it holds.
    pub bytes: u64,
    /// Its SHA-256, in lower-case hex.
    pub sha256: String,
}

impl Named {
    /// The file `line` names, where it is one JSON object of
    /// [`LINE_MOST`] bytes at the most whose `file` is a plain name,
    /// as a bulk stream names a session, and whose `sha256` is
    /// shaped as one.
    #[must_use]
    pub fn read(line: &[u8]) -> Option<Self> {
        let named: Self = (line.len() <= LINE_MOST)
            .then(|| serde_json::from_slice(line).ok())
            .flatten()?;
        (is_name(&named.file) && is_sum(&named.sha256)).then_some(named)
    }

    /// Whether the file lies in `folder` as named: a plain file of
    /// one name, opened through no link, that holds those bytes and
    /// hashes to that sum.
    ///
    /// # Errors
    ///
    /// What is unlike, as the words that say why nothing was sent
    /// hold it.
    pub fn lies(&self, folder: &Path) -> Result<(), String> {
        let unread = |error: io::Error| {
            let why = crate::bulk::refusals::short(&error.to_string(), WHY_MOST);
            format!("it couldn't be read ({why})")
        };
        let opened = Folder::at(folder)
            .map_err(Unopened::from)
            .and_then(|folder| folder.file(&self.file));
        let mut file = match opened {
            Ok(file) => file,
            Err(Unopened::Failed(error)) => return Err(unread(error)),
            Err(Unopened::Missing) => {
                return Err("the folder of its run holds no such file".to_owned());
            }
            Err(Unopened::Link | Unopened::Other) => {
                return Err("it is no plain file".to_owned());
            }
        };
        let held = file.metadata().map_err(unread)?;
        if held.nlink() != 1 {
            return Err("it bears another name as well".to_owned());
        }
        if held.len() != self.bytes {
            return Err(format!(
                "it holds {} bytes where the act's line says {}",
                held.len(),
                self.bytes
            ));
        }
        let mut sum = sha2::Sha256::new();
        let mut piece = vec![0; HASHED_AT_ONCE];
        loop {
            let read = file.read(&mut piece).map_err(unread)?;
            if read == 0 {
                break;
            }
            sum.update(&piece[..read]);
        }
        if hex(&sum.finalize()) == self.sha256 {
            Ok(())
        } else {
            Err("it hashes to another sum than the act's line says".to_owned())
        }
    }
}
