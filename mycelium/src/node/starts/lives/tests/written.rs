//! The book's file written again and read back: what is held past
//! the bound is written and read with the rest, and what was let go
//! leaves the file.

use super::*;

// The book's file is written again from what the book holds, so
// what it holds past its bound is written too: a node started
// again after it still says who asked for a living cell.
#[test]
fn a_book_written_again_keeps_what_it_holds_past_its_bound() {
    let (dir, starts) = book();
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    crowded(&starts);
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let file = dir.path().join("starts.jsonl");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert_eq!(
        written.lines().count(),
        KEPT_MOST + 2,
        "the bound, and the two starts held past it"
    );
    let again = Starts::at(file);
    assert_eq!(said_of(&again, LIVE.0, LIVE.1), ospreys_words());
}

// A node started again from a file written whole holds within its
// bound what it held, however many starts are held past it: an
// agent's start that counts within the hour is let go by no older
// line read after it, and the person's later start of its hold, held
// past the bound, un-names it still, for each of two such holds.
#[test]
fn a_book_read_back_holds_within_its_bound_what_it_held() {
    let (dir, starts) = book();
    crowds(&starts, 0..2 * KEPT_MOST + 8, NOW);
    started(&starts, ospreys(LATER), "kestrel", "h-counted");
    started(&starts, ospreys(LATER), LIVE.0, LIVE.1);
    started(&starts, persons("Nets Dried", LATER), LIVE.0, LIVE.1);
    started(&starts, ospreys(LATER), "skiff", "h-second");
    started(&starts, persons("Nets Sold", LATER), "skiff", "h-second");
    crowds(&starts, 3 * KEPT_MOST..4 * KEPT_MOST, LATER);
    assert!(past(&starts).len() > KEPT_MOST, "over a bound held past it");
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let again = Starts::at(dir.path().join("starts.jsonl"));
    assert_eq!(within(&again), within(&starts), "the same within the bound");
    assert_eq!(past(&again), past(&starts), "and past it");
    for (hold, title) in [(LIVE, "Nets Dried"), (("skiff", "h-second"), "Nets Sold")] {
        assert_eq!(
            said_of(&again, hold.0, hold.1),
            [None, Some(title.to_owned()), None, None],
            "the person's start read as the newest of its hold"
        );
    }
}

// A file written again within the hour a node settles in holds every
// start read back, those of holds long dead too. Once the hour has
// let those go it is written again at the next start kept, and not
// only once it has doubled, or a node started again often would
// write its dead back for ever.
#[test]
fn a_file_written_while_the_node_settles_is_written_again_after() {
    let (dir, starts) = book();
    let file = dir.path().join("starts.jsonl");
    // As a file over its most stands, far from having doubled.
    let stands_over = || {
        let mut book = starts.lock();
        book.written = WRITTEN_MOST + 1;
        book.whole = WRITTEN_MOST;
    };
    started(&starts, ospreys(NOW), LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW - 2 * DAY), GONE.0, GONE.1);
    // Its day ends between the hour's end and the judgement after.
    let late = ospreys(LATER + HOUR - DAY + 1);
    started(&starts, late, "tern", "h-late");
    crowded(&starts);
    lives(&starts, &[LIVE], LATER);
    starts.lock().written = WRITTEN_MOST;
    started(&starts, asked(By::Person, LATER), "kestrel", "h-more");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(written.contains(GONE.1), "written back while it settles");
    stands_over();
    lives(&starts, &[LIVE], LATER + HOUR);
    let last = asked(By::Person, LATER + HOUR);
    started(&starts, last, "kestrel", "h-last");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(
        written.contains(LIVE.1),
        "the living hold's start is written"
    );
    assert!(!written.contains(GONE.1), "and the dead hold's no more");
    // A hold that dies later waits for the file to double, or every
    // day's dead would cost a whole writing.
    stands_over();
    lives(&starts, &[LIVE], LATER + 2 * HOUR);
    assert_eq!(said_of(&starts, "tern", "h-late"), NOTHING, "let go since");
    let after = asked(By::Person, LATER + 2 * HOUR);
    started(&starts, after, "kestrel", "h-after");
    let written = std::fs::read_to_string(&file).expect("the book");
    assert!(
        written.contains("h-late"),
        "yet the file isn't written again"
    );
}

// Nor does the first judgement past the hour write the file early
// where it lets nothing go: an older start of a living hold, which
// a writing leaves out, stands in the file still.
#[test]
fn a_judgement_that_lets_nothing_go_writes_no_file_again() {
    let (dir, starts) = book();
    let cut = persons("Nets Cut", NOW);
    started(&starts, cut, LIVE.0, LIVE.1);
    started(&starts, ospreys(NOW + 1), LIVE.0, LIVE.1);
    crowded(&starts);
    lives(&starts, &[LIVE], LATER);
    {
        let mut book = starts.lock();
        book.written = WRITTEN_MOST + 1;
        book.whole = WRITTEN_MOST;
    }
    lives(&starts, &[LIVE], LATER + HOUR);
    started(
        &starts,
        asked(By::Person, LATER + HOUR),
        "kestrel",
        "h-last",
    );
    assert_eq!(said_of(&starts, LIVE.0, LIVE.1), ospreys_words());
    let written = std::fs::read_to_string(dir.path().join("starts.jsonl"));
    let written = written.expect("the book");
    assert!(written.contains("Nets Cut"), "the file stands as it was");
}
