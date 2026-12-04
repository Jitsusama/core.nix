//! A guard whose step never asks after a stop, told to stop as systemd
//! tells one, ends by that signal within its patience. It's a program of
//! its own with no test harness, since a harness's threads leave the
//! signal open where the guard's watch isn't, and one of them would take
//! it instead: the guard blocks its stops before any thread starts.

use std::io::BufRead;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::time::Duration;

/// Set in the child, which stands in for the guard.
const HELD: &str = "DISK_GUARD_TEST_HELD_STEP";

fn main() {
    if std::env::var_os(HELD).is_some() {
        held_step();
        return;
    }
    // Held short of the held step's thirty seconds, which a stop waiting for
    // the step to end takes: begun before the guard, as its step is.
    let stepping = test_pace::Timed::start().short_of(Duration::from_secs(30));
    let mut child = Command::new(std::env::current_exe().unwrap())
        .env(HELD, "1")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    assert!(
        said.read_line(&mut line).unwrap() > 0,
        "the guard never stepped"
    );
    // Held short of the five seconds the system's unit gives a stop before
    // it kills the guard (nixos.nix's TimeoutStopSec), which a stop slower
    // than that would never reach. The account's unit gives three seconds,
    // which the stop's patience and its closing of as many as 1,024
    // fanotify groups, 2.5 ms each, come too near to time on a busy host,
    // so serve.rs holds them under it where they're set.
    let told = test_pace::Timed::start().short_of(Duration::from_secs(5));
    let pid = libc::pid_t::try_from(child.id()).unwrap();
    // SAFETY: kill takes a pid and a signal and touches no memory.
    assert_eq!(
        unsafe { libc::kill(pid, libc::SIGTERM) },
        0,
        "it couldn't be told"
    );
    let ended = loop {
        if let Some(ended) = child.try_wait().unwrap() {
            break ended;
        }
        if !stepping.within(Duration::from_secs(10)) {
            let _ = child.kill();
            panic!(
                "the step held the stop: it {}",
                stepping.said(Duration::from_secs(10))
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(
        ended.signal(),
        Some(libc::SIGTERM),
        "it ended otherwise: {ended:?}"
    );
    // The guard waits its STOP_PATIENCE on the step, then the watch's next
    // look, 50 ms at most, lets the stop through, and the signal ends it.
    let stop_waits = disk_guard::serve::STOP_PATIENCE + Duration::from_millis(150);
    assert!(
        told.within(stop_waits),
        "stopping {}",
        told.said(stop_waits)
    );
}

/// Blocks its stops as the daemon does, before any thread, starts the
/// watch, then steps for longer than any stop would wait.
fn held_step() {
    let _wait = disk_guard::serve::stopping(&[libc::SIGTERM]).unwrap();
    disk_guard::serve::leave_when_held_up(&[libc::SIGTERM], std::io::sink()).unwrap();
    println!("stepping");
    // The step that never asks: longer than the parent waits, so only the
    // watch letting the stop through ends it in time.
    std::thread::sleep(Duration::from_secs(30));
}
