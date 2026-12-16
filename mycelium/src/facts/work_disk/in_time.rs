//! A read of one of this machine's disks held to a bound, so a disk
//! that doesn't answer costs a measure that bound and no more: the
//! read is made on a thread of its own, one at a time for each
//! folder read, and the log is told of a folder's reads that
//! weren't done in time once in a while, however many there are.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// How long after the log is told that a read of a folder wasn't
/// done in time it is told of no other of that folder: each one
/// meanwhile is counted for the next line, and its end goes untold.
pub(in crate::facts) const BETWEEN: Duration = Duration::from_secs(600);

/// `wait` as a line of the log says it: whole, in the largest of
/// seconds, milliseconds, microseconds and nanoseconds that says
/// all of it, so a wait under a second is never said as none.
pub(in crate::facts) fn said_wait(wait: Duration) -> String {
    let nanos = wait.as_nanos();
    [(1_000_000_000, "s"), (1_000_000, "ms"), (1_000, "µs")]
        .into_iter()
        .find(|(unit, _)| nanos.is_multiple_of(*unit))
        .map_or_else(
            || format!("{nanos} ns"),
            |(unit, name)| format!("{} {name}", nanos / unit),
        )
}

/// What is kept of a folder one of whose reads wasn't done in time.
struct Kept<Read> {
    /// The read of it that is out still, where one is: where its
    /// answer comes, how long it was waited for, and whether the log
    /// was told of it, so is told of its end.
    out: Option<(Receiver<Read>, Duration, bool)>,
    /// When the log was last told that a read of it wasn't done in
    /// time.
    told: Instant,
    /// How many reads of it weren't done in time since, the log told
    /// of none of them.
    unsaid: u64,
}

/// The folders a read of which wasn't done in time, and what is
/// kept of each: as many as a node reads, which are its own.
pub(in crate::facts) struct Reads<Read>(Mutex<BTreeMap<PathBuf, Kept<Read>>>);

impl<Read: Send + 'static> Reads<Read> {
    /// None kept.
    pub(in crate::facts) const fn none() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    /// What `read` makes of the disk at `folder`, which the log
    /// knows as `what`, or none where it isn't done within `within`
    /// of `now`, when it is asked. The read is made on a thread of
    /// its own, which a disk that never answers holds for as long.
    /// So while a read of `folder` is out none is said and no other
    /// is begun, the measure not held at all; once it is found ended
    /// what it came to is let go, and the disk is read anew. A read
    /// that ends with no answer, as where no thread can be begun, is
    /// none said and nothing out.
    ///
    /// The log is told as a read isn't done in time and as that
    /// read is found ended, and of one folder no more than that in
    /// [`BETWEEN`]: a read of it that isn't done in time sooner
    /// after one told is counted and its end goes untold, and the
    /// next line says how many were. So a disk that answers late
    /// every time costs the log two lines in that while, never two
    /// a read.
    pub(in crate::facts) fn within(
        &self,
        what: &str,
        folder: &Path,
        (within, now): (Duration, Instant),
        read: impl FnOnce() -> Read + Send + 'static,
    ) -> Option<Read> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let at = folder.display();
        if let Some(of) = kept.get_mut(folder)
            && let Some((late, waited, told)) = &of.out
        {
            if matches!(late.try_recv(), Err(TryRecvError::Empty)) {
                return None;
            }
            let (waited, told) = (said_wait(*waited), *told);
            of.out = None;
            if told {
                said!(
                    "the read of {what} at {at} that wasn't done within {waited} has ended, \
                     so it is read anew"
                );
            }
        }
        let (answers, answer) = mpsc::channel();
        drop(std::thread::Builder::new().spawn(move || drop(answers.send(read()))));
        match answer.recv_timeout(within) {
            Ok(read) => Some(read),
            Err(RecvTimeoutError::Disconnected) => None,
            Err(RecvTimeoutError::Timeout) => {
                let unsaid = match kept.get_mut(folder) {
                    None => Some(0),
                    Some(of) if now.duration_since(of.told) < BETWEEN => {
                        of.unsaid = of.unsaid.saturating_add(1);
                        None
                    }
                    Some(of) => Some(std::mem::take(&mut of.unsaid)),
                };
                if let Some(unsaid) = unsaid {
                    let waited = said_wait(within);
                    let untold = match unsaid {
                        0 => String::new(),
                        unsaid => format!(
                            "; reads of it that weren't done in time since the log was last \
                             told of one, and went untold: {unsaid}"
                        ),
                    };
                    said!(
                        "{what} at {at} wasn't read within {waited}, so its measure says none \
                         of it and begins no other read until that one ends{untold}"
                    );
                }
                let of = kept.entry(folder.to_owned()).or_insert(Kept {
                    out: None,
                    told: now,
                    unsaid: 0,
                });
                if unsaid.is_some() {
                    of.told = now;
                }
                of.out = Some((answer, within, unsaid.is_some()));
                None
            }
        }
    }

    /// Notes a read of `folder` as the one out. A stand-in: its
    /// cases come first, and what they ask for is laid after them.
    pub(in crate::facts) fn note_out(
        &self,
        _what: &str,
        _folder: &Path,
        _asked: (Duration, Instant),
        _answer: Receiver<Read>,
    ) {
        todo!("the first of the reads late at once noted as the one out")
    }
}
