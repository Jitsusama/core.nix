//! The sessions parked on this machine, read once a change.
//!
//! Every kind a watch is sent says how a session stands, and one
//! parked stands so by a marker its harness laid or by the node's
//! own mark beside a parked hold ([`parked_here`]): the markers are
//! read, and every hold is listed where a marker names a wake file.
//! Read at each build, that listed the holds of a node with many
//! sessions several times a second while nothing parked or woke.
//! The reading is kept here and made again only once something says
//! it may have moved: the watch of the park markers; the node's own
//! mark of a presence it keeps for a parked hold; and a judgement of
//! the sessions, which every change under the folder of holds and
//! every minute begins, where it finds that anything the parks were
//! read of stands no more as it was then ([`ReadOf::stands`]): a
//! folder of holds as it was listed, or the markers as they were
//! looked at. A judgement had them read again whatever it found, and
//! a node at rest judges more than once a second: each marker was
//! opened three times a second while nothing moved. The reading is
//! kept only once the node watches both folders it is made of: where
//! either can't be watched, or nothing watches at all, each build
//! reads.
//!
//! A judgement looks at the markers for itself and waits on no
//! watch's word of them. A harness lays a session's marker and then
//! has it say its park, and that presence begins a judgement before
//! the watch need have said anything: one that went by the watch
//! alone read the parks as the markers before said until its word
//! came, and told a session just parked as one nothing would wake.
//!
//! A holder killed where it stands writes nothing, so its park is
//! read as ended at the next judgement, a minute on at most, which
//! asks whether each holder listed runs yet. A steer and a start
//! look for themselves.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::mpsc;

use super::stands::{kept_for, wakes_among};
use crate::hold::kept::Looked;
use crate::hold::unheld::Listed;
use crate::node::Shared;
use crate::store::Store;

/// The ids of the sessions parked on this machine, as the node says
/// how each stands ([`crate::node::standing::standing`]): those the
/// harness marked in `parked`, the node's account's folder of them,
/// that a holder may still wake ([`super::unheld::marked`]), and
/// those whose presence this node keeps for a hold in `held`
/// that is parked now, by the mark it made beside that hold. A
/// worker's session parked through its node marks its park in its
/// own account, where the node's doesn't read, so a worker machine's
/// node stood each closed, as one that quit; what the node kept is
/// its own word of the same park ([`kept_parks`]). With them, all
/// they were read of: the markers, looked at before any is read, so
/// one that moves while they are read moves from what is kept here.
fn parked_here(parked: &Path, held: &Path) -> (HashSet<String>, ReadOf) {
    let markers = Looked::at(parked, |path| {
        path.extension().is_some_and(|ext| ext == "json")
    });
    let mut listed = Listed::default();
    let mut ids = super::unheld::marked(parked, held, &mut listed);
    ids.extend(kept_parks(held, &mut listed).into_iter().map(|(id, _)| id));
    (ids, ReadOf { listed, markers })
}

/// All one reading of the parks was read of, by which it stands or
/// doesn't.
struct ReadOf {
    /// Every folder of holds it was read of, as listed then.
    listed: Listed,
    /// The folder of markers and each marker in it, as they were
    /// looked at; none where that look can't be kept
    /// ([`Looked::at`]), as while a marker is newly laid.
    markers: Option<Looked>,
}

impl ReadOf {
    /// Whether every folder of holds stands as it was listed
    /// ([`Listed::stands`]) and no marker came, went or was written
    /// since they were looked at ([`Looked::stands`]). It lists and
    /// opens nothing, and says no where the markers' look wasn't
    /// kept.
    fn stands(&self) -> bool {
        self.listed.stands() && self.markers.as_ref().is_some_and(Looked::stands)
    }
}

/// Each session whose presence this node keeps for a hold in `held`
/// that is parked now, by the mark it made beside that hold, with
/// that hold's wake file ([`parked_here`]). The holds are read, as
/// `listed` has them, only where a mark stands among them, so a
/// machine with no such session pays one listing of the folder's
/// names.
pub(in crate::node) fn kept_parks(held: &Path, listed: &mut Listed) -> Vec<(String, PathBuf)> {
    let marked = fs::read_dir(held).is_ok_and(|entries| {
        (entries.filter_map(Result::ok))
            .any(|entry| entry.path().extension().is_some_and(|ext| ext == "kept"))
    });
    if !marked {
        return Vec::new();
    }
    let holds = listed.held(held).unwrap_or_default();
    (wakes_among(held, holds).1.into_iter())
        .filter_map(|wake| {
            let id = crate::hold::read_small(&kept_for(&wake))?.trim().to_owned();
            (!id.is_empty()).then(|| (id, PathBuf::from(wake)))
        })
        .collect()
}

/// The wake files of the holds in `held`, as `listed` has them, whose
/// holders run and which no end was asked of, that are parked or that
/// this node marked to park ([`crate::hold::parked`]) as the session
/// in it asked ([`super::own::park`]). The mark comes before the
/// session says it parked and quits, and the node's mark of the
/// presence it keeps ([`kept_parks`]) only once its connection
/// closes, so a reader of [`kept_parks`] alone finds no park between
/// the two. Nothing takes the mark back, and a marked hold parks at
/// its program's next end, so a park is owed from the mark on.
pub(in crate::node) fn parking(held: &Path, listed: &mut Listed) -> HashSet<String> {
    let holds = listed.held(held).unwrap_or_default();
    (holds.iter())
        .filter(|one| !super::stands::ending(held, one))
        .filter(|one| {
            one.parked || fs::symlink_metadata(crate::hold::parked(held, &one.id)).is_ok()
        })
        .filter_map(|one| crate::hold::wake(held, &one.id).to_str().map(str::to_owned))
        .collect()
}

/// One reading of the parks, as it is kept.
struct Read {
    /// How many moves had been said when it was made: a move said
    /// while it was made has the parks read again.
    at: u64,
    /// The ids of the sessions parked here.
    ids: Arc<HashSet<String>>,
    /// All it was read of.
    of: ReadOf,
}

/// The reading of which sessions are parked here, as the node keeps
/// it.
#[derive(Default)]
pub(in crate::node) struct Parks {
    /// How many times something said the parks may have moved.
    moves: AtomicU64,
    /// The parks as last read.
    kept: Mutex<Option<Read>>,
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

    /// Takes in that the sessions are judged, which a change under
    /// the folder of holds and every minute begin: the parks may
    /// have moved unless all they were read of stands as it was
    /// ([`ReadOf::stands`]), so only then are they left as read.
    pub(in crate::node) fn judged(&self) {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        if !kept.as_ref().is_some_and(|read| read.of.stands()) {
            self.moved();
        }
    }

    /// The ids kept, or what `read` gives where none are, a move was
    /// said since or nothing is kept at all. Held while it reads, so
    /// the builds one word wakes together share one reading.
    fn here(&self, read: impl FnOnce() -> (HashSet<String>, ReadOf)) -> Arc<HashSet<String>> {
        if !self.watched.load(Ordering::Relaxed) {
            return Arc::new(read().0);
        }
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let at = self.moves.load(Ordering::Relaxed);
        if let Some(read) = &*kept
            && read.at == at
        {
            return Arc::clone(&read.ids);
        }
        let (ids, of) = read();
        let ids = Arc::new(ids);
        *kept = Some(Read {
            at,
            ids: Arc::clone(&ids),
            of,
        });
        ids
    }
}

impl<S: Store> Shared<S> {
    /// The ids of the sessions parked on this machine
    /// ([`parked_here`]), as last read while nothing said they may
    /// have moved.
    pub(in crate::node) fn parks_here(&self) -> Arc<HashSet<String>> {
        let read = || parked_here(&self.parked, &self.held);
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
