//! The cases of `in_view.rs`: which sessions a place and a drawer name,
//! what the shell's line is taken as, and what a node standing in is
//! said on each connection. What a watch and a making have the node
//! said is held from a daemon's socket in `watching_view_tests.rs`.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Instant;

use super::*;
use crate::contract;
use crate::ready::Watched;
use crate::realm::Realm;

/// How long a case waits to be dialled, or said a line.
const PATIENCE: Duration = Duration::from_secs(10);

/// A node standing in: a socket in a folder of the case's own, taken
/// away with it.
pub(crate) struct Node {
    listener: UnixListener,
    folder: PathBuf,
}

impl Node {
    /// A node listening in a folder of `case`'s own.
    pub(crate) fn at(case: &str) -> Self {
        let folder = Self::folder(case);
        let listener = UnixListener::bind(folder.join("tide.sock")).expect("the node's socket");
        listener
            .set_nonblocking(true)
            .expect("a socket asked without waiting");
        Self { listener, folder }
    }

    /// An empty folder of `case`'s own, for a node's socket.
    fn folder(case: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("agents-view-{case}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("a folder for the node's socket");
        folder
    }

    /// Where it listens.
    pub(crate) fn socket(&self) -> PathBuf {
        self.folder.join("tide.sock")
    }

    /// Whether nothing has dialled it that it hasn't taken yet.
    pub(crate) fn undialled(&self) -> bool {
        self.listener.accept().is_err()
    }

    /// The next connection to it, waited for as long as a case waits.
    pub(crate) fn dialled(&self) -> Dialled {
        let until = Instant::now() + PATIENCE;
        let stream = loop {
            if let Ok((stream, _)) = self.listener.accept() {
                break stream;
            }
            assert!(Instant::now() < until, "the node was never dialled");
            thread::sleep(Duration::from_millis(2));
        };
        stream
            .set_nonblocking(false)
            .expect("a connection waited on");
        stream
            .set_read_timeout(Some(PATIENCE))
            .expect("a connection that waits no longer than a case does");
        let lines = BufReader::new(stream.try_clone().expect("the connection read too"));
        Dialled { stream, lines }
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// One connection a node standing in was dialled on.
pub(crate) struct Dialled {
    stream: UnixStream,
    lines: BufReader<UnixStream>,
}

impl Dialled {
    /// The next line said on it, or null once it is hung up.
    pub(crate) fn said(&mut self) -> Value {
        let mut line = String::new();
        let read = self.lines.read_line(&mut line);
        assert!(
            read.is_ok(),
            "the node was said nothing within a case's patience: {read:?}"
        );
        serde_json::from_str(&line).unwrap_or_default()
    }

    /// Says `answer` on it, as the node answers an ask.
    pub(crate) fn answers(&mut self, answer: &Value) {
        writeln!(self.stream, "{answer}").expect("the node answers");
    }

    /// Hangs up its own side, and answers every line still said on it
    /// until its other side is hung up too.
    fn hangs_up(mut self) -> Vec<Value> {
        let _ = self.stream.shutdown(Shutdown::Write);
        std::iter::from_fn(|| Some(self.said()).filter(|said| !said.is_null())).collect()
    }
}

/// The `shows` a node is asked with the id `id`, naming `keys`.
pub(crate) fn shows(id: u64, keys: &[&str]) -> Value {
    json!({"id": id, "ask": "shows", "keys": keys})
}

/// A teller of its own for a case: what it reads as shown is whatever
/// the case last set, and each line it says for the journal is kept.
struct Told {
    shown: Arc<Mutex<(Vec<String>, usize)>>,
    to: Sender<Event>,
    journal: Receiver<String>,
}

impl Told {
    /// A teller saying to the node at `node`, dialling again at once.
    fn to(node: PathBuf) -> Self {
        let shown = Arc::new(Mutex::new((Vec::new(), 0)));
        let read = Arc::clone(&shown);
        let keys = move || read.lock().expect("what the case set").clone();
        let (says, journal) = mpsc::channel();
        let say = Box::new(move |line: &str| {
            let _ = says.send(line.to_owned());
        });
        let to = telling(node, keys, Duration::from_millis(1), say);
        Self { shown, to, journal }
    }

    /// Has `keys` be what is shown, `all` sessions in all, and wakes
    /// the teller as a making or the shell's line does.
    fn shows(&self, keys: &[&str], all: usize) {
        let keys = keys.iter().map(|key| (*key).to_owned()).collect();
        *self.shown.lock().expect("what the case sets") = (keys, all);
        self.to.send(Event::Moved).expect("a teller to wake");
    }

    /// Ends the teller, and answers every line it said for the journal.
    fn ends(self) -> Vec<String> {
        self.to.send(Event::Ends).expect("a teller to end");
        self.journal.iter().collect()
    }
}

/// The journal's line that `all` sessions are shown and fewer said.
fn cut_line(all: usize) -> String {
    format!(
        "agents: the launcher shows {all} sessions and a node takes 256 at once, so those \
         on this machine, those that ended and the rows farthest from the one whose drawer is \
         out are left out of what it is told"
    )
}

/// A session's record as the node says it: its key, pi's id for it,
/// the address it goes by and whether it runs on this machine.
fn session(id: &str, address: &str, here: bool) -> Value {
    json!({"key": format!("session:{id}"), "standing": "running", "here": here,
        "presence": {"session": id, "addresses": [address]}})
}

/// The keys of what `said` and the rows `listed` name of `sessions`.
fn named(said: &Said, listed: &[(i64, &str)], sessions: &[Value]) -> (Vec<String>, usize) {
    let listed: Vec<(i64, String)> = listed
        .iter()
        .map(|(order, session)| (*order, (*session).to_owned()))
        .collect();
    let sessions = sessions
        .iter()
        .filter_map(|one| Some((one["key"].as_str()?, one)));
    keys(&said.cells(), &listed, sessions)
}

fn shown(place: Option<&str>, drawer: Option<&str>) -> Said {
    Said {
        place: place.map(str::to_owned),
        drawer: drawer.map(str::to_owned),
    }
}

/// A session's record held on `machine`, another machine than this.
fn elsewhere(id: &str, address: &str, machine: &str) -> Value {
    let mut record = session(id, address, false);
    record["machine"] = json!(machine);
    record["held"] = json!(format!("h-{id}"));
    record
}

#[test]
fn the_cells_shown_on_other_machines_are_asked_of_by_machine() {
    let mut ended = elsewhere("s-old", "DORY01", "dory");
    ended["standing"] = json!("closed");
    let mut hosted = elsewhere("s-host", "HOST01", "heron");
    hosted["host"] = json!("7f");
    let mut unheld = elsewhere("s-bare", "BARE01", "heron");
    unheld["held"] = Value::Null;
    let mut here = session("s-lamp", "LAMP01", true);
    here["held"] = json!("h-lamp");
    here["machine"] = json!("harbour");
    let long = "s".repeat(uses_far::ID_MOST + 1);
    let sessions = [
        elsewhere("s-dory", "DORY01", "dory"),
        elsewhere("s-kelp", "KELP01", "heron"),
        elsewhere("s-reef", "REEF02", "heron"),
        elsewhere(&long, "LONG01", "heron"),
        ended,
        hosted,
        unheld,
        here,
    ];
    let asked = |page: Option<&str>, every: bool| far(page, every, sessions.iter());
    let of = |machine: &str, ids: &[&str]| {
        let ids = ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
        (machine.to_owned(), ids)
    };
    assert_eq!(
        asked(Some("DORY01"), false),
        Shown::from([of("dory", &["s-dory"])]),
        "a page's own cell, of its machine, and never an ended session of its address"
    );
    assert_eq!(
        asked(Some("LAMP01"), false),
        Shown::new(),
        "a cell here is read from this machine's node, and asks nothing"
    );
    assert_eq!(
        asked(None, true),
        Shown::from([of("dory", &["s-dory"]), of("heron", &["s-kelp", "s-reef"])]),
        "every live cell elsewhere by its machine, for the lens that orders by it: none \
         that ended, none a pi host runs or no hold keeps, which no node has a figure of, \
         and none by an id a node won't take"
    );
    assert_eq!(
        asked(Some("HOST01"), false),
        Shown::new(),
        "so a page whose cell has no figure anywhere asks nothing either"
    );
    assert_eq!(
        asked(None, false),
        Shown::new(),
        "and a place that is neither asks of none"
    );
    let many = (0..=uses_far::MACHINES_MOST).map(|at| {
        let (id, machine) = (format!("s-{at:03}"), format!("m-{at:03}"));
        elsewhere(&id, "MANY01", &machine)
    });
    let many: Vec<Value> = many.collect();
    let machines = far(None, true, many.iter());
    assert_eq!(
        (machines.len(), machines.contains_key("m-000")),
        (uses_far::MACHINES_MOST, true),
        "of no more machines than are asked at once, the first by name kept"
    );
}

#[test]
fn the_sessions_a_place_lists_and_the_cell_of_a_page_or_a_drawer_are_named() {
    let mut ended = session("s-old", "KELP01", false);
    ended["standing"] = json!("closed");
    let sessions = [
        session("s-tide", "TIDE01", false),
        session("s-lamp", "LAMP01", true),
        session("s-reef", "REEF02", false),
        session("s-kelp", "KELP01", false),
        session("s-dory", "DORY01", false),
        ended,
    ];
    let listed = [(2048, "s-lamp"), (1024, "s-tide"), (4096, "s-gone")];
    assert_eq!(
        named(&shown(Some("cells"), None), &listed, &sessions),
        (
            vec!["session:s-lamp".to_owned(), "session:s-tide".to_owned()],
            2
        ),
        "each session a row of the place names, by the node's own key, here or not, and no \
         other; a row naming one the node holds no more names nothing"
    );
    assert_eq!(
        named(
            &shown(Some("cells"), Some("drawer:cell:kelp01")),
            &listed,
            &sessions
        )
        .0,
        ["session:s-kelp", "session:s-lamp", "session:s-tide"],
        "the cell whose drawer is out is named with them, by its address in any case, and \
         never an ended session that went by the same address"
    );
    assert_eq!(
        named(&shown(Some("cell/DORY01"), None), &[], &sessions).0,
        ["session:s-dory"],
        "a cell's page names its own cell, whose row no place lists"
    );
    assert_eq!(
        named(&shown(None, Some("drawer:mycelium:cells")), &[], &sessions),
        (Vec::new(), 0),
        "and a drawer that is no cell's names none"
    );
}

#[test]
fn past_what_a_node_takes_fewer_are_said_this_machines_and_the_lowest_rows_left_out() {
    let ids: Vec<String> = (0..300).map(|at| format!("s-{at:03}")).collect();
    // Every third session runs here; the rows are in the ids' order.
    let sessions: Vec<Value> = (ids.iter().enumerate())
        .map(|(at, id)| session(id, &format!("CELL{at:03}"), at.is_multiple_of(3)))
        .chain([session("s-open", "OPEN01", false)])
        .collect();
    let listed: Vec<(i64, &str)> = (1..).zip(ids.iter().map(String::as_str)).collect();
    let said = shown(Some("lens/all"), Some("drawer:cell:OPEN01"));
    let (keys, all) = named(&said, &listed, &sessions);
    assert_eq!(
        (keys.len(), all),
        (MOST, 301),
        "no more keys than a node takes are said, of all that are shown"
    );
    let has = |id: &str| keys.contains(&format!("session:{id}"));
    assert!(
        has("s-open"),
        "the cell whose drawer is out is kept whatever else is left out"
    );
    let far = |at: &usize| !at.is_multiple_of(3);
    assert!(
        (0..300).filter(far).all(|at| has(&ids[at])),
        "every session on another machine is kept while those on this one can go: {keys:?}"
    );
    let here: Vec<usize> = (0..300).filter(|at| !far(at) && has(&ids[*at])).collect();
    let first: Vec<usize> = (0..300).filter(|at| !far(at)).take(55).collect();
    assert_eq!(
        here, first,
        "and of this machine's the rows nearest the top are the ones kept"
    );
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(
        keys, sorted,
        "the keys are said sorted, so rows trading places say nothing anew"
    );
}

#[test]
fn past_what_a_node_takes_the_rows_about_the_one_whose_drawer_is_out_are_the_ones_kept() {
    // Six hundred rows, each a session on another machine, and the
    // drawer out on the five hundred and first: far down the place,
    // where the rows on screen are.
    let ids: Vec<String> = (0..600).map(|at| format!("s-{at:03}")).collect();
    let sessions: Vec<Value> = (ids.iter().enumerate())
        .map(|(at, id)| session(id, &format!("CELL{at:03}"), false))
        .collect();
    let listed: Vec<(i64, &str)> = (1..).zip(ids.iter().map(String::as_str)).collect();
    let said = shown(Some("lens/all"), Some("drawer:cell:CELL500"));
    let (keys, all) = named(&said, &listed, &sessions);
    assert_eq!(
        (keys.len(), all),
        (MOST, 600),
        "no more keys than a node takes are said, of all that are shown"
    );
    let has = |at: usize| keys.contains(&format!("session:{}", ids[at]));
    assert!(
        has(500),
        "the cell whose drawer is out is kept, however far down its row is"
    );
    let left: Vec<usize> = (440..=560).filter(|at| !has(*at)).collect();
    assert_eq!(
        left, [0_usize; 0],
        "and so is every row within sixty of it, which holds the rows on screen about it"
    );
    assert!(
        !has(0) && !has(599 - MOST),
        "so the rows left out are those farthest from it, the top of the place among them"
    );
}

#[test]
fn past_what_a_node_takes_a_session_that_ended_is_left_out_before_one_that_lives() {
    // Four hundred rows, every other one a session that ended, whose
    // presence no longer ticks.
    let ids: Vec<String> = (0..400).map(|at| format!("s-{at:03}")).collect();
    let ended = |at: &usize| at.is_multiple_of(2);
    let sessions: Vec<Value> = (ids.iter().enumerate())
        .map(|(at, id)| {
            let mut one = session(id, &format!("CELL{at:03}"), false);
            if ended(&at) {
                one["standing"] = json!("closed");
            }
            one
        })
        .collect();
    let listed: Vec<(i64, &str)> = (1..).zip(ids.iter().map(String::as_str)).collect();
    let (keys, all) = named(&shown(Some("lens/all"), None), &listed, &sessions);
    assert_eq!(
        (keys.len(), all),
        (MOST, 400),
        "no more keys than a node takes are said, of all that are shown"
    );
    let has = |at: &usize| keys.contains(&format!("session:{}", ids[*at]));
    let left: Vec<usize> = (0..400).filter(|at| !ended(at) && !has(at)).collect();
    assert_eq!(
        left, [0_usize; 0],
        "every session that lives is kept, down to the last row, while one that ended can go"
    );
    let kept: Vec<usize> = (0..400).filter(|at| ended(at) && has(at)).collect();
    let first: Vec<usize> = (0..400).filter(ended).take(MOST - 200).collect();
    assert_eq!(
        kept, first,
        "and of those that ended the rows nearest the top are the ones kept"
    );
}

#[test]
fn the_shells_line_is_taken_whole_and_one_of_another_shape_changes_nothing() {
    let view = InView::untold();
    let held = |view: &InView| view.held.said.lock().expect("what was said").clone();
    assert_eq!(
        view.asked(&json!({"ask": "shown", "place": "cells", "drawer": "drawer:cell:TIDE01"})),
        json!({"shown": {"place": "cells", "drawer": "drawer:cell:TIDE01"}}),
        "the place and the drawer are answered as they were taken"
    );
    assert_eq!(
        view.asked(&json!({"ask": "shown", "place": "lens/standing/moving"})),
        json!({"shown": {"place": "lens/standing/moving", "drawer": null}}),
        "a line says the whole anew: a drawer it leaves out is out no more"
    );
    for wrong in [
        json!({"ask": "shown", "place": "drawer:cell:TIDE01"}),
        json!({"ask": "shown", "place": "cells", "drawer": "cells"}),
        json!({"ask": "shown", "place": 7}),
        json!({"ask": "shown", "drawer": ["drawer:cell:TIDE01"]}),
    ] {
        assert_eq!(
            view.asked(&wrong)["error"]["code"],
            "not-an-ask",
            "a place that reads as a key, a drawer that reads as no key and what is no \
             name at all are refused: {wrong}"
        );
        assert_eq!(
            held(&view),
            shown(Some("lens/standing/moving"), None),
            "and what was said before stands: {wrong}"
        );
    }
    for none in [
        json!({"ask": "shown"}),
        json!({"ask": "shown", "place": "", "drawer": null}),
    ] {
        let _ = view.asked(&json!({"ask": "shown", "place": "cells"}));
        assert_eq!(
            view.asked(&none),
            json!({"shown": {"place": null, "drawer": null}}),
            "a line naming neither says the launcher shows nothing: {none}"
        );
        assert!(held(&view).is_none(), "which is kept as nothing shown");
    }
}

#[test]
fn each_row_of_a_place_told_names_its_session_beside_its_order() {
    let inputs = contract::inputs();
    let mut watched = Watched::default();
    watched.add("cells".to_owned());
    let mut ready = Ready::default();
    let now = contract::now_ms();
    let desk = contract::desk();
    let moved = inputs.knowing(0, |known| {
        ready.take(&Realm::of(&inputs, known, now).at(&desk), &watched)
    });
    let mut rows: Vec<(i64, String)> = (moved.changed.iter())
        .map(|record| &record["row"])
        .filter(|row| row["kind"] == "cell")
        .filter_map(|row| {
            let session = row["held"]["session"].as_str()?;
            Some((row["order"].as_i64()?, session.to_owned()))
        })
        .collect();
    let mut sessions = ready.sessions("cells");
    rows.sort();
    sessions.sort();
    assert!(
        rows.len() > 3,
        "the contract's Cells lists cells to name: {rows:?}"
    );
    assert_eq!(
        sessions, rows,
        "each cell's row names its session, and a row that is no cell's names none"
    );
    assert_eq!(
        ready.sessions("lens/standing/moving"),
        Vec::new(),
        "a place not held names none"
    );
}

#[test]
fn each_connection_is_said_the_set_whole_once_and_then_only_as_it_differs() {
    let node = Node::at("differs");
    let told = Told::to(node.socket());
    let mut dialled = node.dialled();
    assert_eq!(
        dialled.said(),
        json!({"id": 1, "ask": "hello"}),
        "a connection opens with the hello every client of the interface says"
    );
    assert_eq!(
        dialled.said(),
        shows(2, &[]),
        "and is said the set whole though it is empty, so the node knows this machine's \
         viewers say what they show"
    );
    told.shows(&["session:s-tide"], 300);
    assert_eq!(
        dialled.said(),
        shows(3, &["session:s-tide"]),
        "a set that moved is said"
    );
    told.shows(&["session:s-tide"], 1);
    told.shows(&["session:s-reef", "session:s-tide"], 2);
    assert_eq!(
        dialled.said(),
        shows(4, &["session:s-reef", "session:s-tide"]),
        "a making that moved no key says nothing: the next said is the next that differs"
    );
    told.shows(&[], 0);
    assert_eq!(dialled.said(), shows(5, &[]), "as is the launcher shutting");
    told.shows(&[], 0);
    assert_eq!(
        told.ends(),
        [cut_line(300)],
        "the journal is said only that fewer were said than the 300 once shown"
    );
    assert_eq!(
        dialled.said(),
        Value::Null,
        "and nothing was said twice before the connection ended with its teller"
    );
}

#[test]
fn a_node_that_hung_up_or_wasnt_there_is_said_the_set_whole_once_it_is_reached() {
    let folder = Node::folder("again");
    let told = Told::to(folder.join("tide.sock"));
    told.shows(&["session:s-tide"], 1);
    // Bound only now: the teller dials until a node is there.
    let listener = UnixListener::bind(folder.join("tide.sock")).expect("the node's socket");
    listener
        .set_nonblocking(true)
        .expect("a socket asked without waiting");
    let node = Node { listener, folder };
    let mut first = node.dialled();
    let _hello = first.said();
    let said = first.said();
    // A teller that dialled before the case set anything says the
    // empty set first, and then the one that differs.
    let said = if said["keys"] == json!([]) {
        first.said()
    } else {
        said
    };
    assert_eq!(
        said["keys"],
        json!(["session:s-tide"]),
        "a node reached late is said what is shown by then"
    );
    assert_eq!(
        first.hangs_up(),
        Vec::<Value>::new(),
        "nothing more is said on that connection"
    );
    let mut second = node.dialled();
    let _hello = second.said();
    assert_eq!(
        second.said(),
        shows(2, &["session:s-tide"]),
        "a node that hung up is dialled again and said the set whole, though no key moved: \
         what it was said ended with its connection"
    );
    assert_eq!(
        told.ends(),
        Vec::<String>::new(),
        "a node away says no line to the journal"
    );
}

#[test]
fn a_node_that_refuses_is_said_so_once_and_said_no_more_until_it_hangs_up() {
    let node = Node::at("refuses");
    let told = Told::to(node.socket());
    let mut dialled = node.dialled();
    let (_hello, _empty) = (dialled.said(), dialled.said());
    dialled.answers(&json!({"id": 2, "error": {"code": "unknown-ask",
        "message": "this node doesn't answer \"shows\""}}));
    let line = told.journal.recv_timeout(PATIENCE);
    assert_eq!(
        line.as_deref(),
        Ok(format!(
            "agents: the node at {} refused to hear which sessions the launcher shows \
             (unknown-ask), so it is told no more of them until it hangs up and is reached again",
            node.socket().display()
        )
        .as_str()),
        "a refusal is said once, by its code and with none of the node's own words"
    );
    told.shows(&["session:s-tide"], 1);
    told.shows(&["session:s-reef"], 1);
    assert_eq!(
        dialled.hangs_up(),
        Vec::<Value>::new(),
        "a node that refused is said no more on that connection, however the set moves"
    );
    let mut next = node.dialled();
    let _hello = next.said();
    assert_eq!(
        next.said(),
        shows(2, &["session:s-reef"]),
        "and is said what is shown now on the connection after it hung up"
    );
    next.answers(&json!({"id": 2, "shows": 1}));
    assert_eq!(
        told.ends(),
        Vec::<String>::new(),
        "an answer that took the set says no line, and the refusal said none again"
    );
}

#[test]
fn more_shown_than_a_node_takes_is_said_to_the_journal_once_as_it_begins() {
    let mut teller = Teller {
        node: Path::new("tide.sock"),
        own: mpsc::channel().0,
        line: None,
        opened: 0,
        dial: Instant::now(),
        cut: false,
    };
    let mut said = Vec::new();
    for all in [300, 301, 256, 257] {
        teller.cut(all, &mut |line| said.push(line.to_owned()));
    }
    assert_eq!(
        said,
        [cut_line(300), cut_line(257)],
        "said as fewer begin to be said than are shown, not again while that lasts, and \
         anew once all were said between"
    );
}

#[test]
fn a_making_wakes_the_teller_only_while_something_is_said_shown() {
    let node = Node::at("wakes");
    let held = Arc::new(Held::default());
    let (counts, counted) = mpsc::channel();
    let keys = move || {
        let _ = counts.send(());
        (Vec::new(), 0)
    };
    let to = telling(node.socket(), keys, AGAIN, Box::new(|_| {}));
    let view = InView {
        held,
        to: Some(to),
        far: None,
        turns: OnceLock::new(),
    };
    view.moved();
    view.moved();
    let _ = view.asked(&json!({"ask": "shown", "place": "cells"}));
    view.moved();
    let _ = view.asked(&json!({"ask": "shown", "place": "cells"}));
    let _ = view.asked(&json!({"ask": "shown"}));
    view.moved();
    drop(view);
    assert_eq!(
        counted.iter().count(),
        3,
        "what is shown is read anew as the shell's line changes it, twice here, and at the \
         one making told while a place was said shown: never for a making while none is, \
         nor for a line that says what stands"
    );
}
