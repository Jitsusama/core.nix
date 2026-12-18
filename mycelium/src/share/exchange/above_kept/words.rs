//! What a hypha's README says, kept by the stamp the system gives
//! it: the hypha it names above its own, as its front matter's
//! `parent` words it, and the realm it said it is of.
//!
//! The walks up the READMEs ask the first at every hypha on their
//! way. One ask of whether a hypha shared only for those under it
//! is spent walks from each hypha this machine shares to its root,
//! and read each README whole at every step: some 5,700 of them,
//! 60 MB, at a node sharing 1,022 hyphae, in the second a worker's
//! hypha was taken up. So each word is kept with the README's
//! stamp and which folder its hypha's was, as the store keeps a
//! machine's row, and read again where either is another.
//!
//! What is kept is the README's own word alone. Which record that
//! word stands for is asked of the disk at each ask
//! ([`Places::named_here`]), since a record comes and goes under
//! a README that stands.
//!
//! Nothing is kept of a README that is no plain file in a folder
//! that is one: a link at either is read through by one reader and
//! refused by another, and its own stamp says nothing of where it
//! leads. Nor of one that isn't there or couldn't be read, nor of
//! one read too soon after its last change to be sure of.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use rustix::fs::FileType;

use super::super::{Places, parent, readme_at};
use crate::store::folders::rows::{Stamp, now};

#[cfg(test)]
thread_local! {
    /// How many times this thread has read a hypha's README to ask
    /// which hypha it names above its own, so a test can tell an ask
    /// that read one from one that didn't.
    pub(in crate::share::exchange) static NAMED_READ: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// The hypha a README names above its own, as the README words it:
/// its front matter's `parent`, and none where it names none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::share::exchange) struct Named(pub(in crate::share::exchange) Option<String>);

/// Which folder stands at a path, itself and no link followed: its
/// device, its inode, and its kind with who may read it. Its times
/// say nothing here, since they move as anything is laid in it.
type Which = (i128, u64, u64);

/// What is kept of a hypha's README as it was last read.
struct Words {
    /// Which folder the hypha's was then.
    folder: Which,
    /// The README's stamp then.
    readme: Stamp,
    /// The hypha it names above its own, where that was asked.
    above: Option<Named>,
    /// The realm it said it is of, where a look read it say so.
    realm: Option<String>,
}

/// What is kept of each README, by where it is.
static WORDS: LazyLock<Mutex<HashMap<PathBuf, Words>>> = LazyLock::new(Mutex::default);

/// What is kept of each README, held only while it is looked up
/// or written, never while a README is read: the looks of several
/// links ask beside each other.
fn words() -> MutexGuard<'static, HashMap<PathBuf, Words>> {
    WORDS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A hypha's README as an ask finds it, before it is read: by
/// which what was kept of it is known to stand, and what is read
/// of it now is kept.
pub(super) struct Found {
    /// Where the README is.
    readme: PathBuf,
    /// Which folder its hypha's is and the README's stamp, each
    /// asked of the path itself: none where either can't be asked,
    /// the folder is no folder or the README no plain file.
    stamps: Option<(Which, Stamp)>,
    /// When it was asked, before the stamps were taken, so a
    /// README written after them reads as no longer settled than
    /// it is.
    now: i128,
}

impl Found {
    /// The README of the hypha whose record is `folder`, as it
    /// stands now.
    pub(super) fn in_record(folder: &Path) -> Self {
        let readme = folder.join("README.md");
        let now = now();
        let stamps = || {
            let folder = rustix::fs::lstat(folder).ok()?;
            let file = rustix::fs::lstat(&readme).ok()?;
            let plain = FileType::from_raw_mode(folder.st_mode) == FileType::Directory
                && FileType::from_raw_mode(file.st_mode) == FileType::RegularFile;
            let which: Which = (
                i128::from(folder.st_dev),
                folder.st_ino,
                u64::from(folder.st_mode),
            );
            plain.then(|| (which, Stamp::of(&file)))
        };
        let stamps = stamps();
        Self {
            readme,
            stamps,
            now,
        }
    }

    /// What `word` reads of what is kept of this README, where it
    /// and its hypha's folder are the ones they were as that was
    /// kept.
    fn kept<T>(&self, word: impl FnOnce(&Words) -> Option<T>) -> Option<T> {
        let (folder, readme) = self.stamps.as_ref()?;
        let words = words();
        let kept = words.get(&self.readme)?;
        let stands = kept.folder == *folder && kept.readme == *readme;
        stands.then(|| word(kept)).flatten()
    }

    /// Keeps what `word` writes of this README as it was just
    /// read, beside what else is kept of it where it stands as it
    /// did then. Where it can't be kept, nothing kept of it is
    /// left.
    fn keep(&self, word: impl FnOnce(&mut Words)) {
        let mut words = words();
        let settled = self.stamps.filter(|(_, readme)| !readme.fresh(self.now));
        let Some((folder, readme)) = settled else {
            words.remove(&self.readme);
            return;
        };
        let anew = || Words {
            folder,
            readme,
            above: None,
            realm: None,
        };
        let kept = words.entry(self.readme.clone()).or_insert_with(anew);
        if kept.folder != folder || kept.readme != readme {
            *kept = anew();
        }
        word(kept);
    }

    /// Whether this README said it is `realm`'s as a look last
    /// read it, and stands as it did then.
    pub(super) fn said_of(&self, realm: &str) -> bool {
        let said = |kept: &Words| (kept.realm.as_deref() == Some(realm)).then_some(());
        self.kept(said).is_some()
    }

    /// Keeps whether this README, as a look just read it, `says`
    /// it is `realm`'s: only that it does is kept, since one that
    /// couldn't be read says the same as one that doesn't.
    pub(super) fn keep_realm(&self, realm: &str, says: bool) {
        self.keep(|kept| kept.realm = says.then(|| realm.to_owned()));
    }
}

impl Places {
    /// The hypha the README of hypha `id` names above its own, as
    /// the README words it ([`Named`]), with no record asked for
    /// ([`Self::named_here`]): none where no README is there.
    /// Answered without reading where it was read before and it
    /// and its hypha's folder are the ones they were then.
    ///
    /// # Errors
    ///
    /// When the README is there and can't be read ([`readme_at`]).
    pub(in crate::share::exchange) fn parent_word(&self, id: &str) -> io::Result<Option<Named>> {
        let found = Found::in_record(&self.record(id));
        if let Some(named) = found.kept(|kept| kept.above.clone()) {
            return Ok(Some(named));
        }
        #[cfg(test)]
        NAMED_READ.set(NAMED_READ.get() + 1);
        let readme = readme_at(&found.readme)?;
        let named = readme.map(|readme| Named(parent(&readme)));
        if let Some(named) = &named {
            found.keep(|kept| kept.above = Some(named.clone()));
        }
        Ok(named)
    }
}
