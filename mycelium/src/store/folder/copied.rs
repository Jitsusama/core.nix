//! The names of the copies a closed folder keeps, held in memory
//! while a watch hears their folder.
//!
//! A closed folder is listed with each copy kept of a file written
//! there, whatever became of the file, and whoever judges a listing
//! asks which names a copy is kept of. Read from the disk, either is
//! a listing of every copy there is, and a node's links ask it many
//! times a second on the one thread they share.
//!
//! So the names are read from the disk once and kept, and brought up
//! to each copy that is kept or goes. A watch of the copies' folder
//! tells of every one, whichever process of the account moved it
//! ([`Copied::moved`]); and one the folder itself keeps, writes or
//! lets go alone is told as it does ([`Copied::tells`]), so a
//! store's own word is named at its next ask, with no wait for the
//! watch. Each is told by a look at what stands under the name,
//! made with the names held, so two that tell of one name leave
//! what the later look found.
//!
//! Nothing is kept unless a watch hears the folder
//! ([`Copied::hear`]): with none, each ask lists the disk. What is
//! kept is let go whole, never mended, where a watch ends, where
//! one may have missed something ([`Copied::missed`]) or tells of
//! the folder itself moving or going, and [`STANDS`] after it was
//! read, whatever was told, so a copy no watch told of is named, or
//! named no more, within that.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

/// How long the names kept stand before the folder is listed again:
/// the longest a copy that moved with nothing told of it is named as
/// it stood before.
const STANDS: Duration = Duration::from_secs(60);

/// How the name of a write staged among the copies ends: no copy.
pub(super) const STAGED: &str = ".mycelium.tmp";

/// What is held of a folder's copies.
#[derive(Debug, Default)]
struct Held {
    /// How many watches hear the folder, and the folder they hear.
    heard: usize,
    at: Option<PathBuf>,
    /// The names kept, and when they were read from the disk.
    kept: Option<(Arc<BTreeSet<String>>, Instant)>,
    /// How often what was kept was let go, so a listing read across
    /// one isn't kept.
    let_go: u64,
    /// How many listings are being read from the disk now.
    reading: usize,
    /// Each name told of while one was being read, with whether a
    /// copy stood under it: the reading may have passed its place
    /// before it moved.
    told: Vec<(String, bool)>,
}

impl Held {
    /// Lets go what is kept, so the next ask lists the disk.
    fn lets_go(&mut self) {
        self.kept = None;
        self.let_go += 1;
        self.told.clear();
    }

    /// Notes that a copy stands under `name`, or none does, as
    /// `stands` finds it now: nothing where no names are kept and
    /// none are being read.
    fn tells(&mut self, name: &str, stands: impl FnOnce() -> bool) {
        if self.kept.is_none() && self.reading == 0 {
            return;
        }
        let stands = stands();
        if self.reading > 0 {
            self.told.push((name.to_owned(), stands));
        }
        if let Some((names, _)) = self.kept.as_mut()
            && names.contains(name) != stands
        {
            // Copied only where an ask still holds the names.
            let names = Arc::make_mut(names);
            if stands {
                names.insert(name.to_owned());
            } else {
                names.remove(name);
            }
        }
    }
}

/// The names of a folder's copies, shared by every opening of the
/// folder they are kept for.
#[derive(Debug, Default)]
pub struct Copied(Mutex<Held>);

/// A watch that hears the copies' folder, counted while it stands.
#[derive(Debug)]
pub struct Heard(Arc<Copied>);

impl Drop for Heard {
    fn drop(&mut self) {
        let mut held = self.0.held();
        held.heard = held.heard.saturating_sub(1);
        // A copy that moves from here goes unheard.
        held.lets_go();
    }
}

impl Copied {
    /// What is held, whether or not a thread that held it went on:
    /// each change to it is whole.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Counts a watch of `folder`, which keeps the copies, from now
    /// until what this answers is dropped. Nothing is kept while no
    /// watch stands, so none that begins finds names read before it.
    #[must_use]
    pub fn hear(self: &Arc<Self>, folder: PathBuf) -> Heard {
        let mut held = self.held();
        held.heard += 1;
        held.at = Some(folder);
        Heard(Arc::clone(self))
    }

    /// The names of the copies as of `now`: those kept, where they
    /// stand, and else what `list` reads from the disk, which is
    /// kept, with each name told of while it was read, where a watch
    /// hears the folder and nothing was let go meanwhile.
    pub(super) fn names(
        &self,
        now: Instant,
        list: impl FnOnce() -> io::Result<Vec<String>>,
    ) -> io::Result<Arc<BTreeSet<String>>> {
        let begun = {
            let mut held = self.held();
            if let Some((names, at)) = &held.kept
                && now.saturating_duration_since(*at) < STANDS
            {
                return Ok(Arc::clone(names));
            }
            (held.heard > 0).then(|| {
                held.reading += 1;
                held.let_go
            })
        };
        let listed = list();
        let Some(begun) = begun else {
            return Ok(Arc::new(listed?.into_iter().collect()));
        };
        let mut held = self.held();
        held.reading = held.reading.saturating_sub(1);
        let told = if held.reading == 0 {
            std::mem::take(&mut held.told)
        } else {
            held.told.clone()
        };
        let mut names: BTreeSet<String> = listed?.into_iter().collect();
        for (name, stands) in told {
            if stands {
                names.insert(name);
            } else {
                names.remove(&name);
            }
        }
        let names = Arc::new(names);
        if held.let_go == begun {
            held.kept = Some((Arc::clone(&names), now));
        }
        Ok(names)
    }

    /// Notes that a copy stands under `name`, or none does, as
    /// `stands` finds it: asked with the names held, so what a later
    /// look found is never laid under what an earlier one did.
    pub fn tells(&self, name: &str, stands: impl FnOnce() -> bool) {
        self.held().tells(name, stands);
    }

    /// Takes a watch's word that `path` moved: a name in the folder
    /// heard is looked at, never followed, and told of; the folder
    /// itself, which moved or went with whatever it held, lets go
    /// what is kept. A write staged there names no copy, and a path
    /// anywhere else, or while no watch hears the folder, is nothing
    /// to this.
    pub fn moved(&self, path: &Path) {
        let mut held = self.held();
        let (itself, within) = match held.at.as_deref() {
            Some(at) if held.heard > 0 => (path == at, path.parent() == Some(at)),
            _ => return,
        };
        if itself {
            return held.lets_go();
        }
        let name = path.file_name().and_then(|name| name.to_str());
        if let Some(name) = name.filter(|name| within && !name.ends_with(STAGED)) {
            let plain = || path.symlink_metadata().is_ok_and(|found| found.is_file());
            held.tells(name, plain);
        }
    }

    /// Lets go what is kept, a watch having failed, overflowed or
    /// named nothing: it may have missed any copy.
    pub fn missed(&self) {
        self.held().lets_go();
    }
}
