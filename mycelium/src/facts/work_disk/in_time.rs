//! A read of one of this machine's disks held to a bound, so a disk
//! that doesn't answer costs a measure that bound and no more: the
//! read is made on a thread of its own, one at a time for each
//! folder read.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// The reads of disks that weren't done in time and are out still:
/// where the answer of each comes and how long it was waited for,
/// by the folder it reads.
pub(in crate::facts) struct Reads<Read>(Mutex<BTreeMap<PathBuf, (Receiver<Read>, Duration)>>);

impl<Read: Send + 'static> Reads<Read> {
    /// None out.
    pub(in crate::facts) const fn none() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    /// What `read` makes of the disk at `folder`, which the log
    /// knows as `what`, or none where it isn't done within
    /// `within`; when it is asked, handed beside that, is read by
    /// nothing yet. The read is made on a thread of its own, which a
    /// disk that never answers holds for as long. So while a read of
    /// `folder` is out none is said and no other is begun, the
    /// measure not held at all. The log is told as a read isn't done
    /// in time and as that read is found ended, once each; what it
    /// came to by then is let go, and the disk is read anew. A read
    /// that ends with no answer, as where no thread can be begun, is
    /// none said and nothing out.
    pub(in crate::facts) fn within(
        &self,
        what: &str,
        folder: &Path,
        (within, _): (Duration, Instant),
        read: impl FnOnce() -> Read + Send + 'static,
    ) -> Option<Read> {
        let mut out = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let at = folder.display();
        if let Some((late, waited)) = out.get(folder) {
            if matches!(late.try_recv(), Err(TryRecvError::Empty)) {
                return None;
            }
            let waited = waited.as_secs();
            out.remove(folder);
            said!(
                "the read of {what} at {at} that wasn't done within {waited} s has ended, so \
                 it is read anew"
            );
        }
        let (answers, answer) = mpsc::channel();
        drop(std::thread::Builder::new().spawn(move || drop(answers.send(read()))));
        match answer.recv_timeout(within) {
            Ok(read) => Some(read),
            Err(RecvTimeoutError::Disconnected) => None,
            Err(RecvTimeoutError::Timeout) => {
                let waited = within.as_secs();
                said!(
                    "{what} at {at} wasn't read within {waited} s, so its measure says none \
                     of it and begins no other read until that one ends"
                );
                out.insert(folder.to_owned(), (answer, within));
                None
            }
        }
    }
}
