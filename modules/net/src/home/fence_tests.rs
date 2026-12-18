//! Whether an asker shares the daemon's mount namespace, read from a
//! stand-in for the kernel's process folder.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::beside;

/// A stand-in process folder named for `case`, in which the reader is
/// in `ours` and each of `others` is a process number and its namespace.
pub(in crate::home) fn fenced_processes(case: &str, ours: &str, others: &[(u32, &str)]) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("net-fence-{case}-{}", std::process::id()));
    std::fs::remove_dir_all(&folder).ok();
    let named = |process: &str, namespace: &str| {
        let ns = folder.join(process).join("ns");
        std::fs::create_dir_all(&ns).expect("its ns folder");
        symlink(namespace, ns.join("mnt")).expect("its mount namespace");
    };
    named("self", ours);
    for (process, namespace) in others {
        named(&process.to_string(), namespace);
    }
    folder
}

#[test]
fn a_process_in_the_readers_namespace_stands_beside_it() {
    let at = fenced_processes("beside", "mnt:[1]", &[(7, "mnt:[1]"), (8, "mnt:[2]")]);
    assert!(beside(&at, 7), "the same namespace is beside it");
    assert!(!beside(&at, 8), "a fence's namespace isn't");
    assert!(!beside(&at, 9), "a process that can't be read isn't");
    assert!(
        !beside(Path::new("/nonexistent"), 7),
        "nor where nothing is read"
    );
    std::fs::remove_dir_all(&at).ok();
}

#[test]
fn this_process_stands_beside_itself_by_the_kernels_word() {
    assert!(
        beside(Path::new(who_asked::PROCESSES), std::process::id()),
        "a process shares its own mount namespace"
    );
}
