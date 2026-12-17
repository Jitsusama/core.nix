//! The names the claims folder holds are kept between asks: the
//! folder is listed again only where its stamp moved, or where it
//! was listed too soon after its last change to be sure of.

use super::super::super::Folders;
use super::super::super::rows::tests::{aged, asked, settled, store};
use super::super::LISTED;
use crate::store::Store;

/// Asks `store` three times whether any way keeps `machine`, holding
/// each answer to `wanted`, and says how often that listed a folder.
fn kept_thrice(store: &Folders, machine: &str, wanted: bool) -> u64 {
    let before = LISTED.get();
    for _ in 0..3 {
        let kept = store.way_kept(machine).ok();
        assert_eq!(kept, Some(wanted), "whether a way keeps it");
    }
    LISTED.get() - before
}

#[test]
fn a_hundred_asks_whether_a_way_keeps_a_machine_list_the_claims_once() {
    let (_dir, store, _claims) = store();
    store.keep_named_over("ssh tern", "tern").expect("kept");
    settled();
    let before = LISTED.get();
    for _ in 0..100 {
        let kept = store.way_kept("tern").ok();
        assert_eq!(kept, Some(true), "a way keeps tern");
    }
    assert_eq!(LISTED.get() - before, 1, "one listing answers every ask");
}

#[test]
fn a_way_first_kept_is_found_at_the_next_ask_with_one_listing_more() {
    let (_dir, store, claims) = store();
    store.keep_named_over("ssh tern", "tern").expect("kept");
    aged(&claims);
    settled();
    let none = kept_thrice(&store, "gull", false);
    assert_eq!(none, 1, "listed once while no way keeps it");
    store.keep_named_over("ssh gull", "gull").expect("kept");
    let one = kept_thrice(&store, "gull", true);
    assert_eq!(one, 1, "and once more as a way comes to keep it");
}

// A name made in the tick the folder was last listed in leaves its
// stamp as it was.
#[test]
fn a_claims_folder_just_changed_is_listed_for_its_ways_until_it_has_settled() {
    let (_dir, store, claims) = store();
    store.keep_named_over("ssh tern", "tern").expect("kept");
    asked(&[&claims], 50);
    let soon = kept_thrice(&store, "tern", true);
    assert_eq!(soon, 3, "at each ask while just changed");
    asked(&[&claims], 10_000);
    let later = kept_thrice(&store, "tern", true);
    assert_eq!(later, 1, "and once when it no longer is");
}

#[test]
fn a_claims_folder_out_of_reach_is_listed_for_no_way_and_once_when_it_is_back() {
    let (dir, store, claims) = store();
    store.keep_named_over("ssh tern", "tern").expect("kept");
    let away = dir.path().join("away");
    std::fs::rename(&claims, &away).expect("moved away");
    settled();
    let gone = kept_thrice(&store, "tern", false);
    assert_eq!(gone, 0, "no folder is there to list");
    std::fs::rename(&away, &claims).expect("moved back");
    let back = kept_thrice(&store, "tern", true);
    assert_eq!(back, 1, "and it is listed once when it is back");
}
