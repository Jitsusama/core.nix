//! The files a build is handed are held against a collection for the
//! build's length.
//!
//! The stand-in nix keeps each hold it is asked for as a line of
//! `held`: how many builds it had been asked for by then, nothing where
//! none, and the words it was given. It makes no link and spares no
//! file, so the cases of `obtaining.rs` lose theirs as before. Where a
//! case wrote `unheld`, it says those words and fails.

use std::fs;
use std::path::PathBuf;

use super::building::kept_as_files;
use super::obtaining::lost_a;
use super::{BASE, BUILT, StandIn, WORKING, text};

/// What a run that builds, and no VM test, is given.
const BUILDING: [&str; 4] = ["--system", "x86_64-linux", "--build", "--no-vm"];

/// What every word to nix carries, which the stand-in holds each to.
const PURE: &str = " --option pure-eval true --option accept-flake-config false";

/// A hold the stand-in was asked for: how many builds were asked for
/// before it, the link it was to make, and the files it was to hold.
struct Hold {
    builds_before: String,
    link: PathBuf,
    files: Vec<String>,
}

/// The holds `stand_in` was asked for, in the order asked.
fn holds(stand_in: &StandIn) -> Vec<Hold> {
    let held = fs::read_to_string(stand_in.path("held")).unwrap_or_default();
    held.lines()
        .map(|line| {
            let line = line.replace(PURE, "");
            let (builds_before, asked) = line
                .split_once(" --out-link ")
                .unwrap_or_else(|| panic!("a hold not asked for by a link: {line}"));
            let mut words = asked.split(' ').map(str::to_owned);
            Hold {
                builds_before: builds_before.to_owned(),
                link: PathBuf::from(words.next().expect("a link")),
                files: words.collect(),
            }
        })
        .collect()
}

// A derivation only evaluated has no root, and Nix collects by itself
// as a build starts where the disk is short: on 13 December a build's
// own start took files it was handed, twice in one run, which failed
// with no build failed. Each file is held before the build is asked
// for, and let go once it has ended.
#[test]
fn a_build_holds_each_file_it_is_handed_before_it_starts_and_lets_go_after() {
    let stand_in = kept_as_files("rooting-held", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let holds = holds(&stand_in);
    assert_eq!(holds.len(), 1, "one build wasn't held once: {said}");
    let files = [new.display().to_string(), changed.display().to_string()];
    assert_eq!(
        holds[0].files, files,
        "the hold wasn't of each file the build was handed, as a path and no build of it"
    );
    assert_eq!(
        holds[0].builds_before, "",
        "the files weren't held before the build that reads them was asked for"
    );
    assert_eq!(
        stand_in.built(),
        format!("{BUILT} {}^* {}^*\n", files[0], files[1]),
        "the build wasn't asked for as before"
    );
    let folder = holds[0].link.parent().expect("a folder of the links");
    assert!(
        holds[0].link.ends_with("held") && !folder.exists(),
        "the links' folder {} was left once the build had ended",
        folder.display()
    );
}

// A hold is a spare: where Nix can't make one the build is what it was
// before there were holds, and the run says which it had none for.
#[test]
fn a_hold_nix_cant_make_is_said_and_the_build_goes_on_without() {
    let stand_in = kept_as_files("rooting-unheld", &[]);
    fs::write(stand_in.path("unheld"), "error: no link here\n").expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let line = "changed-checks: the 2 derivations this build is handed by their files couldn't \
                be held against a collection, so it is built without: error: no link here\n";
    assert_eq!(
        said.matches(line).count(),
        1,
        "that the build had no hold, and why, wasn't said once: {said}"
    );
    assert_eq!(
        stand_in.built().lines().count(),
        1,
        "the build wasn't asked for once all the same: {said}"
    );
    let holds = holds(&stand_in);
    let folder = holds[0].link.parent().expect("a folder of the links");
    assert!(
        !folder.exists(),
        "the folder of a hold that wasn't made was left: {}",
        folder.display()
    );
}

#[test]
fn a_build_handed_no_file_asks_for_no_hold() {
    let stand_in = StandIn::new("rooting-no-file");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        stand_in.built().contains("#checks.x86_64-linux.") && holds(&stand_in).is_empty(),
        "a build of flake words alone asked for a hold: {said}"
    );
}

// The build once more is handed the rest again by their files, and it
// was those it lost on 13 December: it holds what it is handed too.
#[test]
fn a_build_once_more_holds_the_files_it_is_handed_again() {
    let stand_in = lost_a("rooting-once-more");
    let new = stand_in.path("n.drv");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    let holds = holds(&stand_in);
    assert_eq!(holds.len(), 2, "each of the two builds wasn't held: {said}");
    assert_eq!(
        (holds[1].builds_before.as_str(), &holds[1].files),
        ("1", &vec![new.display().to_string()]),
        "the build once more didn't hold the one file it was handed, before it started"
    );
    assert_ne!(
        holds[0].link, holds[1].link,
        "two builds of one run were held by one link"
    );
}
