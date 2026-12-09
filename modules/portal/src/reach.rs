//! What the window asks the node while it stays open: one cell's
//! session, watched while the finder's choice rests on it, to show
//! beside the list; the words that join it, to open it in the window's
//! place; since when each cell that needs Joel has, which orders
//! them; and what every cell's session keeps above its prompt, which
//! a search across them reads. Each waits on the node's socket, so
//! they are asked on threads of their own and answered to the window
//! as they come, and a key never waits on the node. The cells Joel
//! said to close are closed on a thread of their own too, each one
//! asked: what's asked there gives way to nothing.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use daemon_serve::watch::Held;
use serde_json::Value;
use terminal_kit::{Exit, Failure};

use crate::cells::{self, Asks, Cell, Waits, Wants};
use crate::node::{self, Node, Watched};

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
    /// The node isn't answering, refused to say the session, or holds
    /// no such session.
    pub fn session(&self, cell: &Cell) -> Result<Value, Failure> {
        node::session(&self.node, &cell.session)
    }

    /// A cell's session watched: `answer` hears it as the node first
    /// says it and at each change, and that the node gave nothing
    /// where it holds none, won't say it, or isn't there to watch. The
    /// watch is open until what this gives is dropped.
    fn look(&self, cell: &Cell, answer: &Arc<Answers>) -> Option<Watched> {
        let seen = |id: &str, session| Answered::Seen(id.to_owned(), session);
        let (id, hears) = (cell.session.clone(), Arc::clone(answer));
        let watched = node::watching(&self.node, &cell.session, move |session| {
            hears(seen(&id, session));
        });
        if watched.is_err() {
            answer(seen(&cell.session, None));
        }
        watched.ok()
    }

    /// Since when each of the cells that need Joel has, as the node's
    /// sessions say it now.
    ///
    /// # Errors
    ///
    /// The node isn't answering, or refused to list its sessions.
    pub fn waits(&self, wants: &Wants) -> Result<Waits, Failure> {
        Ok(cells::waits(wants, &node::waits(&self.node)?))
    }

    /// The words that join a cell.
    ///
    /// # Errors
    ///
    /// The node isn't answering, or the cell has nothing to join
    /// (`cells::joining`).
    pub fn words(&self, cell: &Cell) -> Result<Vec<String>, Failure> {
        cells::joining(&self.session(cell)?, self.asks(), cell)
    }

    /// How a join asks this node.
    fn asks(&self) -> Asks<'_> {
        Asks {
            realm: self.node.realm.as_deref(),
            socket: self.socket.as_deref(),
        }
    }

    /// The words that join a cell, or why this cell has none, for one
    /// of several asked in a row: a node that isn't answering is told
    /// apart from a cell that can't be joined, since the first is as
    /// true of every cell after it and each would wait as long to hear
    /// it. A node that answers it won't say this cell's session has
    /// answered, and said nothing of the next, so that is this cell's.
    ///
    /// # Errors
    ///
    /// The node isn't answering: nothing listens, or it says nothing
    /// in time, or hangs up, or says what can't be read.
    pub fn joins(&self, cell: &Cell) -> Result<Result<Vec<String>, Failure>, Failure> {
        let answered = told_apart(self.session(cell))?;
        Ok(answered.and_then(|session| cells::joining(&session, self.asks(), cell)))
    }
}

/// Since when each cell held that needs Joel has, read from the node
/// now, before a window is open to ask it on a thread: for the cell a
/// bare portal opens on and the cells Tab offers. None where the node
/// didn't say, which leaves them placed by the turns they took.
/// Nothing is asked where no cell needs him.
pub fn waits(node: &Node, held: &Held) -> Option<Waits> {
    let wants = cells::wants(held);
    if wants.is_empty() {
        return Some(Waits::new());
    }
    node::waits(node)
        .ok()
        .map(|sessions| cells::waits(&wants, &sessions))
}

/// What the node said of a session, with a node that didn't answer told
/// apart from one that answered: that it holds no such session, or
/// that it won't say this one.
fn told_apart(session: Result<Value, Failure>) -> Result<Result<Value, Failure>, Failure> {
    match session {
        Err(silent) if silent.exit == Exit::Unavailable => Err(silent),
        answered => Ok(answered),
    }
}

/// What hears each answer to the window, from whichever thread has
/// one.
type Answers = dyn Fn(Answered) + Send + Sync;

/// One thing the window asks.
#[derive(Debug)]
pub enum Asked {
    /// The words that join a cell.
    Join(Cell),
    /// Since when each of the cells that need Joel has.
    Waits(Wants),
    /// What every cell's session keeps above its prompt.
    Lines,
}

/// One answer to the window.
#[derive(Debug)]
pub enum Answered {
    /// A session by its id as the node says it now, said again at
    /// each change while its cell is looked at, or nothing where the
    /// node gave none. It goes by the session and not its cell, so
    /// what a watch said late, of a session the cell has since ceased
    /// to be, is told apart from what the cell's session says.
    Seen(String, Option<Value>),
    /// The words that join a cell, or why nothing joins it.
    Words(Box<Cell>, Result<Vec<String>, Failure>),
    /// Since when each of the cells asked of has needed Joel, or
    /// nothing where the node didn't say.
    Waited(Wants, Option<Waits>),
    /// The node's sessions, each with the lines it keeps above its
    /// prompt, or nothing where the node didn't say.
    Lines(Option<Vec<Value>>),
    /// What became of cells Joel said to close: each the node was
    /// asked to, with why not where it wasn't closed, and those it
    /// was never asked to, the node having stopped answering.
    Closed {
        asked: Vec<(Cell, Result<(), Failure>)>,
        unasked: Vec<Cell>,
    },
}

/// Starts the thread that watches the session of the cell the
/// finder's choice rests on, and gives where to send which cell that
/// is, or that it rests on none. One session is watched at a time:
/// the watch of a cell is dropped as another is looked at, or none,
/// and when the window drops what this gives, so a node is never left
/// holding a watch nobody reads. A cell looked at gives way to one
/// looked at after it, as what's asked does.
pub fn looking(
    reach: Reach,
    answer: impl Fn(Answered) + Send + Sync + 'static,
) -> Sender<Option<Cell>> {
    let answer: Arc<Answers> = Arc::new(answer);
    let (looked, looks) = mpsc::channel::<Option<Cell>>();
    thread::spawn(move || {
        let mut watched = None;
        while let Some(cell) = newest(&looks) {
            // The old watch is shut before the new one opens.
            drop(watched.take());
            watched = cell.and_then(|cell| reach.look(&cell, &answer));
        }
    });
    looked
}

/// Starts the thread that asks, and gives where to send what's asked.
/// Whatever is asked gives way to what's asked after it: a cell is
/// opened only while no key has been pressed since it was chosen,
/// which anything asked later took. So a node that is slow is waited
/// on once, for what's wanted now. The window starts one for what it
/// asks of a cell and another for the waits, so neither gives way to
/// the other. The thread ends when the window drops what this gives.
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
        while let Some(asked) = newest(&asks) {
            answer(ask(asked));
        }
    });
    asked
}

/// Starts the thread that closes cells, and gives where to send the
/// cells Joel said to close. Every one sent is closed, in the order
/// sent: he was asked about each and answered, so none gives way to
/// what's sent after it, however slow the node. The thread ends when
/// the window drops what this gives.
pub fn closing(reach: Reach, answer: impl Fn(Answered) + Send + 'static) -> Sender<Vec<Cell>> {
    each(move |cell| node::close(&reach.node, &cell.address), answer)
}

/// The thread itself, over whatever closes one cell.
fn each(
    close: impl Fn(&Cell) -> Result<(), Failure> + Send + 'static,
    answer: impl Fn(Answered) + Send + 'static,
) -> Sender<Vec<Cell>> {
    let (said, closes) = mpsc::channel::<Vec<Cell>>();
    thread::spawn(move || {
        for cells in closes {
            answer(closed(&close, cells));
        }
    });
    said
}

/// Closes `cells` in turn, and says what became of each. A node that
/// doesn't answer for one isn't asked for those after it: each would
/// wait as long to hear the same, and they are said as never asked,
/// which is not what the one it didn't answer for is.
fn closed(close: impl Fn(&Cell) -> Result<(), Failure>, cells: Vec<Cell>) -> Answered {
    let mut asked = Vec::new();
    let mut cells = cells.into_iter();
    for cell in cells.by_ref() {
        let ended = close(&cell);
        let silent = matches!(&ended, Err(failure) if failure.exit == Exit::Unavailable);
        asked.push((cell, ended));
        if silent {
            break;
        }
    }
    Answered::Closed {
        asked,
        unasked: cells.collect(),
    }
}

/// The next thing to answer: the last of what's waiting; none once
/// nobody is left to ask.
fn newest<Asked>(asks: &Receiver<Asked>) -> Option<Asked> {
    let mut asked = asks.recv().ok()?;
    while let Ok(next) = asks.try_recv() {
        asked = next;
    }
    Some(asked)
}

fn answered(reach: &Reach, asked: Asked) -> Answered {
    match asked {
        Asked::Join(cell) => {
            let words = reach.words(&cell);
            Answered::Words(Box::new(cell), words)
        }
        // Waits the node can't give stay unread, which the window says
        // in words where it would say them.
        Asked::Waits(wants) => {
            let since = reach.waits(&wants).ok();
            Answered::Waited(wants, since)
        }
        Asked::Lines => Answered::Lines(node::lines(&reach.node)),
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
            quest: String::new(),
        }
    }

    #[test]
    fn a_node_that_didn_t_answer_is_told_apart_from_a_session_it_doesn_t_hold() {
        let silent = Failure::new(Exit::Unavailable, "the node isn't answering");
        let told = told_apart(Err(silent)).map(|_| ());
        assert_eq!(
            told.map_err(|silent| silent.exit),
            Err(Exit::Unavailable),
            "a node that didn't answer was taken for an answer"
        );
        let unheld = Failure::new(Exit::NotFound, "the node holds no session for that cell");
        let told = told_apart(Err(unheld)).map_err(|silent| silent.exit);
        assert_eq!(
            told.map(|answered| answered.map_err(|unheld| unheld.exit)),
            Ok(Err(Exit::NotFound)),
            "a session the node doesn't hold was taken for its silence"
        );
        let unsaid = Failure::new(Exit::Refused, "the node refused to say session s1");
        let told = told_apart(Err(unsaid)).map_err(|silent| silent.exit);
        assert_eq!(
            told.map(|answered| answered.map_err(|unsaid| unsaid.exit)),
            Ok(Err(Exit::Refused)),
            "a session the node wouldn't say was taken for its silence"
        );
        let held = told_apart(Ok(Value::Null)).map_err(|silent| silent.exit);
        assert_eq!(held.map(|answered| answered.is_ok()), Ok(true));
    }

    #[test]
    fn every_cell_he_said_to_close_is_closed_in_turn_however_slow_the_node() {
        let (started, starts) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let (answer, answers) = mpsc::channel();
        // Slow over the first cell alone, as the node standing in for
        // what's asked is below: here nothing gives way while it is.
        let close = move |cell: &Cell| {
            if cell.address == "FIRST1" {
                started.send(()).expect("the test waits");
                released.recv().expect("the test lets it go");
            }
            Ok(())
        };
        let said = each(close, move |answered| {
            let Answered::Closed { asked, unasked } = answered else {
                panic!("not what became of cells closed: {answered:?}");
            };
            let closed: Vec<String> = asked.into_iter().map(|(cell, _)| cell.address).collect();
            let heard = (closed.join(" "), unasked.len());
            answer.send(heard).expect("the test hears");
        });
        said.send(vec![cell("FIRST1")]).expect("it's said");
        starts.recv().expect("the first is asked of the node");
        for later in [vec![cell("SECOND")], vec![cell("THIRD1"), cell("FOURTH")]] {
            said.send(later).expect("it's said");
        }
        drop(said);
        release.send(()).expect("the node is let go");
        let closed: Vec<(String, usize)> = answers.iter().collect();
        assert_eq!(
            closed,
            [
                ("FIRST1".to_owned(), 0),
                ("SECOND".to_owned(), 0),
                ("THIRD1 FOURTH".to_owned(), 0)
            ],
            "a cell he said to close gave way to one said after it"
        );
    }

    #[test]
    fn a_node_that_stops_answering_is_asked_to_close_no_cell_after_that_one() {
        let close = |cell: &Cell| match cell.address.as_str() {
            "REFUSE" => Err(Failure::new(Exit::Refused, "the node refused")),
            "SILENT" => Err(Failure::new(Exit::Unavailable, "the node isn't answering")),
            _ => Ok(()),
        };
        let said = ["TAKEN1", "REFUSE", "SILENT", "AFTER1", "AFTER2"].map(cell);
        let Answered::Closed { asked, unasked } = closed(close, said.to_vec()) else {
            panic!("not what became of cells closed");
        };
        // A refusal is that cell's alone, and the next is asked.
        let became: Vec<(&str, Option<Exit>)> = asked
            .iter()
            .map(|(cell, ended)| {
                (
                    cell.address.as_str(),
                    ended.as_ref().err().map(|no| no.exit),
                )
            })
            .collect();
        assert_eq!(
            became,
            [
                ("TAKEN1", None),
                ("REFUSE", Some(Exit::Refused)),
                ("SILENT", Some(Exit::Unavailable))
            ]
        );
        let after: Vec<&str> = unasked.iter().map(|cell| cell.address.as_str()).collect();
        assert_eq!(after, ["AFTER1", "AFTER2"], "asked of a silent node");
    }

    #[test]
    fn what_s_asked_gives_way_to_what_s_asked_after_it_while_the_node_is_slow() {
        let (started, starts) = mpsc::channel();
        let (release, released) = mpsc::channel::<()>();
        let (answer, answers) = mpsc::channel();
        // The node standing in is slow over the first cell alone: it
        // says when it's asked, and answers once it's let.
        let ask = move |asked: Asked| match asked {
            Asked::Join(cell) => {
                if cell.address == "FIRST1" {
                    started.send(()).expect("the test waits");
                    released.recv().expect("the test lets it go");
                }
                Answered::Words(Box::new(cell), Ok(vec![]))
            }
            Asked::Waits(wants) => Answered::Waited(wants, None),
            Asked::Lines => Answered::Lines(None),
        };
        let asked = answering(ask, move |answered| {
            let said = match answered {
                Answered::Seen(id, _) => format!("seen {id}"),
                Answered::Words(cell, _) => format!("words {}", cell.address),
                Answered::Waited(..) => "waits".to_owned(),
                Answered::Lines(_) => "lines".to_owned(),
                Answered::Closed { .. } => "closed".to_owned(),
            };
            answer.send(said).expect("the test hears");
        });
        asked.send(Asked::Join(cell("FIRST1"))).expect("it's asked");
        starts.recv().expect("the first is asked of the node");
        // All of these wait while the node is slow over the first.
        for later in [
            Asked::Join(cell("PASSED")),
            Asked::Waits(Wants::new()),
            Asked::Join(cell("GIVEN1")),
            Asked::Join(cell("LATEST")),
        ] {
            asked.send(later).expect("it's asked");
        }
        // With nobody left to ask, the thread ends once it has answered.
        drop(asked);
        release.send(()).expect("the node is let go");
        let said: Vec<String> = answers.iter().collect();
        assert_eq!(
            said,
            ["words FIRST1", "words LATEST"],
            "a slow node was asked what nobody waits for any more"
        );
    }
}
