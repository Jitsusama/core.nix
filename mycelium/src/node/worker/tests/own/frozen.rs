//! A parked hold's program frozen where it stands through the worker
//! socket, by the session that runs in it: which machine, hold and
//! holder a node has one frozen for, what it refuses and how each
//! refusal ends, and the frozen it ends again for the machine's
//! memory or a harness laid since.

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use super::super::super::own::frozen::{Memory, shed};
use super::super::super::{Holdings, Shared};
use super::super::asker::{asked, present};
use super::super::leases::refuses;
use super::super::reads::{client_with, worker_machine};
use crate::hold::holder::frozen::Standing;
use crate::hold::holder::frozen::stand_in::ends_by;
use crate::node::tests::{declares_runs, runs_of};
use crate::store::memory::Memory as Store;

/// The hold this process runs in, and the one beside it.
pub(in super::super) const OWN: &str = "5e551011";
const BESIDE: &str = "b0b0d1ce";

/// What a holder that freezes says in its record, and what it writes
/// there once its program is frozen.
const FREEZES: &str = r#"{"honours": ["claimed", "freeze"]}"#;
const FROZEN: &str = r#"{"pid": 0, "parked": true, "frozen_pid": 4242}"#;

/// Has the record of the hold `id` in `held` say each key of `more`
/// too, a JSON object.
pub(in super::super) fn records(held: &Path, id: &str, more: &str) {
    let file = held.join(format!("{id}.json"));
    let mut keeps: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    let more: Value = serde_json::from_str(more).expect("what it says too");
    for (key, said) in more.as_object().expect("an object") {
        keeps[key] = said.clone();
    }
    fs::write(file, keeps.to_string()).expect("its record is written");
}

/// Has the kernel of the machine under `dir` say `used` hundredths of
/// its memory are in use, and `pressure` of tasks waiting on it.
fn uses(dir: &Path, used: u64, pressure: &str) {
    let procs = dir.join("proc");
    let free = 1_000_000 - used * 10_000;
    let meminfo = format!("MemTotal:       1000000 kB\nMemAvailable:   {free} kB\n");
    fs::write(procs.join("meminfo"), meminfo).expect("what the kernel says of memory");
    fs::create_dir_all(procs.join("pressure")).expect("the kernel's folder of pressure");
    fs::write(procs.join("pressure/memory"), pressure).expect("what it says of waiting");
}

/// What a kernel says where no task waits on memory, and where some do.
const AT_EASE: &str = "some avg10=0.00 avg60=0.00 avg300=0.00 total=0\n\
                       full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n";
const STALLING: &str = "some avg10=3.10 avg60=0.40 avg300=0.10 total=9\n\
                        full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n";

/// A machine under `dir`, this process running in its hold [`OWN`],
/// whose built configuration says its holders freeze where `freezes`,
/// with two fifths of its memory in use and no task waiting on it,
/// and the holder of that hold saying it freezes.
pub(in super::super) fn machine(dir: &Path, freezes: bool) -> Shared<Store> {
    let mut machine = worker_machine(dir, None);
    let socket = dir.join("node.sock");
    declares_runs(&socket, true);
    let declared = socket.with_file_name("declared.json");
    if freezes {
        let mut said: Value =
            serde_json::from_slice(&fs::read(&declared).expect("declared")).expect("JSON");
        said["freezes"] = json!(true);
        fs::write(&declared, said.to_string()).expect("that it freezes is declared");
    }
    machine.declared = declared;
    machine.runs = Arc::new(runs_of(&socket));
    // Its sessions start under a harness of its own, none laid yet.
    fs::create_dir_all(dir.join("profiles")).expect("the folder of profiles");
    fs::create_dir_all(dir.join("store")).expect("the store");
    machine.builds.harness.profiles = dir.join("profiles");
    machine.builds.store = dir.join("store");
    uses(dir, 40, AT_EASE);
    records(&machine.held, OWN, FREEZES);
    machine
}

/// What a stand-in holder heard: the bytes each dial of its socket
/// sent it first.
type Heard = Arc<Mutex<Vec<Vec<u8>>>>;

/// A stand-in for the holder of [`OWN`] in `held`, at its socket:
/// each dial is read a frame's three bytes and answered `answer` as a
/// holder's last line, the record saying its program frozen first
/// where the answer is that it is. Gives what each dial sent.
pub(in super::super) fn holder(held: &Path, answer: &'static str) -> Heard {
    let socket = held.join(format!("{OWN}.sock"));
    fs::remove_file(&socket).expect("what stood for its socket goes");
    let listening = tokio::net::UnixListener::bind(&socket).expect("its socket is bound");
    let heard = Heard::default();
    let (said, held) = (heard.clone(), held.to_owned());
    tokio::spawn(async move {
        while let Ok((mut dialled, _)) = listening.accept().await {
            let mut frame = [0_u8; 3];
            let read = dialled.read_exact(&mut frame).await;
            let sent = read.map(|_| frame.to_vec()).unwrap_or_default();
            said.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(sent);
            if answer == "Frozen" {
                records(&held, OWN, FROZEN);
            }
            // What a joining terminal is shown comes before the answer.
            let _ = dialled
                .write_all(format!("\u{1b}[2J\n{answer}\n").as_bytes())
                .await;
        }
    });
    heard
}

/// What `machine`'s node answers this process, which runs in [`OWN`],
/// as it asks its hold marked parked and then its program frozen,
/// each on a connection of its own.
async fn parks_and_freezes(machine: &Shared<Store>) -> Value {
    let holdings = Holdings::default();
    let (_, parked) = asked(client_with(machine, &holdings), json!({"ParkOwn": {}})).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "its hold is marked parked");
    freezes(machine).await
}

/// What `machine`'s node answers this process as it asks its hold's
/// program frozen, on a connection of its own.
async fn freezes(machine: &Shared<Store>) -> Value {
    asked(
        client_with(machine, &Holdings::default()),
        json!({"FreezeOwn": {}}),
    )
    .await
    .1
}

/// What a stand-in holder heard, taken.
fn heard_by(holder: &Heard) -> Vec<Vec<u8>> {
    std::mem::take(&mut *holder.lock().unwrap_or_else(PoisonError::into_inner))
}

// IYQJPY's measure of 18 December: a parked session's wake on a cloud
// machine took three seconds, 2.9 to 3.5 over four wakes, most of it
// pi starting cold, and no cut to its start brought it under one. A
// program that stays in memory, stopped, wakes with no start at all.
// The session asks its node, which alone may speak to the holder,
// once it has said it parks; the answer comes once the program is
// frozen, so it is what the program reads as it thaws.
#[tokio::test]
async fn a_parked_sessions_program_is_frozen_by_its_holder_as_its_node_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    let holder = holder(&machine.held, "Frozen");
    let frozen = parks_and_freezes(&machine).await;
    assert_eq!(
        frozen,
        json!({"Ok": "Frozen"}),
        "answered once it is frozen"
    );
    assert_eq!(
        heard_by(&holder),
        [vec![4, 0, 0]],
        "its holder was asked once, by the frame that asks a freeze and nothing more"
    );
    let said = crate::lines::said().join("\n");
    assert!(
        said.contains("5e551011, held here, is parked with its program frozen where it stands"),
        "the node's log says which hold: {said}"
    );
}

// The mark is what makes any end of a frozen program a park: without
// it a program killed while it stood stopped would read as one that
// died. So a hold that isn't marked is frozen by no ask, and its
// holder is never asked.
#[tokio::test]
async fn a_hold_that_isnt_marked_parked_is_not_frozen() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    let holder = holder(&machine.held, "Frozen");
    let refused = freezes(&machine).await;
    assert!(
        refuses(
            &refused,
            "skiff freezes only the program of a hold marked parked"
        ),
        "the machine first, and why: {refused}"
    );
    assert!(
        refuses(&refused, "5e551011 isn't: park first"),
        "ending on what to do: {refused}"
    );
    assert!(heard_by(&holder).is_empty(), "its holder is asked nothing");
}

// KP0L6A's term (8e4277c7): a frozen program keeps its memory, which
// a machine a person works at never spends on a session at rest. Only
// a machine whose built configuration says its holders freeze has
// one frozen; every other refuses, in words that end on the park the
// session then makes as it always did.
#[tokio::test]
async fn a_machine_that_doesnt_declare_that_its_holders_freeze_freezes_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), false);
    let holder = holder(&machine.held, "Frozen");
    let refused = parks_and_freezes(&machine).await;
    assert!(
        refuses(&refused, "skiff freezes no parked program"),
        "the machine first: {refused}"
    );
    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.ends_with("so park instead"),
        "ending on what to do: {why}"
    );
    assert!(why.len() < 240, "short enough to be read whole: {why}");
    assert!(heard_by(&holder).is_empty(), "its holder is asked nothing");
}

// A holder from before the ask reads no such frame, and one in a
// scope that isn't its own to divide can't stop its program: neither
// says in its record that it freezes, so neither is asked, and the
// session is told to park.
#[tokio::test]
async fn a_holder_that_doesnt_say_it_freezes_is_never_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    records(&machine.held, OWN, r#"{"honours": ["claimed"]}"#);
    let holder = holder(&machine.held, "Frozen");
    let refused = parks_and_freezes(&machine).await;
    assert!(
        refuses(&refused, "skiff's holder of 5e551011 freezes no program"),
        "the machine first, and which holder: {refused}"
    );
    let why = refused["Err"].as_str().unwrap_or_default();
    assert!(
        why.ends_with("so park instead"),
        "ending on what to do: {why}"
    );
    assert!(heard_by(&holder).is_empty(), "its holder is asked nothing");
}

// What a holder answers that didn't freeze its program is passed on
// in its own words, which end on what to do; and one that hangs up
// with no answer, or answers what is no answer, is read as a no.
#[tokio::test]
async fn a_holder_that_doesnt_freeze_its_program_has_the_session_park() {
    for (answer, why) in [
        (
            "its program couldn't be frozen (no such group), so park instead",
            "skiff didn't freeze 5e551011: its program couldn't be frozen (no such group), \
             so park instead",
        ),
        (
            "frozen, or thereabouts",
            "skiff didn't freeze 5e551011: its holder answered no freeze, so park instead",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = machine(dir.path(), true);
        let holder = holder(&machine.held, answer);
        let refused = parks_and_freezes(&machine).await;
        assert_eq!(refused, json!({"Err": why}), "after {answer:?}");
        assert_eq!(heard_by(&holder).len(), 1, "its holder was asked once");
    }
}

// IXYS5M's finding of 18 December: a session that gives up on the
// answer hangs up and quits to park, and a node slow to have it
// frozen would stop it in the middle of that quit, to finish
// quitting at its wake in a hold whose mark is spent. The node knows
// by the answer it can't write, and ends the program it froze: the
// hold is parked, as the quit would have left it.
#[tokio::test]
async fn a_program_frozen_after_its_asker_hung_up_is_ended_and_its_hold_left_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    let _holder = holder(&machine.held, "Frozen");
    let holdings = Holdings::default();
    let (_, parked) = asked(client_with(&machine, &holdings), json!({"ParkOwn": {}})).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "its hold is marked parked");
    let ended = Arc::new(Mutex::new(Vec::new()));
    let ends = {
        let ended = ended.clone();
        move |pid| {
            ended
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(pid);
            true
        }
    };
    ends_by(&machine.held.join(format!("{OWN}.json")), Arc::new(ends));

    let mut client = client_with(&machine, &holdings);
    client
        .writing
        .write_all(b"{\"FreezeOwn\":{}}\n")
        .expect("it asks");
    drop(client);
    let by = Instant::now() + Duration::from_secs(10);
    while ended
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_empty()
    {
        assert!(
            Instant::now() < by,
            "the program frozen for nobody was never ended"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        *ended.lock().unwrap_or_else(PoisonError::into_inner),
        [4242],
        "the program its holder froze, once"
    );
    let said = crate::lines::said().join("\n");
    assert!(
        said.contains("hold 5e551011's frozen program was ended as its asker had hung up"),
        "and the log says why: {said}"
    );
}

// The session closes the connection that holds its presence before
// it asks, so that presence stands as after any park and nothing of
// the node waits on a stopped program. One that asks on it is told
// to ask on a connection of its own.
#[tokio::test]
async fn a_freeze_asked_on_the_connection_that_holds_a_presence_is_refused() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    let holder = holder(&machine.held, "Frozen");
    let holdings = Holdings::default();
    let session = present(&machine, &holdings, "01c3").await;
    let (session, parked) = asked(session, json!({"ParkOwn": {}})).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "its hold is marked parked");
    let (_, refused) = asked(session, json!({"FreezeOwn": {}})).await;
    assert!(
        refuses(
            &refused,
            "asked on a connection of its own, every other closed first"
        ),
        "{refused}"
    );
    assert!(heard_by(&holder).is_empty(), "its holder is asked nothing");
}

// GEC99M's floor (fb6be309): a frozen program spends only memory
// nothing else wants. Past three fifths of the machine's memory in
// use, or where its kernel says tasks wait on memory, none is frozen.
#[tokio::test]
async fn a_machine_short_of_memory_freezes_none() {
    for (used, pressure) in [(61, AT_EASE), (40, STALLING)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = machine(dir.path(), true);
        uses(dir.path(), used, pressure);
        let holder = holder(&machine.held, "Frozen");
        let refused = parks_and_freezes(&machine).await;
        let why = "skiff is short of memory, so 5e551011's program isn't kept frozen: park instead";
        assert_eq!(refused, json!({"Err": why}), "at {used} hundredths in use");
        assert!(heard_by(&holder).is_empty(), "its holder is asked nothing");
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    uses(dir.path(), 60, AT_EASE);
    let _holder = holder(&machine.held, "Frozen");
    let frozen = parks_and_freezes(&machine).await;
    assert_eq!(
        frozen,
        json!({"Ok": "Frozen"}),
        "at three fifths it still freezes"
    );
}

/// A hold frozen `minutes` ago that keeps `mebibytes` of memory.
fn standing(id: &str, minutes: u64, mebibytes: u64) -> Standing {
    Standing {
        id: id.to_owned(),
        since: SystemTime::now().checked_sub(Duration::from_secs(minutes * 60)),
        keeps: Some(mebibytes << 20),
    }
}

// The floor's other half: frozen programs are the first thing a
// machine short of memory gives up, the one frozen longest first and
// no more than bring it back under its floor, so a start or an
// arrival never waits on memory a stopped program keeps.
#[test]
fn the_longest_frozen_end_first_and_no_more_than_the_machine_needs_back() {
    let frozen = [
        standing("0a0a0a0a", 90, 300),
        standing("0b0b0b0b", 60, 200),
        standing("0c0c0c0c", 5, 400),
    ];
    let over = |mebibytes: u64, stalls: bool| Memory {
        over: mebibytes << 20,
        stalls,
    };
    for (memory, ends, what) in [
        (over(0, false), 0, "under its floor and at ease, none ends"),
        (
            over(1, false),
            1,
            "a byte past its floor ends the one frozen longest",
        ),
        (over(300, false), 1, "which gives back all it is over by"),
        (
            over(301, false),
            2,
            "and the next goes where that isn't enough",
        ),
        (
            over(2000, false),
            3,
            "every one, where all of them aren't enough",
        ),
        (over(0, true), 1, "tasks waiting on memory end one a look"),
        (
            over(400, true),
            2,
            "and no more than the floor asks where it asks more",
        ),
    ] {
        assert_eq!(shed(&frozen, memory), ends, "{what}");
    }
    assert_eq!(
        shed(&[], over(500, true)),
        0,
        "nothing frozen, nothing to end"
    );
    let unsaid = Standing {
        keeps: None,
        ..standing("0d0d0d0d", 120, 0)
    };
    assert_eq!(
        shed(&[unsaid, standing("0e0e0e0e", 10, 500)], over(100, false)),
        2,
        "one whose bytes the kernel doesn't say gives back none that is counted on"
    );
}

#[test]
fn a_machines_memory_is_read_from_what_its_kernel_says() {
    let meminfo = |free: u64| format!("MemTotal: 1000000 kB\nMemAvailable: {free} kB\n");
    let read = |free: u64, pressure: &str| Memory::said(&meminfo(free), pressure);
    let (under, over) = (read(400_000, AT_EASE), read(350_000, AT_EASE));
    assert_eq!(
        under,
        Some(Memory {
            over: 0,
            stalls: false
        }),
        "at its floor"
    );
    assert_eq!(
        over,
        Some(Memory {
            over: 50_000 << 10,
            stalls: false
        }),
        "what it uses past three fifths, in bytes"
    );
    let full = "some avg10=0.50 avg60=0.20 avg300=0.00 total=1\n\
                full avg10=0.00 avg60=0.01 avg300=0.00 total=1\n";
    for (pressure, stalls, what) in [
        (
            STALLING,
            true,
            "some task waiting over a hundredth of ten seconds",
        ),
        (
            full,
            true,
            "every task at once waiting at all in the last minute",
        ),
        (
            "some avg10=1.00 avg60=9.00 avg300=9.00 total=1\n",
            false,
            "a hundredth, and no more",
        ),
        ("", false, "a kernel that says nothing of waiting"),
    ] {
        let said = read(900_000, pressure).map(|memory| memory.stalls);
        assert_eq!(said, Some(stalls), "{what}");
    }
    assert_eq!(
        Memory::said("MemTotal: 1000 kB\n", AT_EASE),
        None,
        "no word of what is free"
    );
}

/// Has each of `machine`'s two holds stand parked with its program
/// frozen, and gives the ids of those ended out of their holders
/// since, in the order they were.
fn both_frozen(machine: &Shared<Store>) -> Arc<Mutex<Vec<&'static str>>> {
    let ended = Arc::new(Mutex::new(Vec::new()));
    for id in [OWN, BESIDE] {
        records(&machine.held, id, FREEZES);
        records(&machine.held, id, FROZEN);
        let ended = ended.clone();
        let ends = move |_| {
            ended
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(id);
            true
        };
        ends_by(&machine.held.join(format!("{id}.json")), Arc::new(ends));
    }
    ended
}

/// The ids `ended` holds, taken.
fn taken(ended: &Mutex<Vec<&'static str>>) -> Vec<&'static str> {
    std::mem::take(&mut *ended.lock().unwrap_or_else(PoisonError::into_inner))
}

// The node judges the floor at the looks it already makes of its
// holds, as one changes and each minute, and by no clock of its own:
// a machine at ease keeps what is frozen, one whose tasks wait on
// memory ends one a look, and one past its floor ends as many as it
// needs back, each said in its log.
#[tokio::test]
async fn a_look_ends_the_frozen_a_machine_short_of_memory_needs_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    let ended = both_frozen(&machine);
    let holdings = Holdings::default();
    holdings.let_go_ended(&machine);
    assert!(
        taken(&ended).is_empty(),
        "at ease and under its floor, none ends"
    );

    uses(dir.path(), 40, STALLING);
    holdings.let_go_ended(&machine);
    assert_eq!(taken(&ended), [OWN], "tasks wait on memory: one ends");
    let said = crate::lines::said().join("\n");
    assert!(
        said.contains("hold 5e551011's frozen program was ended to give its memory back"),
        "and the log says which, and why: {said}"
    );

    // Its bytes aren't the kernel's to say here, so none is counted
    // on, and every one ends.
    uses(dir.path(), 75, AT_EASE);
    holdings.let_go_ended(&machine);
    assert_eq!(
        taken(&ended),
        [OWN, BESIDE],
        "past its floor: each, in turn"
    );
}

// The freeze's own VM test, 18 December 2026: a holder killed
// outright left its frozen program stopped where no listing of what
// is held names it, so no end asked of its hold reached it. The
// node's look is what finds it, and ends it.
#[tokio::test]
async fn a_look_ends_the_frozen_program_of_a_hold_whose_holder_has_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    let ended = both_frozen(&machine);
    let holdings = Holdings::default();
    holdings.let_go_ended(&machine);
    assert!(
        taken(&ended).is_empty(),
        "each holder serves its hold: none ends"
    );

    fs::remove_file(machine.held.join(format!("{BESIDE}.sock"))).expect("its socket goes");
    holdings.let_go_ended(&machine);
    assert_eq!(taken(&ended), [BESIDE], "the one whose holder went ends");
    let said = crate::lines::said().join("\n");
    assert!(
        said.contains("hold b0b0d1ce's frozen program was ended as its holder had gone"),
        "and the log says which, and why: {said}"
    );
}

// Term 3 of the ask: a program stopped under one harness would wake
// as the old one after another was laid, where every start since
// runs the new. So a harness laid anew ends each frozen program, its
// hold left parked to start under what is laid now.
#[tokio::test]
async fn a_harness_laid_anew_ends_every_frozen_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path(), true);
    let lays = |named: &str| {
        let link = dir.path().join("profiles").join(crate::take::harness::NAME);
        let _ = fs::remove_file(&link);
        std::os::unix::fs::symlink(dir.path().join("store").join(named), link)
            .expect("the harness is laid");
    };
    lays("one");
    // A freeze keeps which harness is laid as its program stops.
    let _holder = holder(&machine.held, "Frozen");
    let frozen = parks_and_freezes(&machine).await;
    assert_eq!(frozen, json!({"Ok": "Frozen"}), "its program is frozen");
    let holdings = Holdings::default();
    let ended = both_frozen(&machine);
    holdings.let_go_ended(&machine);
    assert!(
        taken(&ended).is_empty(),
        "under the harness they froze on, none ends"
    );

    lays("two");
    holdings.let_go_ended(&machine);
    assert_eq!(taken(&ended), [OWN, BESIDE], "laid anew: each ends");
    let said = crate::lines::said().join("\n");
    assert!(
        said.contains("hold b0b0d1ce's frozen program was ended as a harness was laid since"),
        "and the log says why: {said}"
    );
    holdings.let_go_ended(&machine);
    assert!(taken(&ended).is_empty(), "once, and not at each look after");
}
