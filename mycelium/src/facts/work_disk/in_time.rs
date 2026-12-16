//! A read of one of this machine's disks held to a bound, so a disk
//! that doesn't answer costs a measure that bound and no more: the
//! read is made on a thread of its own, none begun for a folder
//! while one of it is known to be out, and the log is told of a
//! folder's reads that weren't done in time once in a while,
//! however many there are. The list of them is held to look, to
//! note and to tell alone, never while a read is waited for, so
//! measures made at once wait side by side and none for another.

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
    /// The reads of it that are out still, where any is: where the
    /// answer comes of the first that wasn't done in time and of
    /// each late beside it, how long the first was waited for, and
    /// whether the log was told of it, so is told once all of them
    /// have ended.
    out: Option<(Vec<Receiver<Read>>, Duration, bool)>,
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
    /// So while a read of `folder` is known to be out none is said
    /// and no other is begun, the measure not held at all; once it
    /// is found ended what it came to is let go, and the disk is
    /// read anew. A read that ends with no answer, as where no
    /// thread can be begun, is none said and nothing out.
    ///
    /// The list is held to look, to note and to tell, never while a
    /// read is waited for: measures made at once of one folder each
    /// begin a read and wait for their own, side by side. Where
    /// more than one isn't done in time each is known as out from
    /// when it is late, and none is begun while one known so is
    /// out, so a disk holds as many threads as measures were made
    /// of it at once and never more. A read still waited for is
    /// known to nobody: one late only after a read made beside it
    /// was found ended is an outage of its own, so the log can say
    /// a read has ended while that one is out still.
    ///
    /// The log is told as a read isn't done in time and as that
    /// read is found ended, and of one folder no more than that in
    /// [`BETWEEN`]: a read of it that isn't done in time sooner
    /// after one told, or beside one that is out, is counted and
    /// its end goes untold, and the next line says how many were.
    /// So a disk that answers late every time costs the log two
    /// lines in that while, never two a read.
    pub(in crate::facts) fn within(
        &self,
        what: &str,
        folder: &Path,
        (within, now): (Duration, Instant),
        read: impl FnOnce() -> Read + Send + 'static,
    ) -> Option<Read> {
        if self.out_still(what, folder) {
            return None;
        }
        let (answers, answer) = mpsc::channel();
        drop(std::thread::Builder::new().spawn(move || drop(answers.send(read()))));
        match answer.recv_timeout(within) {
            Ok(read) => Some(read),
            Err(RecvTimeoutError::Disconnected) => None,
            Err(RecvTimeoutError::Timeout) => {
                self.note_out(what, folder, (within, now), answer);
                None
            }
        }
    }

    /// Whether a read of `folder` known to be out is out still.
    /// Each found ended is let go, and once none is out the log is
    /// told so where it was told of the first of them.
    fn out_still(&self, what: &str, folder: &Path) -> bool {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(of) = kept.get_mut(folder) else {
            return false;
        };
        let Some((late, waited, told)) = &mut of.out else {
            return false;
        };
        late.retain(|read| matches!(read.try_recv(), Err(TryRecvError::Empty)));
        if !late.is_empty() {
            return true;
        }
        let (waited, told) = (said_wait(*waited), *told);
        of.out = None;
        if told {
            let at = folder.display();
            said!(
                "the read of {what} at {at} that wasn't done within {waited} has ended, so it \
                 is read anew"
            );
        }
        false
    }

    /// Notes the read of `folder` that wasn't done within `within`
    /// of `now` as out, `answer` being where its answer comes, and
    /// tells the log where it is due a line. Where a read of
    /// `folder` is known to be out already, as one a measure made
    /// beside this one noted first, this one is kept beside it and
    /// counted with those untold, and nothing is told.
    pub(in crate::facts) fn note_out(
        &self,
        what: &str,
        folder: &Path,
        (within, now): (Duration, Instant),
        answer: Receiver<Read>,
    ) {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(of) = kept.get_mut(folder)
            && let Some((late, ..)) = &mut of.out
        {
            late.push(answer);
            of.unsaid = of.unsaid.saturating_add(1);
            return;
        }
        let unsaid = match kept.get_mut(folder) {
            None => Some(0),
            Some(of) if now.duration_since(of.told) < BETWEEN => {
                of.unsaid = of.unsaid.saturating_add(1);
                None
            }
            Some(of) => Some(std::mem::take(&mut of.unsaid)),
        };
        if let Some(unsaid) = unsaid {
            let (at, waited) = (folder.display(), said_wait(within));
            let untold = match unsaid {
                0 => String::new(),
                unsaid => format!(
                    "; reads of it that weren't done in time since the log was last told of \
                     one, and went untold: {unsaid}"
                ),
            };
            said!(
                "{what} at {at} wasn't read within {waited}, so its measure says none of it \
                 and begins no other read until that one ends{untold}"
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
        of.out = Some((vec![answer], within, unsaid.is_some()));
    }
}
