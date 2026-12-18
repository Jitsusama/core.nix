//! Which asks of the node's socket are answered apart from its
//! thread, and the line that answers one.

use std::io;

use super::{Shared, as_line};
use crate::store::Store;
use crate::wire::{Answer, Request};

/// Whether `request` only reads what the node keeps and is answered
/// whole in [`super::Shared::answer`], so its answer is made apart from
/// the node's thread ([`super::Shared::line_apart`]): the asks a
/// person's view and every session's harness make over and over, and
/// one that reads the disk for as long as its marks are many. The
/// worker socket answers its sessions' and machines' asks so too
/// ([`super::worker::reads::keep`]).
pub(super) fn read_apart(request: &Request) -> bool {
    matches!(
        request,
        Request::Machines
            | Request::Machine
            | Request::Sessions
            | Request::Shown
            | Request::Business
            | Request::Rests
            | Request::HoldsKept
            | Request::TakenUp {}
            | Request::Messages { .. }
    )
}

impl<S: Store> Shared<S> {
    /// The line that answers `request`, one [`read_apart`] names, made
    /// apart from the node's one thread: what such an ask reads and
    /// the writing of it as JSON took two fifths of that thread where
    /// some seventy machines link, with every link's hearing and
    /// sending waiting behind them. It is [`Self::answer`]'s answer,
    /// each thing read under the lock it is always read under; only
    /// the thread it is made on differs, so it may be made while the
    /// node's thread is part way through a step, where it was made
    /// between two.
    ///
    /// # Errors
    ///
    /// When the answer can't be written as JSON, or its making ended
    /// in a panic.
    pub(super) async fn line_apart(&self, request: Request) -> io::Result<Vec<u8>> {
        let shared = self.clone();
        let made = tokio::task::spawn_blocking(move || shared.line(request));
        made.await.map_err(io::Error::other)?
    }

    /// The line that answers `request`: [`Self::answer`]'s answer,
    /// written once it is whole, so nothing the answer was read under
    /// is held while it is written. A list of the sessions, asked
    /// more often than any other, says the same bytes and writes anew
    /// only the sessions that moved ([`Self::sessions_line`]).
    pub(super) fn line(&self, request: Request) -> io::Result<Vec<u8>> {
        if matches!(request, Request::Sessions) {
            return self.sessions_line();
        }
        let answer = Answer::from(self.answer(request));
        as_line(&answer)
    }
}
