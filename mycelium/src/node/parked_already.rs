//! Whether a park steered here asks what is already so. Not judged
//! yet: each call panics, so the cases of it fail.

use std::path::Path;

use super::Shared;
use crate::record::Session;
use crate::store::Store;

impl<S: Store> Shared<S> {
    /// Whether one of `all` at least is here and says `address`, and
    /// each that is rests parked.
    pub(super) fn rest_parked(&self, _all: &[Session], _address: &str) -> bool {
        todo!("judged in the commit after this one")
    }
}

/// Whether no wake file stands at `wake` and the record of the holder
/// that reads it says its program is parked.
pub(super) fn lies_parked(_wake: &Path, _parked: impl FnOnce() -> Option<bool>) -> bool {
    todo!("judged in the commit after this one")
}
