//! Why an armed node starts no machine it keeps as one another
//! stopped at a look: of each machine root's file names that left
//! the node's records and that it keeps to start ([`super::left`]),
//! that it left, and the one thing that holds its start then, said
//! in the look's kept line as a machine that reads stopped says it
//! ([`super::unstarted`]).

use std::path::Path;

use tokio::time::Instant;

use super::super::Shared;
use super::Line;
use super::armed::May;
use super::left::Leaving;
use super::unstarted::Held;
use super::whys::Entry;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Says of each of `machines` the node keeps as having left its
    /// records (`left`, with when the look is made) that it left,
    /// and what holds its start at the look that made `line`.
    pub(super) async fn left_unstarted(
        &self,
        _line: &Line,
        _may: &May,
        _left: (&Held, &Leaving, Instant),
        _folder: &Path,
        _machines: &mut [Entry],
    ) {
    }
}
