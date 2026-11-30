//! Which merge a train's finding names as its check's owner, read in git.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::checkout_in;
use super::super::tests::git_in as git;
use super::Red;
use super::owner::{Unowned, owner_in};

/// A merge onto main of one empty commit on `side`, said by `subject`,
/// in `checkout`; its commit.
fn merged(checkout: &Path, side: &str, subject: &str) -> String {
    git(checkout, &["checkout", "-q", "-b", side]).unwrap();
    git(checkout, &["commit", "-q", "--allow-empty", "-m", side]).unwrap();
    git(checkout, &["checkout", "-q", "main"]).unwrap();
    git(checkout, &["merge", "-q", "--no-ff", "-m", subject, side]).unwrap();
    git(checkout, &["rev-parse", "HEAD"]).unwrap()
}

/// A net under `name` in the temp folder that last passed a commit, then
/// merged #12, which moved the check `a`: its state root, its checkout,
/// what it passed and the merge.
fn net_past_twelve(name: &str) -> (PathBuf, PathBuf, String, String) {
    let root = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let checkout = checkout_in(&root);
    fs::create_dir_all(&checkout).unwrap();
    git(&checkout, &["init", "-q", "-b", "main"]).unwrap();
    git(
        &checkout,
        &["commit", "-q", "--allow-empty", "-m", "passed"],
    )
    .unwrap();
    let passed = git(&checkout, &["rev-parse", "HEAD"]).unwrap();
    let twelve = merged(
        &checkout,
        "moves-a",
        "Merge pull request #12 from someone/moves-a",
    );
    // Each commit's derivation of `a`, as the watch keeps them, so nothing
    // is evaluated.
    fs::create_dir_all(root.join("drv")).unwrap();
    keep_drv(&root, &passed, "was");
    keep_drv(&root, &twelve, "now");
    fs::write(
        root.join("state.json"),
        json!({ "passed": passed }).to_string(),
    )
    .unwrap();
    (root, checkout, passed, twelve)
}

/// Keep `a`'s derivation at `commit`, named by `which`, under the net's
/// `root`.
fn keep_drv(root: &Path, commit: &str, which: &str) {
    fs::write(
        root.join("drv").join(format!("{commit}-a")),
        format!("/nix/store/{which}-a.drv"),
    )
    .unwrap();
}

/// The owner of `a`, failed alone, of a red at `base` in `checkout`, by
/// the net under `root`, or why none is named.
fn owner_at(root: &Path, checkout: &Path, base: &str) -> Result<u64, Unowned> {
    let log = root.join("gate.log");
    let red = Red {
        checkout,
        base,
        candidate: &"c".repeat(40),
        log: &log,
    };
    owner_in(
        root,
        "https://github.com/someone/core.git",
        &red,
        "a",
        &["a".to_owned()],
    )
}

/// A red's owner is read in the train's checkout, which fetched the base,
/// since the watch's clone may not hold it yet: here there is none.
#[test]
fn a_reds_owner_is_read_where_the_train_fetched_its_base() {
    let (root, checkout, _, twelve) = net_past_twelve("merge-net-owner");
    assert_eq!(
        owner_at(&root, &checkout, &twelve),
        Ok(12),
        "the merge that moved the check wasn't named its owner"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// Each merge looked at may evaluate the flake twice, inside the ride, so
/// a net that passed nothing for many merges looks back no further than
/// four, and names no owner it would find past them. Four, not
/// `MOST_OWNER_MERGES`, so a bound that grew fails it, as the test of the
/// newest merges below fails one that shrank.
#[test]
fn an_owner_is_looked_for_among_the_newest_merges_alone() {
    let (root, checkout, _, _) = net_past_twelve("merge-net-owner-far");
    let base = later(&root, &checkout, &["now"].repeat(4));
    let unowned = owner_at(&root, &checkout, &base);
    assert_eq!(
        unowned,
        Err(Unowned::NoMerge {
            looked: 4,
            since: 5,
        }),
        "an owner was looked for past the newest four merges"
    );
    let said = unowned.unwrap_err().said("a");
    assert_eq!(
        said, "no merge of the newest 4 of 5 since the last passed head owns a",
        "merges read in part weren't said as the newest of more"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// Merges onto main after #12 in `checkout`, one for each of `drvs`, #20
/// on, each keeping `a`'s derivation as its `drvs` names it; the last.
fn later(root: &Path, checkout: &Path, drvs: &[&str]) -> String {
    let mut base = String::new();
    for (later, which) in drvs.iter().enumerate() {
        let side = format!("later-{later}");
        base = merged(
            checkout,
            &side,
            &format!("Merge pull request #{} from x/{side}", 20 + later),
        );
        keep_drv(root, &base, which);
    }
    base
}

/// The newest four merges are read whole, however many more came since
/// the net last passed: an owner the oldest of them is still found. Four,
/// not `MOST_OWNER_MERGES`, so a bound that shrank fails it.
#[test]
fn an_owner_among_the_newest_merges_is_found_past_older_ones() {
    let (root, checkout, _, _) = net_past_twelve("merge-net-owner-newest");
    let drvs = ["newer"].repeat(4);
    let base = later(&root, &checkout, &drvs);
    assert_eq!(
        owner_at(&root, &checkout, &base),
        Ok(20),
        "the oldest of the newest merges wasn't read for an owner"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// A net that passed four merges back reads every one of them, the
/// oldest included.
#[test]
fn an_owner_as_far_back_as_is_read_is_found() {
    let (root, checkout, _, _) = net_past_twelve("merge-net-owner-edge");
    let drvs = ["now"].repeat(3);
    let base = later(&root, &checkout, &drvs);
    assert_eq!(
        owner_at(&root, &checkout, &base),
        Ok(12),
        "the oldest merge since the net last passed wasn't read for an owner"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// A finding names no owner for one of six reasons, and the train's log
/// says which: a net that has passed nothing, a base that is the head it
/// passed, and a base git can't count from read no merges at all, so they
/// aren't said as merges read in vain.
#[test]
fn why_no_owner_is_named_is_told_apart() {
    let (root, checkout, passed, twelve) = net_past_twelve("merge-net-owner-unread");
    let uncounted = owner_at(&root, &checkout, &"0".repeat(40));
    assert!(
        matches!(&uncounted, Err(Unowned::Uncounted(why)) if why.contains("0000000")),
        "a base the checkout lacks wasn't said uncounted, with git's why: {uncounted:?}"
    );
    assert_eq!(
        owner_at(&root, &checkout, &passed),
        Err(Unowned::AtPassed),
        "a red at the head the net last passed wasn't said to be at it"
    );
    fs::write(root.join("state.json"), json!({}).to_string()).unwrap();
    assert_eq!(
        owner_at(&root, &checkout, &twelve),
        Err(Unowned::NothingPassed),
        "a net that passed nothing wasn't said to have passed nothing"
    );
    let said = [
        Unowned::NothingPassed,
        Unowned::AtPassed,
        Unowned::Uncounted("bad revision".to_owned()),
        Unowned::NoMerge {
            looked: 1,
            since: 1,
        },
    ]
    .map(|unowned| unowned.said("a"));
    assert_eq!(
        said,
        [
            "no owner of a is named, as the net has passed no head yet",
            "no owner of a is named, as its red's base is the head the net last passed",
            "no owner of a is named, as git couldn't count the merges since the last passed \
             head: bad revision",
            "no merge of the 1 since the last passed head owns a",
        ],
        "a range never read, or read in vain, wasn't said as such"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// A red whose base main has since passed beyond counts no merges since
/// the last passed head, as one at that head does, but isn't at it: the
/// train's log said it was, sending whoever read it to the wrong commit.
#[test]
fn a_base_behind_the_last_passed_head_is_said_behind_it() {
    let (root, checkout, passed, twelve) = net_past_twelve("merge-net-owner-behind");
    fs::write(
        root.join("state.json"),
        json!({ "passed": twelve }).to_string(),
    )
    .unwrap();
    let unowned = owner_at(&root, &checkout, &passed);
    assert_eq!(
        unowned,
        Err(Unowned::BehindPassed),
        "a red behind the head the net last passed was said to be at it"
    );
    assert_eq!(
        unowned.unwrap_err().said("a"),
        "no owner of a is named, as its red's base is behind the head the net last passed, \
         so no merge since that head led to it",
        "a red behind the last passed head wasn't said to be behind it"
    );
    fs::remove_dir_all(&root).unwrap();
}

/// A search that couldn't read a merge names no owner, but says why rather
/// than that no merge owns the check: here the newest merge since the net
/// last passed is a root, whose parent git can't read.
#[test]
fn a_search_that_couldnt_look_says_why_apart_from_none_owning() {
    let (root, checkout, _, _) = net_past_twelve("merge-net-owner-cant-look");
    git(&checkout, &["checkout", "-q", "--orphan", "apart"]).unwrap();
    git(&checkout, &["commit", "-q", "--allow-empty", "-m", "apart"]).unwrap();
    let apart = git(&checkout, &["rev-parse", "HEAD"]).unwrap();
    let unowned = owner_at(&root, &checkout, &apart);
    let Err(Unowned::Unread(why)) = &unowned else {
        panic!("a merge whose parent git couldn't read wasn't said unread: {unowned:?}");
    };
    let said = unowned.as_ref().unwrap_err().said("a");
    assert!(
        said.starts_with(
            "no owner of a is named, as the merges since the last passed head couldn't all \
             be read: git couldn't read "
        ) && said.ends_with(why.as_str())
            && why.contains("parent"),
        "a search that couldn't look didn't say so, with git's why: {said}"
    );
    fs::remove_dir_all(&root).unwrap();
}
