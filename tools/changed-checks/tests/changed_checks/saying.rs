//! What a run says to whoever started it, past what it prints: the one
//! letter that it has evaluated, on the pipe it is told.

use std::fs;
use std::io::{Read, Write};
use std::process::Command;

use super::{BASE, StandIn, WORKING, text};

#[test]
fn a_run_that_compares_says_once_that_it_has_evaluated_on_the_pipe_it_is_told() {
    // Council 000007 of #12763, F8: nix-offload's cases run a stand-in
    // shell that writes the letter itself, so a changed-checks that
    // never said it, or knew the variable by another name, passed all.
    let stand_in = StandIn::new("says-evaluated");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    // Held open both ways, as nix-offload holds it: the run's letter
    // waits on no reader, and this case's own waits on none either.
    let pipe = stand_in.path("said-on");
    let made = Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "no pipe to be told of");
    let mut held = fs::File::options()
        .read(true)
        .write(true)
        .open(&pipe)
        .expect("opened");
    let told = [(
        "CHANGED_CHECKS_EVALUATED",
        pipe.to_str().expect("a path that is text"),
    )];

    let ran = stand_in.run_told(&["--system", "x86_64-linux"], &told);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    // Two letters of this case's own behind whatever the run wrote, so
    // a run that wrote nothing is read as that and not waited on.
    held.write_all(b"..").expect("written");
    let mut said = [0_u8; 2];
    held.read_exact(&mut said).expect("read");
    assert_eq!(&said, b"e.", "what the run said on the pipe it was told");
}
