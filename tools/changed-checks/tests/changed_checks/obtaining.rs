//! A derivation Nix was handed by its file and couldn't obtain: its
//! check is built once more, from the flake.

use std::fs;

use super::building::{kept_as_files, no_file_there};
use super::{BUILT, NAMED, StandIn, text};

/// What a run that builds, and no VM test, is given.
const BUILDING: [&str; 4] = ["--system", "x86_64-linux", "--build", "--no-vm"];

/// The stand-in's flake, as a word names a check of it, at the commit
/// `rev` where one pins it.
fn flake(stand_in: &StandIn, rev: Option<&str>) -> String {
    let repo = stand_in.path("repo");
    let rev = rev.map(|rev| format!("?rev={rev}")).unwrap_or_default();
    format!("git+file://{}{rev}#checks.x86_64-linux", repo.display())
}

/// What a run that builds said, having passed.
fn passed(stand_in: &StandIn) -> String {
    let ran = stand_in.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    said
}

/// The line a build says of the checks it builds once more, `named`,
/// in a tree with changes no commit holds, as a stand-in's is unless a
/// case makes it clean.
fn built_once_more(named: &str) -> String {
    format!(
        "changed-checks: Nix couldn't obtain their derivations from the files it was handed, so \
         they are built once more from the tree as it stands now, which has changes no commit \
         holds: {named}\n"
    )
}

/// The line a run says of the checks, `named`, that a build once more
/// built as other derivations than the run compared.
fn moved_since(named: &str) -> String {
    format!(
        "changed-checks: built once more, they came to other derivations than this run \
         compared, so the tree has moved since, and that build is taken as failed though it \
         passed: {named}\n"
    )
}

/// A stand-in whose changed check `a` Nix can't obtain from its file,
/// so a build once more builds it from the flake.
pub(super) fn lost_a(test: &str) -> StandIn {
    let stand_in = kept_as_files(test, &[]);
    let changed = stand_in.path("a2.drv");
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");
    stand_in
}

// The look for the file is a moment before Nix reads it, and a file
// that is there isn't one the store still holds: a store collecting
// beside the build can take it in between. Nix then says it couldn't
// obtain the derivation and fails with no build failed, as on
// 6 December. Those checks are built once more, from the flake.
#[test]
fn a_derivation_nix_couldnt_obtain_from_its_file_is_built_once_more_from_the_flake() {
    let stand_in = kept_as_files("obtaining-unobtained", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");

    let said = passed(&stand_in);

    let flake = flake(&stand_in, None);
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {new}^* {}^*\n{NAMED} {new}^* {flake}.a\n",
            changed.display(),
            new = new.display()
        ),
        "the check Nix couldn't obtain wasn't built once more from the flake, the other handed \
         over beside it"
    );
    assert_eq!(
        said.matches(&built_once_more("a")).count(),
        1,
        "that a was built once more, from where and why, wasn't said once: {said}"
    );
    assert_eq!(stand_in.runs()[0]["built"]["passed"], true);
}

// The build once more starts a whole build after the tree was
// evaluated, an hour on at the longest, and a flake's word reads the
// tree as it stands then. A tree that was its commit when the run
// compared it is built once more at that commit, so what passes is what
// was compared and not what the tree holds by then.
#[test]
fn a_check_built_once_more_in_a_tree_that_was_its_commit_is_built_at_that_commit() {
    let stand_in = kept_as_files("obtaining-at-its-commit", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");

    let said = passed(&stand_in);

    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {new}^* {}^*\n{NAMED} {new}^* {}.a\n",
            changed.display(),
            flake(&stand_in, Some("fedcba9876543210fedc")),
            new = new.display()
        ),
        "the check built once more wasn't built at the commit the run compared: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: Nix couldn't obtain their derivations from the files it was handed, \
             so they are built once more from the flake at fedcba987654, the commit this run \
             compared: a\n"
        ),
        "that a was built once more at the tree's commit wasn't said: {said}"
    );
}

// What is built once more is only what Nix couldn't obtain: a build
// that failed beside it failed, and isn't built again to pass. The run
// stays failed for a line of Nix's, and which is said, so a reader of
// the log sees why a build once more that passed left the run red:
// Nix's own words of a build that failed, or words this doesn't know.
#[test]
fn a_build_that_failed_beside_one_nix_couldnt_obtain_still_fails_the_run_and_says_for_what() {
    let stand_in = kept_as_files("unobtained-beside", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");
    // new is built from the flake, where the stand-in fails it.
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "a build that failed passed: {said}");
    let flake = flake(&stand_in, None);
    assert_eq!(
        stand_in.built(),
        format!(
            "{NAMED} {flake}.new {}^*\n{NAMED} {flake}.a\n",
            changed.display()
        ),
        "the failed build was built again, or the one Nix couldn't obtain wasn't: {said}"
    );
    assert!(said.contains(&built_once_more("a")), "{said}");
    assert!(
        said.contains(
            "changed-checks: what was built once more passed, and the run stays failed, as Nix \
             also said: error: Cannot build '/nix/store/new.drv'.\n"
        ),
        "why the run stayed failed once a was built wasn't said: {said}"
    );
    assert!(
        !said.contains("taken as failed though it passed"),
        "a first build that failed was held as one that passed: {said}"
    );
    // The first build's failure of new stands, and it read the tree
    // as it stands: said once, of new, and not of a built once more.
    assert_eq!(
        said.matches("running again tells: new\n").count(),
        1,
        "what the failed first build read wasn't said once, of new alone: {said}"
    );
}

// A flake evaluated beside a derivation handed over by its file can
// fail in the words Nix says of one it couldn't obtain. The check it
// names is built once more, and the flake's own again beside it, so
// the run doesn't pass with that one unbuilt.
#[test]
fn a_flake_that_fails_in_nixs_words_of_a_file_handed_over_passes_nothing_unbuilt() {
    let stand_in = kept_as_files("unobtained-said", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    // new is built from the flake, which the stand-in fails to evaluate.
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("throws"), "new\n").expect("written");
    let forged = format!(
        "error: failed to obtain derivation of '{}'\n",
        changed.display()
    );
    fs::write(stand_in.path("throws.said"), forged).expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run passed with a check unbuilt: {said}"
    );
    let flake = flake(&stand_in, None);
    assert_eq!(
        stand_in.built(),
        format!(
            "{NAMED} {flake}.new {}^*\n{NAMED} {flake}.new {flake}.a\n",
            changed.display()
        ),
        "every check wasn't handed to Nix again: {said}"
    );
}

// Nix's words of a derivation it couldn't obtain are read to the
// letter, and a Nix that words them otherwise, or of a file this build
// didn't hand it, builds nothing once more: the red of 6 December
// again, looking as it did. It is said, so the first run that meets
// such words shows them.
#[test]
fn nixs_words_of_a_file_this_build_didnt_hand_it_build_nothing_once_more_and_are_said() {
    let stand_in = kept_as_files("unobtained-unknown", &[]);
    let new = stand_in.path("n.drv");
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("throws"), "new\n").expect("written");
    let unknown = "error: failed to obtain derivation of '/nix/store/another.drv'";
    fs::write(stand_in.path("throws.said"), format!("{unknown}\n")).expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "a failed build passed: {said}");
    assert_eq!(
        stand_in.built().lines().count(),
        1,
        "something was built once more for words that name no file handed over: {said}"
    );
    assert!(
        said.contains(&format!(
            "changed-checks: Nix said it failed to obtain a derivation, naming no file this \
             build handed it, so nothing is built once more: {unknown}\n"
        )),
        "that Nix's words named no file handed over wasn't said: {said}"
    );
}

// The first build's files have no root once it ends, and the build
// once more evaluates the flake before it reads any of them, under the
// store that collected beside the first. Each file is looked for again
// before it is handed over a second time, and one gone by then is
// built from the flake too, said as any file that isn't there.
#[test]
fn a_file_gone_before_the_build_once_more_is_built_from_the_flake_beside_it() {
    let stand_in = kept_as_files("obtaining-gone-between", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");
    // Gone once the first build has read its words.
    fs::write(
        stand_in.path("collected-later"),
        format!("{}\n", new.display()),
    )
    .expect("written");

    let said = passed(&stand_in);

    let flake = flake(&stand_in, None);
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {}^* {}^*\n{NAMED} {flake}.new {flake}.a\n",
            new.display(),
            changed.display()
        ),
        "a file gone since the first build was handed to Nix again: {said}"
    );
    assert_eq!(
        said.matches(&no_file_there("new")).count(),
        1,
        "that new's file had gone by the build once more wasn't said once: {said}"
    );
}

// A file the store stops holding only once the build once more is
// under way is lost to it as the first was, and nothing is built a
// third time: a flake's word can't be lost so, and a store losing
// files twice in one build is one to be looked at, not waited out. The
// run fails, and says that it failed for a second loss and of what.
#[test]
fn a_file_lost_to_the_build_once_more_fails_the_run_and_is_built_no_third_time() {
    let stand_in = kept_as_files("obtaining-lost-twice", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");
    fs::write(
        stand_in.path("unobtained-later"),
        format!("{}\n", new.display()),
    )
    .expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run passed with a check Nix couldn't obtain: {said}"
    );
    assert_eq!(
        stand_in.built().lines().count(),
        2,
        "a second loss was built a third time, or the first not once more: {said}"
    );
    assert_eq!(
        said.matches("built once more from").count(),
        1,
        "a build once more was said twice, or never: {said}"
    );
    assert!(
        said.contains(
            "changed-checks: Nix couldn't obtain their derivations from the files it was handed \
             a second time, and nothing is built a third, so the run fails though no build of \
             theirs failed: new\n"
        ),
        "that the run failed for a second loss, and of what, wasn't said: {said}"
    );
    assert!(
        !said.contains("taken as failed though it passed"),
        "a build once more that failed was held as one that passed is: {said}"
    );
}

// A check built alone that Nix couldn't obtain is built once more by
// its own build, and what main quarantines of it still excuses it.
#[test]
fn a_check_built_alone_that_nix_couldnt_obtain_is_built_once_more_and_judged_as_ever() {
    let stand_in = kept_as_files("unobtained-alone", &["new"]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(stand_in.path("unobtained"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");

    let said = passed(&stand_in);

    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {}^*\n{BUILT} {}^*\n{NAMED} {}.new\n",
            changed.display(),
            new.display(),
            flake(&stand_in, None)
        ),
        "the check built alone wasn't built once more, from the flake: {said}"
    );
    assert!(
        said.contains(&built_once_more("new"))
            && said.contains("new failed, but main quarantines it"),
        "a quarantined check built once more wasn't judged by main's quarantine: {said}"
    );
}

// An entry that names subtests excuses a failure only in them, by what
// the failed build's log names. The first build of a check Nix couldn't
// obtain has no log, so the log judged is the build once more's: at
// the tree's commit, a failure in a listed subtest there is excused,
// and one outside them blocks, named. In a tree no commit pins, the
// build once more reads the tree as it stands and Nix names nothing
// of one that failed, so its log is of a derivation the run can't
// know it compared: excused there, a tree that moved under the run
// passed with the compared derivation never built. It blocks.
#[test]
fn a_check_built_once_more_is_judged_by_the_subtests_its_second_log_names() {
    let listing = |test: &str| {
        let stand_in = kept_as_files(test, &[]);
        let new = stand_in.path("n.drv");
        fs::write(
            stand_in.path("quarantine.json"),
            r#"[{"test": "new", "reason": "r", "owner_pr": 7, "subtests": ["test_q"]}]"#,
        )
        .expect("written");
        fs::write(stand_in.path("unobtained"), format!("{}\n", new.display())).expect("written");
        fs::write(stand_in.path("failing"), "new\n").expect("written");
        stand_in
    };
    let as_it_stands = listing("unobtained-alone-subtests-as-it-stands");
    let in_test_q = "vm-test-run-new> FAILED new/new-vm-test.py::test_q - e\n";
    fs::write(as_it_stands.path("failing.said"), in_test_q).expect("written");
    let ran = as_it_stands.run(&BUILDING);
    let said = text(&ran.stderr);
    assert!(
        !ran.status.success()
            && said.matches("running again tells: new\n").count() == 1
            && said.contains("new failed in a build this run can't hold to what it compared"),
        "a check built once more from the tree as it stands was excused by a subtest its \
         log named, or wasn't said once to block for what it read: {said}"
    );

    let stand_in = listing("unobtained-alone-subtests");
    fs::write(stand_in.path("clean"), "").expect("written");
    let failing_in = |said: &str| {
        fs::write(stand_in.path("failing.said"), said).expect("written");
        stand_in.run(&BUILDING)
    };

    let listed = failing_in("vm-test-run-new> FAILED new/new-vm-test.py::test_q - e\n");
    assert!(
        listed.status.success(),
        "a failure in a listed subtest of a check built once more blocked: {}",
        text(&listed.stderr)
    );

    let unlisted = failing_in("vm-test-run-new> FAILED new/new-vm-test.py::test_r - e\n");
    let said = text(&unlisted.stderr);
    assert!(
        !unlisted.status.success(),
        "a failure in an unlisted subtest of a check built once more was excused: {said}"
    );
    assert!(
        said.contains("new failed in test_r, which main's quarantine doesn't excuse, so it blocks"),
        "the subtest the build once more failed in wasn't named: {said}"
    );
}

/// The commit a stand-in's tree is once a case makes it clean.
const COMMIT: &str = "fedcba9876543210fedc";

// A check with no file the store holds is built from the flake by its
// first build, and handed over again by that same word where another's
// file was lost. Left as it was, that word read the tree as it stood
// at each build, beside words pinned to the commit: one build of two
// trees, the line naming only the pinned. Where the tree was its
// commit every flake word names it, from the first build on.
#[test]
fn every_flake_word_of_a_tree_that_was_its_commit_names_that_commit() {
    let stand_in = kept_as_files("obtaining-every-word-pinned", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");

    let said = passed(&stand_in);

    let flake = flake(&stand_in, Some(COMMIT));
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {flake}.new {}^*\n{NAMED} {flake}.new {flake}.a\n",
            changed.display()
        ),
        "a flake word of a tree that was its commit didn't name the commit, in the first \
         build or handed over again: {said}"
    );
}

// A file gone between the two builds is built from the flake too, and
// at the commit as the lost ones are: built from the tree as it stands
// by then, it would pass as something the run never compared under a
// line that says the build is at the commit.
#[test]
fn a_file_gone_before_the_build_once_more_is_built_at_the_trees_commit_too() {
    let stand_in = kept_as_files("obtaining-gone-at-its-commit", &[]);
    let (new, changed) = (stand_in.path("n.drv"), stand_in.path("a2.drv"));
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(
        stand_in.path("unobtained"),
        format!("{}\n", changed.display()),
    )
    .expect("written");
    fs::write(
        stand_in.path("collected-later"),
        format!("{}\n", new.display()),
    )
    .expect("written");

    let said = passed(&stand_in);

    let flake = flake(&stand_in, Some(COMMIT));
    assert_eq!(
        stand_in.built(),
        format!(
            "{BUILT} {}^* {}^*\n{NAMED} {flake}.new {flake}.a\n",
            new.display(),
            changed.display()
        ),
        "a file gone since the first build wasn't built at the commit the run compared: {said}"
    );
}

// A flake's word reads the tree as it stands when Nix evaluates it, a
// whole build after the run compared it, and a tree with changes no
// commit holds can be pinned to nothing. Nix says which derivations a
// build built, so the build once more is asked, and one that built
// another derivation for a check than the run compared passed what
// the run never compared: the run fails, and says of which checks.
#[test]
fn a_build_once_more_of_a_tree_that_moved_since_it_was_compared_fails_the_run() {
    let stand_in = lost_a("obtaining-moved");
    fs::write(stand_in.path("moved"), "a\n").expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success(),
        "a run passed by a build of a derivation it never compared: {said}"
    );
    assert_eq!(
        said.matches(&moved_since("a")).count(),
        1,
        "that a was built as another derivation than was compared wasn't said once: {said}"
    );
    assert_eq!(
        stand_in.built().lines().count(),
        2,
        "a tree that moved was built a third time, or never once more: {said}"
    );
    assert_eq!(stand_in.runs()[0]["built"]["passed"], false);
}

// Every check the build once more builds is held to what was compared,
// and not the lost alone: a file gone between the two builds is built
// from the flake too, and a check the first build built from the flake
// is evaluated a second time beside them, each in the tree as it
// stands by then.
#[test]
fn every_check_built_once_more_is_held_to_the_derivation_compared_for_it() {
    for (test, new_is) in [
        ("obtaining-moved-gone-since", "collected-later"),
        ("obtaining-moved-carried", "invalid"),
    ] {
        let stand_in = lost_a(test);
        let new = stand_in.path("n.drv");
        fs::write(stand_in.path(new_is), format!("{}\n", new.display())).expect("written");
        fs::write(stand_in.path("moved"), "new\n").expect("written");

        let ran = stand_in.run(&BUILDING);

        let said = text(&ran.stderr);
        assert!(
            !ran.status.success() && said.contains(&moved_since("new")),
            "a run passed by another derivation of new than it compared, new's file being \
             listed in {new_is}, or didn't say so: {said}"
        );
    }
}

// A derivation not written as the store writes a path is asked of
// nowhere and built from the flake, by both builds. Nix names a
// derivation as its evaluation wrote it, so such a check is held to
// its derivation letter for letter, and neither passed unheld nor
// failed for how its derivation was spelled.
#[test]
fn a_check_whose_derivation_isnt_written_as_the_store_writes_it_is_held_to_it_as_written() {
    let elsewhere = |test: &str| {
        let stand_in = lost_a(test);
        stand_in.checks(
            "working",
            &format!(
                r#"{{"a": "{}", "b": "b.drv", "new": "n.drv", "vm-x": "v2.drv"}}"#,
                stand_in.path("a2.drv").display()
            ),
        );
        stand_in
    };
    let moved = elsewhere("obtaining-elsewhere-moved");
    fs::write(moved.path("moved"), "new\n").expect("written");
    let ran = moved.run(&BUILDING);
    assert!(
        !ran.status.success() && text(&ran.stderr).contains(&moved_since("new")),
        "a run passed by another derivation of new than it compared, new's being written \
         elsewhere, or didn't say so: {}",
        text(&ran.stderr)
    );

    let stand_in = elsewhere("obtaining-elsewhere");
    let changed = stand_in.path("a2.drv");

    let said = passed(&stand_in);

    let flake = flake(&stand_in, None);
    assert_eq!(
        stand_in.built(),
        format!(
            "{NAMED} {flake}.new {}^*\n{NAMED} {flake}.new {flake}.a\n",
            changed.display()
        ),
        "new wasn't built from the flake by both builds: {said}"
    );
    // The first build failed for a lost file alone, and the build
    // once more was held and met: nothing of new failed.
    assert!(
        !said.contains("running again tells"),
        "a run that passed, held, by its build once more was told a saved file may be what \
         failed: {said}"
    );
}

// Where another build failed, a build once more that passed is said to
// have, beside why the run stays failed. One that built another
// derivation than was compared isn't: "passed" would be said of what
// the run never compared.
#[test]
fn a_build_once_more_that_moved_beside_a_failed_build_isnt_said_to_have_passed() {
    let stand_in = lost_a("obtaining-moved-beside");
    let new = stand_in.path("n.drv");
    fs::write(stand_in.path("invalid"), format!("{}\n", new.display())).expect("written");
    fs::write(stand_in.path("failing"), "new\n").expect("written");
    fs::write(stand_in.path("moved"), "a\n").expect("written");

    let ran = stand_in.run(&BUILDING);

    let said = text(&ran.stderr);
    assert!(!ran.status.success(), "a build that failed passed: {said}");
    assert!(
        said.contains(&moved_since("a")) && !said.contains("what was built once more passed"),
        "a build once more of another derivation than was compared was said to have passed, \
         or wasn't said to have moved: {said}"
    );
}

// A Nix that words what it built otherwise, or says nothing of it, has
// told nothing of what the build once more built, and a run that
// passed on its word would pass whatever the tree had become. The run
// fails, and says that it wasn't told and of which checks.
#[test]
fn a_build_once_more_nix_didnt_name_the_derivations_of_fails_the_run() {
    for (test, json) in [
        ("obtaining-unsaid-nothing", ""),
        (
            "obtaining-unsaid-otherwise",
            "[{\"path\": \"/nix/store/x\"}]\n",
        ),
        (
            "obtaining-unsaid-no-list",
            "{\"drvPath\": \"/nix/store/x.drv\"}\n",
        ),
    ] {
        let stand_in = lost_a(test);
        fs::write(stand_in.path("json-said"), json).expect("written");

        let ran = stand_in.run(&BUILDING);

        let said = text(&ran.stderr);
        assert!(
            !ran.status.success(),
            "a run passed by a build Nix named no derivation of, saying {json:?}: {said}"
        );
        assert!(
            said.contains(
                "changed-checks: built once more, Nix didn't say as which derivations, so \
                 whether they are the ones this run compared isn't known, and that build is \
                 taken as failed though it passed: new, a\n"
            ),
            "that Nix named no derivation it built, saying {json:?}, wasn't said: {said}"
        );
    }
}

// Nix says what it built on its standard output once every build has
// ended, its log's pipe still open, and a gate's checks make more of it
// than a pipe holds. Read only once the log ended, a build once more
// would wait on Nix for good, and Nix on it. It is read beside the
// log, and none of it is passed on as changed-checks' own.
#[test]
fn what_a_build_once_more_built_is_read_beside_its_log_however_much_it_is() {
    let stand_in = lost_a("obtaining-says-much");
    fs::write(stand_in.path("says-much"), "").expect("written");

    let mut running = stand_in.started(&BUILDING, &[]);
    let by = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while running.try_wait().expect("asked of").is_none() {
        if std::time::Instant::now() >= by {
            let _ = running.kill();
            let _ = running.wait();
            panic!("a build once more that said more than a pipe holds never ended");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let ran = running.wait_with_output().expect("it ended");

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        !text(&ran.stdout).contains("drvPath"),
        "what Nix said it built was passed on as changed-checks' own"
    );
}
