//! A worker's outbox: the files a worker leaves in a quest it was given,
//! in `handover/outbox/`, which the machine that gave it the quest takes
//! back, each as a new file, where the node's list names the worker.
//! Nothing else a worker writes is taken: a worker may run on a machine
//! others administer, so what it sends lands beside the quest's record,
//! never in it, and never over a file already there. Taking one is
//! taking a gate's file ([`super::take`]), and refusing one says why in
//! the same words ([`super::Refused`]).

use std::fs;
use std::path::Path;

use super::{GateFile, Refused};

/// The file in the node's state folder naming, one a line, the workers
/// whose outbox it takes, read again at every ask, so a worker taken off
/// it, or the file emptied or taken away, is refused from the next ask.
pub const FROM: &str = "outbox-from";

/// The most one outbox file may hold: a page, its notes or a picture.
pub const LARGEST: u64 = 4 << 20;

/// The most files a quest's outbox holds here, so a worker can't fill
/// the disk with small ones.
pub const MOST: usize = 64;

/// The longest name an outbox file may have.
const LONGEST: usize = 100;

/// The outbox's files, as a quest's ledger keys them.
pub(super) const KEYED: &str = "scratch/handover/outbox/";

/// The outbox file `name` names, the rest of its key past
/// `scratch/handover/outbox/`, if a worker may send it: a name of its
/// own, of letters, digits, dots, dashes and underscores, beginning with
/// a letter or a digit, so it is hidden from no listing, never a folder
/// and never a writing's hidden name.
///
/// # Errors
///
/// When `name` is any other.
pub fn sent(name: &str) -> Result<GateFile, Refused> {
    let plain = name.len() <= LONGEST
        && name
            .bytes()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'));
    if !plain {
        return Err(Refused::Name);
    }
    Ok(GateFile {
        folders: KEYED["scratch/".len()..]
            .split_terminator('/')
            .map(str::to_owned)
            .collect(),
        name: name.to_owned(),
        largest: LARGEST,
        outbox: true,
    })
}

/// Whether the node whose state folder is `state` takes `worker`'s
/// outbox, as its list ([`FROM`]) says now; `None` where it keeps no
/// list, so a node that takes none says nothing of each it refuses.
#[must_use]
pub fn lists(state: &Path, worker: &str) -> Option<bool> {
    let names = fs::read_to_string(state.join(FROM)).ok()?;
    Some(names.lines().any(|name| name.trim() == worker))
}
