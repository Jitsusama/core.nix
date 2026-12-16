//! The sessions parked on this machine, read once a change.
//!
//! Every kind a watch is sent says how a session stands, and one
//! parked stands so by a marker its harness laid or by the node's
//! own mark beside a parked hold ([`super::stands::parked_here`]):
//! the markers are read, and every hold is listed where a marker
//! names a wake file. Read at each build, that listed the holds of
//! a node with many sessions several times a second while nothing
//! parked or woke. The reading is kept here and made again only
//! once something says it may have moved: a judgement of the
//! sessions, which every change under the folder of holds and every
//! minute begins; the watch of the park markers; and the node's own
//! mark of a presence it keeps for a parked hold. It is kept only
//! once the node watches both folders it is made of: where either
//! can't be watched, or nothing watches at all, each build reads.
//!
//! A holder killed where it stands writes nothing, so its park is
//! read as ended at the next judgement, a minute on at most. A
//! steer and a start look for themselves.

use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::mpsc;

use crate::node::Shared;
use crate::store::Store;

/// The reading of which sessions are parked here, as the node keeps
/// it.
#[derive(Default)]
pub(in crate::node) struct Parks {
    /// How many times something said the parks may have moved.
    moves: AtomicU64,
    /// The ids last read, and how many moves had been said by then:
    /// a move said while they were read has them read again.
    kept: Mutex<Option<(u64, Arc<HashSet<String>>)>>,
    /// Whether both folders the reading is made of are watched.
    watched: AtomicBool,
}

/// A folder's watch, where it can be watched, and the word of each
/// change in it.
type Watched = (
    Option<notify::RecommendedWatcher>,
    mpsc::UnboundedReceiver<()>,
);

impl Parks {
    /// Takes in that the parks may have moved, so the next build
    /// reads them again. It waits on no reading under way.
    pub(in crate::node) fn moved(&self) {
        self.moves.fetch_add(1, Ordering::Relaxed);
    }

    /// Has the reading kept from here on, as once both folders it
    /// is made of are watched.
    fn watched(&self) {
        self.watched.store(true, Ordering::Relaxed);
    }

    /// The ids kept, or what `read` gives where none are, a move was
    /// said since or nothing is kept at all. Held while it reads, so
    /// the builds one word wakes together share one reading.
    fn here(&self, read: impl FnOnce() -> HashSet<String>) -> Arc<HashSet<String>> {
        if !self.watched.load(Ordering::Relaxed) {
            return Arc::new(read());
        }
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let moves = self.moves.load(Ordering::Relaxed);
        if let Some((at, ids)) = &*kept
            && *at == moves
        {
            return Arc::clone(ids);
        }
        let ids = Arc::new(read());
        *kept = Some((moves, Arc::clone(&ids)));
        ids
    }
}

impl<S: Store> Shared<S> {
    /// The ids of the sessions parked on this machine
    /// ([`super::stands::parked_here`]), as last read while nothing
    /// said they may have moved.
    pub(in crate::node) fn parks_here(&self) -> Arc<HashSet<String>> {
        let read = || super::stands::parked_here(&self.parked, &self.held);
        self.parks.here(read)
    }

    /// Takes in that a park's marker moved: the parks are read
    /// again, and the sessions' watches are woken to be told how
    /// each stands now.
    pub(in crate::node) fn parks_moved(&self) {
        self.parks.moved();
        self.said.sessions_moved();
    }

    /// Watches the two folders the parks are read of, of what is
    /// `held` and of what is `parked`, as a node does as it starts.
    /// The reading of the parks is kept from then on where both are
    /// watched, and by no node that can't watch one.
    pub(in crate::node) fn watches_both(&self, held: &Path, parked: &Path) -> [Watched; 2] {
        let both = [
            watched(held, "what is held"),
            watched(parked, "what is parked"),
        ];
        if both.iter().all(|(watcher, _)| watcher.is_some()) {
            self.parks.watched();
        }
        both
    }
}

/// Watches a folder of records, of what is held or what is parked,
/// or, when it can't be watched, says so: `what` it holds is then
/// read again only as a presence changes, so its change waits on the
/// next one.
fn watched(folder: &Path, what: &str) -> Watched {
    match crate::hold::watch(folder) {
        Ok((watcher, changed)) => (Some(watcher), changed),
        Err(error) => {
            said!("{what} isn't watched, so is read again only as a presence changes: {error}");
            (None, mpsc::unbounded_channel().1)
        }
    }
}
