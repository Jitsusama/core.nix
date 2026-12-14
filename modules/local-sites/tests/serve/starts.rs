//! The server's start (../serve.rs runs this): what a machine that can
//! give it no thread for its clock is told, before anything is served.

use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;

use serde_json::json;

use super::PATIENCE;

/// Whether the limit on an account's threads holds the one these cases
/// run as, which a case of a server given no thread stands on. No such
/// limit holds root, so as root the server would be given its thread and
/// `case` could judge nothing: it stands aside, and this says so straight
/// to standard error, past what cargo keeps back of a case that passes,
/// so the line is in the log of every run that judged nothing.
pub fn held_to_a_limit(case: &str) -> bool {
    let account = std::fs::metadata("/proc/self").map(|own| own.uid());
    if account.ok() != Some(0) {
        return true;
    }
    let aside = "stood aside and judged nothing: it runs as root, which no limit on threads holds";
    let _ = writeln!(io::stderr(), "the case of {case} {aside}");
    false
}

#[test]
fn a_server_given_no_thread_for_its_clock_says_so_and_ends() {
    if !held_to_a_limit("a server given no thread for its clock") {
        return;
    }
    let folder =
        std::env::temp_dir().join(format!("local-sites-threadless-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the folder");
    // It is told to listen on a port only root may, so it can serve
    // nothing whatever it does and takes no port another case's server
    // could be given: it ends, and what it says shows how far it got.
    let config = json!({
        "listen": "127.0.0.1:1",
        "names": ["localhost"],
        "documents": folder
    });
    let file = folder.join("config.json");
    std::fs::write(&file, config.to_string()).expect("the config");
    // A shell that limits the threads its account may run to fewer than
    // run already, then becomes the server, which is then given none.
    let mut server = Command::new("bash")
        .args(["-c", r#"ulimit -u 1 && exec "$0" --config "$1""#])
        .arg(env!("CARGO_BIN_EXE_local-sites"))
        .arg(&file)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the shell runs");
    // What it says is read on a thread of the case's own, to its end,
    // which comes as the server ends: so the case waits for that no
    // longer than `PATIENCE`. A machine that lets an account listen on
    // that port and holds it to no limit would have the server serve for
    // ever, and the case with it.
    let mut saying = server.stderr.take().expect("what the server says");
    let (says, said) = mpsc::channel();
    thread::spawn(move || {
        let mut all = String::new();
        let _ = saying.read_to_string(&mut all);
        let _ = says.send(all);
    });
    let said = said.recv_timeout(PATIENCE);
    if said.is_err() {
        let _ = server.kill();
    }
    let ended = server.wait().expect("the server's end");
    let _ = std::fs::remove_dir_all(&folder);
    let given = "the machine didn't refuse it the thread, as it refuses none to an account its \
                 limit doesn't hold, or the server asks for no thread before it serves";
    let Ok(said) = said else {
        panic!("a server held to no thread of its own still served after {PATIENCE:?}: {given}");
    };
    assert!(
        said.contains("local-sites can't start the clock its watches are timed by"),
        "a server held to no thread of its own didn't say its clock was given none: {given}. \
         It ended, {ended}, saying {said:?}"
    );
    assert_eq!(
        ended.code(),
        Some(1),
        "a server given no thread for its clock ended otherwise than as failed"
    );
}
