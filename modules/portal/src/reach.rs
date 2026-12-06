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
    answering(move |asked| answered(&reach, asked), answer)
}

/// The thread itself, over whatever answers one thing asked.
fn answering(
    ask: impl Fn(Asked) -> Answered + Send + 'static,
    answer: impl Fn(Answered) + Send + 'static,
) -> Sender<Asked> {
    let (asked, asks) = mpsc::channel();
    thread::spawn(move || {
        while let Some(asked) = newest(&asks, &ask, &answer) {
            answer(ask(asked));
        }
    });
    asked
}

/// The next thing to answer: the last of what's waiting, with every join
/// passed on the way answered first; none once nobody is left to ask.
fn newest(
    asks: &Receiver<Asked>,
    ask: &impl Fn(Asked) -> Answered,
    answer: &impl Fn(Answered),
) -> Option<Asked> {
    let mut asked = asks.recv().ok()?;
    while let Ok(next) = asks.try_recv() {
        if matches!(asked, Asked::Join(_)) {
            answer(ask(asked));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cells::Standing;

    fn cell(address: &str) -> Cell {
        Cell {
            address: address.to_owned(),
            name: address.to_owned(),
            session: format!("id-{address}"),
            standing: Standing::Quiet,
        }
    }

    #[test]
    fn a_look_gives_way_to_what_s_asked_after_it_and_a_join_is_always_answered() {
        let (started, starts) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let (answer, answers) = mpsc::channel();
        // The node standing in is slow over the first cell alone: it
        // says when it's asked, and answers once it's let.
        let ask = move |asked: Asked| match asked {
            Asked::Look(cell) => {
                if cell.address == "FIRST1" {
                    started.send(()).expect("the test waits");
                    released.recv().expect("the test lets it go");
                }
                Answered::Seen(cell.address, None)
            }
            Asked::Join(cell) => Answered::Words(Box::new(cell), Ok(vec![])),
        };
        let asked = answering(ask, move |answered| {
            let said = match answered {
                Answered::Seen(address, _) => format!("seen {address}"),
                Answered::Words(cell, _) => format!("words {}", cell.address),
            };
            answer.send(said).expect("the test hears");
        });
        asked.send(Asked::Look(cell("FIRST1"))).expect("it's asked");
        starts.recv().expect("the first is asked of the node");
        // All of these wait while the node is slow over the first.
        for later in [
            Asked::Look(cell("PASSED")),
            Asked::Join(cell("JOINED")),
            Asked::Look(cell("PASSED")),
            Asked::Join(cell("LATEST")),
            Asked::Look(cell("RESTED")),
        ] {
            asked.send(later).expect("it's asked");
        }
        // With nobody left to ask, the thread ends once it has answered.
        drop(asked);
        release.send(()).expect("the node is let go");
        let said: Vec<String> = answers.iter().collect();
        assert_eq!(
            said,
            ["seen FIRST1", "words JOINED", "words LATEST", "seen RESTED"]
        );
    }
}
