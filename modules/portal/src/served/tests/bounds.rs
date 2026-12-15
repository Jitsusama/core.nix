//! What a show at the window's own socket is answered where the
//! window can't take it as asked: an address longer than any
//! cell's, an ask the window lets go unheard, and one show more
//! than it holds at once. Each is told at once by a code of its
//! own, and the window is told nothing of an ask it has no use
//! for.

use std::sync::mpsc;

use super::super::show::MOST;
use super::*;
use crate::door::{self, Came};

/// How long a step that should come at once is waited for.
const SOON: Duration = Duration::from_secs(20);

/// A show of the cell at `address`, asked under `id`.
fn show(id: usize, address: &str) -> Value {
    json!({"id": id, "ask": "show", "address": address})
}

/// A window served under `state` and asked as by his own press,
/// which is told each show through `tell` and journals nowhere.
fn window(state: &State, tell: impl Fn(Asked) + Send + Sync + 'static) -> Served {
    quiet(Some(&state.0), None).taking_by(tell, whose::his, door::PATIENCE)
}

/// The code and the words `said` refuses by.
fn refusal(said: &Value) -> (&str, &str) {
    assert_eq!(said["shown"], Value::Null, "it was shown: {said}");
    let of = |part: &str| said["error"][part].as_str().unwrap_or_default();
    (of("code"), of("message"))
}

#[test]
fn an_address_longer_than_a_cell_s_is_refused_and_the_window_told_nothing_of_it() {
    let state = State::of("bd-a");
    let (hear, heard) = mpsc::channel();
    let tell = move |asked: Asked| drop(hear.send(asked.address));
    let _served = window(&state, tell);
    let mut caller = caller(&state);
    let most = "K".repeat(door::LETTERS);
    let past = "K".repeat(door::LETTERS + 1);
    let said = caller.ask(&show(1, &past));
    let (code, words) = refusal(&said);
    assert_eq!(code, "bad-address", "one letter past the most: {said}");
    let how = words.contains("of at most 64 letters, figures, - and _");
    assert!(how, "it wasn't told how long an address is: {said}");
    // The words spell the number the door bounds an address by.
    assert_eq!(door::LETTERS, 64, "the bound moved and the words didn't");
    let back = words.contains(&past[..25]);
    assert!(!back, "its words say the address back: {said}");
    let told = heard.try_iter().count();
    assert_eq!(told, 0, "an address no cell has reached the window");
    // One of the most letters is a cell's: the window is told it.
    caller.send(&show(2, &most));
    let told = heard.recv_timeout(SOON).expect("the window is told");
    assert_eq!(told, most, "which cell it was told");
}

#[test]
fn an_ask_the_window_lets_go_unheard_is_told_so_and_never_as_five_seconds_of_silence() {
    let state = State::of("bd-b");
    // A window that is ending, or waits on no cell yet, drops what
    // it is told.
    let _served = window(&state, drop);
    let mut caller = caller(&state);
    let said = caller.ask(&show(1, "MIRROR"));
    let (code, words) = refusal(&said);
    assert_eq!(code, "no-answer", "an ask let go: {said}");
    let why = words.contains("let the show of MIRROR go unanswered");
    assert!(why, "it wasn't told the window let it go: {said}");
    let way = words.contains("list the kind \"window\"");
    assert!(way, "its words end on no way to take: {said}");
    let slow = words.contains("five seconds");
    assert!(!slow, "it was told the window waited: {said}");
}

#[test]
fn one_show_more_than_a_window_holds_at_once_is_told_busy_and_one_answered_makes_room() {
    let state = State::of("bd-c");
    let (keep, kept) = mpsc::channel();
    let tell = move |asked: Asked| drop(keep.send(asked));
    let _served = window(&state, tell);
    let mut caller = caller(&state);
    let mut held = Vec::new();
    for id in 1..=MOST {
        caller.send(&show(id, "MIRROR"));
        held.push(kept.recv_timeout(SOON).expect("the window is told"));
    }
    // The window has answered none of them, and one more is asked.
    let said = caller.ask(&show(99, "GATE01"));
    let (code, words) = refusal(&said);
    assert_eq!(code, "busy", "one more than it holds: {said}");
    let why = words.contains("holds as many shows as it takes at once");
    assert!(why, "it wasn't told the window is full: {said}");
    let which = words.contains("the show of GATE01 was not taken");
    assert!(which, "it wasn't told which show: {said}");
    let told = kept.try_iter().count();
    assert_eq!(told, 0, "the window was told of a show it had no room for");
    // What is open is read all the same.
    let record = listed(&mut caller);
    assert_eq!(record["key"], key(), "its record beside the shows held");
    // One answered makes room for the next.
    let one = held.pop().expect("the shows it holds");
    one.answer.send(Ok(Came::Shown)).expect("it still waits");
    let shown = caller.heard();
    let state = &shown["shown"]["state"];
    assert_eq!(*state, "shown", "the one the window answered: {shown}");
    caller.send(&show(100, "GATE01"));
    let taken = kept.recv_timeout(SOON).expect("room was made for one");
    assert_eq!(taken.address, "GATE01", "which show took the room");
}
