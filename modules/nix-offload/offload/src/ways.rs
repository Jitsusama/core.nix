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

use std::fs;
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

/// Whether the way noted at `path` is its relay's while it runs, which
/// holds it locked: one unlocked was left by a relay a signal ended, and
/// its port may be another's since.
///
/// The lender's account writes the folder, and root's lines read it, so
/// it's opened without waiting or following a link, and only a file
/// counts: a pipe there would hold an open for good, and a link would
/// have root lock whatever it points at. Anything that can read the file
/// may lock it, a fenced run's read-only view included, so a way locked
/// by another than its relay stands too; root's lines still name its
/// builder only while the cloud vouches for it (`lines.rs`).
fn standing(path: &Path) -> bool {
    use std::os::unix::fs::OpenOptionsExt;
    fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path)
        .is_ok_and(|file| {
            file.metadata().is_ok_and(|held| held.is_file())
                && matches!(file.try_lock(), Err(fs::TryLockError::WouldBlock))
        })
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
        .filter_map(|lender| fs::read_dir(lender.path().join(FOLDER)).ok())
        .flatten()
        .flatten()
        // A way removed as it's read was its relay's ending, so it's none.
        .filter(|way| standing(&way.path()))
        .filter_map(|way| fs::read_to_string(way.path()).ok())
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
    let Ok(ways) = fs::read_dir(dir.join(FOLDER)) else {
        return Vec::new();
    };
    let mut builders: Vec<String> = ways
        .flatten()
        .filter(|way| standing(&way.path()))
        .filter_map(|way| {
            let name = way.file_name().into_string().ok()?;
            name.rsplit_once('.').map(|(builder, _)| builder.to_owned())
        })
        .collect();
    builders.sort_unstable();
    builders.dedup();
    builders
}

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
        let pipe = std::ffi::CString::new(folder.join("lend-1.1").to_string_lossy().as_bytes())
            .expect("a path without a NUL");
        // SAFETY: the path is a NUL-ended string that outlives the call.
        let made = unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) };
        assert_eq!(made, 0, "the pipe wasn't made");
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
}
