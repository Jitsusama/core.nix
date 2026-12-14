//! What a realm's book says was last released at a place: the
//! machine a release named, and none where a make stands at the
//! place, where a line cut short may hide one there, where the
//! book keeps no line of it, and where the line is another realm's.

use std::path::Path;

use serde_json::json;

use super::{cut_short, made_at};
use crate::made::{Book, Made};

/// The machine `book` says was released at `place`, none where its
/// newest line of the place is no release.
fn released_at(book: &Book, place: &str) -> Option<String> {
    book.released_at(place).expect("the book reads")
}

/// The work realm's book in `dir`, with tern made at `tern-place`
/// and released since.
fn book_with_tern_released(dir: &Path) -> Book {
    let book = Book::at(dir.join("made.jsonl")).of_realm("work");
    let tern = made_at("tern", "tern-place", jiff::Timestamp::now());
    book.made(&tern).expect("its making is kept");
    book.released(&tern, "its time is up")
        .expect("its release is kept");
    book
}

/// Writes `made` to `book` cut short straight after the first
/// `until` its line holds, as a crash leaves a line.
fn made_cut_short(book: &Book, made: &Made, until: &str) {
    let whole = serde_json::to_string(&json!({ "at": made.until, "made": made })).expect("a line");
    let cut = whole.find(until).expect("the line holds it") + until.len();
    cut_short(&book.path, &whole[..cut]);
}

// A crash can cut a make's line short, and the book then doubts a
// make where that line may have been of one: a release read under
// such a doubt doesn't say the place's make is released.
#[test]
fn a_make_cut_short_that_may_be_at_the_place_says_none_released() {
    for (until, why) in [
        ("\"tern-place\"", "a make cut short names the place"),
        (
            "\"gull\",\"pl",
            "one cut short before its place may be there",
        ),
        ("\"made\":{", "one cut short before its machine may be any"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = book_with_tern_released(dir.path());
        let gull = made_at("gull", "tern-place", jiff::Timestamp::now());
        made_cut_short(&book, &gull, until);
        assert_eq!(released_at(&book, "tern-place"), None, "{why}");
    }
}

// A place is made at again while the older make there is still
// being let go, so the older one's release can be written under a
// make that stands.
#[test]
fn a_make_standing_at_the_place_under_an_older_ones_release_says_none_released() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    let tern = made_at("tern", "tern-place", jiff::Timestamp::now());
    let gull = made_at("gull", "tern-place", jiff::Timestamp::now());
    book.made(&tern).expect("the older make is kept");
    book.made(&gull).expect("the newer make is kept");
    book.released(&tern, "its time is up")
        .expect("the older one's release is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "gull stands at the place, whatever was released under it"
    );

    book.released(&gull, "its time is up")
        .expect("the newer one's release is kept");
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("gull"),
        "none stands there now, and gull's release is the newest"
    );
}

// The doubt of a make cut short is of its own place, and ends with
// its release where it was made.
#[test]
fn a_make_cut_short_elsewhere_or_released_since_leaves_the_place_released() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let elsewhere = made_at("gull", "gull-place", jiff::Timestamp::now());
    made_cut_short(&book, &elsewhere, "\"gull-place\"");
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("tern"),
        "a make cut short at another place doubts none at this one"
    );

    let wren = made_at("wren", "tern-place", jiff::Timestamp::now());
    made_cut_short(&book, &wren, "\"tern-place\"");
    book.released(&wren, "its time is up")
        .expect("its release is kept");
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("wren"),
        "released whole where it was made, its doubt is over"
    );
}

// Only a make of this realm's at the place takes the place's
// release: one at another place, another realm's at the place and
// one whose line names no realm leave it.
#[test]
fn a_make_elsewhere_or_not_this_realms_since_the_release_leaves_it_released() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    work.made(&made_at("wren", "wren-place", now))
        .expect("a make at another place is kept");
    Book::at(dir.path().join("made.jsonl"))
        .of_realm("home")
        .made(&made_at("gull", "tern-place", now))
        .expect("another realm's make at the place is kept");
    Book::at(dir.path().join("made.jsonl"))
        .made(&made_at("skua", "tern-place", now))
        .expect("a make that names no realm is kept");

    assert_eq!(
        released_at(&work, "tern-place").as_deref(),
        Some("tern"),
        "none of the three is a make of work's at the place"
    );
}

#[test]
fn a_place_whose_newest_line_is_a_release_says_the_machine_released_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let unwritten = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    assert_eq!(
        released_at(&unwritten, "tern-place"),
        None,
        "no book says nothing was released"
    );

    let book = book_with_tern_released(dir.path());

    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("tern"),
        "the release is the place's newest line"
    );
    assert_eq!(
        released_at(&book, "wren-place"),
        None,
        "a place the book keeps no line of has none released"
    );
}

#[test]
fn a_place_made_at_again_since_its_release_says_none_released() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("tern"),
        "released, and nothing made there since"
    );

    let gull = made_at("gull", "tern-place", jiff::Timestamp::now());
    book.made(&gull).expect("the newer make is kept");

    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "a make stands at the place, so its newest line is no release"
    );
}

#[test]
fn a_release_another_realms_book_wrote_is_none_of_this_realms() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = book_with_tern_released(dir.path());
    let home = Book::at(dir.path().join("made.jsonl")).of_realm("home");

    assert_eq!(
        released_at(&work, "tern-place").as_deref(),
        Some("tern"),
        "the realm that released it reads its release"
    );
    assert_eq!(
        released_at(&home, "tern-place"),
        None,
        "and a realm that shares the file reads none of it"
    );
}
