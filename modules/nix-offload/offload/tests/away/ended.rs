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
    handing_one_that_answers_a_stop_with(69)
}

/// [`handing_one_that_goes_on`], the program ending `code` once told.
fn handing_one_that_answers_a_stop_with(code: u8) -> Machine {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(
        machine.at("hand-over"),
        format!(
            "#!/bin/sh\nhere=$(dirname \"$0\")\n\
             trap 'kill $!; echo stopped > \"$here/program-stopped\"; exit {code}' TERM\n\
             sleep 300 &\necho $$ > \"$here/program-is\"\nwait\n"
        ),
    )
    .expect("a program that goes on");
    machine
}

#[test]
fn a_program_that_outlasts_its_time_is_told_to_stop() {
    let machine = handing_one_that_goes_on();
    // Long enough on a host this busy for the program to reach the line
    // that hears a stop: told before it, it ends unheard and writes
    // nothing, though nix-offload did as it should.
    let longest = test_pace::allowance(Duration::from_secs(2), test_pace::busyness())
        .as_secs()
        .max(2);
    let (ran, said) = machine.cargo(
        &["test"],
        &[("NIX_OFFLOAD_HANDED_LONGEST", &longest.to_string())],
    );
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &[
            "cargo test was handed to",
            &format!("which hadn't ended after {longest} s"),
            "was told to stop, and ended 69; the run it started is its to stop too",
        ],
    );
    assert!(
        exists(&machine.at("program-stopped")),
        "a program that outlasted its time was never told to stop: {said}"
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

// Every stand-in ended at its stop, so the ten seconds a handed program
// is given could go from the road cargo takes and nothing failed: a
// program deaf to its stop then held nix-offload, and whoever asked,
// for as long as it liked.
#[test]
fn a_program_deaf_to_its_times_stop_is_ended_ten_seconds_on() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(
        machine.at("hand-over"),
        "#!/bin/sh\ntrap '' TERM\nexec sleep 300\n",
    )
    .expect("a program deaf to its stop");
    let began = std::time::Instant::now();
    let (ran, said) = machine.cargo(&["test"], &[("NIX_OFFLOAD_HANDED_LONGEST", "1")]);
    // A program the stop simply ended is said the same way, a second
    // in: only the time tells this one was deaf and given its ten.
    assert!(
        began.elapsed() >= Duration::from_secs(11),
        "a program deaf to its stop wasn't given ten seconds past its one: {said}"
    );
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &[
            "which hadn't ended after 1 s",
            "didn't heed the stop and was ended, so the run it started may still be going",
        ],
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}

/// `nix-offload cargo test` started on `machine` and, once its program
/// says it runs, told to stop: how it ended and what it said. The stop
/// goes to nix-offload alone.
fn stopped_once_its_program_runs(machine: &Machine) -> (super::Ran, String) {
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
    let asked = i32::try_from(run.id()).expect("a process's number");
    // SAFETY: kill reads nothing of this process but its arguments.
    assert_eq!(unsafe { libc::kill(asked, libc::SIGTERM) }, 0, "the stop");
    machine.ended(run)
}

#[test]
fn a_stop_sent_here_reaches_the_machines_program() {
    // Waited for with no more, the program went on, and so did the run
    // it had started elsewhere.
    let machine = handing_one_that_goes_on();
    let (ran, said) = stopped_once_its_program_runs(&machine);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    assert!(
        exists(&machine.at("program-stopped")),
        "the program was never told of the stop sent to nix-offload: {said}"
    );
    // What it ended with is its word on the stop: read as cargo's, or
    // as a run unheard of, a run put down as asked was said as neither.
    says(
        &said,
        &["cargo test was stopped here, and", "told so, ended 69"],
    );
    assert!(
        !said.contains("never came home") && !said.contains("failed where it was handed"),
        "a run stopped as asked was said as unheard of, or as cargo's failure: {said}"
    );
}

// A program may answer a stop with 0, and a run put down part way then
// ended 0 with nothing said: read by `&&`, or by an agent, as cargo
// passing.
#[test]
fn a_stopped_run_whose_program_ends_done_still_says_it_was_stopped() {
    let machine = handing_one_that_answers_a_stop_with(0);
    let (ran, said) = stopped_once_its_program_runs(&machine);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    says(
        &said,
        &[
            "cargo test was stopped here, and",
            "told so, ended 0, its word that the run had ended done before the stop reached it",
        ],
    );
}

// A bound nobody could read was taken for ninety minutes with nothing
// said, so a mistyped one looked like one that held.
#[test]
fn a_time_that_is_no_count_of_seconds_is_said_and_the_usual_one_kept() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(machine.at("status"), "0").expect("the program's status");
    let (ran, said) = machine.cargo(&["test"], &[("NIX_OFFLOAD_HANDED_LONGEST", "soon")]);
    assert_eq!(ran.status.code(), Some(0), "{said}");
    says(
        &said,
        &[
            "NIX_OFFLOAD_HANDED_LONGEST=soon is no count of seconds, so the program is waited \
           for 90 minutes as ever",
        ],
    );
    let (_, said) = machine.cargo(&["test"], &[("NIX_OFFLOAD_HANDED_LONGEST", "45")]);
    assert!(
        !said.contains("NIX_OFFLOAD_HANDED_LONGEST"),
        "a time that reads as seconds was said as one that doesn't: {said}"
    );
}

// The 69 above is the stand-in's own. A program the stop ends says
// nothing of its run, and that was a silent 1, read as cargo's.
#[test]
fn a_program_the_stop_ends_is_said_as_a_run_that_may_still_be_going() {
    let machine = Machine::handing();
    machine.pushed();
    fs::write(
        machine.at("hand-over"),
        "#!/bin/sh\necho $$ > \"$(dirname \"$0\")/program-is\"\nexec sleep 300\n",
    )
    .expect("a program a stop ends");
    let (ran, said) = stopped_once_its_program_runs(&machine);
    assert_eq!(ran.status.code(), Some(69), "{said}");
    says(
        &said,
        &[
            "cargo test was handed over by",
            "which signal 15 ended before the run's end came home",
            "the run it started may still be going where it went",
        ],
    );
    assert_eq!(machine.cargo_ran(), None, "cargo ran here");
}
