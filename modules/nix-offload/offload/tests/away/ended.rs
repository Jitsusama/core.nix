//! How a run handed to the machine's program ends, said apart: one
//! nothing took, one the program won't take, one whose end never came
//! home, one that outlasts its time and one its caller stops.

use super::{LONGEST, Machine, exists, says};
use std::fs;
use std::time::Duration;

#[test]
fn a_program_that_finds_no_machine_or_cant_start_is_a_refusal() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.at("status"), "75").expect("the program's status");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &[
            "cargo test wasn't run, since",
            "hand-over found no machine to run it",
            "ask again once one has room",
        ],
    );
    fs::remove_file(machine.at("hand-over")).expect("the program is gone");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &["cargo test wasn't run, since", "hand-over couldn't start"],
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

// Until 18 December a program had one code for a run nothing took, one
// it wouldn't take and one whose end it never heard: each read here as
// «ask again once one has room», of a run that might still be going.
#[test]
fn a_program_that_wont_take_the_ask_isnt_told_to_ask_again() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.at("status"), "77").expect("the program's status");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(77), "{said}");
    says(
        &said,
        &[
            "cargo test wasn't run, since",
            "hand-over won't take it as it was asked, as it said above",
        ],
    );
    assert!(
        !said.contains("ask again"),
        "an ask refused as it stands was told to ask again: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

#[test]
fn a_run_whose_end_never_came_home_isnt_said_as_not_run() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.at("status"), "69").expect("the program's status");
    let (ran, said) = machine.cargo(&["test"], &[]);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &[
            "cargo test was handed over by",
            "and its end never came home",
            "it may still be running where it went",
        ],
    );
    assert!(
        !said.contains("wasn't run") && !said.contains("ask again"),
        "a run that may still be going was said as one that never ran: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

/// A machine whose program writes its process's number to the home's
/// `program-is` and goes on until it is told to stop, which it writes
/// to `program-stopped` before it ends 69.
fn handing_one_that_goes_on() -> Machine {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(
        machine.at("hand-over"),
        "#!/bin/sh\nhere=$(dirname \"$0\")\n\
         trap 'kill $!; echo stopped > \"$here/program-stopped\"; exit 69' TERM\n\
         sleep 300 &\necho $$ > \"$here/program-is\"\nwait\n",
    )
    .expect("a program that goes on");
    machine
}

#[test]
fn a_program_that_outlasts_its_time_is_told_to_stop() {
    let machine = handing_one_that_goes_on();
    let (ran, said) = machine.cargo(&["test"], &[("NIX_OFFLOAD_HANDED_LONGEST", "1")]);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &[
            "cargo test was handed to",
            "which hadn't ended after 1 s",
            "was told to stop, and the run it started is its to stop too",
        ],
    );
    assert!(
        exists(&machine.at("program-stopped")),
        "a program that outlasted its time was never told to stop: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

#[test]
fn a_stop_sent_here_reaches_the_machines_program() {
    let machine = handing_one_that_goes_on();
    let run = machine.started(&["test"], &[]);
    let since = test_pace::Timed::start();
    while !exists(&machine.at("program-is")) {
        assert!(
            since.within(LONGEST),
            "the program never started, and {}",
            since.said(LONGEST)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    // The stop goes to nix-offload alone: waited for with no more, the
    // program went on, and so did the run it had started elsewhere.
    let asked = i32::try_from(run.id()).expect("a process's number");
    // SAFETY: kill reads nothing of this process but its arguments.
    assert_eq!(unsafe { libc::kill(asked, libc::SIGTERM) }, 0, "the stop");
    let (ran, said) = machine.ended(run);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    assert!(
        exists(&machine.at("program-stopped")),
        "the program was never told of the stop sent to nix-offload: {said}"
    );
}
