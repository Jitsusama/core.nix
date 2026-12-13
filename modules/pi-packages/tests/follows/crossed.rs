//! What is installed that its branch no longer holds, as after the
//! branch was made again without it: the commit its ref names is
//! taken, and one named by hand, though nothing says either is the
//! newer, and the same whether the mirror still keeps what the branch
//! dropped or git has pruned it; a ref off the branch's own line is
//! held as it ever was, and so is a step aside by hand on a branch
//! that holds what is installed.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::SystemTime;

use pi_packages::config::Config;
use pi_packages::follows;
use pi_packages::run::{self, Done, Pace};
use pi_packages::{environment, version};

use super::common::{Fixture, git};
use super::{JUDGED, following, head, merged_in, point, update};

/// A follower installed at a second commit its branch then dropped,
/// the branch standing again at its first: the settings, the first
/// commit and the one dropped.
pub(super) fn dropped(fixture: &Fixture) -> (Config, String, String) {
    let config = following(fixture);
    let first = head(fixture);
    fixture.change("second");
    let dropped = head(fixture);
    point(fixture, JUDGED, &dropped);
    update(&config).expect("an update");
    git(&fixture.upstream, &["reset", "--quiet", "--hard", &first]);
    (config, first, dropped)
}

#[test]
fn what_is_installed_that_its_branch_doesnt_hold_gives_way_to_what_its_ref_names() {
    // A branch made again without what is installed never comes to
    // hold it, so it neither stays as one the ref has yet to reach nor
    // is a step back to guard: the ref's commit is taken, as a package
    // that follows none takes such a branch's head.
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    fixture.change("another second");
    let remade = head(&fixture);
    point(&fixture, JUDGED, &remade);
    fixture.change("not yet judged");

    let taken = update(&config);

    assert_eq!(
        taken.map(|outcome| (outcome.done, outcome.crossed)),
        Ok((
            Done::Moved {
                from: Some(dropped),
                to: remade
            },
            true
        )),
        "what its branch doesn't hold didn't give way to what its ref names, and say so"
    );
}

#[test]
fn a_move_along_the_branch_is_not_said_to_cross() {
    let fixture = Fixture::new();
    let config = following(&fixture);
    point(&fixture, JUDGED, &head(&fixture));
    update(&config).expect("an update");
    fixture.change("second");
    point(&fixture, JUDGED, &head(&fixture));

    let moved = update(&config).expect("an update");

    assert!(
        matches!(moved.done, Done::Moved { from: Some(_), .. }),
        "nothing moved: {moved:?}"
    );
    assert!(!moved.crossed, "a move along the branch was said to cross");
}

#[test]
fn a_crossing_is_said_by_the_branch_and_what_it_no_longer_holds() {
    let said = follows::crossed("example.com/harness", "main", "0123abcd");

    assert_eq!(
        said,
        "example.com/harness: main doesn't hold 0123abcd, which was installed, so nothing \
         says what it moved to is the newer",
        "a crossing is said some other way"
    );
}

#[test]
fn a_git_that_cant_be_run_is_said_and_not_read_as_a_commit_the_mirror_lacks() {
    // A commit taken for one the mirror lacks is taken for one its
    // branch doesn't hold, and that now takes where it used to refuse.
    let fixture = Fixture::new();
    fixture.update();
    let at = head(&fixture);
    let mut config = fixture.config.clone();
    config.git = PathBuf::from("/no/such/git");
    let env = environment::build_env(&config);

    let weighed = version::reaches(&config, &fixture.place(), &at, &at, &env);

    assert!(
        weighed
            .as_ref()
            .is_err_and(|why| why.contains("/no/such/git")),
        "a git that can't be run wasn't said: {weighed:?}"
    );
}

#[test]
fn what_is_installed_that_the_mirror_dropped_gives_way_too() {
    // A mirror keeps a commit its repository dropped only until git
    // prunes it, which a follower that stayed for weeks outlasts.
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    git(&fixture.upstream, &["update-ref", "-d", JUDGED]);
    fixture.change("another second");
    let remade = head(&fixture);
    let unnamed = update(&config);
    let mirror = fixture.place().mirror();
    git(&mirror, &["gc", "--quiet", "--prune=now"]);
    let held = Command::new("git")
        .args(["cat-file", "-e", &dropped])
        .current_dir(&mirror)
        .stderr(Stdio::null())
        .status()
        .expect("git runs");
    point(&fixture, JUDGED, &remade);

    let taken = update(&config);

    assert_eq!(
        unnamed.map(|outcome| outcome.done),
        Ok(Done::Stays {
            commit: dropped.clone(),
            names: None
        }),
        "a ref that names nothing moved what the branch dropped"
    );
    assert!(!held.success(), "the mirror still holds what was dropped");
    assert_eq!(
        taken.map(|outcome| (outcome.done, outcome.crossed)),
        Ok((
            Done::Moved {
                from: Some(dropped),
                to: remade
            },
            true
        )),
        "what the mirror dropped didn't give way to what its ref names, and say so"
    );
}

#[test]
fn a_ref_behind_what_a_remade_branch_dropped_is_taken_pruned_or_not() {
    // A branch wound back from what is installed never comes to hold
    // it again, so a ref on it is taken though what is installed holds
    // the commit: and at once, not on the day git prunes what the
    // branch dropped, which nothing the repository did decides.
    for pruned in [false, true] {
        let fixture = Fixture::new();
        let (config, first, dropped) = dropped(&fixture);
        git(&fixture.upstream, &["update-ref", "-d", JUDGED]);
        update(&config).expect("an update");
        let mirror = fixture.place().mirror();
        if pruned {
            git(&mirror, &["gc", "--quiet", "--prune=now"]);
        }
        let held = Command::new("git")
            .args(["cat-file", "-e", &dropped])
            .current_dir(&mirror)
            .stderr(Stdio::null())
            .status()
            .expect("git runs");
        point(&fixture, JUDGED, &first);

        let taken = update(&config);

        assert_eq!(
            held.success(),
            !pruned,
            "the mirror holds what the branch dropped just where it was to be pruned, \
             so the two legs are one (the mirror pruned: {pruned})"
        );
        assert_eq!(
            taken.map(|outcome| (outcome.done, outcome.crossed)),
            Ok((
                Done::Moved {
                    from: Some(dropped),
                    to: first
                },
                true
            )),
            "a ref behind what a remade branch dropped wasn't taken, and said to cross \
             (the mirror pruned: {pruned})"
        );
    }
}

#[test]
fn a_package_that_follows_no_ref_says_it_crossed_onto_a_remade_branch() {
    let fixture = Fixture::new();
    fixture.update();
    let first = head(&fixture);
    let left = fixture.advance("second");
    git(&fixture.upstream, &["reset", "--quiet", "--hard", &first]);
    fixture.change("another second");

    let taken = fixture.update();

    assert!(!left.crossed, "a move along the branch was said to cross");
    assert!(
        matches!(taken.done, Done::Moved { from: Some(_), .. }),
        "the remade branch's head wasn't taken: {taken:?}"
    );
    assert!(
        taken.crossed,
        "a package that follows no ref didn't say it crossed onto a remade branch"
    );
}

#[test]
fn a_ref_off_a_remade_branchs_own_line_is_refused_as_ever() {
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    git(&fixture.upstream, &["checkout", "--quiet", "-b", "beside"]);
    fs::write(fixture.upstream.join("beside.txt"), "beside\n").expect("a file of its own");
    fixture.commit("beside the branch");
    point(&fixture, JUDGED, &head(&fixture));
    git(&fixture.upstream, &["checkout", "--quiet", "main"]);
    fixture.change("another second");

    let refused = update(&config);

    assert!(
        refused
            .as_ref()
            .is_err_and(|why| why.contains("isn't on main's own line")),
        "a ref off a remade branch's own line wasn't refused: {refused:?}"
    );
    assert_eq!(
        fixture.place().current_commit(),
        Some(dropped),
        "what is installed moved to a commit off the branch's own line"
    );
}

#[test]
fn a_commit_named_by_hand_is_taken_where_the_branch_dropped_what_is_installed() {
    // The state a follower is left in while its ref names nothing: a
    // commit of the branch's own named by hand is no step back to tell.
    let fixture = Fixture::new();
    let (config, _, dropped) = dropped(&fixture);
    git(&fixture.upstream, &["update-ref", "-d", JUDGED]);
    fixture.change("another second");
    let remade = head(&fixture);
    let key = config.packages[0].key.clone();

    let (_, named) = run::update_at(&config, SystemTime::now(), Pace::Now, &key, &remade)
        .expect("the package has that key");

    assert_eq!(
        named.map(|outcome| (outcome.done, outcome.crossed)),
        Ok((
            Done::Moved {
                from: Some(dropped),
                to: remade
            },
            true
        )),
        "a commit named by hand wasn't taken, and said to cross, where the branch dropped \
         what is installed"
    );
}

#[test]
fn a_commit_named_by_hand_behind_what_the_branch_dropped_is_taken_too() {
    let fixture = Fixture::new();
    let (config, first, dropped) = dropped(&fixture);
    let key = config.packages[0].key.clone();

    let (_, named) = run::update_at(&config, SystemTime::now(), Pace::Now, &key, &first)
        .expect("the package has that key");

    assert_eq!(
        named.map(|outcome| (outcome.done, outcome.crossed)),
        Ok((
            Done::Moved {
                from: Some(dropped),
                to: first
            },
            true
        )),
        "a commit named by hand on a branch wound back from what is installed wasn't \
         taken, and said to cross"
    );
}

#[test]
fn a_commit_named_by_hand_apart_from_what_the_branch_holds_is_refused_as_apart() {
    // The branch holds what is installed, so a commit a merge brought
    // in that doesn't hold it is a step aside, not a crossing: and not
    // one behind what is installed either, which the refusal said.
    let fixture = Fixture::new();
    let config = fixture.config.clone();
    fixture.update();
    let (aside, merge) = merged_in(&fixture);
    let meanwhile = git(&fixture.upstream, &["rev-parse", &format!("{merge}^1")]);
    let key = config.packages[0].key.clone();
    let at = |commit: &str| {
        run::update_at(&config, SystemTime::now(), Pace::Now, &key, commit)
            .expect("the package has that key")
            .1
    };
    at(&meanwhile).expect("an update along the branch");

    let named = at(&aside);

    assert!(
        named
            .as_ref()
            .is_err_and(|why| { why.contains("neither holds") && !why.contains("is behind") }),
        "a commit apart from what is installed wasn't refused as apart: {named:?}"
    );
    assert_eq!(
        fixture.place().current_commit(),
        Some(meanwhile),
        "what is installed stepped aside"
    );
}
