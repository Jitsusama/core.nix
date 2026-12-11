//! What the window asks the node while it stays open: one cell's
//! session, watched while the finder's choice rests on it, to show
//! beside the list; the words that join it, to open it in the window's
//! place; since when each cell that needs Joel has, which orders
//! them; and what every cell's session keeps above its prompt, which
//! a search across them reads. Each waits on the node's socket, so
//! they are asked on threads of their own and answered to the window
//! as they come, and a key never waits on the node. The cells Joel
//! said to close are closed on a thread of their own too, each one
//! asked: what's asked there gives way to nothing. Nor does what
//! the desktop's shell is handed, on one more, to bring back cells
//! he closed (shell.rs). What the cells wrote is read on a thread
//! too, from the logs pi keeps of their sessions on this machine
//! (wrote.rs): a long session's log is hundreds of megabytes. A
//! cell with no log here is asked of the node on one more (far.rs),
//! once what's typed has stood a moment: the node has a reader on
//! the cell's machine search for it, which takes as long as that
//! reader does. New work he says to start is asked of the node's
//! command on one more (sprout.rs), which answers once a session
//! of it is present, and so is which session holds it.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::watch::Held;
use serde_json::Value;
use terminal_kit::{Exit, Failure};

use crate::cells::{self, Asks, Cell, Waits, Wants};
use crate::far::{self, Ask, Told};
use crate::node::{self, Node, Watched};
use crate::places::{self, Kept, Places};
use crate::shell::{self, Back};
use crate::sprout::{self, Sprout, Started};
use crate::wrote::{Logs, Written};

/// How long what's typed stands before the node is asked what cells
/// with no log here wrote that holds it: a word typed a letter at a
/// time is then one ask, and not one a letter.
const SETTLED: Duration = Duration::from_millis(200);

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

    /// Closes a cell as Joel, and gives its session as the node held
    /// it just before: where it ran and in which folder, which is
    /// what brings it back (shell.rs). None where the node didn't
    /// say it, which stops no close.
    ///
    /// # Errors
    ///
    /// The node isn't answering, or refused to close it.
    pub fn closes(&self, cell: &Cell) -> Ended {
        let session = self.session(cell).ok();
        node::close(&self.node, &cell.address).map(|()| session)
    }

    /// The folder a cell works in, where the node says this machine
    /// runs it: where new work asked from that cell is asked from
    /// (sprout.rs). None where the node doesn't say.
    pub fn works_in(&self, cell: &Cell) -> Option<PathBuf> {
        sprout::folder(&self.session(cell).ok()?)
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

/// What became of a cell Joel said to close: its session as the node
/// held it just before, where it said one, or why it wasn't closed.
pub type Ended = Result<Option<Value>, Failure>;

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
    /// How every session the node holds stands.
    States,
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
    /// The node's sessions, each with how it stands, or nothing
    /// where the node didn't say.
    States(Option<Vec<Value>>),
    /// What became of cells Joel said to close: each the node was
    /// asked to, with why not where it wasn't closed, and those it
    /// was never asked to, the node having stopped answering.
    Closed {
        asked: Vec<(Cell, Ended)>,
        unasked: Vec<Cell>,
    },
    /// What became of cells he closed and said to bring back, each
    /// with what the shell was handed to reopen it by: that it took
    /// them, or why not.
    Reopened(Vec<(Cell, Back)>, Result<(), Failure>),
    /// What each session asked of wrote, as its log on this machine
    /// holds it now; a session with no log here is none of them.
    Wrote(Written),
    /// The sessions asked of that have no log on this machine, said
    /// each time the logs have been read through: what those wrote
    /// is the node's to say.
    Unlogged(Vec<String>),
    /// What the node answered of the sessions with no log here, and
    /// what it was asked.
    Far(Ask, Told),
    /// What became of new work he said to start, with the cell the
    /// window showed as he said it and the work as he said it: that
    /// it started, or why not, in parts for the line.
    Sprouted(Box<Cell>, Sprout, Result<Started, Vec<String>>),
    /// The session that holds a start, by its id, or nothing where
    /// the node lists none that does yet, or didn't say.
    Held(Started, Option<String>),
    /// What could finish the place he had typed so far for new
    /// work, each a whole answer, with what he had typed and whether
    /// he went back from it: or why none can be offered.
    Places(String, bool, Result<Vec<String>, String>),
    /// What could finish the place he had typed so far, to list and
    /// write none, with what he had typed: or why none can be.
    Fit(String, Result<Vec<String>, String>),
}

/// One thing asked of new work.
#[derive(Debug)]
pub enum Sprouting {
    /// To start it, asked from the cell the window shows.
    Start(Sprout, Cell),
    /// Which session holds what was started, where the node that
    /// started it said no address.
    Find(Started),
    /// What could finish the place typed so far, and whether he
    /// went back from the line as typed.
    Places(String, bool),
    /// What could finish the place typed so far, to list as typed.
    Fit(String),
}

/// Starts the thread that has the node's command start new work,
/// and gives where to send it. Every one sent is asked, in the order
/// sent, however slow the node: he said each, so none gives way.
/// The work is asked from the folder the node says the cell shown
/// works in, where it runs here (sprout.rs); a node that doesn't
/// say leaves it asked from where the portal stands. The places new
/// work can begin in are the node's to list, read the first time one
/// is completed or named and kept while the window lives.
pub fn sprouting(reach: Reach, answer: impl Fn(Answered) + Send + 'static) -> Sender<Sprouting> {
    let kept = Kept::default();
    each(
        move |asked| match asked {
            Sprouting::Start(new, from) => {
                let folder = reach.works_in(&from);
                let within = asked_in(&kept, || Places::here(reach.asks()), &new);
                let started = sprout::start(reach.asks(), &within, folder.as_deref());
                Answered::Sprouted(Box::new(from), new, started)
            }
            // Tab has the node asked where none are kept; a letter
            // typed is spared a read that just failed (places/kept.rs).
            Sprouting::Places(typed, back) => {
                let found = kept.with(|| Places::here(reach.asks()), |all| all.complete(&typed));
                Answered::Places(typed, back, found.and_then(|found| found))
            }
            Sprouting::Fit(typed) => {
                let (now, read) = (Instant::now(), || Places::here(reach.asks()));
                let found = kept.as_typed(now, read, |all| all.complete(&typed));
                Answered::Fit(typed, found.and_then(|found| found))
            }
            Sprouting::Find(started) => {
                let sessions = node::holds(&reach.node).unwrap_or_default();
                let holder = sprout::holder(&sessions, &started);
                Answered::Held(started, holder)
            }
        },
        answer,
    )
}

/// The work as the node is asked for it: a place he named is said
/// as the node takes one (`Places::said`: a checkout by its folder,
/// a `~` as his home), which no shell does on the way. Where the
/// node's places can't be read the place goes as he typed it, and
/// the node says what it makes of that. An answer of no repository
/// is the folder such work begins in (`places::housed`), read or not.
fn asked_in(kept: &Kept, read: impl FnOnce() -> Result<Places, String>, new: &Sprout) -> Sprout {
    let said = |place: &str| {
        let place = places::housed(place);
        let known = kept.with(read, |places| places.said(place));
        known.unwrap_or_else(|_unread| place.to_owned())
    };
    Sprout {
        words: new.words.clone(),
        place: new.place.as_deref().map(said),
    }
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
    each(
        move |cells| closed(|cell| reach.closes(cell), cells),
        answer,
    )
}

/// Starts the thread that has the desktop's shell bring back cells
/// he closed, and gives where to send them, each with what reopens
/// it. As with those closed, every lot sent is handed over, in the
/// order sent, however slow the shell.
pub fn reopening(answer: impl Fn(Answered) + Send + 'static) -> Sender<Vec<(Cell, Back)>> {
    each(|shut| brought(shell::reopen, shut), answer)
}

/// Starts the thread that reads what sessions wrote from their logs
/// under `folder`, pi's sessions folder, and gives where to send the
/// ids of the sessions to read. What's asked gives way to what's
/// asked after it, and a log read once is read on from where it was
/// left, so asking again costs what was added. It answers as each
/// session's log is read, since the first read of many takes long.
pub fn recalling(
    folder: Option<PathBuf>,
    answer: impl Fn(Answered) + Send + 'static,
) -> Sender<Vec<String>> {
    let (asked, asks) = mpsc::channel::<Vec<String>>();
    thread::spawn(move || {
        let mut logs = Logs::of(folder);
        while let Some(sessions) = newest(&asks) {
            logs.read(&sessions, |written| answer(Answered::Wrote(written)));
            answer(Answered::Unlogged(logs.without(&sessions)));
        }
    });
    asked
}

/// Starts the thread that asks the node what sessions with no log
/// on this machine wrote, and gives where to send what to ask. What
/// is asked gives way to what's asked after it, and is asked only
/// once nothing more has been for a moment, so a node is asked for
/// the words he stopped at. The thread ends when the window drops
/// what this gives.
pub fn recalling_afar(reach: Reach, answer: impl Fn(Answered) + Send + 'static) -> Sender<Ask> {
    let (asked, asks) = mpsc::channel::<Ask>();
    thread::spawn(move || {
        while let Some(ask) = settled(&asks, SETTLED) {
            let told = far::asked(&reach.node, &ask);
            answer(Answered::Far(ask, told));
        }
    });
    asked
}

/// Hands the shell what reopens each of `shut`, and says what became
/// of them.
fn brought(reopen: impl Fn(&[Back]) -> Result<(), Failure>, shut: Vec<(Cell, Back)>) -> Answered {
    let backs: Vec<Back> = shut.iter().map(|(_, back)| back.clone()).collect();
    let opened = reopen(&backs);
    Answered::Reopened(shut, opened)
}

/// The thread itself, over whatever is done with each thing said:
/// every one in turn, none giving way.
fn each<Said: Send + 'static>(
    does: impl Fn(Said) -> Answered + Send + 'static,
    answer: impl Fn(Answered) + Send + 'static,
) -> Sender<Said> {
    let (said, all) = mpsc::channel::<Said>();
    thread::spawn(move || {
        for one in all {
            answer(does(one));
        }
    });
    said
}

/// Closes `cells` in turn, and says what became of each. A node that
/// doesn't answer for one isn't asked for those after it: each would
/// wait as long to hear the same, and they are said as never asked,
/// which is not what the one it didn't answer for is.
fn closed(close: impl Fn(&Cell) -> Ended, cells: Vec<Cell>) -> Answered {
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

/// The next thing to answer once nothing more has been asked for
/// `still`: the last of what was; none once nobody is left to ask.
fn settled<Asked>(asks: &Receiver<Asked>, still: Duration) -> Option<Asked> {
    let mut asked = asks.recv().ok()?;
    loop {
        match asks.recv_timeout(still) {
            Ok(next) => asked = next,
            Err(RecvTimeoutError::Timeout) => return Some(asked),
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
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
        Asked::States => Answered::States(node::states(&reach.node)),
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
    fn a_place_he_named_is_asked_for_as_the_node_takes_one_or_as_typed_where_none_is_read() {
        let read = || {
            let listed = r#"{"Ok":{"Places":[{"name":"~/src/core.nix",
                "folder":"/home/joel/src/core.nix","kind":"checkout","out":false}]}}"#;
            let listed = listed.replace('\n', "");
            let home = Some(PathBuf::from("/home/joel"));
            Places::read(Asks::default(), home, Box::new(move |_| Ok(listed.clone())))
        };
        let new = |place: Option<&str>| Sprout {
            words: "mend it".to_owned(),
            place: place.map(str::to_owned),
        };
        let within = asked_in(&Kept::default(), read, &new(Some("~/src/core.nix/modules")));
        assert_eq!(within, new(Some("/home/joel/src/core.nix/modules")));
        // Work that names no place has the node's places left unread.
        let unread = || panic!("the places were read for work that named none");
        assert_eq!(asked_in(&Kept::default(), unread, &new(None)), new(None));
        // A node that lists none leaves the place as he typed it.
        let silent = || Err("the node didn't answer".to_owned());
        let typed = new(Some("~/src/core.nix"));
        assert_eq!(asked_in(&Kept::default(), silent, &typed), typed);
        // No repository is asked for as the folder such work begins
        // in, below his home where the node's places say where that
        // is, and from `~` where they don't, which the node reads.
        let scratch = ".cache/pi/agentic-harness.pi/quest-workspace";
        let within = asked_in(&Kept::default(), read, &new(Some("none")));
        assert_eq!(within, new(Some(&format!("/home/joel/{scratch}"))));
        let within = asked_in(&Kept::default(), silent, &new(Some("None")));
        assert_eq!(within, new(Some(&format!("~/{scratch}"))));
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
            Ok(None)
        };
        let in_turn = move |cells| closed(&close, cells);
        let said = each(in_turn, move |answered| {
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
            _ => Ok(None),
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
    fn the_shell_is_handed_what_reopens_each_cell_and_its_answer_goes_with_them() {
        let back = |id: &str| Back {
            id: id.to_owned(),
            folder: format!("/home/joel/{id}"),
            fence: None,
        };
        let shut = vec![
            (cell("GATE01"), back("0d6c")),
            (cell("ROOMS1"), back("0e7d")),
        ];
        let handed = std::cell::RefCell::new(Vec::new());
        let reopen = |backs: &[Back]| {
            handed.borrow_mut().extend(backs.to_vec());
            Err(Failure::new(Exit::Refused, "the shell didn't reopen it"))
        };
        let Answered::Reopened(cells, opened) = brought(reopen, shut.clone()) else {
            panic!("not what became of cells brought back");
        };
        assert_eq!(handed.into_inner(), [back("0d6c"), back("0e7d")]);
        assert_eq!(cells, shut, "the cells it was asked of go with its answer");
        assert_eq!(opened.map_err(|no| no.exit), Err(Exit::Refused));
        let took = brought(|_| Ok(()), shut);
        assert!(
            matches!(took, Answered::Reopened(_, Ok(()))),
            "a shell that took them is said to have refused: {took:?}"
        );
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
            Asked::States => Answered::States(None),
        };
        let asked = answering(ask, move |answered| {
            let said = match answered {
                Answered::Seen(id, _) => format!("seen {id}"),
                Answered::Words(cell, _) => format!("words {}", cell.address),
                Answered::Waited(..) => "waits".to_owned(),
                Answered::Lines(_) => "lines".to_owned(),
                Answered::States(_) => "states".to_owned(),
                Answered::Closed { .. } => "closed".to_owned(),
                Answered::Reopened(..) => "reopened".to_owned(),
                Answered::Wrote(_) => "wrote".to_owned(),
                Answered::Unlogged(_) => "unlogged".to_owned(),
                Answered::Far(..) => "far".to_owned(),
                Answered::Sprouted(..) => "sprouted".to_owned(),
                Answered::Held(..) => "held".to_owned(),
                Answered::Places(..) => "places".to_owned(),
                Answered::Fit(..) => "fit".to_owned(),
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

    #[test]
    fn what_sessions_wrote_is_read_from_their_logs_on_a_thread_of_its_own() {
        use crate::wrote::{Folder, typed};
        let folder = Folder::of("reach");
        let said = [typed("e1", "Hello there")];
        folder.log("--src--/2026-12-09T10-00-00-000Z_s1.jsonl", None, &said);
        let (answer, answers) = mpsc::channel();
        let asked = recalling(Some(folder.0.clone()), move |answered| {
            answer.send(answered).expect("the test hears");
        });
        let sessions = vec!["s1".to_owned(), "s2".to_owned()];
        asked.send(sessions).expect("it's asked");
        // With nobody left to ask, the thread ends once it has answered.
        drop(asked);
        let wrote = |answered| match answered {
            Answered::Wrote(written) => written
                .iter()
                .map(|(session, wrote)| format!("{session}: {}", wrote[0].words))
                .collect::<Vec<String>>(),
            other => vec![format!("{other:?}")],
        };
        let said: Vec<Vec<String>> = answers.iter().map(wrote).collect();
        // As the one log is read, and once all asked of are; then
        // which of them has no log here, whose words the node is
        // asked for.
        let read = vec!["s1: Hello there".to_owned()];
        let unlogged = vec!["Unlogged([\"s2\"])".to_owned()];
        assert_eq!(said, [read.clone(), read, unlogged], "what the logs hold");
    }

    #[test]
    fn what_s_typed_is_asked_of_the_node_once_it_has_stood_a_moment() {
        let still = Duration::from_millis(20);
        let (asked, asks) = mpsc::channel();
        for typed in ["k", "ke", "key"] {
            asked.send(typed).expect("it's asked");
        }
        assert_eq!(settled(&asks, still), Some("key"), "the last typed");
        // One thing asked is answered once nothing follows it, and
        // with nobody left to ask there is nothing to answer.
        asked.send("keys").expect("it's asked");
        assert_eq!(settled(&asks, still), Some("keys"), "what stood");
        drop(asked);
        assert_eq!(settled(&asks, still), None, "nobody is left to ask");
        // What a window asked as it closed is asked of no node.
        let (asked, asks) = mpsc::channel();
        asked.send("k").expect("it's asked");
        drop(asked);
        assert_eq!(settled(&asks, still), None, "its window has gone");
    }
}
