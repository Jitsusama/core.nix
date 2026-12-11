//! `mycelium pack` run as the command itself: only the command reads
//! the state folder and the clock, asks a node, keeps its file and
//! chooses how it ends, so only this shows what whatever runs it
//! sees: a machine cordoned by what a node standing in answers and
//! the kits file beside the readings, and what happens where no
//! reading is kept, where its file or its folder can't be kept and
//! where the node it must ask doesn't answer, on one pass and
//! following.

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use mycelium::facts::{self, Machine, Readiness};
use mycelium::room::{Cores, InHand, Pressure, Room, Takes};
use serde_json::{Value, json};

const GIB: u64 = 1 << 30;

/// How long a follower is given to say its first line.
const PATIENCE: Duration = Duration::from_secs(60);

/// A folder of this account's alone to write, whatever umask the test
/// runs under, as the command asks of the folder its file is kept in.
fn state() -> tempfile::TempDir {
    let state = tempfile::tempdir().expect("a folder");
    let own = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(state.path(), own).expect("it is this account's alone");
    state
}

/// `program` made `mycelium pack --cordon FILE` over `state`, told of
/// no node: not the socket a room's node tells what it holds, nor the
/// agents' runtime folder a session at home is told, which is read
/// ahead of the one set here.
fn packing(mut program: Command, state: &Path, file: &Path) -> Command {
    program
        .args(["--realm", "work", "pack", "--cordon"])
        .arg(file)
        .arg("--state")
        .arg(state)
        .env("XDG_RUNTIME_DIR", state)
        .env("XDG_STATE_HOME", state)
        .env_remove("AGENTS_RUNTIME_DIR")
        .env_remove("MYCELIUM_WORKER_SOCKET")
        .env_remove("MYCELIUM_REALM")
        .stdin(Stdio::null());
    program
}

/// `mycelium pack --cordon FILE` over `state`, with no node to ask.
fn pack(state: &Path, file: &Path) -> Command {
    packing(Command::new(env!("CARGO_BIN_EXE_mycelium")), state, file)
}

/// One pass of it, with no node to ask.
fn asked(state: &Path, file: &Path) -> Output {
    pack(state, file).output().expect("mycelium runs")
}

/// The one line `output` printed, as JSON, without when it was decided.
fn line(output: &Output) -> Value {
    let printed = String::from_utf8_lossy(&output.stdout);
    let mut lines = printed.lines();
    let (Some(line), None) = (lines.next(), lines.next()) else {
        panic!("one line is printed: {printed:?}, {output:?}");
    };
    let mut line: Value = serde_json::from_str(line).expect("a JSON line");
    let at = line.as_object_mut().expect("an object").remove("at");
    assert!(at.is_some_and(|at| at.is_string()), "it says when");
    line
}

/// The loop's file as it would stand naming skiff, written now.
fn cordoning_skiff() -> String {
    let at = jiff::Timestamp::now();
    format!("{{\"v\":1,\"at\":\"{at}\",\"cordoned\":[\"skiff\"]}}\n")
}

/// What `file` holds, as JSON, without when it was written.
fn kept(file: &Path) -> Value {
    let kept = std::fs::read_to_string(file).expect("the file");
    let mut kept: Value = serde_json::from_str(&kept).expect("a JSON file");
    assert!(kept["at"].take().is_string(), "it says when it was written");
    kept
}

/// Where a machine stood in for is measured: nowhere on the machine the
/// test runs on, so its record says nothing of that one.
fn nowhere() -> facts::Sources {
    facts::Sources {
        home: "/".into(),
        queue: None,
        told_queue: None,
        found_queue: None,
        disk_guard: None,
        declared: None,
        reached: "/nowhere".into(),
        updated: "/nowhere".into(),
        taken: "/nowhere".into(),
        procs: "/nowhere/proc".into(),
        cgroups: "/nowhere/cgroup".into(),
        busy: false,
    }
}

/// A machine that costs money and takes work, of 96 cores and 384 GiB
/// on the kit at `/kit/new`, saying as of `now` that its runs in hand
/// `said` this many cores, that `used` GiB of its memory are and that
/// it `holds` this many sessions.
fn machine(name: &str, said: u32, used: u64, holds: u32, now: jiff::Timestamp) -> Machine {
    let mut machine = facts::measure(name, &nowhere());
    machine.state = Readiness::Ready;
    machine.measured_at = now.to_string();
    machine.cpu.cores = Some(96);
    machine.cpu.busy = Some(0.125);
    machine.memory = Some(384 * GIB);
    machine.holds = Some(holds);
    let declared = json!({"reach": [], "outlives": [], "costs_money": true, "taints": []});
    machine.declared = Some(serde_json::from_value(declared).expect("what it declares"));
    machine.kit = Some(facts::Kit {
        path: "/kit/new".to_owned(),
        tools: Vec::new(),
        refused: None,
        made: None,
    });
    machine.room = Some(Room {
        said_at: now.to_string(),
        memory_available: (384 - used) * GIB,
        pressure: Pressure {
            cpu: 0.0,
            memory: 0.0,
            io: 0.0,
        },
        takes: Takes {
            builds: 1,
            vm_tests: 1,
        },
        over: Some(Vec::new()),
        saturated: None,
        cpu_minute: None,
        memory_full_minute: None,
        io_full_minute: None,
        in_hand: Some(InHand {
            running: u32::from(said > 0),
            waiting: 0,
            cores: Cores { said, unsaid: 0 },
            waiting_cores: None,
            turned_away: None,
            memory: None,
            waiting_memory: None,
        }),
        lent: None,
        store_main_age: None,
        lacks: None,
        lacks_unsaid: None,
    });
    machine
}

/// Three machines whose work fits on two, skiff the emptiest, with
/// what a follower keeps in `state` once it has read them each of the
/// last ten minutes: a latest reading that holds one fewer of skiff.
fn held_of_skiff(state: &Path) -> Vec<Machine> {
    let now = jiff::Timestamp::now();
    let machines = vec![
        machine("osprey", 12, 100, 3, now),
        machine("skiff", 0, 40, 1, now),
        machine("tern", 30, 120, 5, now),
    ];
    let balance = state.join("balance");
    std::fs::create_dir(&balance).expect("the readings' folder");
    let mut watch = mycelium::balance::Watch::default();
    let day = jiff::civil::date(2026, 11, 15);
    for back in (0..10_i64).rev() {
        let mut reading = mycelium::balance::read(&machines, &[], now);
        reading.at = (now - jiff::SignedDuration::from_mins(back)).to_string();
        let unkept = mycelium::balance::follow(&mut watch, &balance, &mut reading, day);
        assert!(unkept.expect("followed").is_none(), "the latest is kept");
    }
    machines
}

/// A worker socket in `state` whose node answers each ask of its
/// machines with `machines`, and how many times it was asked.
fn node(state: &Path, machines: &[Machine]) -> (PathBuf, Arc<AtomicUsize>) {
    let socket = state.join("worker.sock");
    let listener = UnixListener::bind(&socket).expect("a worker socket");
    let said = json!({"Ok": {"Machines": machines}}).to_string();
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let mut line = String::new();
            let read = BufReader::new(&stream).read_line(&mut line);
            if read.is_ok() && line.trim() == r#""Machines""# {
                counted.fetch_add(1, Ordering::SeqCst);
                let _ = writeln!(stream, "{said}");
            }
        }
    });
    (socket, asked)
}

/// A follower, stopped when the test is done with it.
struct Following(Child);

impl Drop for Following {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn it_cordons_the_machine_held_to_go_by_what_the_node_and_its_kits_file_say() {
    let state = state();
    let machines = held_of_skiff(state.path());
    let heard = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
    let kits = format!("{heard}\t/kit/new\n");
    std::fs::write(state.path().join("kits.tsv"), kits).expect("the kits heard");
    let (socket, asks) = node(state.path(), &machines);
    let file = state.path().join("cordon.json");
    let output = pack(state.path(), &file)
        .env("MYCELIUM_WORKER_SOCKET", socket)
        .env("MYCELIUM_REALM", "work")
        .output()
        .expect("mycelium runs");
    assert!(output.status.success(), "it ends well: {output:?}");
    let mut line = line(&output);
    assert!(line["reading"].take().is_string(), "it says its reading");
    assert_eq!(
        line,
        json!({
            "cordoned": "skiff", "why": "held", "bites": ["cloud", "runs"],
            "beside": {"newest_kit": true, "on_its_kit": 2, "with_a_core_free": 2},
            "reading": null,
            "held": {"verdict": "one_fewer", "machine": "skiff", "readings": 10},
        }),
        "it says the machine, what the cordon bites for and by what"
    );
    assert_eq!(
        kept(&file),
        json!({"v": 1, "at": null, "cordoned": ["skiff"]}),
        "and its file names that machine"
    );
    assert_eq!(asks.load(Ordering::SeqCst), 1, "the node asked once");
}

#[test]
fn with_no_reading_kept_it_cordons_none_and_lifts_what_its_file_names() {
    let state = state();
    let file = state.path().join("cordon.json");
    let output = asked(state.path(), &file);
    assert!(output.status.success(), "it ends well: {output:?}");
    assert_eq!(
        line(&output),
        json!({"cordoned": null, "why": "no_reading"}),
        "it says why it cordons none, asking no node"
    );
    assert!(!file.exists(), "and writes no file where none stood");
    std::fs::write(&file, cordoning_skiff()).expect("a file");
    let output = asked(state.path(), &file);
    assert!(output.status.success(), "it ends well: {output:?}");
    assert_eq!(
        line(&output),
        json!({"cordoned": null, "why": "no_reading"})
    );
    assert_eq!(
        kept(&file),
        json!({"v": 1, "at": null, "cordoned": [], "lifted": "skiff"}),
        "a follower that never kept a reading lifts the cordon, whatever the node"
    );
}

#[test]
fn its_file_has_no_write_bit_but_its_owners_under_the_loosest_umask() {
    let state = state();
    let file = state.path().join("cordon.json");
    std::fs::write(&file, cordoning_skiff()).expect("a file");
    let mut loose = Command::new("sh");
    loose.args(["-c", "umask 000 && exec \"$@\"", "sh"]);
    loose.arg(env!("CARGO_BIN_EXE_mycelium"));
    let output = packing(loose, state.path(), &file)
        .output()
        .expect("mycelium runs");
    assert!(output.status.success(), "it ends well: {output:?}");
    assert_eq!(kept(&file)["lifted"], "skiff", "the file is its own");
    let mode = std::fs::metadata(&file).expect("the file").permissions();
    assert_eq!(
        mode.mode() & 0o777,
        0o644,
        "written where a file made plainly is anyone's to write"
    );
}

#[test]
fn a_file_it_cant_keep_is_said_in_its_line_and_ends_it_badly() {
    let state = state();
    let file = state.path().join("cordon.json");
    std::fs::create_dir(&file).expect("a folder where the file goes");
    let output = asked(state.path(), &file);
    assert!(!output.status.success(), "it ends badly: {output:?}");
    let mut line = line(&output);
    assert!(
        line["unkept"].take().is_string(),
        "its line says the file wasn't kept"
    );
    assert_eq!(
        line,
        json!({"cordoned": null, "why": "no_reading", "unkept": null}),
        "beside what it decided"
    );
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains("couldn't keep") && said.contains("cordon.json"),
        "and it says which file: {said}"
    );
    let left = std::fs::read_dir(state.path()).expect("the folder").count();
    assert_eq!(left, 1, "nothing is left beside it");
}

#[test]
fn a_folder_that_isnt_its_own_alone_to_write_ends_it_at_once() {
    let state = state();
    let loose = |name: &str, mode: u32| {
        let folder = state.path().join(name);
        std::fs::create_dir(&folder).expect("a folder");
        let loose = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(&folder, loose).expect("others may write it");
        folder
    };
    let anyone = loose("anyone", 0o777);
    let stood = cordoning_skiff();
    std::fs::write(anyone.join("cordon.json"), &stood).expect("a file");
    let plain = state.path().join("plain");
    std::fs::write(&plain, "no folder").expect("a file");
    let mut folders = vec![
        (anyone.clone(), "may be written by its group or anyone"),
        (
            loose("group", 0o770),
            "may be written by its group or anyone",
        ),
        (plain, "its folder is a file"),
        (state.path().join("none"), "its folder: "),
    ];
    // The root folder is root's, so another account's to all but root.
    if !rustix::process::geteuid().is_root() {
        folders.push((PathBuf::from("/"), "its folder is another account's"));
    }
    for (folder, why) in folders {
        let output = asked(state.path(), &folder.join("cordon.json"));
        assert!(!output.status.success(), "it ends badly: {output:?}");
        assert!(output.stdout.is_empty(), "having decided nothing");
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(
            said.contains("cordon.json") && said.contains(why),
            "it says which file, and that {why}: {said}"
        );
    }
    let left = std::fs::read_to_string(anyone.join("cordon.json"));
    assert_eq!(
        left.expect("the file"),
        stood,
        "what stood there is untouched"
    );
}

#[test]
fn a_bare_file_name_is_kept_in_the_folder_it_runs_in() {
    let state = state();
    let file = state.path().join("cordon.json");
    std::fs::write(&file, cordoning_skiff()).expect("a file");
    let output = pack(state.path(), Path::new("cordon.json"))
        .current_dir(state.path())
        .output()
        .expect("mycelium runs");
    assert!(output.status.success(), "it ends well: {output:?}");
    assert_eq!(
        line(&output),
        json!({"cordoned": null, "why": "no_reading"})
    );
    assert_eq!(
        kept(&file)["lifted"],
        "skiff",
        "the file there is the one kept"
    );
}

#[test]
fn a_node_that_doesnt_answer_decides_nothing_and_leaves_the_file() {
    let state = state();
    held_of_skiff(state.path());
    let file = state.path().join("cordon.json");
    let stood = cordoning_skiff();
    std::fs::write(&file, &stood).expect("a file");
    let output = asked(state.path(), &file);
    assert!(!output.status.success(), "it ends badly: {output:?}");
    assert!(output.stdout.is_empty(), "it prints no decision");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains("couldn't read the node"),
        "it says the node didn't answer: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(&file).expect("the file"),
        stood,
        "and the file stands as it was, to lapse by its age"
    );
}

#[test]
fn following_it_says_a_pass_that_decided_nothing_and_goes_on() {
    let state = state();
    held_of_skiff(state.path());
    let file = state.path().join("cordon.json");
    let mut following = pack(state.path(), &file);
    following
        .arg("--follow")
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut following = Following(following.spawn().expect("mycelium runs"));
    let said = following.0.stderr.take().expect("what it says");
    let (telling, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let first = BufReader::new(said).lines().next();
        let _ = telling.send(first.and_then(Result::ok));
    });
    let first = told.recv_timeout(PATIENCE).expect("it says a line in time");
    let first = first.expect("a line, not its end");
    // A pass alone ends on this, and says so as `mycelium: ...`; only
    // a follower says it as the command's own line and goes on.
    assert!(
        first.starts_with("mycelium pack: couldn't read the node"),
        "it says the pass that decided nothing as a follower does: {first}"
    );
}
