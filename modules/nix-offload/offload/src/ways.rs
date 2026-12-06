//! Each lent builder's own way: a port of this machine's that its relay
//! listens on alone, beside the port ssh is told, which it shares with a
//! successor's. A file for each relay in its lender's `ways.d`, named for
//! its builder and its process, holds its address, written once the relay
//! is told to leave, and locked while it runs. A relay ended by a signal
//! leaves its file, unlocked, so it's passed over, whatever process has
//! its pid since; a fenced run, whose pid namespace is its own, sees the
//! lock as a run beside it does, as a lender's `lender` file's (`there.rs`);
//! and two relays for one builder never share a file.
//!
//! A builder near its end hands over to a successor, whose relay listens
//! on the shared port, and a relay told to leave takes no new connection
//! there (`relay.rs`). So a copy back begun after the hand-over reached
//! the successor, whose host key isn't the one its build's store pins,
//! and failed: on 30 November three gates' copies back were refused so
//! ("Host key for nix-offload has changed"), each failing its run. A
//! copy back the shared port refuses tries each way noted, and ssh's
//! pinned host key lets only the builder that built through.
//!
//! A run inside pi's fence logs in with the fence's agent, which signs
//! only for a builder root's lent file names, and the lender names only
//! its successor once it hands over. So on 30 November a fenced run's
//! copy back through its builder's way was refused too ("agent refused
//! operation"); lines names a builder handed over in the lent file while
//! its way stands here ([`standing_builders`], `lines.rs`).

use std::ffi::{CString, OsStr, OsString};
use std::fs;
use std::io::Read;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::path::{Path, PathBuf};

/// The folder, in the lender's, holding a file for each builder's way.
pub const FOLDER: &str = "ways.d";

/// How the hosts a relay here stands in for start, as the machine's ssh
/// config names them, each reached on a port of this machine, and so how
/// their lenders' folders start, as /run/nix-offload-more does.
pub const RELAYED: &str = "nix-offload";

/// The file the relay `pid` whose minute of bytes goes to `moved`, a file
/// in its lender's `moving.d` named for its builder, notes its way in.
pub fn file_for(moved: &Path, pid: u32) -> Option<PathBuf> {
    let name = moved.file_name()?.to_str()?;
    let lender = moved.parent()?.parent()?;
    Some(lender.join(FOLDER).join(format!("{name}.{pid}")))
}

/// The ways noted in the lender's folder `dir` that stand now, each by
/// its file's name, with the file itself, open: a way stands while its
/// relay runs, which holds it locked, and one unlocked was left by a
/// relay a signal ended, whose port may be another's since. A folder
/// that can't be opened notes none.
///
/// The lender's account owns its folder, and root's lines read it, so
/// no way it could plant is followed or waited on here. `ways.d` is opened
/// as a folder following no link, since the account could swap it for a
/// link to any folder, `/dev/pts` among them. Each way is opened within
/// that open folder, never by its path, following no link, without
/// waiting and without taking a terminal as root's own: a link would
/// have root lock whatever it points at, a pipe would hold an open for
/// good, and a terminal could signal lines. Only a plain file is opened
/// or counts. Anything that can read a way may lock it as its own, a
/// fenced run's read-only view included, so a way so locked by another
/// than its relay stands too, while one another only looks at, as an
/// ask beside this one does, doesn't; root's lines still name its
/// builder only while the cloud vouches for it (`lines.rs`).
fn standing_ways(dir: &Path) -> Vec<(OsString, fs::File)> {
    use std::os::unix::fs::OpenOptionsExt;
    let path = dir.join(FOLDER);
    let Ok(folder) = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY | libc::O_CLOEXEC)
        .open(&path)
    else {
        return Vec::new();
    };
    // Listed by its path, but each way is opened within the folder held
    // open, so a folder swapped since it was opened names at most a way
    // that isn't there.
    let Ok(ways) = fs::read_dir(&path) else {
        return Vec::new();
    };
    ways.flatten()
        .filter(|way| way.file_type().is_ok_and(|kind| kind.is_file()))
        .filter_map(|way| {
            standing_in(&folder, &way.file_name()).map(|file| (way.file_name(), file))
        })
        .collect()
}

/// The way `name` in the open folder `folder`, open, when it stands: a
/// plain file, opened within the folder, that something holds locked.
/// The listing's own word that it's a plain file can be stale by the time
/// it's opened, so what's opened is asked again.
fn standing_in(folder: &fs::File, name: &OsStr) -> Option<fs::File> {
    let file = opened_within(folder, name)?;
    stands(&file).then_some(file)
}

/// Whether `file`, a way opened for this ask alone, stands: a plain file
/// that something else holds locked as its own, as a relay does its way.
/// The ask only looks ([`crate::there::taken_elsewhere`]), so two runs
/// asking at once don't read each other as the relay, and one found
/// unheld is unlocked rather than left to the close, so a run forked
/// meanwhile, which holds a copy of the open file until it execs, doesn't
/// keep the look on it. Another ask, which only looks too, was never
/// held up by that; what it spares is one taking the file as its own,
/// as a relay noting its way under that name does ([`note`]), whose
/// lock would wait until the copy was gone.
fn stands(file: &fs::File) -> bool {
    file.metadata().is_ok_and(|held| held.is_file()) && crate::there::taken_elsewhere(file)
}

/// The file `name` in the open folder `folder`, opened to read, following
/// no link, without waiting and without taking a terminal as the caller's
/// own; none when it can't be.
fn opened_within(folder: &fs::File, name: &OsStr) -> Option<fs::File> {
    let name = CString::new(name.as_bytes()).ok()?;
    // SAFETY: openat reads a name ending in NUL, relative to a folder this
    // holds open, and the file it opens is owned by what it gives back.
    let fd = unsafe {
        libc::openat(
            folder.as_raw_fd(),
            name.as_ptr(),
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        return None;
    }
    // SAFETY: fd was just opened, and nothing else owns it.
    Some(unsafe { fs::File::from_raw_fd(fd) })
}

/// A way noted, held locked while the relay runs, and whose file is
/// removed once it's dropped, as its relay ends.
pub struct Noted {
    path: PathBuf,
    _held: fs::File,
}

impl Drop for Noted {
    fn drop(&mut self) {
        // One already gone leaves nothing to remove.
        let _ = fs::remove_file(&self.path);
    }
}

/// Note that the relay whose bytes go to `moved` keeps its builder's own
/// way at `to`, none when there's nowhere to note it. A way that can't be noted
/// costs only the copy back that would have needed it, so it's said and
/// the relay goes on.
pub fn note(moved: Option<&Path>, to: &str) -> Option<Noted> {
    let path = file_for(moved?, std::process::id())?;
    // Locked before it's written, so no reader takes its address for one
    // a signal left.
    let written = path
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::File::create(&path))
        .and_then(|mut file| {
            file.lock()?;
            std::io::Write::write_all(&mut file, format!("{to}\n").as_bytes())?;
            Ok(file)
        });
    match written {
        Ok(held) => Some(Noted { path, _held: held }),
        Err(error) => {
            eprintln!(
                "nix-offload: couldn't note the relay's way in {}: {error}",
                path.display()
            );
            None
        }
    }
}

/// Every port on this machine a way noted by a lender beside `dir`, a
/// lender's folder, names, its own included: a run told one lender may be
/// sent to another's builder, as one told vm-6's is to the second lent
/// builder, so a copy back finds its way whichever lender sent the run.
pub fn ports(dir: &Path) -> Vec<u16> {
    let Some(parent) = dir.parent() else {
        return Vec::new();
    };
    // A folder that can't be listed notes no way, which leaves a copy back
    // to the shared port alone, as before ways were noted.
    let Ok(lenders) = fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut ports: Vec<u16> = lenders
        .flatten()
        .filter(|lender| lender.file_name().to_string_lossy().starts_with(RELAYED))
        .flat_map(|lender| standing_ways(&lender.path()))
        // Read from the file found standing, never reopened by its path,
        // and no more of it than an address takes.
        .filter_map(|(_, file)| {
            let mut to = String::new();
            file.take(ADDRESS_LONGEST).read_to_string(&mut to).ok()?;
            Some(to)
        })
        .filter_map(|to| port_of(to.trim()))
        .collect();
    ports.sort_unstable();
    ports.dedup();
    ports
}

/// The builders whose relays keep a way noted in the lender's folder
/// `dir` now, by name, each once: a relay's file is named for its builder
/// and its process. A folder that can't be listed notes none.
pub fn standing_builders(dir: &Path) -> Vec<String> {
    let mut builders: Vec<String> = standing_ways(dir)
        .into_iter()
        .filter_map(|(name, _)| {
            let name = name.into_string().ok()?;
            name.rsplit_once('.').map(|(builder, _)| builder.to_owned())
        })
        .collect();
    builders.sort_unstable();
    builders.dedup();
    builders
}

/// The most of a way's file read for its address, a `host:port` and a
/// newline, with room to spare.
const ADDRESS_LONGEST: u64 = 256;

/// The port of `to`, a relay's `--to`, when it's on this machine.
fn port_of(to: &str) -> Option<u16> {
    let (host, port) = to.rsplit_once(':')?;
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
        .then(|| port.parse().ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder for a test named `name`.
    fn scratch(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("nix-offload-ways-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("the test's folder is made");
        root
    }

    /// A pipe at `path`, which nothing writes to.
    fn pipe_at(path: &Path) {
        let pipe = CString::new(path.as_os_str().as_bytes()).expect("a path without a NUL");
        // SAFETY: the path is a NUL-ended string that outlives the call.
        let made = unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) };
        assert_eq!(made, 0, "the pipe at {} wasn't made", path.display());
    }

    #[test]
    fn a_relay_notes_its_way_beside_its_builders_moving_file_until_it_ends() {
        let root = scratch("noted");
        let moved = root.join("nix-offload/moving.d/lend-1");
        let noted = note(Some(&moved), "127.0.0.1:32933");
        let file = root.join(format!("nix-offload/ways.d/lend-1.{}", std::process::id()));
        assert_eq!(
            fs::read_to_string(&file).ok().as_deref(),
            Some("127.0.0.1:32933\n")
        );
        assert_eq!(
            ports(&root.join("nix-offload")),
            [32933],
            "its way wasn't read back"
        );
        assert_eq!(
            standing_builders(&root.join("nix-offload")),
            ["lend-1"],
            "its builder wasn't named while its way stands"
        );
        drop(noted);
        assert!(!file.exists(), "the way goes with its relay");
        assert!(
            standing_builders(&root.join("nix-offload")).is_empty(),
            "its builder was named once its relay ended"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_relay_with_no_moving_file_notes_nothing() {
        assert!(note(None, "localhost:1").is_none(), "nowhere to note it");
    }

    #[test]
    fn every_lenders_ways_on_this_machine_are_found_once() {
        let root = scratch("ports");
        // Each held locked, as a running relay holds its way, but those
        // left by a relay a signal ended, which nothing holds.
        let way = |lender: &str, name: &str, to: &str, held: bool| {
            let folder = root.join(lender).join(FOLDER);
            fs::create_dir_all(&folder).expect("a lender's ways");
            fs::write(folder.join(name), format!("{to}\n")).expect("a way");
            let file = fs::File::open(folder.join(name)).expect("the way, opened");
            held.then(|| file.lock().map(|()| file).expect("the way, locked"))
        };
        let n = |builder: &str| format!("{builder}.{}", std::process::id());
        let _held = [
            way("nix-offload", &n("lend-1"), "127.0.0.1:32933", true),
            way("nix-offload", &n("lend-2"), "localhost:39137", true),
            way("nix-offload-more", &n("more-1"), "127.0.0.1:39137", true),
            way("nix-offload-vm-6", &n("vm6-1"), "10.0.0.2:22", true),
            way("other", &n("x"), "127.0.0.1:1", true),
            // Its pid live, as a reused one would be, but nothing holds it.
            way("nix-offload", &n("lend-0"), "127.0.0.1:40001", false),
            // Held, as a way is under any pid, a fenced run's included.
            way("nix-offload", "lend-9.4294967295", "127.0.0.1:40002", true),
        ];
        assert_eq!(
            ports(&root.join("nix-offload-vm-6")),
            [32933, 39137, 40002],
            "a held way was missed, or one nothing holds was read"
        );
        assert_eq!(
            standing_builders(&root.join("nix-offload")),
            ["lend-1", "lend-2", "lend-9"],
            "a lender's held ways name their builders alone, its own and no other's"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_pipe_or_a_link_in_the_ways_names_no_builder_and_holds_nothing_up() {
        let root = scratch("not-files");
        let folder = root.join("nix-offload").join(FOLDER);
        fs::create_dir_all(&folder).expect("a lender's ways");
        // A pipe nothing writes to, which an open that waits would wait on
        // for good.
        pipe_at(&folder.join("lend-1.1"));
        // A link to a file held locked, as a running relay's is.
        let held = root.join("held");
        fs::write(&held, "127.0.0.1:1\n").expect("a way");
        let file = fs::File::open(&held).expect("the way, opened");
        file.lock().expect("the way, locked");
        std::os::unix::fs::symlink(&held, folder.join("lend-2.1")).expect("a link");
        // Asked on a thread, so a read held up by the pipe fails the test
        // rather than hanging it.
        let lender = root.join("nix-offload");
        let (said, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = said.send((standing_builders(&lender), ports(&lender)));
        });
        let (builders, read) = heard
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("reading the ways waited on the pipe");
        assert!(
            builders.is_empty() && read.is_empty(),
            "a pipe or a link was read as a way: {builders:?}, {read:?}"
        );
        drop(file);
        let _ = fs::remove_dir_all(root);
    }

    // Asking whether a way stands takes a lock on its file where nobody
    // holds it. A lock is the open file's, so a run forked in that
    // moment holds a copy of it until it execs: an ask that let go only
    // by closing would leave the file held until then, whatever came to
    // lock it. The copy here stands for that run.
    #[test]
    fn a_way_asked_while_unheld_is_left_so_though_a_copy_stays_open() {
        let root = scratch("asked-unheld");
        fs::write(root.join("left"), "127.0.0.1:1\n").expect("a way");
        let asked = fs::File::open(root.join("left")).expect("the way, opened");
        let copy = asked.try_clone().expect("a copy, as a forked run holds");
        assert!(!stands(&asked), "a way nobody holds stood");
        drop(asked);
        let next = fs::File::open(root.join("left")).expect("the way, opened");
        assert!(
            next.try_lock().is_ok(),
            "an ask of a way nobody holds left it held to the next to lock it"
        );
        drop((next, copy));
        let _ = fs::remove_dir_all(root);
    }

    // Two runs reading their ways at once each ask of the same file,
    // and an ask that took the lock as a relay does read as the relay
    // to the other. An ask only looks, so one beside it reads the way
    // as left.
    #[test]
    fn a_way_another_only_asks_of_does_not_stand() {
        let root = scratch("asked-beside");
        fs::write(root.join("left"), "127.0.0.1:1\n").expect("a way");
        let beside = fs::File::open(root.join("left")).expect("the way, opened");
        beside.try_lock_shared().expect("the way, asked of beside");
        let asked = fs::File::open(root.join("left")).expect("the way, opened");
        assert!(
            !stands(&asked),
            "a way another was only asking of stood, as though its relay ran"
        );
        drop((asked, beside));
        let _ = fs::remove_dir_all(root);
    }

    /// The listing skips a pipe or a link before it's opened, so what's
    /// opened is asked of here, as an entry swapped after the listing
    /// would be.
    #[test]
    fn only_a_plain_file_held_locked_stands_once_opened() {
        let root = scratch("standing-in");
        pipe_at(&root.join("pipe"));
        fs::write(root.join("held"), "127.0.0.1:1\n").expect("a way");
        let file = fs::File::open(root.join("held")).expect("the way, opened");
        file.lock().expect("the way, locked");
        std::os::unix::fs::symlink(root.join("held"), root.join("link")).expect("a link");
        let folder = fs::File::open(&root).expect("the folder, opened");
        // Asked on a thread, so an open held up by the pipe fails the test
        // rather than hanging it.
        let within = folder.try_clone().expect("the folder, opened again");
        let (said, heard) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = said.send(standing_in(&within, OsStr::new("pipe")).is_some());
        });
        let piped = heard
            .recv_timeout(std::time::Duration::from_secs(10))
            .expect("opening the pipe waited on it");
        assert!(!piped, "a pipe stood as a way");
        assert!(
            standing_in(&folder, OsStr::new("link")).is_none(),
            "a link to a way held locked was followed"
        );
        assert!(
            standing_in(&folder, OsStr::new("held")).is_some(),
            "a plain file held locked didn't stand"
        );
        // Only Linux locks a pipe; a Mac refuses it. Held open to write,
        // the pipe opens at once, so only its being a pipe keeps it from
        // standing.
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let held_pipe = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(root.join("pipe"))
                .expect("the pipe, opened");
            held_pipe.lock().expect("the pipe, locked");
            assert!(
                standing_in(&folder, OsStr::new("pipe")).is_none(),
                "a pipe held locked stood as a way"
            );
        }
        // A folder opens and locks on a Mac and on Linux alike, so held
        // locked, only its not being a plain file keeps it from standing,
        // wherever this runs.
        fs::create_dir(root.join("folder")).expect("a folder among the ways");
        let held_folder = fs::File::open(root.join("folder")).expect("the folder, opened");
        held_folder.lock().expect("the folder, locked");
        assert!(
            standing_in(&folder, OsStr::new("folder")).is_none(),
            "a folder held locked stood as a way"
        );
        drop(held_folder);
        drop(file);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_lenders_ways_folder_linked_elsewhere_names_no_builder() {
        let root = scratch("linked-folder");
        // A folder elsewhere holding a way held locked, as a running
        // relay's is, which the lender's account links its ways to.
        let elsewhere = root.join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("a folder elsewhere");
        fs::write(elsewhere.join("lend-1.1"), "127.0.0.1:1\n").expect("a way");
        let file = fs::File::open(elsewhere.join("lend-1.1")).expect("the way, opened");
        file.lock().expect("the way, locked");
        let lender = root.join("nix-offload");
        fs::create_dir_all(&lender).expect("a lender's folder");
        std::os::unix::fs::symlink(&elsewhere, lender.join(FOLDER)).expect("a link");
        assert!(
            standing_builders(&lender).is_empty() && ports(&lender).is_empty(),
            "a ways folder that's a link was followed"
        );
        drop(file);
        let _ = fs::remove_dir_all(root);
    }
}
