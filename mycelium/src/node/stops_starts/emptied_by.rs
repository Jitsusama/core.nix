//! How a machine takes one emptier's word, so that two nodes never
//! move the same machine's sessions: the names its cases ask by,
//! each standing in for what is not yet written.

use std::path::Path;

use tokio::time::Instant;

use super::super::Shared;
use super::Line;
use super::armed::May;
use super::empties::Hands;
use crate::facts;
use crate::store::Store;

/// The node a machine takes as the one that empties it.
#[derive(Debug, Default)]
pub(super) struct Taken;

impl Taken {
    /// The machine whose node `own` takes as its emptier at `now`.
    pub(super) fn take(
        &mut self,
        (_own, _maker): (&str, Option<&str>),
        _machines: &[facts::Machine],
        _now: Instant,
    ) -> Option<String> {
        todo!()
    }
}

impl<S: Store> Shared<S> {
    /// The machine whose node this machine takes as the one that
    /// empties it now.
    pub(in crate::node) fn emptied_by(&self) -> Option<String> {
        todo!()
    }

    /// Lays, for this machine's record to say, the machines this
    /// node asks to empty or is emptying.
    pub(super) async fn says_it_empties(
        &self,
        _line: &Line,
        _may: Option<&May>,
        _hands: &Hands,
        _folder: &Path,
    ) {
        todo!()
    }
}
