//! A node started on a build of mycelium a take pointed its link at: it
//! proves itself by its own health and says it took, or, started a
//! second time before that, points its link back and ends badly, so its
//! service manager starts the build it ran before. Each in the state
//! folder the node was given. A node started beside the one that serves
//! does neither: it ends at the socket it can't have, and leaves the
//! build on trial as it found it. And the key a node takes mycelium by
//! is read from its environment, where a build from before takes is
//! given it unharmed. So is its unit's own build, which a node started
//! as an older build its link names lets the link go for.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::{DirBuilderExt, symlink};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
use process::{made, mycelium};

mod process;

/// How long the node has to start and prove itself, and then to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A build under `home` whose mycelium is the one under test, with the
/// links of a node whose state is `state` pointed at it by a take, from
/// the build before: the build, and the build before.
fn taken_under(home: &Path, state: &Path) -> (PathBuf, PathBuf) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let (build, before) = (home.join("build"), home.join("before"));
    fs::create_dir_all(build.join("bin")).expect("the build is made");
    symlink(env!("CARGO_BIN_EXE_mycelium"), build.join("bin/mycelium")).expect("its mycelium");
    let links = state.join("links");
    fs::create_dir_all(&links).expect("its links");
    symlink(&build, links.join("mycelium")).expect("the link names the build");
    symlink(&before, links.join("mycelium.was")).expect("what it named before");
    (build, before)
}

/// The `taken` fact a node whose state is `state` keeps.
fn fact(state: &Path) -> serde_json::Value {
    let kept = fs::read_to_string(state.join("taken.json")).expect("its fact is kept");
    serde_json::from_str(&kept).expect("its fact reads")
}

/// A watch of the node under `home`, once it serves: it serves once it
/// answers, since a socket bound is not yet a node that hears its
/// service manager's stop.
fn serving_at(home: &Path) -> UnixStream {
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    let mut watching = UnixStream::connect(&socket).expect("the node answers");
    watching
        .write_all(b"{\"Watch\":{\"groups\":\">\",\"recent\":0}}\n")
        .expect("a watch asked");
    let mut first = String::new();
    BufReader::new(&watching)
        .read_line(&mut first)
        .expect("the watch answered");
    assert!(first.contains("Watching"), "it serves: {first}");
    watching
}

/// Waits up to [`PATIENCE`] for the node whose log is `said`, a file
/// in `home`, to have said `words` there, hearing each change in
/// `home`.
fn says(home: &Path, said: &Path, words: &str) {
    let (telling, told) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(telling).expect("a watcher");
    watcher
        .watch(home, RecursiveMode::NonRecursive)
        .expect("the folder is watched");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let so_far = fs::read_to_string(said).unwrap_or_default();
        if so_far.contains(words) {
            return;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        assert!(!left.is_zero(), "the node never said {words:?}: {so_far}");
        // A watch that fails or times out has the log read again.
        let _ = told.recv_timeout(left);
    }
}

/// Where a machine stood in for is measured: nowhere on the machine the
/// test runs on, so its record says nothing of that one.
fn nowhere() -> mycelium::facts::Sources {
    mycelium::facts::Sources {
        home: "/".into(),
        queue: None,
        told_queue: None,
        found_queue: None,
        disk_guard: None,
        disk_account: None,
        declared: None,
        reached: "/nowhere".into(),
        updated: "/nowhere".into(),
        taken: "/nowhere".into(),
        procs: "/nowhere/proc".into(),
        cgroups: "/nowhere/cgroup".into(),
        system: mycelium::facts::SystemFiles {
            commit: "/nowhere/system.json".into(),
            since: "/nowhere/since".into(),
            harness: "/nowhere/node-harness".into(),
        },
        busy: false,
        reads_within: Duration::from_secs(30),
        takes_hyph: mycelium::facts::TakesHyph::Unread,
    }
}

/// How `node` ended, waited on for [`PATIENCE`].
fn ended(mut node: std::process::Child) -> ExitStatus {
    let (ending, ended) = mpsc::channel::<ExitStatus>();
    std::thread::spawn(move || {
        let _ = ending.send(node.wait().expect("it ends"));
    });
    ended.recv_timeout(PATIENCE).expect("the node ends")
}

#[test]
fn a_node_started_on_a_build_it_took_proves_itself_and_says_it_took() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let state = home.join("s").join("mycelium");
    let (build, _) = taken_under(home, &state);
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .env_remove("MYCELIUM_START_COUNTED")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    made(home, &state.join("taken.json"), PATIENCE);

    let fact = fact(&state);
    assert_eq!(
        (&fact["kind"], &fact["path"], &fact["ended"]),
        (
            &serde_json::json!("mycelium"),
            &serde_json::json!(build),
            &serde_json::json!("took")
        ),
        "its own health passed, so the take stands: {fact}"
    );
    let links = state.join("links");
    assert!(
        fs::symlink_metadata(links.join("mycelium.was")).is_err(),
        "nothing says a take waits to be proved"
    );
    assert_eq!(fs::read_link(links.join("mycelium")).ok(), Some(build));

    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
}

// A build that answers its own socket and links with nothing would leave
// its machine out of reach, so one taken by a node that stood linked has
// proved itself only once a link is let in and its machine says itself.
#[test]
fn a_node_that_stood_linked_proves_itself_only_once_a_link_stands_again() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let state = home.join("s").join("mycelium");
    let (build, _) = taken_under(home, &state);
    fs::write(state.join("links").join("mycelium.linked"), "").expect("it stood linked");
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .env_remove("MYCELIUM_START_COUNTED")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let _watching = serving_at(home);
    // Its socket has answered what its health asks, as the node says
    // once it has, and no link stands.
    says(home, &said, "proves itself once a link stands again");
    // Kestrel says itself with no link let in since the node started:
    // a change the proof is asked at again, and no proof.
    let claims = state.join("claims");
    let kestrel = mycelium::facts::measure("kestrel", &nowhere());
    let record = serde_json::to_vec(&kestrel).expect("a machine writes");
    let says_itself = || {
        fs::write(home.join("kestrel.machine"), &record).expect("its record is written");
        fs::rename(home.join("kestrel.machine"), claims.join("kestrel.machine")).expect("said");
    };
    says_itself();
    let machines = mycelium(home, &["machines"])
        .output()
        .expect("its machines are asked");
    assert!(
        machines.status.success(),
        "its socket answers: {machines:?}"
    );
    // No ask reaches the thread that proves, so this look is ordered
    // after nothing that thread does. That a link must stand first is
    // held, on a paused clock, by take's own tests; what this holds is
    // that the node is wired to wait on one, and says `took` once one
    // stands.
    assert!(
        !state.join("taken.json").exists(),
        "neither a socket that answers nor a machine saying itself proves a build whose \
         node stood linked"
    );

    // Kestrel's link is let in, and then kestrel says itself again.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a time since the epoch")
        .as_millis();
    fs::write(claims.join("kestrel.admitted"), now.to_string()).expect("let in");
    says_itself();
    made(home, &state.join("taken.json"), PATIENCE);

    let fact = fact(&state);
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (&serde_json::json!(build), &serde_json::json!("took")),
        "a link stands again, so the take stands: {fact}"
    );
    assert!(
        fs::symlink_metadata(state.join("links").join("mycelium.linked")).is_err(),
        "and nothing says its node stood linked"
    );

    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
}

// Only the node that serves is the build on trial: one started by hand
// beside it is no second start of that build.
#[test]
fn a_node_started_beside_the_one_serving_leaves_a_build_on_trial_alone() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let state = home.join("s").join("mycelium");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let served = home.join("served");
    let serving = mycelium(home, &["node"])
        .env_remove("MYCELIUM_START_COUNTED")
        .stderr(fs::File::create(&served).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let _watching = serving_at(home);
    // A build on trial there, its one start counted.
    let (build, before) = taken_under(home, &state);
    let links = state.join("links");
    fs::write(links.join("mycelium.started"), "").expect("a start counted");

    let said = home.join("said");
    let beside = mycelium(home, &["node"])
        .env_remove("MYCELIUM_START_COUNTED")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("a second node starts");
    let status = ended(beside);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        !status.success(),
        "it ends badly, at a socket a node serves: {said}"
    );
    assert_eq!(
        fs::read_link(links.join("mycelium")).ok(),
        Some(build),
        "the link names the build on trial still: {said}"
    );
    assert_eq!(
        fs::read_link(links.join("mycelium.was")).ok(),
        Some(before),
        "and the trial is as it was"
    );
    assert!(links.join("mycelium.started").exists());
    assert!(
        !state.join("taken.json").exists(),
        "nor is any ending said of it"
    );

    let pid = rustix::process::Pid::from_child(&serving);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(serving);
    let served = fs::read_to_string(&served).unwrap_or_default();
    assert!(
        status.success(),
        "the node that serves ended {status}: {served}"
    );
}

// What a node starts is never given what its unit said of its start:
// a node a session started would take builds by the key, and count no
// start of its own. So a node given either in its environment starts
// itself again with each as its flag, and without it there. Linux
// alone says what a process was started with.
#[cfg(target_os = "linux")]
#[test]
fn a_node_keeps_what_its_unit_said_of_its_start_from_what_it_starts() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .env("MYCELIUM_TAKE_KEY", "house-1:a2V5")
        .env("MYCELIUM_START_COUNTED", "1")
        .env("MYCELIUM_OWN_BUILD", home.join("own"))
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let _watching = serving_at(home);
    let started_with = |what: &str| {
        let read = fs::read(format!("/proc/{}/{what}", node.id())).expect("the system says");
        String::from_utf8_lossy(&read).replace('\0', " ")
    };
    let (variables, words) = (started_with("environ"), started_with("cmdline"));
    assert!(
        [
            "MYCELIUM_TAKE_KEY",
            "MYCELIUM_START_COUNTED",
            "MYCELIUM_OWN_BUILD"
        ]
        .iter()
        .all(|variable| !variables.contains(variable)),
        "nothing it starts inherits the key, its start's count or its unit's build: {variables}"
    );
    let own = format!("--own-build={}", home.join("own").display());
    assert!(
        ["--take-key=house-1:a2V5", "--start-counted", own.as_str()]
            .iter()
            .all(|word| words.contains(word)),
        "and it serves with each as it was given it: {words}"
    );

    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
}

// A unit that names a record not whole from the root ran well on a
// build from before the flag, which read past it. Were the first build
// that knows the variable to refuse its start for it, that build would
// end before its start is counted and nothing would point the link
// back: so the node starts, told of none, and says so, as with what is
// no key. Linux alone says what a process was started with.
#[cfg(target_os = "linux")]
#[test]
fn a_node_whose_unit_names_a_record_not_whole_from_the_root_starts_told_of_none() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .env("MYCELIUM_QUEUE_RECORD", "jobs/queue.json")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let _watching = serving_at(home);
    let read = fs::read(format!("/proc/{}/cmdline", node.id())).expect("the system says");
    let words = String::from_utf8_lossy(&read).replace('\0', " ");
    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
    assert!(
        !words.contains("--queue-record"),
        "it serves told of no record: {words}"
    );
    assert!(
        said.contains("jobs/queue.json isn't named whole from the root"),
        "and says which name it was given and why it reads none: {said}"
    );
}

// A unit names the queue's record its machine's worker keeps in the node's
// environment, since a build from before the flag refuses it. The node
// starts itself again with the file as its flag and the variable gone,
// so nothing it starts reads as told of a record, and says on its log
// why it can't read the one it was told of; a variable left empty tells
// it of none. Linux alone says what a process was started with.
#[cfg(target_os = "linux")]
#[test]
fn a_node_told_its_queue_s_record_by_its_unit_reads_it_and_keeps_it_from_what_it_starts() {
    for names in [true, false] {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path();
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(home.join("r"))
            .expect("its runtime folder is made");
        let (said, record) = (home.join("said"), home.join("queue.json"));
        let node = mycelium(home, &["node"])
            .env(
                "MYCELIUM_QUEUE_RECORD",
                if names {
                    record.as_os_str()
                } else {
                    "".as_ref()
                },
            )
            .stderr(fs::File::create(&said).expect("somewhere to say"))
            .spawn()
            .expect("the node starts");
        let _watching = serving_at(home);
        let started_with = |what: &str| {
            let read = fs::read(format!("/proc/{}/{what}", node.id())).expect("the system says");
            String::from_utf8_lossy(&read).replace('\0', " ")
        };
        let (variables, words) = (started_with("environ"), started_with("cmdline"));
        let flag = format!("--queue-record={}", record.display());
        // Waited for only from a node that says it was told, so one that
        // read past the variable is ended before it is found out.
        if names && words.contains(&flag) {
            says(home, &said, "queue.json isn't there");
        }
        let pid = rustix::process::Pid::from_child(&node);
        rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
        let status = ended(node);
        let said = fs::read_to_string(&said).unwrap_or_default();
        assert!(status.success(), "the node ended {status}: {said}");
        assert!(
            !variables.contains("MYCELIUM_QUEUE_RECORD"),
            "nothing it starts inherits the record it was told of: {variables}"
        );
        assert_eq!(
            (words.contains(&flag), words.contains("--queue-record")),
            (names, names),
            "it serves told of the file its unit named, and of none where it named none: {words}"
        );
    }
}

// Council 000050: nothing started a node that looks in its data home,
// so the one line that has it look could go and every test still pass.
// Only a kernel that says its pressure feels a room for the runs to be
// said beside, so elsewhere this asks nothing.
#[cfg(target_os = "linux")]
#[test]
fn a_node_told_of_no_record_says_the_runs_of_the_one_in_its_data_home() {
    if !Path::new("/proc/pressure/cpu").exists() {
        return;
    }
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let kept = home.join("d").join("mycelium");
    fs::create_dir_all(&kept).expect("mycelium's folder of its data home");
    let heartbeat = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a clock past the epoch")
        .as_secs();
    let record = serde_json::json!({
        "v": 1, "at": "2026-12-05T17:26:45.000Z", "heartbeat": heartbeat,
        "room": {"vms": 0, "builds": 44, "running": {"run": 4}, "waiting": 0,
            "runningCores": {"said": 52, "unsaid": 0}}
    });
    fs::write(kept.join("queue.json"), record.to_string()).expect("a door's record");
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let _watching = serving_at(home);
    let listed = mycelium(home, &["machines"])
        .output()
        .expect("machines runs");
    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
    let first = listed.stdout.split(|byte| *byte == b'\n').next();
    let machines: serde_json::Value =
        serde_json::from_slice(first.unwrap_or_default()).expect("the machines, as JSON");
    let room = &machines["Ok"]["Machines"][0]["room"];
    assert_eq!(
        (
            room["takes"]["builds"].as_u64(),
            room["in_hand"]["running"].as_u64(),
            room["in_hand"]["cores"]["said"].as_u64()
        ),
        (Some(44), Some(4), Some(52)),
        "its room says what the record found would start and has in hand: {room}"
    );
}

/// What a node started in a home of its own, as `start` changes the
/// start, said on its log by the time it served and was stopped.
fn said_by_a_node(start: impl FnOnce(&mut std::process::Command, &Path)) -> String {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let said = home.join("said");
    let mut node = mycelium(home, &["node"]);
    node.current_dir(home)
        .stderr(fs::File::create(&said).expect("somewhere to say"));
    start(&mut node, home);
    let node = node.spawn().expect("the node starts");
    drop(serving_at(home));
    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
    said
}

// Council 000052: nothing started a node whose data home isn't named
// whole from the root, so the lines that have it say it looks for no
// record there could go, or say it twice, and every test still pass.
#[test]
fn a_node_whose_data_home_isn_t_whole_from_the_root_says_it_looks_for_no_record() {
    let unlooked = |said: &str| {
        let of_it = |line: &&str| line.contains("looks for none in its data home");
        said.lines()
            .filter(of_it)
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    // Its unit names no record, so it starts itself again, and the
    // start that serves is the one that says it.
    let said = said_by_a_node(|node, _| {
        node.env("XDG_DATA_HOME", "share")
            .env("MYCELIUM_QUEUE_RECORD", "");
    });
    let lines = unlooked(&said);
    assert!(
        matches!(lines.as_slice(), [one] if one.contains("\"share\"")),
        "it says once, by name, the data home it looks for no record in: {said}"
    );
    let said = said_by_a_node(|node, home| {
        node.env("XDG_DATA_HOME", "share")
            .arg("--queue-record")
            .arg(home.join("queue.json"));
    });
    assert!(
        unlooked(&said).is_empty(),
        "told of a record, it looks for none anyway and says nothing: {said}"
    );
    let said = said_by_a_node(|_, _| {});
    assert!(
        unlooked(&said).is_empty(),
        "and one whose data home is whole from the root says nothing: {said}"
    );
    // As a unit that names no data home starts one: it is the folder
    // under its home, which the line reads as where it looks does.
    let said = said_by_a_node(|node, _| {
        node.env_remove("XDG_DATA_HOME");
    });
    assert!(
        unlooked(&said).is_empty(),
        "nor does one whose data home is the one under its home: {said}"
    );
}

// A unit that counted the node's start says so, and the node then
// counts none: a start already counted beside its link is no second.
#[test]
fn a_node_whose_unit_counted_its_start_takes_a_start_counted_for_no_second() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let state = home.join("s").join("mycelium");
    let (build, _) = taken_under(home, &state);
    fs::write(state.join("links").join("mycelium.started"), "").expect("a start counted");
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .env("MYCELIUM_START_COUNTED", "1")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    made(home, &state.join("taken.json"), PATIENCE);
    let fact = fact(&state);
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (&serde_json::json!(build), &serde_json::json!("took")),
        "it proves itself, pointed back by nothing: {fact}"
    );

    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
}

// A unit whose machine has no key sets the variable to nothing, and its
// node starts all the same, taking no mycelium.
#[test]
fn a_node_given_an_empty_key_starts_as_one_given_none() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
    let said = home.join("said");
    let node = mycelium(home, &["node"])
        .env("MYCELIUM_TAKE_KEY", "")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let _watching = serving_at(home);

    let pid = rustix::process::Pid::from_child(&node);
    rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
    let status = ended(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(status.success(), "the node ended {status}: {said}");
}

// A unit starts whichever build its link names, and a build from before
// takes knows no flag for the key, so the key is read from what every
// build is started in. One nix would read as two keys shows it is read,
// and a node kept down by it could be mended by no take: it starts, as
// one given no key, and takes no mycelium.
#[test]
fn a_node_given_what_is_no_key_starts_and_takes_no_mycelium() {
    let two = "house-1:a2V5 stranger-1:a2V5";
    for by_flag in [false, true] {
        let home = tempfile::tempdir().expect("a home");
        let home = home.path();
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(home.join("r"))
            .expect("its runtime folder is made");
        let said = home.join("said");
        let mut node = mycelium(home, &["node", "--machine", "tern"]);
        if by_flag {
            node.args(["--take-key", two]);
        } else {
            node.env("MYCELIUM_TAKE_KEY", two);
        }
        let node = node
            .stderr(fs::File::create(&said).expect("somewhere to say"))
            .spawn()
            .expect("the node starts");
        let _watching = serving_at(home);
        let build = "/nix/store/0123456789abcdfghijklmnpqrsvwxyz-mycelium";
        let asked = mycelium(home, &["take", "tern", "mycelium", build])
            .output()
            .expect("a take is asked");
        let answered = format!(
            "{}{}",
            String::from_utf8_lossy(&asked.stdout),
            String::from_utf8_lossy(&asked.stderr)
        );
        assert!(
            answered.contains("was given no key"),
            "it takes no mycelium, as a node given no key: {answered}"
        );

        let pid = rustix::process::Pid::from_child(&node);
        rustix::process::kill_process(pid, rustix::process::Signal::TERM).expect("told to stop");
        let status = ended(node);
        let said = fs::read_to_string(&said).unwrap_or_default();
        assert!(status.success(), "the node ended {status}: {said}");
        assert!(
            said.contains("is no key as nix writes one"),
            "and its log says why it has none: {said}"
        );
    }
}

// A build taken is started for as long as its link names it, so a node
// whose unit holds a newer build lets the link go and ends.
#[test]
fn a_node_whose_units_own_build_is_newer_lets_its_link_go_and_ends_badly() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let state = home.join("given");
    let (build, _) = taken_under(home, &state);
    // A build that took and proved itself, with its unit's own newer.
    fs::remove_file(state.join("links").join("mycelium.was")).expect("no trial waits");
    // A folder is removed as no file is, so neither of these can be.
    let stuck = ["mycelium.before", "mycelium.taken"].map(|name| state.join("links").join(name));
    for folder in &stuck {
        fs::create_dir(folder).expect("a folder in the way");
    }
    let own = home.join("own");
    for (build, revision) in [(&build, "1000\n"), (&own, "2000\n")] {
        let says = build.join("share").join("mycelium");
        fs::create_dir_all(&says).expect("its folder");
        fs::write(says.join("revision"), revision).expect("its revision");
    }
    let said = home.join("said");
    let state_given = state.display().to_string();
    let node = mycelium(home, &["node", "--state", &state_given])
        .env("MYCELIUM_OWN_BUILD", &own)
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let status = ended(node);

    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        !status.success(),
        "it ends badly, so whatever starts it starts its unit's own build: {said}"
    );
    assert!(said.contains("let go of"), "it says why it ended: {said}");
    for folder in &stuck {
        let left = format!("{} isn't removed with the link let go", folder.display());
        assert!(
            said.contains(&left),
            "it says each thing it left, whatever else it left: {said}"
        );
    }
    assert!(
        fs::symlink_metadata(state.join("links").join("mycelium")).is_err(),
        "its link is taken away"
    );
    let fact = fact(&state);
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (&serde_json::json!(build), &serde_json::json!("let go")),
        "its `taken` fact says so: {fact}"
    );
}

#[test]
fn a_node_started_twice_on_a_build_it_took_points_back_and_ends_badly() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    // A state folder the node is given, not its account's own.
    let state = home.join("given");
    let (build, before) = taken_under(home, &state);
    fs::write(state.join("links").join("mycelium.started"), "").expect("a start counted");
    let said = home.join("said");
    let state_given = state.display().to_string();
    let node = mycelium(home, &["node", "--state", &state_given])
        .env_remove("MYCELIUM_START_COUNTED")
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts");
    let status = ended(node);

    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        !status.success(),
        "it ends badly, so whatever starts it starts the build before: {said}"
    );
    assert!(
        said.contains("pointed back from"),
        "it says why it ended: {said}"
    );
    assert_eq!(
        fs::read_link(state.join("links").join("mycelium")).ok(),
        Some(before),
        "its link names the build before"
    );
    let fact = fact(&state);
    assert_eq!(
        (&fact["path"], &fact["ended"]),
        (
            &serde_json::json!(build),
            &serde_json::json!("pointed back")
        ),
        "its `taken` fact says so: {fact}"
    );
}
