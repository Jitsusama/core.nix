//! The sessions in the launcher's view, said to the machine's node.
//!
//! A node tells home what only ticks of a session on another machine,
//! its step and strip and usage, far more seldom where no viewer here
//! shows that session (mycelium's link). So the daemon says which it
//! shows, as the node's ask `shows`: the sessions of the place the
//! launcher shows and the cell whose drawer is out, none while it is
//! shut. The shell says the place and the drawer whole, each time
//! either changes (its ask [`ASK`]); never the rows on screen, which
//! move at every scroll. This is no kin of what the portals show,
//! which asks.rs keeps as whom he was with.
//!
//! Said whole once on each connection to the node, an empty set too,
//! and then only as the set differs from what that connection last
//! took: never on a beat. The connection is this module's own and
//! holds no watch, since what was said stands while it does and ends
//! with it, so a daemon that dies shows nothing by saying nothing.
//!
//! What is shown also says which other machines' nodes are asked what
//! their sessions use (`uses_far.rs`): the machine of the cell whose
//! page is shown, or every machine a live cell runs on while the lens
//! ordered by what each uses is, the first each pace this machine's
//! node is read at and the second far less often, and no other. That
//! ask crosses a link, so a place only watched, or a drawer out
//! elsewhere, asks nothing. So it is with a cell's model calls one by
//! one: the spend watch is asked for them only as the place of a
//! cell's turns comes to be shown (`cell_turns.rs`).
//!
//! All of it is worked out on a thread of its own, from the rows as
//! they were last told and the sessions the loop holds, read beside
//! it. The shell's line never turns the loop. What the shell says is
//! believed only while a watch still holds that place, or that drawer
//! where no such place is said beside it, so a shell that died shows
//! nothing either; the thread is woken as
//! the line changes, as a watch begins or ends and as a making tells
//! a watch something, the last two only while a place or a drawer is
//! said shown.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock, Weak};
use std::thread;
use std::time::{Duration, Instant};

use daemon_serve::serve::Shared;
use serde_json::{Value, json};

use crate::address::capitals;
use crate::cell_turns::asked::{self as turns_asked, Asker, Seen};
use crate::cell_turns::{self, Kept};
use crate::holds::PACE;
use crate::inputs::Inputs;
use crate::ready::{self, Ready};
use crate::session::{Lives, Session};
use crate::uses;
use crate::uses_far::{self, Shown};
use crate::{cell_page, clock, lens, watching};

/// The shell's ask: the place the launcher shows and the drawer out.
pub const ASK: &str = "shown";

/// The node's ask: the sessions this machine's viewers show.
const SHOWS: &str = "shows";

/// The most keys a node takes in one `shows`; one more and it refuses
/// the whole, leaving what was said before standing.
pub const MOST: usize = 256;

/// The least time between two dials of the node, so one that hangs up
/// as it is dialled, or can't be reached, is dialled no oftener: the
/// pace a followed watch opens again at, kept only while the node is
/// away.
const AGAIN: Duration = Duration::from_secs(2);

/// The id the hello on a connection is asked by; each `shows` after it
/// takes the next.
const HELLO: u64 = 1;

/// What the shell last said the launcher shows: a place of the
/// mycelium's by the name its watch says, and the key of a drawer out
/// on a row that place doesn't list. Neither while it is shut.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    place: Option<String>,
    drawer: Option<String>,
}

impl Said {
    /// What the shell's line `said` says is shown, or why it says
    /// nothing readable: a place's name holds no colon and a key does
    /// (ready.rs), and either left out, null or empty is none.
    fn read(said: &Value) -> Result<Self, String> {
        let named = |field: &str, keyed: bool| match &said[field] {
            Value::Null => Ok(None),
            Value::String(name) if name.is_empty() => Ok(None),
            Value::String(name) if name.contains(':') == keyed => Ok(Some(name.clone())),
            _ if keyed => Err(format!("a {ASK} names a `{field}` that is no key")),
            _ => Err(format!("a {ASK} names a `{field}` that is no place's name")),
        };
        Ok(Self {
            place: named("place", false)?,
            drawer: named("drawer", true)?,
        })
    }

    /// Whether it says nothing is shown.
    fn is_none(&self) -> bool {
        self.place.is_none() && self.drawer.is_none()
    }

    /// The line's answer: what was taken, as it was said.
    fn taken(&self) -> Value {
        json!({ASK: {"place": self.place, "drawer": self.drawer}})
    }

    /// The cells it names by address, in the capitals one is matched
    /// by: the cell whose page the place is, and the one whose drawer
    /// is out. Their rows are in no list the place holds.
    fn cells(&self) -> Vec<String> {
        let drawer = self.drawer.as_deref();
        let drawer = drawer.and_then(|key| key.strip_prefix(cell_page::DRAWER));
        self.page()
            .into_iter()
            .chain(drawer.map(capitals))
            .collect()
    }

    /// The cell whose page the place is, by its address in capitals.
    fn page(&self) -> Option<String> {
        let page = self.place.as_deref().map(ready::parts);
        let page = page.filter(|parts| parts.len() == 2 && parts[0] == cell_page::PLACE);
        page.map(|parts| capitals(&parts[1]))
    }

    /// The cell whose turns the place lists, by its address as the
    /// place is named by it.
    fn turns(&self) -> Option<String> {
        let parts = self.place.as_deref().map(ready::parts)?;
        match parts.as_slice() {
            [page, address, list] if page == cell_page::PLACE && list == cell_turns::LIST => {
                Some(address.clone())
            }
            _ => None,
        }
    }
}

/// The sessions whose own machine's node is asked what they use, by
/// that machine: each of `sessions` on another machine, in a hold of
/// its own there ([`uses::asked_of`]), that hasn't ended, and that
/// goes by `page` as its own address, or any of them where `every` is
/// so. The lens ordered by what each cell uses asks of every one: a
/// cell it didn't ask of would have no figure to be ordered by, and
/// could never rise into the rows it shows. Fewer than a node takes
/// in one ask of a machine, none by an id longer than it takes, and
/// of no more machines than are asked at once.
fn far<'a>(page: Option<&str>, every: bool, sessions: impl Iterator<Item = &'a Value>) -> Shown {
    let mut shown: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for session in sessions.map(Session) {
        let address = session.address();
        let own = !address.is_empty() && page == Some(capitals(address).as_str());
        let named = session.lives() != Lives::Closed && (every || own);
        let id = Some(session.id()).filter(|id| !id.is_empty() && id.len() <= uses_far::ID_MOST);
        if let (true, Some(id), Some(machine)) = (named, id, uses::asked_of(session)) {
            shown.entry(machine).or_default().push(id);
        }
    }
    let kept = |(machine, mut named): (&str, Vec<&str>)| {
        named.sort_unstable();
        named.truncate(uses_far::MOST);
        let ids = named.into_iter().map(str::to_owned);
        (machine.to_owned(), ids.collect())
    };
    let machines = shown.into_iter().take(uses_far::MACHINES_MOST);
    machines.map(kept).collect()
}

/// The node's keys of the sessions shown, sorted, and how many are
/// shown in all: each of `sessions` that goes by one of `cells` as its
/// own address and hasn't ended, or that a row of `listed` names by
/// pi's id for it, beside that row's order. A cell's ended sessions
/// went by its address too, and none of them is the one its page or
/// drawer says. Past [`MOST`] fewer are said, never more: those on
/// this machine go first, whose words cross no link, then those that
/// ended, whose presence ticks no more, and then the rows farthest
/// from the one whose drawer is out, about which the rows on screen
/// are, or from the top of the place where it lists no such row.
fn keys<'a>(
    cells: &[String],
    listed: &[(i64, String)],
    sessions: impl Iterator<Item = (&'a str, &'a Value)>,
) -> (Vec<String>, usize) {
    let orders: HashMap<&str, i64> = listed
        .iter()
        .map(|(order, session)| (session.as_str(), *order))
        .collect();
    let named: Vec<(bool, Option<i64>, Session, &str)> = sessions
        .filter_map(|(key, record)| {
            let session = Session(record);
            let address = session.address();
            let own = !address.is_empty()
                && session.lives() != Lives::Closed
                && cells.contains(&capitals(address));
            let order = orders.get(session.id()).copied();
            (own || order.is_some()).then_some((own, order, session, key))
        })
        .collect();
    let own = named.iter().filter(|(own, ..)| *own);
    let about = own.filter_map(|(_, order, ..)| *order).min();
    let about = about.unwrap_or(i64::MIN);
    let mut shown: Vec<(bool, bool, u64, i64, &str)> = named
        .into_iter()
        .map(|(own, order, session, key)| {
            let order = order.unwrap_or(about);
            let away = if own { 0 } else { order.abs_diff(about) };
            let ended = session.lives() == Lives::Closed;
            (session.here(), ended, away, order, key)
        })
        .collect();
    let all = shown.len();
    shown.sort_unstable();
    shown.truncate(MOST);
    let mut keys: Vec<String> = shown.into_iter().map(|(.., key)| key.to_owned()).collect();
    keys.sort_unstable();
    (keys, all)
}

/// What the keys are worked out from, beside the loop: the sessions it
/// holds, each place's rows as last told, and the watches.
pub struct Reads {
    pub inputs: Arc<RwLock<Inputs>>,
    pub ready: Arc<Mutex<Ready>>,
    pub told: Weak<Shared>,
}

impl Reads {
    /// The keys of what `said` shows now, and how many it shows in all
    /// ([`keys`]): of its place only while a watch holds that place's
    /// rows or headline, and of its drawer only beside such a place or
    /// while a watch names its key.
    fn keys(&self, said: &Said) -> (Vec<String>, usize) {
        let held = self.held(said);
        if held.is_none() {
            return (Vec::new(), 0);
        }
        let listed = self.listed(held.place.as_deref());
        let inputs = watching::read(&self.inputs);
        keys(&held.cells(), &listed, inputs.sessions.records())
    }

    /// The sessions `said` shows whose machine's node is asked what
    /// they use ([`far`]): the cell of the page it shows, or every cell
    /// where it shows the lens ordered by what each uses or its fold,
    /// while a watch holds that place. A drawer shows none: its cell's
    /// page says the same, and is one step away.
    fn far(&self, said: &Said) -> (Shown, Duration) {
        let held = self.held(said);
        let page = held.page();
        let every = held.place.as_deref().is_some_and(lens::shows_uses);
        // A page asks its one machine as often as this machine's node
        // is read; the lens asks every machine, so far less often.
        let often = if every { uses_far::LENS_PACE } else { PACE };
        if page.is_none() && !every {
            return (Shown::new(), often);
        }
        let inputs = watching::read(&self.inputs);
        let sessions = inputs.sessions.records().map(|(_, record)| record);
        (far(page.as_deref(), every, sessions), often)
    }

    /// The session each row of `place` names, as it was last told.
    fn listed(&self, place: Option<&str>) -> Vec<(i64, String)> {
        place.map_or_else(Vec::new, |place| {
            let ready = self.ready.lock().unwrap_or_else(PoisonError::into_inner);
            ready.sessions(place)
        })
    }

    /// What of `said` is believed: its place only while a watch holds
    /// that place's rows or headline, and its drawer only beside such a
    /// place or while a watch names its key. Nothing once the daemon's
    /// watches have gone.
    fn held(&self, said: &Said) -> Said {
        let Some(shared) = self.told.upgrade() else {
            return Said::default();
        };
        // The watches are asked with nothing here held, since
        // daemon-serve tells of a watch ending under the lock it
        // answers by.
        let watched = |place: &String| {
            let mut kinds = watching::OF_A_PLACE.iter();
            kinds.any(|kind| shared.watches(kind, place))
        };
        // A drawer is the shell's word as much as its place is, so one
        // said beside a place still watched needs no watch of its own:
        // the shell holds none while the drawer's card is shut.
        let place = said.place.clone().filter(watched);
        let keyed = |key: &String| place.is_some() || shared.keys_watched().contains(key);
        Said {
            drawer: said.drawer.clone().filter(keyed),
            place,
        }
    }

    /// Pi's id for the session of the cell at `address`, found as its
    /// page finds the cell it reads its spend by: the realm's cell that
    /// goes by that address as its own. None where there is none, or it
    /// says no id.
    fn session(&self, address: &str) -> Option<String> {
        let inputs = watching::read(&self.inputs);
        let now = clock::now_ms();
        let ms = i64::try_from(now).unwrap_or(i64::MAX);
        let id = inputs.knowing(now, |known| {
            let realm = crate::realm::Realm::of(&inputs, known, ms);
            let cell = realm.cell(address);
            let cell = cell.filter(|cell| cell.session.address() == address);
            cell.map(|cell| cell.session.id().to_owned())
        });
        id.filter(|id| !id.is_empty())
    }
}

/// What the shell said and what the keys are read from, shared with
/// the thread that says them.
#[derive(Default)]
struct Held {
    said: Mutex<Said>,
    /// None until the loop holds its inputs shared.
    reads: OnceLock<Reads>,
    /// Whether a place or a drawer is said shown, so a making wakes
    /// the thread only then.
    any: AtomicBool,
}

impl Held {
    /// The keys of what is shown now, none until there is something
    /// to read them from.
    fn keys(&self) -> (Vec<String>, usize) {
        // Let go before the watches are asked: the shell's line is
        // taken under the lock daemon-serve answers that by.
        let said = (self.said.lock().unwrap_or_else(PoisonError::into_inner)).clone();
        let reads = self.reads.get();
        reads.map_or_else(|| (Vec::new(), 0), |reads| reads.keys(&said))
    }

    /// The sessions shown whose machine's node is asked what they use,
    /// none until there is something to read them from.
    fn far(&self) -> (Shown, Duration) {
        let said = (self.said.lock().unwrap_or_else(PoisonError::into_inner)).clone();
        let reads = self.reads.get();
        reads.map_or_else(|| (Shown::new(), PACE), |reads| reads.far(&said))
    }

    /// What the launcher shows, as a cell's turns are asked by it
    /// (`cell_turns/asked.rs`): the place of a cell's turns only while
    /// a watch holds it.
    fn seen(&self) -> Seen {
        let said = (self.said.lock().unwrap_or_else(PoisonError::into_inner)).clone();
        if said.is_none() {
            return Seen::Nothing;
        }
        let held = self.reads.get().map(|reads| reads.held(&said));
        let turns = held.and_then(|held| held.turns());
        turns.map_or(Seen::Other, Seen::Turns)
    }
}

/// What the thread that speaks to the node is told.
enum Event {
    /// What is shown may have moved.
    Moved,
    /// The node said this line on the connection of this number.
    Heard(u64, String),
    /// The node hung up the connection of this number.
    Hung(u64),
    /// Nothing holds the view any more.
    Ends,
}

/// What the launcher shows, as the daemon keeps it and says it on.
pub struct InView {
    held: Arc<Held>,
    /// The thread that says it to the node; none where no node is.
    to: Option<Sender<Event>>,
    /// The thread that asks other machines' nodes what the sessions
    /// shown use; none where no node is to ask them through.
    far: Option<SyncSender<()>>,
    /// The thread that asks the spend watch for the turns of the cell
    /// whose place of them is shown; none until it is started.
    turns: OnceLock<Asker>,
}

impl InView {
    /// A view said to nobody, as on a machine that runs no node.
    pub fn untold() -> Self {
        Self {
            held: Arc::default(),
            to: None,
            far: None,
            turns: OnceLock::new(),
        }
    }

    /// A view said to the node at `node`, from now on.
    pub fn told(node: PathBuf) -> Self {
        let held = Arc::new(Held::default());
        let read = Arc::clone(&held);
        let journal = Box::new(|line: &str| eprintln!("{line}"));
        let to = telling(node, move || read.keys(), AGAIN, journal);
        Self {
            held,
            to: Some(to),
            far: None,
            turns: OnceLock::new(),
        }
    }

    /// The same view, with the node at `node` asked from now on what
    /// the sessions it shows use on each other machine, which are
    /// asked of and each answer handed to `tell` until that says its
    /// hearer has gone (`uses_far.rs`).
    #[must_use]
    pub fn asking(
        mut self,
        node: PathBuf,
        tell: impl Fn(uses_far::Said) -> bool + Send + Sync + 'static,
    ) -> Self {
        // One waking kept is enough: it says only to look again.
        let (far, woken) = mpsc::sync_channel(1);
        let read = Arc::clone(&self.held);
        thread::spawn(move || {
            uses_far::ask_while_shown(&node, &woken, || read.far(), tell);
        });
        self.far = Some(far);
        self
    }

    /// Has the spend watch at `socket` asked, from now on, for the
    /// turns of the cell whose place of them the launcher shows, as it
    /// comes to show it and as Earlier is pressed there, each answer
    /// kept in `kept` and `wake` called as that moves
    /// (`cell_turns/asked.rs`). With no socket named none is asked, and
    /// the place says the watch can't be reached. Said once; said again
    /// it changes nothing.
    pub fn pricing(
        &self,
        socket: Option<PathBuf>,
        kept: Arc<Kept>,
        wake: impl Fn() + Send + 'static,
    ) {
        let (seen, session) = (Arc::clone(&self.held), Arc::clone(&self.held));
        let found = move |address: &str| {
            let reads = session.reads.get()?;
            reads.session(address)
        };
        let reads = turns_asked::Reads {
            seen: Box::new(move || seen.seen()),
            session: Box::new(found),
        };
        let _ = self
            .turns
            .get_or_init(|| Asker::start(socket, kept, reads, wake));
    }

    /// Earlier was pressed on the turns of the cell at `address`,
    /// asking those before `before`; nothing where no watch is asked.
    pub fn earlier(&self, address: &str, before: i64) {
        if let Some(turns) = self.turns.get() {
            turns.earlier(address, before);
        }
    }

    /// Takes the shell's line `said` of what the launcher shows, whole,
    /// in place of what it said before, and answers what was taken; a
    /// line of another shape changes nothing and is refused. It turns
    /// no loop: only the thread that says it on is woken.
    pub fn asked(&self, said: &Value) -> Value {
        let said = match Said::read(said) {
            Ok(said) => said,
            Err(why) => return json!({"error": {"code": "not-an-ask", "message": why}}),
        };
        let mut held = self
            .held
            .said
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if *held != said {
            self.held.any.store(!said.is_none(), Ordering::Release);
            held.clone_from(&said);
            drop(held);
            self.wake();
        }
        said.taken()
    }

    /// Has the keys read from `reads` from here on. Said once, as the
    /// loop comes to hold its inputs shared; said again it changes
    /// nothing.
    pub fn reads(&self, reads: Reads) {
        if self.held.reads.set(reads).is_ok() {
            self.wake();
        }
    }

    /// A making told a watch something, or a watch began or ended, so
    /// what is shown may name other sessions now. Nothing is woken
    /// while nothing is said shown, as while the launcher is shut.
    pub fn moved(&self) {
        if self.held.any.load(Ordering::Acquire) {
            self.wake();
        }
    }

    fn wake(&self) {
        if let Some(to) = &self.to {
            let _ = to.send(Event::Moved);
        }
        if let Some(far) = &self.far {
            // Full means it is woken already, and gone that it ended.
            let _ = far.try_send(());
        }
        if let Some(turns) = self.turns.get() {
            turns.look();
        }
    }
}

impl Drop for InView {
    fn drop(&mut self) {
        if let Some(to) = &self.to {
            let _ = to.send(Event::Ends);
        }
    }
}

/// Starts the thread that says to the node at `node` what `keys` reads
/// as shown, each time it is woken, dialling again `again` after the
/// node went, each line for the journal going through `say`.
fn telling(
    node: PathBuf,
    keys: impl Fn() -> (Vec<String>, usize) + Send + 'static,
    again: Duration,
    mut say: Box<dyn FnMut(&str) + Send>,
) -> Sender<Event> {
    let (to, events) = mpsc::channel();
    let own = to.clone();
    thread::spawn(move || {
        let mut teller = Teller {
            node: &node,
            own,
            line: None,
            opened: 0,
            dial: Instant::now(),
            cut: false,
        };
        teller.tell(&keys, &events, again, &mut *say);
    });
    to
}

/// One connection to the node.
struct Line {
    stream: UnixStream,
    /// Which of the connections opened it is.
    no: u64,
    /// The id of the last ask made on it.
    asked: u64,
    /// The keys it was last said, none until it is said any.
    said: Option<Vec<String>>,
    /// Whether the node refused an ask on it, so it is said no more.
    deaf: bool,
}

impl Drop for Line {
    fn drop(&mut self) {
        // So the thread reading it ends with it.
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

/// What says the keys to the node, on its own thread.
struct Teller<'a> {
    node: &'a Path,
    /// Its own ear, for the thread reading each connection.
    own: Sender<Event>,
    line: Option<Line>,
    /// How many connections were opened.
    opened: u64,
    /// The moment before which the node isn't dialled again.
    dial: Instant,
    /// Whether fewer keys are said than sessions are shown.
    cut: bool,
}

impl Teller<'_> {
    /// Says the keys until nothing holds the view: whole once on each
    /// connection, an empty set too, then only as they differ from what
    /// that connection was last said.
    fn tell(
        &mut self,
        keys: &dyn Fn() -> (Vec<String>, usize),
        events: &Receiver<Event>,
        again: Duration,
        say: &mut dyn FnMut(&str),
    ) {
        let mut shown: Vec<String> = Vec::new();
        loop {
            self.settle(&shown, again);
            // Only a node away is waited on by a clock, until it may be
            // dialled again.
            let event = if self.line.is_some() {
                events.recv().map_err(|_| RecvTimeoutError::Disconnected)
            } else {
                events.recv_timeout(self.dial.saturating_duration_since(Instant::now()))
            };
            match event {
                Ok(Event::Moved) => {
                    let (now, all) = keys();
                    self.cut(all, say);
                    shown = now;
                }
                Ok(Event::Heard(no, line)) => self.heard(no, &line, say),
                Ok(Event::Hung(no)) => {
                    if self.line.as_ref().is_some_and(|line| line.no == no) {
                        self.line = None;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Ok(Event::Ends) | Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Opens a connection where there is none and the node may be
    /// dialled, not to be dialled again for `again`, and says `shown` on
    /// it unless that is what it was last said or it refused an ask.
    fn settle(&mut self, shown: &[String], again: Duration) {
        if self.line.is_none() && Instant::now() >= self.dial {
            self.dial = Instant::now() + again;
            self.line = self.open();
        }
        let Some(line) = &mut self.line else {
            return;
        };
        if line.deaf || line.said.as_deref() == Some(shown) {
            return;
        }
        line.asked += 1;
        let ask = json!({"id": line.asked, "ask": SHOWS, "keys": shown});
        if writeln!(line.stream, "{ask}").is_ok() {
            line.said = Some(shown.to_vec());
        } else {
            self.line = None;
        }
    }

    /// A connection to the node that said hello, read on a thread of
    /// its own; none where the node can't be reached.
    fn open(&mut self) -> Option<Line> {
        let mut stream = UnixStream::connect(self.node).ok()?;
        writeln!(stream, "{}", json!({"id": HELLO, "ask": "hello"})).ok()?;
        let heard = stream.try_clone().ok()?;
        self.opened += 1;
        let (no, to) = (self.opened, self.own.clone());
        thread::spawn(move || {
            for line in BufReader::new(heard).lines() {
                let Ok(line) = line else { break };
                if to.send(Event::Heard(no, line)).is_err() {
                    return;
                }
            }
            let _ = to.send(Event::Hung(no));
        });
        Some(Line {
            stream,
            no,
            asked: HELLO,
            said: None,
            deaf: false,
        })
    }

    /// Takes a line the node said on the connection `no`: a refusal
    /// there is said once, and that connection is said no more, since a
    /// node that doesn't know the ask would refuse each one.
    fn heard(&mut self, no: u64, line: &str, say: &mut dyn FnMut(&str)) {
        let held = self.line.as_mut();
        let Some(held) = held.filter(|held| held.no == no && !held.deaf) else {
            return;
        };
        let answer = serde_json::from_str::<Value>(line).unwrap_or_default();
        let Some(error) = answer.get("error") else {
            return;
        };
        held.deaf = true;
        say(&format!(
            "agents: the node at {} refused to hear which sessions the launcher shows ({}), \
             so it is told no more of them until it hangs up and is reached again",
            self.node.display(),
            code(error)
        ));
    }

    /// Says, once as it begins, that `all` sessions are shown and fewer
    /// are said.
    fn cut(&mut self, all: usize, say: &mut dyn FnMut(&str)) {
        let cut = all > MOST;
        if cut && !self.cut {
            say(&format!(
                "agents: the launcher shows {all} sessions and a node takes {MOST} at once, so \
                 those on this machine, those that ended and the rows farthest from the one \
                 whose drawer is out are left out of what it is told"
            ));
        }
        self.cut = cut;
    }
}

/// The code of a node's refusal, as far as it reads as one: the
/// node's own words are said nowhere.
fn code(error: &Value) -> String {
    let code = error["code"].as_str().unwrap_or("");
    let plain = |one: &char| one.is_ascii_alphanumeric() || *one == '-';
    let code: String = code.chars().filter(plain).take(32).collect();
    if code.is_empty() {
        "with no code".to_owned()
    } else {
        code
    }
}

#[cfg(test)]
#[path = "in_view_tests.rs"]
pub(crate) mod tests;
