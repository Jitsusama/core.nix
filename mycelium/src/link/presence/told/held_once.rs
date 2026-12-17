//! The holds each session has taken, read once for each reading of
//! presence rather than once by each link that reads it.
//!
//! Every link told of a change to presence says again which sessions live
//! here and which hold each one; read by each link, the holds folder was
//! read as often as there are links on every change. Holds are read again
//! whenever presence is, which is at every change to it and at least once
//! every minute, as its verdicts on each process age: a session takes or
//! lets go of a hold as it writes its presence, and a link says what holds
//! a session only as it says that session's presence anyway. What is
//! read is the folder's listing as its keeper has it
//! ([`hold::kept`]), so a reading that finds nothing in the folder
//! moved opens no record.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use serde_json::Value;

use crate::hold::{self, Held};
use crate::store::Reading;

/// The holds last read from a folder, and the id of the reading they were
/// read for.
type ReadFor = (u64, Arc<Vec<Held>>);

/// The holds last read from each folder.
static READ: LazyLock<Mutex<HashMap<PathBuf, ReadFor>>> = LazyLock::new(Mutex::default);

/// The holds in `dir` as they stood when `reading` was made, read from it
/// only by the first to ask for that reading.
pub fn held(dir: &Path, reading: &Reading) -> Arc<Vec<Held>> {
    let mut read = READ.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((id, held)) = read.get(dir)
        && *id == reading.id
    {
        return Arc::clone(held);
    }
    let held = hold::kept::held(dir);
    read.insert(dir.to_owned(), (reading.id, Arc::clone(&held)));
    held
}

/// What `held`, a holder's record, counts of the terminals joined to
/// it, as it goes with its session's presence: how many are `joined`
/// and, while none is, the `unjoined_since` it says. None of a holder
/// from before the count.
pub fn joined_said(held: &Held) -> Option<Value> {
    let joined = held.joined?;
    let mut said = serde_json::Map::new();
    said.insert("joined".to_owned(), joined.into());
    if let Some(since) = held.unjoined_since.as_ref().filter(|_| joined == 0) {
        said.insert("unjoined_since".to_owned(), since.clone().into());
    }
    Some(Value::Object(said))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Proves holds are read once for a reading however many ask, and
    // again for the next: a hold taken between two readings is seen only
    // by the second.
    #[test]
    fn holds_are_read_once_a_reading() {
        let dir = tempfile::tempdir().unwrap();
        let first = Reading::new(Vec::new());
        let before = held(dir.path(), &first);
        std::fs::write(dir.path().join("not-a-hold"), b"{}").unwrap();
        assert!(Arc::ptr_eq(&before, &held(dir.path(), &first)));
        let next = Reading::new(Vec::new());
        assert!(!Arc::ptr_eq(&before, &held(dir.path(), &next)));
    }
}
