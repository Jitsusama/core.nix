//! When the tray is put to rest: at most once a [`RESTED_EVERY`]
//! while what it holds moved, once a [`STAMPED_EVERY`] while it was
//! only said the same again, and whole as its node stops.
//!
//! A rest past the first whole write of a run appends only what moved
//! beside the file ([`moves`]), until those lines pass the file in
//! size or a [`STAMPED_EVERY`] has passed since it was written whole.
//!
//! The file was written whole each time, records and all, and every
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
//! A saying that moves nothing still stamps when each unit it names
//! was last said, which the file holds so that a node that starts
//! again keeps each for what is left of its day: written at each
//! saying, those stamps alone cost a node at rest 316 KB seven
//! times a minute, as one was measured. So a tray that rests as
//! the file last written does, apart from them, is left unwritten
//! and stays yet to rest ([`Resting::holds`]), until something else
//! of it moves or a [`STAMPED_EVERY`] has passed: a node that
//! starts again reads stamps under that much behind, against the
//! day a unit is kept.
//! What it rests as is made again at each asking past the minute to
//! tell, and only the writing is spared, so a move that follows a
//! minute of the same rests at once.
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

use super::moves::Rest;
use super::{Shared, Tray, moves, rest};
use crate::store::Store;

/// How long the tray leaves between two rests while its node runs.
const RESTED_EVERY: Duration = Duration::from_secs(60);

/// How long a tray only said the same again goes unwritten, so the
/// file's word of when each unit was last said is no further behind.
const STAMPED_EVERY: Duration = Duration::from_secs(60 * 60);

/// How the tray last rested. Held while it is put to rest, so two
/// rests never cross and the one written last is the newer.
#[derive(Default)]
pub(super) struct Resting {
    /// When it last rested in this run, as time awake counts.
    last: Option<Instant>,
    /// When it was last written whole in this run, and what was
    /// written since, whole and appended ([`moves`]).
    written: Option<(Instant, moves::Written)>,
    /// Whether its node stops, so nothing waits to rest any longer.
    stops: bool,
}

impl Resting {
    /// Whether a rest asked for now is made: none was made within a
    /// [`RESTED_EVERY`], or the node stops.
    fn due(&self) -> bool {
        self.stops || self.last.is_none_or(|last| last.elapsed() >= RESTED_EVERY)
    }

    /// What a rest of `rests` writes: what moved, where the file was
    /// written whole in this run within a [`STAMPED_EVERY`] and the
    /// moves appended beside it stay under it in size, or nothing
    /// where nothing moved; the file whole where `whole` or else.
    fn of(&self, rests: &rest::Rests, whole: bool) -> Rest {
        let fresh = |(at, _): &&(Instant, moves::Written)| at.elapsed() < STAMPED_EVERY;
        match self.written.as_ref().filter(fresh) {
            Some((_, written)) if !(whole || self.stops) => written.moves(rests),
            _ => Rest::Whole,
        }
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
        self.rest_where(true)
    }

    /// Puts the tray to rest as [`Self::rest`] does where `whole`,
    /// and otherwise only where a rest is due, appending what moved
    /// where it may ([`Resting::due`], [`Resting::of`]).
    fn rest_where(&self, whole: bool) -> io::Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let mut rested = self.resting.lock().unwrap_or_else(PoisonError::into_inner);
        if !(whole || rested.due()) {
            return Ok(());
        }
        let (rests, rest) = {
            let mut held = self.lock();
            if !held.unrested {
                return Ok(());
            }
            let rests = rest::rests(&held);
            let rest = rested.of(&rests, whole);
            if matches!(rest, Rest::Nothing) {
                // Only when units were last said moved: it stays yet
                // to rest, and a move that follows rests at once.
                return Ok(());
            }
            held.unrested = false;
            (rests, rest)
        };
        let appends = matches!(rest, Rest::Moves(_));
        let written = match rest {
            Rest::Moves(line) => moves::append(file, &line).map(|()| {
                if let Some((_, written)) = rested.written.as_mut() {
                    written.appended(&rests, &line);
                }
            }),
            _ => {
                let on = jiff::Timestamp::now().as_nanosecond().to_string();
                let text = rests.whole(&on);
                rest::written(file, text.as_bytes()).map(|()| {
                    let written = moves::Written::whole(&rests, on, text.len());
                    rested.written = Some((Instant::now(), written));
                })
            }
        };
        match written {
            Ok(()) => rested.last = Some(Instant::now()),
            Err(_) => {
                // Whatever was appended of it, the next is written whole.
                rested.written = None;
                self.lock().unrested = true;
            }
        }
        written?;
        // Moves appended beside an older whole file are passed over by
        // its mark, so one left by a failure here misleads nobody.
        if appends {
            return Ok(());
        }
        moves::cleared(file)
    }

    /// Puts the tray to rest where it moved and none was made within
    /// a [`RESTED_EVERY`], or its node stops; what waits stays yet
    /// to rest, as does a tray the file holds but for when its units
    /// were last said. The line to say where a rest failed and the
    /// time before didn't.
    pub(in crate::node) fn rested(&self) -> Option<String> {
        self.said_of(self.rest_where(false))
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
    /// back of it: the tray whole, and the day's feedings counted
    /// since they last were kept ([`super::tied`]), saying so where
    /// either couldn't be. The one place a stop writes what sensing
    /// keeps.
    pub(in crate::node) fn stop_sensing(&self, gathering: &JoinHandle<()>) {
        gathering.abort();
        let now = jiff::Timestamp::now().as_millisecond();
        let kept = self.sensing.tied.kept_as_it_stops(now);
        for line in [self.sensing.tray.rested_as_it_stops(), kept]
            .into_iter()
            .flatten()
        {
            said!("{line}");
        }
    }
}
