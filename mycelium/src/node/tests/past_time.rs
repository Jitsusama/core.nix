//! A make the book holds from before the node started, under a name
//! the node links, whose time is up as the start reads the book:
//! the start lets it go and says as why what it read, that the
//! make's time was up as it found it in its book, and the book
//! keeps that why where the start's write lands.
//! `copies_ended.rs` holds the like of a make under the name of the
//! machine that keeps copies.
//!
//! The row of our own review of the change that mended those words
//! for a make under that name (10 December 2026): this start still
//! said the make's node had been down as its time ran out, which it
//! never read.
//!
//! Not run here: any way a make came to be past its time, which
//! the book shows a start no differently; what the start after says
//! of a make the book couldn't be written to let go; and a book
//! that can't be read. Where the account that runs these writes a
//! file whatever its mode, the case of a book that can't be written
//! says so and holds nothing.

use super::made_as_copies::{LENDER, book_in};
use super::*;

/// What a start gives as why of a make whose time was up.
const AS_FOUND: &str = "its time was up as this node found it in its book";

/// A provider the node these cases start is told nothing of.
const UNASKED: &str = "/usr/bin/lent-once";

/// A book in `dir` that holds each of `makes`: the provider that
/// made a machine, its name and how long past its time it is.
fn book_of(dir: &Path, makes: &[(&str, &str, jiff::SignedDuration)]) -> Book {
    let book = book_in(dir);
    for (provider, machine, past) in makes {
        book.made(&made_by(provider, machine, jiff::Timestamp::now() - *past))
            .expect("the make is kept");
    }
    book
}

/// A book in `dir` that holds osprey alone, made by the provider the
/// node asks, a minute past its time.
fn book_of_osprey(dir: &Path) -> Book {
    book_of(
        dir,
        &[(LENDER, "osprey", jiff::SignedDuration::from_mins(1))],
    )
}

/// Starts over `book` as a node that asks [`LENDER`] alone, told of
/// no machine that keeps copies, does.
fn started_over(book: &Book) {
    let (to_dial, _dialled) = mpsc::unbounded_channel();
    redial_standing(book, &[LENDER.to_owned()], &Memory::default(), &to_dial);
}

/// Each release the book in `dir` holds, whole, in the book's order.
pub(super) fn released_in(dir: &Path) -> Vec<Value> {
    let kept = fs::read_to_string(dir.join("made.jsonl")).expect("the book reads");
    kept.lines()
        .map(|line| serde_json::from_str::<Value>(line).expect("a record"))
        .filter_map(|line| line.get("released").cloned())
        .collect()
}

#[test]
fn a_start_says_of_each_make_past_its_time_what_it_read_and_not_that_its_node_was_down() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // A minute past its time is inside the ten the node's look gives
    // what keeps a make to let it go; an hour is past them. Kite's
    // provider is one the node asks no more: a start reads a make's
    // provider only where its time isn't up.
    let book = book_of(
        dir.path(),
        &[
            (LENDER, "osprey", jiff::SignedDuration::from_mins(1)),
            (LENDER, "heron", jiff::SignedDuration::from_hours(1)),
            (UNASKED, "kite", jiff::SignedDuration::from_hours(1)),
        ],
    );

    started_over(&book);

    let said = crate::lines::said();
    let mut let_go: Vec<&str> = said
        .iter()
        .map(String::as_str)
        .filter(|line| line.contains("was let go"))
        .collect();
    let_go.sort_unstable();
    assert_eq!(
        let_go,
        [
            format!("heron was let go: {AS_FOUND}"),
            format!("kite was let go: {AS_FOUND}"),
            format!("osprey was let go: {AS_FOUND}")
        ],
        "one line of each letting go, whole: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("node was down")),
        "and no line says a node was down: {said:?}"
    );
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "and none of them stands in the book after"
    );
}

#[test]
fn the_book_keeps_one_release_of_a_make_past_its_time_whose_why_is_what_the_start_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_osprey(dir.path());

    started_over(&book);

    assert_eq!(
        released_in(dir.path()),
        [json!({"machine": "osprey", "place": "osprey-place", "why": AS_FOUND})],
        "every release the book holds, whole"
    );
}

#[test]
fn a_start_whose_book_cant_be_written_says_what_it_read_and_that_the_book_doesnt_say_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_osprey(dir.path());
    let kept = dir.path().join("made.jsonl");
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o400)).expect("made read-only");
    if fs::OpenOptions::new().append(true).open(&kept).is_ok() {
        println!("skipped: this user writes a file whatever its mode");
        return;
    }

    started_over(&book);

    let said = crate::lines::said();
    let let_go: Vec<&str> = said
        .iter()
        .map(String::as_str)
        .filter(|line| line.contains("was let go"))
        .collect();
    let [read, unbooked] = let_go.as_slice() else {
        panic!("two lines of the letting go: {said:?}");
    };
    assert_eq!(
        *read,
        format!("osprey was let go: {AS_FOUND}"),
        "the first is what the start read, said ahead of the book's write: {said:?}"
    );
    assert!(
        unbooked.starts_with("osprey was let go, but the book doesn't say so: "),
        "the second says the book doesn't say so: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("node was down")),
        "and no line says a node was down: {said:?}"
    );
    assert_eq!(
        (
            released_in(dir.path()),
            book.standing().expect("the book reads").made.len()
        ),
        (Vec::new(), 1),
        "the book holds no release, and the make stands in it still"
    );
}
