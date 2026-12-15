//! The socket's life: what a caller that came before the window
//! took shows is answered, and what one that came while it ran is
//! answered once it has ended. The threads that answer a caller
//! outlive the window's record by as long as the process takes to
//! end, and a watch told nothing would go on taking the window
//! for one that runs.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

use super::bounds::{SHORT, SOON};
use super::*;
use crate::door::Came;

#[test]
fn a_show_asked_before_the_window_takes_shows_waits_and_is_answered_as_a_show() {
    let state = State::of("lf-a");
    // Its socket is made and its record stands: a caller can come.
    let bound = quiet(Some(&state.0), Some(4100));
    let mut early = UnixStream::connect(socket(&state)).expect("a socket to ask at");
    let show = json!({"id": 1, "ask": "show", "address": "GATE01"});
    writeln!(early, "{show}").expect("the ask is sent");
    // Nothing is said of it yet: sat out, since a window that
    // heard it now would answer that it knows no such ask.
    early
        .set_read_timeout(Some(SHORT))
        .expect("a wait that ends");
    let mut lines = BufReader::new(early.try_clone().expect("the socket is cloned"));
    let mut line = String::new();
    let _ = lines.read_line(&mut line);
    assert_eq!(line, "", "what it was answered before shows were taken");
    let tell = |asked: Asked| drop(asked.answer.send(Ok(Came::Shown)));
    let _served = bound.taking_by(tell, whose::his, HELD);
    early
        .set_read_timeout(Some(SOON))
        .expect("a wait that ends");
    lines.read_line(&mut line).expect("it is answered");
    let said: Value = serde_json::from_str(&line).expect("it says JSON");
    let state = &said["shown"]["state"];
    assert_eq!(*state, "shown", "a show asked before shows were taken");
}

#[test]
fn a_window_that_ends_holds_no_record_and_tells_each_watch_it_is_gone() {
    let state = State::of("lf-b");
    let served = quiet(Some(&state.0), None).taking_by(drop, whose::his, HELD);
    let mut watching = caller(&state);
    let whole = watching.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
    assert_eq!(whole["records"][0]["key"], key(), "its watch: {whole}");
    // One that came while it ran and asks once it has ended.
    let mut late = caller(&state);
    drop(served);
    let said = late.ask(&json!({"id": 2, "ask": "list", "kind": "window"}));
    assert_eq!(said["records"], json!([]), "what an ended window holds");
    let got = late.ask(&json!({"id": 3, "ask": "get", "keys": [key()]}));
    assert_eq!(got["records"], json!([]), "asked for by its key: {got}");
    assert_eq!(watching.gone(), [json!(key())], "what its watch was told");
}
