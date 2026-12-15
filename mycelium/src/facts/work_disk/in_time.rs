//! A read of one of this machine's disks held to a bound, so a disk
//! that doesn't answer costs a measure a second and no more: the
//! read is made on a thread of its own, one at a time for each
//! folder read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// How long a measure waits for a read of a disk: a second, where a
/// disk that answers does so in far less.
const WITHIN: Duration = Duration::from_secs(1);

/// The reads of disks that weren't done in time and are out still:
/// where the answer of each comes, by the folder it reads.
pub(super) struct Reads<Read>(Mutex<BTreeMap<PathBuf, Receiver<Read>>>);

impl<Read: Send + 'static> Reads<Read> {
    /// None out.
    pub(super) const fn none() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    /// What `read` makes of the disk at `folder`, which the log
    /// knows as `what`, or none where it isn't done within
    /// [`WITHIN`]. The read is made on a thread of its own, which a
    /// disk that never answers holds for as long. So while a read of
    /// `folder` is out none is said and no other is begun, the
    /// measure not held at all. The log is told as a read isn't done
    /// in time and as that read is found ended, once each; what it
    /// came to by then is let go, and the disk is read anew. A read
    /// that ends with no answer, as where no thread can be begun, is
    /// none said and nothing out.
    pub(super) fn within(
        &self,
        what: &str,
        folder: &Path,
        read: impl FnOnce() -> Read + Send + 'static,
    ) -> Option<Read> {
        let mut out = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (at, bound) = (folder.display(), WITHIN.as_secs());
        if let Some(late) = out.get(folder) {
            if matches!(late.try_recv(), Err(TryRecvError::Empty)) {
                return None;
            }
            out.remove(folder);
            said!(
                "the read of {what} at {at} that wasn't done within {bound} s has ended, so it \
                 is read anew"
            );
        }
        let (answers, answer) = mpsc::channel();
        drop(std::thread::Builder::new().spawn(move || drop(answers.send(read()))));
        match answer.recv_timeout(WITHIN) {
            Ok(read) => Some(read),
            Err(RecvTimeoutError::Disconnected) => None,
            Err(RecvTimeoutError::Timeout) => {
                said!(
                    "{what} at {at} wasn't read within {bound} s, so its measure says none of \
                     it and begins no other read until that one ends"
                );
                out.insert(folder.to_owned(), answer);
                None
            }
        }
    }
}
