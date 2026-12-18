//! A wait's pause, which nothing ends ahead of its pace.

use std::path::PathBuf;
#[cfg(test)]
use std::sync::mpsc::SyncSender;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use super::super::exchange::Places;
use super::Node;

/// How long a wait lets pass between looks.
const LOOK_EVERY: Duration = Duration::from_millis(250);

/// What a wait is told moved: the file, or none where that can't
/// be said.
type Told = Option<PathBuf>;

/// What ends a wait's pause ahead of its pace: nothing.
pub(super) struct Woken {
    /// What is told, which nothing reads.
    _heard: Receiver<Told>,
}

impl Woken {
    /// What ends no pause.
    pub(super) fn by_nothing() -> Self {
        let (_, heard) = mpsc::sync_channel(0);
        Self { _heard: heard }
    }

    /// What ends no pause, whatever `_places` holds of `_quest`
    /// for `_to`.
    pub(super) fn of(_places: &Places, _quest: &str, _to: &str) -> Self {
        Self::by_nothing()
    }

    /// What ends no pause, with what tells it nothing.
    #[cfg(test)]
    pub(super) fn told_by_hand(
        _places: &Places,
        _quest: &str,
        _to: &str,
    ) -> (Self, SyncSender<Told>) {
        let (tell, heard) = mpsc::sync_channel(64);
        (Self { _heard: heard }, tell)
    }

    /// Whether a ledger moved within `_most`: never.
    pub(super) fn wait(&mut self, _most: Duration) -> bool {
        false
    }

    /// Lets a wait rest between two looks, [`LOOK_EVERY`] long.
    pub(super) fn pause(&mut self) {
        if !self.wait(LOOK_EVERY) {
            thread::sleep(LOOK_EVERY);
        }
    }
}

impl Node {
    /// Watching through the node at `socket` as [`Node::new`]
    /// does.
    #[must_use]
    pub fn woken_by(socket: PathBuf, places: &Places, quest: &str, to: &str) -> Self {
        Self {
            woken: Woken::of(places, quest, to),
            ..Self::new(socket)
        }
    }
}
