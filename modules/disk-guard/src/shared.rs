//! The folders of a quest's scratch that mycelium shares between
//! machines, as its ledger names them.
//!
//! A quest at work on one machine is idle on every other sharing it, and a
//! shared folder there keeps the times its files were written where they
//! were made. On 6 December a laptop's guard, critically full, took three
//! such folders 12 hours unwritten; the share then took them from the
//! machine the quest worked on too, 2,560 files of a rehearsal's evidence
//! that nothing could rebuild. What a quest shares is the share's to keep
//! or take away, as it does once the quest has ended at both ends, so the
//! guard offers none of it.
//!
//! Each realm a machine joins has a node of its own, keeping its ledgers
//! in its own folder, and a quest any of them shares is shared. Mycelium
//! shares only a folder right in the scratch, never `tmp/`, build output
//! or a hidden one, so a ledger names each by its bare name, and a quest's
//! ledger and scratch are named by the same id. It writes a ledger beside
//! and renames it into place, so one is never read half written.

use serde::Deserialize;
use serde::de::IgnoredAny;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

/// What one quest's ledgers say it shares of its scratch.
#[derive(Debug, PartialEq, Eq)]
pub enum Shared {
    /// No ledger names the quest, or none names a folder.
    Nothing,
    /// These folders beside its `tmp/`, by name.
    These(BTreeSet<String>),
    /// A ledger is there but can't be read, so any folder may be shared.
    Unknown,
}

/// The part of a ledger the guard reads. Every ledger mycelium writes has
/// its `files`, each shared file's version, though they're skipped
/// unread: an object without them is not a ledger the guard knows, which
/// a ledger whose shape changed under a new mycelium would read as. An
/// empty `scratch` mycelium leaves out.
#[derive(Deserialize)]
struct Ledger {
    #[serde(rename = "files")]
    _files: IgnoredAny,
    #[serde(default)]
    scratch: BTreeSet<String>,
}

/// Where a quest's ledgers are, in each realm's folder of them, to be
/// asked again just before what the quest left goes: a pass can come
/// hours after its survey, and a folder shared meanwhile is the share's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledgers {
    /// Each realm's folder of ledgers.
    pub folders: Vec<PathBuf>,
    /// The quest, as its ledger and its workspace are named.
    pub quest: String,
}

impl Ledgers {
    /// What the quest shares now.
    #[must_use]
    pub fn read(&self) -> Shared {
        Shared::read_each(&self.folders, &self.quest)
    }
}

impl Shared {
    /// What the ledger for `quest` in `ledgers` names, each one a JSON file
    /// named for its quest. A ledger missing means nothing is shared, as on
    /// a machine the share never ran on; one there but unreadable, not a
    /// ledger at all, or naming a folder other than by its bare name means
    /// anything may be, since a folder kept costs only disk and one taken
    /// costs every machine's copy.
    #[must_use]
    pub fn read(ledgers: &Path, quest: &str) -> Self {
        // A ledger not there is a quest the share never took up on this
        // machine, which shares nothing; any other failure keeps it all.
        match fs::read(ledgers.join(format!("{quest}.json"))) {
            Err(error) if error.kind() == ErrorKind::NotFound => Shared::Nothing,
            Err(_) => Shared::Unknown,
            Ok(text) => match serde_json::from_slice::<Ledger>(&text) {
                Ok(ledger) => Shared::named(ledger.scratch),
                Err(_) => Shared::Unknown,
            },
        }
    }

    /// What a ledger naming the folders `scratch` shares.
    fn named(scratch: BTreeSet<String>) -> Shared {
        if scratch.is_empty() {
            Shared::Nothing
        } else if scratch.iter().all(|name| bare(name.as_str())) {
            Shared::These(scratch)
        } else {
            Shared::Unknown
        }
    }

    /// What the ledgers for `quest` in each of `folders` name together: a
    /// folder any names is shared, and anything is once one can't be read.
    #[must_use]
    pub fn read_each(folders: &[PathBuf], quest: &str) -> Self {
        folders
            .iter()
            .map(|ledgers| Shared::read(ledgers, quest))
            .fold(Shared::Nothing, Shared::and)
    }

    /// What this and `other` share between them.
    fn and(self, other: Shared) -> Shared {
        match (self, other) {
            (Shared::Unknown, _) | (_, Shared::Unknown) => Shared::Unknown,
            (Shared::Nothing, shared) | (shared, Shared::Nothing) => shared,
            (Shared::These(mut names), Shared::These(more)) => {
                names.extend(more);
                Shared::These(names)
            }
        }
    }

    /// Whether the folder `name`, beside the quest's `tmp/`, is shared.
    #[must_use]
    pub fn holds(&self, name: &OsStr) -> bool {
        match self {
            Shared::Nothing => false,
            Shared::These(names) => name.to_str().is_some_and(|name| names.contains(name)),
            Shared::Unknown => true,
        }
    }

    /// Whether anything of the quest's scratch may be shared.
    #[must_use]
    pub fn any(&self) -> bool {
        *self != Shared::Nothing
    }
}

/// Whether `name` is a folder's bare name, as mycelium names what it
/// shares: one plain part, with no slash, `.` or `..` about it.
fn bare(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(part)), None) => part == OsStr::new(name),
        _ => false,
    }
}
