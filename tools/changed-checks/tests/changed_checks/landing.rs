//! What a run lets fail for a tree that doesn't hold origin's main
//! (`src/lands.rs`), through the whole program: which checks it builds
//! alone, what it says of one that fails, and how the run ends.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::{BASE, GATING, StandIn, WORKING, starting, text};

/// git as such a run asks it, before the stand-in every case shares:
/// the list origin's main keeps of the checks built at the merge is
/// `merge-list`, where a case wrote one, and no other file is read from
/// a commit; the tree holds origin's main once a case writes
/// `holds-main`, and the main it was asked of is kept in `main-asked`.
const GIT: &str = r#"#!/bin/sh
if [ "$1" = -C ] && [ "$3" = cat-file ]; then
  case "$5" in
    refs/remotes/origin/main:tools/merge-net/at-the-merge.txt)
      cat "$STAND_IN/merge-list" 2>/dev/null || exit 128 ;;
    *) exit 128 ;;
  esac
elif [ "$1" = -C ] && [ "$3 $4 $6" = "merge-base --is-ancestor HEAD" ]; then
  echo "$5" >> "$STAND_IN/main-asked"
  [ -e "$STAND_IN/holds-main" ] || exit 1
else
  exec "$STAND_IN/bin/git-standing" "$@"
fi
"#;

/// What the check of held counts said on 16 December at a head cut
/// while main stood three repeated lines over its figure.
const OVER: &str = "       > duplicated-lines: 38118 now, held at 38115. Fold what this change \
                    adds to it.\n       > a count is above the figure it's held at\n";

/// What a run says of `a` failing at a tree that doesn't hold main.
const JUDGED_THERE: &str = "changed-checks: a failed, but this tree doesn't hold origin's main, \
                            and merge-net ready judges the check at what the head lands as, \
                            so it blocks nothing\n";

/// A tree behind origin's main whose change moved the check `a` and
/// added `new`, where main lists `a` as built at the merge and the
/// checks `failing` names fail.
fn behind_main(test: &str, failing: &str) -> StandIn {
    let stand_in = StandIn::new(test);
    stand_in.checks("base", BASE);
    stand_in.checks("working", WORKING);
    {
        let _starting = starting();
        let git = stand_in.path("bin/git");
        fs::rename(&git, stand_in.path("bin/git-standing")).expect("the stand-in cases share");
        fs::write(&git, GIT).expect("a stand-in before it");
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).expect("it runs");
    }
    fs::write(stand_in.path("merge-list"), "# why each is here\na\n").expect("written");
    fs::write(stand_in.path("failing"), failing).expect("written");
    fs::write(stand_in.path("failing.said"), OVER).expect("written");
    stand_in
}

/// The checks each build the stand-in nix was asked for named, a
/// build after a build.
fn builds(stand_in: &StandIn) -> Vec<Vec<String>> {
    let named = |word: &str| Some(word.split_once("#checks.x86_64-linux.")?.1.to_owned());
    stand_in
        .built()
        .lines()
        .map(|build| build.split_whitespace().filter_map(named).collect())
        .collect()
}

// As on 16 December: seven heads cut while main stood over the held
// count of repeated lines failed their run on that count alone, each
// after everything else was built, and kept no pass, though ready
// builds that check at what the head lands as. Such a check is built
// alone, after the rest, so its failure is known for what it is, said
// under its log, and the run passes and names it as it moved.
#[test]
fn a_check_judged_at_the_merge_that_fails_at_a_tree_behind_main_blocks_nothing() {
    let stand_in = behind_main("lands-fails-behind", "a\n");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        ran.status.success(),
        "a head behind main failed its run on a check ready judges at the merge: {said}"
    );
    assert_eq!(
        said.matches(JUDGED_THERE).count(),
        1,
        "the failure wasn't said once, with where the check is judged: {said}"
    );
    let log = said.find(OVER);
    assert!(
        log.is_some() && log < said.find(JUDGED_THERE),
        "what the check said as it failed wasn't passed on above that line: {said}"
    );
    assert_eq!(
        builds(&stand_in),
        [["new"], ["a"]],
        "the check judged at the merge wasn't built alone, after the rest: {said}"
    );
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "a check built is named as it moved, as one that passes is"
    );
    assert_eq!(stand_in.runs()[0]["built"]["passed"], true);
    assert_eq!(
        fs::read_to_string(stand_in.path("main-asked")).expect("git was asked"),
        "refs/remotes/origin/main\n",
        "git wasn't asked once whether the tree holds origin's main"
    );
}

// A tree that holds origin's main is what lands, so the same failure
// fails its run, as it did: there the check is built with the rest and
// nothing is said of the merge.
#[test]
fn the_same_check_failing_at_a_tree_that_holds_main_fails_the_run() {
    let stand_in = behind_main("lands-fails-holding", "a\n");
    fs::write(stand_in.path("holds-main"), "").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success() && !said.contains("blocks nothing"),
        "a head that holds main passed its run on a check that failed at what lands: {said}"
    );
    assert_eq!(
        builds(&stand_in).first().map(Vec::len),
        Some(2),
        "a tree that holds main had the check built apart from the rest: {said}"
    );
}

// Only what main lists is ready's to judge: a check off the list that
// fails behind main fails the run, and so does everything where main
// keeps no list.
#[test]
fn a_check_main_doesnt_list_fails_the_run_of_a_tree_behind_main() {
    let unlisted = behind_main("lands-unlisted", "new\n");

    let ran = unlisted.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success() && !said.contains("blocks nothing"),
        "a check ready doesn't build at the merge failed and the run passed: {said}"
    );

    let no_list = behind_main("lands-no-list", "a\n");
    fs::remove_file(no_list.path("merge-list")).expect("main keeps no list");

    let ran = no_list.run(&GATING);

    let said = text(&ran.stderr);
    assert!(
        !ran.status.success() && !said.contains("blocks nothing"),
        "a main that keeps no list let a check fail: {said}"
    );
}

// A run sent to another machine is given its base as a commit, and
// the far side's tree is still behind the main it fetched: whether the
// tree holds main is asked of origin's main, whatever the base.
#[test]
fn a_run_given_another_base_still_asks_whether_the_tree_holds_origins_main() {
    let stand_in = behind_main("lands-other-base", "a\n");

    let ran = stand_in.run(&["--base", "older", "--system", "x86_64-linux", "--no-vm"]);

    let said = text(&ran.stderr);
    assert!(
        ran.status.success() && said.contains(JUDGED_THERE),
        "a run given a base of its own held the tree to a check judged at the merge: {said}"
    );
    assert_eq!(
        fs::read_to_string(stand_in.path("main-asked")).expect("git was asked"),
        "refs/remotes/origin/main\n",
        "the tree was asked of against its base, where origin's main is what it lands on"
    );
}
