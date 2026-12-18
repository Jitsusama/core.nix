//! What a node holds of the fields a message says that it names no
//! field of its own for. A node holds every message of the last day,
//! some seventy-five thousand on a busy one, and half of them say
//! such a field: the worker that carried one, who it was heard from.
//! So a message that says none holds nothing for them, and a field
//! said beside costs a message its name and its word, and little
//! more, however the fields were written: in any order, one of them
//! more than once.
//!
//! ```sh
//! nix develop -c cargo test --test messages -- --nocapture
//! ```
//!
//! The memory is counted by an allocator of this test's own, which only
//! a program of its own may hold, so this is a test of its own.

use std::sync::atomic::Ordering;
use std::sync::{Mutex, PoisonError};

use mycelium::mesh;
use mycelium::record::Message;
use serde_json::{Value, json};

use counting::{HELD, PEAK, thread_time};

/// The system's allocator, counting what is held and the most held.
#[path = "realm/counting.rs"]
mod counting;

/// How many messages are read.
const MESSAGES: usize = 10_000;

/// The worker a message's file says carried it.
const WORKER: &str = "harbour-1796415691";

/// The most bytes the one field `worker` may cost a message: a place
/// of forty-eight for its name and its word, the six bytes of its
/// name and the eighteen of its word. That is 72, and the bar leaves
/// eight.
const AT_MOST_FOR_ONE: usize = 80;

/// Two fields as a far end may write them: out of the order of their
/// names, and one of them three times.
const ANYHOW: &str = r#","worker":"oar","heardFrom":"anchor","worker":"jib","worker":"harbour""#;

/// The same two as a node writes them.
const IN_ORDER: &str = r#","heardFrom":"anchor","worker":"harbour""#;

/// The most bytes those two fields may cost a message: two places of
/// forty-eight, fifteen bytes of names and thirteen of words. That is
/// 124, and the bar leaves twelve.
const AT_MOST_FOR_TWO: usize = 136;

/// Held by a test from its start to its end, so one counts no bytes
/// another takes or lets go.
static READING: Mutex<()> = Mutex::new(());

/// A message's file as a session writes one, saying `worker` beside
/// its own fields where there is one.
fn file(worker: Option<&str>) -> Value {
    let mut file = json!({
        "v": 1,
        "id": "1796497200123-KESTRL-4242-89abcdef",
        "at": "2026-12-18T04:00:00.123Z",
        "from": "KESTRL",
        "to": ["@SKIFF1"],
        "intent": "fyi",
        "text": "the tide turns at four",
        "pid": 4242,
    });
    if let Some(worker) = worker {
        file["worker"] = json!(worker);
    }
    file
}

/// What `made` holds once it has run, with what it made.
fn held<T>(what: &str, made: impl FnOnce() -> T) -> (T, usize) {
    let before = HELD.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let began = thread_time();
    let made = made();
    let took = thread_time().saturating_sub(began);
    let held = HELD.load(Ordering::Relaxed).saturating_sub(before);
    let most = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    eprintln!(
        "{MESSAGES} messages {what} hold {held} bytes, {} each, \
         {most} at most while read, in {took:?}",
        held / MESSAGES
    );
    (made, held)
}

/// Ten thousand messages made as a start makes them, each of a file
/// saying `worker` beside its own fields.
fn made(what: &str, worker: Option<&str>) -> Vec<Message> {
    let files = vec![file(worker); MESSAGES];
    let (made, _) = held(what, || {
        files
            .iter()
            .filter_map(mesh::message)
            .collect::<Vec<Message>>()
    });
    assert_eq!(made.len(), MESSAGES, "every message was made");
    made
}

/// The bytes each of `messages` holds for the fields said beside its
/// own: what letting them go gives back.
fn beside(mut messages: Vec<Message>) -> usize {
    let before = HELD.load(Ordering::Relaxed);
    for message in &mut messages {
        drop(std::mem::take(&mut message.rest));
    }
    before.saturating_sub(HELD.load(Ordering::Relaxed)) / MESSAGES
}

/// A message as a node writes one to a client, with `beside` written
/// after its own fields.
fn written(beside: &str) -> String {
    let message = mesh::message(&file(None)).expect("a message made");
    let written = serde_json::to_string(&message).expect("the message written");
    let own = written.strip_suffix('}').expect("written as a map");
    format!("{own}{beside}}}")
}

/// Ten thousand messages read as a client reads them, each written
/// with `beside` after its own fields, and the bytes they hold.
fn read(what: &str, beside: &str) -> (Vec<Message>, usize) {
    let one = written(beside);
    let list = format!("[{}]", vec![one.as_str(); MESSAGES].join(","));
    let (read, held) = held(what, || {
        serde_json::from_str::<Vec<Message>>(&list).expect("the messages read")
    });
    assert_eq!(read.len(), MESSAGES, "every message was read");
    (read, held)
}

#[test]
fn a_field_said_beside_costs_a_message_its_name_and_its_word() {
    let _alone = READING.lock().unwrap_or_else(PoisonError::into_inner);
    let bare = made("saying no field beside", None);
    let with = made("saying a worker", Some(WORKER));
    let first = with.first().expect("a message made");
    assert_eq!(
        (first.rest.get("worker"), first.rest.get("pid")),
        (Some(&json!(WORKER)), None),
        "a message says the field beside, and none of its own there"
    );
    let none = beside(bare);
    assert_eq!(none, 0, "a message saying no field beside holds some");
    let each = beside(with);
    assert!(
        each <= AT_MOST_FOR_ONE,
        "a worker said beside costs a message {each} bytes, over {AT_MOST_FOR_ONE}"
    );
}

#[test]
fn fields_written_anyhow_are_held_in_their_names_order() {
    let _alone = READING.lock().unwrap_or_else(PoisonError::into_inner);
    let (_, bare) = read("saying no field beside", "");
    let (with, held) = read("saying two fields anyhow", ANYHOW);
    let first = with.first().expect("a message read");
    assert_eq!(
        (first.rest.get("worker"), first.rest.get("heardFrom")),
        (Some(&json!("harbour")), Some(&json!("anchor"))),
        "the last word said of a field named three times, and the other's"
    );
    assert_eq!(
        format!("{:?}", first.rest),
        r#"{"heardFrom": String("anchor"), "worker": String("harbour")}"#,
        "said to a reader of a log as a map by name says them"
    );
    assert_eq!(
        serde_json::to_string(first).expect("the message written"),
        written(IN_ORDER),
        "written after its own fields, in the order of their names"
    );
    let in_order: Message = serde_json::from_str(&written(IN_ORDER)).expect("a message read");
    assert_eq!(*first, in_order, "the same as one written in order");
    let each = held.saturating_sub(bare) / MESSAGES;
    assert!(
        each <= AT_MOST_FOR_TWO,
        "two fields said beside cost a message {each} bytes, over {AT_MOST_FOR_TWO}"
    );
}
