//! Scratch folders, for what a run lays out on the way and never keeps:
//! readable by this account alone, since a bundle and a chain's key pass
//! through one unsealed, and removed with everything in them when done.

use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{Doing, Result};

/// A folder of its own, removed when it's dropped.
#[derive(Debug)]
pub struct Scratch {
    path: PathBuf,
}

/// How many scratch folders this process has made, so no two share a name.
static MADE: AtomicU64 = AtomicU64::new(0);

impl Scratch {
    /// A scratch folder in the system's temporary folder, TMPDIR's if set,
    /// or /tmp when that can't hold one, as Python's tempfile fell back:
    /// a shell's TMPDIR can name a folder since removed.
    pub fn new() -> Result<Scratch> {
        Scratch::within_first(&[&std::env::temp_dir(), Path::new("/tmp")])
    }

    /// A scratch folder in the first of the folders that can hold one,
    /// failing as the first did when none can.
    fn within_first(parents: &[&Path]) -> Result<Scratch> {
        let mut first = None;
        for parent in parents {
            match Scratch::within(parent) {
                Ok(scratch) => return Ok(scratch),
                Err(error) => {
                    first.get_or_insert(error);
                }
            }
        }
        Err(first.expect("there's a folder to try"))
    }

    /// A scratch folder inside the one given.
    pub fn within(parent: &Path) -> Result<Scratch> {
        loop {
            let made = MADE.fetch_add(1, Ordering::Relaxed);
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.subsec_nanos());
            let path = parent.join(format!(
                "quest-backup-{}-{made}-{now:08x}",
                std::process::id()
            ));
            match DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => return Ok(Scratch { path }),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => {
                    return Err(error)
                        .doing(|| format!("making a scratch folder in {}", parent.display()));
                }
            }
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A path inside the folder.
    pub fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // What's left behind is only scratch, in a folder no one else can
        // read, so a removal that fails costs space and nothing else.
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scratch_folder_goes_in_the_next_folder_when_the_first_is_gone() {
        let parent = Scratch::new().unwrap();
        let gone = parent.join("gone");

        let scratch = Scratch::within_first(&[&gone, parent.path()]).unwrap();

        assert_eq!(scratch.path().parent(), Some(parent.path()));
    }

    #[test]
    fn with_nowhere_to_go_it_fails_as_the_first_folder_did() {
        let parent = Scratch::new().unwrap();
        let gone = parent.join("gone");
        let also = parent.join("also");

        let failed = Scratch::within_first(&[&gone, &also]).unwrap_err();

        assert!(failed.to_string().contains("gone"), "{failed}");
    }
}
