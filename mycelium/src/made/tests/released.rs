//! What a realm's book says was last released at a place: the
//! machine a release named, and none where a make stands at the
//! place, where a line cut short may hide one there, where the
//! book keeps no line of it, and where the line is another realm's.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use serde_json::json;

use super::{cut_short, made_at};
use crate::made::{Book, Made};

/// The machine `book` says was released at `place`, none where it
/// says none was or can't say the place's make is.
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

/// The line of `made`'s making, to the end of the first `until` it
/// holds.
fn cut_after(made: &Made, until: &str) -> String {
    let whole = serde_json::to_string(&json!({ "at": made.until, "made": made })).expect("a line");
    let cut = whole.find(until).expect("the line holds it") + until.len();
    whole
        .get(..cut)
        .expect("the cut falls between two characters")
        .to_owned()
}

/// Writes `made` to `book` cut short straight after the first
/// `until` its line holds, on a line of its own.
fn made_cut_short(book: &Book, made: &Made, until: &str) {
    cut_short(&book.path, &cut_after(made, until));
}

/// Writes `made` to `book` cut short straight after the first
/// `until` its line holds and ends no line, as a crash leaves one:
/// what the book keeps next runs on from it.
fn made_cut_short_run_on(book: &Book, made: &Made, until: &str) {
    OpenOptions::new()
        .append(true)
        .open(&book.path)
        .expect("the book opens")
        .write_all(cut_after(made, until).as_bytes())
        .expect("a line cut short is written");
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

// The doubt of a make cut short is of its place, whatever its
// machine does elsewhere: the same name made whole at another
// place since hides the make cut short no less.
#[test]
fn a_make_cut_short_at_the_place_is_doubted_though_its_machine_is_made_whole_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    made_cut_short_run_on(&book, &made_at("gull", "tern-place", now), "\"tern-place\"");
    book.made(&made_at("gull", "gull-place", now))
        .expect("the make elsewhere is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "the make cut short may stand at the place still"
    );
}

// A make cut short before its place may be at any, so its
// machine's release at another place ends no doubt of this one.
#[test]
fn a_make_cut_short_before_its_place_is_doubted_though_its_machine_is_released_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    let elsewhere = made_at("gull", "gull-place", now);
    book.made(&elsewhere).expect("the make elsewhere is kept");
    made_cut_short(&book, &made_at("gull", "tern-place", now), "\"gull\",\"pl");
    book.released(&elsewhere, "its time is up")
        .expect("the release elsewhere is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "the make cut short may have been at the place, and no release there is kept"
    );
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
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "cut short at the place it is doubted, beside the one cut short elsewhere"
    );
    book.released(&wren, "its time is up")
        .expect("its release is kept");
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("wren"),
        "released whole where it was made, its doubt is over"
    );
}

// A crash ends no line, so the book keeps its next line straight
// after the make cut short: that make is judged all the same, and
// before the line that runs on from it.
#[test]
fn a_make_cut_short_is_judged_before_the_line_that_runs_on_from_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    let gull = made_at("gull", "tern-place", now);
    made_cut_short_run_on(&book, &gull, "\"tern-place\"");
    book.made(&made_at("wren", "wren-place", now))
        .expect("a make elsewhere is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "a whole line that runs on from a make cut short hides it no less"
    );

    made_cut_short_run_on(&book, &gull, "\"tern-place\"");
    book.released(&gull, "its time is up")
        .expect("its release is kept");
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("gull"),
        "its release there, run on from a make of it cut short, ends the doubt of both"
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
