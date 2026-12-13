//! Whether a process holds a machine's claim, as the end of a link
//! with that machine does while it runs.

use std::fs;
use std::path::{Path, PathBuf};

use crate::node::asker;

/// Whether process `pid` in `procs` holds `claim`, a machine's claim,
/// as a link's end does while it runs: open, and locked whole through
/// that opening, as the kernel says of the one that took the lock. That
/// word is read first, and then the name the kernel gives the opening,
/// which asks no mount either: two mounts number their files apart, so
/// a file numbered as the claim may lie under one that answers nothing,
/// and no file is looked at but one named as the claim really is. A
/// claim opened under another name of its file is so not held.
pub(super) fn holds(procs: &Path, pid: i32, claim: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let (Ok(wanted), Ok(real)) = (fs::metadata(claim), fs::canonicalize(claim)) else {
        return false;
    };
    let process = procs.join(pid.to_string());
    let Ok(open) = fs::read_dir(process.join("fd")) else {
        return false;
    };
    open.flatten().take(asker::one::FDS_MOST).any(|entry| {
        let same = |held: fs::Metadata| held.dev() == wanted.dev() && held.ino() == wanted.ino();
        let locked = |info: String| info.lines().any(|line| locks(line, wanted.ino()));
        let named = |held: PathBuf| held == real;
        // What can't be read of an open file says no lock: one closed
        // since it was listed holds none, and a link's end runs as the
        // node's own account, which reads what its own hold open.
        fs::read_to_string(process.join("fdinfo").join(entry.file_name())).is_ok_and(locked)
            && fs::read_link(entry.path()).is_ok_and(named)
            && fs::metadata(entry.path()).is_ok_and(same)
    })
}

/// Whether `line` of what the kernel says of an open file says it
/// holds a lock on the file numbered `ino`, whole and its own, as
/// `flock` takes one: `lock:\t1: FLOCK  ADVISORY  WRITE 31 00:1d:7
/// 0 EOF`, where the last of `00:1d:7` is the file's number. The
/// kernel says a lock only of the open file that took it, and names
/// the file there, so the one reading says both: no other file set
/// in the descriptor's place between two readings passes as it.
fn locks(line: &str, ino: u64) -> bool {
    let Some(lock) = line.strip_prefix("lock:") else {
        return false;
    };
    let words: Vec<&str> = lock.split_whitespace().collect();
    let numbered = |word: &&str| {
        (word.rsplit_once(':'))
            .is_some_and(|(device, number)| device.contains(':') && number.parse() == Ok(ino))
    };
    words.contains(&"FLOCK") && words.contains(&"WRITE") && words.iter().any(numbered)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::holds;
    use crate::stand_in::holds_locked;

    // A link's end was told by any file its process held locked whole
    // that bore the claim's number, and each such file was looked at
    // to tell: two mounts number their files apart, so one under a
    // mount that had stopped answering could be among them, and a
    // look waits on its mount. The kernel names each file a process
    // holds open, and reading that name asks no mount, so a file is
    // looked at only where it is named as the claim is.
    #[test]
    fn a_claim_is_held_by_the_name_it_is_kept_under_alone() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let procs = dir.path().join("proc");
        let kept = dir.path().join("kept");
        fs::create_dir_all(&kept).expect("the claims' folder is made");
        let claim = kept.join("tern.lock");
        fs::write(&claim, "").expect("the claim's file is made");
        holds_locked(&procs.join("31"), "7", &claim);
        assert!(
            holds(&procs, 31, &claim),
            "a process holding the claim open by its own name, locked whole, was read as not \
             holding it"
        );
        let linked = dir.path().join("linked");
        std::os::unix::fs::symlink(&kept, &linked).expect("a link to the claims' folder");
        assert!(
            holds(&procs, 31, &linked.join("tern.lock")),
            "the kernel names a file by its real path, yet a claim the node reaches through a \
             link was read as not held by the process that holds it"
        );
        let other = dir.path().join("other.lock");
        fs::hard_link(&claim, &other).expect("a second name of the claim's file");
        holds_locked(&procs.join("32"), "7", &other);
        assert!(
            !holds(&procs, 32, &claim),
            "a file of the claim's number held under another name was looked at and taken \
             for the claim"
        );
    }
}
