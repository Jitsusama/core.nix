//! The locks that keep a writers' hold: a file another program holds
//! locked for as long as it works the disk hard, as a machine's run of
//! work holds one for its length. Where a mark holds until its holder
//! takes it down, and so needs a longest age for the holder that died
//! first, a lock is let go by the kernel with its last holder, so one
//! holds for exactly as long as the work does. The guard opens none of
//! the files and takes no lock to ask: a lock it took, even for a
//! moment, would refuse whoever asked for the file without waiting.

use std::io;
use std::path::{Path, PathBuf};

/// How many entries of a folder named for its locks are looked at: a
/// folder of the runs in hand holds a few, and one named by mistake,
/// as a store is, mustn't keep a step listing it.
#[cfg(target_os = "linux")]
const WIDEST: usize = 4096;

/// The files `declared` stand for, each with what the kernel's list of
/// locks names it by: a file as itself and a folder as every file
/// straight in it, neither through a link. One that isn't there, or
/// won't be looked at, stands for nothing.
#[cfg(target_os = "linux")]
fn files(declared: &[PathBuf]) -> Vec<(PathBuf, (u32, u32, u64))> {
    use std::os::unix::fs::MetadataExt;
    let named = |found: &std::fs::Metadata| {
        let device = found.dev();
        let (major, minor) = (rustix::fs::major(device), rustix::fs::minor(device));
        (major, minor, found.ino())
    };
    let mut files = Vec::new();
    for path in declared {
        let Ok(found) = std::fs::symlink_metadata(path) else {
            continue;
        };
        if found.is_file() {
            files.push((path.clone(), named(&found)));
        } else if found.is_dir()
            && let Ok(entries) = std::fs::read_dir(path)
        {
            for entry in entries.take(WIDEST).flatten() {
                if let Ok(found) = entry.metadata()
                    && found.is_file()
                {
                    files.push((entry.path(), named(&found)));
                }
            }
        }
    }
    files
}

/// The first of the files `declared` stand for that another holds
/// locked now, by the kernel's list of locks at `listing`, where one
/// is. The list is read only where a file stands to be asked after,
/// and once more where it names none of them: the kernel lists its
/// locks a page at a time, and one taken or let go elsewhere meanwhile
/// can leave a held lock out of a reading.
#[cfg(target_os = "linux")]
pub(super) fn held(declared: &[PathBuf], listing: &Path) -> io::Result<Option<PathBuf>> {
    let files = files(declared);
    if files.is_empty() {
        return Ok(None);
    }
    let named: Vec<_> = files.iter().map(|(_, named)| *named).collect();
    for _ in 0..2 {
        let listed = std::fs::read_to_string(listing)?;
        if let Some(found) = crate::linux::locked(&listed, &named) {
            return Ok(files.into_iter().nth(found).map(|(path, _)| path));
        }
    }
    Ok(None)
}

/// A Mac's kernel lists no locks, so a machine that names some there
/// is told that none holds anything.
#[cfg(target_os = "macos")]
pub(super) fn held(declared: &[PathBuf], _listing: &Path) -> io::Result<Option<PathBuf>> {
    if declared.is_empty() {
        return Ok(None);
    }
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "a Mac's kernel lists no locks",
    ))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::held;
    use std::fs;
    use std::os::unix::fs::MetadataExt;
    use std::path::Path;

    /// The line the kernel's list has for a lock of `kind` held on
    /// `file`, or waited for where `waits`.
    fn line(file: &Path, kind: &str, waits: bool) -> String {
        let found = fs::metadata(file).unwrap();
        let (major, minor) = (
            rustix::fs::major(found.dev()),
            rustix::fs::minor(found.dev()),
        );
        let arrow = if waits { "-> " } else { "" };
        let inode = found.ino();
        format!("1: {arrow}{kind}  ADVISORY  WRITE 4242 {major:02x}:{minor:02x}:{inode} 0 EOF\n")
    }

    // Read as written: a device's two numbers in hex, the file's own
    // in tens, which a case on whatever disk the suite runs on can't
    // hold, its numbers being what they happen to be.
    #[test]
    fn the_list_names_a_device_in_hex_and_a_file_in_tens() {
        use crate::linux::locked;
        let listed = "7: FLOCK  ADVISORY  WRITE 911 fd:1a:4660 0 EOF\n\
                      8: POSIX  ADVISORY  READ 912 10:11:12 0 EOF\n";
        let files = [(253, 26, 4661), (253, 1, 4660), (253, 26, 4660)];
        assert_eq!(locked(listed, &files), Some(2), "by all three numbers");
        assert_eq!(locked(listed, &[(10, 11, 12)]), None, "10 and 11 in tens");
        assert_eq!(locked(listed, &[(16, 17, 12)]), Some(0), "10 and 11 in hex");
        assert_eq!(locked(listed, &[(16, 17, 18)]), None, "a file's in hex");
        assert_eq!(locked("", &files), None, "an empty list");
        assert_eq!(locked(listed, &[]), None, "no file asked after");
    }

    #[test]
    fn a_file_another_holds_locked_holds_and_one_waited_for_leased_or_unnamed_doesnt() {
        let dir = tempfile::tempdir().unwrap();
        let runs = dir.path().join("runs");
        fs::create_dir(&runs).unwrap();
        let (run, other) = (runs.join("1.2.3.run"), runs.join("4.5.6.run"));
        let (alone, beside) = (dir.path().join("switch.lock"), dir.path().join("beside"));
        for file in [&run, &other, &alone, &beside] {
            fs::write(file, "").unwrap();
        }
        // A folder inside the folder named, and a link to a file that
        // is locked: neither is a file straight in it.
        fs::create_dir(runs.join("deeper")).unwrap();
        std::os::unix::fs::symlink(&beside, runs.join("linked")).unwrap();
        let listing = dir.path().join("locks");
        let declared = [runs.clone(), alone.clone(), dir.path().join("never made")];
        let asked = |listed: &str| {
            fs::write(&listing, listed).unwrap();
            held(&declared, &listing).unwrap()
        };
        let unheld = [
            String::new(),
            line(&beside, "FLOCK", false),
            line(&run, "FLOCK", true),
            line(&run, "LEASE", false),
            line(&runs, "FLOCK", false),
        ];
        assert_eq!(
            asked(&unheld.concat()),
            None,
            "a lock on a file not named, a wait for one named, a lease of it or a lock \
             on the folder itself was taken for a lock held on a file named"
        );
        for (file, kind) in [(&other, "FLOCK"), (&alone, "POSIX"), (&run, "OFDLCK")] {
            let listed = format!("{}{}", unheld.concat(), line(file, kind, false));
            assert_eq!(
                asked(&listed).as_deref(),
                Some(file.as_path()),
                "a {kind} lock held on a file named, or on one straight in a folder named"
            );
        }
        fs::remove_file(&listing).unwrap();
        assert!(
            held(&declared, &listing).is_err(),
            "a list that won't read was taken for one that names no lock"
        );
        let none = [dir.path().join("never made")];
        assert_eq!(
            held(&none, &listing).ok(),
            Some(None),
            "with no file to ask after the list isn't read at all"
        );
    }
}
