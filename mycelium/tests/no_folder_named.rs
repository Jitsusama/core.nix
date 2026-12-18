//! A program whose login names it no folder goes no further. Neither
//! a runtime folder nor a temporary folder of its own is named, so the
//! one left is the machine's shared temporary folder, which any account
//! may make first: a node serves no socket there and a command looks
//! for none, each told which variable names the folder. A command that
//! names its socket asks that socket all the same, and looks for the
//! sessions held beside it, never in the shared folder; a node told a
//! temporary folder alone serves in it, and a command told one looks
//! for the sessions held there whatever socket it names. At a terminal
//! a command is told so in parts, as any refusal it ends on is. The
//! cases run off macOS alone, where the system itself names the
//! account's folder.

use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::time::{Duration, Instant};

use process::{made, mycelium};

mod process;
#[cfg(not(target_os = "macos"))]
mod terminal;

/// How long a node has to end by itself.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a command is told where its login names no folder.
const NONE_LOOKED_FOR: &str = "mycelium: no runtime folder is named for this login, so no node \
     is looked for; set XDG_RUNTIME_DIR to the folder its node serves in, or name its socket \
     with `--socket`\n";

/// What a node is told where its login names no folder.
const NONE_SERVED: &str = "mycelium: no runtime folder is named for this login, so work's node \
     serves no socket; set XDG_RUNTIME_DIR to a folder only this account enters and start it \
     again\n";

/// `mycelium` given `words` under `home` by a login that names neither
/// a runtime folder nor a temporary one.
fn named_no_folder(home: &Path, words: &[&str]) -> Command {
    let mut command = mycelium(home, words);
    command
        .env_remove("MYCELIUM_HELD")
        .env_remove("MYCELIUM_REALM")
        .env_remove("XDG_RUNTIME_DIR")
        .env_remove("TMPDIR");
    command
}

/// A hold that ended, `id`, its outcome kept in the folder of held
/// sessions beside the sockets in `folder`, which is made.
fn ended_beside(folder: &Path, id: &str) {
    let held = folder.join("work.held");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&held)
        .expect("the folder of held sessions");
    let outcome = serde_json::json!({
        "id": id,
        "command": ["true"],
        "since": "2026-12-01T19:00:00Z",
        "at": "2026-12-01T19:00:01Z",
        "code": 3,
        "tail": [],
    });
    std::fs::write(held.join(format!("{id}.ended")), outcome.to_string()).expect("its outcome");
}

/// What `asked` wrote to stdout and to stderr.
fn said(asked: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&asked.stdout).into_owned(),
        String::from_utf8_lossy(&asked.stderr).into_owned(),
    )
}

/// How `node` ended and what it wrote to stderr, or none where it
/// still ran past [`PATIENCE`] and was stopped.
fn ended(mut node: Child) -> Option<(ExitStatus, String)> {
    let began = Instant::now();
    loop {
        let stands = node.try_wait().expect("the node says how it stands");
        if stands.is_some() {
            let whole = node.wait_with_output().expect("what the node said");
            return Some((whole.status, said(&whole).1));
        }
        if Instant::now() >= began + PATIENCE {
            let _ = node.kill();
            let _ = node.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_command_whose_login_names_no_folder_looks_for_no_node_and_says_which_variable_names_one() {
    let home = tempfile::tempdir().expect("a home");

    let asked = named_no_folder(home.path(), &["sessions"])
        .output()
        .expect("sessions runs");
    let (out, err) = said(&asked);

    assert_eq!(asked.status.code(), Some(77), "it ends refused: {err}");
    assert_eq!(err, NONE_LOOKED_FOR, "told the variable and the flag");
    assert!(out.is_empty(), "and prints no line: {out}");
}

// A person at a terminal reads what is wrong under the failed mark and
// what to set or type under that, where the one line a program reads
// ran past the window's width, and the command ends 77 all the same.
#[cfg(not(target_os = "macos"))]
#[test]
fn at_a_terminal_a_command_whose_login_names_no_folder_is_told_in_parts_and_ends_the_same() {
    let home = tempfile::tempdir().expect("a home");
    let mut asked = named_no_folder(home.path(), &["sessions"]);
    asked.env("NO_COLOR", "1").env_remove("COLUMNS");

    let (code, told) = terminal::ran(asked, Some(500), PATIENCE);

    let line = NONE_LOOKED_FOR.trim_end().strip_prefix("mycelium: ");
    let (wrong, way) = line
        .and_then(|line| line.split_once("; "))
        .expect("what is wrong, then a way");
    assert_eq!(code, Some(77), "it ends refused: {told}");
    assert_eq!(
        told,
        format!("✕ {wrong}\n  {way}\n"),
        "every word of the one line, in its parts"
    );
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_variable_that_says_no_letters_names_no_folder() {
    let home = tempfile::tempdir().expect("a home");

    let asked = named_no_folder(home.path(), &["sessions"])
        .env("XDG_RUNTIME_DIR", "")
        .env("TMPDIR", "")
        .current_dir(home.path())
        .output()
        .expect("sessions runs");
    let (out, err) = said(&asked);

    assert_eq!(asked.status.code(), Some(77), "it ends refused: {err}");
    assert_eq!(err, NONE_LOOKED_FOR, "as where neither is set");
    assert!(out.is_empty(), "and prints no line: {out}");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_node_whose_login_names_no_folder_serves_no_socket_and_says_which_variable_names_one() {
    let home = tempfile::tempdir().expect("a home");

    let node = named_no_folder(home.path(), &["node", "--machine", "kestrel"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the node runs");
    let (status, err) = ended(node).expect("a node that ends by itself, serving nothing");

    assert_eq!(status.code(), Some(77), "it ends refused: {err}");
    assert_eq!(err, NONE_SERVED, "told the variable to set");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_node_that_names_its_socket_is_refused_all_the_same() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let socket = socket.to_str().expect("a socket named in text");

    let node = named_no_folder(
        home.path(),
        &["--socket", socket, "node", "--machine", "kestrel"],
    )
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::piped())
    .spawn()
    .expect("the node runs");
    let (status, err) = ended(node).expect("a node that ends by itself, serving nothing");

    assert_eq!(status.code(), Some(77), "it ends refused: {err}");
    assert_eq!(err, NONE_SERVED, "its holds would lie in the shared folder");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_command_that_names_its_socket_asks_it_whatever_its_login_names() {
    let home = tempfile::tempdir().expect("a home");
    let socket = home.path().join("work.sock");
    let named = socket.to_str().expect("a socket named in text");

    let asked = named_no_folder(home.path(), &["--socket", named, "sessions"])
        .output()
        .expect("sessions runs");
    let (out, err) = said(&asked);

    assert_eq!(
        asked.status.code(),
        Some(1),
        "it ends as any failure: {err}"
    );
    assert!(
        err.contains(&format!("no node answers at {named}")),
        "having asked the socket it named, where no node is: {err}"
    );
    assert!(out.is_empty(), "and prints no line: {out}");
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_node_told_a_temporary_folder_alone_serves_its_socket_there() {
    let home = tempfile::tempdir().expect("a home");
    let temporary = home.path().join("t");
    std::fs::create_dir(&temporary).expect("a temporary folder of its own");
    let socket = temporary.join("mycelium").join("work.sock");

    let mut node = named_no_folder(home.path(), &["node", "--machine", "kestrel"])
        .env("TMPDIR", &temporary)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the node runs");
    let served = std::panic::catch_unwind(|| made(&temporary, &socket, PATIENCE));
    let _ = node.kill();
    let _ = node.wait();

    assert!(
        served.is_ok(),
        "a node serving at {} within {PATIENCE:?}, as a fenced one does",
        socket.display()
    );
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_command_that_names_its_socket_looks_for_held_sessions_beside_it() {
    let home = tempfile::tempdir().expect("a home");
    let beside = home.path().join("n");
    ended_beside(&beside, "gone1");
    let socket = beside.join("work.sock");
    let named = socket.to_str().expect("a path in plain letters");

    let asked = named_no_folder(home.path(), &["--socket", named, "holds", "gone1"])
        .stdin(Stdio::null())
        .output()
        .expect("holds runs");
    let (_, err) = said(&asked);

    assert!(
        err.contains("nothing is held as gone1: it exited 3 at 2026-12-01T19:00:01Z"),
        "wanted the hold that ended beside the socket named, read there: {err}"
    );
}

#[cfg(not(target_os = "macos"))]
#[test]
fn a_command_told_a_temporary_folder_looks_for_held_sessions_there_whatever_socket_it_names() {
    let home = tempfile::tempdir().expect("a home");
    let temporary = home.path().join("t");
    ended_beside(&temporary.join("mycelium"), "gone1");
    let socket = home.path().join("n").join("work.sock");
    let named = socket.to_str().expect("a path in plain letters");

    let asked = named_no_folder(home.path(), &["--socket", named, "holds", "gone1"])
        .env("TMPDIR", &temporary)
        .stdin(Stdio::null())
        .output()
        .expect("holds runs");
    let (_, err) = said(&asked);

    assert!(
        err.contains("nothing is held as gone1: it exited 3 at 2026-12-01T19:00:01Z"),
        "wanted the hold that ended under the temporary folder, read there: {err}"
    );
}
