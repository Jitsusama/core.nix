//! What moved of a cell's records after a count, read by the node
//! itself to wake a parked cell for it ([`crate::node::sensing`]).
//!
//! The tray tells as any record moves or is newly held
//! ([`Tray::moves`]); what moved of one session's senses since a count
//! is then read whole ([`Tray::moved_after`]), each record with its
//! cell's address and the units it was told of since. A park newly
//! held is read from below the oldest such move no read showed its
//! cell ([`Tray::unshown_after`]), so what moved before the park was
//! held, and was never read, still wakes it. A sense refused
//! moves nothing here: it tells of no unit. Nor does a record a lane
//! alone moved since ([`super::found::Sayer::Lanes`]) until the node's
//! own word finds the lane's move again, though the units read with a
//! record moved by the node's own word may be ones a lane told it of.

use tokio::sync::watch;

use super::Tray;

/// What moved of one sense taken ([`Tray::moved_after`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::node) struct Moved {
    /// The id the sense's want goes by.
    pub want: String,
    /// Its cell's address, as its presence says it.
    pub cell: String,
    /// Each unit it was told of since, none where only its change's
    /// end moved.
    pub units: Vec<String>,
}

impl Tray {
    /// Told as any record moves or is newly held.
    pub(in crate::node) fn moves(&self) -> watch::Receiver<u64> {
        self.told.subscribe()
    }

    /// What moved of `session`'s senses taken after the count `after`:
    /// each record that moved since by a saying that may wake its cell,
    /// by the id its want goes by, with its cell's address and the
    /// units it was told of since.
    pub(in crate::node) fn moved_after(&self, session: &str, after: u64) -> Vec<Moved> {
        let first = (session.to_owned(), String::new());
        let held = self.lock();
        (held.records.range(first..))
            .take_while(|((kept_by, _), _)| kept_by == session)
            .filter(|(_, record)| record.roused_after(after))
            .filter_map(|((_, want), record)| {
                Some(Moved {
                    want: want.clone(),
                    cell: record.cell.clone(),
                    units: record.told_after(after)?,
                })
            })
            .collect()
    }

    /// The count a park of `session` newly held is roused after: one
    /// below the oldest move of its senses that may wake its cell and
    /// that no read has shown it, so a move made between its last
    /// read and the park's hold wakes it; or `seq`, the tray's count
    /// the park is held at, where none waits.
    pub(in crate::node) fn unshown_after(&self, session: &str, seq: u64) -> u64 {
        let first = (session.to_owned(), String::new());
        let held = self.lock();
        (held.records.range(first..))
            .take_while(|((kept_by, _), _)| kept_by == session)
            .filter_map(|(_, record)| record.roused_unshown())
            .map(|roused| roused - 1)
            .fold(seq, u64::min)
    }
}
