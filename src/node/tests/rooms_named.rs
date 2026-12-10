//! The tests of which rooms the answer to the person's stop of
//! agents' starts names, and of what the log says where it can't
//! name one, beside the tests of the stop itself in
//! `rooms_stopped.rs`, whose node and links these lean on.
//!
//! The answer is how the person reads which rooms their stop
//! reached. These hold what the cases beside left unheld: a room
//! that said its starts are allowed still, the order of the names,
//! a room released while kept, which of the book's makes are named,
//! and the book read only while a stop stands.

use super::carried::carried;
use super::rooms_stopped::{
    answered, asked_and_answers, carries, lists, made_here, persons, stand, starts,
    stopped_with_ours, works_here, wren, wren_ended,
};
use super::*;

// A room asked to stop that says its starts are allowed still was
// reached and is not stopped: the list names it as not known
// stopped, with the word its answer ended in, so the person reads
// that agents there may start sessions.
#[tokio::test]
async fn the_list_names_a_room_that_said_its_starts_allowed_to_the_stop_as_not_known_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    asked_and_answers(&mut link, (0, "list"), "allowed").await;
    asked_and_answers(&mut link, (1, "stop"), "allowed").await;
    lists(&person, &wren_ended("untold", "allowed")).await;
}

/// A link to `machine` that says it carries what wren's does
/// ([`carries`]).
fn carries_as(machine: &str) -> Value {
    json!({"Carry": {"machine": machine, "reopens": true, "starts_of": true, "stops": true}})
}

// The rooms are named in the order of their names' bytes, whatever
// order they linked in: every capital before every small letter, so
// a reader that sorts as the node does finds each where it looks.
#[tokio::test]
async fn the_stops_answer_names_rooms_of_two_letter_cases_in_the_order_of_their_bytes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let _wren = carried(&shared, &carries()).await;
    let _finch = carried(&shared, &carries_as("finch")).await;
    let _capital = carried(&shared, &carries_as("Finch")).await;
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "Finch", "stands": "asking"},
            {"machine": "finch", "stands": "asking"},
            {"machine": "wren", "stands": "asking"},
        ]}}}),
    );
}

// A room the stop reached and stopped, let go from the book while
// it is out of reach, is kept as this node's still: the resume
// names it as stopped still, though no link will reach it again.
// What is done today, not what is owed: nothing lets such a word go.
#[tokio::test]
async fn the_list_names_a_room_released_while_the_stop_held_it_as_stopped_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let made = made_here(&shared, "wren");
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    lists(&person, &wren("stopped")).await;
    drop(link);
    (shared.book.released(&made, "its work ended")).expect("the release is booked");
    assert_eq!(starts(&person, "resume").await, stand(false));
    lists(&person, &wren("stopped-still")).await;
}

/// What the log says where the book of the machines skiff made
/// can't be read as the person's answer is made, as it opens.
const BOOK_UNREAD: &str = "the machines skiff made couldn't be read from its book, so the answer \
                           to the person's stop of agents' starts names, of those no link \
                           reaches, the ones the last read that read it named, none where \
                           none has read it since this node started: ";

/// Each line this thread's log holds of skiff's book unread.
fn said_book_unread() -> Vec<String> {
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(BOOK_UNREAD));
    said
}

/// Lays a folder where skiff's book of makes would be, so the book
/// can't be read.
fn book_unreadable(dir: &Path) {
    fs::create_dir(dir.join("made.jsonl")).expect("a folder where the book would be");
}

// Where the book can't be read the person is answered all the same,
// and the log is what says a room may be missing from the answer:
// it names why. Once the stop is resumed the book is read no more,
// so the log says no more of it.
#[tokio::test]
async fn a_book_of_makes_unread_is_said_in_the_log_while_the_stop_stands_and_not_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    book_unreadable(dir.path());
    assert_eq!(starts(&person, "stop").await, stand(true));
    let lines = said_book_unread();
    assert_eq!(lines.len(), 1, "said as the stop is answered: {lines:?}");
    assert!(
        !lines[0].ends_with(BOOK_UNREAD),
        "the line says why the book couldn't be read: {lines:?}"
    );
    assert_eq!(answered(&person, "resume").await, stand(false));
    assert_eq!(answered(&person, "list").await, stand(false));
    let lines = said_book_unread();
    assert_eq!(lines.len(), 1, "nothing more once it is resumed: {lines:?}");
}

// The book is read for the person's answer only while their stop
// stands: a node told no stop reads none of it, so one whose book
// can't be read answers as before and its log says nothing of it.
// The log read here is this thread's own, and the case above is
// what shows the node says its line on the thread that asks: this
// one is no proof alone.
#[tokio::test]
async fn a_book_of_makes_unread_is_never_read_where_no_stop_was_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    book_unreadable(dir.path());
    assert_eq!(answered(&person, "list").await, stand(false));
    assert_eq!(answered(&person, "resume").await, stand(false));
    let lines = said_book_unread();
    assert!(lines.is_empty(), "the book isn't read: {lines:?}");
}

// A make that names no asker is the person's own. It stands in the
// book as an agent's does, so it is named as one is.
#[tokio::test]
async fn the_list_names_a_room_the_person_made_themselves_that_no_link_reaches() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let own = made_by("/nowhere/lend", "wren", a_day_out());
    assert_eq!(own.asker, None, "a make that names no asker");
    shared.book.made(&own).expect("the make is booked");
    assert_eq!(starts(&person, "stop").await, stand(true));
    lists(&person, &wren_ended("untold", "unreached")).await;
}

// A make past its time stands in the book until it is booked let
// go, and its machine may be there still: it is named until then.
#[tokio::test]
async fn the_list_names_a_room_whose_make_is_past_its_time_and_not_yet_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let an_hour_ago = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
    let ended = made_by("/nowhere/lend", "wren", an_hour_ago);
    shared.book.made(&ended).expect("the make is booked");
    assert_eq!(starts(&person, "stop").await, stand(true));
    lists(&person, &wren_ended("untold", "unreached")).await;
}

// A book kept in one file by two realms' nodes holds both their
// makes: another realm's room is that realm's node's to stop, and
// isn't named here.
#[tokio::test]
async fn the_stops_answer_names_no_room_another_realm_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let home = Book::at(dir.path().join("made.jsonl")).of_realm("home");
    (home.made(&made_by("/nowhere/lend", "finch", a_day_out()))).expect("the make is booked");
    made_here(&shared, "wren");
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "wren", "stands": "untold", "ended": "unreached"},
        ]}}}),
    );
}

// A make kept before makes named their realm names none, and the
// book holds it apart from this realm's. It may be a room all the
// same, so it is named as the realm's own are.
#[tokio::test]
async fn the_stops_answer_names_a_room_whose_make_names_no_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let unnamed = Book::at(dir.path().join("made.jsonl"));
    (unnamed.made(&made_by("/nowhere/lend", "finch", a_day_out()))).expect("the make is booked");
    made_here(&shared, "wren");
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "finch", "stands": "untold", "ended": "unreached"},
            {"machine": "wren", "stands": "untold", "ended": "unreached"},
        ]}}}),
    );
}

/// The word the node's answer says where the rooms it names may be
/// fewer than the machines it made, or nothing where it says none.
async fn short(person: &Shared<Memory>, act: &str) -> Value {
    answered(person, act).await["Ok"]["Starts"]["rooms_short"].clone()
}

// Where the book can't be read, a room made here that no link
// reaches is left out, and until this word the answer read as whole:
// it says the names may be too few, and why in one word.
#[tokio::test]
async fn the_answer_says_its_rooms_may_be_too_few_where_the_book_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    book_unreadable(dir.path());
    assert_eq!(short(&person, "stop").await, json!("book-unread"));
    assert_eq!(short(&person, "list").await, json!("book-unread"));
    // Once the book reads, the names are whole and nothing is said.
    fs::remove_dir(dir.path().join("made.jsonl")).expect("the folder is taken away");
    assert_eq!(short(&person, "list").await, Value::Null);
}

/// What the log says where a line of skiff's book was passed over
/// as the person's answer is made, as it opens.
const BOOK_TORN: &str = "the machines skiff made are read from a book with lines that \
                         couldn't be read, 1 of them, so the answer to the person's stop of \
                         agents' starts names each make it could read, and maybe fewer than \
                         skiff made";

// A line cut short by a crash may hide a make: the makes the book
// can say are named, the answer says they may be too few, and the
// log says so once however often the person asks.
#[tokio::test]
async fn the_answer_says_its_rooms_may_be_too_few_where_a_line_of_the_book_is_torn() {
    use std::io::Write as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "wren");
    let mut book = (fs::OpenOptions::new().append(true))
        .open(dir.path().join("made.jsonl"))
        .expect("the book is opened");
    book.write_all(b"{\"at\": \"cut sh\n")
        .expect("a line cut short");
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "wren", "stands": "untold", "ended": "unreached"},
        ], "rooms_short": "book-torn"}}}),
    );
    assert_eq!(short(&person, "list").await, json!("book-torn"));
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(BOOK_TORN));
    assert_eq!(said.len(), 1, "said once for the two answers: {said:?}");
}

// The log says the book unread once a cause, however often the
// person asks, and again once it has read whole between: an ask is
// the person's to make as often as they like, and each said a line.
#[tokio::test]
async fn a_book_of_makes_unread_is_said_in_the_log_once_till_it_reads_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    book_unreadable(dir.path());
    for act in ["stop", "list", "list"] {
        assert_eq!(starts(&person, act).await, stand(true));
    }
    let lines = said_book_unread();
    assert_eq!(lines.len(), 1, "said once for the three: {lines:?}");
    fs::remove_dir(dir.path().join("made.jsonl")).expect("the folder is taken away");
    assert_eq!(answered(&person, "list").await, stand(true));
    book_unreadable(dir.path());
    assert_eq!(starts(&person, "list").await, stand(true));
    let lines = said_book_unread();
    assert_eq!(lines.len(), 2, "said again once it read between: {lines:?}");
}

/// A pipe where skiff's book of makes would be, so a read of the
/// book waits on it until it is let through. Dropped, it lets each
/// read through, so no read outlives the case that laid it.
struct Stalled(PathBuf);

impl Stalled {
    /// Lays the pipe in `dir`.
    fn laid(dir: &Path) -> Self {
        let pipe = dir.join("made.jsonl");
        let made = (std::process::Command::new("mkfifo").arg(&pipe))
            .status()
            .expect("mkfifo ran");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        Self(pipe)
    }

    /// Lets the read waiting on the pipe through with `lines` to
    /// read, and leaves the pipe where it is, so the next read
    /// waits on it as that one did.
    fn fed(&self, lines: &[u8]) {
        use std::io::Write as _;
        // Opened to write alone, which waits until a read has the
        // pipe open: the lines go to that read and to no other, and
        // it finds their end once this is closed.
        let mut pipe = (fs::OpenOptions::new().write(true))
            .open(&self.0)
            .expect("the pipe is opened");
        pipe.write_all(lines).expect("the lines are written");
    }
}

impl Drop for Stalled {
    fn drop(&mut self) {
        // Opened to read and to write, which waits on nothing and
        // lets a read waiting on the pipe open it; taken away, so a
        // later read finds no book; and closed, so the read that
        // opened it ends having read nothing.
        let held = fs::OpenOptions::new().read(true).write(true).open(&self.0);
        let _ = fs::remove_file(&self.0);
        drop(held);
    }
}

/// Each line this thread's log holds that has `words` in it.
fn said_with(words: &str) -> Vec<String> {
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(words));
    said
}

// A book on a disk that stalls must not hold the person's answer:
// it goes out once the time given the read is up, naming what the
// links reach and saying the names may be too few. While that read
// is out the next answer begins no read beside it and goes at once,
// so the person's asks gather no reads behind the disk. Once the
// read ends the book is read anew.
#[tokio::test]
async fn the_answer_is_held_no_longer_than_its_time_for_a_book_that_stalls() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let stalled = Stalled::laid(dir.path());
    let _wren = carried(&shared, &carries()).await;
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "wren", "stands": "asking"},
        ], "rooms_short": "book-slow"}}}),
    );
    let within = "weren't read from its book within 2 seconds";
    assert_eq!(said_with(within).len(), 1, "the log says the read is slow");
    // The read is out still: this answer begins none, and says so.
    let still = "are read from its book still, by a read begun at an earlier answer";
    assert_eq!(
        said_with(still).len(),
        0,
        "no answer has met a read out yet"
    );
    assert_eq!(short(&person, "list").await, json!("book-slow"));
    assert_eq!(said_with(still).len(), 1, "this answer met the read out");
    assert_eq!(
        said_with(within).len(),
        1,
        "and waited on no read of its own"
    );
    // The pipe is let through: the read ends, and the next reads
    // anew and finds the book whole, with nothing in it.
    drop(stalled);
    let until = tokio::time::Instant::now() + PATIENCE;
    while short(&person, "list").await != Value::Null {
        assert!(
            tokio::time::Instant::now() < until,
            "the book is read anew once the read that was out ends"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// A reader older than the node it asks must not fail the person's
// answer over a word it doesn't know: the answer is read whole and
// said again as given, a word of today's with it.
#[test]
fn an_answer_saying_its_rooms_too_few_by_a_word_of_tomorrow_is_read_whole() {
    for word in [
        json!("book-slow"),
        json!({"frozen": {"since": 7}}),
        json!("melted"),
    ] {
        let answer = json!({"Starts": {"stopped": true, "newest": [], "rooms_short": word}});
        let read: Response = serde_json::from_value(answer.clone()).expect("it is read whole");
        assert_eq!(
            serde_json::to_value(&read).expect("it is said again"),
            answer,
            "the word is said as it was given"
        );
    }
}

/// The rooms the node's answer names, or nothing where it names none.
async fn rooms(person: &Shared<Memory>, act: &str) -> Value {
    answered(person, act).await["Ok"]["Starts"]["rooms"].clone()
}

// A disk that stalls must hide no room the node already knew: where
// the book isn't read in its time the answer names what the last
// read that read it named, and says they may be too few.
#[tokio::test]
async fn a_book_that_stalls_names_the_rooms_its_last_read_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "wren");
    assert_eq!(
        rooms(&person, "stop").await,
        wren_ended("untold", "unreached")
    );
    fs::remove_file(dir.path().join("made.jsonl")).expect("the book is taken away");
    let _stalled = Stalled::laid(dir.path());
    let answer = answered(&person, "list").await;
    assert_eq!(answer["Ok"]["Starts"]["rooms_short"], json!("book-slow"));
    assert_eq!(
        answer["Ok"]["Starts"]["rooms"],
        wren_ended("untold", "unreached")
    );
}

// So does one whose book can't be read now and could before.
#[tokio::test]
async fn a_book_that_cant_be_read_names_the_rooms_its_last_read_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "wren");
    assert_eq!(
        rooms(&person, "stop").await,
        wren_ended("untold", "unreached")
    );
    fs::remove_file(dir.path().join("made.jsonl")).expect("the book is taken away");
    book_unreadable(dir.path());
    let answer = answered(&person, "list").await;
    assert_eq!(answer["Ok"]["Starts"]["rooms_short"], json!("book-unread"));
    assert_eq!(
        answer["Ok"]["Starts"]["rooms"],
        wren_ended("untold", "unreached")
    );
}

// A read that ends past the time its answer was held isn't thrown
// away: what it read is what the next answer names where the book
// stalls again, though no answer waited for it.
#[tokio::test]
async fn a_read_that_ends_past_its_time_keeps_what_it_read_for_the_next_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let stalled = Stalled::laid(dir.path());
    let answer = answered(&person, "stop").await;
    assert_eq!(answer["Ok"]["Starts"]["rooms_short"], json!("book-slow"));
    assert_eq!(answer["Ok"]["Starts"]["rooms"], Value::Null);
    // A make is written as a book keeps one, and the read that is
    // out is let through to read it.
    let apart = tempfile::tempdir().expect("a temporary folder");
    let kept = apart.path().join("made.jsonl");
    (Book::at(kept.clone()).made(&made_by("/nowhere/lend", "wren", a_day_out())))
        .expect("the make is booked");
    stalled.fed(&fs::read(&kept).expect("the make is read"));
    // Each ask from here meets that read out still, or begins one
    // that waits on the pipe as the first did: neither reads wren.
    let until = tokio::time::Instant::now() + PATIENCE;
    loop {
        let answer = answered(&person, "list").await;
        assert_eq!(answer["Ok"]["Starts"]["rooms_short"], json!("book-slow"));
        if answer["Ok"]["Starts"]["rooms"] == wren_ended("untold", "unreached") {
            break;
        }
        assert!(
            tokio::time::Instant::now() < until,
            "what the late read named is named: {answer}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Writes a line cut short at the end of skiff's book in `dir`.
fn torn(dir: &Path) {
    use std::io::Write as _;
    let mut book = (fs::OpenOptions::new().append(true).create(true))
        .open(dir.join("made.jsonl"))
        .expect("the book is opened");
    book.write_all(b"{\"at\": \"cut sh\n")
        .expect("a line cut short");
}

// The log says a torn book once a cause, and the count of its torn
// lines is no new cause: one more line torn between two asks says
// nothing more.
#[tokio::test]
async fn a_torn_book_whose_count_of_lines_moves_is_said_in_the_log_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "wren");
    torn(dir.path());
    assert_eq!(short(&person, "stop").await, json!("book-torn"));
    torn(dir.path());
    assert_eq!(short(&person, "list").await, json!("book-torn"));
    let said = said_with("are read from a book with lines that couldn't be read");
    assert_eq!(said.len(), 1, "said once, whatever its count: {said:?}");
    assert!(
        said[0].contains(", 1 of them,"),
        "as it first read: {said:?}"
    );
}

// What is done today, and no more than that: the log forgets what
// it said of the book only once the book has read whole, so a book
// unread, then torn, then unread again says it unread once. A torn
// read is a read, and the second failure is said nowhere.
#[tokio::test]
async fn a_book_unread_then_torn_then_unread_is_said_unread_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    book_unreadable(dir.path());
    assert_eq!(short(&person, "stop").await, json!("book-unread"));
    fs::remove_dir(dir.path().join("made.jsonl")).expect("the folder is taken away");
    torn(dir.path());
    assert_eq!(short(&person, "list").await, json!("book-torn"));
    fs::remove_file(dir.path().join("made.jsonl")).expect("the book is taken away");
    book_unreadable(dir.path());
    assert_eq!(short(&person, "list").await, json!("book-unread"));
    let said = said_with("couldn't be read from its book");
    assert_eq!(said.len(), 1, "said once for the two: {said:?}");
}

// A torn line hides no make the book could read beside it, one
// that names no realm among them.
#[tokio::test]
async fn a_torn_book_names_a_make_naming_no_realm_it_could_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let unnamed = Book::at(dir.path().join("made.jsonl"));
    (unnamed.made(&made_by("/nowhere/lend", "finch", a_day_out()))).expect("the make is booked");
    torn(dir.path());
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "finch", "stands": "untold", "ended": "unreached"},
        ], "rooms_short": "book-torn"}}}),
    );
}

// A book that holds a torn line and no make it could read names no
// room and says the names may be too few all the same.
#[tokio::test]
async fn a_torn_book_with_no_make_it_could_read_names_no_room_and_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    torn(dir.path());
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms_short": "book-torn"}}}),
    );
}

// While a read is out each ask is answered at once and the log says
// so once, however many ask; and a book that stalls again after it
// read whole is said slow again, as a new outage is.
#[tokio::test]
async fn a_book_that_stalls_again_after_it_read_whole_is_said_slow_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let within = "weren't read from its book within 2 seconds";
    let still = "are read from its book still, by a read begun at an earlier answer";
    let stalled = Stalled::laid(dir.path());
    assert_eq!(short(&person, "stop").await, json!("book-slow"));
    for _ in 0..3 {
        assert_eq!(short(&person, "list").await, json!("book-slow"));
    }
    assert_eq!(said_with(still).len(), 1, "said once for the three asks");
    assert_eq!(said_with(within).len(), 1, "and none of them began a read");
    drop(stalled);
    let until = tokio::time::Instant::now() + PATIENCE;
    while short(&person, "list").await != Value::Null {
        assert!(
            tokio::time::Instant::now() < until,
            "the book is read anew once the read that was out ends"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let _again = Stalled::laid(dir.path());
    assert_eq!(short(&person, "list").await, json!("book-slow"));
    assert_eq!(said_with(within).len(), 2, "a new outage is said again");
    for _ in 0..2 {
        assert_eq!(short(&person, "list").await, json!("book-slow"));
    }
    assert_eq!(said_with(still).len(), 2, "and its read out is said once");
}

// A node that has read its book at no time since it started names
// no room from it, and its log must not say that it names what a
// read named: the one sentence said holds for both.
#[tokio::test]
async fn a_book_no_read_has_read_since_the_node_started_is_said_to_name_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let _stalled = Stalled::laid(dir.path());
    assert_eq!(short(&person, "stop").await, json!("book-slow"));
    let said = said_with("weren't read from its book within 2 seconds");
    assert_eq!(said.len(), 1, "said as the stop is answered: {said:?}");
    assert!(
        said[0].contains("none where none has read it since this node started"),
        "the line holds for a node that has read none: {said:?}"
    );
}

/// Takes skiff's book in `dir` away to a file beside it, which is
/// named, and lays a pipe where it was.
fn set_aside(dir: &Path) -> (PathBuf, Stalled) {
    let aside = dir.join("aside.jsonl");
    fs::rename(dir.join("made.jsonl"), &aside).expect("the book is set aside");
    (aside, Stalled::laid(dir))
}

// What is named where the book isn't read is as old as the last
// read: a room made since is not among them until a read reads the
// book, which then names it.
#[tokio::test]
async fn a_room_made_since_the_last_read_is_named_only_once_the_book_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    made_here(&shared, "wren");
    assert_eq!(
        rooms(&person, "stop").await,
        wren_ended("untold", "unreached")
    );
    let (aside, stalled) = set_aside(dir.path());
    (Book::at(aside.clone()).made(&made_by("/nowhere/lend", "finch", a_day_out())))
        .expect("the make is booked");
    let answer = answered(&person, "list").await;
    assert_eq!(answer["Ok"]["Starts"]["rooms_short"], json!("book-slow"));
    assert_eq!(
        answer["Ok"]["Starts"]["rooms"],
        wren_ended("untold", "unreached")
    );
    // The pipe is let through and the book put back where it was.
    drop(stalled);
    fs::rename(&aside, dir.path().join("made.jsonl")).expect("the book is put back");
    let until = tokio::time::Instant::now() + PATIENCE;
    while short(&person, "list").await != Value::Null {
        assert!(
            tokio::time::Instant::now() < until,
            "the book is read anew once the read that was out ends"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        rooms(&person, "list").await,
        json!([
            {"machine": "finch", "stands": "untold", "ended": "unreached"},
            {"machine": "wren", "stands": "untold", "ended": "unreached"},
        ]),
    );
}

// The last read's names are kept in memory alone: a node started
// again where the stop stands has read none, and names none from a
// book it can't read in time, though the node before it read them.
#[tokio::test]
async fn a_node_started_again_names_no_room_from_a_book_it_hasnt_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    made_here(&shared, "wren");
    assert_eq!(
        rooms(&persons(&shared), "stop").await,
        wren_ended("untold", "unreached")
    );
    let _stalled = set_aside(dir.path());
    let again = works_here(dir.path());
    let answer = answered(&persons(&again), "list").await;
    assert_eq!(answer["Ok"]["Starts"]["stopped"], json!(true));
    assert_eq!(answer["Ok"]["Starts"]["rooms_short"], json!("book-slow"));
    assert_eq!(answer["Ok"]["Starts"]["rooms"], Value::Null);
}

// A read that ends past its time and passed over a torn line keeps
// what it could read, as one that read in time does.
#[tokio::test]
async fn a_read_that_ends_late_and_torn_keeps_what_it_could_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let stalled = Stalled::laid(dir.path());
    assert_eq!(short(&person, "stop").await, json!("book-slow"));
    let apart = tempfile::tempdir().expect("a temporary folder");
    (Book::at(apart.path().join("made.jsonl")).made(&made_by(
        "/nowhere/lend",
        "wren",
        a_day_out(),
    )))
    .expect("the make is booked");
    torn(apart.path());
    stalled.fed(&fs::read(apart.path().join("made.jsonl")).expect("the book is read"));
    let until = tokio::time::Instant::now() + PATIENCE;
    loop {
        let answer = answered(&person, "list").await;
        assert_eq!(answer["Ok"]["Starts"]["rooms_short"], json!("book-slow"));
        if answer["Ok"]["Starts"]["rooms"] == wren_ended("untold", "unreached") {
            break;
        }
        assert!(
            tokio::time::Instant::now() < until,
            "what the late read could read is named: {answer}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}
