//! A stand-in for how an armed node fills a machine it started: the
//! names its cases ask, each ending at `todo!()`, so the cases build
//! on the code they change and fail for want of it.

use std::path::{Path, PathBuf};

use super::super::Shared;
use crate::store::Store;

/// What root's file of the program that fills says.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Filling {
    /// No file: the node fills nothing.
    Off,
    /// A file that isn't taken, and why: the node fills nothing.
    Untaken(String),
    /// The program that fills.
    On(PathBuf),
}

/// What `file` says, for a node run by `owner`.
pub(super) fn filling_as(_file: &Path, _owner: u32) -> Filling {
    todo!()
}

/// Whether `store` says a link with `machine` was let in since.
pub(super) fn linked_since(_store: &impl Store, _machine: &str, _since: i64) -> bool {
    todo!()
}

impl<S: Store> Shared<S> {
    /// Fills `machine`, started at `since`, as `with` says.
    pub(super) async fn fills_by(
        &self,
        _with: Filling,
        (_machine, _since): (&str, i64),
        _folder: PathBuf,
    ) {
        todo!()
    }
}
