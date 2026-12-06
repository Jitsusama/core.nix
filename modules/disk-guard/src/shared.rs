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

use serde::Deserialize;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// What one quest's ledger says it shares of its scratch.
#[derive(Debug, PartialEq, Eq)]
pub enum Shared {
    /// No ledger names the quest, or it names no folder.
    Nothing,
    /// These folders beside its `tmp/`, by name.
    These(BTreeSet<String>),
    /// A ledger is there but can't be read, so any folder may be shared.
    Unknown,
}

/// The part of a ledger the guard reads; the rest, each shared file's
/// version, is skipped unread.
#[derive(Deserialize)]
struct Ledger {
    #[serde(default)]
    scratch: BTreeSet<String>,
}

impl Shared {
    /// What the ledger for `quest` in `ledgers` names, each one a JSON file
    /// named for its quest. A ledger missing means nothing is shared, as on
    /// a machine the share never ran on; one there but unreadable, half
    /// written or not a ledger at all means anything may be, since a folder
    /// kept costs only disk and one taken costs every machine's copy.
    #[must_use]
    pub fn read(ledgers: &Path, quest: &str) -> Self {
        // A ledger not there is a quest the share never took up on this
        // machine, which shares nothing; any other failure keeps it all.
        match fs::read(ledgers.join(format!("{quest}.json"))) {
            Err(error) if error.kind() == ErrorKind::NotFound => Shared::Nothing,
            Err(_) => Shared::Unknown,
            Ok(text) => match serde_json::from_slice::<Ledger>(&text) {
                Ok(ledger) if ledger.scratch.is_empty() => Shared::Nothing,
                Ok(ledger) => Shared::These(ledger.scratch),
                Err(_) => Shared::Unknown,
            },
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
