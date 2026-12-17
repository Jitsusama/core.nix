//! Nine of the numbers the page of ending an idle cell says a node
//! holds, read against what the crate holds.
//!
//! The page says in words, laid by hand, how often a node looks for
//! idle sessions, how long one sits idle before its cells are told,
//! how long from a store's opening another account's lease the node
//! keeps no copy of reads as work, how long the mesh keeps a message
//! and how often it is tidied, how many a node holds in memory and how
//! long a tie of talk lives. One of them moved alone, every other test
//! passing, has the page say a node holds what it doesn't, and the
//! page is what a rule for ending an idle cell is to be written
//! against. So the crate is asked each number, and the page is held to
//! say once each run of words named here that states it. A number and
//! its words are bound by hand: a case's number changed without its
//! words passes over a page left as it was. It calls only what the
//! crate makes public, as `written.rs` does, and is a program of its
//! own: that file is full, and `mission_written.rs` is of a mission.

use std::path::Path;
use std::time::Duration;

use mycelium::idle_bounds::{
    IDLE_AFTER, LEASE_READS_AS_WORK_FOR, LOOKS_FOR_IDLE_EVERY, MESSAGE_IN_MEMORY_FOR,
    MESSAGE_KEPT_FOR, MESSAGES_IN_MEMORY, MESSAGES_IN_MEMORY_AT_MOST, TIDIED_EVERY, TIE_LIVES_FOR,
};

/// The page that says what a rule for ending an idle cell would read,
/// under the crate's folder.
const PAGE: &str = "protocol/coming-next/ending-an-idle-cell.md";

/// A day, in milliseconds, which the crate holds a message's age and
/// a tie's life in.
const DAY: i64 = 24 * 60 * 60 * 1000;

/// Holds the page to say `words` once. It wraps its lines, so a run
/// of spaces of any kind counts as one.
#[track_caller]
fn said_once(words: &str) {
    let page = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE))
        .unwrap_or_else(|error| panic!("{PAGE} can't be read: {error}"));
    let page = page.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(page.matches(words).count(), 1, "{PAGE} says once: {words}");
}

#[test]
fn what_is_written_of_how_often_a_node_looks_for_the_idle_is_what_the_node_holds() {
    assert_eq!(
        LOOKS_FOR_IDLE_EVERY,
        Duration::from_secs(60),
        "written as each minute"
    );
    said_once("A node already looks each minute for sessions idle");
}

#[test]
fn what_is_written_of_how_long_a_session_sits_idle_is_what_the_node_holds() {
    assert_eq!(
        IDLE_AFTER,
        jiff::SignedDuration::from_mins(30),
        "written as half an hour"
    );
    said_once("for sessions idle half an hour and tells the cells");
}

#[test]
fn what_is_written_of_a_lease_no_copy_is_kept_of_is_how_long_the_store_reads_it_as_work() {
    assert_eq!(
        LEASE_READS_AS_WORK_FOR,
        jiff::SignedDuration::from_mins(10),
        "written as ten minutes"
    );
    said_once("for the ten minutes after the node opens its store");
}

#[test]
fn what_is_written_of_how_long_a_message_is_kept_is_what_the_tidy_holds() {
    assert_eq!(MESSAGE_KEPT_FOR, 7 * DAY, "written as a week");
    said_once("once the time its id is stamped with is a week behind the node's clock");
    said_once("While the newest it holds is itself over a week old, it lets none go");
    said_once("so where a week is more than that the memory is shorter than the folder");
}

#[test]
fn what_is_written_of_how_often_the_messages_are_tidied_is_what_the_tidy_holds() {
    assert_eq!(
        TIDIED_EVERY,
        Duration::from_secs(60 * 60),
        "written as each hour"
    );
    said_once("tidied each hour where the node tidies it");
}

#[test]
fn what_is_written_of_the_messages_held_in_memory_is_what_the_node_holds() {
    assert_eq!(MESSAGES_IN_MEMORY, 50_000, "written as fifty thousand");
    assert_eq!(
        MESSAGES_IN_MEMORY_AT_MOST, 250_000,
        "written as a quarter of a million"
    );
    assert_eq!(
        MESSAGE_IN_MEMORY_FOR,
        DAY + 60 * 1000,
        "written as the last day, which is held a minute past"
    );
    said_once(
        "The node holds in memory every message of the last day and, past those, the newest \
         fifty thousand, a quarter of a million at most",
    );
    said_once("Where a day is more than a quarter of a million the memory is shorter than the day");
}

#[test]
fn what_is_written_of_how_long_a_tie_lives_is_what_the_fold_holds() {
    assert_eq!(TIE_LIVES_FOR, DAY, "written as the last day");
    said_once("that talked in the last day, counting what each end sent");
}
