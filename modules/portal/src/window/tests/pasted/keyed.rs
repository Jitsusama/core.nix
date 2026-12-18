//! His keys to a cell, said to the node he sits at.

use std::sync::mpsc::{self, Receiver};

use super::*;
use crate::node::keyed::tests::went;
use crate::node::keyed::{Keyed, Went};

/// Has the window hand the test what it would say to the node,
/// afresh: nothing it said before holds the next word back.
fn hears(opened: &mut Opened) -> Receiver<Went> {
    let (tell, told) = mpsc::channel();
    opened.window.clipboard.keyed = Keyed::to(tell);
    told
}

#[test]
fn a_key_handed_to_a_cell_is_said_with_the_machine_its_session_runs_on() {
    let mut opened = opened(&says_its_bytes(4));
    opened.until("ready");
    opened.gives();
    // Neither the cell's record nor the node has said a machine,
    // and the word names one: nothing is said.
    let told = hears(&mut opened);
    opened.type_in("x");
    let unnamed = told.try_iter().count();
    assert_eq!(unnamed, 0, "a word was said that names no machine");
    // A cell whose record names none runs beside the node, and is
    // said by the node's own name: once, for keys pressed together.
    opened.window.clipboard.here = crossing::here::Here::named("wren");
    let told = hears(&mut opened);
    opened.type_in("xx");
    let said: Vec<Went> = told.try_iter().collect();
    assert_eq!(said, [went("GATE01", "wren")], "a cell beside the node");
    // One whose record names a machine is said by it, on one line
    // as the window reads it.
    the_gate_runs_on(&mut opened, "kes\u{1b}trel\n");
    let told = hears(&mut opened);
    opened.type_in("x");
    let said: Vec<Went> = told.try_iter().collect();
    assert_eq!(said, [went("GATE01", "kestrel")], "a cell afar");
    // And the cell heard each key, said or not.
    let (rows, _) = opened.until("170");
    let heard = rows.iter().any(|row| row.trim() == "170 170 170 170");
    assert!(heard, "the cell heard four keys: {rows:?}");
}

#[test]
fn a_key_the_window_takes_a_paste_and_a_key_let_go_say_nothing() {
    let mut opened = opened(&says_its_bytes(2));
    opened.until("ready");
    opened.window.clipboard.here = crossing::here::Here::named("wren");
    let told = hears(&mut opened);
    // At rest the keys are the window's, and so is the one that
    // gives them to the cell.
    opened.type_in("jk");
    opened.gives();
    // Words his terminal pastes go to the cell and are no key of
    // his there, and a key let go is none pressed.
    let pasted = Told::Terminal(Event::Paste("x".to_owned()), Instant::now());
    opened.window.hear(pasted).expect("it hears");
    let mut let_go = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    let_go.kind = KeyEventKind::Release;
    let let_go = Told::Terminal(Event::Key(let_go), Instant::now());
    opened.window.hear(let_go).expect("it hears");
    // Escape takes the keys back, and goes to no cell.
    opened.press(KeyCode::Esc, KeyModifiers::NONE);
    let said = told.try_iter().count();
    assert_eq!(said, 0, "a word was said of no key pressed at the cell");
    // The first key he presses at the cell after all that is said.
    opened.gives();
    opened.type_in("x");
    let said: Vec<Went> = told.try_iter().collect();
    assert_eq!(said, [went("GATE01", "wren")], "a key pressed at the cell");
    let (rows, _) = opened.until("170");
    let heard = rows.iter().any(|row| row.trim() == "170 170");
    assert!(heard, "the cell heard the paste and the key: {rows:?}");
}

#[test]
fn a_key_let_go_that_a_cell_asks_to_be_sent_is_sent_and_says_nothing() {
    // A cell that asks to be told how each key was pressed is sent
    // one let go, which is still no key he pressed there.
    let asks = "stty raw -echo; printf '\\033[>3u'; echo ready; \
                dd bs=1 count=1 2>/dev/null | od -An -to1; sleep 30";
    let mut opened = opened(asks);
    opened.until("ready");
    opened.window.clipboard.here = crossing::here::Here::named("wren");
    opened.gives();
    let told = hears(&mut opened);
    let mut let_go = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE);
    let_go.kind = KeyEventKind::Release;
    let let_go = Told::Terminal(Event::Key(let_go), Instant::now());
    opened.window.hear(let_go).expect("it hears");
    let said = told.try_iter().count();
    assert_eq!(said, 0, "a key let go was said pressed at the cell");
    // What the cell was sent begins as an escape does.
    let (rows, _) = opened.until("033");
    let heard = rows.iter().any(|row| row.trim() == "033");
    assert!(heard, "the cell was sent no key let go: {rows:?}");
}
