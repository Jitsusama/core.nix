//! What the window asks the node of one cell while it stays open: the
//! cell's session, to show beside the finder's list, and the words that
//! join it, to open it in the window's place. Each is a round trip to the
//! node's socket, so they are asked on a thread of their own and answered
//! to the window as they come, and a key never waits on the node.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use serde_json::Value;
use terminal_kit::Failure;

use crate::cells::{self, Asks, Cell};
use crate::node::{self, Node};

/// The node a window's cells are read from, and how a join asks it.
#[derive(Clone, Debug)]
pub struct Reach {
    pub node: Node,
    /// The node's socket, where the portal was given one.
    pub socket: Option<String>,
}

impl Reach {
    /// A cell's session, as the node holds it now.
    ///
    /// # Errors
    ///
    /// The node isn't answering, or holds no such session.
    pub fn session(&self, cell: &Cell) -> Result<Value, Failure> {
        node::session(&self.node, &cell.session)
    }

    /// The words that join a cell.
    ///
    /// # Errors
    ///
    /// The node isn't answering, or the cell has nothing to join
    /// (`cells::joining`).
    pub fn words(&self, cell: &Cell) -> Result<Vec<String>, Failure> {
        let asks = Asks {
            realm: self.node.realm.as_deref(),
            socket: self.socket.as_deref(),
        };
        cells::joining(&self.session(cell)?, asks, cell)
    }
}

/// One thing the window asks.
#[derive(Debug)]
pub enum Asked {
    /// A cell's session, to look at.
    Look(Cell),
    /// The words that join a cell.
    Join(Cell),
}

/// One answer to the window.
#[derive(Debug)]
pub enum Answered {
    /// The session of the cell at an address, or nothing where the node
    /// gave none.
    Seen(String, Option<Value>),
    /// The words that join a cell, or why nothing joins it.
    Words(Box<Cell>, Result<Vec<String>, Failure>),
}

/// Starts the thread that asks, and gives where to send what's asked. A
/// look gives way to anything asked after it, since only the cell the
/// choice rests on is shown; a join is always answered. The thread ends
/// when the window drops what this gives.
pub fn asking(reach: Reach, answer: impl Fn(Answered) + Send + 'static) -> Sender<Asked> {
    let (ask, asks) = mpsc::channel();
    thread::spawn(move || {
        while let Some(asked) = newest(&asks, &reach, &answer) {
            answer(answered(&reach, asked));
        }
    });
    ask
}

/// The next thing to answer: the last of what's waiting, with every join
/// passed on the way answered first; none once nobody is left to ask.
fn newest(asks: &Receiver<Asked>, reach: &Reach, answer: &impl Fn(Answered)) -> Option<Asked> {
    let mut asked = asks.recv().ok()?;
    while let Ok(next) = asks.try_recv() {
        if matches!(asked, Asked::Join(_)) {
            answer(answered(reach, asked));
        }
        asked = next;
    }
    Some(asked)
}

fn answered(reach: &Reach, asked: Asked) -> Answered {
    match asked {
        // A session the node can't give is shown as nothing said, which
        // is what the list beside it already shows.
        Asked::Look(cell) => Answered::Seen(cell.address.clone(), reach.session(&cell).ok()),
        Asked::Join(cell) => {
            let words = reach.words(&cell);
            Answered::Words(Box::new(cell), words)
        }
    }
}
