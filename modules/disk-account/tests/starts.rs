//! The daemon as its unit runs it: started by its own command line, it
//! says on its error stream that it is ready. The cases inside the
//! crate start what `serve::run` starts and never `run` itself, which
//! doesn't return, so only these hold what `run` hands the start: its
//! error stream for the log, and the kernel's own list of mounts for
//! the words that name a disk.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use daemon_client::Daemon;
use serde_json::json;

/// How long the case waits on a daemon that says nothing before it
/// gives up; one that says its line is waited on no longer than that.
const PATIENCE: Duration = Duration::from_secs(10);

// Fifteen restarts in a day of switches were timed to the unit's start
// alone: the program served and said nothing.
#[test]
fn the_program_says_it_is_ready_on_its_error_stream_and_answers() {
    let folder = tempfile::tempdir().expect("the case has a folder").keep();
    let socket = folder.join("disk-account.sock");
    let mut child = Command::new(env!("CARGO_BIN_EXE_disk-account"))
        .arg("serve")
        .arg("--socket")
        .arg(&socket)
        .stderr(Stdio::piped())
        .spawn()
        .expect("the daemon starts");
    let said = child.stderr.take().expect("its error stream is piped");
    let daemon = Daemon::served(child, socket, folder);
    let (line, heard) = mpsc::channel();
    std::thread::spawn(move || {
        let mut first = String::new();
        // A stream that ends or won't read says no line, which fails
        // the case below; one that gave up waiting hears nothing.
        let _ = BufReader::new(said).read_line(&mut first);
        let _ = line.send(first);
    });
    let first = heard
        .recv_timeout(PATIENCE)
        .expect("the daemon says a line once it serves");
    let took = first
        .strip_prefix("disk-account: ready in ")
        .and_then(|rest| rest.strip_suffix(" ms\n"));
    assert!(
        took.is_some_and(|took| took.parse::<u64>().is_ok()),
        "its first line was {first:?}"
    );
    let health = daemon.client().ask(&json!({"id": 1, "ask": "health"}));
    assert_eq!(health["disks"], json!(["/"]), "it serves the root's disk");
}

// A word after the socket names a disk by the kernel's own list, which
// the program reads where its cases hand it one: `/proc`, which that
// list is read from, is a mount wherever the list reads, and a folder
// the case made is none.
#[test]
fn the_program_serves_a_mount_the_kernel_lists_and_refuses_a_folder_of_one() {
    let folder = tempfile::tempdir().expect("the case has a folder").keep();
    let socket = folder.join("disk-account.sock");
    let started = |disk: &std::path::Path| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_disk-account"));
        command.arg("serve").arg("--socket").arg(&socket).arg(disk);
        command
    };
    let refused = started(&folder).output().expect("the daemon runs");
    let said = String::from_utf8_lossy(&refused.stderr);
    assert_eq!(
        (refused.status.code(), said.contains("is no mount")),
        (Some(64), true),
        "a folder named as a disk should be refused as usage: {said}"
    );
    let mut serving = started(std::path::Path::new("/proc"));
    let daemon = Daemon::start(serving.stderr(Stdio::null()), socket.clone(), folder);
    let health = daemon.client().ask(&json!({"id": 1, "ask": "health"}));
    assert_eq!(
        health["disks"],
        json!(["/proc"]),
        "it should serve the mount named, and nothing beside it"
    );
}
