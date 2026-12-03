//! The tests of how ready takes a head no round read: one of ours merges
//! on its green gate, a pin that isn't ours waits for a round.

use std::fs;

use super::super::*;
use super::{mirror, unmerged};

/// How ready takes `head` in `repo`, which no round read, asking `asks`
/// about a pin.
fn taken(repo: &Path, head: &str, asks: &pins::tests::Fake) -> Result<(), Unread> {
    judged_in_repo(
        repo,
        (head, "main", &[]),
        || Ok(HashSet::new()),
        || mirror(&[], &[], &[]),
        asks,
    )
}

// An unread head of ours merges on its green gate (Joel, 2 December), but
// a lock-only head whose pin isn't ours brings in code no session of ours
// wrote, so it still waits for a round.
#[test]
fn an_unread_head_merges_but_a_pin_not_ours_waits() {
    let (repo, head) = pins::tests::pinned_to_b("taken-declined", None);
    let refused = taken(&repo, &head, &unmerged());
    assert!(
        matches!(&refused, Err(Unread::Held(why)) if why.contains("ask ready again")),
        "a pin not ours, unread, wasn't held: {refused:?}"
    );
    fs::remove_dir_all(&repo).unwrap();
    let (repo, head) = pins::tests::pinned_to_b("taken-beside", Some("module.nix"));
    let told = taken(&repo, &head, &pins::tests::Fake::vouching());
    assert_eq!(
        told,
        Err(Unread::Told(seen::unread(short(&head)))),
        "an unread head of ours was held"
    );
    let said = merges_beside(&told.unwrap_err().said());
    assert!(
        said.contains("merges on its green gate") && !said.contains("ask ready again"),
        "an unread head of ours was told to wait: {said}"
    );
    fs::remove_dir_all(&repo).unwrap();
}
