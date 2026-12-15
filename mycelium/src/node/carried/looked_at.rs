//! The carries a node ordered as far back as settling looks, read
//! off its record of carries.

use std::io;

use super::super::Shared;
use crate::carry::{kept, settle};
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// The carries this node ordered as far back as settling looks
    /// (`settle::LOOKED_FOR`), newest first; none where they can't be
    /// read.
    pub(in crate::node) fn carries_looked_at(&self) -> Vec<kept::Kept> {
        self.carries_looked_at_read().unwrap_or_default()
    }

    /// As [`Shared::carries_looked_at`], or why they can't be read.
    pub(in crate::node) fn carries_looked_at_read(&self) -> io::Result<Vec<kept::Kept>> {
        let now = jiff::Timestamp::now();
        let since = now.checked_sub(settle::LOOKED_FOR).unwrap_or(now);
        kept::read(&self.carries, since)
    }
}
