//! The ways in this node keeps now: a line of a ways file while the
//! file names it, a way its configuration names, a make's way while the
//! node keeps its link. A machine's record outlives the node, and the
//! way that named it may be taken out while no node runs, so the node
//! reads here which ways it still keeps.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use crate::link::dial::Dial;

/// One way in a node keeps, by what tells which machine it reaches.
pub(super) struct Line {
    /// The words it goes by past a restart, where it keeps its
    /// machine's name under them ([`Dial::lasting`]).
    pub(super) words: Option<String>,
    /// Whether a file names it, which may take it out again, rather
    /// than the node's configuration or its book.
    pub(super) by_file: bool,
    /// The name its machine said over it this run, once one has
    /// ([`Dial::machine`]).
    pub(super) pinned: Box<dyn Fn() -> Option<String> + Send + Sync>,
}

impl Line {
    /// The way in `dial`, named by a file where `by_file`.
    pub(super) fn of<D: Dial>(dial: &Arc<D>, by_file: bool) -> Self {
        let pinning = Arc::clone(dial);
        Self {
            words: dial.lasting(),
            by_file,
            pinned: Box::new(move || pinning.machine()),
        }
    }
}

/// The ways in kept now, and the files the node reads more of them
/// from.
#[derive(Default)]
pub(super) struct Ways {
    kept: Mutex<Kept>,
    files: OnceLock<Vec<PathBuf>>,
}

/// Each way in kept, by the order it was.
#[derive(Default)]
struct Kept {
    lines: BTreeMap<u64, Line>,
    next: u64,
}

/// One way in while it is kept: once dropped, as the keeping of its
/// link ends, it is kept no longer.
pub(super) struct Way {
    ways: Arc<Ways>,
    line: u64,
}

/// One run of a node: when it began, and the ways in it keeps.
#[derive(Clone)]
pub(super) struct Run {
    /// When it began, in milliseconds since the epoch.
    pub(super) began: i64,
    pub(super) ways: Arc<Ways>,
}

impl Run {
    /// A run that begins now, keeping no way in yet.
    pub(super) fn now() -> Self {
        Self {
            began: jiff::Timestamp::now().as_millisecond(),
            ways: Arc::default(),
        }
    }
}

impl Ways {
    /// Keeps the way in `line` until what is returned is dropped.
    pub(super) fn keeping(self: &Arc<Self>, line: Line) -> Way {
        let mut kept = self.kept();
        let at = kept.next;
        kept.next += 1;
        kept.lines.insert(at, line);
        drop(kept);
        Way {
            ways: Arc::clone(self),
            line: at,
        }
    }

    /// Keeps `files` as the ways files this run reads; said once, as
    /// the node starts.
    pub(super) fn read_from(&self, files: Vec<PathBuf>) {
        let _ = self.files.set(files);
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Way {
    fn drop(&mut self) {
        self.ways.kept().lines.remove(&self.line);
    }
}
