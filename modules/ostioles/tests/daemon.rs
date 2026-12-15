//! The daemon over its socket, following windows that stand in for
//! ostioles: hello says the folder it follows answers; a window open
//! before the daemon started is in its first answer; one opened after is
//! told to a watch, as its own socket says it, nulls and all, under its
//! own key; what a window says of itself anew is told; a window whose
//! socket went, and one killed with its socket left behind, is told gone;
//! the window touched last is listed first; a record said at one window's
//! socket under another's key is no window's, and neither is a socket
//! named for a process other than the one that listens on it; a window
//! that never answers holds up no answer; names it follows no longer
//! keep no window out, however many; a name laid over and over is the
//! journal's once; a folder that can't be watched is said so, and for
//! each reason it can't be; its first answer waits on a window slow to
//! answer; and, started as systemd starts it, it answers on the socket
//! handed to it.
//!
//! And a show of a cell asked of it: with no window open it's refused;
//! it goes to the window touched last, which then says the cell; a
//! window already on the cell takes it instead; a window named takes it,
//! and one named that isn't open is refused; what a window refuses is
//! said in its own words; and it's passed on with no wait of the
//! daemon's own. And who
//! asks it: a show a pi session's command asks, or one such a command
//! started, is refused and no window is asked, while that command reads
//! the windows as any does.
//!
//! The page of what an ostiole answers keeps examples beside it, each an
//! ask and its answer (modules/portal/contract/asks.jsonl). Those of the
//! one address are asked of the daemon here and must be answered as they
//! read, so the daemon and a client's stand-in built from the same file
//! hold to one reading: the windows an example says are open stand in
//! as the page's records say them, and what it says of when it's asked
//! is staged. An example of a side this doesn't know, one that says a
//! thing of itself this doesn't read, and one asked at a time this can't
//! stage each fail the case, where passing it over would leave it
//! answered by nobody.
//!
//! A window standing in is this test program run again as a process of
//! its own (`a_window_standing_in`), since a window's socket is named for
//! its process and a window that ends is a process that ended. It serves
//! through daemon-serve, as an ostiole does, one `window` record at the
//! socket of its own number in the folder it's told, and takes one ask no
//! ostiole does, `says`, by which a case moves what it says of itself. A
//! show it takes as an ostiole does: it says the cell from then, and
//! answers as shown where it held the cell and as opening where it
//! didn't, or refuses in the words it was started with, or says nothing
//! at all.
//!
//! An asker standing in is this test program run again too
//! (`an_asker_standing_in`), since the daemon reads who asks a show from
//! the process the kernel names and the ones that started it. A session
//! runs these cases as often as a builder does, and this program then
//! carries what a session's command carries, so a show it asked itself
//! would be refused. His own press is stood in for by an asker started
//! with none of those names, by a process that then ends, which leaves
//! the asker no starter that carries one; a session's command by an asker
//! started carrying one, or started by a process that carries one and
//! stays.
//!
//! Long because every case runs the one daemon among the same windows
//! and askers standing in, each of which is this program run again, so a
//! case and what stands in for it are one program's.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use daemon_client::{Client, Daemon, until};
use daemon_serve::asks::Domain;
use daemon_serve::serve::{self, Shared};
use ostioles::MOST;
use serde_json::{Value, json};
use test_pace::Timed;

/// What a command a pi session ran carries in its environment, as the
/// harness sets them. Written here and not read from the daemon, so a
/// name the daemon stopped reading fails a case rather than passing
/// unread by both.
const A_SESSION_S: [&str; 3] = ["PI_BASH_CALL", "SUBAGENT_SUPERVISOR", "SUBAGENT_RUN_ID"];

/// The case that is a window standing in, run only as another starts it.
const STANDING_IN: &str = "a_window_standing_in";

/// The case that is an asker standing in, run only as another starts it.
const ASKING: &str = "an_asker_standing_in";

/// Names the daemon's socket an asker standing in asks at.
const ASKS_AT: &str = "OSTIOLES_TEST_ASKS_AT";

/// Names the socket of a case's own an asker standing in takes each ask
/// from and says each answer to, a line of JSON each way.
const ASKED_FROM: &str = "OSTIOLES_TEST_ASKED_FROM";

/// Names what a process does that starts the asker rather than being it:
/// `leaves` it, ending at once, or `stays` until the asker ends.
const STARTS: &str = "OSTIOLES_TEST_STARTS";

/// Names the process an asker waits to have been left by before it asks.
const LEFT_BY: &str = "OSTIOLES_TEST_LEFT_BY";

/// How long a case waits on an asker's answer, which is past the longest
/// the daemon waits on a window.
const PATIENCE: Duration = Duration::from_secs(20);

/// Names the folder a window standing in makes its socket in.
const WINDOWS: &str = "OSTIOLES_TEST_WINDOWS";

/// Names what a window standing in says of itself, beside its key, kind
/// and process: JSON, a field named `key` said in place of its own.
const SAYS: &str = "OSTIOLES_TEST_SAYS";

/// Names the process a window standing in names its socket and its key
/// for, where that is to be another's than its own.
const NAMED_FOR: &str = "OSTIOLES_TEST_NAMED_FOR";

/// Names the refusal a window standing in answers every show with, its
/// code and its words as JSON; one told none takes each show.
const REFUSES: &str = "OSTIOLES_TEST_REFUSES";

/// Set for a window standing in that takes each show and says nothing
/// to it, ever.
const SAYS_NOTHING: &str = "OSTIOLES_TEST_SAYS_NOTHING";

/// A window as its own socket's hello names it.
const WINDOW: Domain = Domain {
    name: "ostiole-window",
    kinds: &["window"],
    sole: &[],
    named_only: &[],
};

/// A window standing in: serves its one record until it's killed. As a
/// case of its own it does nothing, having been told no folder.
#[test]
#[ignore = "a window standing in, run only as a case starts it"]
fn a_window_standing_in() {
    let Some(folder) = std::env::var_os(WINDOWS) else {
        return;
    };
    let process = match std::env::var(NAMED_FOR) {
        Ok(named) => named.parse().expect("a process is named by its number"),
        Err(_) => std::process::id(),
    };
    let says = std::env::var(SAYS).expect("a window standing in is told what it says");
    let says = serde_json::from_str(&says).expect("what it says is JSON");
    let record = Arc::new(Mutex::new(said_first(process, &says)));
    let refuses: Option<Value> = std::env::var(REFUSES)
        .ok()
        .map(|refusal| serde_json::from_str(&refusal).expect("what it refuses with is JSON"));
    let says_nothing = std::env::var_os(SAYS_NOTHING).is_some();
    // What serves its record, which its own ask reaches once it's made.
    let serving: Arc<OnceLock<Arc<Shared>>> = Arc::default();
    let own = {
        let (serving, record) = (Arc::clone(&serving), Arc::clone(&record));
        Box::new(move |said: &Value| {
            let answer = match said["ask"].as_str()? {
                "says" => {
                    let mut record = record.lock().expect("its record is held");
                    laid_over(&mut record, &said["fields"]);
                    serving.get()?.change(vec![record.clone()], json!({}));
                    json!({"said": true})
                }
                "show" => {
                    if let Some(refusal) = &refuses {
                        return Some(json!({"error": refusal}));
                    }
                    if says_nothing {
                        loop {
                            std::thread::park();
                        }
                    }
                    let mut record = record.lock().expect("its record is held");
                    let shown = took(&mut record, &said["address"]);
                    serving.get()?.change(vec![record.clone()], json!({}));
                    json!({"shown": shown})
                }
                _ => return None,
            };
            Some(answer)
        })
    };
    let shared = Shared::new(WINDOW, own);
    let _ = serving.set(Arc::clone(&shared));
    // Its record is held before its socket is there to ask.
    let first = record.lock().expect("its record is held").clone();
    shared.change(vec![first], json!({}));
    let socket = PathBuf::from(folder).join(process.to_string());
    let listener = serve::listen(&socket).expect("the window's socket is made");
    serve::accept(shared, listener);
    loop {
        std::thread::park();
    }
}

/// An asker standing in: asks the daemon each ask its case hands it, and
/// says each answer back, until the case hangs up. Told to start the
/// asker instead, it starts one that carries none of a session's names
/// and leaves it or stays. As a case of its own it does nothing, having
/// been told no daemon.
#[test]
#[ignore = "an asker standing in, run only as a case starts it"]
fn an_asker_standing_in() {
    let (Some(daemon), Some(case)) = (std::env::var_os(ASKS_AT), std::env::var_os(ASKED_FROM))
    else {
        return;
    };
    if let Ok(starts) = std::env::var(STARTS) {
        let mut asker = standing_in(ASKING);
        asker.env_remove(STARTS);
        for mark in A_SESSION_S {
            asker.env_remove(mark);
        }
        if starts == "leaves" {
            asker.env(LEFT_BY, std::process::id().to_string());
            // Left running as this ends, which is the point of it: the
            // asker is then no child of anything a session started.
            std::mem::forget(asker.spawn().expect("the asker starts"));
        } else {
            asker.status().expect("the asker ran");
        }
        return;
    }
    if let Ok(starter) = std::env::var(LEFT_BY) {
        let starter: u32 = starter.parse().expect("a process's number");
        until("the process that started the asker never left it", || {
            std::os::unix::process::parent_id() != starter
        });
    }
    let case = UnixStream::connect(case).expect("the case's socket is there");
    let mut says = case.try_clone().expect("the case's socket is cloned");
    let mut client = Client::connect(Path::new(&daemon));
    for asked in BufReader::new(case).lines() {
        let Ok(asked) = asked else {
            break;
        };
        let asked: Value = serde_json::from_str(&asked).expect("an ask is JSON");
        let said = client.ask(&asked);
        writeln!(says, "{said}").expect("the answer is said");
    }
}

/// This test program run again as the case `case` alone, which stands in
/// for a process of its own.
fn standing_in(case: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("this test has a path"));
    command
        .args([case, "--exact", "--ignored", "--quiet"])
        .stdout(Stdio::null());
    command
}

/// A window's record as it first says it: its key, kind and process, and
/// over them what it was told to say.
fn said_first(process: u32, says: &Value) -> Value {
    let mut record = json!({
        "key": format!("window:{process}"), "kind": "window", "process": process,
    });
    laid_over(&mut record, says);
    record
}

/// Lays each of `fields` over `record`, a null as a null.
fn laid_over(record: &mut Value, fields: &Value) {
    for (field, value) in fields.as_object().into_iter().flatten() {
        record[field] = value.clone();
    }
}

/// Has `record` say the cell at `address` as the one its window shows,
/// and answers what a window says of a show it took: shown where it
/// held the cell already, opening where it didn't.
fn took(record: &mut Value, address: &Value) -> Value {
    let held = record["buffers"]
        .as_array()
        .is_some_and(|held| held.contains(address));
    let state = if held { "shown" } else { "opening" };
    record["shows"] = json!({"address": address, "session": null, "name": null, "machine": null});
    json!({"window": record["key"], "terminal": record["terminal"], "state": state})
}

/// What an ostiole on the cell at `address` says of itself, touched
/// `touched` milliseconds into the epoch.
fn on(address: &str, touched: u64) -> Value {
    json!({
        "terminal": 4242,
        "shows": {"address": address, "session": "0199-aa", "name": "A Cell", "machine": null},
        "opening": null,
        "typing": "cell",
        "focused": false,
        "touched": touched,
        "buffers": [address],
        "since": 1000,
    })
}

/// The file in the daemon's folder that holds what it told the journal.
const JOURNAL: &str = "journal";

/// The first of the numbers a case names for no process: past the most
/// the kernel gives one.
const NO_PROCESS: u32 = 4_000_000_000;

/// What a window standing in does with a show.
enum Shows<'a> {
    /// Takes it, and says so.
    Taken,
    /// Refuses it with this, its code and its words.
    Refused(&'a Value),
    /// Takes it and says nothing to it, ever.
    SaidNothingTo,
}

/// A window standing in, killed once it's dropped.
struct Window {
    child: Child,
    /// The process its socket and its key are named for.
    named: u32,
    socket: PathBuf,
}

impl Window {
    /// A window opened in `windows` that says `says` of itself, once its
    /// socket is there.
    fn open(windows: &Path, says: &Value) -> Window {
        Window::started(windows, says, None, &Shows::Taken)
    }

    /// A program that is no window of `process`'s, which lays a socket
    /// in `windows` under that process's number and says `says` there
    /// under its key.
    fn posing_as(windows: &Path, process: u32, says: &Value) -> Window {
        Window::started(windows, says, Some(process), &Shows::Taken)
    }

    /// A window opened as `open` opens one, which answers every show
    /// with `refusal`.
    fn refusing(windows: &Path, says: &Value, refusal: &Value) -> Window {
        Window::started(windows, says, None, &Shows::Refused(refusal))
    }

    fn started(windows: &Path, says: &Value, posing_as: Option<u32>, shows: &Shows) -> Window {
        let mut command = standing_in(STANDING_IN);
        command
            .env(WINDOWS, windows)
            .env(SAYS, says.to_string())
            .env_remove(REFUSES)
            .env_remove(SAYS_NOTHING);
        if let Some(process) = posing_as {
            command.env(NAMED_FOR, process.to_string());
        }
        match shows {
            Shows::Taken => {}
            Shows::Refused(refusal) => {
                command.env(REFUSES, refusal.to_string());
            }
            Shows::SaidNothingTo => {
                command.env(SAYS_NOTHING, "1");
            }
        }
        let child = command.spawn().expect("a window standing in starts");
        let named = posing_as.unwrap_or(child.id());
        let socket = windows.join(named.to_string());
        let window = Window {
            child,
            named,
            socket,
        };
        until("the window's socket never came", || window.socket.exists());
        // Its socket is on the disk a moment before it answers there, and
        // the daemon waits a second on a window's first answer, so a case
        // has a window only once it answers: what is left to chance is a
        // window that runs and then stalls a whole second.
        let hello = Client::connect(&window.socket).ask(&json!({"id": 1, "ask": "hello"}));
        assert_eq!(hello["domain"], WINDOW.name, "what it answers: {hello}");
        window
    }

    /// The key its record is served by.
    fn key(&self) -> String {
        format!("window:{}", self.named)
    }

    /// Its record whole, as it says it once it says `says`.
    fn record(&self, says: &Value) -> Value {
        said_first(self.named, says)
    }

    /// Has it say `fields` of itself from now.
    fn says(&self, fields: &Value) {
        let said =
            Client::connect(&self.socket).ask(&json!({"id": 1, "ask": "says", "fields": fields}));
        assert_eq!(said["said"], true, "the window took what it says: {said}");
    }

    /// The address of the cell it says it shows, asked at its own socket.
    fn shows(&self) -> Value {
        let said =
            Client::connect(&self.socket).ask(&json!({"id": 1, "ask": "list", "kind": "window"}));
        said["records"][0]["shows"]["address"].clone()
    }

    /// Takes its socket away, as an ostiole does as it ends, while it
    /// runs on and keeps every connection it has.
    fn takes_its_socket_away(&self) {
        std::fs::remove_file(&self.socket).expect("its socket goes");
    }

    /// Kills it outright, its socket left where it was, and waits for it
    /// to have gone, so no process of its number is left.
    fn is_killed(&mut self) {
        self.child.kill().expect("the window is killed");
        self.child.wait().expect("the window has ended");
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // One a case killed or ended has nothing left to kill.
        if matches!(self.child.try_wait(), Ok(None)) {
            self.is_killed();
        }
    }
}

/// Whose an asker standing in is, as the daemon reads it.
enum Whose {
    /// His own press: it carries none of a session's names, and nothing
    /// that started it is left to carry one.
    His,
    /// A session's command, which carries this name itself.
    ASessionS(&'static str),
    /// What a session's command started with its names taken off: it
    /// carries none, and the process that started it carries this one.
    StartedByASessionS(&'static str),
}

/// How many askers this program has started, which names each one's
/// socket apart.
static ASKERS: AtomicU32 = AtomicU32::new(0);

/// An asker standing in, ended once it's dropped.
struct Asker {
    /// The process a case started for it: the asker, or the one that
    /// started the asker.
    started: Child,
    asks: UnixStream,
    answers: BufReader<UnixStream>,
}

impl Asker {
    /// An asker of the daemon at `daemon`, which is `whose`, once it's
    /// ready to ask; its socket is made in `folder`.
    fn started(daemon: &Path, folder: &Path, whose: &Whose) -> Asker {
        let number = ASKERS.fetch_add(1, Ordering::Relaxed);
        let socket = folder.join(format!("asker-{number}"));
        let listener = UnixListener::bind(&socket).expect("the asker's socket is made");
        listener
            .set_nonblocking(true)
            .expect("its socket takes no waiting");
        let mut command = standing_in(ASKING);
        command.env(ASKS_AT, daemon).env(ASKED_FROM, &socket);
        for name in [STARTS, LEFT_BY].into_iter().chain(A_SESSION_S) {
            command.env_remove(name);
        }
        match whose {
            Whose::His => command.env(STARTS, "leaves"),
            Whose::ASessionS(mark) => command.env(mark, "1"),
            Whose::StartedByASessionS(mark) => command.env(STARTS, "stays").env(mark, "1"),
        };
        let started = command.spawn().expect("an asker standing in starts");
        let came = RefCell::new(None);
        until("the asker never came to be asked", || {
            *came.borrow_mut() = listener.accept().ok();
            came.borrow().is_some()
        });
        let (asks, _) = came.into_inner().expect("the asker came");
        asks.set_nonblocking(false)
            .expect("its answers are waited on");
        asks.set_read_timeout(Some(PATIENCE))
            .expect("the socket takes a timeout");
        let answers = BufReader::new(asks.try_clone().expect("the socket is cloned"));
        Asker {
            started,
            asks,
            answers,
        }
    }

    /// What the daemon answers `asked`, asked by this asker.
    fn asks(&mut self, asked: &Value) -> Value {
        writeln!(self.asks, "{asked}").expect("the asker is handed the ask");
        let mut said = String::new();
        self.answers
            .read_line(&mut said)
            .expect("the asker says the answer");
        serde_json::from_str(&said).expect("the asker said an answer")
    }
}

impl Drop for Asker {
    fn drop(&mut self) {
        // Hung up on, the asker ends, and so does one that stayed for it.
        let _ = self.asks.shutdown(Shutdown::Both);
        let _ = self.started.wait();
    }
}

/// The daemon running, over a folder of its own.
struct Running {
    daemon: Daemon,
}

impl Running {
    /// The daemon started as `launcher` starts it, `{socket}` in it the
    /// daemon's socket, or by itself with none; `before` is run first,
    /// given the windows' folder, for what is there as it starts.
    fn through<Before>(
        name: &str,
        launcher: &[&str],
        before: impl FnOnce(&Path) -> Before,
    ) -> (Running, Before) {
        let folder = std::env::temp_dir().join(format!("ostioles-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("daemons")).expect("the daemons' folder is made");
        let windows = folder.join("portal/windows");
        let before = before(&windows);
        let socket = folder.join("daemons/ostioles.sock");
        let program = env!("CARGO_BIN_EXE_ostioles");
        let mut command = match launcher.split_first() {
            Some((first, arguments)) => {
                let mut command = Command::new(first);
                for argument in arguments {
                    command.arg(argument.replace("{socket}", &socket.to_string_lossy()));
                }
                command.arg(program);
                command
            }
            None => Command::new(program),
        };
        command.arg(&socket).arg("--windows").arg(&windows);
        // What it tells the journal, kept for a case to read.
        let journal = File::create(folder.join(JOURNAL)).expect("its journal is made");
        command.stderr(journal);
        let daemon = Daemon::start(&mut command, socket, folder);
        (Running { daemon }, before)
    }

    /// The daemon started by itself, with no window open.
    fn start(name: &str) -> Running {
        Running::through(name, &[], |_| ()).0
    }

    /// Where each window's socket is.
    fn windows(&self) -> PathBuf {
        self.daemon.folder().join("portal/windows")
    }

    /// How many lines of what it told the journal so far hold `words`.
    fn told(&self, words: &str) -> usize {
        let journal = std::fs::read_to_string(self.daemon.folder().join(JOURNAL))
            .expect("its journal is read");
        journal.lines().filter(|line| line.contains(words)).count()
    }

    /// A client watching the windows, and those it was answered with.
    fn watching(&self) -> (Client, Vec<Value>) {
        let mut client = self.daemon.client();
        let said = client.ask(&json!({"id": 1, "ask": "watch", "kind": "window"}));
        let records = said["records"].as_array().cloned().unwrap_or_default();
        (client, records)
    }

    /// The keys of the windows listed now, in the order listed.
    fn listed(&self) -> Vec<String> {
        let said = self
            .daemon
            .client()
            .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));
        let records = said["records"].as_array().cloned().unwrap_or_default();
        let key = |record: &Value| record["key"].as_str().unwrap_or_default().to_owned();
        records.iter().map(key).collect()
    }

    /// An asker of the daemon, which is `whose`.
    fn asker(&self, whose: &Whose) -> Asker {
        let folder = self.daemon.folder();
        Asker::started(&folder.join("daemons/ostioles.sock"), folder, whose)
    }

    /// The daemon's answer to a show of the cell at `address`, in the
    /// window `named` where one is, asked as his own press.
    fn shows(&self, address: &str, named: Option<&str>) -> Value {
        let mut asked = json!({"id": 1, "ask": "show", "address": address});
        if let Some(named) = named {
            asked["window"] = json!(named);
        }
        self.asker(&Whose::His).asks(&asked)
    }

    /// The keys of the windows the daemon lists as showing the cell at
    /// `address`.
    fn showing(&self, address: &str) -> Vec<String> {
        let said = self
            .daemon
            .client()
            .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));
        let records = said["records"].as_array().cloned().unwrap_or_default();
        let on = |record: &&Value| record["shows"]["address"] == address;
        let key = |record: &Value| record["key"].as_str().unwrap_or_default().to_owned();
        records.iter().filter(on).map(key).collect()
    }

    /// Two windows open and listed, the one touched earlier on the cell
    /// K7QF2M and the one touched later, listed first, on B3QV1X.
    fn with_two_windows(&self) -> (Window, Window) {
        let earlier = Window::open(&self.windows(), &on("K7QF2M", 5000));
        let later = Window::open(&self.windows(), &on("B3QV1X", 7000));
        let both = [later.key(), earlier.key()];
        until("the two windows were never listed, the later first", || {
            self.listed() == both
        });
        (earlier, later)
    }
}

#[test]
fn hello_says_the_folder_it_follows_answers() {
    let running = Running::start("hello");

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "hello"}));

    assert_eq!(said["version"], 1, "the interface's version: {said}");
    assert_eq!(said["domain"], "ostioles", "its domain: {said}");
    assert_eq!(
        said["sources"],
        json!({"windows": "answering"}),
        "how the windows' folder stands: {said}"
    );
}

#[test]
fn a_window_open_before_it_started_is_in_its_first_answer() {
    let says = on("K7QF2M", 5000);
    let (running, window) =
        Running::through("open-before", &[], |windows| Window::open(windows, &says));

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));

    assert_eq!(
        said["records"],
        json!([window.record(&says)]),
        "the first answer holds the window as its socket says it"
    );
}

#[test]
fn a_window_opened_after_is_told_as_its_socket_says_it() {
    let running = Running::start("opened-after");
    let (mut client, records) = running.watching();
    assert_eq!(records, Vec::<Value>::new(), "no window is open yet");

    let says = on("K7QF2M", 5000);
    let window = Window::open(&running.windows(), &says);

    assert_eq!(
        client.changed(&window.key()),
        window.record(&says),
        "the window, under its own key, its nulls as it says them"
    );
}

#[test]
fn what_a_window_says_anew_is_told() {
    let running = Running::start("says-anew");
    let (mut client, _) = running.watching();
    let says = on("K7QF2M", 5000);
    let window = Window::open(&running.windows(), &says);
    client.changed(&window.key());

    let turned = json!({"shows": null, "opening": "B3QV1X", "touched": 6000});
    window.says(&turned);

    let told = client.changed(&window.key());
    assert_eq!(
        told.get("shows"),
        Some(&Value::Null),
        "the cell it shows, said as none and not left out: {told}"
    );
    assert_eq!(told["opening"], "B3QV1X", "the cell it opens: {told}");
    assert_eq!(told["touched"], 6000, "when it was touched: {told}");
    assert_eq!(
        told["buffers"],
        json!(["K7QF2M"]),
        "what it didn't say anew: {told}"
    );
}

#[test]
fn a_window_whose_socket_went_is_told_gone_though_it_runs_on() {
    let running = Running::start("went");
    let (mut client, _) = running.watching();
    let window = Window::open(&running.windows(), &on("K7QF2M", 5000));
    client.changed(&window.key());

    window.takes_its_socket_away();

    assert_eq!(
        client.gone(),
        [json!(window.key())],
        "the window whose socket went"
    );
}

#[test]
fn a_window_killed_is_told_gone_though_its_socket_stays() {
    let running = Running::start("killed");
    let (mut client, _) = running.watching();
    let mut window = Window::open(&running.windows(), &on("K7QF2M", 5000));
    client.changed(&window.key());

    window.is_killed();

    assert_eq!(client.gone(), [json!(window.key())], "the window killed");
    assert!(
        window.socket.exists(),
        "its socket was taken away, which is its window's to do"
    );
}

#[test]
fn the_window_touched_last_is_listed_first() {
    let running = Running::start("touched-last");
    let earlier = Window::open(&running.windows(), &on("K7QF2M", 5000));
    let later = Window::open(&running.windows(), &on("B3QV1X", 7000));
    let both = [later.key(), earlier.key()];
    until("the two windows were never listed, the later first", || {
        running.listed() == both
    });

    earlier.says(&json!({"touched": 9000}));

    let turned = [earlier.key(), later.key()];
    until("the window touched since was never listed first", || {
        running.listed() == turned
    });
}

#[test]
fn a_record_under_another_windows_key_is_no_windows() {
    let mut says = on("K7QF2M", 9000);
    says["key"] = json!("window:1");
    // Open as the daemon starts, so its first answer comes once this
    // socket has said its record, and would hold it were it any window's.
    let (running, _posing) =
        Running::through("anothers-key", &[], |windows| Window::open(windows, &says));
    assert_eq!(running.listed(), Vec::<String>::new(), "its first answer");

    let window = Window::open(&running.windows(), &on("B3QV1X", 5000));

    until("the window under its own key was never listed", || {
        running.listed().contains(&window.key())
    });
    assert_eq!(running.listed(), [window.key()]);
}

#[test]
fn a_socket_named_for_another_process_is_no_windows() {
    // This test's own process lives, and is no window. The socket under
    // its number is there as the daemon starts, so its first answer comes
    // once that socket was tried, and would hold it were it a window's.
    let (running, _posing) = Running::through("anothers-name", &[], |windows| {
        Window::posing_as(windows, std::process::id(), &on("K7QF2M", 9000))
    });
    assert_eq!(running.listed(), Vec::<String>::new(), "its first answer");

    let window = Window::open(&running.windows(), &on("B3QV1X", 5000));

    until(
        "the window that listens at its own name was never listed",
        || running.listed().contains(&window.key()),
    );
    assert_eq!(running.listed(), [window.key()]);
}

#[test]
fn names_it_follows_no_longer_keep_no_window_out() {
    // As many names as it follows windows at once, each a file that is
    // no socket, named for a number past any the kernel gives a process.
    let (running, ()) = Running::through("crowded", &[], |windows| {
        std::fs::create_dir_all(windows).expect("the windows' folder is made");
        let most = u32::try_from(MOST).expect("the most followed is a small number");
        for name in 0..most {
            let named = windows.join((NO_PROCESS + name).to_string());
            std::fs::write(named, "").expect("a name is laid there");
        }
    });

    let window = Window::open(&running.windows(), &on("K7QF2M", 9000));

    until(
        "a window opened after as many names were given up was never listed",
        || running.listed().contains(&window.key()),
    );
    assert_eq!(running.listed(), [window.key()]);
}

#[test]
fn a_name_laid_over_and_over_is_the_journals_once() {
    let running = Running::start("laid-again");
    // The daemon's socket is there before it has made the windows'
    // folder, and making one that is there already is no failure of
    // either's.
    std::fs::create_dir_all(running.windows()).expect("the windows' folder is made");
    // The first process lives, is no window, and isn't this test, which
    // listens on a socket under its number.
    let named = running.windows().join("1");
    let lay = || {
        let socket = UnixListener::bind(&named).expect("a socket is made under the name");
        socket
            .set_nonblocking(true)
            .expect("it's asked without waiting");
        // The daemon having reached it, it has read who listens.
        until("the daemon never tried the name laid", || {
            socket.accept().is_ok()
        });
        std::fs::remove_file(&named).expect("the name is taken away");
    };

    for _ in 0..5 {
        lay();
    }

    let anothers = "is listened on by";
    until("the journal was never told whose the socket is", || {
        running.told(anothers) > 0
    });
    assert_eq!(
        running.told(anothers),
        1,
        "one line says it, and the next of its kind waits a minute"
    );
}

#[test]
fn a_window_that_never_answers_holds_up_no_answer() {
    // A socket this test's own process listens on and never answers.
    let (running, _silent) = Running::through("silent", &[], |windows| {
        std::fs::create_dir_all(windows).expect("the windows' folder is made");
        UnixListener::bind(windows.join(std::process::id().to_string()))
            .expect("a socket is made there")
    });

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));

    assert_eq!(said["records"], json!([]), "what it was answered: {said}");
}

#[test]
fn its_first_answer_waits_on_a_window_slow_to_answer() {
    // A window this test's own process stands in for, which takes the
    // daemon's watch only a while after the daemon's own socket is
    // there to ask: an answer that didn't wait on it holds no window.
    let own = std::process::id();
    let record = said_first(own, &on("K7QF2M", 5000));
    let (running, ()) = Running::through("slow-window", &[], |windows| {
        let listener =
            serve::listen(&windows.join(own.to_string())).expect("the window's socket is made");
        let asked_at = windows
            .parent()
            .and_then(Path::parent)
            .expect("the windows' folder is in the daemon's")
            .join("daemons/ostioles.sock");
        let shared = Shared::new(WINDOW, Box::new(|_: &Value| None));
        shared.change(vec![record.clone()], json!({}));
        std::thread::spawn(move || {
            until("the daemon's socket was never made", || asked_at.exists());
            // Long enough that a daemon which didn't wait has answered
            // the ask sent as its socket came, and well inside the
            // second a window's first answer is waited on.
            std::thread::sleep(Duration::from_millis(150));
            serve::accept(shared, listener);
        });
    });

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));

    assert_eq!(
        said["records"],
        json!([record]),
        "the first answer holds the window that was slow to say itself"
    );
}

#[test]
fn a_folder_that_cant_be_watched_is_said_so() {
    // A file where the folder's own folder would be, so none can be made.
    let (running, ()) = Running::through("unwatched", &[], |windows| {
        let above = windows.parent().expect("the folder is in another");
        std::fs::write(above, "").expect("a file is left in its place");
    });

    let mut client = running.daemon.client();
    let hello = client.ask(&json!({"id": 1, "ask": "hello"}));
    let listed = client.ask(&json!({"id": 2, "ask": "list", "kind": "window"}));

    assert_eq!(
        hello["sources"],
        json!({"windows": "not answering"}),
        "how the windows' folder stands: {hello}"
    );
    assert_eq!(listed["records"], json!([]), "what it lists: {listed}");
}

#[test]
fn a_folder_unwatched_for_another_reason_since_is_the_journals_too() {
    let running = Running::start("unwatched-anew");
    // It answers once the folder has said what is in it, so it is there.
    running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "hello"}));
    let windows = running.windows();
    let aside = windows.with_extension("aside");

    std::fs::rename(&windows, &aside).expect("the folder is moved aside");
    std::os::unix::fs::symlink(&aside, &windows).expect("a link is laid in its place");

    until("the journal was never told the folder went", || {
        running.told("the folder went") > 0
    });
    until(
        "the journal was never told why the folder stays unwatched",
        || running.told("it is a link") > 0,
    );
}

#[test]
fn started_as_systemd_starts_it_it_answers_on_the_socket_handed_it() {
    let says = on("K7QF2M", 5000);
    let (running, window) = Running::through(
        "handed",
        &["systemd-socket-activate", "--listen={socket}"],
        |windows| Window::open(windows, &says),
    );

    let said = running
        .daemon
        .client()
        .ask(&json!({"id": 1, "ask": "list", "kind": "window"}));

    assert_eq!(
        said["records"],
        json!([window.record(&says)]),
        "the window open as its first ask started it"
    );
}

/// The page's examples, each an ask and what it is answered.
fn examples() -> Vec<Value> {
    let beside = concat!(env!("CARGO_MANIFEST_DIR"), "/../portal/contract/asks.jsonl");
    let examples = std::fs::read_to_string(beside).expect("the page's examples are read");
    let example = |line: &str| serde_json::from_str(line).expect("an example is a line of JSON");
    examples.lines().map(example).collect()
}

/// The record the page's examples give the window `key`, in whichever
/// answer of theirs reads one.
fn exampled(examples: &[Value], key: &Value) -> Value {
    let records = |example: &Value| example["answer"]["records"].as_array().cloned();
    let mut records = examples.iter().filter_map(records).flatten();
    records
        .find(|record| record["key"] == *key)
        .unwrap_or_else(|| panic!("an example has {key} open, and no example's answer reads it"))
}

/// What an example says of itself that these cases read: a key more is
/// one nothing here stages, so its example fails rather than passes.
const READ: [&str; 6] = ["of", "case", "given", "when", "ask", "answer"];

/// The windows an example has open, each standing in, with the key and
/// the process its example gives it.
struct Exampled {
    windows: Vec<(Window, Value, Value)>,
}

impl Exampled {
    /// Opens a window in `windows` for each of `records`, the page's,
    /// which says what its record does under its own key and process
    /// and does with a show what `shows` says. The last is opened first,
    /// so the order they are listed in is none they were opened in, nor
    /// their processes' numbers'.
    fn open(windows: &Path, records: &[Value], shows: &Shows) -> Exampled {
        let opened = |record: &Value| {
            let mut says = record.clone();
            for own in ["key", "kind", "process"] {
                says.as_object_mut()
                    .expect("a record is an object")
                    .remove(own);
            }
            let window = Window::started(windows, &says, None, shows);
            (window, record["key"].clone(), record["process"].clone())
        };
        Exampled {
            windows: records.iter().rev().map(opened).collect(),
        }
    }

    /// The keys the windows standing in are served by.
    fn keys(&self) -> Vec<String> {
        self.windows
            .iter()
            .map(|(window, ..)| window.key())
            .collect()
    }

    /// `asked` as it is asked here: a window it names by its example's
    /// key named by the key of the one standing in for it.
    fn as_asked(&self, asked: &Value) -> Value {
        let mut asked = asked.clone();
        let named = |(_, key, _): &&(Window, Value, Value)| asked["window"] == *key;
        if let Some((window, ..)) = self.windows.iter().find(named) {
            asked["window"] = json!(window.key());
        }
        asked
    }

    /// `answer` as its example reads: each window's own key and process
    /// said as the example's, in a record, in what was shown and in a
    /// refusal's words.
    fn as_exampled(&self, answer: &Value) -> Value {
        let mut answer = answer.clone();
        for (window, key, process) in &self.windows {
            let own = window.key();
            let records = answer.get_mut("records").and_then(Value::as_array_mut);
            for record in records.into_iter().flatten() {
                if record["key"] == own {
                    record["key"] = key.clone();
                    record["process"] = process.clone();
                }
            }
            if let Some(shown) = answer.pointer_mut("/shown/window")
                && *shown == own
            {
                *shown = key.clone();
            }
            let key = key.as_str().expect("a key is a string");
            if let Some(message) = answer.pointer_mut("/error/message") {
                // A word and not a run of letters, since one window's
                // number may begin another's.
                let said = |word: &str| if word == own { key } else { word }.to_owned();
                let words = message.as_str().unwrap_or_default().split(' ');
                *message = json!(words.map(said).collect::<Vec<_>>().join(" "));
            }
        }
        answer
    }
}

#[test]
fn the_pages_examples_of_the_one_address_are_answered_as_they_read() {
    let page = examples();
    let mut asked_were = BTreeSet::new();
    for (line, example) in page.iter().enumerate() {
        match example["of"].as_str() {
            Some("ostioles") => {}
            // A window's own socket and its line door are the portal's
            // to answer.
            Some("window" | "door") => continue,
            of => panic!("an example is of {of:?}, which no side known here answers: {example}"),
        }
        for said in example.as_object().expect("an example is an object").keys() {
            assert!(
                READ.contains(&said.as_str()),
                "an example says its {said}, which nothing here reads: {example}"
            );
        }
        let (asked, reads) = (&example["ask"], &example["answer"]);
        // What a window does with a show, and whose the ask is.
        let (shows, whose) = match example["when"].as_str() {
            None => (Shows::Taken, Whose::His),
            Some("window-slow") => (Shows::SaidNothingTo, Whose::His),
            Some("asker-a-session") => (Shows::Taken, Whose::ASessionS("PI_BASH_CALL")),
            when => {
                panic!("an example is asked when {when:?}, which nothing here stages: {example}")
            }
        };
        let running = Running::start(&format!("example-{line}"));
        let open: Vec<Value> = match &example["given"] {
            Value::Null => Vec::new(),
            Value::Array(given) => given.iter().map(|key| exampled(&page, key)).collect(),
            given => panic!("an example has {given} open, which is no list of keys: {example}"),
        };
        let exampled = Exampled::open(&running.windows(), &open, &shows);
        until("the example's windows were never all listed", || {
            running.listed().len() == exampled.keys().len()
        });
        let asked = exampled.as_asked(asked);
        let mut reads = reads.clone();
        let mut said = match asked["ask"].as_str() {
            // A read is any program's, a session's command's too.
            Some("hello" | "list") => running.daemon.client().ask(&asked),
            // Where its window says nothing, this waits the daemon's
            // whole wait on one, which is what the example reads.
            Some("show") => running.asker(&whose).asks(&asked),
            ask => panic!("an example asks {ask:?}, which nothing here asks: {example}"),
        };
        if asked["ask"] == "hello" {
            // When it started is its own, and no example's to give.
            assert!(said["since"].is_u64(), "when it started: {said}");
            said["since"].take();
            reads["since"].take();
        }
        assert_eq!(exampled.as_exampled(&said), reads, "{}", example["case"]);
        asked_were.insert(asked["ask"].as_str().unwrap_or_default().to_owned());
    }
    assert_eq!(
        Vec::from_iter(asked_were),
        ["hello", "list", "show"],
        "the asks the examples of the one address made"
    );
}

#[test]
fn a_show_with_no_window_open_is_refused() {
    let running = Running::start("show-none");

    let said = running.shows("R8ZT4C", None);

    assert_eq!(said["error"]["code"], "no-window", "{said}");
}

#[test]
fn a_show_goes_to_the_window_touched_last_which_then_says_the_cell() {
    let running = Running::start("show-touched-last");
    let (_earlier, later) = running.with_two_windows();

    let said = running.shows("R8ZT4C", None);

    assert_eq!(
        said["shown"],
        json!({"window": later.key(), "terminal": 4242, "state": "opening"}),
        "what the window touched last answered: {said}"
    );
    assert_eq!(
        later.shows(),
        "R8ZT4C",
        "what the window says it shows at its own socket"
    );
    until("the window shown the cell never said it alone", || {
        running.showing("R8ZT4C") == [later.key()]
    });
}

#[test]
fn a_window_already_on_the_cell_takes_its_show() {
    let running = Running::start("show-on-the-cell");
    let (earlier, _later) = running.with_two_windows();

    let said = running.shows("K7QF2M", None);

    assert_eq!(
        said["shown"]["window"],
        json!(earlier.key()),
        "the window on the cell, though another was touched since: {said}"
    );
    assert_eq!(
        running.showing("K7QF2M"),
        [earlier.key()],
        "the cell was shown in a second window"
    );
}

#[test]
fn a_show_naming_a_window_goes_to_it() {
    let running = Running::start("show-named");
    let (earlier, _later) = running.with_two_windows();

    let said = running.shows("R8ZT4C", Some(&earlier.key()));

    assert_eq!(
        said["shown"]["window"],
        json!(earlier.key()),
        "the window named, though another was touched since: {said}"
    );
    until("the window named never said the cell alone", || {
        running.showing("R8ZT4C") == [earlier.key()]
    });
    running.shows("R8ZT4C", Some(&earlier.key()));
    let (key, process) = (earlier.key(), earlier.key().replace("window:", ""));
    assert_eq!(
        running.told(&format!(" in \"{key}\", asked of process {process}")),
        2,
        "each show passed on is a line of the journal, a second in the minute too, \
         which says the process that was asked"
    );
}

#[test]
fn a_show_naming_a_window_not_open_is_refused() {
    let running = Running::start("show-named-not-open");
    let (_earlier, _later) = running.with_two_windows();

    let said = running.shows("R8ZT4C", Some("window:1"));

    assert_eq!(
        said["error"]["code"], "no-window",
        "two windows are open, and neither is the one named: {said}"
    );
}

#[test]
fn what_a_window_refuses_is_said_in_its_own_words() {
    let running = Running::start("show-refused");
    let refusal = json!({"code": "no-cell", "message": "its node holds no cell at R8ZT4C"});
    let window = Window::refusing(&running.windows(), &on("K7QF2M", 5000), &refusal);
    until("the window was never listed", || {
        running.listed() == [window.key()]
    });

    let said = running.shows("R8ZT4C", None);

    assert_eq!(said["error"], refusal, "the window's own refusal: {said}");
}

#[test]
fn a_show_is_passed_on_with_no_wait_of_the_daemons_own() {
    // A frame at sixty a second is what the daemon adds to a press on an
    // idle host: it holds the windows already, so a show is one
    // connection made and one line each way. The bound is stretched by
    // how busy the host is and a quarter second is added (test-pace), so
    // what the case tells apart is a daemon that waits on a clock of its
    // own before it passes a show on, and no frame is measured here.
    const A_FRAME: Duration = Duration::from_millis(16);
    let running = Running::start("show-no-wait");
    let (_earlier, later) = running.with_two_windows();
    let mut his = running.asker(&Whose::His);

    let asked = Timed::start();
    let said = his.asks(&json!({"id": 1, "ask": "show", "address": "R8ZT4C"}));

    assert!(
        asked.within(A_FRAME),
        "a show passed to its window {}",
        asked.said(A_FRAME)
    );
    assert_eq!(
        said["shown"]["window"],
        json!(later.key()),
        "and it was the window touched last that took it: {said}"
    );
}

#[test]
fn a_show_a_sessions_command_asks_is_refused_and_no_window_is_asked() {
    let running = Running::start("show-a-sessions");
    let (earlier, later) = running.with_two_windows();
    let show = json!({"id": 1, "ask": "show", "address": "R8ZT4C"});

    for mark in A_SESSION_S {
        let said = running.asker(&Whose::ASessionS(mark)).asks(&show);

        assert_eq!(
            said["error"]["code"], "not-the-persons",
            "asked by a process that carries {mark}: {said}"
        );
    }
    let no_address = running
        .asker(&Whose::ASessionS("PI_BASH_CALL"))
        .asks(&json!({"id": 1, "ask": "show"}));
    assert_eq!(
        no_address["error"]["code"], "not-the-persons",
        "who asked is said before what the ask got wrong: {no_address}"
    );
    assert_eq!(
        [earlier.shows(), later.shows()],
        [json!("K7QF2M"), json!("B3QV1X")],
        "a window was passed a show that was refused"
    );
    assert_eq!(
        running.told("was refused as \"not-the-persons\": it carries PI_BASH_CALL"),
        1,
        "the journal says who asked the first and what it carries"
    );
    assert_eq!(
        running.told("was refused as"),
        1,
        "three refused alike in a moment are three lines of the journal"
    );
}

#[test]
fn a_show_asked_by_what_a_sessions_command_started_is_refused() {
    let running = Running::start("show-started");
    let (earlier, later) = running.with_two_windows();
    let show = json!({"id": 1, "ask": "show", "address": "R8ZT4C"});

    let said = running
        .asker(&Whose::StartedByASessionS("SUBAGENT_RUN_ID"))
        .asks(&show);

    assert_eq!(
        said["error"]["code"], "not-the-persons",
        "asked by a process that carries none, started by one that does: {said}"
    );
    assert_eq!(
        [earlier.shows(), later.shows()],
        [json!("K7QF2M"), json!("B3QV1X")],
        "a window was passed a show that was refused"
    );
    assert_eq!(
        running.told("which started it, carries SUBAGENT_RUN_ID"),
        1,
        "the journal names the process that carries it"
    );
}

#[test]
fn a_sessions_command_reads_the_windows_as_any_program_does() {
    let running = Running::start("read");
    let (earlier, later) = running.with_two_windows();

    let said = running
        .asker(&Whose::ASessionS("PI_BASH_CALL"))
        .asks(&json!({"id": 1, "ask": "list", "kind": "window"}));

    let records = said["records"].as_array().cloned().unwrap_or_default();
    let keys: Vec<&Value> = records.iter().map(|record| &record["key"]).collect();
    assert_eq!(keys, [&json!(later.key()), &json!(earlier.key())], "{said}");
}
