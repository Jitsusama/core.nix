//! A model's own files, let go from the page cache as a load reads them.
//!
//! A load reads the model's compiled files, some 6 GB of them, through
//! the page cache, while the graphics driver takes the model's own
//! memory, charged to no group. The cache those reads leave is the
//! load's group's, and its bar (bar.rs, modules/call-transcripts'
//! barred.nix) has the group give it back only past 2 GiB: so a load
//! draws the model and up to 2 GiB more, where its room is made for
//! the model and one gibibyte (ask.rs). On 17 December 2026 a load
//! whose room was made whole took the kernel's Normal zone to 67 MiB,
//! three over its least, and stalled Joel's programs 66,234 millionths
//! of a second; the same load begun with more idle cache about stalled
//! them 1101.
//!
//! Nothing reads those files again once the model is in the graphics
//! memory: each load that day read them from the drive anew. So their
//! cache is worth nothing kept, and beside a load the kernel is told,
//! of each file of the model's folder and of its compiled copy, that
//! its cached pages aren't needed, every `EVERY` while the load runs
//! and once as it ends. That lets go what was read and is done with,
//! and leaves what is mapped, being written or still being read in.
//! It's advice only: where it's refused the load goes on as every load
//! did, and the journal says why once.
//!
//! Unproven on a real load as this is written. That the memory a load
//! takes past its room is its own files' cache is a reading of two
//! loads, and its proof is the `file` line of the group's memory.stat
//! across a load, which stays near nothing where this works. For that
//! measure a process told `SUMMARIZER_KEEPS_CACHE` keeps the cache as
//! every load did before.

use std::fs::{self, File};
use std::io;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::bar;

/// How often a load's files are let go while it runs: often enough
/// that a load reading a gibibyte a second holds a few hundred MiB of
/// them at most, and seldom enough that asking costs it nothing seen.
pub const EVERY: Duration = Duration::from_millis(250);

/// What a process is told, with any value, to keep its model's files
/// in the cache as every load did before: the measure's other side.
const KEEPS: &str = "SUMMARIZER_KEEPS_CACHE";

/// How many folders deep under a model's folder its files are looked
/// for: the folder's own and one level more, which is as deep as a
/// compiled copy is kept, and no walk of a tree a link might lead to.
const DEEP: usize = 1;

/// What `load` gives, the cache of the files under `folders` let go
/// every `EVERY` while it ran and once as it ended, and the journal
/// told how often, of how many files, and why where any couldn't be;
/// or `load` alone where this process is told to keep the cache.
pub fn beside<T>(folders: &[&Path], load: impl FnOnce() -> T) -> T {
    if std::env::var_os(KEEPS).is_some() {
        eprintln!(
            "call-transcripts: the summarizer's load keeps the cache of its model's files, \
             told to by {KEEPS}"
        );
        return load();
    }
    let (loaded, told) = beside_by(EVERY, folders, &unneeded, load);
    eprintln!("call-transcripts: {}", told.said());
    loaded
}

/// What `load` gives and what was `Told` of it, each file under
/// `folders` handed to `advise` once a round, a round every `every`
/// while `load` ran and one more as it ended, which takes what the
/// load read last.
fn beside_by<T>(
    every: Duration,
    folders: &[&Path],
    advise: &(impl Fn(&File) -> io::Result<()> + Sync),
    load: impl FnOnce() -> T,
) -> (T, Told) {
    let told = Told::default();
    let loaded = bar::within(
        every,
        |_| {
            told.round(folders, advise);
            true
        },
        load,
    );
    told.round(folders, advise);
    (loaded, told)
}

/// What a load's rounds came to, for the journal's one line of them.
#[derive(Default)]
struct Told {
    /// How many rounds were made.
    rounds: AtomicU32,
    /// The most files a round let go.
    files: AtomicU32,
    /// Why a folder wasn't read or a file wasn't let go, the first
    /// such alone: a load's rounds fail alike, and one line says it.
    failed: Mutex<Option<String>>,
}

impl Told {
    /// One round: each file under `folders` opened and handed to
    /// `advise`, a failure kept and the rest gone on with.
    fn round(&self, folders: &[&Path], advise: &impl Fn(&File) -> io::Result<()>) {
        let mut files = 0;
        for folder in folders {
            for path in files_under(folder, &|why| self.fails(why)) {
                match File::open(&path).and_then(|file| advise(&file)) {
                    Ok(()) => files += 1,
                    Err(why) => self.fails(format!("{}: {why}", path.display())),
                }
            }
        }
        self.rounds.fetch_add(1, Ordering::SeqCst);
        self.files.fetch_max(files, Ordering::SeqCst);
    }

    /// Keeps `why` where it's the first failure of the load's rounds.
    fn fails(&self, why: String) {
        self.failed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get_or_insert(why);
    }

    /// The journal's line for a load's rounds.
    fn said(&self) -> String {
        let rounds = self.rounds.load(Ordering::SeqCst);
        let files = self.files.load(Ordering::SeqCst);
        let failed = self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        let let_go = format!(
            "the summarizer's load let the cache of its model's files go {rounds} times as it \
             read them, {files} files at the most"
        );
        match failed.as_ref() {
            None => let_go,
            Some(why) => format!("{let_go}, and not of every one: {why}"),
        }
    }
}

/// The files under `folder`, its own and those of the folders in it
/// to `DEEP`, a link followed to the file it names and to no folder;
/// what couldn't be listed or looked at is said to `failed` and
/// passed by, since a compiled copy may be written or go meanwhile.
fn files_under(folder: &Path, failed: &impl Fn(String)) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut folders = vec![(folder.to_owned(), 0)];
    while let Some((folder, deep)) = folders.pop() {
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(why) => {
                failed(format!("listing {}: {why}", folder.display()));
                continue;
            }
        };
        for entry in entries {
            let looked = entry.and_then(|entry| {
                let linked = entry.file_type()?.is_symlink();
                Ok((entry.path(), fs::metadata(entry.path())?, linked))
            });
            match looked {
                Ok((path, kind, _)) if kind.is_file() => files.push(path),
                Ok((path, kind, linked)) if kind.is_dir() && !linked && deep < DEEP => {
                    folders.push((path, deep + 1));
                }
                Ok(_) => {}
                Err(why) => failed(format!("looking in {}: {why}", folder.display())),
            }
        }
    }
    files
}

/// Tells the kernel the pages it holds cached of `file` aren't needed.
fn unneeded(file: &File) -> io::Result<()> {
    // SAFETY: posix_fadvise reads the one descriptor it's given, which
    // `file` keeps open through the call, and touches none of this
    // process's memory.
    let refused = unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    if refused == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(refused))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::thread;
    use std::time::Instant;

    use super::*;

    /// A model's folder holding two files, a folder with one more and,
    /// a level deeper than is looked in, another.
    fn model() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("model.bin"), "weights").unwrap();
        fs::write(dir.path().join("model.xml"), "shape").unwrap();
        fs::create_dir_all(dir.path().join("compiled/deeper")).unwrap();
        fs::write(dir.path().join("compiled/model.blob"), "compiled").unwrap();
        fs::write(dir.path().join("compiled/deeper/other.blob"), "another's").unwrap();
        dir
    }

    /// What each file handed to it holds, as `advise` for a round.
    fn read_into(read: &Mutex<Vec<String>>) -> impl Fn(&File) -> io::Result<()> + Sync + '_ {
        move |file| {
            let held = io::read_to_string(file)?;
            read.lock().unwrap().push(held);
            Ok(())
        }
    }

    #[test]
    fn a_round_lets_go_each_file_of_a_models_folders_and_of_the_folders_in_them() {
        let dir = model();
        let gone = tempfile::tempdir().unwrap().path().join("gone");
        let read = Mutex::new(Vec::new());
        let told = Told::default();
        told.round(&[gone.as_path(), dir.path()], &read_into(&read));
        let mut read = read.into_inner().unwrap();
        read.sort();
        assert_eq!(
            read,
            ["compiled", "shape", "weights"],
            "a round passed by a file of the model's folder or of a folder in it, went \
             deeper than a compiled copy is kept, or stopped at a folder that wasn't there"
        );
        assert_eq!(
            told.said(),
            format!(
                "the summarizer's load let the cache of its model's files go 1 times as it \
                 read them, 3 files at the most, and not of every one: listing {}: No such \
                 file or directory (os error 2)",
                gone.display()
            ),
            "the journal doesn't say how often and of how many files, or not why a folder \
             was passed by"
        );
    }

    #[test]
    fn a_file_that_cant_be_let_go_is_said_once_and_the_others_still_are() {
        let dir = model();
        let asked = AtomicU32::new(0);
        let told = Told::default();
        let advise = |file: &File| -> io::Result<()> {
            asked.fetch_add(1, Ordering::SeqCst);
            match io::read_to_string(file)?.as_str() {
                "weights" => Err(io::Error::other("no advice is taken here")),
                _ => Ok(()),
            }
        };
        told.round(&[dir.path()], &advise);
        told.round(&[dir.path()], &advise);
        assert_eq!(
            asked.load(Ordering::SeqCst),
            6,
            "a file that couldn't be let go stopped a round short of the others"
        );
        assert_eq!(
            told.said(),
            format!(
                "the summarizer's load let the cache of its model's files go 2 times as it \
                 read them, 2 files at the most, and not of every one: {}: no advice is \
                 taken here",
                dir.path().join("model.bin").display()
            ),
            "a file that couldn't be let go was counted as gone, or said once a round"
        );
    }

    #[test]
    fn a_loads_files_are_let_go_while_it_runs_and_once_more_as_it_ends() {
        let dir = model();
        let (asked, ended, after) = (AtomicU32::new(0), AtomicBool::new(false), AtomicU32::new(0));
        let advise = |_: &File| -> io::Result<()> {
            asked.fetch_add(1, Ordering::SeqCst);
            if ended.load(Ordering::SeqCst) {
                after.fetch_add(1, Ordering::SeqCst);
            }
            Ok(())
        };
        let (during, told) = beside_by(Duration::from_millis(2), &[dir.path()], &advise, || {
            // A load that goes on until its files were let go twice
            // beside it, or a minute has passed.
            let began = Instant::now();
            while asked.load(Ordering::SeqCst) < 6 && began.elapsed() < Duration::from_secs(60) {
                thread::sleep(Duration::from_millis(1));
            }
            let during = asked.load(Ordering::SeqCst);
            ended.store(true, Ordering::SeqCst);
            during
        });
        assert!(
            during >= 6,
            "a load's files weren't let go while it ran: {during} askings in a minute"
        );
        assert!(
            after.load(Ordering::SeqCst) >= 3,
            "a load's files weren't each let go once more as it ended, so what it read \
             last stays cached"
        );
        assert!(
            told.rounds.load(Ordering::SeqCst) >= 3,
            "the rounds made beside a load and at its end weren't counted for the journal"
        );
    }

    #[test]
    fn the_kernel_takes_the_advice_for_a_file_it_holds_cached() {
        let dir = model();
        let file = File::open(dir.path().join("model.bin")).unwrap();
        assert_eq!(
            io::read_to_string(&file).unwrap(),
            "weights",
            "the file wasn't read, so nothing of it was cached to let go"
        );
        unneeded(&file).expect("the kernel refused the advice for a file just read");
        let gone = File::open(dir.path().join("model.bin")).unwrap();
        assert_eq!(
            io::read_to_string(&gone).unwrap(),
            "weights",
            "a file whose cache was let go no longer reads as it did"
        );
    }
}
