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

// A build put back meets a book a newer one wrote. A reader that
// knows nothing of the word passes over its line alone, as it does
// any line it can't read as a start or as a line it knows, and
// holds every line beside it; and no reader of the book's starts
// takes the word for one: it names no starter, no title and no
// sprout of the hold, is no newest start of it and lists none.
#[test]
fn pin_a_word_of_an_arrival_is_passed_over_by_each_reader_of_the_books_starts() {
    let (dir, starts) = book();
    let file = dir.path().join("starts.jsonl");
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    appended(&file, &word("h-minted", "s-arriving", "skiff", NOW + 1));
    let naming = json!({"names": {"machine": LIVE.0, "held": LIVE.1, "session": "s-1"}});
    appended(&file, &naming);
    started(&starts, persons("Nets Dried", NOW + 2), "kestrel", "h-2");
    let again = Starts::at(file);
    assert_eq!(
        said_of(&again, LIVE.0, LIVE.1),
        ospreys_words(),
        "the start above the word is read"
    );
    let named = again.started(LIVE.1, LIVE.0).map(|start| start.session);
    assert_eq!(
        named,
        Some(vec!["s-1".to_owned()]),
        "the naming below it is read onto that start"
    );
    assert_eq!(
        said_of(&again, "kestrel", "h-2")[1].as_deref(),
        Some("Nets Dried"),
        "and the start below it"
    );
    assert_eq!(
        within(&again),
        [Some(LIVE.1.to_owned()), Some("h-2".to_owned())],
        "the book holds those two starts and no third for the word"
    );
    assert_eq!(
        said_of(&again, "tern", "h-minted"),
        NOTHING,
        "the hold the word names has no starter, title, asker or sprout by it"
    );
    assert_eq!(
        (
            again.started("h-minted", "tern"),
            again.landed_on("h-minted")
        ),
        (None, None),
        "and is the newest start of nothing, landed nowhere"
    );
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
