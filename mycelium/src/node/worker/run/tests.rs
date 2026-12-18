//! A run a worker's session asks of a worker beside its own through the
//! worker socket: asked of that machine for the quest its session's
//! presence says, refused where it names any other machine, and counted by
//! the machine asked alone, never by the hold that asks.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
use tokio::net::UnixStream;
use tokio::sync::mpsc;

use super::super::super::tests::{P4242, alone_with, listed_as};
use super::super::sprout::tests::beside::skiff_beside_machines;
use super::super::sprout::tests::named::{declares_a_worker, maker_said, says, says_made_by};
use super::super::sprout::tests::unlike::{counted, keeps_in};
use super::super::tests::{Client, presence, worker_within};
use super::*;
use crate::facts::Attended;
use crate::store::memory::Memory;
use crate::wire::Ran;

mod act;
mod at_commit;
mod awaited;
mod cores;
mod kept;
mod maker;
mod node_stops;
mod stranger;
mod through;

/// How long a test waits on an answer before failing.
const PATIENCE: Duration = Duration::from_secs(30);

/// The quest the machine's session works on, as its presence says.
const QUEST: &str = "QEST-20261106-KP0L6A";

/// A run asked of a worker by this process: what it is answered, a line
/// each, and the end of the connection that asks it, which hangs up
/// once dropped.
struct Asked {
    heard: Lines<BufReader<OwnedReadHalf>>,
    saying: OwnedWriteHalf,
}

impl Asked {
    /// The next line it is answered, or nothing once the node hung up.
    async fn next(&mut self) -> Option<Value> {
        let line = tokio::time::timeout(PATIENCE, self.heard.next_line())
            .await
            .expect("the node answers in time")
            .expect("its answer reads");
        line.map(|line| serde_json::from_str(&line).expect("a line of JSON"))
    }
}

/// Asks `machine` the run `asked` as this process, as the worker socket
/// reads one on a connection of its own.
fn asks(machine: &Shared<Memory>, asked: Value) -> Asked {
    let asked: Running = serde_json::from_value(asked).expect("a run as the socket reads one");
    let pid = i32::try_from(std::process::id()).expect("a process id");
    let client = (pid, crate::node::started_at(Some(pid), &machine.processes));
    let (ours, theirs) = UnixStream::pair().expect("a pair of sockets");
    let (reading, writing) = theirs.into_split();
    let machine = machine.clone();
    tokio::spawn(async move {
        run(
            &machine,
            client,
            asked,
            BufReader::new(reading).lines(),
            writing,
        )
        .await;
    });
    let (hearing, saying) = ours.into_split();
    Asked {
        heard: BufReader::new(hearing).lines(),
        saying,
    }
}

/// Why `machine` refuses the run `asked` of it by this process: its one
/// line, after which the connection ends.
async fn refused(machine: &Shared<Memory>, asked: Value) -> String {
    let mut asking = asks(machine, asked);
    let said = asking.next().await.expect("an answer");
    let why = said["Err"]
        .as_str()
        .unwrap_or_else(|| panic!("it is no refusal: {said}"))
        .to_owned();
    assert_eq!(asking.next().await, None, "a refusal is one line: {why}");
    why
}

/// A run of `true` on `machine`, as the worker socket reads one.
fn on(machine: &str) -> Value {
    json!({"on": machine, "command": ["true"]})
}

/// Each run `runs` holds, as its machine was asked it.
fn asked_of(runs: &Mutex<Vec<(Run, mpsc::Sender<Ran>)>>) -> Vec<Run> {
    let runs = runs.lock().expect("what the room was asked");
    runs.iter().map(|(run, _)| run.clone()).collect()
}

/// Skiff beside its machines ([`skiff_beside_machines`]), declaring
/// itself a worker as a machine made to work does, so its node asks
/// no judge of what leaves it before it sends a run on.
fn skiff_made_to_work(dir: &Path) -> (Shared<Memory>, PathBuf, PathBuf) {
    let made = skiff_beside_machines(dir);
    declares_a_worker(&made.0);
    made
}

// Joel, 5 December 2026 (b4b38cff): "a mycelial network that is self
// supporting and growing". A room ran a command for the room beside
// it (#1168, #1222) and no seat could ask one: a room's session has
// no node socket, and its worker socket took no run. KP0L6A
// 13322842, fa3b38f7: the worker socket takes a session's run as it
// takes its sprout, for the quest the node's own listing of that
// session says, never one the ask names.
#[tokio::test]
async fn a_session_runs_a_command_on_a_machine_beside_its_own_for_the_quest_its_presence_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_made_to_work(dir.path());
    let said = vec![Ran::Out("cmFuCg==".to_owned()), Ran::Exited(3)];
    let tern = machine.asks.running_as("tern", said);
    let kestrel = machine.asks.running_as("kestrel", Vec::new());
    // Pi's own record of the session names another quest: on a worker a
    // fenced shell may write it, so no run asked here reads it.
    let records = &machine.runs.trees.sessions;
    fs::create_dir_all(records).expect("pi's records");
    let other = json!({"sessionId": "01a1", "quest": "QEST-20261117-OTHERS"});
    fs::write(records.join("01a1.json"), other.to_string()).expect("pi's record");
    let before = crate::lines::said().len();
    let mut asking = asks(&machine, json!({"on": "tern", "command": ["echo", "ran"]}));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "where it runs, as the node's own socket answers a run"
    );
    assert_eq!(asking.next().await, Some(json!({"Out": "cmFuCg=="})));
    assert_eq!(asking.next().await, Some(json!({"Exited": 3})));
    assert_eq!(asking.next().await, None, "the connection ends with it");
    let asked = asked_of(&tern);
    let [run] = asked.as_slice() else {
        panic!("tern is asked one run: {asked:?}");
    };
    assert_eq!(run.command, ["echo", "ran"], "the command as it was asked");
    assert_eq!(
        run.quest.as_deref(),
        Some(QUEST),
        "for the quest its session's presence says, not pi's record: {run:?}"
    );
    assert_eq!(
        run.by,
        Some(By::Agent(Kind::Fence)),
        "as an agent, in the agent fence"
    );
    assert_eq!(
        run.work,
        Work {
            needs: vec![Need::Machine("tern".to_owned())],
            prefers: Vec::new(),
            tolerates: Vec::new(),
            may_wait: false,
            lasts: None,
            fence: None,
        },
        "needing tern and nothing else of a machine"
    );
    assert_eq!(
        (run.folder.as_ref(), run.asked_by, run.proven, run.made),
        (None, None, false, false),
        "in no folder, for no person, and marked by nothing: {run:?}"
    );
    assert!(
        asked_of(&kestrel).is_empty(),
        "the machine that made skiff is asked nothing"
    );
    let asks_it = format!("4UHC5Q in 5e551011 asks a run on tern for {QUEST}");
    assert!(
        crate::lines::said()[before..].contains(&asks_it),
        "the log says who asked, where and for which quest"
    );
    let kept = fs::read_to_string(&machine.runs.journal).expect("the record of runs");
    let begun: Value = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["on"] == json!("tern"))
        .expect("the record of runs keeps it");
    assert_eq!(
        (&begun["quest"], &begun["by"], &begun["from"]),
        (&json!(QUEST), &json!({"Agent": "fence"}), &json!("skiff")),
        "kept as an agent's run for that quest, asked here: {begun}"
    );
    assert_eq!(
        begun["sessions"],
        json!(["01a1"]),
        "and as asked by the one session in the hold: {begun}"
    );
}

// KP0L6A a8024482: a fenced session causes nothing on its own room by
// this, and nothing on the machine that made it: a run names a room
// beside this one as a sprout may, or is refused before anything is
// placed. Named its own room, it is told what does run a command
// there: its session, itself.
#[tokio::test]
async fn a_run_names_a_worker_machine_beside_this_one_and_no_other_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.running_as("tern", Vec::new());
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    for (machine, lacks) in [
        (
            "skiff",
            "it is this machine, where its session runs a command itself",
        ),
        (
            "kestrel",
            "it made skiff, whose home it is and no room beside it",
        ),
        (
            "osprey",
            "its record doesn't declare it a worker, as one lent or paid for is declared",
        ),
        ("gull", "this node keeps no record of such a machine"),
        ("wren", "no link here reaches it now"),
    ] {
        assert_eq!(
            refused(&skiff, on(machine)).await,
            format!(
                "{machine:?} is no room beside skiff that a run here may name, since {lacks}, \
                 so 5e551011 runs nothing there: it could be tern"
            ),
        );
    }
    // A machine that keeps none as having made it is no agents' machine:
    // one it made would take its run as its maker's.
    let mut unshared = skiff.clone();
    unshared.shares = None;
    fs::remove_file(dir.path().join("state").join("made-by")).expect("its maker's record goes");
    for unmade in [&skiff, &unshared] {
        assert_eq!(
            refused(unmade, on("tern")).await,
            "skiff keeps no machine as having made it, so it is no room and none stands \
             beside it: 5e551011 asks no run",
            "whether its record names none or it shares nothing to keep one in"
        );
    }
    assert!(
        asked_of(&tern).is_empty() && asked_of(&kestrel).is_empty(),
        "no machine is asked a run by any of them"
    );
    assert!(
        !skiff.runs.journal.exists(),
        "nor placed: the record of runs keeps none"
    );
}

// A session on a machine made for the person runs a command on any
// machine of its realm; a worker's names only a worker machine beside
// its own, and what it was refused for naming another was told to
// that session and counted nowhere. Each such refusal is counted as
// it is made, as the difference it is.
#[tokio::test]
async fn a_run_refused_the_machine_it_names_is_counted_each_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    let _tern = skiff.asks.running_as("tern", Vec::new());
    for (machine, lacks) in [
        (
            "osprey",
            "its record doesn't declare it a worker, as one lent or paid for is declared",
        ),
        (
            "skiff",
            "it is this machine, where its session runs a command itself",
        ),
        ("wren", "no link here reaches it now"),
    ] {
        assert_eq!(
            refused(&skiff, on(machine)).await,
            format!(
                "{machine:?} is no room beside skiff that a run here may name, since {lacks}, \
                 so 5e551011 runs nothing there: it could be tern"
            ),
        );
    }
    assert_eq!(
        counted(&state),
        [("socket:run-there".to_owned(), 2)],
        "one a person works at and its own machine, each as it is refused, and \
         not wren, which no link reaches now for a session anywhere"
    );
}

// A hold its node doesn't say it started looser than strict asks no
// run beside its machine, and what it was told was counted nowhere. A
// session on a machine made for the person asks its node's own
// socket, which asks no such word of its hold: so each is counted, as
// its fence's and not as the machine's it named.
#[tokio::test]
async fn a_run_refused_for_its_holds_fence_is_counted_each_time() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_made_to_work(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    let _tern = skiff.asks.running_as("tern", Vec::new());
    let asks_none = "so 5e551011 asks no run on a room beside skiff: only a hold its node says \
                     it started looser than strict asks one";
    fs::remove_file(skiff.held.join("5e551011.fenced")).expect("what said its fence goes");
    assert_eq!(
        refused(&skiff, on("tern")).await,
        format!("this node said no fence it started 5e551011 in, {asks_none}"),
    );
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    assert_eq!(
        refused(&skiff, on("tern")).await,
        format!("this node says 5e551011 runs strictly fenced, {asks_none}"),
    );
    assert_eq!(
        counted(&state),
        [("socket:run-fence".to_owned(), 2)],
        "one whose fence was never said and one said strict"
    );
}

// KP0L6A, 7 December 2026 (3808df17): a room names the room beside it
// for a lane on that room's own word of which machine made it, and
// the room named let a run only where its maker said the asking room
// was given the quest, so a run followed the other two words alone.
// The room named now lets a run on that same word, held against its
// own record of its maker (TBJZX0, 8 December 2026: every room
// refused a seat's run, one at load 372 beside twelve idle), so a run
// names a room as a sprout does: on its node's word that the machine
// that made this one made it too, and told which bar that word
// failed where it says another, or none.
#[tokio::test]
async fn a_run_names_a_machine_on_that_machines_own_word_of_its_maker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    declares_a_worker(&machine);
    let tern = machine.asks.running_as("tern", vec![Ran::Exited(0)]);
    says(&machine, "tern", Attended::ByAPerson);
    says_made_by(&machine, "tern", &json!("heron"));
    assert_eq!(
        refused(&machine, on("tern")).await,
        "\"tern\" is no room beside skiff that a run here may name, since its node says a \
         person works there, and what the machine that made this one said of those beside \
         it names it under no hypha this machine is served or reaches, and its node says \
         \"heron\" made it, where \"kestrel\" made this one, so 5e551011 runs nothing \
         there: no such room is in reach",
    );
    says_made_by(&machine, "tern", &json!(null));
    assert_eq!(
        refused(&machine, on("tern")).await,
        "\"tern\" is no room beside skiff that a run here may name, since its node says a \
         person works there, and what the machine that made this one said of those beside \
         it names it under no hypha this machine is served or reaches, nor does its node \
         say which machine made it, so 5e551011 runs nothing there: no such room is in \
         reach",
    );
    assert!(asked_of(&tern).is_empty(), "tern is asked no run");
    assert!(
        !machine.runs.journal.exists(),
        "nor placed: the record of runs keeps none"
    );
    says_made_by(&machine, "tern", &json!("kestrel"));
    let mut asking = asks(&machine, on("tern"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "its node's word that the machine that made skiff made it names it for a run"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    assert_eq!(asked_of(&tern).len(), 1, "tern is asked the one run");
    // And on the word of the machine that made skiff, as it was
    // before, its node saying nothing of its maker.
    says_made_by(&machine, "tern", &json!(null));
    maker_said(dir.path(), "tern", "given");
    let mut asking = asks(&machine, on("tern"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "the word of the machine that made skiff names it for a run"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    assert_eq!(asked_of(&tern).len(), 2, "tern is asked that run too");
}

// KP0L6A fa3b38f7: the quest is the one the node's own listing of the
// one session in the asker's hold says, as its presence said it,
// never the ask's; refused in one line where that names none.
#[tokio::test]
async fn a_run_is_asked_only_by_the_one_session_in_its_hold_that_says_a_quest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.running_as("tern", Vec::new());
    let owned = |session: &str, address: &str| {
        let mut own = presence(session, address);
        own["owner"] = json!({"pid": P4242});
        own
    };
    let mut questless = owned("01a1", "4UHC5Q");
    questless
        .as_object_mut()
        .expect("a presence")
        .remove("quest");
    machine.store.start_here("01a1", questless, true);
    machine.read_sessions();
    assert_eq!(
        refused(&machine, on("tern")).await,
        "4UHC5Q in 5e551011 says no hypha it works on, and a run asked of a room beside \
         skiff names the hypha its session works on, so it asks no run"
    );
    let mut unfit = owned("01a1", "4UHC5Q");
    unfit["quest"] = json!("../QEST-20261106-KP0L6A");
    machine.store.start_here("01a1", unfit, true);
    machine.read_sessions();
    assert_eq!(
        refused(&machine, on("tern")).await,
        "4UHC5Q in 5e551011 says it works on what is no hypha's id, so it asks no run"
    );
    machine
        .store
        .start_here("01a1", owned("01a1", "4UHC5Q"), true);
    machine
        .store
        .start_here("01a2", owned("01a2", "4UHC5R"), true);
    machine.read_sessions();
    assert_eq!(
        refused(&machine, on("tern")).await,
        "more than one session is listed in 5e551011, so whose run it is can't be told"
    );
    // One that lists no name is no session of this machine's; one
    // that lists a name that is no address goes by its id.
    for session in ["01a1", "01a2"] {
        let mut unnamed = owned(session, "4UHC5Q");
        unnamed["addresses"] = json!([]);
        machine.store.start_here(session, unnamed, true);
    }
    machine.read_sessions();
    assert_eq!(
        refused(&machine, on("tern")).await,
        "no session is listed in 5e551011, so no cell is there to ask a run"
    );
    assert!(asked_of(&tern).is_empty(), "tern is asked nothing");
    assert!(
        !machine.runs.journal.exists(),
        "and nothing was placed: the record of runs keeps none"
    );
}

// Council 000035 (F38): who asks is the kernel's word, as for a
// sprout: a process the node places below none of its holds asks no
// run, whatever the sessions listed here say.
#[tokio::test]
async fn a_process_below_no_hold_of_the_nodes_asks_no_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.running_as("tern", Vec::new());
    // The kernel's word of this process, as its stand-in keeps it: a
    // child of the first process, and of no program a hold keeps.
    let own = dir.path().join("proc").join(std::process::id().to_string());
    fs::write(own.join("status"), "Name:\tpi\nPPid:\t1\n").expect("its status is written");
    assert_eq!(
        refused(&machine, on("tern")).await,
        "this process runs in no hold here"
    );
    assert!(asked_of(&tern).is_empty(), "tern is asked nothing");
}

// Council 000034 (F16, F2, F3, F25): only a room's seat asks a run. A
// machine whose sessions run as its node's own account may write what
// says a hold's fence and its session's quest, and a room it made
// takes its run as its maker's, unjudged; and a strict hold is told
// nothing of the machines here by any judge on this socket. So the
// hold is judged as a sprout beside judges it, before any machine is
// named, and the run is an agent's in the agent fence.
#[tokio::test]
async fn a_run_is_asked_only_from_a_hold_its_machines_node_says_it_started_looser_than_strict() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_made_to_work(dir.path());
    let tern = machine.asks.running_as("tern", vec![Ran::Exited(0)]);
    let said = machine.held.join("5e551011.fenced");
    let none = "so 5e551011 asks no run on a room beside skiff: only a hold its node says it \
                started looser than strict asks one";
    let mut home = machine.clone();
    home.starts_apart = false;
    assert_eq!(
        refused(&home, on("tern")).await,
        format!(
            "this node's sessions run as its own account, which may write what says \
             5e551011's fence, {none}"
        ),
        "a machine whose sessions run as its node's account is no room"
    );
    fs::remove_file(&said).expect("what said its fence goes");
    assert_eq!(
        refused(&machine, on("tern")).await,
        format!("this node said no fence it started 5e551011 in, {none}")
    );
    fs::write(&said, "\"fence\"").expect("a fence anyone may say");
    fs::set_permissions(&said, fs::Permissions::from_mode(0o666)).expect("open to all");
    let unsure = refused(&machine, on("tern")).await;
    assert!(
        unsure.starts_with("what says the fence 5e551011 started in isn't this node's word")
            && unsure.ends_with(none),
        "a word another could write is no word of the node's: {unsure}"
    );
    fs::remove_file(&said).expect("what said its fence goes");
    crate::hold::say_fenced(&machine.held, "5e551011", Kind::Strict).expect("said strict");
    // A machine that is no worker beside is asked, and nothing says so.
    assert_eq!(
        refused(&machine, on("gull")).await,
        format!("this node says 5e551011 runs strictly fenced, {none}"),
        "a strict hold is told nothing of the machines here"
    );
    assert!(asked_of(&tern).is_empty(), "tern is asked none of them");
    fs::remove_file(&said).expect("what said its fence goes");
    crate::hold::say_fenced(&machine.held, "5e551011", Kind::None).expect("said unfenced");
    let mut asking = asks(&machine, on("tern"));
    while asking.next().await.is_some() {}
    assert_eq!(
        asked_of(&tern).last().expect("tern is asked it").by,
        Some(By::Agent(Kind::Fence)),
        "a hold started in no fence asks as an agent, fenced"
    );
}

// A run that ends by itself ends its asker's connection, and leaves
// nothing that holds the next: five asked one after another are each
// taken.
#[tokio::test]
async fn a_run_that_ends_by_itself_ends_its_askers_connection() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_made_to_work(dir.path());
    let tern = machine.asks.running_as("tern", vec![Ran::Exited(0)]);
    for nth in 1..=5 {
        let mut asking = asks(&machine, on("tern"));
        assert_eq!(
            asking.next().await,
            Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
            "run {nth} is taken, each before it having ended"
        );
        assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
        assert_eq!(asking.next().await, None, "and its connection ends");
    }
    assert_eq!(asked_of(&tern).len(), 5, "tern is asked each");
}

#[tokio::test]
async fn a_run_takes_a_command_of_eight_kibibytes_at_most_and_not_of_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_made_to_work(dir.path());
    let tern = machine.asks.running_as("tern", vec![Ran::Exited(0)]);
    let long = |bytes: usize| json!({"on": "tern", "command": ["echo", "x".repeat(bytes - 5)]});
    let too_long = "a run's command may be 8192 bytes at most, its words joined by spaces, so nothing \
         was asked";
    assert_eq!(refused(&machine, long(8193)).await, too_long);
    // Council 000034 (F1): words of nothing count as the space between
    // them, so no number of them passes.
    let empty = json!({"on": "tern", "command": vec![""; 8194]});
    assert_eq!(refused(&machine, empty).await, too_long);
    assert_eq!(
        refused(&machine, json!({"on": "tern", "command": []})).await,
        "nothing to run: name a command"
    );
    assert!(asked_of(&tern).is_empty(), "tern is asked neither");
    let mut asking = asks(&machine, long(8192));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "one of 8,192 bytes is asked"
    );
}

// A run ends when its asker stops waiting, on the worker socket as on
// the node's own: a session that gives up must leave nothing running on the
// worker beside.
#[tokio::test]
async fn an_asker_that_hangs_up_or_says_more_stops_its_run() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_made_to_work(dir.path());
    let tern = machine.asks.running_as("tern", Vec::new());
    let running = json!({"Ok": {"Running": {"machine": "tern"}}});
    let mut hangs_up = asks(&machine, on("tern"));
    assert_eq!(hangs_up.next().await, Some(running.clone()));
    let mut says_more = asks(&machine, on("tern"));
    assert_eq!(says_more.next().await, Some(running));
    let said: Vec<_> = {
        let runs = tern.lock().expect("what tern was asked");
        runs.iter().map(|(_, said)| said.clone()).collect()
    };
    let [first, second] = said.as_slice() else {
        panic!("tern is asked two runs");
    };
    drop(hangs_up);
    tokio::time::timeout(PATIENCE, first.closed())
        .await
        .expect("the run of the asker that hung up is let go");
    (says_more.saying.write_all(b"more\n").await).expect("it says more");
    tokio::time::timeout(PATIENCE, second.closed())
        .await
        .expect("the run of the asker that said more is let go");
    assert_eq!(says_more.next().await, None, "and its connection ends");
}

// The worker socket takes it as it takes a sprout: the first and only
// ask of a connection of its own, with a worker and a command and nothing
// else, so nothing a session adds names a quest or a folder.
#[tokio::test]
async fn the_worker_socket_takes_a_run_as_a_connections_first_ask_with_nothing_added() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(P4242));
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    let asked = worker.clone();
    let mut present = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&asked);
        let said = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}), "the session is present");
        present
    })
    .await
    .expect("the presence");
    let _ = listed_as(socket.clone(), "01b2", |one| one.held.is_some()).await;
    tokio::task::spawn_blocking(move || {
        let said = Client::connect(&worker).ask(&json!({"Run": on("skiff")}));
        let why = said["Err"].as_str().expect("a refusal");
        assert!(
            why.starts_with("this node's sessions run as its own account")
                && why.contains("so 5e551011 asks no run on a room beside skiff"),
            "a node whose sessions run as its account takes none, by the run's own judge: {said}"
        );
        let mut naming = on("skiff");
        naming["quest"] = json!(QUEST);
        let said = Client::connect(&worker).ask(&json!({"Run": naming}));
        let why = said["Err"].as_str().expect("a refusal");
        assert!(
            why.starts_with("not an ask of the worker socket") && why.contains("quest"),
            "a run that names a quest is no ask at all: {said}"
        );
        let own = "a sprout, its end or carry, a lend, a run or naming opens a connection";
        assert_eq!(
            present.ask(&json!({"Run": on("skiff")})),
            json!({"Err": own}),
            "and on a connection holding a presence it is refused"
        );
    })
    .await
    .expect("the asks");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// KP0L6A bfcbc262, on Joel's words of 7 December 2026 that no refusal
// stands that gives him nothing: a hold was held to four runs going
// over ALL the rooms beside (KP0L6A a8024482), though each room asked
// counts its own four for a room and eight for all, so a seat with
// four checks placed on four rooms was refused a fifth on a room with
// none of its going. The hold counts none: what bounds a run is the
// room asked.
#[tokio::test]
async fn a_hold_asks_a_fifth_run_beside_while_four_of_its_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_made_to_work(dir.path());
    let tern = machine.asks.running_as("tern", Vec::new());
    let mut going = Vec::new();
    for nth in 1..=5 {
        let mut asking = asks(&machine, on("tern"));
        assert_eq!(
            asking.next().await,
            Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
            "run {nth} is asked of tern, which counts its own"
        );
        going.push(asking);
    }
    assert_eq!(asked_of(&tern).len(), 5, "tern is asked each of the five");
    assert_eq!(
        refused(&machine, json!({"on": "tern", "command": []})).await,
        "nothing to run: name a command",
        "a run of nothing is refused for that still"
    );
}

// A session a worker machine holds reaches a node only at its worker
// socket, so a run it lays, and its ask of one laid before, go by it:
// asked as its run is, of the machine it names, the command inside
// the laying and none beside it.
#[tokio::test]
async fn a_session_lays_a_run_on_a_machine_beside_its_own_and_asks_of_it_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_made_to_work(dir.path());
    let tern = machine.asks.running_as("tern", vec![Ran::Exited(0)]);
    let laid = json!({"command": ["nix", "build"], "life": 900, "word": "gate-1"});
    let mut asking = asks(&machine, json!({"on": "tern", "laid": laid}));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "where it is laid, as a run is answered"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    let name = "tern:abcdefghijklmnop";
    let mut asking = asks(
        &machine,
        json!({"on": "tern", "ran": {"name": name, "within": 60, "output": true}}),
    );
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "tern"}}})),
        "the machine its name says is asked of it"
    );
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));

    let asked = asked_of(&tern);
    let [lay, of] = asked.as_slice() else {
        panic!("tern is asked the laying and then of the run: {asked:?}");
    };
    assert!(lay.command.is_empty(), "its command is inside its laying");
    let said = lay.laid.as_deref().expect("it says it is laid");
    assert_eq!(said.command, ["nix", "build"]);
    assert_eq!(
        (said.life, said.word.as_deref()),
        (Some(900), Some("gate-1"))
    );
    assert_eq!(
        (lay.quest.as_deref(), lay.by),
        (Some(QUEST), Some(By::Agent(Kind::Fence)))
    );
    let said = of.ran.as_deref().expect("it asks of a run laid before");
    assert_eq!(
        (said.name.as_str(), said.within, said.output, said.end),
        (name, Some(60), true, false)
    );
    assert!(of.command.is_empty() && of.laid.is_none(), "{of:?}");
    assert_eq!(
        of.quest.as_deref(),
        Some(QUEST),
        "for the hypha its session works on"
    );
}

#[tokio::test]
async fn a_laying_or_an_ask_of_one_that_names_more_is_refused_before_anything_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    let tern = machine.asks.running_as("tern", Vec::new());
    let laid = json!({"command": ["true"]});
    let both = json!({"on": "tern", "command": ["true"], "laid": laid});
    let both = refused(&machine, both).await;
    assert!(
        both.contains("names a command of its own, an act, or both"),
        "{both}"
    );
    let acted = json!({"on": "tern", "act": "tidy", "ran": {"name": "tern:abcdefghijklmnop"}});
    let acted = refused(&machine, acted).await;
    assert!(
        acted.contains("names a command of its own, an act, or both"),
        "{acted}"
    );
    let elsewhere = json!({"on": "tern", "ran": {"name": "osprey:abcdefghijklmnop"}});
    assert_eq!(
        refused(&machine, elsewhere).await,
        "\"osprey:abcdefghijklmnop\" names no run laid on \"tern\": a laid run's name opens \
         with its machine, and it is asked of that machine"
    );
    let unlaid = json!({"on": "tern", "laid": {"command": []}});
    assert_eq!(
        refused(&machine, unlaid).await,
        "nothing to run: name a command"
    );
    let unknown = json!({"on": "tern", "laid": {"command": ["true"], "tied": true}});
    assert!(asked_of(&tern).is_empty(), "tern is asked nothing");
    drop(unknown);
}
