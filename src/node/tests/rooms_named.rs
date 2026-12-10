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
                           to the person's stop of agents' starts names none of them that no \
                           link reaches: ";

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
    assert_eq!(answered(&person, "stop").await, stand(true));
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
// book holds it apart from this realm's. What is done today, not
// what is owed: such a room is named nowhere in the answer.
#[tokio::test]
async fn the_stops_answer_names_no_room_whose_make_names_no_realm() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let unnamed = Book::at(dir.path().join("made.jsonl"));
    (unnamed.made(&made_by("/nowhere/lend", "finch", a_day_out()))).expect("the make is booked");
    made_here(&shared, "wren");
    assert_eq!(
        answered(&person, "stop").await,
        json!({"Ok": {"Starts": {"stopped": true, "newest": [], "rooms": [
            {"machine": "wren", "stands": "untold", "ended": "unreached"},
        ]}}}),
    );
}
