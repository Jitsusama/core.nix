//! Ends of a build typed for here that the wait for cargo alone can
//! bring about: one whose end can't be read, and one that takes its
//! time over a stop.

use super::{LONGEST, Machine, exists, says};
use std::fs;
use std::time::Duration;

// Started to ignore its children's ends, as under a supervisor that
// does, nix-offload can't read how cargo ended. That came back as the
// error of a cargo that couldn't start, before the build was kept.
// Held on Linux alone, which keeps a child's end ignored across the
// start of a program: whether another kernel does is its own to say.
#[cfg(target_os = "linux")]
#[test]
fn a_typed_build_whose_end_cant_be_read_is_kept_and_not_said_as_unstarted() {
    use std::os::unix::process::CommandExt;

    let machine = Machine::handing();
    let mut asked = machine.asked_in(
        &machine.tree(),
        &["build"],
        &[("NIX_OFFLOAD_CARGO", "here")],
    );
    // SAFETY: signal is safe between fork and exec.
    unsafe {
        asked.pre_exec(|| {
            libc::signal(libc::SIGCHLD, libc::SIG_IGN);
            Ok(())
        });
    }
    let (ran, said) = machine.ended(asked.spawn().expect("nix-offload runs"));
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &["cargo build ran on this machine, and how it ended couldn't be read"],
    );
    assert!(
        !said.contains("couldn't start"),
        "a cargo that ran was said as one that couldn't start: {said}"
    );
    assert_eq!(machine.cargo_ran().as_deref(), Some("build"));
    let kept = fs::read_to_string(machine.at("state/nix-offload/typed-here.jsonl"))
        .expect("the journal of builds typed for here");
    let line: serde_json::Value = serde_json::from_str(kept.trim()).expect("one line of JSON");
    assert_eq!(
        (line["subcommand"].as_str(), line["status"].is_null()),
        (Some("build"), true),
        "a build whose end went unread wasn't kept as one of no known end: {kept}"
    );
}

// cargo typed for here is waited for with no time and no grace, and no
// case failed if it were given the ten seconds of a handed run: a build
// that takes its time over a stop was then ended mid-write.
#[test]
fn a_typed_build_that_takes_its_time_over_a_stop_is_never_ended_from_here() {
    let machine = Machine::handing();
    // Deaf to the stop, it ends by itself two seconds past the ten a
    // handed program is given.
    fs::write(
        machine.at("cargo"),
        "#!/bin/sh\ntrap '' TERM\necho $$ > \"$(dirname \"$0\")/cargo-is\"\nsleep 12\nexit 5\n",
    )
    .expect("a cargo that takes its time");
    let run = machine.started(&["build"], &[("NIX_OFFLOAD_CARGO", "here")]);
    let since = test_pace::Timed::start();
    while !exists(&machine.at("cargo-is")) {
        assert!(
            since.within(LONGEST),
            "cargo never started, and {}",
            since.said(LONGEST)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let asked = i32::try_from(run.id()).expect("a process's number");
    // SAFETY: kill reads nothing of this process but its arguments.
    assert_eq!(unsafe { libc::kill(asked, libc::SIGTERM) }, 0, "the stop");
    let (ran, said) = machine.ended(run);
    assert_eq!(
        ran.status.code(),
        Some(5),
        "a cargo that ended by itself after a stop didn't end as it did: {said}"
    );
}
