//! `mycelium holds` asked where the realm's folder of holds is there
//! and can't be read: it lists nothing, says so and ends as refused,
//! since a listing that ends as done with nothing listed reads to a
//! caller as none held. A folder that isn't there holds none, and
//! ends as done.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// What the table every command ends by gives a thing not done on
/// purpose (`docs/commands.md`).
const REFUSED: i32 = 77;

/// `mycelium holds`, its home `home`.
fn holds(home: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mycelium"))
        .args(["--realm", "work", "holds"])
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", home.join("r"))
        .env("XDG_STATE_HOME", home.join("s"))
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .stdin(Stdio::null())
        .output()
        .expect("mycelium runs")
}

/// Where the realm's folder of held sessions is under `home`.
fn held_under(home: &Path) -> PathBuf {
    home.join("r").join("mycelium").join("work.held")
}

/// Holds `ran`, the listing where `what` lay at `held`, to its
/// refusal: it ends as refused, lists nothing, and says by the name
/// of what lay there that it can't be read and that this tells
/// nothing of whether anything is held.
fn refused_unread(ran: &Output, held: &Path, what: &str) {
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert_eq!(
        ran.status.code(),
        Some(REFUSED),
        "{what} ends the listing as refused: {stderr}"
    );
    assert!(
        ran.stdout.is_empty(),
        "{what} lists nothing: {}",
        String::from_utf8_lossy(&ran.stdout)
    );
    let named = format!(
        "mycelium: what is held in work can't be read ({}: ",
        held.display()
    );
    assert!(
        stderr.contains(&named),
        "{what} is said unread, by its name: {stderr}"
    );
    assert!(
        stderr.contains("so this lists nothing and says nothing of whether anything is held"),
        "{what} is said to tell nothing of what is held: {stderr}"
    );
}

#[test]
fn a_folder_of_holds_that_cant_be_read_is_said_and_ends_refused() {
    // Root reads any folder, so a mode shuts none to it and proves
    // nothing there.
    if rustix::process::geteuid().is_root() {
        eprintln!(
            "a_folder_of_holds_that_cant_be_read_is_said_and_ends_refused judged nothing: \
             root reads a folder of any mode"
        );
        return;
    }
    let home = tempfile::tempdir().expect("a home");
    let held = held_under(home.path());
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the held folder");
    // One that doesn't list, and one that lists and can't be searched.
    for mode in [0o000, 0o400] {
        fs::set_permissions(&held, fs::Permissions::from_mode(mode)).expect("its mode");
        let ran = holds(home.path());
        // Put back before anything is judged, so the home can be
        // cleared away whatever is found.
        fs::set_permissions(&held, fs::Permissions::from_mode(0o700)).expect("its mode back");
        let stderr = String::from_utf8_lossy(&ran.stderr);
        assert_eq!(
            ran.status.code(),
            Some(REFUSED),
            "a folder of mode {mode:o} ends the listing as refused: {stderr}"
        );
        assert!(
            ran.stdout.is_empty(),
            "a folder of mode {mode:o} lists nothing: {}",
            String::from_utf8_lossy(&ran.stdout)
        );
        let named = format!(
            "mycelium: what is held in work can't be read ({}: ",
            held.display()
        );
        assert!(
            stderr.contains(&named),
            "a folder of mode {mode:o} is said unread, by its name: {stderr}"
        );
        assert!(
            stderr.contains(
                "so this lists nothing and says nothing of whether anything is held; \
                 ask as the account that holds them"
            ),
            "a folder of mode {mode:o} is said with who can read it: {stderr}"
        );
    }
}

// A plain file where the folder of holds lies reads as a folder to
// no account, root among them, so the refusal is judged here whoever
// runs the case.
#[test]
fn a_folder_of_holds_that_is_a_plain_file_is_said_and_ends_refused() {
    let home = tempfile::tempdir().expect("a home");
    let held = held_under(home.path());
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(held.parent().expect("the folder the holds lie in"))
        .expect("the realm's folder");
    fs::write(&held, "").expect("a plain file where the folder of holds lies");
    let ran = holds(home.path());
    refused_unread(&ran, &held, "a plain file there");
    assert!(
        held.is_file(),
        "the listing leaves the plain file as it lay"
    );
}

#[test]
fn a_folder_of_holds_that_isnt_there_lists_none_and_ends_done() {
    let home = tempfile::tempdir().expect("a home");
    let ran = holds(home.path());
    let stderr = String::from_utf8_lossy(&ran.stderr);
    assert!(
        !held_under(home.path()).exists(),
        "the listing makes no folder of holds where none is"
    );
    assert_eq!(
        ran.status.code(),
        Some(0),
        "with no folder of holds the listing ends as done: {stderr}"
    );
    assert!(
        ran.stdout.is_empty(),
        "with no folder of holds it lists none: {}",
        String::from_utf8_lossy(&ran.stdout)
    );
    assert!(
        !stderr.contains("can't be read"),
        "with no folder of holds it says nothing unread: {stderr}"
    );
}
