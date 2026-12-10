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

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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

impl<S: Store> Shared<S> {
    /// The machines this node made that its book holds standing,
    /// ended or not, those of its realm and those that name none;
    /// and why they may be fewer than it made, where they may
    /// ([`Short`]), said to the log once a cause, and again once
    /// the book has read whole between.
    ///
    /// One read is out at a time: while one begun at an earlier
    /// answer hasn't ended, as on a disk that stalls, this begins
    /// none and answers at once, so the person's asks never gather
    /// reads behind a disk that answers none.
    pub(super) async fn made_standing(&self) -> (Vec<String>, Option<Short>) {
        let about = format!("the machines {} made ", self.machine);
        let names = "the answer to the person's stop of agents' starts names";
        let Some(out) = Out::begun(&self.rooms.reading) else {
            self.said_once(&format!(
                "{about}are read from its book still, by a read begun at an earlier \
                 answer, so {names} none of them that no link reaches, and begins no \
                 read beside it"
            ));
            return (Vec::new(), Some(Short::BookSlow));
        };
        let book = self.book.clone();
        let read = tokio::task::spawn_blocking(move || {
            let _out = out;
            book.standing()
        });
        let Ok(read) = tokio::time::timeout(READ_WITHIN, read).await else {
            self.said_once(&format!(
                "{about}weren't read from its book within {} seconds, so {names} none of \
                 them that no link reaches; the read is left to end",
                READ_WITHIN.as_secs()
            ));
            return (Vec::new(), Some(Short::BookSlow));
        };
        let read = read
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()));
        match read {
            Ok(standing) => {
                let short = if standing.unread > 0 {
                    self.said_once(&format!(
                        "{about}are read from a book with lines that couldn't be read, {} \
                         of them, so {names} each make it could read, and maybe fewer than \
                         {} made",
                        standing.unread, self.machine
                    ));
                    Some(Short::BookTorn)
                } else {
                    self.unreadable.read_again(&about);
                    None
                };
                let made = (standing.made.into_iter())
                    .chain(standing.unnamed)
                    .map(|made| made.machine)
                    .collect();
                (made, short)
            }
            Err(why) => {
                self.said_once(&format!(
                    "{about}couldn't be read from its book, so {names} none of them that \
                     no link reaches: {why}"
                ));
                (Vec::new(), Some(Short::BookUnread))
            }
        }
    }

    /// Says `line` of the book in the log, where it wasn't said
    /// since the book last read whole.
    fn said_once(&self, line: &str) {
        if self.unreadable.first(line) {
            said!("{line}");
        }
    }
}
