//! The daemon as its unit runs it: started by its own command line, it
//! says on its error stream that it is ready. The cases inside the
//! crate start what `serve::run` starts and never `run` itself, which
//! doesn't return, so only these hold what `run` hands the start: its
//! error stream for the log, and the kernel's own list of mounts for
//! the words that name a disk.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use daemon_client::Daemon;
use serde_json::json;

/// How long the case waits on a daemon that says nothing before it
/// gives up; one that says its line is waited on no longer than that.
const PATIENCE: Duration = Duration::from_secs(10);

/// The first line `child` says on its error stream, which the case
/// piped: one that serves says it is ready, and one that refuses says
/// why, so neither is waited on to end.
fn first_said(child: &mut Child) -> String {
    let said = child.stderr.take().expect("its error stream is piped");
    let (line, heard) = mpsc::channel();
    std::thread::spawn(move || {
        let mut first = String::new();
        // A stream that ends or won't read says no line, which fails
        // the case that asked; one that gave up waiting hears nothing.
        let _ = BufReader::new(said).read_line(&mut first);
        let _ = line.send(first);
    });
    heard
        .recv_timeout(PATIENCE)
        .expect("the daemon says a line once it serves or refuses")
}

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
    let first = first_said(&mut child);
    let daemon = Daemon::served(child, socket, folder);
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
    // Its first line and not its end is waited on: one that took the
    // folder as a mount serves, and never ends.
    let mut refused = started(&folder)
        .stderr(Stdio::piped())
        .spawn()
        .expect("the daemon runs");
    let said = first_said(&mut refused);
    let told = said.contains("is no mount");
    if !told {
        // Stopped, so the wait below ends: it may have ended already.
        let _ = refused.kill();
    }
    let ended = refused.wait().expect("the daemon ends");
    assert_eq!(
        (told, ended.code()),
        (true, Some(64)),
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
    // Read once, the disk is held by the kernel's own list and its own
    // answer for the path, through what the program hands the daemon:
    // no case inside the crate runs that.
    let listed = daemon.client().ask(&json!({"id": 2, "ask": "list"}));
    let health = daemon.client().ask(&json!({"id": 3, "ask": "health"}));
    let source = health["sources"]["/proc"].to_string();
    assert!(
        !source.contains("mount"),
        "a mount the kernel lists should be held as that mount: {source}, and {listed}"
    );
}
