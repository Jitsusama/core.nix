//! A session asked to take pi's screen, at a node standing in: the
//! ask the node hands on, the session's record watched from then
//! and said as it changes, and the watch let go once the session
//! has pi's screen, as another is asked for, and with the thread.

mod support;

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use portal::node::Node;
use portal::node::moved::{self, Move, Moved, Screen};
use serde_json::{Value, json};
use support::{StandIn, cell, start};
use test_pace::Timed;

/// How long an idle host may take over any one step.
const PATIENCE: Duration = Duration::from_secs(20);

/// A session with no screen of pi's, of the id `id`, at a node
/// that hands a steer on.
fn unscreened(id: &str) -> Value {
    json!({"key": format!("session:{id}"), "state": "idle", "held": "h1",
        "steered": {"machine": "skiff"},
        "presence": {"hosted": {"host": "h1", "conversation": "c1", "drawsNothing": true}}})
}

/// A node standing in that holds the mirror's cell and `sessions`.
fn holding(sessions: Value) -> StandIn {
    let mirror = cell("MIRROR", "\u{3c0} - The Mirror Builds - core.nix", "quiet");
    start(json!([mirror]), sessions)
}

/// The thread that asks `stand_in` for pi's screen, with what it
/// says kept to read.
fn asking(stand_in: &StandIn) -> (Sender<Move>, Receiver<Moved>) {
    let node = Node {
        socket: stand_in.socket.clone(),
        realm: None,
    };
    let (tell, told) = mpsc::channel();
    let moves = moved::moving(node, move |went| {
        let _ = tell.send(went);
    });
    (moves, told)
}

/// The session `id` of the cell at `address`, to be asked for.
fn of(address: &str, id: &str) -> Move {
    Move {
        address: address.to_owned(),
        by: format!("The {address} Builds"),
        session: id.to_owned(),
    }
}

/// What the thread says next, of the cell at `address`.
fn next(told: &Receiver<Moved>, address: &str) -> Result<Screen, String> {
    let said = told.recv_timeout(PATIENCE).expect("the thread says it");
    assert_eq!(said.address, address, "whose it says: {said:?}");
    assert_eq!(said.by, format!("The {address} Builds"), "its name");
    said.went
}

/// Waits until the stand-in has been asked for `opened` watches of
/// a session and `open` of them are open.
fn watched(stand_in: &StandIn, opened: usize, open: usize, what: &str) {
    let started = Timed::start();
    while stand_in.watches() != (opened, open) {
        let now = stand_in.watches();
        assert!(
            started.within(PATIENCE),
            "{what}, and it counts {now:?}: it {}",
            started.said(PATIENCE)
        );
        thread::sleep(Duration::from_millis(10));
    }
}

/// Has the stand-in say the session `id` changed its presence.
fn says(stand_in: &StandIn, id: &str, presence: &Value) {
    let change = json!({"changed": [{"key": format!("session:{id}"), "presence": presence}]});
    let tells = json!({ "tells": change });
    stand_in.say.send(tells).expect("the stand-in hears");
}

#[test]
fn a_session_asked_for_pi_s_screen_is_followed_until_it_has_it_and_then_let_go() {
    let stand_in = holding(json!([unscreened("s2")]));
    let (moves, told) = asking(&stand_in);
    moves.send(of("MIRROR", "s2")).expect("the thread stands");
    assert_eq!(next(&told, "MIRROR"), Ok(Screen::Asked), "handed on");
    watched(&stand_in, 1, 1, "its record was never watched");
    // What the session says holds its move is said as it says it.
    let hosted = json!({"host": "h1", "conversation": "c1", "drawsNothing": true});
    let moving = json!({"to": "pi", "since": "2026-12-08T12:00:00.000Z",
        "holds": "a run under way"});
    says(
        &stand_in,
        "s2",
        &json!({"hosted": hosted, "moving": moving}),
    );
    let waits = Screen::Waits(Some("a run under way".to_owned()));
    assert_eq!(next(&told, "MIRROR"), Ok(waits), "what holds it");
    // On pi's screen it says no longer that it has none, and its
    // record is watched no more.
    says(&stand_in, "s2", &json!({"strip": {}}));
    assert_eq!(next(&told, "MIRROR"), Ok(Screen::Given), "pi's screen");
    watched(&stand_in, 1, 0, "a session on pi's screen is watched still");
}

#[test]
fn another_session_asked_for_and_the_thread_s_end_each_let_the_watch_go() {
    let stand_in = holding(json!([unscreened("s1"), unscreened("s2")]));
    let (moves, told) = asking(&stand_in);
    moves.send(of("MIRROR", "s2")).expect("the thread stands");
    assert_eq!(next(&told, "MIRROR"), Ok(Screen::Asked), "handed on");
    watched(&stand_in, 1, 1, "the mirror's record was never watched");
    // One session is followed: the one last asked for.
    moves.send(of("GATE01", "s1")).expect("the thread stands");
    assert_eq!(next(&told, "GATE01"), Ok(Screen::Asked), "handed on");
    watched(&stand_in, 2, 1, "both are watched, or neither");
    // A window that closed follows nothing.
    drop(moves);
    watched(&stand_in, 2, 0, "a watch outlived what asked");
}

#[test]
fn a_move_the_node_refuses_is_said_in_its_words_and_nothing_is_watched_for_it() {
    // A node that hands no steer on answers that it is none of
    // its asks.
    let mut unsteered = unscreened("s2");
    unsteered["steered"] = Value::Null;
    let stand_in = holding(json!([unsteered]));
    let (moves, told) = asking(&stand_in);
    let refused = Err("not here".to_owned());
    for _ in 0..2 {
        moves.send(of("MIRROR", "s2")).expect("the thread stands");
        assert_eq!(next(&told, "MIRROR"), refused, "in the node's words");
    }
    // The second is asked only once the first is done with.
    assert_eq!(stand_in.watches(), (0, 0), "a refused move is watched");
}
