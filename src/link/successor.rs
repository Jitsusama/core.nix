//! A link the node keeps, handed on to a successor before the way
//! under it grows old: what its cases name, ahead of the change
//! that makes it.

use std::io;
use std::time::Duration;

use tokio::task::JoinHandle;

use super::Ending;
use super::dial::{Connection, Dial};
use super::membership::Membership;
use super::refused::{self, Refusals};
use super::starts::Starting;
use crate::share::exchange::Places;
use crate::store::Store;

/// How old a link is when its node first means to hand it on.
pub const SUCCEEDED_AT: Duration = Duration::from_secs(10 * 60 * 60);

/// The most a link waits past [`SUCCEEDED_AT`] by its way's name.
pub const SPREAD: Duration = Duration::from_secs(40 * 60);

/// How long after a successor that failed the next is dialled.
pub const AGAIN_FIRST: Duration = Duration::from_secs(60);

/// How far past [`SUCCEEDED_AT`] the link of the way that goes by
/// `name` is handed on.
#[must_use]
pub fn spread(_name: &str) -> Duration {
    todo!("a way's name says when its link is handed on")
}

/// Runs the link over `first` and each successor it is handed on to.
pub async fn run<S: Store>(
    _dial: &impl Dial,
    _kept: (S, &impl Membership),
    _first: Connection,
    _carried: (Option<Places>, Starting),
    _refusals: &Refusals,
) -> (
    io::Result<Ending>,
    Option<JoinHandle<Option<refused::Said>>>,
) {
    todo!("a link is handed on to a successor")
}
