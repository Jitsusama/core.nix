//! What a place's newest line in a realm's book says was released
//! there: the machine a release named, and none where a make stands
//! at the place, where the book keeps no line of it, and where the
//! line is another realm's.

use std::path::Path;

use super::made_at;
use crate::made::Book;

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
