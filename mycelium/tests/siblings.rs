//! Two workers linked to each other with no home between them: each
//! tells the other every session it holds, whole only those that work
//! with one of the other's and of those the first sixty-four, the
//! rest as who they are alone, and keeps as many of the other's,
//! so a session past a worker's first sixty-four is one a sibling's
//! sessions can write to; and says to each end which machines tell it
//! their sessions themselves, so home tells it no stub of one. And
//! which of them a worker says it asks nothing of how a take went: one
//! whose key was pinned from a way passed on, never one a hand pinned.
//! And which of them a worker says keeps copies of quests: one whose
//! line says so in its own words, never a way's. And whose node a
//! worker hears under its machine's name over a way's key: one whose
//! way the machine that made the worker passed on, as its line says.
//! And whose word of a lane's starter a worker keeps: said again, the
//! one the row kept names, though the starter lives here since.

use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
use process::{made, mycelium};
use serde_json::{Value, json};
use standing::a_worker;

mod process;
mod standing;

/// How long the node has to start, and a link to say or keep what is
/// waited for.
const PATIENCE: Duration = Duration::from_secs(30);

/// How many sessions a worker holds here: more than the sixty-four one
/// worker told another before.
const SESSIONS: usize = 70;

/// How many of them are told whole.
const WHOLE: usize = 64;

/// A node, or a link's end, stopped once the test is done with it,
/// however it ends.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The id of the `nth` session `machine` holds, in the order of ids.
fn session(machine: &str, nth: usize) -> String {
    format!("{machine}-{nth:03}")
}

/// The quest group every session here works in, so each works with
/// every other.
const WORKS_IN: &str = "#quest/harbor";

/// The presence of the `nth` session `machine` holds, as its harness
/// writes one: who it is, and `model`, which is no part of that.
fn presence(machine: &str, nth: usize) -> Value {
    json!({
        "session": session(machine, nth),
        "addresses": [format!("{}{nth:03}", &machine[..3].to_uppercase())],
        "groups": [WORKS_IN],
        "title": format!("the seat {nth} of {machine}"),
        "model": "a model no other machine reads",
    })
}

/// The folder `home`'s mesh keeps presences in, made.
fn presences(home: &Path) -> PathBuf {
    let kept = home.join("s/pi/agentic-harness.pi/mesh-workflow/presence");
    fs::create_dir_all(&kept).expect("the folder of presences is made");
    kept
}

/// A node serving in `home` as kestrel, a worker.
fn kestrel(home: &Path) -> Running {
    kestrel_told(home, &[])
}

/// Kestrel's node ([`kestrel`]), started with `told` besides.
fn kestrel_told(home: &Path, told: &[&str]) -> Running {
    a_worker(home);
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r").join("mycelium"))
        .expect("its runtime folder is made");
    Running(
        mycelium(home, &[&["node", "--machine", "kestrel"], told].concat())
            .current_dir(home)
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    )
}

/// The far end of a link dialled beside a node, which the test plays.
struct Far {
    _end: Running,
    says: mpsc::Receiver<String>,
    hears: ChildStdin,
}

impl Far {
    /// The next frame the end says, within what is left until `by`.
    fn next(&self, by: Instant, waited: &str) -> Value {
        let left = by.saturating_duration_since(Instant::now());
        let line = (self.says.recv_timeout(left))
            .unwrap_or_else(|_| panic!("the link said no more while {waited}"));
        serde_json::from_str(&line).unwrap_or_else(|error| panic!("no JSON line ({error}): {line}"))
    }

    /// Says `frame` to the end.
    fn say(&mut self, frame: &Value) {
        writeln!(self.hears, "{frame}").expect("the far end says it");
    }

    /// Says what the end said its machine declares back to it as
    /// `machine`'s, so both declare the same, a worker: what its node
    /// answered, never what an end says while its node is slow to.
    fn declares_as_it_does(&mut self, machine: &str) {
        let by = Instant::now() + PATIENCE;
        let mut theirs = loop {
            let frame = self.next(by, "its machine was waited for");
            if frame["Machine"]["declared"].is_object() {
                break frame;
            }
        };
        theirs["Machine"]["name"] = json!(machine);
        self.say(&theirs);
    }

    /// Says a session of `machine`'s own, which works where each of
    /// the node's does, so the node tells it whole those it would: a
    /// worker beside reads whole only what works with one of its own.
    fn works_beside(&mut self, machine: &str) {
        self.say(&json!({"Presence": {
            "session": session(machine, 1),
            "body": presence(machine, 1),
            "leases": [],
        }}));
    }

    /// Hears the end until it says its machine linking `links`, the
    /// machines that tell it their sessions themselves, or none of
    /// them where `links` is null.
    fn says_it_links(&self, links: &Value) {
        let by = Instant::now() + PATIENCE;
        let waited = format!("its machine was waited for, linking {links}");
        loop {
            let frame = self.next(by, &waited);
            let said = frame.get("Machine").map(|machine| &machine["links"]);
            if said == Some(links) {
                break;
            }
        }
    }

    /// Ends the link as its far end hangs up, and waits for the end
    /// beside the node to be gone.
    fn hangs_up(self) {
        let Self {
            _end: mut end,
            hears,
            ..
        } = self;
        drop(hears);
        let _ = end.0.wait();
    }
}

/// A link's end beside `home`'s node, come in by a key pinned to
/// `machine`, once the far end said hello as that machine, a worker as
/// the node's is, in a hello otherwise the end's own that says it
/// tells and keeps every session, each said whole rather than as what
/// moved.
fn linked(home: &Path, machine: &str) -> Far {
    linked_as(home, machine, &[])
}

/// Where the end of `machine`'s link beside `home`'s node keeps what
/// it says in its log ([`linked_as`]).
fn said_by(home: &Path, machine: &str) -> PathBuf {
    home.join(format!("{machine}.said"))
}

/// A link's end beside `home`'s node as [`linked`] has it, started
/// with each of `told` in its environment besides, as the line of a
/// file of keys that lets it in may set them.
fn linked_as(home: &Path, machine: &str, told: &[(&str, &str)]) -> Far {
    linked_saying(home, machine, &[], told)
}

/// A link's end as [`linked_as`] has it, whose line says each of
/// `words` besides, after the machine it names.
fn linked_saying(home: &Path, machine: &str, words: &[&str], told: &[(&str, &str)]) -> Far {
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    let line = [&["ssh", "--from", machine], words].concat();
    let mut end = Running(
        mycelium(home, &line)
            // Whatever runs the tests may say it; a link here says
            // only what it is `told`.
            .env_remove("MYCELIUM_FROM_A_WAY")
            .envs(told.iter().copied())
            .env("SSH_ORIGINAL_COMMAND", "mycelium link --realm work")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(fs::File::create(said_by(home, machine)).expect("its log is kept"))
            .spawn()
            .expect("the link starts"),
    );
    let mut said = BufReader::new(end.0.stdout.take().expect("what it says is kept"));
    let mut hello = String::new();
    said.read_line(&mut hello).expect("its hello is read");
    let mut ours: Value = serde_json::from_str(&hello)
        .unwrap_or_else(|error| panic!("no JSON line ({error}): {hello}"));
    ours["Hello"]["machine"] = json!(machine);
    ours["Hello"]["releases"] = json!(false);
    ours["Hello"]["patches"] = json!(false);
    ours["Hello"]["many"] = json!(true);
    let mut hears = end.0.stdin.take().expect("what it hears is kept");
    writeln!(hears, "{ours}").expect("the far end says hello");
    let (telling, says) = mpsc::channel();
    std::thread::spawn(move || {
        loop {
            let mut line = String::new();
            let read = said.read_line(&mut line);
            let over = !matches!(read, Ok(read) if read > 0);
            if telling.send(line).is_err() || over {
                break;
            }
        }
    });
    let mut far = Far {
        _end: end,
        says,
        hears,
    };
    far.declares_as_it_does(machine);
    far
}

/// Writes into `kept` the presence of each of the [`SESSIONS`] sessions
/// kestrel holds, each its harness's while this test runs.
fn each_present(kept: &Path) {
    let owner = json!({"pid": std::process::id()});
    for nth in 1..=SESSIONS {
        let mut body = presence("kestrel", nth);
        body["owner"] = owner.clone();
        let file = format!("{}.json", session("kestrel", nth));
        fs::write(kept.join(file), body.to_string()).expect("a presence is written");
    }
}

/// Hears the end until what it said last of each session, kept in
/// `told`, is of `seats` of them as they stay: the first [`WHOLE`] in
/// the order of their ids whole, the rest as who they are.
fn settles(far: &Far, told: &mut BTreeMap<String, Value>, sessions: usize) {
    settles_with(far, told, sessions, WHOLE);
}

/// Hears the end as [`settles`] does, until the first `whole` of the
/// sessions are told whole and the rest as who they are.
fn settles_with(far: &Far, told: &mut BTreeMap<String, Value>, sessions: usize, whole: usize) {
    let settled = |told: &BTreeMap<String, Value>| {
        told.len() == sessions
            && told
                .values()
                .enumerate()
                .all(|(nth, body)| body.get("model").is_some() == (nth < whole))
    };
    let by = Instant::now() + PATIENCE;
    while !settled(told) {
        let waited = format!(
            "{} of its {sessions} sessions were told, {} of them whole",
            told.len(),
            told.values()
                .filter(|body| body.get("model").is_some())
                .count()
        );
        let frame = far.next(by, &waited);
        if let Some(said) = frame.get("Presence") {
            let session = said["session"].as_str().expect("a session's id");
            told.insert(session.to_owned(), said["body"].clone());
        } else if let Some(ended) = frame["Ended"]["session"].as_str() {
            told.remove(ended);
        }
    }
}

// A room's sessions past its first sixty-four were told to no sibling,
// so with home out of reach nothing on another room could write to
// one: the harness refuses an address its store holds no presence of.
// Told as who it is, each can be written to (the owner's go for the
// slice with no hub, 5 December 2026).
#[test]
fn a_machine_tells_a_sibling_each_session_past_the_first_as_who_it_is() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    each_present(&presences(home));
    let _node = kestrel(home);
    let mut far = linked(home, "osprey");
    far.works_beside("osprey");

    let mut told = BTreeMap::new();
    settles(&far, &mut told, SESSIONS);

    let last = &told[&session("kestrel", SESSIONS)];
    assert_eq!(
        (&last["addresses"], &last["title"]),
        (&json!(["KES070"]), &json!("the seat 70 of kestrel")),
        "one told as who it is says what it is reached by"
    );
}

// Which sessions go whole holds as the count moves: one told whole
// stays so, and the first told as who it is goes whole only once one
// told whole ends, so no session a sibling holds whole is cut under
// it (our council, 5 December 2026).
#[test]
fn a_session_told_as_who_it_is_goes_whole_once_one_told_whole_ends() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let kept = presences(home);
    each_present(&kept);
    let _node = kestrel(home);
    let mut far = linked(home, "osprey");
    far.works_beside("osprey");
    let mut told = BTreeMap::new();
    settles(&far, &mut told, SESSIONS);

    let first = format!("{}.json", session("kestrel", 1));
    fs::remove_file(kept.join(first)).expect("its first session ends");
    settles(&far, &mut told, SESSIONS - 1);

    assert!(
        !told.contains_key(&session("kestrel", 1)),
        "the session that ended is still told"
    );
    let next = &told[&session("kestrel", WHOLE + 1)];
    assert!(
        next.get("model").is_some(),
        "the first told as who it is didn't go whole: {next}"
    );
}

// An agents' machine told a sibling its first sixty-four sessions whole,
// their steps and doings with them, whatever the sibling worked on. It
// tells whole only a session that works with one of the sibling's
// own, so a sibling with no session reads each as who it is, and the
// first sixty-four whole once a session of its own works where they
// do.
#[test]
fn a_machine_tells_a_sibling_whole_only_once_a_session_of_its_own_works_with_them() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    each_present(&presences(home));
    let _node = kestrel(home);
    let mut far = linked(home, "osprey");

    let mut told = BTreeMap::new();
    settles_with(&far, &mut told, SESSIONS, 0);
    let first = &told[&session("kestrel", 1)];
    assert_eq!(
        (&first["addresses"], &first["title"]),
        (&json!(["KES001"]), &json!("the seat 1 of kestrel")),
        "one told as who it is says what it is reached by"
    );

    far.works_beside("osprey");
    settles(&far, &mut told, SESSIONS);
}

// The end that hears held to sixty-four too, whatever it was told, so
// a sibling that told more had the rest left out.
#[test]
fn a_machine_keeps_each_session_a_sibling_tells_past_the_first() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let kept = presences(home);
    let _node = kestrel(home);
    let mut far = linked(home, "osprey");

    for nth in 1..=SESSIONS {
        let frame = json!({"Presence": {
            "session": session("osprey", nth),
            "body": presence("osprey", nth),
            "leases": [],
        }});
        far.say(&frame);
    }

    let last = kept.join(format!("{}.json", session("osprey", SESSIONS)));
    made(home, &last, PATIENCE);
    let held = fs::read_dir(&kept)
        .expect("the presences are read")
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("osprey-"))
        .count();
    assert_eq!(held, SESSIONS, "each session the sibling told is kept");
}

/// Says to the end, as wren's node says it, that wren's `nth` session
/// is a lane titled `title`, in a hold the cell going by WRE001 started.
fn lane_said(far: &mut Far, nth: usize, title: &str) {
    let mut body = presence("wren", nth);
    body["title"] = json!(title);
    far.say(&json!({"Presence": {
        "session": session("wren", nth),
        "body": body,
        "leases": [],
        "held": format!("5e55{nth:04}"),
        "started_by": "WRE001",
    }}));
}

/// The starter the node keeps of wren's lane `lane`, read once it
/// keeps wren's session `then`, said here after all said before it.
fn starter_of(far: &mut Far, kept: &Path, lane: usize, then: usize) -> Value {
    let file = |nth| kept.join(format!("{}.json", session("wren", nth)));
    far.say(&json!({"Presence": {
        "session": session("wren", then),
        "body": presence("wren", then),
        "leases": [],
    }}));
    made(kept, &file(then), PATIENCE);
    let lane = fs::read_to_string(file(lane)).expect("the lane's presence is kept");
    let lane: Value = serde_json::from_str(&lane).expect("a presence is JSON");
    lane["startedByAs"].clone()
}

// A cell that started a lane on a worker is carried to the machine
// that hears that worker, and shows here by a presence of its own. The
// lane said again keeps its starter by the row kept of it, and a lane
// first said since is given none: a worker names no session living
// elsewhere, but a word kept already gives it none it lacked.
#[test]
fn a_lane_said_again_keeps_a_starter_come_to_live_on_the_machine_that_hears() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let kept = presences(home);
    let _node = kestrel(home);
    let mut far = linked(home, "wren");
    far.works_beside("wren");
    lane_said(&mut far, 2, "a lane");
    assert_eq!(
        starter_of(&mut far, &kept, 2, 3),
        json!("WRE001"),
        "wanted the starter kept while it shows on wren alone"
    );

    far.say(&json!({"Ended": {"session": session("wren", 1)}}));
    let mut here = presence("kestrel", 1);
    here["addresses"] = json!(["WRE001"]);
    here["owner"] = json!({"pid": std::process::id()});
    fs::write(kept.join("kestrel-001.json"), here.to_string()).expect("its presence is written");
    let by = Instant::now() + PATIENCE;
    loop {
        let frame = far.next(by, "kestrel's own session was waited for");
        if frame["Presence"]["session"] == "kestrel-001" {
            break;
        }
    }
    lane_said(&mut far, 2, "a lane said again");
    lane_said(&mut far, 4, "a lane first said since");

    assert_eq!(
        starter_of(&mut far, &kept, 2, 5),
        json!("WRE001"),
        "wanted the lane said again to keep the starter its row names"
    );
    assert_eq!(
        starter_of(&mut far, &kept, 4, 6),
        Value::Null,
        "wanted a lane first said since the starter moved given none"
    );
}

// Home told a room a stub of each session living on a sibling, though
// the sibling told the room of each itself over the link between
// them, since nothing said which machines a room links. A room says
// them with its machine, at once as they move, to every end (the
// slice with no hub, 5 December 2026).
#[test]
fn a_worker_machine_says_which_machines_tell_it_their_sessions_themselves() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let kept = presences(home);
    // Another's worker, as the socket its sessions speak through says: an
    // end of a node that is nobody's tells stubs, and says none it links.
    let worker = home.join("r/worker.sock").display().to_string();
    let own = rustix::process::getuid().as_raw().to_string();
    let _node = kestrel_told(home, &["--worker-socket", &worker, "--worker-uid", &own]);
    let skiff = linked(home, "skiff");
    let mut osprey = linked(home, "osprey");

    osprey.works_beside("osprey");
    made(
        home,
        &kept.join(format!("{}.json", session("osprey", 1))),
        PATIENCE,
    );
    skiff.says_it_links(&json!(["osprey"]));

    osprey.hangs_up();
    skiff.says_it_links(&Value::Null);
}

// KP0L6A a35e3554, 7 December 2026: what reads a room's ways lets in
// a key for each machine a way names, pinned to that name by the line
// it writes, and a way is the word of whichever machine passed it on.
// A build, a quest and a lend between rooms are each held again at
// the room that takes them. How a take went is one room's word,
// rested on as said, so a room asks it only of an end a hand pinned:
// the line that lets a way's key in says so of itself, by a variable
// an older build reads past, and the end beside the node says as it
// opens that it asks nothing over that link. Any word in the variable
// marks it, and none at all, so a line that says it another way
// fails closed; only a line that doesn't say it is a hand's pin.
//
// The ask itself isn't tried with the program: a node hands its asks
// to no link a session's harness runs above, as one runs above every
// link a test starts where a session runs the tests.
#[test]
fn a_link_let_in_by_a_key_a_way_pinned_says_it_asks_nothing_of_how_a_take_went() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel(home);
    for (machine, word, marked) in [
        ("tern", None, false),
        ("wren", Some("1"), true),
        ("osprey", Some("true"), true),
        // Council 000169: nor is the word read for its sense, as one
        // that takes `1` and `true` alone would pass the two above.
        ("heron", Some("0"), true),
        ("egret", Some("false"), true),
        ("plover", Some("no"), true),
        ("dunlin", Some(" "), true),
    ] {
        let told: Vec<(&str, &str)> = word
            .map(|word| ("MYCELIUM_FROM_A_WAY", word))
            .into_iter()
            .collect();
        // Linked once the end said its machine, which it says after
        // whatever it says of the key that let the link in.
        let _far = linked_as(home, machine, &told);
        let said = fs::read_to_string(said_by(home, machine)).expect("what it said is read");
        let says = format!(
            "{machine}'s link here came in by a key pinned to that name from a way passed on \
             to kestrel, which is the word of whichever machine passed it on: {machine} is \
             asked nothing of how its take went over it"
        );
        assert_eq!(
            said.contains(&says),
            marked,
            "{machine}, let in by a line that says {word:?}, said: {said}"
        );
    }
}

// Council 000169 (F2, F16, F22): a line that sets the variable to
// nothing read as a hand's, the one saying that failed open, and the
// likeliest slip of whatever writes the line. A line that says it at
// all is a way's.
#[test]
fn a_link_let_in_by_a_line_that_says_a_way_in_no_word_is_a_ways_all_the_same() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel(home);
    let _far = linked_as(home, "wren", &[("MYCELIUM_FROM_A_WAY", "")]);
    let said = fs::read_to_string(said_by(home, "wren")).expect("what it said is read");
    assert!(
        said.contains("wren is asked nothing of how its take went over it"),
        "let in by a line that sets the variable to nothing, it said: {said}"
    );
}

/// What kestrel's end says as it opens of `machine`, whose line says
/// it keeps copies of quests.
fn keeps_copies(machine: &str) -> String {
    format!(
        "{machine}'s link here was started with the word that {machine} keeps copies of the \
         hyphae shared with it: the word of whoever started this end as {machine}'s, as a \
         line of kestrel's file of keys does"
    )
}

// The person, 8 December 2026: "we should not be relying on my
// laptop". A room reads a quest from its home alone, so a machine
// beside home is to keep copies a room may read where home can't be
// asked. Which machine that is no machine says in its hello or in
// what it declares: the line that lets its key in says it, in the
// words it runs, which whoever writes this machine's file of keys
// writes. The end says as it opens that its link was started so, and
// that is all this holds: nothing else reads the word yet.
#[test]
fn a_link_whose_line_says_its_machine_keeps_copies_says_so_as_it_opens() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel(home);
    let _far = linked_saying(home, "wren", &["--keeps-copies"], &[]);
    let said = fs::read_to_string(said_by(home, "wren")).expect("what it said is read");
    assert!(
        said.contains(&keeps_copies("wren")),
        "let in by a line that says it keeps copies, it said: {said}"
    );
}

// A way is the word of whichever machine passed it on, so a key a
// way pinned is never one of a machine that keeps copies, whatever
// its line says: the word raises what a link is held to be, where a
// way's lowers it. The end says which it read and why, so a line
// written wrongly is found in the log and not when home is down.
#[test]
fn a_line_that_says_a_way_keeps_no_copies_whatever_else_it_says() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel(home);
    for (machine, word) in [("wren", "1"), ("osprey", "")] {
        let told = [("MYCELIUM_FROM_A_WAY", word)];
        let _far = linked_saying(home, machine, &["--keeps-copies"], &told);
        let said = fs::read_to_string(said_by(home, machine)).expect("what it said is read");
        let both = format!(
            "{machine}'s line here says both that {machine} keeps copies of the hyphae shared \
             with it and that its key came from a way passed on: a way's key is never read \
             as that of a machine that keeps copies"
        );
        assert!(
            said.contains(&both) && !said.contains(&keeps_copies(machine)),
            "{machine}, let in by a way's line ({word:?}) that says it keeps copies, said: {said}"
        );
        assert!(
            said.contains(&format!(
                "{machine} is asked nothing of how its take went over it"
            )),
            "and its link is a way's still: {said}"
        );
    }
}

// The word is read in the line's own words alone: a variable of the
// like name, which more than the line may set, says nothing.
#[test]
fn a_link_whose_line_does_not_say_so_keeps_no_copies() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel(home);
    for (machine, told) in [
        ("tern", vec![]),
        ("heron", vec![("MYCELIUM_KEEPS_COPIES", "1")]),
        ("egret", vec![("MYCELIUM_KEEPS_COPIES", "")]),
    ] {
        let _far = linked_as(home, machine, &told);
        let said = fs::read_to_string(said_by(home, machine)).expect("what it said is read");
        assert!(
            !said.contains("keeps copies of the hyphae shared with it"),
            "{machine}, let in by a line that says nothing of it ({told:?}), said: {said}"
        );
    }
}

/// What the end of a link says of a line taken as its far end's
/// own node's.
const AS_ITS_NODES: &str = "the name its own node speaks as";

/// What it says of one held to a presence none holds.
const WAITS: &str = "which holds no presence through it";

/// Lays in `home`, before its node serves, the record that `maker`
/// made its machine, as a worker's is laid as it is made.
fn made_by(home: &Path, maker: &str) -> PathBuf {
    let state = home.join("s").join("mycelium");
    fs::create_dir_all(&state).expect("its state folder is made");
    fs::write(state.join("made-by"), format!("{maker}\n")).expect("the record is laid");
    state
}

/// Whether kestrel, serving in `home`, takes a line `machine`'s own
/// node signs as its node's, over a link let in by a line that says
/// its key came from a way in `word`: the line is said, and the
/// end's log is read once it says how it took it, hearing each
/// change to the log.
fn hears_its_node(home: &Path, machine: &str, word: &str) -> bool {
    let mut far = linked_as(home, machine, &[("MYCELIUM_FROM_A_WAY", word)]);
    let id = format!("{}-MYCELIUM-1-1", jiff::Timestamp::now().as_millisecond());
    let from = format!("mycelium@{}", machine.replace('-', "_"));
    far.say(&json!({"Have": {"messages": [], "living": []}}));
    far.say(&json!({"Message": {"id": id, "body": {
        "id": id, "from": from, "to": ["@WCJQSG"], "intent": "finding",
        "text": "the carry you ordered was refused",
    }}}));
    let log = said_by(home, machine);
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(&log, RecursiveMode::NonRecursive)
        .expect("its log is watched");
    let by = Instant::now() + PATIENCE;
    loop {
        let said = fs::read_to_string(&log).expect("what it said is read");
        if said.contains(AS_ITS_NODES) {
            return true;
        }
        if said.contains(WAITS) {
            return false;
        }
        let left = by.saturating_duration_since(Instant::now());
        assert!(
            !left.is_zero(),
            "{machine}'s end never said how it took its node's line: {said}"
        );
        // A watch that fails or times out has the log read again.
        let _ = told.recv_timeout(left);
    }
}

// The owner's seat, 10 December 2026 (9a760f59, 448f2113): two rooms
// one machine made link by keys pinned from ways, so each held the
// other's node to a presence no node holds, waited two minutes on
// each line it said and took none. A way the machine that made a
// room passed on is that maker's word, as its dial of the room is,
// so the line of the file of keys names who passed the way on, and
// where that is the machine the record laid here names, the far
// end's node is heard under its machine's name.
#[test]
fn a_machine_hears_the_node_of_a_sibling_whose_way_its_maker_passed_on() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    made_by(home, "osprey");
    let _node = kestrel(home);
    assert!(
        hears_its_node(home, "tern", "osprey"),
        "a line a sibling's node said, its way passed on by the maker, waits for a presence"
    );
}

// What stays as it was, each a door our council on a node's own
// voice closed (000015, F50): a way's key whose line names no
// machine, another than the maker, or the maker in other letters
// holds its far end to no more than its own hello.
#[test]
fn a_way_none_or_another_than_the_maker_passed_on_holds_no_node_to_its_name() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    made_by(home, "osprey");
    let _node = kestrel(home);
    for (machine, word) in [
        ("tern", "1"),
        ("wren", ""),
        ("heron", "gull"),
        ("egret", "Osprey"),
        ("plover", "osprey "),
        ("dunlin", "plover"),
    ] {
        assert!(
            !hears_its_node(home, machine, word),
            "{machine}'s node, its line saying a way in {word:?}, is heard under its name"
        );
    }
}

// Nor does the word stand alone: where no record of which machine
// made this one is laid, the line's word names a maker to nothing.
#[test]
fn a_way_said_passed_on_where_no_maker_is_kept_holds_no_node_to_its_name() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let _node = kestrel(home);
    assert!(
        !hears_its_node(home, "tern", "osprey"),
        "with no record of its maker, a line's word made a sibling's node heard"
    );
}

// Nor where the record was kept on an end's first word, which a worker
// beside this one may say before its maker does: its mark stands
// beside it, and such a record is as good as none for what the word
// buys.
#[test]
fn a_way_said_passed_on_by_a_maker_kept_on_a_first_word_holds_no_node_to_its_name() {
    let home = tempfile::tempdir().expect("the node's home");
    let home = home.path();
    let state = made_by(home, "osprey");
    fs::write(state.join("said-made-by"), "osprey").expect("its mark is laid");
    let _node = kestrel(home);
    assert!(
        !hears_its_node(home, "tern", "osprey"),
        "a record kept on a first word made a sibling's node heard"
    );
}
