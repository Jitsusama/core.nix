//! A folder of its own for each test that needs files on a disk. The tests
//! run as threads of one process, so a folder named by the process and a
//! fixed word alone is shared by any two tests that pick the same word, and
//! one removes it under the other. Each folder here is numbered as well, so
//! no two are ever the same, and goes when its test is done, failing or not.
#![cfg(test)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// How many folders this process has made, which numbers the next.
static MADE: AtomicU32 = AtomicU32::new(0);

/// An empty folder under the system's temporary one, removed when dropped.
pub struct TestFolder(PathBuf);

impl TestFolder {
    /// A new folder, its name saying `what` it holds, so one left by a
    /// killed run says which test made it.
    pub fn new(what: &str) -> Self {
        let number = MADE.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("reader-{what}-{}-{number}", std::process::id()));
        // A run killed before its folders went leaves them behind, and a
        // later one given the same process number would find one full.
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("a folder");
        Self(path)
    }
}

impl std::ops::Deref for TestFolder {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TestFolder {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        // A failure to remove it is left unsaid: a test already unwinding
        // from a panic would abort on a second one, and lose its message.
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn two_folders_asked_for_by_the_same_word_are_two_and_each_goes_when_dropped() {
    let (one, other) = (TestFolder::new("same"), TestFolder::new("same"));
    assert_ne!(one.to_path_buf(), other.to_path_buf());
    let kept = one.to_path_buf();
    std::fs::write(one.join("page.md"), "# A page").expect("a file in it");
    drop(one);
    assert!(!kept.exists(), "{} is gone once dropped", kept.display());
    assert!(other.is_dir(), "{} stays while held", other.display());
}
