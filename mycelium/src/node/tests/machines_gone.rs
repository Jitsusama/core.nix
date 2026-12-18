//! The tests of what the person's stop of agents' starts keeps of an
//! agents' machine whose machine is gone for good: one the node's book
//! holds released, with none made under its name since, that no link
//! reaches. They lean on the node and links of `machines_stopped.rs`.
//!
//! The node keeps which rooms its stop stopped until each is let go
//! at the resume, asked as it links. A machine released links no
//! more, so until 10 December 2026 the person's answer named it for
//! as long as the record stood: stopped while the stop did, and
//! stopped still, owed a resume nothing could bring it, ever after.

use super::carried::carried;
use super::machines_stopped::{
    answered, carries, lists, made_here, persons, stand, starts, stopped_with_ours, works_here,
    wren, wren_ended,
};
use super::*;

/// What the log says as the node lets go what it kept of wren, a
/// machine its book holds gone for good.
const GONE: &str = "starts of wren are kept no more as stopped with skiff's or owed its \
                    resume: skiff's book holds wren released, none made under its name since, \
                    and no link reaches it";

/// Each line this thread's log holds that has `words` in it.
fn said_with(words: &str) -> Vec<String> {
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(words));
    said
}

/// A node of skiff that made wren, stopped its starts with the
/// person's stop said there, and ended with wren out of reach: the
/// make it booked, for what a case books of it next, with the node
/// resumed before it ended where `resumed`. The node that follows
/// on `dir` reads the record this one kept.
async fn stopped_wren_and_ended(dir: &Path, resumed: bool) -> (Book, Made) {
    let before = works_here(dir);
    let made = made_here(&before, "wren");
    let mut link = carried(&before, &carries()).await;
    assert_eq!(starts(&persons(&before), "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    drop(link);
    if resumed {
        assert_eq!(starts(&persons(&before), "resume").await, stand(false));
    }
    before.machines_stopped.unwatched();
    (before.book.clone(), made)
}

/// Holds that the node's list comes to name no machine, its own starts
/// standing `stopped`: asked until it does, since the node learns that a
/// link is gone a moment after it goes.
async fn lists_none(person: &Shared<Memory>, stopped: bool) {
    let until = tokio::time::Instant::now() + PATIENCE;
    loop {
        let answer = answered(person, "list").await;
        if answer == stand(stopped) {
            return;
        }
        assert!(
            tokio::time::Instant::now() < until,
            "the list names no room: {answer}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// An agents' machine the stop reached and stopped, released while it is out
// of reach, is let go by the node that stopped it: its list names it no
// more once its link is gone, under the stop and after the resume, where
// before it read as stopped, and then stopped still for good.
#[tokio::test]
async fn the_list_names_no_worker_machine_released_once_no_link_reaches_it() {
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
    lists_none(&person, true).await;
    assert_eq!(starts(&person, "resume").await, stand(false));
    assert_eq!(answered(&person, "list").await, stand(false));
}

// A machine released links no more: while the stop stands the
// answer names it no longer, where before it read as not known
// stopped for as long as the stop stood.
#[tokio::test]
async fn the_list_names_no_worker_machine_released_since_the_stop_reached_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (book, made) = stopped_wren_and_ended(dir.path(), false).await;
    book.released(&made, "its work ended")
        .expect("the release is booked");
    let shared = works_here(dir.path());
    assert_eq!(answered(&persons(&shared), "list").await, stand(true));
}

// Once the person has resumed, an agents' machine the resume never reached
// is named as stopped still. One released is owed a resume nothing can
// bring it, and was named so for as long as the record stood.
#[tokio::test]
async fn the_list_names_no_worker_machine_released_while_it_is_owed_a_resume() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (book, made) = stopped_wren_and_ended(dir.path(), true).await;
    let shared = works_here(dir.path());
    lists(&persons(&shared), &wren("stopped-still")).await;
    book.released(&made, "its work ended")
        .expect("the release is booked");
    assert_eq!(answered(&persons(&shared), "list").await, stand(false));
}

// What is let go is struck from the record, so a node started
// again, which may not be able to read its book, names it no more.
#[tokio::test]
async fn a_machine_gone_for_good_is_struck_from_the_record_of_the_stop() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (book, made) = stopped_wren_and_ended(dir.path(), true).await;
    book.released(&made, "its work ended")
        .expect("the release is booked");
    let shared = works_here(dir.path());
    let _ = answered(&persons(&shared), "list").await;
    shared.machines_stopped.unwatched();
    drop(shared);
    // The book is put where the next node can't read it: what that
    // one names, it names from the record alone.
    fs::remove_file(dir.path().join("made.jsonl")).expect("the book is taken away");
    fs::create_dir(dir.path().join("made.jsonl")).expect("a folder where the book would be");
    let again = works_here(dir.path());
    assert_eq!(answered(&persons(&again), "list").await, stand(false));
}

// The log says what was let go and why, once: the next answer finds
// nothing kept of the machine to let go.
#[tokio::test]
async fn a_machine_gone_for_good_is_said_let_go_in_the_log_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (book, made) = stopped_wren_and_ended(dir.path(), false).await;
    book.released(&made, "its work ended")
        .expect("the release is booked");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    assert_eq!(answered(&person, "list").await, stand(true));
    assert_eq!(answered(&person, "list").await, stand(true));
    let lines = said_with(GONE);
    assert_eq!(lines.len(), 1, "said as it is let go: {lines:?}");
}

// A machine made again under a released name stands in the book: it
// may link and start sessions, so what is kept of its name stays.
#[tokio::test]
async fn a_machine_made_again_under_a_released_name_is_named_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (book, made) = stopped_wren_and_ended(dir.path(), false).await;
    book.released(&made, "its work ended")
        .expect("the release is booked");
    let shared = works_here(dir.path());
    made_here(&shared, "wren");
    lists(&persons(&shared), &wren_ended("untold", "unreached")).await;
}

// A machine released that a link reaches still answers for itself:
// it is named by what it said until that link is gone.
#[tokio::test]
async fn a_machine_released_that_a_link_reaches_still_is_named_as_it_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let made = made_here(&shared, "wren");
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    lists(&person, &wren("stopped")).await;
    (shared.book.released(&made, "its work ended")).expect("the release is booked");
    assert_eq!(
        answered(&person, "list").await["Ok"]["Starts"]["rooms"],
        wren("stopped")
    );
}

// Where the book can't be read nothing says a machine is gone: what
// is kept of an agents' machine stays, and with no stop standing the log
// says nothing of the book, which names no machine then.
#[tokio::test]
async fn a_machine_owed_a_resume_stays_named_where_the_book_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (book, made) = stopped_wren_and_ended(dir.path(), true).await;
    book.released(&made, "its work ended")
        .expect("the release is booked");
    fs::remove_file(dir.path().join("made.jsonl")).expect("the book is taken away");
    fs::create_dir(dir.path().join("made.jsonl")).expect("a folder where the book would be");
    let shared = works_here(dir.path());
    lists(&persons(&shared), &wren("stopped-still")).await;
    let lines = said_with("the machines skiff made ");
    assert!(lines.is_empty(), "nothing is said of the book: {lines:?}");
}
