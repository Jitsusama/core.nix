//! What a run says to whoever started it, past what it prints: the one
//! letter that it has evaluated, on the pipe it is told.

use std::fs;
use std::io::{ErrorKind, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

use super::beside::{came_to_pass, ended};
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

/// `pipe` held open both ways, as nix-offload holds it, so a run's
/// letter waits on no reader; and read without waiting, so no case
/// stands on a letter a run never wrote (council 000010 of #12897, F2,
/// F9, F13 and F17).
fn held(pipe: &Path) -> fs::File {
    fs::File::options()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(pipe)
        .expect("opened")
}

/// The letter waiting on `held`, or none.
fn said(mut held: &fs::File) -> Option<u8> {
    let mut letter = [0_u8; 1];
    match held.read(&mut letter) {
        Ok(1) => Some(letter[0]),
        Ok(_) => None,
        Err(error) if error.kind() == ErrorKind::WouldBlock => None,
        Err(error) => panic!("the pipe a run was told couldn't be read: {error}"),
    }
}

/// The letter that comes on `held` within the ten seconds a stand-in
/// waits for its own, or none.
fn said_in_time(held: &fs::File) -> Option<u8> {
    (0..200).find_map(|_| {
        // Looks again each 50 ms.
        std::thread::sleep(Duration::from_millis(50));
        said(held)
    })
}

/// What a run of `stand_in` told so came to, killed where it doesn't end.
fn ran(stand_in: &StandIn, asked: &[&str], told: &[(&str, &str)]) -> Output {
    ended(stand_in.started(asked, told)).expect("a run that ends, where this one was killed")
}

/// `stand_in` with its base's one chunk held until `let-go` is written,
/// which alone names `gone`, and what the far side's run is told on a
/// machine that builds for itself, `pipe` with it: the run nix-offload
/// holds a turn for, its base evaluated beside its tree.
fn with_its_base_held(stand_in: &StandIn, pipe: &Path) -> Vec<(&'static str, String)> {
    fs::write(stand_in.path("holds"), "\"gone\"").expect("written");
    let meminfo = stand_in.path("meminfo");
    fs::write(&meminfo, "MemAvailable: 67108864 kB\n").expect("written");
    let text = |path: &Path| path.to_str().expect("a path that is text").to_owned();
    vec![
        (TOLD, text(pipe)),
        ("CHANGED_CHECKS_HERE", "1".to_owned()),
        ("CHANGED_CHECKS_CORES", "16".to_owned()),
        ("CHANGED_CHECKS_MEMINFO", text(&meminfo)),
    ]
}

/// Whether a chunk of each side's has begun in `stand_in`.
fn both_began(stand_in: &StandIn) -> bool {
    let chunks = fs::read_to_string(stand_in.path("chunks")).unwrap_or_default();
    chunks.contains("base") && chunks.contains("working")
}

#[test]
fn a_run_says_it_has_evaluated_once_its_base_has_and_while_its_build_goes_on() {
    // Council 000007 of #12763, F8: nix-offload's cases run a stand-in
    // shell that writes the letter itself, so a changed-checks that
    // never said it, or knew the variable by another name, passed all.
    // And the letter is for when it comes (000008, F31; 000010 of
    // #12897, F1, F6, F7, F12 and F16). A turn bounds evaluating, the
    // base's beside the tree's on the far side's run, and is given back
    // for the build: said under a base still evaluating, the next gate
    // evaluates beside this one; said once the build has ended, the
    // turn was held through it. So the base's chunk and the build are
    // each held here, and the letter is looked for under each.
    let (stand_in, pipe) = with_a_pipe("says-evaluated");
    let told = with_its_base_held(&stand_in, &pipe);
    let told: Vec<(&str, &str)> = told.iter().map(|(name, to)| (*name, &**to)).collect();
    fs::write(stand_in.path("build-holds"), "").expect("written");
    let held = held(&pipe);
    let asked = ["--build", "--no-vm", "--system", "x86_64-linux"];
    let mut started = stand_in.started(&asked, &told);
    let beside = came_to_pass(|| both_began(&stand_in));
    // What a run that says it at its tree's end takes to say it.
    std::thread::sleep(Duration::from_millis(300));
    let under_the_base = said(&held);
    fs::write(stand_in.path("let-go"), "").expect("written");
    let under_the_build = said_in_time(&held);
    let built = came_to_pass(|| !stand_in.built().is_empty());
    let going = started
        .try_wait()
        .expect("the run says whether it ended")
        .is_none();
    fs::write(stand_in.path("let-build-go"), "").expect("written");
    let ran = ended(started).expect("a run that ends, where this one was killed");

    assert!(beside, "the base wasn't evaluated beside the tree");
    assert_eq!(
        under_the_base, None,
        "the run said it had evaluated while its base was evaluating"
    );
    assert_eq!(
        under_the_build,
        Some(b'e'),
        "what the run said on the pipe it was told while its build was held"
    );
    assert!(
        built && going,
        "the run's build wasn't under way once it had said so: begun {built}, going {going}"
    );
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(said(&held), None, "the run said it more than once");
}

#[test]
fn a_run_whose_tree_fails_says_it_has_evaluated_only_once_its_base_has() {
    // Council 000010 of #12897, F12: a tree that fails early waits for
    // no base, and a tree is what a stranger writes. The one wait left
    // between such a run and its letter is the run's own for its base,
    // which goes on evaluating; without it the turn is given back under
    // a whole evaluation, for as many gates as fail so.
    let (stand_in, pipe) = with_a_pipe("says-evaluated-failing");
    let told = with_its_base_held(&stand_in, &pipe);
    let told: Vec<(&str, &str)> = told.iter().map(|(name, to)| (*name, &**to)).collect();
    fs::write(stand_in.path("tree-chunk-fails"), "").expect("written");
    let held = held(&pipe);
    let started = stand_in.started(&["--system", "x86_64-linux"], &told);
    let beside = came_to_pass(|| both_began(&stand_in));
    // What a run that says it at its tree's end takes to say it.
    std::thread::sleep(Duration::from_millis(300));
    let under_the_base = said(&held);
    fs::write(stand_in.path("let-go"), "").expect("written");
    let after_the_base = said_in_time(&held);
    let ran = ended(started).expect("a run that ends, where this one was killed");

    assert!(beside, "the base wasn't evaluated beside the tree");
    assert_eq!(
        under_the_base, None,
        "the run said it had evaluated while its base was evaluating"
    );
    assert_eq!(
        after_the_base,
        Some(b'e'),
        "what the run said once its base had been evaluated"
    );
    let why = text(&ran.stderr);
    assert!(
        !ran.status.success() && why.contains("the tree's chunk was killed"),
        "a run whose tree failed to evaluate ended otherwise: {why}"
    );
}

#[test]
fn a_run_told_a_pipe_it_cant_say_it_on_says_why_and_ends_as_it_would() {
    // Council 000008 of #12763, F27 and F34: the words a run says where
    // it couldn't write its letter, and that it goes on to its own end,
    // were held by no case; only the numbers under them were. And
    // 000010 of #12897, F3: the system's own words follow the plain
    // ones, since each number has a rarer cause the plain ones get wrong.
    let (stand_in, pipe) = with_a_pipe("says-why-not");
    let run = |told: &Path| {
        let told = [(TOLD, told.to_str().expect("a path that is text"))];
        let ran = ran(&stand_in, &["--system", "x86_64-linux"], &told);
        assert!(ran.status.success(), "{}", text(&ran.stderr));
        text(&ran.stderr)
    };
    let the_systems = |number: i32| std::io::Error::from_raw_os_error(number).to_string();

    // A pipe its starter left: nobody holds it open.
    let why = run(&pipe);
    assert!(
        why.contains("changed-checks: couldn't say it had evaluated on ")
            && why.contains("so a turn held for this run stays held until it ends: ")
            && why.contains(&format!("nobody reads it: {}", the_systems(libc::ENXIO))),
        "a pipe nobody reads: {why}"
    );

    // A link to a pipe that is held: not followed, and nothing written
    // through it.
    let held = held(&pipe);
    let link = stand_in.path("a-link");
    std::os::unix::fs::symlink(&pipe, &link).expect("linked");
    let why = run(&link);
    assert!(
        why.contains(&format!("it is a link: {}", the_systems(libc::ELOOP))),
        "a link to a pipe: {why}"
    );
    assert_eq!(said(&held), None, "the run wrote through a link");

    // A name of nothing is no pipe's, and nothing is said of a turn.
    let why = run(Path::new(""));
    assert!(
        !why.contains("couldn't say it had evaluated"),
        "a name of nothing: {why}"
    );
}
