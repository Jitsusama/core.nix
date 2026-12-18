//! The machines this node made, read from its book for the answer
//! to the person's stop of agents' starts.
//!
//! While that stop stands, its answer names each machine the book
//! holds standing, since one no link has reached is asked nothing
//! and known nowhere else ([`Shared::machines_listed`]). The book is a
//! file. As the read first landed, on 10 December 2026, the
//! person's answer waited on it however long it took, a machine it
//! left out was left out of the answer in silence, and the log
//! said a book unread at every answer.
//!
//! So the answer is held for the book no longer than
//! [`READ_WITHIN`], one read is out at a time, and where the names
//! may be fewer than the machines made the answer says so in one
//! word ([`Short`]), which the log says once a cause. A make that
//! names no realm, kept before makes named one, is named with the
//! realm's own: it may be a worker machine all the same.
//!
//! Where the book isn't read as the person asks, the answer names
//! what the last read that read it named ([`Reads`]), so a disk
//! that stalls hides no machine the node already knew. A read left
//! out on a disk that never answers holds one of the node's
//! blocking threads and no end of the node: the command that runs
//! a node leaves its runtime undropped as it stops, so nothing
//! waits on that thread.
//!
//! The book also says which machines are gone for good: released,
//! with none made under the name since. Until 10 December 2026 the
//! node kept what its stop had stopped of such a machine for as long
//! as its record stood, and named it to the person so, though a
//! machine released links no more and can be asked nothing. So a
//! read that reads the book gives those too, and the node lets go
//! what it keeps of each no link reaches
//! ([`Shared::machines_listed`]). For that the book is read where no
//! stop stands as well, while a machine is owed a resume
//! ([`Shared::made_gone`]), under the same time and one read out.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use super::Shared;
use crate::starts_of::Short;
use crate::store::Store;

/// The moves this node holds, said to a machine its book says it
/// made.
mod moves;

/// The most the person's answer is held for the book of makes. Their
/// stop is done before the book is read and its answer is owed at
/// once, so a book on a disk that stalls must not hold it as long as
/// the disk does. Two seconds is far past the read of a file of a
/// few hundred lines, and short enough that the person is answered
/// while they look. It bounds the wait and nothing else: the read is
/// left to end by itself, and nothing is asked again by time.
pub(super) const READ_WITHIN: Duration = Duration::from_secs(2);

/// What the node keeps of its reads of the book between the
/// person's asks, in memory alone: a node started again has read
/// none.
#[derive(Debug, Default)]
pub(super) struct Reads {
    /// Whether a read begun for the person's answer is out.
    out: Arc<AtomicBool>,
    /// The machines the last read that read the book named, one
    /// that passed over a torn line or ended past its time among
    /// them; none until one has.
    last: Arc<Mutex<Vec<String>>>,
}

impl Reads {
    /// The machines the last read that read the book named.
    fn last(&self) -> Vec<String> {
        (self.last.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// A read of the book that is out, from when it is begun until it
/// ends, however it ends: one that never runs lets go as it is
/// dropped.
struct Out(Arc<AtomicBool>);

impl Out {
    /// Begins a read where none is out, as `reading` says.
    fn begun(reading: &Arc<AtomicBool>) -> Option<Self> {
        (!reading.swap(true, Ordering::SeqCst)).then(|| Self(Arc::clone(reading)))
    }
}

impl Drop for Out {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// How a read of the book begun for the person's answer went.
enum Read {
    /// None was begun: one begun at an earlier answer is out still.
    Out,
    /// It didn't end within [`READ_WITHIN`], and is left to end.
    Late,
    /// The book couldn't be read, and why.
    Unread(String),
    /// It read the book: the machines it holds standing, how many
    /// of its lines were passed over, and the machines it holds
    /// gone for good ([`crate::made::Standing::let_go`]), none of
    /// them one a line passed over may have made.
    Ended {
        made: Vec<String>,
        torn: usize,
        gone: BTreeSet<String>,
    },
}

/// What the answer names where the book isn't read as it is made.
/// One sentence for a node that has read the book and for one that
/// hasn't since it started, since the log says a cause once and a
/// read that ends late may come between two answers of one outage:
/// words that told the two apart would be wrong by the second.
const LAST: &str = "of those no link reaches, the ones the last read that read it named, none \
                    where none has read it since this node started";

impl<S: Store> Shared<S> {
    /// The machines this node made that its book holds standing,
    /// ended or not, those of its realm and those that name none;
    /// and why they may be fewer than it made, where they may
    /// ([`Short`]), said to the log once a cause, and again once
    /// the book has read whole between. Where the book isn't read
    /// now they are the ones the last read that read it named.
    /// With them, the machines the book holds gone for good, none
    /// where it isn't read now.
    pub(super) async fn made_standing(&self) -> (Vec<String>, Option<Short>, BTreeSet<String>) {
        let about = self.about_book();
        let names = "the answer to the person's stop of agents' starts names";
        let last = || self.machines_stopped.reads.last();
        match self.book_read().await {
            Read::Out => {
                self.said_once(
                    &format!("{about}are read from its book still"),
                    &format!(
                        ", by a read begun at an earlier answer, so {names}, {LAST}, and \
                         begins no read beside it"
                    ),
                );
                (last(), Some(Short::BookSlow), BTreeSet::new())
            }
            Read::Late => {
                self.said_once(
                    &format!("{about}weren't read from its book within"),
                    &format!(
                        " {} seconds, so {names}, {LAST}; the read is left to end",
                        READ_WITHIN.as_secs()
                    ),
                );
                (last(), Some(Short::BookSlow), BTreeSet::new())
            }
            Read::Unread(why) => {
                self.said_once(
                    &format!("{about}couldn't be read from its book"),
                    &format!(", so {names}, {LAST}: {why}"),
                );
                (last(), Some(Short::BookUnread), BTreeSet::new())
            }
            Read::Ended {
                made,
                torn: 0,
                gone,
            } => (made, None, gone),
            Read::Ended { made, torn, gone } => {
                self.said_once(
                    &format!("{about}are read from a book with lines that couldn't be read"),
                    &format!(
                        ", {torn} of them, so {names} each make it could read, and maybe \
                         fewer than {} made",
                        self.machine
                    ),
                );
                (made, Some(Short::BookTorn), gone)
            }
        }
    }

    /// The machines this node made that its book holds gone for
    /// good, read where no stop stands and a machine is owed a resume:
    /// none where the book isn't read now, of which the log is told
    /// nothing, since the answer names no machine from the book then
    /// and a machine kept stays kept.
    pub(super) async fn made_gone(&self) -> BTreeSet<String> {
        match self.book_read().await {
            Read::Ended { gone, .. } => gone,
            Read::Out | Read::Late | Read::Unread(_) => BTreeSet::new(),
        }
    }

    /// How a log line of the book of the machines made here opens.
    fn about_book(&self) -> String {
        format!("the machines {} made ", self.machine)
    }

    /// Reads the book for the person's answer, which is held for
    /// it no longer than [`READ_WITHIN`]. A read that reads it
    /// whole ends what the log said of it unread, so a cause is
    /// said again after.
    ///
    /// One read is out at a time: while one begun at an earlier
    /// answer hasn't ended, as on a disk that stalls, this begins
    /// none and answers at once, so the person's asks never gather
    /// reads behind a disk that answers none.
    async fn book_read(&self) -> Read {
        let reads = &self.machines_stopped.reads;
        let Some(out) = Out::begun(&reads.out) else {
            return Read::Out;
        };
        let (book, last) = (self.book.clone(), Arc::clone(&reads.last));
        // The read keeps what it names as the last read's, whoever
        // still waits on it: one that ends past the time its answer
        // was held names them for the next.
        let read = tokio::task::spawn_blocking(move || {
            let _out = out;
            book.standing().map(|standing| {
                let made: Vec<String> = (standing.made.into_iter())
                    .chain(standing.unnamed)
                    .map(|made| made.machine)
                    .collect();
                (last.lock())
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone_from(&made);
                (made, standing.unread, standing.let_go)
            })
        });
        let Ok(read) = tokio::time::timeout(READ_WITHIN, read).await else {
            return Read::Late;
        };
        let read = read
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()));
        match read {
            Ok((made, torn, gone)) => {
                if torn == 0 {
                    self.unreadable.read_again(&self.about_book());
                }
                Read::Ended { made, torn, gone }
            }
            Err(why) => Read::Unread(why),
        }
    }

    /// Says of the book in the log the line that opens with `cause`
    /// and goes on with `rest`, where nothing was said of that
    /// cause since the book last read whole: once a cause, though
    /// what goes on after it differ from one answer to the next, as
    /// a count of torn lines may.
    fn said_once(&self, cause: &str, rest: &str) {
        let line = format!("{cause}{rest}");
        if self.unreadable.first_of(cause, &line) {
            said!("{line}");
        }
    }
}
