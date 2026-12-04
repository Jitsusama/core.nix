//! A node given `--pace-shares`: it says the rates its links send quests'
//! files at as it starts, and one whose file isn't there ends at once,
//! naming the file, rather than running unpaced.

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use process::{made, mycelium};

mod process;

/// How long the node has to start, and then to end.
const PATIENCE: Duration = Duration::from_secs(30);

/// A home's runtime folder, made as the account's is.
fn runtime_in(home: &Path) {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(home.join("r"))
        .expect("its runtime folder is made");
}

/// A node that is stopped when the test is done with it, pass or fail:
/// until 4 December 2026 a test here that failed left its node running.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // One that ended already has nothing to stop.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// How `node` ended, waited on no longer than [`PATIENCE`], which is a
/// guard against a hang: one still running then is stopped as the test
/// fails.
fn ended(node: &mut Running) -> ExitStatus {
    let deadline = Instant::now() + PATIENCE;
    loop {
        if let Some(status) = node.0.try_wait().expect("the node is asked after") {
            return status;
        }
        assert!(Instant::now() < deadline, "the node never ended");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_node_a_test_is_done_with_is_stopped() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    let node = Running(
        mycelium(home, &["node"])
            .stderr(Stdio::null())
            .spawn()
            .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    let id = i32::try_from(node.0.id()).expect("a process's id fits");
    let id = rustix::process::Pid::from_raw(id).expect("a process has an id");
    rustix::process::test_kill_process(id).expect("the node runs");

    drop(node);
    assert!(
        rustix::process::test_kill_process(id).is_err(),
        "the node still runs once its test let it go"
    );
}

#[test]
fn a_node_given_a_pace_says_the_rates_its_links_send_files_at() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    let pace = home.join("pace.json");
    fs::write(
        &pace,
        r#"{"bytesPerMinute": 6000000, "awayBytesPerMinute": 40000000}"#,
    )
    .expect("the pace written");
    let said = home.join("said");
    let node = Running(
        mycelium(
            home,
            &["node", "--pace-shares", &pace.display().to_string()],
        )
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);

    // How a node stops is `stopped.rs`'s; this one is only ended.
    drop(node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        said.contains(
            "shares over this node's links go at most 6000000 bytes a minute while the person \
             is at the machine and 40000000 bytes a minute while away"
        ),
        "the node didn't say its pace: {said}"
    );
}

#[test]
fn a_node_whose_pace_file_is_not_there_ends_naming_it() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    let pace = home.join("no-pace.json");
    let said = home.join("said");
    let mut node = Running(
        mycelium(
            home,
            &["node", "--pace-shares", &pace.display().to_string()],
        )
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts"),
    );
    let status = ended(&mut node);
    let said = fs::read_to_string(&said).unwrap_or_default();
    assert!(
        !status.success(),
        "the node ran with no pace to read: {said}"
    );
    assert!(
        said.contains(&pace.display().to_string()),
        "the node didn't name the file: {said}"
    );
    assert!(
        !home.join("r").join("mycelium").join("work.sock").exists(),
        "the node took its socket before it read its pace"
    );
}

/// A quest kestrel shares with tern.
const QUEST: &str = "QEST-20261204-PACED1";

/// Puts `body` in place as the program `name` in `dir`, by a child
/// process, since another test's fork holding the file open for writing
/// would keep it from running.
fn program(dir: &Path, name: &str, body: &str) -> PathBuf {
    let text = dir.join(format!("{name}.sh"));
    fs::write(&text, format!("#!/bin/sh\n{body}")).expect("the program is written");
    let put = Command::new("install")
        .args(["-m", "755"])
        .arg(&text)
        .arg(dir.join(name))
        .status()
        .expect("install runs");
    assert!(put.success(), "{name} is put in place");
    dir.join(name)
}

// Round judge-20261204T173654299-000004: nothing failed if a node read
// its pace, said it, and gave its links none.
#[test]
fn a_node_given_a_pace_asks_after_the_person_as_a_file_goes_over_its_link() {
    let (home, far) = (
        tempfile::tempdir().expect("a home"),
        tempfile::tempdir().expect("tern's home"),
    );
    let (home, far) = (home.path(), far.path());
    runtime_in(home);
    runtime_in(far);
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(QUEST);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), "# Paced\n").expect("its README written");
    // The pace asks whether a call is on only as a file is about to go,
    // and this program says it was asked, and that none is.
    let asked = home.join("asked");
    let call = program(
        home,
        "call",
        &format!("touch '{}'\nexit 1\n", asked.display()),
    );
    let pace = home.join("pace.json");
    fs::write(
        &pace,
        format!(
            r#"{{"bytesPerMinute": 6000000, "call": ["{}"]}}"#,
            call.display()
        ),
    )
    .expect("the pace is written");
    // A way to tern that is its `mycelium link`, run under its folders.
    let at = |name: &str| far.join(name).display().to_string();
    let way = program(
        home,
        "way",
        &format!(
            "[ \"$1\" = link ] || exit 0\n\
             export HOME='{home}' XDG_RUNTIME_DIR='{r}' XDG_CONFIG_HOME='{c}' \
             XDG_STATE_HOME='{s}' XDG_DATA_HOME='{d}' XDG_CACHE_HOME='{k}'\n\
             exec '{mycelium}' --realm \"$3\" link --machine tern\n",
            home = far.display(),
            r = at("r"),
            c = at("c"),
            s = at("s"),
            d = at("d"),
            k = at("k"),
            mycelium = env!("CARGO_BIN_EXE_mycelium"),
        ),
    );

    let _tern = Running(
        mycelium(far, &["node", "--machine", "tern"])
            .stderr(Stdio::null())
            .spawn()
            .expect("tern's node starts"),
    );
    made(
        &far.join("r"),
        &far.join("r").join("mycelium").join("work.sock"),
        PATIENCE,
    );
    let said = home.join("said");
    let _node = Running(
        mycelium(
            home,
            &[
                "node",
                "--machine",
                "kestrel",
                "--pace-shares",
                &pace.display().to_string(),
                "--via",
                &format!("{}:tern", way.display()),
            ],
        )
        .stderr(fs::File::create(&said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts"),
    );
    made(
        &home.join("r"),
        &home.join("r").join("mycelium").join("work.sock"),
        PATIENCE,
    );
    assert!(
        !asked.exists(),
        "the person was asked after before any file went"
    );

    let shared = mycelium(
        home,
        &["share", QUEST, "--to", "tern", "--wait", "--within", "30"],
    )
    .output()
    .expect("mycelium runs");
    assert!(
        shared.status.success(),
        "tern never held the quest: {}, the node saying {}",
        String::from_utf8_lossy(&shared.stdout),
        fs::read_to_string(&said).unwrap_or_default()
    );
    assert!(
        asked.exists(),
        "the quest's files went to tern with the pace never asked how long they wait"
    );
}
