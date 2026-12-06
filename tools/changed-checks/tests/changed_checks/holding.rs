//! A build that passed is held to the derivations the run compared:
//! any build that carries a flake's word no commit pins, and not a
//! build once more alone.

use std::fs;

use super::building::kept_as_files;
use super::{BASE, GATING, NAMED, StandIn, WORKING, text};

/// What a held build that passed is taken as, said after why.
const TAKEN: &str = "that build is taken as failed though it passed";

/// What is said of `new` where the build its failure is read from
/// can't be held to what the run compared: no test of its log is
/// named, as none is known to be the compared check's.
const UNHELD_BLOCKS: &str = "changed-checks: new failed in a build this run can't hold to what \
                             it compared, which main's quarantine doesn't excuse, so it blocks\n";

/// An entry of main's quarantine that excuses `new` in `test_q` alone.
const IN_TEST_Q: &str =
    r#"[{"test": "new", "reason": "r", "owner_pr": 7, "subtests": ["test_q"]}]"#;

/// A log's line naming `test_q` as failed.
const TEST_Q_FAILED: &str = "vm-test-run-new> FAILED new/new-vm-test.py::test_q - e\n";

/// The line a run says of the checks, `named`, that a build from the
/// tree as it stands built as other derivations than the run compared.
fn moved_as_it_stands(named: &str) -> String {
    format!(
        "changed-checks: built from the tree as it stands, they came to other derivations than \
         this run compared, so the tree has moved since, and {TAKEN}: {named}\n"
    )
}

/// The stand-in's flake as it stands, as a word names a check of it.
fn flake(stand_in: &StandIn) -> String {
    let repo = stand_in.path("repo");
    format!("git+file://{}#checks.x86_64-linux", repo.display())
}

/// A stand-in whose new check `new` the store says it doesn't hold,
/// so the first build that builds it builds it from the flake, main
/// quarantining each of `alone`.
fn new_from_the_flake(test: &str, alone: &[&str]) -> StandIn {
    let stand_in = kept_as_files(test, alone);
    let new = stand_in.path("n.drv");
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    stand_in
}

// A check whose file the store lacks is handed to the first build as
// a flake's word, which reads the tree as it stands by then. Only a
// build once more was asked what it built, so a file saved under the
// run before the first build was built and passed under the name the
// comparison chose, with no build once more ever made. The first
// build is asked too, wherever it carries such a word, and held the
// same way: the run fails, says of which checks, and builds nothing
// once more, as nothing was lost.
#[test]
fn a_first_build_of_a_tree_that_moved_since_it_was_compared_fails_the_run() {
    let stand_in = new_from_the_flake("holding-moved-first", &[]);
    fs::write(stand_in.path("moved"), "new\n").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run passed by a first build of a derivation it never compared: {said}"
    );
    assert_eq!(
        said.matches(&moved_as_it_stands("new")).count(),
        1,
        "that new was built as another derivation than was compared wasn't said once: {said}"
    );
    assert_eq!(
        stand_in.built(),
        format!(
            "{NAMED} {}.new {}^*\n",
            flake(&stand_in),
            stand_in.path("a2.drv").display()
        ),
        "the first build wasn't asked what it built, or something was built once more: {said}"
    );
    assert_eq!(stand_in.runs()[0]["built"]["passed"], false);
    // Both derivations are said, so a reader tells a tree that moved
    // from a Nix that spells a derivation another way. The stand-in's
    // are of no one name, so they are said as no pair.
    let both = format!(
        "changed-checks: new was compared as {}, and Nix named none of its name, {} among \
         those compared for no check\n",
        stand_in.path("n.drv").display(),
        stand_in.path("moved-new.drv").display()
    );
    assert!(
        said.contains(&both),
        "the derivation compared for new and the one Nix named weren't said: {said}"
    );
}

// A derivation not written as a path in the store's folder is built
// from the flake by every build, so a run whose every derivation is
// written so, as where the store is told some other way than this
// reads, builds nothing by a file. Nix names a derivation as its
// evaluation wrote it, wherever the store is, so such a check is held
// to its derivation letter for letter, as any other is.
#[test]
fn a_check_whose_derivation_is_written_elsewhere_is_held_to_it_as_it_is_written() {
    let stand_in = StandIn::new("holding-moved-elsewhere");
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    fs::write(stand_in.path("moved"), "a\n").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success() && said.contains(&moved_as_it_stands("a")),
        "a run passed by another derivation of a than it compared, a's being written \
         elsewhere, or didn't say so: {said}"
    );
}

// Each check main quarantines is built alone once the first build has
// ended, minutes to an hour after the run compared the tree, and is
// held as any build is. A build taken as failed is a failure like any
// other of that check: an entry that holds the whole test excuses it,
// which the line after says, and one that names subtests doesn't, as
// no test its log names failed.
#[test]
fn a_build_alone_of_a_tree_that_moved_is_a_failure_its_quarantine_entry_judges() {
    let whole = new_from_the_flake("holding-moved-alone-whole", &["new"]);
    fs::write(whole.path("moved"), "new\n").expect("written");

    let ran = whole.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        ran.status.success()
            && said.contains(&moved_as_it_stands("new"))
            && said.contains("changed-checks: new failed, but main quarantines it"),
        "a moved check main quarantines whole blocked, or wasn't said to have moved and to \
         block nothing: {said}"
    );

    let subtests = new_from_the_flake("holding-moved-alone-subtests", &[]);
    fs::write(subtests.path("quarantine.json"), IN_TEST_Q).expect("written");
    fs::write(subtests.path("moved"), "new\n").expect("written");

    let ran = subtests.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success()
            && said.contains(&moved_as_it_stands("new"))
            && said.contains(UNHELD_BLOCKS),
        "a moved check whose entry names subtests was excused, or wasn't said to have moved \
         and to block: {said}"
    );

    // The log of a build that isn't met is of a derivation the run
    // never compared, so a subtest it names as failed is no failure
    // of the check compared, and the entry that lists it excuses
    // nothing: the moved build's log named only `test_q`, the entry
    // excused it, and the run passed with the compared derivation
    // never built.
    let names_a_listed_subtest = |moved: &StandIn| {
        fs::write(moved.path("quarantine.json"), IN_TEST_Q).expect("written");
        fs::write(moved.path("moved"), "new\n").expect("written");
        fs::write(moved.path("passing.said"), TEST_Q_FAILED).expect("written");
    };
    let listed = new_from_the_flake("holding-moved-alone-listed", &[]);
    names_a_listed_subtest(&listed);

    let ran = listed.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success()
            && said.contains(&moved_as_it_stands("new"))
            && said.contains(UNHELD_BLOCKS),
        "a moved check was excused by a subtest the moved build's own log named: {said}"
    );

    // A build once more that isn't met is no other: Nix couldn't
    // obtain the check's file, and the tree it was then built from
    // had moved.
    let again = kept_as_files("holding-moved-once-more-listed", &[]);
    names_a_listed_subtest(&again);
    let lost = format!("{}\n", again.path("n.drv").display());
    fs::write(again.path("unobtained"), lost).expect("written");

    let ran = again.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success()
            && said.contains("changed-checks: built once more, they came to other derivations")
            && said.contains(UNHELD_BLOCKS),
        "a check that moved before it was built once more was excused by a subtest that \
         build's own log named: {said}"
    );
}

// Two checks may be compared as one derivation. Where the tree moves
// one of them, the other still comes to the derivation compared for
// both, so each check's derivation is among those Nix named, and the
// moved one passed. Nix's entries can be matched to no word, so what
// tells is the derivation it named that was compared for no check:
// the run fails and names it.
#[test]
fn a_derivation_built_that_was_compared_for_no_check_fails_the_run() {
    let stand_in = kept_as_files("holding-stranger", &[]);
    let shared = stand_in.path("a2.drv");
    stand_in.checks(
        "working",
        &format!(
            r#"{{"a": "{0}", "b": "b.drv", "new": "{0}", "vm-x": "v2.drv"}}"#,
            shared.display()
        ),
    );
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", shared.display()),
    )
    .expect("written");
    fs::write(stand_in.path("moved"), "a\n").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run passed by a derivation it compared for no check: {said}"
    );
    let strange = format!(
        "changed-checks: built once more, the checks came to derivations this run compared for \
         none of them, so the tree has moved since, and {TAKEN}: {}\n",
        stand_in.path("moved-a.drv").display()
    );
    assert_eq!(
        said.matches(&strange).count(),
        1,
        "the derivation compared for no check wasn't named once: {said}"
    );
}

// A Nix that says nothing of what a first build built has told
// nothing of it either, and the run fails as it does for a build once
// more, saying of which checks.
#[test]
fn a_first_build_nix_didnt_name_the_derivations_of_fails_the_run() {
    let stand_in = new_from_the_flake("holding-unsaid-first", &[]);
    fs::write(stand_in.path("json-said"), "").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run passed by a first build Nix named no derivation of: {said}"
    );
    assert!(
        said.contains(&format!(
            "changed-checks: built from the tree as it stands, Nix didn't say as which \
             derivations, so whether they are the ones this run compared isn't known, and \
             {TAKEN}: new, a\n"
        )),
        "that Nix named no derivation the first build built wasn't said: {said}"
    );
}

// Nix names nothing of a build that failed, so one that read the tree
// as it stands is held to nothing, and what failed may be a file
// saved since the run compared the tree. Its reader was told only
// that the check failed, and went looking in the change compared. It
// is said of the checks built so, and of none built at a commit.
#[test]
fn a_failed_build_of_the_tree_as_it_stands_says_what_it_read() {
    let read = "changed-checks: built from the tree as it stands in a build that failed, \
                which Nix names nothing of, so a file saved since this run compared the tree \
                may be what failed and running again tells: new\n";
    let stand_in = new_from_the_flake("holding-failed-first", &[]);
    fs::write(stand_in.path("failing"), "new\n").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success() && said.matches(read).count() == 1 && !said.contains(TAKEN),
        "a failed build of the tree as it stands didn't say once what it read, or was said \
         to have passed: {said}"
    );

    let pinned = new_from_the_flake("holding-failed-pinned", &[]);
    fs::write(pinned.path("failing"), "new\n").expect("written");
    fs::write(pinned.path("clean"), "").expect("written");

    let ran = pinned.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success() && !said.contains("as it stands"),
        "a failed build at the tree's commit was said to have read the tree: {said}"
    );
    assert!(
        pinned
            .built()
            .contains("?rev=fedcba9876543210fedc#checks.x86_64-linux.new")
            && said.contains("error: Cannot build '/nix/store/new.drv'."),
        "the build that failed wasn't one of new from the flake at the tree's commit: {said}"
    );
}

// A build that failed reading a tree no commit pins may have built
// another derivation than the run compared, and Nix names nothing of
// a build that failed: its log is of a derivation the run can't know
// it compared. Had that build passed it was taken as failed; failed
// in a subtest main lists, it was excused, and the run passed with
// the compared derivation never built. No test such a log names is
// excused, so the check blocks, and the line says why none is named.
// At the tree's commit the build is of what was compared, and a
// listed subtest is excused as it was.
#[test]
fn a_failed_build_of_the_tree_as_it_stands_is_excused_in_no_subtest_its_log_names() {
    let failed_in_test_q = |test: &str, clean: bool| {
        let stand_in = new_from_the_flake(test, &[]);
        fs::write(stand_in.path("quarantine.json"), IN_TEST_Q).expect("written");
        fs::write(stand_in.path("failing"), "new\n").expect("written");
        fs::write(stand_in.path("failing.said"), TEST_Q_FAILED).expect("written");
        if clean {
            fs::write(stand_in.path("clean"), "").expect("written");
        }
        let ran = stand_in.run(&GATING);
        (ran.status.success(), text(&ran.stderr))
    };

    let (passed, said) = failed_in_test_q("holding-failed-listed", false);
    assert!(
        !passed && said.contains("running again tells: new\n") && said.contains(UNHELD_BLOCKS),
        "a failed build of the tree as it stands was excused by a subtest its log named, or \
         wasn't said to block for what it read: {said}"
    );

    let (passed, said) = failed_in_test_q("holding-failed-listed-pinned", true);
    assert!(
        passed && said.contains("new failed, but main quarantines test_q"),
        "a failed build at the tree's commit wasn't excused in a subtest main lists: {said}"
    );
}
