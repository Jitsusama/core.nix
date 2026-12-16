//! When the tray is put to rest: at most once a [`RESTED_EVERY`]
//! while what it holds moved, and whole as its node stops.
//!
//! The file is written whole each time, records and all, and every
//! saying of a receptor leaves the tray to rest, moved or not, since
//! it stamps when each unit was last said: written at each saying,
//! a node's work tray of 193 KB went out seven times a minute, as
//! one was measured. So a rest asked for within a minute of the
//! last one waits ([`Tray::rested`]): what is held stays marked as
//! yet to rest, and rests with the first saying or gathering past
//! the minute, which the node's own saying of its cells each minute
//! brings inside a second minute where nothing else does
//! ([`super::kept_said`]). No timer is kept for it.
//!
//! A node that stops puts its tray to rest whole, whatever the
//! minute ([`Shared::stop_sensing`]), and holds nothing back from
//! then on, so a saying still on a thread of its own as the node
//! stops rests as it ends. One that falls over starts again from a
//! file under two minutes behind, as where a rest failed: what
//! moved in that minute is read again by its receptor and told
//! again as a move, and no unit that rested is told to a new asker
//! before it is read ([`super::unsensed`]).
//!
//! A rest that fails is tried again at the next asking, not a
//! minute on, and is said once ([`Tray::rested`]).

use std::io;
use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::Instant;

use super::{Shared, Tray, rest};
use crate::store::Store;

/// How long the tray leaves between two rests while its node runs.
const RESTED_EVERY: Duration = Duration::from_secs(60);

/// How the tray last rested. Held while it is put to rest, so two
/// rests never cross and the one written last is the newer.
#[derive(Default)]
pub(super) struct Resting {
    /// When it last rested in this run, as time awake counts.
    last: Option<Instant>,
    /// Whether its node stops, so nothing waits to rest any longer.
    stops: bool,
}

impl Resting {
    /// Whether a rest asked for now is made: none was made within a
    /// [`RESTED_EVERY`], or the node stops.
    fn due(&self) -> bool {
        self.stops || self.last.is_none_or(|last| last.elapsed() >= RESTED_EVERY)
    }
}

impl Tray {
    /// Whether what is held is yet to be put to rest.
    pub(in crate::node) fn unrested(&self) -> bool {
        self.lock().unrested
    }

    /// Puts what changes hold, and the count, to rest in the tray's
    /// file, whole, where they moved since they last were and
    /// whenever it last rested: written beside it for the node's
    /// account alone and then moved over it, so a reader finds the
    /// old or the new and never a part.
    ///
    /// # Errors
    ///
    /// When the file can't be written or moved; what is held is then
    /// still to be put to rest.
    pub(in crate::node) fn rest(&self) -> io::Result<()> {
        self.rest_where(|_| true)
    }

    /// Puts the tray to rest as [`Self::rest`] does, where `due` says
    /// so of how it last rested.
    fn rest_where(&self, due: impl FnOnce(&Resting) -> bool) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let mut rested = self.resting.lock().unwrap_or_else(PoisonError::into_inner);
        if !due(&rested) {
            return Ok(());
        }
        let resting = {
            let mut held = self.lock();
            if !held.unrested {
                return Ok(());
            }
            held.unrested = false;
            rest::resting(&held)
        };
        let written = rest::written(file, resting.as_bytes());
        match written {
            Ok(()) => rested.last = Some(Instant::now()),
            Err(_) => self.lock().unrested = true,
        }
        written
    }

    /// Puts the tray to rest where it moved and none was made within
    /// a [`RESTED_EVERY`], or its node stops; what waits stays yet
    /// to rest. The line to say where a rest failed and the time
    /// before didn't.
    pub(in crate::node) fn rested(&self) -> Option<String> {
        self.said_of(self.rest_where(Resting::due))
    }

    /// Puts the tray to rest as its node stops, whenever it last
    /// rested, and has it hold nothing back from then on; the line
    /// to say as [`Self::rested`] gives it.
    fn rested_as_it_stops(&self) -> Option<String> {
        let mut rested = self.resting.lock().unwrap_or_else(PoisonError::into_inner);
        rested.stops = true;
        drop(rested);
        self.said_of(self.rest())
    }

    /// The line to say of a rest that ended as `rested` says, where
    /// it failed and the time before didn't.
    fn said_of(&self, rested: io::Result<()>) -> Option<String> {
        match rested {
            Ok(()) => {
                self.failing.store(false, Ordering::Relaxed);
                None
            }
            Err(error) => (!self.failing.swap(true, Ordering::Relaxed)).then(|| {
                format!(
                    "mycelium: what changes hold couldn't be put to rest, so a node that \
                     starts again would start from what last rested, behind what cells \
                     were told: {error}"
                )
            }),
        }
    }
}

impl<S: Store + Clone + Send + Sync + 'static> Shared<S> {
    /// Puts the tray to rest where it moved, as [`Tray::rested`]
    /// does, on a thread of its own, saying so where it couldn't be.
    pub(in crate::node) async fn rest_tray(&self) {
        if !self.sensing.tray.unrested() {
            return;
        }
        let sensing = Arc::clone(&self.sensing);
        let rested = tokio::task::spawn_blocking(move || sensing.tray.rested()).await;
        if let Ok(Some(line)) = rested {
            said!("{line}");
        }
    }

    /// Ends `gathering`, the node's gathering of what its cells
    /// sense, as the node stops, and leaves at rest what a run holds
    /// back of it: the tray whole, saying so where it couldn't be.
    /// The one place a stop writes what sensing keeps.
    pub(in crate::node) fn stop_sensing(&self, gathering: &JoinHandle<()>) {
        gathering.abort();
        if let Some(line) = self.sensing.tray.rested_as_it_stops() {
            said!("{line}");
        }
    }
}
