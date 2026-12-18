//! The word the book keeps of a carried session's arrival from the
//! moment its hold's id is made, on a line of its own: that every
//! reader of the book's starts passes over it, that a file written
//! again still says it, and what lets one go.

use serde_json::{Value, json};

use super::*;

/// The line a node lays as it makes the id `held` of the hold the
/// arrival of `session` begins in on tern, relayed there by `from`,
/// at `at`.
fn word(held: &str, session: &str, from: &str, at: i64) -> Value {
    json!({"arriving": {"machine": "tern", "held": held, "session": session,
                        "relayed_from": from, "at": at}})
}

/// Appends `line` to the book's `file`, as a node appends one.
fn appended(file: &std::path::Path, line: &Value) {
    use std::io::Write;
    let mut book = (std::fs::OpenOptions::new().create(true).append(true))
        .open(file)
        .expect("the book opens");
    writeln!(book, "{line}").expect("the line is appended");
}

/// The lines of the book's `file` that each say a word of an
/// arrival, in the file's order.
fn words(file: &std::path::Path) -> Vec<Value> {
    let book = std::fs::read_to_string(file).expect("the book");
    (book.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line.get("arriving").is_some())
        .collect()
}

/// Has `starts` write its file whole, by keeping one start more
/// once the file counts as grown past its most.
fn written_whole(starts: &Starts) {
    starts.lock().written = WRITTEN_MOST;
    started(starts, asked(By::Person, LATER), "kestrel", "h-more");
}

// The book's file is written again from what the book holds, and
// the word is no start: a file written whole that dropped it would
// leave a node begun again after it with no time the arrival's
// start was asked at.
#[test]
fn a_book_written_again_still_says_the_word_of_an_arrival() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("starts.jsonl");
    let laid = word("h-minted", "s-arriving", "skiff", NOW);
    appended(&file, &laid);
    let starts = Starts::at(file.clone());
    written_whole(&starts);
    assert_eq!(
        words(&file),
        [laid],
        "the file written whole says the word as it was laid"
    );
    let book = std::fs::read_to_string(&file).expect("the book");
    assert_eq!(book.lines().count(), 2, "beside the one start kept: {book}");
}

// What lets a word go where no start's line ever follows it: a
// newer word of the same session relayed by the same machine,
// which alone is read; a day having passed between it and the
// newest word laid, since no carry is asked after for longer; and
// more than 1,024 words laid after it, so asks without end fill no
// book.
#[test]
fn a_word_is_let_go_for_a_newer_of_its_arrival_a_day_on_and_past_the_most() {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("starts.jsonl");
    let kept = [
        word("h-newer", "s-twice", "skiff", NOW - HOUR),
        word("h-other", "s-twice", "kestrel", NOW - HOUR),
        word("h-today", "s-today", "skiff", NOW),
    ];
    for line in [
        word("h-old", "s-long-ago", "skiff", NOW - DAY - 1),
        word("h-older", "s-twice", "skiff", NOW - 2 * HOUR),
    ]
    .iter()
    .chain(&kept)
    {
        appended(&file, line);
    }
    let starts = Starts::at(file.clone());
    written_whole(&starts);
    assert_eq!(
        words(&file),
        kept,
        "the word over a day older than the newest is gone, and the older of two of one \
         session relayed by one machine; one relayed by another machine stays"
    );
    let many: Vec<Value> = (0..1100)
        .map(|one| word(&format!("h-{one}"), &format!("s-{one}"), "skiff", NOW))
        .collect();
    std::fs::remove_file(&file).expect("the book is emptied");
    for line in &many {
        appended(&file, line);
    }
    let starts = Starts::at(file.clone());
    written_whole(&starts);
    assert_eq!(
        words(&file),
        many[1100 - 1024..],
        "the newest 1,024 words are kept, in the order they were laid"
    );
}
