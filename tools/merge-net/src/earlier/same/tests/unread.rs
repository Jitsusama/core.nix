//! The tests of how ready takes a head no round read: one of ours merges
//! on its green gate, one moving flake.lock to pins not vouched for as
//! ours waits for a round.

use std::fs;

use super::super::*;
use super::{mirror, unmerged};
use crate::tests::git_in;

/// How ready takes `head` in `repo` against `main`, which no round read,
/// its change moving `files`, asking `asks` about a pin.
fn taken(
    repo: &Path,
    (head, main, files): (&str, &str, &[&str]),
    asks: &pins::tests::Fake,
) -> Result<Option<String>, String> {
    let files: Vec<String> = files.iter().map(|file| (*file).to_owned()).collect();
    beside(judged_in_repo(
        repo,
        (head, main, &files),
        || Ok(HashSet::new()),
        || mirror(&[], &[], &[]),
        asks,
    ))
}

// A lock-only pin declined, a pin beside another file, and a lock whose
// change git can't read each bring in what no session of ours wrote, so
// each waits for a round.
#[test]
fn an_unread_head_moving_pins_not_ours_waits() {
    let lock = pins::LOCK;
    let (repo, head) = pins::tests::pinned_to_b("taken-declined", None);
    let declined = taken(&repo, (&head, "main", &[lock]), &unmerged());
    assert!(
        declined.as_ref().is_err_and(
            |why| why.contains("moves only flake.lock") && why.contains("ask ready again")
        ),
        "a declined pin, unread, went on: {declined:?}"
    );
    let unreadable = taken(&repo, (&head, "no-such-main", &[lock]), &unmerged());
    assert!(
        unreadable
            .as_ref()
            .is_err_and(|why| why.contains("ask ready again")),
        "a lock whose change git couldn't read went on: {unreadable:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
    let (repo, head) = pins::tests::pinned_to_b("taken-lock-beside", Some("module.nix"));
    let vouching = pins::tests::Fake::vouching();
    let beside_lock = taken(&repo, (&head, "main", &[lock, "module.nix"]), &vouching);
    assert!(
        beside_lock
            .as_ref()
            .is_err_and(|why| why.contains("beside other files")),
        "a pin beside another file, unread, went on: {beside_lock:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// A flake.nix can move an input's url with its lock left stale, a nested
// flake or a crate has a lock of its own, and a lock renamed away is still
// one touched: each pins code from elsewhere, so each waits for a round.
#[test]
fn an_unread_head_touching_any_pin_file_waits() {
    let repo = pinned_then_put_back("taken-pin-files");
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    for file in ["flake.nix", "tools/x/flake.lock", "tools/x/Cargo.lock"] {
        let waits = taken(&repo, (&head, "main", &[file, "module.nix"]), &unmerged());
        assert!(
            waits
                .as_ref()
                .is_err_and(|why| why.contains("ask ready again")),
            "a head touching {file}, unread, went on: {waits:?}"
        );
    }
    git_in(&repo, &["mv", pins::LOCK, "lock.old"]);
    git_in(&repo, &["commit", "-qm", "rename"]);
    let renamed = git_in(&repo, &["rev-parse", "HEAD"]);
    let files = crate::touched_in(&repo, "main", &renamed).unwrap();
    assert!(
        files.iter().any(|file| file == pins::LOCK),
        "a lock renamed away wasn't named as touched: {files:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

// An unread head of ours that leaves flake.lock alone merges on its green
// gate (Joel, 2 December), told so rather than to wait.
#[test]
fn an_unread_head_of_ours_merges_on_its_gate() {
    let repo = pinned_then_put_back("taken-ours");
    let head = git_in(&repo, &["rev-parse", "HEAD"]);
    let told = taken(&repo, (&head, "main", &["module.nix"]), &unmerged());
    let Ok(Some(said)) = &told else {
        panic!("an unread head of ours wasn't told it merges: {told:?}");
    };
    assert!(
        said.starts_with(&seen::unread(short(&head)))
            && said.contains("merges on its green gate")
            && !said.contains("ask ready again"),
        "an unread head of ours was told to wait: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}

/// A repo whose head, on `main`'s branch, moves module.nix alone: the
/// pin beside it is put back as main had it.
fn pinned_then_put_back(name: &str) -> std::path::PathBuf {
    let (repo, _) = pins::tests::pinned_to_b(name, Some("module.nix"));
    git_in(&repo, &["checkout", "-q", "main", "--", pins::LOCK]);
    git_in(&repo, &["commit", "-qm", "unpin"]);
    repo
}
