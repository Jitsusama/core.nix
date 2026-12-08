//! Writing one of the net's small files whole while another process
//! writes it too.
//!
//! At 15:15 on 16 November two `ready`s wrote one file through one shared
//! partial: the first rename took it, and the second failed with "No such
//! file or directory". So each writer's partial is its own. Until 7
//! December a lock beside the file kept a read, a change and a write
//! together, for the files `ready` kept its order of heads in, which went
//! with that order.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// Write `text` to `path` whole, by a rename, so a reader never sees half.
/// The partial is named for this process and this write, so two writers
/// at once never rename each other's.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let write = WRITES.fetch_add(1, Ordering::Relaxed);
    let partial = path.with_extension(format!("{}-{write}.partial", std::process::id()));
    let written = fs::write(&partial, text).and_then(|()| fs::rename(&partial, path));
    if written.is_err() {
        let _ = fs::remove_file(&partial);
    }
    written.map_err(|error| format!("writing {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::thread;

    /// A folder of the test's own, emptied first and removed once it ends.
    struct Folder(PathBuf);

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn folder(name: &str) -> Folder {
        let root =
            std::env::temp_dir().join(format!("merge-net-whole-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("made");
        Folder(root)
    }

    #[test]
    fn writers_at_once_each_write_the_file_whole() {
        let folder = folder("at-once");
        let path = folder.0.join("hold.json");
        let failed: Vec<String> = thread::scope(|scope| {
            let writers: Vec<_> = (0..8)
                .map(|writer| {
                    let path = &path;
                    scope.spawn(move || {
                        (0..100)
                            .filter_map(|time| write(path, &format!("{writer} {time}\n")).err())
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            writers
                .into_iter()
                .flat_map(|writer| writer.join().expect("a writer"))
                .collect()
        });
        assert!(
            failed.is_empty(),
            "{} of 800 writes at once failed, as at 15:15 on 16 November: {:?}",
            failed.len(),
            failed.first()
        );
        let left = fs::read_dir(path.parent().expect("its folder"))
            .expect("the folder")
            .count();
        assert_eq!(
            left, 1,
            "writes at once left {left} files where one is kept"
        );
        let kept = fs::read_to_string(&path).expect("the file");
        let whole = kept.strip_suffix('\n').is_some_and(|line| {
            line.split(' ').count() == 2 && line.split(' ').all(|n| n.parse::<u32>().is_ok())
        });
        assert!(
            whole,
            "the file kept wasn't one writer's words whole: {kept:?}"
        );
    }

    #[test]
    fn a_write_that_fails_leaves_no_partial_behind() {
        let folder = folder("fails");
        let path = folder.0.join("quick.json");
        // A folder with something in it where the file goes: the partial
        // is written, and its rename onto the folder fails.
        fs::create_dir_all(path.join("in-the-way")).expect("made");
        assert!(
            write(&path, "{}\n").is_err(),
            "a rename onto a folder was taken as written"
        );
        let left: Vec<_> = fs::read_dir(&folder.0)
            .expect("the folder")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(
            left.len(),
            1,
            "a failed write left its partial behind: {left:?}"
        );
    }
}
