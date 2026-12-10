//! The machines this node made, read from its book for the answer
//! to the person's stop of agents' starts.
//!
//! While that stop stands, its answer names each machine the book
//! holds standing, since one no link has reached is asked nothing
//! and known nowhere else ([`Shared::rooms_listed`]). The book is a
//! file. As the read first landed, on 10 December 2026, the
//! person's answer waited on it however long it took, a room it
//! left out was left out of the answer in silence, and the log
//! said a book unread at every answer.
//!
//! So the answer is held for the book no longer than
//! [`READ_WITHIN`], one read is out at a time, and where the names
//! may be fewer than the machines made the answer says so in one
//! word ([`Short`]), which the log says once a cause. A make that
//! names no realm, kept before makes named one, is named with the
//! realm's own: it may be a room all the same.
//!
//! Where the book isn't read as the person asks, the answer names
//! what the last read that read it named ([`Reads`]), so a disk
//! that stalls hides no room the node already knew. A read left
//! out on a disk that never answers holds one of the node's
//! blocking threads and no end of the node: the command that runs
//! a node leaves its runtime undropped as it stops, so nothing
//! waits on that thread.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use super::Shared;
use crate::starts_of::Short;
use crate::store::Store;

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
    ///
    /// One read is out at a time: while one begun at an earlier
    /// answer hasn't ended, as on a disk that stalls, this begins
    /// none and answers at once, so the person's asks never gather
    /// reads behind a disk that answers none.
    pub(super) async fn made_standing(&self) -> (Vec<String>, Option<Short>) {
        let about = format!("the machines {} made ", self.machine);
        let names = "the answer to the person's stop of agents' starts names";
        let reads = &self.rooms.reads;
        let Some(out) = Out::begun(&reads.out) else {
            self.said_once(
                &format!("{about}are read from its book still"),
                &format!(
                    ", by a read begun at an earlier answer, so {names}, {LAST}, and begins \
                     no read beside it"
                ),
            );
            return (reads.last(), Some(Short::BookSlow));
        };
        let unread = |why: &str| {
            self.said_once(
                &format!("{about}couldn't be read from its book"),
                &format!(", so {names}, {LAST}: {why}"),
            );
            (reads.last(), Some(Short::BookUnread))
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
                (made, standing.unread)
            })
        });
        let Ok(read) = tokio::time::timeout(READ_WITHIN, read).await else {
            self.said_once(
                &format!("{about}weren't read from its book within"),
                &format!(
                    " {} seconds, so {names}, {LAST}; the read is left to end",
                    READ_WITHIN.as_secs()
                ),
            );
            return (reads.last(), Some(Short::BookSlow));
        };
        let read = read
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()));
        match read {
            Ok((made, 0)) => {
                self.unreadable.read_again(&about);
                (made, None)
            }
            Ok((made, torn)) => {
                self.said_once(
                    &format!("{about}are read from a book with lines that couldn't be read"),
                    &format!(
                        ", {torn} of them, so {names} each make it could read, and maybe \
                         fewer than {} made",
                        self.machine
                    ),
                );
                (made, Some(Short::BookTorn))
            }
            Err(why) => unread(&why),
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
