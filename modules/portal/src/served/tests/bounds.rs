//! What a show at the window's own socket is answered where the
//! window can't take it as asked: an address longer than any
//! cell's, an ask the window lets go unheard, and one show more
//! than it holds at once. Each is told at once by a code of its
//! own, and the window is told nothing of an ask it has no use
//! for.

use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use who_asked::Asker;

use super::super::show::{HOLDS_ALL, MOST};
use super::*;
use crate::door::{self, Came, Code, Refusal};

/// How long a step that should come at once is waited for.
pub(super) const SOON: Duration = Duration::from_secs(20);

/// A show of the cell at `address`, asked under `id`.
fn show(id: usize, address: &str) -> Value {
    json!({"id": id, "ask": "show", "address": address})
}

/// A wait far shorter than any step is allowed, for a window
/// whose silence a case sits out.
pub(super) const SHORT: Duration = Duration::from_millis(50);

/// A window served under `state` and asked as by his own press,
/// which is told each show through `tell`, is given `patience` to
/// answer one and journals nowhere.
fn window(
    state: &State,
    tell: impl Fn(Asked) + Send + Sync + 'static,
    patience: Duration,
) -> Served {
    silent(Some(&state.0), None).taking_by(shows(tell), whose::his, patience)
}

/// A window served under `state` that keeps each show it is told
/// unanswered, for the case to answer or let go, with a caller
/// that has asked as many as it holds at once: the window, what
/// it is told, the caller and the shows it holds.
fn full(state: &State, whose: whose::Whose) -> (Served, mpsc::Receiver<Asked>, Client, Vec<Asked>) {
    full_saying(state, whose, Journal::default())
}

/// A window as [`full`] gives one, that says what it says of
/// itself to `journal`.
pub(super) fn full_saying(
    state: &State,
    whose: whose::Whose,
    journal: Journal,
) -> (Served, mpsc::Receiver<Asked>, Client, Vec<Asked>) {
    let (keep, kept) = mpsc::channel();
    let tell = move |asked: Asked| drop(keep.send(asked));
    let served = Served::journalled(Some(&state.0), None, journal);
    let served = served.taking_by(shows(tell), whose, HELD);
    let mut caller = caller(state);
    let mut held = Vec::new();
    for id in 1..=MOST {
        caller.send(&show(id, "MIRROR"));
        held.push(kept.recv_timeout(SOON).expect("the window is told"));
    }
    (served, kept, caller, held)
}

/// Whether the next to ask the window of the order's case is a pi
/// session's command: one case's alone.
static A_SESSION_ASKS: AtomicBool = AtomicBool::new(false);

/// His own press, or a session's command while the order's case
/// says one asks.
fn either(caller: &UnixStream) -> Asker {
    if A_SESSION_ASKS.load(Ordering::SeqCst) {
        whose::a_session_s(caller)
    } else {
        whose::his(caller)
    }
}

#[test]
fn an_address_longer_than_a_cell_s_is_refused_and_the_window_told_nothing_of_it() {
    let state = State::of("bd-a");
    let (hear, heard) = mpsc::channel();
    let tell = move |asked: Asked| drop(hear.send(asked.address));
    let _served = window(&state, tell, door::PATIENCE);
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
    // A window that is ending drops what it is told. It is given
    // far longer to answer than its caller waits for a line, so an
    // answer at all is one that waited out none of that.
    let _served = window(&state, drop, HELD);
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
    let (_served, kept, mut caller, mut held) = full(&state, whose::his);
    // The page says eight in words, and so does the journal's line
    // for a show a full window refuses (`HOLDS_ALL`).
    assert_eq!(MOST, 8, "the count moved and the eight said of it didn't");
    let eight = HOLDS_ALL.contains(" holds eight shows ");
    assert!(eight, "the journal's line says another count: {HOLDS_ALL}");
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

#[test]
fn a_full_window_still_refuses_first_what_it_refuses_empty() {
    let state = State::of("bd-d");
    let (_served, kept, mut caller, _held) = full(&state, either);
    // An address that is none is told so, and not to ask again in
    // a moment: asked again it would be none still.
    let said = caller.ask(&show(50, "../MIRROR"));
    let (code, _) = refusal(&said);
    assert_eq!(code, "bad-address", "no address, of a full window: {said}");
    // And a session's command learns nothing of how full it is.
    A_SESSION_ASKS.store(true, Ordering::SeqCst);
    let said = caller.ask(&show(51, "GATE01"));
    A_SESSION_ASKS.store(false, Ordering::SeqCst);
    let (code, _) = refusal(&said);
    assert_eq!(
        code, "not-the-persons",
        "a session's, of a full window: {said}"
    );
    let told = kept.try_iter().count();
    assert_eq!(told, 0, "the window was told of a show it refused");
}

#[test]
fn a_show_gives_its_place_back_however_it_ends() {
    let state = State::of("bd-e");
    let (_served, kept, mut caller, mut held) = full(&state, whose::his);
    // One is shown, one refused by the window, and the rest let go.
    let shown = held.pop().expect("the shows it holds");
    shown.answer.send(Ok(Came::Shown)).expect("it still waits");
    let refused = held.pop().expect("the shows it holds");
    let none = Refusal {
        code: Code::NoCell,
        words: "it holds no cell at MIRROR".to_owned(),
    };
    refused.answer.send(Err(none)).expect("it still waits");
    drop(held);
    let mut ends: Vec<String> = (0..MOST)
        .map(|_| {
            let said = caller.heard();
            let code = said["error"]["code"].as_str().unwrap_or("shown");
            code.to_owned()
        })
        .collect();
    ends.sort();
    let let_go = vec!["no-answer"; MOST - 2];
    let wanted = [let_go, vec!["no-cell"], vec!["shown"]].concat();
    assert_eq!(ends, wanted, "how the shows it held ended");
    // As many again are each taken and held together: every
    // place came back, and not one of them over and over.
    let mut again = Vec::new();
    for id in 1..=MOST {
        caller.send(&show(100 + id, "GATE01"));
        let taken = kept.recv_timeout(SOON);
        assert!(taken.is_ok(), "show {id} after them found no room");
        again.push(taken);
    }
}

#[test]
fn a_show_the_window_was_too_slow_for_gives_its_place_back() {
    let state = State::of("bd-f");
    let (keep, kept) = mpsc::channel();
    let tell = move |asked: Asked| drop(keep.send(asked));
    let _served = window(&state, tell, SHORT);
    let mut caller = caller(&state);
    // Each is kept unanswered past the window's wait, twice as many
    // as it holds at once, one after another's wait ran out.
    let mut held = Vec::new();
    for id in 1..=2 * MOST {
        let said = caller.ask(&show(id, "MIRROR"));
        let (code, _) = refusal(&said);
        assert_eq!(code, "too-slow", "show {id}, kept unanswered: {said}");
        held.push(kept.recv_timeout(SOON).expect("the window is told"));
    }
}
