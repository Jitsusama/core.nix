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
//! and leaves what is mapped or still being read in. What a load is
//! writing, as one that compiles first writes its compiled copy, the
//! kernel begins to write out at the advice and lets go once written
//! (its mm/fadvise.c). It's advice only: where it's refused the load
//! goes on as every load did, and the journal says how often and why.
//!
//! Unproven on a real load as this is written. That the memory a load
//! takes past its room is its own files' cache is a reading of two
//! loads. Where it holds, the load's group holds a few hundred MiB of
//! files at the most where it held 1801, and with the 810 MiB of the
//! process's own (barred.nix) a load draws about its room and no
//! longer a gibibyte past it. So the journal's line of a load says the
//! most its group held of files, read each round before the advice,
//! and a process told `SUMMARIZER_KEEPS_CACHE=1` keeps the cache as
//! every load did before and says the same figure: the two sides of
//! the measure, in one journal. Unmeasured as well: a load that
//! compiles, whose rounds go on for its minutes; a load on the
//! processor, which may keep the files mapped, where the advice leaves
//! them; and what the kernel's drain of every processor's pending
//! pages costs, which it runs where a page couldn't be let go.

use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use super::bar;
use crate::freed::GROUPS;

/// How often a load's files are let go while it runs: often enough
/// that a load reading a gibibyte a second holds a few hundred MiB of
/// them at most, and seldom enough to be a few dozen askings of a load
/// from the compiled model kept.
pub const EVERY: Duration = Duration::from_millis(250);

/// What a process is told, as 1, to keep its model's files in the
/// cache as every load did before: the measure's other side. Any other
/// value keeps nothing, as `CALL_TRANSCRIPTS_KEEPS_VOICES` reads its 0.
const KEEPS: &str = "SUMMARIZER_KEEPS_CACHE";

/// How many folders deep under a folder a model's files are looked
/// for: the compiled copy is kept in a folder of its own under the one
/// `SUMMARIZER_CACHE` names (modules/dictation/service/src/cache.rs), and what
/// compiles it may keep a folder of its own in that.
const DEEP: usize = 2;

/// What `load` gives, the kernel told every `EVERY` while it ran and
/// once as it ended that the cache of the files under `folders` isn't
/// needed, or told nothing where this process is told to keep it; and
/// the journal told which, and the most the load's group held of files.
pub fn beside<T>(folders: &[&Path], load: impl FnOnce() -> T) -> T {
    let kept = keeps(std::env::var_os(KEEPS).as_deref());
    let stat = own_stat();
    let held = || stat.clone().and_then(|stat| files_held(&stat));
    let (loaded, told) = beside_by(EVERY, folders, (!kept).then_some(&unneeded), &held, load);
    eprintln!("call-transcripts: {}", told.said());
    loaded
}

/// Whether what `KEEPS` was `said` to be tells a process to keep the
/// cache.
fn keeps(said: Option<&OsStr>) -> bool {
    said == Some(OsStr::new("1"))
}

/// What `load` gives and what was `Told` of it: a round every `every`
/// while `load` ran and one more as it ended, which takes what the
/// load read last. A round reads what the group holds of files from
/// `held` and then hands each file under `folders` to `advise`, or
/// none where there's no advice to give.
fn beside_by<T, A: Fn(&File) -> io::Result<()> + Sync>(
    every: Duration,
    folders: &[&Path],
    advise: Option<&A>,
    held: &(impl Fn() -> Result<u64, String> + Sync),
    load: impl FnOnce() -> T,
) -> (T, Told) {
    let told = Told {
        kept: advise.is_none(),
        ..Told::default()
    };
    let loaded = bar::within(
        every,
        |_| {
            told.round(folders, advise, held);
            true
        },
        load,
    );
    told.round(folders, advise, held);
    (loaded, told)
}

/// What a load's rounds came to, for the journal's one line of them.
#[derive(Default)]
struct Told {
    /// Whether the cache was kept, no advice given.
    kept: bool,
    /// How many rounds were made.
    rounds: AtomicU32,
    /// The most files a round gave the advice for.
    files: AtomicU32,
    /// The most bytes of files the load's group held as a round began.
    held: AtomicU64,
    /// Why what the group held wasn't read, the first time it wasn't.
    unread: Mutex<Option<String>>,
    /// How many times a folder wasn't listed or a file not advised of.
    failures: AtomicU32,
    /// What the first of those was, and why.
    failed: Mutex<Option<String>>,
}

impl Told {
    /// One round: what the group holds of files read from `held`, then
    /// each file under `folders` opened and handed to `advise`, a
    /// failure counted and the rest gone on with.
    fn round<A: Fn(&File) -> io::Result<()>>(
        &self,
        folders: &[&Path],
        advise: Option<&A>,
        held: &impl Fn() -> Result<u64, String>,
    ) {
        match held() {
            Ok(held) => {
                self.held.fetch_max(held, Ordering::SeqCst);
            }
            Err(why) => {
                let mut unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
                unread.get_or_insert(why);
            }
        }
        if let Some(advise) = advise {
            let mut files = 0;
            for folder in folders {
                for path in named_under(folder, &|what, why| self.fails(&what, why)) {
                    match let_go(&path, advise) {
                        Ok(true) => files += 1,
                        Ok(false) => {}
                        Err(why) => self.fails(&path.display().to_string(), &why),
                    }
                }
            }
            self.files.fetch_max(files, Ordering::SeqCst);
        }
        self.rounds.fetch_add(1, Ordering::SeqCst);
    }

    /// Counts that `what` failed for `why`, and keeps it where it's the
    /// first; but not what wasn't there, since the folder a compiled
    /// copy is kept in is made by the load, and the copies of other
    /// builds are removed by it, while the rounds go on.
    fn fails(&self, what: &str, why: &io::Error) {
        if why.kind() == io::ErrorKind::NotFound {
            return;
        }
        self.failures.fetch_add(1, Ordering::SeqCst);
        let mut failed = self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        failed.get_or_insert_with(|| format!("{what}: {why}"));
    }

    /// The journal's line for a load's rounds: what the kernel was
    /// asked, not what it did, and the one figure that shows what it
    /// did, the most the group held of files.
    fn said(&self) -> String {
        let rounds = self.rounds.load(Ordering::SeqCst);
        let files = self.files.load(Ordering::SeqCst);
        let asked = if self.kept {
            format!("the summarizer's load kept the cache of its model's files, told to by {KEEPS}")
        } else {
            format!(
                "the summarizer's load told the kernel {rounds} times as it read them that \
                 the cache of its model's files isn't needed, {files} files at the most"
            )
        };
        let unread = self.unread.lock().unwrap_or_else(PoisonError::into_inner);
        let held = match unread.as_ref() {
            None => format!(
                "its group holding {} MiB of files at the most",
                self.held.load(Ordering::SeqCst) >> 20
            ),
            Some(why) => format!("what its group held of files not read: {why}"),
        };
        let failed = self.failed.lock().unwrap_or_else(PoisonError::into_inner);
        match failed.as_ref() {
            None => format!("{asked}, {held}"),
            Some(first) => format!(
                "{asked}, {held}, and {} askings failed, the first: {first}",
                self.failures.load(Ordering::SeqCst)
            ),
        }
    }
}

/// What the folders under `folder`, to `DEEP`, hold that is no folder
/// of their own: files, and links, which are followed only as they're
/// opened, so into no folder's listing. A folder that couldn't be
/// listed is said to `failed` and passed by.
fn named_under(folder: &Path, failed: &impl Fn(String, &io::Error)) -> Vec<PathBuf> {
    let mut named = Vec::new();
    let mut folders = vec![(folder.to_owned(), 0)];
    while let Some((folder, deep)) = folders.pop() {
        let listed = fs::read_dir(&folder).and_then(|entries| {
            entries
                .map(|entry| {
                    let entry = entry?;
                    Ok((entry.path(), entry.file_type()?))
                })
                .collect::<io::Result<Vec<_>>>()
        });
        match listed {
            Ok(listed) => {
                for (path, kind) in listed {
                    if !kind.is_dir() {
                        named.push(path);
                    } else if deep < DEEP {
                        folders.push((path, deep + 1));
                    }
                }
            }
            Err(why) => failed(format!("listing {}", folder.display()), &why),
        }
    }
    named
}

/// Hands `advise` the file at `path`, and says whether it was one:
/// opened as this program opens what another may have written (owed.rs),
/// not waited on if it's a pipe, and asked what it is once open, so a
/// folder a link names, a pipe or a device is passed by.
fn let_go(path: &Path, advise: &impl Fn(&File) -> io::Result<()>) -> io::Result<bool> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Ok(false);
    }
    advise(&file).map(|()| true)
}

/// Tells the kernel the pages it holds cached of `file` aren't needed.
fn unneeded(file: &File) -> io::Result<()> {
    // SAFETY: posix_fadvise reads the one descriptor it's given, which
    // `file` keeps open through the call, and touches none of this
    // process's memory.
    let refused = unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    // The call gives its error's number itself, and sets none aside.
    if refused == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(refused))
    }
}

/// Where the kernel says what the group this process runs in holds, or
/// why that's not known.
fn own_stat() -> Result<PathBuf, String> {
    let cgroup = fs::read_to_string("/proc/self/cgroup")
        .map_err(|why| format!("reading /proc/self/cgroup: {why}"))?;
    Ok(bar::group_of(Path::new(GROUPS), &cgroup)?.join("memory.stat"))
}

/// The bytes of files the group whose memory.stat is `stat` holds in
/// the page cache, which is its `file` line.
fn files_held(stat: &Path) -> Result<u64, String> {
    let said =
        fs::read_to_string(stat).map_err(|why| format!("reading {}: {why}", stat.display()))?;
    said.lines()
        .find_map(|line| line.strip_prefix("file "))
        .and_then(|bytes| bytes.trim().parse().ok())
        .ok_or_else(|| format!("{} says no bytes of files", stat.display()))
}

#[cfg(test)]
mod tests {
    use std::os::fd::OwnedFd;
    use std::os::unix::fs::symlink;
    use std::sync::atomic::AtomicBool;
    use std::thread;
    use std::time::Instant;

    use super::*;

    /// How many files of `model`'s folder a round is to reach.
    const FILES: u32 = 4;

    /// A model's folder, and what keeps it: a file, a link to a file
    /// kept elsewhere, as a model's own files are, a folder with a file
    /// and in that a folder with one more, which is as deep as is
    /// looked; and, to be passed by, a file a level deeper and a link
    /// to a folder kept elsewhere.
    fn model() -> (tempfile::TempDir, PathBuf) {
        let kept = tempfile::tempdir().unwrap();
        let (dir, elsewhere) = (kept.path().join("model"), kept.path().join("elsewhere"));
        fs::create_dir_all(dir.join("compiled/its/deeper")).unwrap();
        fs::create_dir_all(elsewhere.join("folder")).unwrap();
        fs::write(dir.join("model.xml"), "shape").unwrap();
        fs::write(elsewhere.join("model.bin"), "weights").unwrap();
        symlink(elsewhere.join("model.bin"), dir.join("model.bin")).unwrap();
        fs::write(dir.join("compiled/model.blob"), "compiled").unwrap();
        fs::write(dir.join("compiled/its/model.blob"), "its own").unwrap();
        fs::write(dir.join("compiled/its/deeper/other.blob"), "too deep").unwrap();
        fs::write(elsewhere.join("folder/other.bin"), "another's").unwrap();
        symlink(elsewhere.join("folder"), dir.join("linked")).unwrap();
        (kept, dir)
    }

    /// What each file handed to it holds, as `advise` for a round.
    fn read_into(read: &Mutex<Vec<String>>) -> impl Fn(&File) -> io::Result<()> + Sync + '_ {
        move |file| {
            let held = io::read_to_string(file)?;
            read.lock().unwrap().push(held);
            Ok(())
        }
    }

    /// A group that holds no files, as `held` for a round.
    const NONE_HELD: fn() -> Result<u64, String> = || Ok(0);

    #[test]
    fn a_round_tells_of_each_file_of_a_models_folders_and_of_a_link_to_a_file_alone() {
        let (kept, dir) = model();
        let gone = kept.path().join("gone");
        let read = Mutex::new(Vec::new());
        let told = Told::default();
        let folders = [gone.as_path(), dir.as_path()];
        told.round(&folders, Some(&read_into(&read)), &NONE_HELD);
        let mut read = read.into_inner().unwrap();
        read.sort();
        assert_eq!(
            read,
            ["compiled", "its own", "shape", "weights"],
            "a round passed by a file of the model's folder, one a link names or one of a \
             folder in it, went deeper than a compiled copy is kept, followed a link into a \
             folder, or stopped at a folder that wasn't there"
        );
        assert_eq!(
            told.said(),
            "the summarizer's load told the kernel 1 times as it read them that the cache of \
             its model's files isn't needed, 4 files at the most, its group holding 0 MiB of \
             files at the most",
            "the journal doesn't say how often and of how many files, or counts a folder not \
             made yet as a failure"
        );
    }

    #[test]
    fn a_file_that_cant_be_let_go_is_counted_and_the_first_said_and_the_others_still_are() {
        let (_kept, dir) = model();
        let asked = AtomicU32::new(0);
        let told = Told::default();
        let advise = |file: &File| -> io::Result<()> {
            let nth = asked.fetch_add(1, Ordering::SeqCst);
            match io::read_to_string(file)?.as_str() {
                "weights" => Err(io::Error::other("no advice is taken here")),
                "shape" if nth >= FILES => Err(io::Error::other("nor here, later")),
                _ => Ok(()),
            }
        };
        told.round(&[dir.as_path()], Some(&advise), &NONE_HELD);
        told.round(&[dir.as_path()], Some(&advise), &NONE_HELD);
        assert_eq!(
            asked.load(Ordering::SeqCst),
            2 * FILES,
            "a file that couldn't be let go stopped a round short of the others"
        );
        assert_eq!(
            told.said(),
            format!(
                "the summarizer's load told the kernel 2 times as it read them that the cache \
                 of its model's files isn't needed, 3 files at the most, its group holding 0 \
                 MiB of files at the most, and 3 askings failed, the first: {}: no advice is \
                 taken here",
                dir.join("model.bin").display()
            ),
            "a file that couldn't be let go was counted as let go, each failure wasn't \
             counted, or a later one took the first one's place"
        );
    }

    #[test]
    fn a_loads_files_are_let_go_while_it_runs_and_once_more_as_it_ends() {
        let (_kept, dir) = model();
        let (asked, ended, after) = (AtomicU32::new(0), AtomicBool::new(false), AtomicU32::new(0));
        let advise = |_: &File| -> io::Result<()> {
            asked.fetch_add(1, Ordering::SeqCst);
            if ended.load(Ordering::SeqCst) {
                after.fetch_add(1, Ordering::SeqCst);
            }
            Ok(())
        };
        let folders = [dir.as_path()];
        let every = Duration::from_millis(2);
        let (during, told) = beside_by(every, &folders, Some(&advise), &NONE_HELD, || {
            // A load that goes on until its files were let go twice
            // beside it, or a minute has passed.
            let began = Instant::now();
            let twice = 2 * FILES;
            while asked.load(Ordering::SeqCst) < twice && began.elapsed().as_secs() < 60 {
                thread::sleep(Duration::from_millis(1));
            }
            let during = asked.load(Ordering::SeqCst);
            ended.store(true, Ordering::SeqCst);
            during
        });
        assert!(
            during >= 2 * FILES,
            "a load's files weren't let go while it ran: {during} askings in a minute"
        );
        assert!(
            after.load(Ordering::SeqCst) >= FILES,
            "a load's files weren't each let go once more as it ended, so what it read \
             last stays cached"
        );
        assert!(
            told.rounds.load(Ordering::SeqCst) >= 3,
            "the rounds made beside a load and at its end weren't counted for the journal"
        );

        // A load over before any round beside it: the round at its end
        // is the only one there can be.
        let before = asked.load(Ordering::SeqCst);
        let long = Duration::from_secs(600);
        let ((), told) = beside_by(long, &folders, Some(&advise), &NONE_HELD, || ());
        let at_its_end = asked.load(Ordering::SeqCst) - before;
        assert_eq!(
            (at_its_end, told.rounds.load(Ordering::SeqCst)),
            (FILES, 1),
            "a load that ended at once didn't have each of its files let go once as it ended"
        );
    }

    #[test]
    fn a_load_told_to_keep_its_cache_gives_no_advice_and_says_the_most_its_group_held() {
        let (_kept, dir) = model();
        let reads = AtomicU32::new(0);
        let held = || -> Result<u64, String> {
            match reads.fetch_add(1, Ordering::SeqCst) {
                0 => Ok(1801 << 20),
                _ => Ok(12 << 20),
            }
        };
        let none = None::<&fn(&File) -> io::Result<()>>;
        let folders = [dir.as_path()];
        let long = Duration::from_secs(600);
        let (loaded, told) = beside_by(long, &folders, none, &held, || "loaded");
        assert_eq!(loaded, "loaded", "the load wasn't run");
        // A later round, which finds the group holding less.
        told.round(&folders, none, &held);
        assert_eq!(
            told.said(),
            "the summarizer's load kept the cache of its model's files, told to by \
             SUMMARIZER_KEEPS_CACHE, its group holding 1801 MiB of files at the most",
            "a load told to keep its cache doesn't say so, or says what its group held last \
             and not the most it held"
        );
        assert!(
            keeps(Some(OsStr::new("1"))),
            "a process told 1 doesn't keep the cache, so the measure's other side is this one"
        );
        assert!(
            !keeps(Some(OsStr::new("0"))) && !keeps(Some(OsStr::new(""))) && !keeps(None),
            "a process told 0, or nothing, keeps the cache, as every load did before"
        );
    }

    #[test]
    fn what_a_group_holds_of_files_is_its_file_line_and_one_unread_is_said_for_the_figure() {
        let group = tempfile::tempdir().unwrap();
        let stat = group.path().join("memory.stat");
        let whole = "anon 849346560\nfile 1888485376\nfile_mapped 362807296\n";
        fs::write(&stat, whole).unwrap();
        assert_eq!(files_held(&stat), Ok(1_888_485_376));

        let told = Told::default();
        let none = None::<&fn(&File) -> io::Result<()>>;
        told.round(&[], none, &|| files_held(&stat));
        fs::write(&stat, "anon 849346560\nfile_mapped 362807296\n").unwrap();
        assert_eq!(
            files_held(&stat),
            Err(format!("{} says no bytes of files", stat.display())),
            "what a group has mapped of files was taken for what it holds of them"
        );
        fs::remove_file(&stat).unwrap();
        told.round(&[], none, &|| files_held(&stat));
        let said = told.said();
        assert!(
            said.contains(", what its group held of files not read: reading ")
                && !said.contains("1801 MiB"),
            "a figure not read every round is said as if it were the most: {said}"
        );
    }

    #[test]
    fn the_kernel_refuses_the_advice_for_no_file_it_can_take_it_for_and_says_why_for_a_pipe() {
        let (_kept, dir) = model();
        let file = File::open(dir.join("model.xml")).unwrap();
        assert_eq!(
            io::read_to_string(&file).unwrap(),
            "shape",
            "the file wasn't read, so nothing of it was cached to let go"
        );
        unneeded(&file).expect("the kernel refused the advice for a file just read");

        let (out, _into) = io::pipe().expect("a pipe is made");
        let refused = unneeded(&File::from(OwnedFd::from(out)));
        assert_eq!(
            refused.map_err(|why| why.raw_os_error()),
            Err(Some(libc::ESPIPE)),
            "the kernel's refusal isn't read as the reason it gave"
        );
    }
}
