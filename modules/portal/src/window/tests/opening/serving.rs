//! The window's own record, as a program asking its socket reads
//! it after each thing the window hears.

use std::time::UNIX_EPOCH;

use daemon_client::Client;

use super::super::*;
use crate::served::Served;

/// A window on the gate that serves its record under a runtime
/// folder of the test's own, in a terminal of process 4242, with
/// one who asks it and that folder.
fn served(test: &str) -> (Opened, Client, State) {
    let (mut opens, state) = showing(test, "echo ready; sleep 30", Came::Named);
    // Said to no journal: a session runs this as a builder does.
    let served = Served::silent(Some(&state.0), Some(4242));
    opens.shows.serves(served.taking(drop));
    let named = std::process::id().to_string();
    let socket = state.0.join("portal/windows").join(named);
    let at = socket.display();
    assert!(socket.exists(), "the window serves no socket at {at}");
    let caller = Client::connect(&socket);
    let mut opened = window_on(opens, (60, 15));
    opened.until("ready");
    // The first thing a window hears is that its first frame was
    // taken, and it says how it stands from then.
    let taken = opened.window.hear(Told::Took(Ok(())));
    assert_eq!(taken.expect("it hears"), None, "a frame taken ended it");
    (opened, caller, state)
}

/// The window's record as one who asks is answered it now.
fn record(caller: &mut Client) -> Value {
    let said = caller.ask(&json!({"id": 1, "ask": "list", "kind": "window"}));
    said["records"][0].clone()
}

#[test]
fn the_record_says_the_cell_shown_whose_the_keys_are_the_focus_and_the_buffers_as_each_moves() {
    let (mut opened, mut caller, _state) = served("s");
    let stands = record(&mut caller);
    let gate = json!({"address": "GATE01", "session": "s1",
        "name": "Gate on a Room", "machine": null});
    assert_eq!(stands["shows"], gate, "the cell it opened on: {stands}");
    assert_eq!(stands["terminal"], 4242, "its terminal: {stands}");
    assert_eq!(stands["typing"], "window", "the keys its own: {stands}");
    assert_eq!(stands["focused"], true, "a window just opened: {stands}");
    assert_eq!(stands["opening"], Value::Null, "it opens none: {stands}");
    assert_eq!(
        stands["buffers"],
        json!(["GATE01"]),
        "its buffers: {stands}"
    );
    opened.gives();
    let stands = record(&mut caller);
    assert_eq!(stands["typing"], "cell", "the keys the cell's: {stands}");
    let lost = Told::Terminal(Event::FocusLost, Instant::now());
    opened.window.hear(lost).expect("it hears");
    let stands = record(&mut caller);
    assert_eq!(stands["focused"], false, "the focus gone: {stands}");
    // A cell he asks for is said as it's opened, and shown once joined.
    opened.finds();
    opened.type_in("mirror");
    opened.press(KeyCode::Enter, KeyModifiers::NONE);
    let stands = record(&mut caller);
    assert_eq!(stands["opening"], "MIRROR", "the cell asked for: {stands}");
    assert_eq!(
        stands["shows"], gate,
        "the gate until it's joined: {stands}"
    );
    opened.hears_joined("MIRROR", "echo at MIRROR; sleep 30");
    opened.until("at MIRROR");
    let stands = record(&mut caller);
    let mirror = json!({"address": "MIRROR", "session": "s2",
        "name": "The Mirror Builds", "machine": null});
    assert_eq!(stands["shows"], mirror, "the cell joined: {stands}");
    assert_eq!(stands["opening"], Value::Null, "it opens none: {stands}");
    let both = json!(["GATE01", "MIRROR"]);
    assert_eq!(stands["buffers"], both, "both his buffers: {stands}");
}

#[test]
fn the_record_says_the_machine_of_a_cell_that_runs_as_the_node_s_watch_names_it() {
    let (mut opened, mut caller, _state) = served("r");
    // The node's watch of its cells names the machine a session
    // runs on, on one line whatever the record held.
    let cell = json!({"key": "cell:GATE01", "kind": "cell", "type": "session",
        "name": "GATE01", "title": "π - Gate on a Room - core.nix", "id": "s1",
        "standing": "moving", "machine": "kestrel\n"});
    let heard = Told::Node(Heard::Answer(json!({"changed": [cell]})));
    opened.window.hear(heard).expect("it hears");
    let stands = record(&mut caller);
    let named = &stands["shows"]["machine"];
    assert_eq!(*named, "kestrel", "the machine its cell names: {stands}");
}

#[test]
fn the_record_says_the_machine_its_cell_runs_on_once_the_node_has_named_it() {
    let (mut opened, mut caller, _state) = served("m");
    let stands = record(&mut caller);
    let unnamed = &stands["shows"]["machine"];
    assert_eq!(*unnamed, Value::Null, "before any was named: {stands}");
    // The node names a session's machine as it says what became of
    // one it holds no cell for: the gate's, once it lets the gate go.
    let gone = Told::Node(Heard::Answer(json!({"gone": ["cell:GATE01"]})));
    opened.window.hear(gone).expect("it hears");
    let session = json!({"key": "session:s1", "machine": "kestrel"});
    opened.window.buffers_states(Some(vec![session]));
    let woke = opened.window.hear(Told::Woke(Instant::now()));
    assert_eq!(woke.expect("it hears"), None, "waking ended it");
    let stands = record(&mut caller);
    let named = &stands["shows"]["machine"];
    assert_eq!(*named, "kestrel", "the machine the node named: {stands}");
    assert_eq!(stands["shows"]["address"], "GATE01", "its cell: {stands}");
}

#[test]
fn the_record_says_when_a_key_of_his_last_reached_the_window_and_not_the_pointer_crossing_it() {
    let (mut opened, mut caller, _state) = served("t");
    let began = record(&mut caller);
    let since = began["since"].as_u64().unwrap_or_default();
    assert_eq!(
        began["touched"],
        since / 1000 * 1000,
        "as it began: {began}"
    );
    // A key his terminal read a minute ago, as one held behind a
    // frame is said late: the second it was read in is the one said.
    let minute = Duration::from_mins(1);
    let read = Instant::now()
        .checked_sub(minute)
        .expect("a clock a minute old");
    let now = UNIX_EPOCH.elapsed().expect("a clock past 1970");
    let then = now.saturating_sub(minute).as_millis();
    let then = u64::try_from(then).expect("a time that fits");
    opened.pressed_at(KeyCode::Char('j'), read);
    let stands = record(&mut caller);
    let touched = stands["touched"].as_u64().unwrap_or_default();
    let near = then.saturating_sub(2000)..=then + 2000;
    assert!(
        near.contains(&touched),
        "touched at {touched}, a key of {then}"
    );
    assert_eq!(touched % 1000, 0, "not to the second: {touched}");
    // The pointer crossing the window is no touch of his.
    let crossing = MouseEvent {
        kind: MouseEventKind::Moved,
        column: 3,
        row: 3,
        modifiers: KeyModifiers::NONE,
    };
    let crossed = Told::Terminal(Event::Mouse(crossing), Instant::now());
    opened.window.hear(crossed).expect("it hears");
    let stands = record(&mut caller);
    assert_eq!(stands["touched"], touched, "the pointer crossing: {stands}");
    // Nor is a key let go, which reaches a window that takes the
    // focus as another shuts over a key he still holds.
    let mut let_go = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE);
    let_go.kind = crossterm::event::KeyEventKind::Release;
    let let_go = Told::Terminal(Event::Key(let_go), Instant::now());
    opened.window.hear(let_go).expect("it hears");
    let stands = record(&mut caller);
    assert_eq!(stands["touched"], touched, "a key let go: {stands}");
    // What he pastes is one, read half a minute after that key.
    let half = read + Duration::from_secs(30);
    let pasted = Told::Terminal(Event::Paste("a line".to_owned()), half);
    opened.window.hear(pasted).expect("it hears");
    let stands = record(&mut caller);
    let paste = stands["touched"].as_u64().unwrap_or_default();
    assert!(paste > touched, "a paste of his: {stands}");
    let touched = paste;
    // A press of the pointer is one, as a key is.
    let press = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        ..crossing
    };
    let pressed = Told::Terminal(Event::Mouse(press), Instant::now());
    opened.window.hear(pressed).expect("it hears");
    let stands = record(&mut caller);
    let moved = stands["touched"].as_u64().unwrap_or_default();
    assert!(moved > touched, "a press of the pointer: {stands}");
}
