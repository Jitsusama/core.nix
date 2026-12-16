//! What a run says to whoever started it, past what it prints: the one
//! letter that it has evaluated, on the pipe it is told.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{BASE, StandIn, WORKING, text};

/// The variable a run is told its pipe by.
const TOLD: &str = "CHANGED_CHECKS_EVALUATED";

/// A stand-in with a change to compare, and a pipe in its folder.
fn with_a_pipe(test: &str) -> (StandIn, PathBuf) {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    let pipe = stand_in.path("said-on");
    let made = Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "no pipe to be told of");
    (stand_in, pipe)
}

/// `pipe` held open both ways, as nix-offload holds it: a run's letter
/// waits on no reader, and a case's own waits on none either.
fn held(pipe: &Path) -> fs::File {
    fs::File::options()
        .read(true)
        .write(true)
        .open(pipe)
        .expect("opened")
}

/// The next letter on `held`, behind one of this case's own, so a pipe
/// a run wrote nothing on is read as that and not waited on.
fn next(mut held: &fs::File) -> u8 {
    held.write_all(b".").expect("written");
    let mut letter = [0_u8; 1];
    held.read_exact(&mut letter).expect("read");
    letter[0]
}

#[test]
fn a_run_that_compares_says_once_that_it_has_evaluated_once_it_has() {
    // Council 000007 of #12763, F8: nix-offload's cases run a stand-in
    // shell that writes the letter itself, so a changed-checks that
    // never said it, or knew the variable by another name, passed all.
    // And 000008, F31: the letter is for when it comes. Said before the
    // run evaluated, the turn that bounds evaluating is given back at
    // the start; so what the stand-in nix had evaluated is read the
    // moment the letter is, and must be all the run ever evaluated.
    let (stand_in, pipe) = with_a_pipe("says-evaluated");
    let held = held(&pipe);
    let evaluated = stand_in.path("evaluated");
    let ran = std::thread::scope(|scope| {
        let reads = scope.spawn(|| {
            let mut letter = [0_u8; 1];
            (&held).read_exact(&mut letter).expect("read");
            (
                letter[0],
                fs::read_to_string(&evaluated).unwrap_or_default(),
            )
        });
        let told = [(TOLD, pipe.to_str().expect("a path that is text"))];
        let ran = stand_in.run_told(&["--system", "x86_64-linux"], &told);
        // Wakes the reader where the run said nothing.
        (&held).write_all(b".").expect("written");
        (ran, reads.join().expect("the reader ended"))
    });
    let (ran, (letter, evaluated_then)) = ran;

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(letter, b'e', "what the run said on the pipe it was told");
    assert_eq!(next(&held), b'.', "the run said it more than once");
    let evaluated_in_all = fs::read_to_string(&evaluated).unwrap_or_default();
    assert!(!evaluated_in_all.is_empty(), "the run evaluated nothing");
    assert_eq!(
        evaluated_then, evaluated_in_all,
        "the run said it had evaluated before it had"
    );
}

#[test]
fn a_run_told_a_pipe_it_cant_say_it_on_says_why_and_ends_as_it_would() {
    // Council 000008 of #12763, F27 and F34: the words a run says where
    // it couldn't write its letter, and that it goes on to its own end,
    // were held by no case; only the numbers under them were.
    let (stand_in, pipe) = with_a_pipe("says-why-not");
    let run = |told: &Path| {
        let told = [(TOLD, told.to_str().expect("a path that is text"))];
        let ran = stand_in.run_told(&["--system", "x86_64-linux"], &told);
        assert!(ran.status.success(), "{}", text(&ran.stderr));
        text(&ran.stderr)
    };

    // A pipe its starter left: nobody holds it open.
    let said = run(&pipe);
    assert!(
        said.contains("changed-checks: couldn't say it had evaluated on ")
            && said.contains("so a turn held for this run stays held until it ends: ")
            && said.contains("nobody reads it"),
        "a pipe nobody reads: {said}"
    );

    // A link to a pipe that is held: not followed, and nothing written
    // through it.
    let held = held(&pipe);
    let link = stand_in.path("a-link");
    std::os::unix::fs::symlink(&pipe, &link).expect("linked");
    let said = run(&link);
    assert!(said.contains("it is a link"), "a link to a pipe: {said}");
    assert_eq!(next(&held), b'.', "the run wrote through a link");

    // A name of nothing is no pipe's, and nothing is said of a turn.
    let said = run(Path::new(""));
    assert!(
        !said.contains("couldn't say it had evaluated"),
        "a name of nothing: {said}"
    );
}
