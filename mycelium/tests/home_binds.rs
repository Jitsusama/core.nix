//! A home made for a test whose node binds a socket under it
//! ([`homes::short_home`]), where the temporary folder is a short link
//! to a long one, as a session's own is. A node reads where it stands
//! with no link in it and binds its socket there, so a home counted
//! by the temporary folder's name alone is one no node serves in.
//!
//! The temporary folder is a process's own word, so the case runs
//! this program again with the link as that folder, and the run
//! within makes the home and binds in it.

use std::fs;
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};

mod homes;

/// Set for the run within, which makes the home and binds in it.
const WITHIN: &str = "HOME_BINDS_WITHIN";

/// Where a node's socket lies below its home.
const SOCKET: &str = "r/mycelium/work.sock";

/// More bytes than a socket's path may hold on any system the tests
/// run on, so a folder so named is past it wherever it lies.
const PAST_A_SOCKETS_PATH: usize = 120;

/// More bytes than a link of one letter, a home in it and a node's
/// socket in that home take below a folder: in a folder that leaves
/// this many, the link is a temporary folder short by its name.
const A_LINK_AND_A_HOME: usize = 60;

/// Runs this program's `case` again with `temporary` as its temporary
/// folder, as the run within. What that run prints is kept from this
/// one's output, where it would read as a second program's result,
/// and what it said of a failure is said here.
fn runs_within(case: &str, temporary: &Path) {
    let ran = Command::new(std::env::current_exe().expect("this program"))
        .args(["--exact", case, "--nocapture"])
        .env(WITHIN, "1")
        .env("TMPDIR", temporary)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .expect("this program runs again");
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(
        ran.status.success(),
        "{case} failed under {} ({}):\n{said}",
        temporary.display(),
        ran.status
    );
}

#[test]
fn a_home_under_a_short_link_to_a_long_folder_binds_a_socket_by_its_whole_path() {
    if std::env::var_os(WITHIN).is_none() {
        let dir = homes::short_home(A_LINK_AND_A_HOME);
        let long = dir.path().join("l".repeat(PAST_A_SOCKETS_PATH));
        fs::create_dir(&long).expect("a folder with a long name");
        let link = dir.path().join("t");
        symlink(&long, &link).expect("a short link to it");
        return runs_within(
            "a_home_under_a_short_link_to_a_long_folder_binds_a_socket_by_its_whole_path",
            &link,
        );
    }
    let home = homes::short_home(SOCKET.len() + 1);
    // As a node itself reads where it stands.
    let home = fs::canonicalize(home.path()).expect("the home, with no link in it");
    let socket = home.join(SOCKET);
    fs::create_dir_all(home.join("r/mycelium")).expect("its sockets' folder is made");
    let bound = UnixListener::bind(&socket);
    assert!(
        bound.is_ok(),
        "no socket binds at {}: {bound:?}",
        socket.display()
    );
}
