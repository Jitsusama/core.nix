//! A cell's wait on its tray: an ask held open until a record of the
//! cell's own moves, so a cell that wants to know as something moves
//! asks once and reads nothing meanwhile.
//!
//! The wait is kept by the node and costs the cell nothing while
//! nothing moves. It is bounded three ways, since who waits is any
//! cell of the machine: by time ([`LONGEST_WAIT`]), by how many asks
//! one session holds open ([`MOST_WAITING`]), and by its asker, whose
//! hanging up ends it.

use std::sync::PoisonError;
use std::time::Duration;

use super::Tray;
use crate::node::Shared;
use crate::store::Store;
use crate::wire::{Reply, Response};

/// The longest a cell's ask waits for a record of its own to move, in
/// seconds: an hour, after which it asks again.
const LONGEST_WAIT: u32 = 60 * 60;

/// The most asks one session may have waiting at once.
const MOST_WAITING: usize = 4;

/// One ask of a session waiting on its tray, counted until dropped,
/// as when its asker hangs up.
struct Waiting<'a> {
    tray: &'a Tray,
    session: String,
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        let mut waiting = self
            .tray
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(count) = waiting.get_mut(&self.session) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                waiting.remove(&self.session);
            }
        }
    }
}

impl Tray {
    /// Counts one more ask of `session` waiting, until what is
    /// returned is dropped.
    ///
    /// # Errors
    ///
    /// When [`MOST_WAITING`] of its asks wait already.
    fn wait(&self, session: &str) -> Result<Waiting<'_>, String> {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        let count = waiting.entry(session.to_owned()).or_default();
        if *count >= MOST_WAITING {
            return Err(format!(
                "{MOST_WAITING} asks of this session wait already for what it senses to move"
            ));
        }
        *count += 1;
        Ok(Waiting {
            tray: self,
            session: session.to_owned(),
        })
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// As [`Self::sensed`], waiting where no record moved after `after`
    /// until one of the cell's own does, and answering with none once
    /// `wait` seconds pass, or [`LONGEST_WAIT`] where that is less. Who
    /// asks is proved once, as the wait begins: what it reads from then
    /// on is kept by that session's own key, so it is told nothing of a
    /// cell that takes the address after it. Other cells' records
    /// moving wake it to look and tell it nothing. A session waits by
    /// at most [`MOST_WAITING`] asks at once.
    pub(in crate::node) async fn sensed_within(
        &self,
        cell: String,
        after: u64,
        wait: u32,
    ) -> Reply {
        let (session, proof) = match self.reader(&cell).await? {
            Ok(proved) => proved,
            Err(why) => return Ok(Response::Unheld(why)),
        };
        let tray = &self.sensing.tray;
        let _waiting = tray.wait(&session)?;
        let mut told = tray.told.subscribe();
        let within = Duration::from_secs(u64::from(wait.min(LONGEST_WAIT)));
        let until = tokio::time::Instant::now() + within;
        loop {
            let records = tray.of(&session, &cell, after, proof);
            if !records.is_empty() {
                return Ok(Response::Sensed(records));
            }
            tokio::select! {
                moved = told.changed() => {
                    if moved.is_err() {
                        return Ok(Response::Sensed(Vec::new()));
                    }
                }
                () = tokio::time::sleep_until(until) => return Ok(Response::Sensed(Vec::new())),
            }
        }
    }
}
