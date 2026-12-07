//! How every integration test starts the daemon and writes its files:
//! the daemon over a folder and a stand-in machine, and a file written
//! whole as the harness writes its own. Kept apart from `common`, so a
//! test of the socket alone takes these and nothing it leaves unused.

use std::fs;
use std::path::Path;
use std::process::Command;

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

/// Writes a file whole, under another name, then renames it, as the
/// harness and the shell write theirs.
pub fn written(path: &Path, text: &str) {
    let writing = path.with_extension("writing");
    fs::write(&writing, text).unwrap();
    fs::rename(writing, path).unwrap();
}
