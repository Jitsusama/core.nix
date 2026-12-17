//! Where the watch on pi's logs looks for a new project's folder, and
//! when: only once it has heard that a root itself was written in.
//!
//! The watch once listed every root again after each batch of writes it
//! heard, asked of each entry whether it is a folder and held the list
//! against every folder watched, so that a new project's first log is
//! read at once. With some ninety sessions writing that is many batches a
//! second over hundreds of folders: on 17 December it was most of what
//! the daemon spent between two passes, 250 ms of processor in 330 s. A
//! folder made in a root is itself a write the root's watch hears, so a
//! batch that names no root made none, and the one road by which a
//! making can go unheard is the kernel's overflow, which is heard as `/`.

use super::Watches;
use std::path::{Path, PathBuf};

/// The roots pi's logs are under: this machine's sessions and each other
/// machine's.
pub(super) struct Projects {
    roots: Vec<PathBuf>,
    /// How many times the roots were listed, which the cases count.
    #[cfg(test)]
    pub(super) listed: usize,
}

impl Projects {
    pub(super) fn under(roots: Vec<PathBuf>) -> Projects {
        Projects {
            roots,
            #[cfg(test)]
            listed: 0,
        }
    }

    /// The roots and each project folder in them, as they stand now.
    pub(super) fn all(&mut self) -> Vec<PathBuf> {
        #[cfg(test)]
        {
            self.listed += 1;
        }
        let within = |root: &PathBuf| {
            let entries = std::fs::read_dir(root).into_iter().flatten().flatten();
            let folders = entries
                .map(|entry| entry.path())
                .filter(|path| path.is_dir());
            std::iter::once(root.clone()).chain(folders)
        };
        self.roots.iter().flat_map(within).collect()
    }

    /// Watches each project folder made since the roots were last listed,
    /// where the batch heard in `touched` says one may have been: it
    /// names a root, or `/` for an overflow.
    pub(super) fn heard(&mut self, touched: &[PathBuf], watches: &Watches) {
        let anywhere = Path::new("/");
        let made = |path: &PathBuf| path == anywhere || self.roots.contains(path);
        if touched.iter().any(made) {
            watches.follow(self.all());
        }
    }
}

#[cfg(test)]
#[path = "daemon_folders_tests.rs"]
mod tests;
