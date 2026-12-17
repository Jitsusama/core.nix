//! A run that is laid, as a node takes it: the laying and the ask of
//! one laid before.

use tokio::sync::mpsc;

use super::Shared;
use crate::store::Store;
use crate::wire::{Ran, Run};

/// Makes the command `asked` lays its own, where it is laid.
///
/// # Errors
///
/// Where it names more than the command it lays.
pub(super) fn named(_asked: &mut Run) -> Result<(), String> {
    Ok(())
}

impl<S: Store> Shared<S> {
    /// Answers `asked`, an ask of a run laid before, as a run.
    ///
    /// # Errors
    ///
    /// Where it is refused.
    pub(super) async fn ran(&self, _asked: Run) -> Result<(String, mpsc::Receiver<Ran>), String> {
        Err(String::new())
    }
}
