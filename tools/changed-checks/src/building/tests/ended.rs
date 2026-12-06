//! How the build a run ends on ended, for what may excuse it.

use super::super::compared::{self, Outcome};
use super::super::once_more;
use super::*;

/// The line nix 2.35.6 says of a file it couldn't obtain a derivation
/// of.
fn unobtained(file: &str) -> String {
    format!("error: failed to obtain derivation of '{file}'")
}

// A flake's word reads the tree as it stands only where no commit
// pins it, and a file handed over can't move: those are the checks a
// failed build can be held to nothing for, and no other.
#[test]
fn only_a_flakes_word_no_commit_pins_reads_the_tree_as_it_stands() {
    let targets = ["a", "new", "c"];
    let words = [
        "/nix/store/a.drv^*".to_owned(),
        "/flake#checks.x86_64-linux.new".to_owned(),
        "/flake#checks.x86_64-linux.c".to_owned(),
    ];
    assert_eq!(
        compared::as_it_stands(None, &targets, &words),
        ["new", "c"],
        "the checks built by a flake's word in a tree no commit pins weren't those read \
         as it stands"
    );
    let pinned = [
        "/nix/store/a.drv^*".to_owned(),
        "/flake?rev=fedcba#checks.x86_64-linux.new".to_owned(),
        "/flake?rev=fedcba#checks.x86_64-linux.c".to_owned(),
    ];
    assert_eq!(
        (
            compared::as_it_stands(Some("fedcba"), &targets, &pinned),
            compared::as_it_stands(None, &targets[..1], &words[..1]),
        ),
        (Vec::new(), Vec::new()),
        "a word a commit pins, or a file handed over, was taken to read the tree as it stands"
    );
}

// A build that failed is known to be of what the run compared only
// where it read nothing from the tree as it stands; one that passed
// is held to what was compared only where it read something so.
#[test]
fn a_build_that_read_the_tree_as_it_stands_is_known_only_where_it_passed_and_was_met() {
    assert_eq!(
        (compared::failed(&[]), compared::failed(&["new"])),
        (Outcome::Failed, Outcome::Unknown),
        "a failed build wasn't known by whether it read the tree as it stands"
    );
    let new = || vec![("new", NEW_EVALUATED)];
    assert_eq!(
        (
            compared::passed(&[], new(), b""),
            compared::passed(&["new"], new(), NEW_BUILT.as_bytes()),
            compared::passed(&["new"], new(), NEW_MOVED.as_bytes()),
            compared::passed(&["new"], new(), b""),
        ),
        (
            Outcome::Passed,
            Outcome::Passed,
            Outcome::Unknown,
            Outcome::Unknown
        ),
        "a build that passed wasn't held to what was compared just where it read the tree \
         as it stands"
    );
}

// A build once more is the build the run ends on where the first
// lost a file and nothing else failed. Failed, it is known only at
// the tree's commit; passed, only where it built what was compared.
#[test]
fn a_run_that_ends_on_its_build_once_more_is_known_by_that_build() {
    let (file, targets) = ("/nix/store/a.drv", ["a"]);
    let words = [format!("{file}^*")];
    let lost = |commit| once_more::Failed {
        flake: "/flake",
        system: "x86_64-linux",
        commit,
        targets: &targets,
        words: &words,
        compared: vec![("a", file)],
        read: &[],
    };
    let ended = |commit, rebuilt, said: &str| {
        let again = lost(commit).again(&[unobtained(file)]);
        again.map(|again| again.ended(rebuilt, &[], said.as_bytes()))
    };
    let built = format!(r#"[{{"drvPath":"{file}"}}]"#);
    assert_eq!(
        (
            ended(None, false, ""),
            ended(Some("fedcba"), false, ""),
            ended(None, true, &built),
            ended(None, true, "[]"),
        ),
        (
            Some(Outcome::Unknown),
            Some(Outcome::Failed),
            Some(Outcome::Passed),
            Some(Outcome::Unknown)
        ),
        "a run wasn't known by the build once more it ended on"
    );
}

// Where something else failed in the first build, the run stays
// failed whatever the build once more does, and the failure it ends
// on is the first build's too: known only where that read nothing
// from the tree as it stands. A build once more that only lost its
// files again built nothing that failed.
#[test]
fn a_failure_that_stands_beside_a_build_once_more_is_known_by_what_the_first_read() {
    let (file, targets) = ("/nix/store/a.drv", ["a", "new"]);
    let words = [
        format!("{file}^*"),
        "/flake#checks.x86_64-linux.new".to_owned(),
    ];
    let beside = [
        unobtained(file),
        "error: Cannot build '/nix/store/new.drv'.".to_owned(),
    ];
    let ended = |commit, read: &[&str], errors: &[String]| {
        let lost = once_more::Failed {
            flake: "/flake",
            system: "x86_64-linux",
            commit,
            targets: &targets,
            words: &words,
            compared: vec![("a", file), ("new", NEW_EVALUATED)],
            read,
        };
        let built = format!(r#"[{{"drvPath":"{file}"}}]"#);
        let again = lost.again(errors);
        again.map(|again| again.ended(true, &[], built.as_bytes()))
    };
    assert_eq!(
        (
            ended(None, &["new"], &beside),
            ended(Some("fedcba"), &[], &beside),
        ),
        (Some(Outcome::Unknown), Some(Outcome::Failed)),
        "a failure beside a build once more that passed wasn't known by what the first read"
    );
}

// A build once more that failed only for a file it lost again built
// nothing that failed, so nothing it read from the tree as it stands
// is what failed, and the run isn't said to end on a build it can't
// hold, whatever the build before it read, which was built again
// and passed. This test's own program stands for a file that is
// there.
#[test]
fn a_build_once_more_that_only_lost_a_file_again_failed_in_nothing_it_read() {
    let there = std::env::current_exe().expect("this test's own program is a file");
    let (file, there) = ("/nix/store/a.drv", there.display().to_string());
    let targets = ["a", "b", "new"];
    let words = [
        format!("{file}^*"),
        format!("{there}^*"),
        "/flake#checks.x86_64-linux.new".to_owned(),
    ];
    let lost = once_more::Failed {
        flake: "/flake",
        system: "x86_64-linux",
        commit: None,
        targets: &targets,
        words: &words,
        compared: vec![("a", file), ("b", &there), ("new", NEW_EVALUATED)],
        read: &["new"],
    };
    let ended = |errors: &[String]| {
        let again = lost.again(&[unobtained(file)]);
        again.map(|again| (again.words.len(), again.ended(false, errors, b"")))
    };
    assert_eq!(
        (
            ended(&[unobtained(&there)]),
            ended(&["error: Cannot build '/nix/store/a.drv'.".to_owned()]),
        ),
        (Some((3, Outcome::Failed)), Some((3, Outcome::Unknown))),
        "a build once more wasn't known by whether anything it built failed"
    );
}
