//! What a lender was handed, kept through its node's start: one file,
//! [`FILE`], in the folder its node serves its sockets in, within the
//! login's runtime folder. A node that starts again while no link
//! reaches the machine it borrows from would otherwise hold nothing,
//! and that machine can't hand it again, so its sessions' calls would
//! wait and be refused though nothing was taken back.
//!
//! The file holds the key, so it is written only where its folder is
//! kept in memory, as the system itself says of it, and is this
//! account's alone. Where that can't be told, nothing is written. Any
//! process of this account could write one that passes every check
//! here, so a lender keeps one only where nothing but its node runs as
//! this account ([`super::Lender::handed`]). It is read only as a lender is made, whole
//! or not at all: one that fails any check is removed, and the log says
//! which check, never what it held.

use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rustix::fs::{Mode, OFlags};
use serde::{Deserialize, Serialize};

use super::HANDED_APART_MOST;
use crate::lend::{Hands, Key};

/// The file's name.
const FILE: &str = "handed.json";

/// The folder it is in, within the login's runtime folder: the one a
/// node serves its sockets in.
const FOLDER: &str = "mycelium";

/// The most of the file that is read: far past what any lend comes to.
const MOST: u64 = 1 << 20;

/// What the file says.
#[derive(Serialize, Deserialize)]
struct Kept {
    /// What may be lent, as a lend file says it: read as the object
    /// the file holds ([`crate::heard::word`]), so a map of the name
    /// the library keeps for a word's text is that map, which is no
    /// lend, and never whatever lend the text under it would read as.
    #[serde(deserialize_with = "crate::heard::word")]
    lend: serde_json::Value,
    /// The key it came with.
    key: Key,
    /// When it was handed, in whole seconds since the epoch.
    handed: i64,
}

/// Where a lender keeps what it was handed.
pub(super) struct Keeps {
    /// The login's runtime folder.
    runtime: PathBuf,
    /// The folder the file is in, within it.
    folder: PathBuf,
}

impl Keeps {
    /// Where a lender whose login's runtime folder is `runtime` keeps
    /// what it was handed.
    pub(super) fn within(runtime: &Path) -> Self {
        Self {
            runtime: runtime.to_owned(),
            folder: runtime.join(FOLDER),
        }
    }

    /// The file.
    pub(super) fn file(&self) -> PathBuf {
        self.folder.join(FILE)
    }

    /// Keeps `hands`, handed at `handed`, in place of what was kept,
    /// whole: written beside the file and renamed over it, so nothing
    /// reads half of it. The tokens fed with a hand are never kept; its
    /// node wrote them where it was told to.
    ///
    /// # Errors
    ///
    /// Why it isn't kept: its folder isn't this account's alone, isn't
    /// kept in memory or can't be said to be, or can't be written to.
    /// What was kept before is removed then, since it is no longer what
    /// was handed last.
    pub(super) fn keep(&self, hands: &Hands, handed: i64) -> Result<(), String> {
        let kept = self.written(hands, handed);
        if kept.is_err() {
            self.forget();
        }
        kept
    }

    /// Writes the file, as [`Self::keep`] says.
    fn written(&self, hands: &Hands, handed: i64) -> Result<(), String> {
        // Asked of the runtime folder first, so no folder is made where
        // nothing will be kept.
        if !in_memory(&self.runtime) {
            return Err("its folder isn't kept in memory".to_owned());
        }
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.folder)
            .map_err(|error| format!("its folder can't be made: {error}"))?;
        self.folder_trusted()?;
        let kept = Kept {
            lend: hands.lend.clone(),
            key: hands.key.clone(),
            handed,
        };
        let text = serde_json::to_vec(&kept).map_err(|error| error.to_string())?;
        let writing = self.folder.join(format!(".{FILE}.{}", std::process::id()));
        // Anything left in the way by a write that died is another's to
        // have put there, so it is never written through.
        let _ = fs::remove_file(&writing);
        let written = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&writing)
            .and_then(|mut opened| io::Write::write_all(&mut opened, &text))
            .and_then(|()| fs::rename(&writing, self.file()));
        written.map_err(|error| {
            let _ = fs::remove_file(&writing);
            format!("it can't be written: {error}")
        })
    }

    /// Whether the folder may hold a key: a folder, never a link to
    /// one, of this account, closed to every other, and kept in memory.
    fn folder_trusted(&self) -> Result<(), String> {
        let folder = fs::symlink_metadata(&self.folder)
            .map_err(|error| format!("its folder can't be read: {error}"))?;
        if !folder.is_dir()
            || folder.uid() != rustix::process::geteuid().as_raw()
            || folder.mode() & 0o077 != 0
        {
            return Err("its folder is open to others".to_owned());
        }
        if !in_memory(&self.folder) {
            return Err("its folder isn't kept in memory".to_owned());
        }
        Ok(())
    }

    /// Removes what is kept, if anything is: the file itself, never
    /// what a link put in its place names.
    pub(super) fn forget(&self) {
        let _ = fs::remove_file(self.file());
    }

    /// What is kept at `now`, in whole seconds since the epoch, and how
    /// long ago it was handed: read whole, where every check of it
    /// holds. One that fails a check is removed and the log says which
    /// ([`Self::removed`]); where nothing is kept, nothing is said.
    pub(super) fn kept(&self, now: i64) -> Option<(Hands, Duration)> {
        match self.read(now) {
            Ok(kept) => kept,
            Err(why) => {
                self.removed(&why);
                None
            }
        }
    }

    /// Removes what is kept, unread or not held to, and says `why` in
    /// the log: which check it failed, never what it held.
    pub(super) fn removed(&self, why: &str) {
        self.forget();
        said!(
            "mycelium: what this machine was handed, kept in {}, is removed unread: {why}",
            self.file().display()
        );
    }

    /// Reads the file, as [`Self::kept`] says: none where there is none.
    fn read(&self, now: i64) -> Result<Option<(Hands, Duration)>, String> {
        // Never through a link, and never waiting on a pipe's writer;
        // judged by what was opened, so nothing put in its place between
        // judging and reading is read.
        let flags =
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        let opened = match rustix::fs::open(self.file(), flags, Mode::empty()) {
            Ok(opened) => fs::File::from(opened),
            Err(rustix::io::Errno::NOENT) => return Ok(None),
            Err(rustix::io::Errno::LOOP) => return Err("it is a link".to_owned()),
            Err(error) => return Err(format!("it can't be opened: {error}")),
        };
        let file = opened
            .metadata()
            .map_err(|error| format!("it can't be read: {error}"))?;
        if !file.is_file() {
            return Err("it is no plain file".to_owned());
        }
        self.folder_trusted()?;
        if file.uid() != rustix::process::geteuid().as_raw() {
            return Err("it is another account's".to_owned());
        }
        if file.mode() & 0o7777 != 0o600 {
            return Err(format!("its mode is {:o}, not 600", file.mode() & 0o7777));
        }
        let mut text = Vec::new();
        opened
            .take(MOST)
            .read_to_end(&mut text)
            .map_err(|error| format!("it can't be read: {error}"))?;
        // What it holds is never said, nor why it doesn't parse, which
        // could quote it.
        let Ok(kept) = serde_json::from_slice::<Kept>(&text) else {
            return Err("it doesn't read as what was handed".to_owned());
        };
        let Ok(ago) = u64::try_from(now.saturating_sub(kept.handed)) else {
            return Err("it says it was handed after now".to_owned());
        };
        let ago = Duration::from_secs(ago);
        if ago >= HANDED_APART_MOST {
            return Err("it was handed over a day ago".to_owned());
        }
        let hands = Hands {
            lend: kept.lend,
            key: kept.key,
            feeds: Vec::new(),
            would_feed: None,
        };
        Ok(Some((hands, ago)))
    }
}

/// Whether `folder` is kept in memory, as its filesystem says: a tmpfs
/// or a ramfs. Not where that can't be asked.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn in_memory(folder: &Path) -> bool {
    /// A tmpfs, as the kernel names it.
    const TMPFS: rustix::fs::FsWord = 0x0102_1994;
    /// A ramfs.
    const RAMFS: rustix::fs::FsWord = 0x8584_58f6;
    rustix::fs::statfs(folder).is_ok_and(|said| said.f_type == TMPFS || said.f_type == RAMFS)
}

/// Whether `folder` is kept in memory: never said on a system whose
/// folders don't say, so nothing is kept there.
#[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
fn in_memory(_folder: &Path) -> bool {
    false
}
