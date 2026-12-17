//! A watcher that takes anew a folder made again at a path it holds.
//!
//! Linux watches a folder itself and not the path it was asked by: one
//! renamed away is still the folder watched, wherever it went, and the
//! watcher still holds its old path. Asked to watch that path again,
//! notify's watcher finds it held as asked and asks the system nothing,
//! so the folder made in its place is never heard. A link moves this
//! machine's own record of a quest aside to take the other end's copy,
//! and the record written in its place is such a folder: every link of
//! the machine that watched the record before went on watching the one
//! moved aside, and said nothing written in the new one until its node
//! started again.
//!
//! So this keeps which folder stood at each path as the watcher was
//! asked to watch it, and where another stands there at the next ask it
//! has the watcher give the path back first, in the same change, which
//! lets the old folder go and takes the one there. A [`Watch`] asks
//! again for a record or folder it heard gone or made anew, so that ask
//! is the one that takes the new folder. macOS watches by path and
//! starts its stream again for a folder made again by itself; the
//! change asked of it there is the one it would make.
//!
//! [`Watch`]: super::watch::Watch

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use notify::{
    Config, EventHandler, PathOp, RecursiveMode, UpdatePathsError, WatchPathConfig, Watcher,
    WatcherKind,
};

/// A folder as the system names it whatever its path: its device and
/// its number there.
type Folder = (u64, u64);

/// The watcher `inner`, asked to give a path back before it watches a
/// folder made again there.
pub(super) struct Remade<W> {
    /// The watcher asked.
    inner: W,
    /// The folder that stood at each path as `inner` was last asked to
    /// watch it, for as long as nothing gave the path back.
    taken: BTreeMap<PathBuf, Folder>,
}

impl<W: Watcher + Send + 'static> Remade<W> {
    /// `inner`, taking anew each folder made again, as a [`Watch`]
    /// keeps its watcher.
    ///
    /// [`Watch`]: super::watch::Watch
    pub(super) fn boxed(inner: W) -> Box<dyn Watcher + Send> {
        Box::new(Self {
            inner,
            taken: BTreeMap::new(),
        })
    }
}

impl<W: Watcher> Remade<W> {
    /// Keeps the folder at `path` as the one `inner` is about to be
    /// asked to watch, and answers whether `inner` holds the path for
    /// another: the one it took there, since moved away. One it never
    /// took, or took and let go by itself, as it does a folder removed,
    /// has nothing to give back.
    fn holds_another(&mut self, path: &Path) -> bool {
        let now = fs::metadata(path)
            .ok()
            .map(|folder| (folder.dev(), folder.ino()));
        let was = match now {
            Some(now) => self.taken.insert(path.to_owned(), now),
            None => self.taken.remove(path),
        };
        was.is_some() && was != now && self.holds(path)
    }

    /// Whether `inner` holds `path`, or can't say what it holds.
    fn holds(&self, path: &Path) -> bool {
        match self.inner.watched_paths() {
            Ok(held) => held.iter().any(|(at, _)| at.as_path() == path),
            Err(_) => true,
        }
    }
}

impl<W: Watcher> Watcher for Remade<W> {
    fn new<F: EventHandler>(handler: F, config: Config) -> notify::Result<Self> {
        Ok(Self {
            inner: W::new(handler, config)?,
            taken: BTreeMap::new(),
        })
    }

    fn watch(&mut self, path: &Path, mode: RecursiveMode) -> notify::Result<()> {
        self.watch_with(path, WatchPathConfig::new(mode))
    }

    fn watch_with(&mut self, path: &Path, config: WatchPathConfig) -> notify::Result<()> {
        if self.holds_another(path) {
            // A path the watcher let go meanwhile has nothing to give.
            let _ = self.inner.unwatch(path);
        }
        self.inner.watch_with(path, config)
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        self.taken.remove(path);
        self.inner.unwatch(path)
    }

    /// A change that stops partway answers what is left of it, the
    /// paths given back here among it, and its asker puts that to this
    /// again. A path given back there is read as one never taken, and
    /// one whose giving back failed keeps the folder now there, so no
    /// path is given back twice.
    fn update_paths(&mut self, ops: Vec<PathOp>) -> Result<(), UpdatePathsError> {
        let mut change = Vec::with_capacity(ops.len());
        for op in ops {
            match &op {
                PathOp::Watch(path, _) if self.holds_another(path) => {
                    change.push(PathOp::unwatch(path));
                }
                PathOp::Watch(..) => {}
                PathOp::Unwatch(path) => {
                    self.taken.remove(path);
                }
            }
            change.push(op);
        }
        self.inner.update_paths(change)
    }

    fn configure(&mut self, option: Config) -> notify::Result<bool> {
        self.inner.configure(option)
    }

    fn watched_paths(&self) -> notify::Result<Vec<(PathBuf, RecursiveMode)>> {
        self.inner.watched_paths()
    }

    fn kind() -> WatcherKind {
        W::kind()
    }
}
