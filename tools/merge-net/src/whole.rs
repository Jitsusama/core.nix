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
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Write `text` to `path` whole, by a rename, so a reader never sees half.
/// The partial is named for this process and this write, so two writers
/// at once never rename each other's.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    let partial = partial(path);
    let written = fs::write(&partial, text).and_then(|()| fs::rename(&partial, path));
    if written.is_err() {
        let _ = fs::remove_file(&partial);
    }
    written.map_err(|error| format!("writing {}: {error}", path.display()))
}

/// Write `text` to `path` whole where nothing stands there, and say
/// whether it was written: what stands is left as it is. By a link, which
/// is made or refused in one step, so of two writers at once one takes
/// the name and the other is told it is taken. Asking whether the file is
/// there and then writing it let both write: on 13 December two findings
/// of one second, each from a thread of its own, took one name and one
/// was lost. Between the link and the partial's going the words stand
/// under both names, so whoever reads the folder passes over partials. A
/// disk that makes no links refuses every such write, and the refusal
/// says so, rather than writing as before where two could take one name.
pub fn write_new(path: &Path, text: &str) -> Result<bool, String> {
    let partial = partial(path);
    let written = fs::write(&partial, text).and_then(|()| fs::hard_link(&partial, path));
    let _ = fs::remove_file(&partial);
    match written {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(format!("writing {}: {error}", path.display())),
    }
}

/// The partial a write of `path` goes through, this process's and this
/// write's own.
fn partial(path: &Path) -> PathBuf {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let write = WRITES.fetch_add(1, Ordering::Relaxed);
    path.with_extension(format!("{}-{write}.partial", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn of_writers_at_once_of_a_new_file_one_writes_it_and_the_rest_are_told() {
        // Long words, so a file written in place would be read half done.
        let words = |writer: usize| format!("{writer} {}\n", "x".repeat(1 << 16));
        let folder = folder("new-at-once");
        for round in 0..100 {
            let path = folder.0.join(format!("{round}.json"));
            let written = std::sync::atomic::AtomicBool::new(false);
            let (wrote, halves) = thread::scope(|scope| {
                let reader = scope.spawn(|| {
                    let mut halves = Vec::new();
                    while !written.load(Ordering::SeqCst) {
                        if let Ok(read) = fs::read_to_string(&path)
                            && read.len() != words(0).len()
                        {
                            halves.push(read.len());
                        }
                    }
                    halves
                });
                let writers: Vec<_> = (0..8)
                    .map(|writer| {
                        let path = &path;
                        scope.spawn(move || {
                            let wrote = write_new(path, &words(writer));
                            (writer, wrote.expect("a new file is written or left"))
                        })
                    })
                    .collect();
                let wrote: Vec<(usize, bool)> = writers
                    .into_iter()
                    .map(|writer| writer.join().expect("a writer"))
                    .collect();
                written.store(true, Ordering::SeqCst);
                (wrote, reader.join().expect("the reader"))
            });
            assert!(
                halves.is_empty(),
                "a new file was read before it was whole, at these lengths: {halves:?}"
            );
            let took: Vec<usize> = wrote
                .iter()
                .filter(|(_, wrote)| *wrote)
                .map(|(writer, _)| *writer)
                .collect();
            assert_eq!(
                took.len(),
                1,
                "of eight writers of one new file, these were told they wrote it: {took:?}"
            );
            let kept = fs::read_to_string(&path).expect("the file");
            assert!(
                kept == words(took[0]),
                "the file kept isn't the words of writer {}, who was told it wrote it",
                took[0]
            );
        }
        let left = fs::read_dir(&folder.0).expect("the folder").count();
        assert_eq!(left, 100, "a hundred new files left {left} behind");
    }

    #[test]
    fn a_new_file_where_one_stands_is_left_as_it_was() {
        let folder = folder("new-stands");
        let path = folder.0.join("kept.json");
        write(&path, "first\n").expect("written");
        assert_eq!(
            write_new(&path, "second\n"),
            Ok(false),
            "a new file was written where one stood"
        );
        let kept = fs::read_to_string(&path).expect("the file");
        assert_eq!(kept, "first\n", "what stood was written over");
        let left = fs::read_dir(&folder.0).expect("the folder").count();
        assert_eq!(left, 1, "a refused new file left its partial behind");
    }
}
