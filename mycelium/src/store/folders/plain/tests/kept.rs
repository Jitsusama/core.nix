//! The claims folder's files read by their path are kept between
//! asks: a file is opened again only where its stamp moved, or where
//! it was read too soon after its last change to be sure of.

use std::fs;
use std::path::Path;

use serde_json::json;

use super::super::super::Folders;
use super::super::super::rows::tests::{aged, asked, settled, store};
use super::super::OPENED;
use crate::link::tally::Tally;
use crate::store::Store;

/// How many files this thread has opened to read.
fn opened() -> u64 {
    OPENED.get()
}

/// Asks `ask` three times, holding each answer to `wanted`, and says
/// how many files that opened.
fn asked_thrice<T: PartialEq + std::fmt::Debug>(ask: impl Fn() -> T, wanted: &T) -> u64 {
    let before = opened();
    for _ in 0..3 {
        assert_eq!(&ask(), wanted, "what the file says");
    }
    opened() - before
}

/// The file `store` keeps tern's mark of a link in.
fn linked(claims: &Path) -> std::path::PathBuf {
    claims.join("tern.linked")
}

/// Tern's mark of a link, as `store` reads it.
fn mark(store: &Folders) -> Option<i64> {
    store.linked_until("tern")
}

#[test]
fn a_hundred_asks_of_a_mark_open_its_file_once() {
    let (_dir, store, _claims) = store();
    store.mark_linked("tern", 7).expect("marked");
    settled();
    let before = opened();
    for _ in 0..100 {
        assert_eq!(mark(&store), Some(7), "the mark written");
    }
    assert_eq!(opened() - before, 1, "one open answers every ask");
}

#[test]
fn a_mark_written_again_reads_as_it_now_says_and_is_opened_once_more() {
    let (_dir, store, _claims) = store();
    store.mark_linked("tern", 7).expect("marked");
    settled();
    assert_eq!(mark(&store), Some(7), "the mark written first");
    store.mark_linked("tern", 9).expect("marked again");
    let again = asked_thrice(|| mark(&store), &Some(9));
    assert_eq!(again, 1, "the file put in its place is opened once");
}

#[test]
fn a_mark_written_in_place_reads_as_it_now_says_and_is_opened_once_more() {
    let (_dir, store, claims) = store();
    store.mark_linked("tern", 7).expect("marked");
    aged(&linked(&claims));
    settled();
    assert_eq!(mark(&store), Some(7), "the mark written first");
    // As long as what it was, and the same file under the same name.
    fs::write(linked(&claims), "9").expect("written in place");
    let again = asked_thrice(|| mark(&store), &Some(9));
    assert_eq!(again, 1, "the file written in place is opened once");
}

// Two writes in one tick of the clock leave a file one stamp, so
// what was read just after a write may not be what it holds.
#[test]
fn a_mark_just_written_is_opened_at_each_ask_until_it_has_settled() {
    let (_dir, store, claims) = store();
    store.mark_linked("tern", 7).expect("marked");
    asked(&[&linked(&claims)], 50);
    let soon = asked_thrice(|| mark(&store), &Some(7));
    assert_eq!(soon, 3, "at each ask while just written");
    asked(&[&linked(&claims)], 10_000);
    let later = asked_thrice(|| mark(&store), &Some(7));
    assert_eq!(later, 1, "and once when it no longer is");
}

#[test]
fn a_mark_taken_away_reads_as_none_and_nothing_is_opened_for_it() {
    let (_dir, store, claims) = store();
    store.mark_linked("tern", 7).expect("marked");
    settled();
    assert_eq!(mark(&store), Some(7), "the mark while it stood");
    fs::remove_file(linked(&claims)).expect("taken away");
    let gone = asked_thrice(|| mark(&store), &None);
    assert_eq!(gone, 0, "no file is there to open");
}

/// Whether `store` keeps a reading of tern's mark of a link. It is
/// asked for by the store's own claims folder, which is the true path
/// of the one a test is handed: where the temporary folder is reached
/// through a link the two differ, and the store keeps by its own.
fn keeps(store: &Folders) -> bool {
    let path = linked(&store.claims);
    let paths = store.plain.bytes.paths.lock();
    paths.is_ok_and(|paths| paths.contains_key(&path))
}

// What is kept stands for a file by its stamp: of a path with no
// stamp to ask for, a reading kept would only be held for nothing.
#[test]
fn what_is_kept_of_a_mark_is_let_go_once_its_path_cant_be_looked_at() {
    let (_dir, store, claims) = store();
    store.mark_linked("tern", 7).expect("marked");
    settled();
    assert_eq!(mark(&store), Some(7), "the mark while it stood");
    assert!(keeps(&store), "the control: what it held is kept");
    fs::remove_file(linked(&claims)).expect("taken away");
    assert_eq!(mark(&store), None, "taken away, it reads as none");
    assert!(!keeps(&store), "and nothing is kept of it");
}

#[test]
fn a_mark_never_written_is_opened_by_no_ask() {
    let (_dir, store, _claims) = store();
    let never = asked_thrice(|| mark(&store), &None);
    assert_eq!(never, 0, "no file is there to open");
}

#[test]
fn a_mark_that_doesnt_read_is_none_and_its_file_is_opened_once() {
    let (_dir, store, claims) = store();
    fs::write(linked(&claims), "torn").expect("no mark");
    settled();
    let torn = asked_thrice(|| mark(&store), &None);
    assert_eq!(torn, 1, "what it holds is kept, whatever it says");
}

#[test]
fn a_folder_in_a_marks_place_is_tried_at_each_ask_and_a_mark_put_there_once() {
    let (_dir, store, claims) = store();
    fs::create_dir(linked(&claims)).expect("a folder");
    settled();
    let folder = asked_thrice(|| mark(&store), &None);
    assert_eq!(folder, 3, "what is no plain file is never kept");
    fs::remove_dir(linked(&claims)).expect("the folder gone");
    store.mark_linked("tern", 7).expect("marked");
    let put = asked_thrice(|| mark(&store), &Some(7));
    assert_eq!(put, 1, "the mark put in its place is opened once");
}

#[test]
fn a_mark_that_is_a_link_reads_as_the_file_it_reaches_now_says() {
    let (dir, store, claims) = store();
    let reached = dir.path().join("reached");
    fs::write(&reached, "7").expect("the file reached");
    std::os::unix::fs::symlink(&reached, linked(&claims)).expect("a link");
    aged(&reached);
    settled();
    let first = asked_thrice(|| mark(&store), &Some(7));
    assert_eq!(first, 1, "the file the link reaches is opened once");
    fs::write(&reached, "9").expect("written in place");
    let again = asked_thrice(|| mark(&store), &Some(9));
    assert_eq!(again, 1, "and once more when it is written");
}

#[test]
fn a_clone_of_the_store_opens_no_file_the_store_has_kept() {
    let (_dir, store, _claims) = store();
    store.mark_linked("tern", 7).expect("marked");
    settled();
    assert_eq!(mark(&store), Some(7), "the store's own ask");
    let clone = store.clone();
    let cloned = asked_thrice(|| mark(&clone), &Some(7));
    assert_eq!(cloned, 0, "the clone opens nothing the store has kept");
}

#[test]
fn each_mark_of_a_machine_is_opened_once_while_it_stands() {
    let (_dir, store, _claims) = store();
    store.mark_linked("tern", 1).expect("linked");
    store.mark_admitted("tern", 2).expect("admitted");
    store.mark_told_whole("tern", 3).expect("told whole");
    store.mark_let_in_by_word("tern", 4).expect("let in");
    settled();
    let linked = asked_thrice(|| store.linked_until("tern"), &Some(1));
    assert_eq!(linked, 1, "the mark of a link");
    let admitted = asked_thrice(|| store.admitted_at("tern"), &Some(2));
    assert_eq!(admitted, 1, "the mark of an admission");
    let whole = asked_thrice(|| store.told_whole_until("tern"), &Some(3));
    assert_eq!(whole, 1, "the mark of a whole telling");
    let by_word = asked_thrice(|| store.let_in_by_word_at("tern"), &Some(4));
    assert_eq!(by_word, 1, "the mark of a word that let it in");
}

#[test]
fn an_ask_for_a_machines_claim_is_opened_once_while_it_stands() {
    let (_dir, store, _claims) = store();
    store.supersede("tern").expect("asked");
    store.supersede_unproved("tern").expect("asked unproved");
    settled();
    let proved = store.superseded("tern").expect("read");
    assert!(proved.is_some(), "the ask a proved name wrote is read");
    let again = asked_thrice(|| store.superseded("tern").ok(), &Some(proved));
    assert_eq!(again, 0, "the ask is kept from its first reading");
    let unproved = store.superseded_unproved("tern").expect("read");
    assert!(unproved.is_some(), "the ask an unproved name wrote is read");
    let again = asked_thrice(|| store.superseded_unproved("tern").ok(), &Some(unproved));
    assert_eq!(again, 0, "and so is the unproved one");
}

#[test]
fn a_machines_endings_are_opened_once_while_they_stand() {
    let (_dir, store, _claims) = store();
    store.mark_ended("tern", 5).expect("ended");
    settled();
    let endings = asked_thrice(|| store.endings("tern", 0), &1);
    assert_eq!(endings, 1, "the file of its endings");
}

#[test]
fn a_machines_tally_is_opened_once_while_it_stands() {
    let (_dir, store, _claims) = store();
    let tally = Tally {
        since: 7,
        ..Tally::default()
    };
    store.put_tally("tern", &tally).expect("kept");
    settled();
    let read = asked_thrice(|| store.tally("tern"), &Some(tally));
    assert_eq!(read, 1, "the file of its tally");
}

#[test]
fn the_carries_a_machine_told_are_opened_once_while_they_stand() {
    let (_dir, store, _claims) = store();
    let told = vec![json!({"quest": "QEST-20261216-KEPT01"})];
    store.put_told_carries("tern", &told).expect("kept");
    settled();
    let read = asked_thrice(|| store.told_carries_of("tern").ok(), &Some(told));
    assert_eq!(read, 1, "the file of its carries");
}

#[test]
fn the_names_a_way_in_keeps_are_opened_once_while_they_stand() {
    let (_dir, store, _claims) = store();
    store.keep_named_over("ssh tern", "tern").expect("kept");
    settled();
    let names = Some(vec!["tern".to_owned()]);
    let read = asked_thrice(|| store.reached_over("ssh tern").ok(), &names);
    assert_eq!(read, 1, "the way's file, asked for by its way");
    let kept = asked_thrice(|| store.way_kept("tern").ok(), &Some(true));
    assert_eq!(kept, 0, "and no more where every way is asked");
}

// A file past the longest kept would hold the node's memory to
// whatever a hand wrote there.
#[test]
fn a_file_past_the_longest_kept_is_opened_at_each_ask_and_a_short_one_once() {
    let (_dir, store, _claims) = store();
    let long = "x".repeat(40_000);
    let told = vec![json!({ "quest": long })];
    store.put_told_carries("tern", &told).expect("kept");
    store.mark_linked("tern", 7).expect("marked");
    settled();
    let long = asked_thrice(|| store.told_carries_of("tern").ok(), &Some(told));
    assert_eq!(long, 3, "a file of forty thousand bytes is never kept");
    let short = asked_thrice(|| mark(&store), &Some(7));
    assert_eq!(short, 1, "the short one beside it is");
}

// As many files as are kept at the most, and one more.
#[test]
fn a_file_past_the_most_kept_empties_the_keeping_and_is_kept_itself() {
    let (_dir, store, claims) = store();
    for one in 0..=4_096 {
        fs::write(claims.join(format!("m{one}.linked")), "7").expect("a mark");
    }
    settled();
    for one in 0..=4_096 {
        let read = store.linked_until(&format!("m{one}"));
        assert_eq!(read, Some(7), "each mark is read");
    }
    let last = asked_thrice(|| store.linked_until("m4096"), &Some(7));
    assert_eq!(last, 0, "the one past the most is kept");
    let first = asked_thrice(|| store.linked_until("m0"), &Some(7));
    assert_eq!(first, 1, "one kept before it is read once more");
}
