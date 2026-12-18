//! What a realm's book says was last released at a place: the
//! machine a release named, and none where a make stands at the
//! place, where a line cut short may hide one there, where the
//! book keeps no line of it, and where the line is another realm's.
//!
//! And the newest make of each name a realm's book keeps, released
//! or not: what a line sworn for a machine long let go is judged by.
//!
//! And that a release of a machine made beside the book, of which
//! it kept no make, lets that machine go for good.

use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use serde_json::json;

use super::{cut_short, made_at};
use crate::made::{Book, Made};

/// The machine `book` says was released at `place`, none where it
/// says none was or can't say whether a make stands at the place.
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

/// Takes the closing brace and the line's end off the newest line
/// `book` keeps, as a write cut short after the line's realm
/// leaves it: what the book keeps next runs on from it.
fn newest_line_cut_after_its_realm(book: &Book) {
    let whole = std::fs::read(&book.path).expect("the book reads");
    let cut = whole
        .strip_suffix(b"}\n")
        .expect("the book ends on a whole line");
    std::fs::write(&book.path, cut).expect("the line cut short is written");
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

// A line cut short before its machine may be any machine's make at
// the place, so no release kept after it says the place's make is
// released.
#[test]
fn a_line_cut_short_before_its_machine_doubts_the_place_through_a_release_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    made_cut_short(&book, &made_at("gull", "tern-place", now), "\"made\":{");
    let wren = made_at("wren", "tern-place", now);
    book.made(&wren).expect("a whole make there is kept");
    book.released(&wren, "its time is up")
        .expect("its release is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "the line cut short may be a make there that no release names"
    );
}

// A make cut short before its place may be at any: its machine
// made whole elsewhere ends no doubt of this place, and its
// machine's release at this place does.
#[test]
fn a_make_cut_short_before_its_place_is_doubted_till_its_machines_release_at_the_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    let gull = made_at("gull", "tern-place", now);
    made_cut_short(&book, &gull, "\"gull\",\"pl");
    book.made(&made_at("gull", "gull-place", now))
        .expect("the make elsewhere is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "the make cut short may be another of its name, at the place"
    );

    book.released(&gull, "its time is up")
        .expect("its release at the place is kept");
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("gull"),
        "released whole at the place, it is doubted there no more"
    );
}

// A release lets go what was kept before it alone: a make of the
// same machine cut short since, at the place or before it says
// which, is hidden no less.
#[test]
fn a_release_kept_before_a_make_of_its_machine_cut_short_at_the_place_ends_no_doubt_of_it() {
    for (until, why) in [
        (
            "\"tern-place\"",
            "tern made there again, its line cut short, may stand under its older release",
        ),
        (
            "\"tern\",\"pl",
            "tern made again, its line cut short before its place, may stand there too",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = book_with_tern_released(dir.path());
        let again = made_at("tern", "tern-place", jiff::Timestamp::now());
        made_cut_short(&book, &again, until);
        assert_eq!(released_at(&book, "tern-place"), None, "{why}");
    }
}

// Two crashes in a row leave two makes cut short run together, and
// each is judged alone: the one at the place is doubted whether it
// is the first or the second, and whether a whole line runs on from
// the two or they are the last the book keeps.
#[test]
fn two_makes_cut_short_run_together_are_each_judged() {
    let now = jiff::Timestamp::now();
    let elsewhere = (made_at("wren", "wren-place", now), "\"wren-place\"");
    let there = (made_at("gull", "tern-place", now), "\"tern-place\"");
    for (cuts, runs_on) in [
        ([&elsewhere, &there], true),
        ([&there, &elsewhere], true),
        ([&elsewhere, &there], false),
        ([&there, &elsewhere], false),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = book_with_tern_released(dir.path());
        for (made, until) in cuts {
            made_cut_short_run_on(&book, made, until);
        }
        if runs_on {
            book.made(&made_at("skua", "skua-place", now))
                .expect("a make elsewhere is kept");
        }
        assert_eq!(
            released_at(&book, "tern-place"),
            None,
            "the make cut short at the place may stand there, the other first: {}, a whole \
             line after the two: {runs_on}",
            cuts[0].1 == elsewhere.1
        );
    }
}

// A line that holds nothing is no line of a make: a blank one and
// one of blanks alone, kept since a release, leave the place
// released.
#[test]
fn a_line_that_holds_nothing_since_the_release_leaves_it_released() {
    for (nothing, why) in [("", "a blank line"), ("  \t", "a line of blanks alone")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let book = book_with_tern_released(dir.path());
        cut_short(&book.path, nothing);
        assert_eq!(
            released_at(&book, "tern-place").as_deref(),
            Some("tern"),
            "{why} hides no make"
        );
    }
}

// A make cut short at the place is its own machine's: another
// machine made whole there and released since ends no doubt of it.
#[test]
fn a_make_cut_short_at_the_place_is_doubted_though_another_is_made_and_released_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    made_cut_short(&book, &made_at("gull", "tern-place", now), "\"tern-place\"");
    let wren = made_at("wren", "tern-place", now);
    book.made(&wren).expect("a whole make there is kept");
    book.released(&wren, "its time is up")
        .expect("its release is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "gull's make cut short may stand there, and wren's release names wren alone"
    );
}

// This realm reads a release that says its realm alone, so one
// written with no realm ends no doubt of a make cut short here.
#[test]
fn a_make_cut_short_at_the_place_is_doubted_though_a_release_naming_no_realm_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = book_with_tern_released(dir.path());
    let gull = made_at("gull", "tern-place", jiff::Timestamp::now());
    made_cut_short(&work, &gull, "\"tern-place\"");
    Book::at(dir.path().join("made.jsonl"))
        .released(&gull, "its time is up")
        .expect("a release that names no realm is kept");
    assert_eq!(
        released_at(&work, "tern-place"),
        None,
        "the make cut short may be work's, and no release of work's names it"
    );
}

// A crash may take a line's end alone, so a make kept whole runs on
// into the line after it: it stands at its place all the same, till
// its release there.
#[test]
fn a_whole_make_that_lost_its_lines_end_alone_stands_at_its_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    let gull = made_at("gull", "tern-place", now);
    book.made(&gull).expect("its making is kept");
    let whole = std::fs::read(&book.path).expect("the book reads");
    let cut = whole.strip_suffix(b"\n").expect("the book ends a line");
    std::fs::write(&book.path, cut).expect("the line's end is taken");
    book.made(&made_at("wren", "wren-place", now))
        .expect("a make elsewhere is kept");
    assert_eq!(
        released_at(&book, "tern-place"),
        None,
        "gull stands at the place, its line run on into the next"
    );

    book.released(&gull, "its time is up")
        .expect("its release is kept");
    assert_eq!(
        released_at(&book, "tern-place").as_deref(),
        Some("gull"),
        "released there since, it stands no more"
    );
}

// A make cut short inside its place's text says no place whole, so
// it may be at any: it is doubted at the place it was made at and
// at another its machine was never at.
#[test]
fn a_make_cut_short_inside_its_places_text_is_doubted_at_any_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    let wren = made_at("wren", "wren-place", now);
    book.made(&wren).expect("a make elsewhere is kept");
    book.released(&wren, "its time is up")
        .expect("its release is kept");
    assert_eq!(
        released_at(&book, "wren-place").as_deref(),
        Some("wren"),
        "released, and nothing cut short yet"
    );

    made_cut_short(&book, &made_at("gull", "tern-place", now), "\"tern-pl");
    for place in ["tern-place", "wren-place"] {
        assert_eq!(
            released_at(&book, place),
            None,
            "the make cut short inside its place's text may be at {place}"
        );
    }
}

// A make cut short is judged whichever realm kept the line that
// runs on from it.
#[test]
fn a_make_cut_short_is_judged_though_another_realms_line_runs_on_from_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    made_cut_short_run_on(&work, &made_at("gull", "tern-place", now), "\"tern-place\"");
    Book::at(dir.path().join("made.jsonl"))
        .of_realm("home")
        .made(&made_at("skua", "skua-place", now))
        .expect("another realm's make is kept");
    assert_eq!(
        released_at(&work, "tern-place"),
        None,
        "the make cut short may be work's, whoever wrote next"
    );
}

// A make says its realm last, so one cut short after its realm
// says whose it is: another realm's is none of this realm's, and
// this realm's own is doubted.
#[test]
fn a_make_cut_short_after_its_realm_is_doubted_by_that_realm_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = book_with_tern_released(dir.path());
    let home = Book::at(dir.path().join("made.jsonl")).of_realm("home");
    let now = jiff::Timestamp::now();
    let elsewhere = made_at("wren", "wren-place", now);
    home.made(&made_at("gull", "tern-place", now))
        .expect("another realm's make at the place is kept");
    newest_line_cut_after_its_realm(&home);
    work.made(&elsewhere).expect("a make elsewhere is kept");
    assert_eq!(
        released_at(&work, "tern-place").as_deref(),
        Some("tern"),
        "a make cut short that says another realm is none of work's"
    );

    work.made(&made_at("skua", "tern-place", now))
        .expect("work's make at the place is kept");
    newest_line_cut_after_its_realm(&work);
    work.made(&elsewhere).expect("a make elsewhere is kept");
    assert_eq!(
        released_at(&work, "tern-place"),
        None,
        "one that says work's realm may stand at the place"
    );
}

// A make cut short before its realm may be this realm's, so it is
// doubted here; this realm reads no line of another's, so another
// realm's release of that machine at the place ends no doubt.
#[test]
fn a_make_cut_short_before_its_realm_is_doubted_though_another_realm_releases_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = book_with_tern_released(dir.path());
    let gull = made_at("gull", "tern-place", jiff::Timestamp::now());
    made_cut_short(&work, &gull, "\"tern-place\"");
    Book::at(dir.path().join("made.jsonl"))
        .of_realm("home")
        .released(&gull, "its time is up")
        .expect("another realm's release is kept");
    assert_eq!(
        released_at(&work, "tern-place"),
        None,
        "the make cut short may be work's, and work released none since"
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

/// Each name `book` says a newest make of, with that make's place,
/// in the order of the names.
fn newest_places(book: &Book) -> Vec<(String, String)> {
    let newest = book.newest_made().expect("the book reads");
    let placed = |(name, made): (String, Made)| (name, made.place);
    newest.into_iter().map(placed).collect()
}

/// `places` as [`newest_places`] says them.
fn placed(places: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(name, place): &(&str, &str)| ((*name).to_owned(), (*place).to_owned());
    places.iter().map(owned).collect()
}

// A machine long let go is still judged by what it was booked with,
// so a release takes no make from this reading, and of two makes of
// one name the later is the one said.
#[test]
fn the_newest_make_of_each_name_is_said_released_or_not() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    for place in ["gull-place", "gull-elsewhere"] {
        let gull = made_at("gull", place, now);
        book.made(&gull).expect("its making is kept");
    }

    assert_eq!(
        newest_places(&book),
        placed(&[("gull", "gull-elsewhere"), ("tern", "tern-place")]),
        "tern's released make is said still, and of gull's two the later"
    );
}

// Two realms' nodes on one machine keep one file, and a line kept
// before lines named a realm is no realm's: neither is a make this
// realm's node booked, however much newer.
#[test]
fn a_newer_make_of_another_realm_or_of_none_is_no_newest_make_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let work = book_with_tern_released(dir.path());
    let now = jiff::Timestamp::now();
    let home = Book::at(dir.path().join("made.jsonl")).of_realm("home");
    let homes = made_at("tern", "tern-at-home", now);
    home.made(&homes).expect("the other realm's make is kept");
    let unnamed = Book::at(dir.path().join("made.jsonl"));
    let nobodys = made_at("tern", "tern-of-no-realm", now);
    unnamed.made(&nobodys).expect("a make of no realm is kept");

    assert_eq!(
        newest_places(&work),
        placed(&[("tern", "tern-place")]),
        "the work realm reads its own make of tern alone"
    );
    assert_eq!(
        newest_places(&home),
        placed(&[("tern", "tern-at-home")]),
        "and the realm that shares the file reads its own"
    );
}

// A crash can cut the newest make's line short. It names no machine
// a node could have dialled whole, so the reading goes past it to
// the make of that name before it.
#[test]
fn a_newest_make_cut_short_leaves_the_make_before_it_the_newest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_with_tern_released(dir.path());
    let torn = made_at("tern", "tern-torn", jiff::Timestamp::now());
    made_cut_short(&book, &torn, "\"tern-torn\"");

    assert_eq!(
        newest_places(&book),
        placed(&[("tern", "tern-place")]),
        "the make cut short is read past"
    );
}

// A node that has made no machine has no book, which is no failed
// read: it says no make of any name.
#[test]
fn a_book_not_there_says_no_newest_make() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");

    assert_eq!(
        newest_places(&book),
        placed(&[]),
        "no book says no make, and no error"
    );
}

/// Writes into `book` a line of `realm`'s that `machine` was
/// released at `place` though the book kept no make of it, as the
/// release of a machine made beside the book is kept.
fn released_beside_by(book: &Book, realm: &str, machine: &str, place: &str) {
    let released = json!({ "machine": machine, "place": place, "why": "gone", "beside": true });
    let line = json!({ "at": jiff::Timestamp::now(), "realm": realm, "released": released });
    cut_short(&book.path, &line.to_string());
}

// The harm this stands against: a machine a links file names has
// no make in the node's book, so its release took no make out and
// the book let nothing go for good. 65 such machines kept their
// columns in 199 of one node's ledgers, more with each one ended.
#[test]
fn a_machine_made_beside_the_book_and_released_is_let_go_for_good() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    released_beside_by(&book, "work", "osprey", "osprey-place");
    released_beside_by(&book, "home", "wren", "wren-place");
    book.released(
        &made_at("kestrel", "kestrel-place", later),
        "never made here",
    )
    .expect("a release is kept");

    let let_go = || book.standing().expect("the book reads").let_go;
    assert_eq!(
        let_go(),
        BTreeSet::from(["osprey".to_owned()]),
        "the one this realm's line says was made beside the book: not another realm's, \
         and not one whose release says no such thing"
    );
    assert_eq!(
        released_at(&book, "osprey-place"),
        Some("osprey".to_owned()),
        "and its place reads released, so the word said once more is known"
    );

    book.made(&made_at("osprey", "osprey-again", later))
        .expect("a make is kept");
    assert!(
        let_go().is_empty(),
        "a make of its name since stands, so the name is let go no longer"
    );
}
