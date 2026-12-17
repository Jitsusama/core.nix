//! The carries a node ordered as far back as settling looks, and
//! those of the last day, read off its record of carries, which a
//! look whose read finds it long enough to be owed a trim trims.

use std::io;

use super::super::Shared;
use super::counted;
use crate::carry::{ease, kept, settle};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The carries this node ordered as far back as settling looks
    /// (`settle::LOOKED_FOR`), newest first; none where they can't be
    /// read.
    pub(in crate::node) fn carries_looked_at(&self) -> Vec<kept::Kept> {
        self.carries_looked_at_read().unwrap_or_default()
    }

    /// As [`Shared::carries_looked_at`], or why they can't be read.
    /// Where this read finds the record long enough to be owed a
    /// trim, it trims the record ([`counted::at_look`]): a trim keeps
    /// every carry this reads, so what it read stands.
    pub(in crate::node) fn carries_looked_at_read(&self) -> io::Result<Vec<kept::Kept>> {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        let (carries, lines) = kept::read_counting(&self.carries, since)?;
        counted::at_look(&self.carries, &self.machine, lines);
        Ok(carries)
    }

    /// The carries kept here within a day of `now`, or why they can't be
    /// read.
    pub(in crate::node) async fn carried_lately(
        &self,
        now: jiff::Timestamp,
    ) -> Result<Vec<kept::Kept>, String> {
        let carries = self.carries.clone();
        tokio::task::spawn_blocking(move || kept::read(&carries, now - ease::PIN))
            .await
            .map_err(|error| error.to_string())
            .and_then(|read| read.map_err(|error| error.to_string()))
            .map_err(|error| {
                format!(
                    "the carries kept on {} can't be read ({error}), so what moved lately \
                     can't be told",
                    self.machine
                )
            })
    }
}
