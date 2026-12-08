//! How every integration test starts the daemon and writes its files:
//! the daemon over a folder and a stand-in machine, and a file written
//! whole as the harness writes its own. Kept apart from `common`, so a
//! test of the socket alone takes these and nothing it leaves unused.

use std::fs;
use std::path::Path;
use std::process::{Child, Command};
use std::sync::{PoisonError, RwLock};

/// Held by each file while `open` writes it, and alone by each daemon
/// while `alone` starts it. A thread that starts a daemon copies every
/// descriptor the tests have open into the process that becomes it,
/// which keeps them until it is the daemon. A file another case was
/// writing just then is closed for good only at that moment, so its
/// close is heard after that case's own daemon began, as a change to a
/// to-do nothing changed: on a loaded machine one daemon in a hundred
/// was woken once more by it, and said again whatever it had said. A
/// program held open so can't be run until then either. So no daemon
/// starts while such a file is open.
static OPEN: RwLock<()> = RwLock::new(());

/// Does `write`, which opens a file a daemon hears or runs, writes it
/// and closes it, while no daemon is starting.
pub fn open<T>(write: impl FnOnce() -> T) -> T {
    let _open = OPEN.read().unwrap_or_else(PoisonError::into_inner);
    write()
}

/// Does `start`, which starts a daemon and answers once it is one,
/// while no file `open` writes is open, so the daemon's start holds
/// none of them open. It is held for the start alone, never for a wait
/// on what the daemon then does, which would queue every other start
/// and write behind it.
fn alone<T>(start: impl FnOnce() -> T) -> T {
    let _alone = OPEN.write().unwrap_or_else(PoisonError::into_inner);
    start()
}

/// The daemon over `dir`, whose `root/proc/stat` says the boot.
pub fn command(dir: &Path, systemctl: &Path) -> Command {
    let root = dir.join("root");
    fs::create_dir_all(root.join("proc")).unwrap();
    fs::write(root.join("proc/stat"), "cpu 1\nbtime 1794200000\n").unwrap();
    fs::create_dir_all(dir.join("waiting")).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_to-do"));
    command
        .arg(dir.join("waiting"))
        .arg(dir.join("verdicts.json"))
        .arg(dir.join("signins"))
        .arg(dir.join("core.git"))
        .args(["--follower", "none", "--root"])
        .arg(&root)
        .arg("--systemctl")
        .arg(systemctl);
    command
}

/// Starts `command`, a daemon, `alone`: answered once the process is
/// the daemon, with what it copied closed.
pub fn begun(command: &mut Command) -> Child {
    alone(|| command.spawn().unwrap())
}

/// Writes a file whole, under another name, then renames it, as the
/// harness and the shell write theirs. It is closed before any daemon
/// next starts, so its close is heard as it is written and not after.
pub fn written(path: &Path, text: &str) {
    let writing = path.with_extension("writing");
    open(|| fs::write(&writing, text).unwrap());
    fs::rename(writing, path).unwrap();
}
