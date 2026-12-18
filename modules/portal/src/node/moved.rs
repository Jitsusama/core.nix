//! A session with no screen of pi's given one: the steer that asks
//! it, and the thread that asks the node to hand each on, so
//! nothing he types waits on a node that is slow to answer.
//!
//! Such a session is held by a host that draws nothing, and the
//! window shows its record (record/unscreened.rs). The steer is the
//! move its harness takes to plain pi: the session waits until
//! nothing of its own is out, and the pi that tends it in its hold
//! then runs it on pi's own screen. Its harness takes that move
//! only where the node vouches the person's own login asked it, so
//! the steer says it is his and the node says whether it saw so.
//! It names no words of his and so never says `typed`.

use std::sync::mpsc::{self, Sender};
use std::thread;

use serde_json::{Value, json};

use super::{Node, steered};
use crate::cells;

/// One session to be given pi's screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// The cell the node holds for the session.
    pub address: String,
    /// What that cell is called.
    pub by: String,
}

/// How asking the node went for the session of the cell called
/// `by`: handed on, or why not in the node's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub by: String,
    pub went: Result<(), String>,
}

/// The node's ask that has the session at `address` move to plain
/// pi, as the person's own, at `now` in seconds since 1970.
fn to_pi(address: &str, now: i64) -> Value {
    let steer = json!({"act": "move", "to": "pi", "at": cells::stamp(now), "from": "joel"});
    json!({"id": 2, "ask": "steer", "address": address.to_uppercase(), "steer": steer})
}

/// Starts the thread that asks the node to give each session sent
/// it pi's screen, in the order sent, and says how each went.
pub fn moving(node: Node, heard: impl Fn(Moved) + Send + 'static) -> Sender<Move> {
    let (asked, all) = mpsc::channel::<Move>();
    thread::spawn(move || {
        for Move { address, by } in all {
            let went = steered(&node, &to_pi(&address, cells::now()));
            heard(Moved { by, went });
        }
    });
    asked
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_ask_is_a_move_to_plain_pi_said_as_his_with_no_words_and_never_typed() {
        let asked = to_pi("gate01", 1_796_731_200);
        let steer = json!({"act": "move", "to": "pi", "at": "2026-12-08T12:00:00.000Z",
            "from": "joel"});
        let whole = json!({"id": 2, "ask": "steer", "address": "GATE01", "steer": steer});
        assert_eq!(asked, whole, "as the node takes a move of his");
    }

    #[test]
    fn a_move_no_node_took_comes_back_saying_so_and_whose_it_was() {
        let nowhere = Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        };
        let (tell, told) = mpsc::channel();
        let moves = moving(nowhere, move |went| {
            let _ = tell.send(went);
        });
        for by in ["Gate on a Room", "Rooms Link"] {
            let asked = Move {
                address: "GATE01".to_owned(),
                by: by.to_owned(),
            };
            moves.send(asked).expect("the thread stands");
        }
        for by in ["Gate on a Room", "Rooms Link"] {
            let went = told.recv_timeout(Duration::from_secs(30));
            let unanswered = Moved {
                by: by.to_owned(),
                went: Err("the node didn't answer".to_owned()),
            };
            assert_eq!(went, Ok(unanswered), "in the order he asked them");
        }
    }
}
