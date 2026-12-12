//! A cell's wait on its tray: an ask held open until a record of the
//! cell's own moves, so a cell that wants to know as something moves
//! asks once and reads nothing meanwhile.
//!
//! The wait is kept by the node and costs the cell nothing while
//! nothing moves. It is bounded three ways, since who waits is any
//! cell of the machine: by time ([`LONGEST_WAIT`]), by how many asks
//! one session holds open ([`MOST_WAITING`]), and by its asker, whose
//! hanging up ends it. The person's own login waits on a cell's tray
//! the same way, counted apart ([`Counted`]), so its look takes no
//! place the cell waits by.

use std::sync::PoisonError;
use std::time::Duration;

use super::{Reader, Tray};
use crate::node::Shared;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// The longest a cell's ask waits for a record of its own to move, in
/// seconds: an hour, after which it asks again.
const LONGEST_WAIT: u32 = 60 * 60;

/// The most asks one session may have waiting at once, and the most
/// the person's own login may on one cell.
const MOST_WAITING: usize = 4;

/// Whose waits are counted together.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Counted {
    /// A session's own, however far it is proved.
    Session(String),
    /// The person's own login's on the cell at this address.
    Person(String),
}

impl Counted {
    /// Whose the waits of `reader` are.
    fn of(reader: &Reader) -> Self {
        match reader {
            Reader::Session(session, _) => Self::Session(session.clone()),
            Reader::Person(cell) => Self::Person(cell.clone()),
        }
    }
}

/// One ask waiting on a cell's tray, counted until dropped, as when
/// its asker hangs up.
struct Waiting<'a> {
    tray: &'a Tray,
    counted: Counted,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut waiting = self
            .tray
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(count) = waiting.get_mut(&self.counted) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                waiting.remove(&self.counted);
            }
        }
    }
}

impl Tray {
    /// Counts one more ask of `reader` waiting on the tray of `cell`,
    /// an address `reader` was proved to read by, until what is
    /// returned is dropped.
    ///
    /// # Errors
    ///
    /// When [`MOST_WAITING`] of its asks wait already: the why names
    /// the read that answers at once in `realm`, the node's own.
    fn wait(&self, reader: &Reader, realm: &str, cell: &str) -> Result<Waiting<'_>, String> {
        let counted = Counted::of(reader);
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        let count = waiting.entry(counted.clone()).or_default();
        if *count >= MOST_WAITING {
            let whose = match counted {
                Counted::Session(_) => "this session wait already for what it senses",
                Counted::Person(_) => {
                    "the person's own login wait already for what this cell senses"
                }
            };
            return Err(format!(
                "{MOST_WAITING} asks of {whose} to move: one that ends, answered or hung up, \
                 makes room for another, and the same ask with no `--wait`, `mycelium --realm \
                 {realm} sensed --cell {cell}`, reads at once"
            ));
        }
        *count += 1;
        Ok(Waiting {
            tray: self,
            counted,
        })
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// As [`Self::sensed`], waiting where no record moved after `after`
    /// until one of the cell's own does, and answering with none once
    /// `wait` seconds pass, or [`LONGEST_WAIT`] where that is less. Who
    /// asks is proved once, as the wait begins: what a session reads
    /// from then on is kept by its own key, so it is told nothing of a
    /// cell that takes the address after it. Other cells' records
    /// moving wake it to look and tell it nothing. A session waits by
    /// at most [`MOST_WAITING`] asks at once, and so does the person's
    /// own login on one cell.
    pub(in crate::node) async fn sensed_within(
        &self,
        cell: String,
        after: u64,
        wait: u32,
    ) -> Reply {
        match self.reader(&cell).await? {
            Ok(reader) => self.waited(&reader, &cell, after, wait).await,
            Err(why) => Ok(Response::Unheld(why)),
        }
    }
}

impl<S: Store> Shared<S> {
    /// The wait of `reader`, told already, on the tray of the cell at
    /// `cell`, as [`Self::sensed_within`] holds one. It ends on a
    /// record its reader is shown, never on one it is kept from, and
    /// where none moves it reads once more as it ends: so it never
    /// answers none where a read would show a record, whatever lost
    /// its wake, and a reader proved only by name is told then of
    /// what it was kept from ([`Tray::answered`]).
    pub(super) async fn waited(&self, reader: &Reader, cell: &str, after: u64, wait: u32) -> Reply {
        let tray = &self.sensing.tray;
        let _waiting = tray.wait(reader, &self.realm, cell)?;
        let mut told = tray.told.subscribe();
        let within = Duration::from_secs(u64::from(wait.min(LONGEST_WAIT)));
        let until = tokio::time::Instant::now() + within;
        loop {
            let records = tray.records(reader, cell, after);
            if !records.is_empty() {
                return Ok(Response::Sensed(tray.answered(reader, cell, records)));
            }
            tokio::select! {
                moved = told.changed() => {
                    if moved.is_err() {
                        break;
                    }
                }
                () = tokio::time::sleep_until(until) => break,
            }
        }
        Ok(Response::Sensed(tray.read(reader, cell, after)))
    }
}
