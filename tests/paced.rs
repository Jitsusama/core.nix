//! A node given `--pace-shares`: it says the rates its links send quests'
//! files at as it starts, and one whose file isn't there ends at once,
//! naming the file, rather than running unpaced. It reads the file
//! again as it runs, so a pace changed takes hold on the links it
//! already keeps, whether or not word of the person ever comes, and
//! one it can't take as it then stands leaves the pace last read: said
//! once however often it is read, and again a while after it is
//! written again, and unsaid once it is put right.
//!
//! Long because each test starts nodes of its own and writes the files
//! they follow, over one set of helpers they all share.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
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
    pace_written(
        &pace,
        r#"{"bytesPerMinute": 6000000, "awayBytesPerMinute": 40000000}"#,
    );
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

// KP0L6A's read of #954 (9950c676): a node starting took a pace file
// its group or anyone may write, though it names a program the node
// runs, and only the reads after the start refused it.
#[test]
fn a_node_whose_pace_file_others_may_write_ends_saying_so() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    runtime_in(home);
    let pace = home.join("pace.json");
    pace_written_as(&pace, r#"{"bytesPerMinute": 6000000}"#, 0o664);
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
        "the node ran on a pace its group may write: {said}"
    );
    assert!(
        said.contains(&format!(
            "{} paces no share: its group or anyone may write it; write it anew and move it \
             into place",
            pace.display()
        )),
        "the node didn't say why it took no pace: {said}"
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
    record_in(home, QUEST);
    // The pace asks whether a call is on only as a file is about to go.
    let asked = home.join("asked");
    let pace = home.join("pace.json");
    paced_with(&pace, 6_000_000, &call_saying(home, "call", &asked));
    let (_tern, way) = tern_beside(home, far);
    let said = home.join("said");
    let _node = kestrel_paced(home, &pace, &way, &said);
    assert!(
        !asked.exists(),
        "the person was asked after before any file went"
    );

    shared_with_tern(home, QUEST, &said);
    assert!(
        asked.exists(),
        "the quest's files went to tern with the pace never asked how long they wait"
    );
}

/// A quest kestrel shares with tern once its pace has changed.
const LATER: &str = "QEST-20261205-PACED2";

/// Makes `quest`'s record under `home`, with a README, where the
/// harness keeps one.
fn record_in(home: &Path, quest: &str) {
    record_of(home, quest, "# Paced\n");
}

/// Makes `quest`'s record under `home`, its README saying `readme`.
fn record_of(home: &Path, quest: &str, readme: &str) {
    let record = home
        .join("d/pi/agentic-harness.pi/quest-workflow/quests")
        .join(quest);
    fs::create_dir_all(&record).expect("its record made");
    fs::write(record.join("README.md"), readme).expect("its README written");
}

/// Writes `text` as the pace file `pace`, which its owner alone may
/// write whatever the mask of whoever runs the tests, and whole:
/// written aside and moved into place.
fn pace_written(pace: &Path, text: &str) {
    pace_written_as(pace, text, 0o644);
}

/// Writes `text` as the pace file `pace` with the mode `mode`, whole.
fn pace_written_as(pace: &Path, text: &str, mode: u32) {
    let aside = pace.with_extension("aside");
    fs::write(&aside, text).expect("the pace is written aside");
    fs::set_permissions(&aside, fs::Permissions::from_mode(mode)).expect("its mode set");
    fs::rename(&aside, pace).expect("the pace is moved into place");
}

/// A program `name` in `home` a pace asks whether a call is on, which
/// says in `asked` that it was asked, and that none is.
fn call_saying(home: &Path, name: &str, asked: &Path) -> PathBuf {
    program(
        home,
        name,
        &format!("touch '{}'\nexit 1\n", asked.display()),
    )
}

/// Writes `pace` as `here` bytes a minute while the person is there,
/// unpaced while away, asking `call` whether a call is on.
fn paced_with(pace: &Path, here: u64, call: &Path) {
    pace_written(
        pace,
        &format!(
            r#"{{"bytesPerMinute": {here}, "call": ["{}"]}}"#,
            call.display()
        ),
    );
}

/// tern's node, run under `far`, and a way to it for a node under
/// `home`: tern's `mycelium link`, run under tern's folders. Both
/// homes' runtime folders are made.
fn tern_beside(home: &Path, far: &Path) -> (Running, PathBuf) {
    runtime_in(home);
    runtime_in(far);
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

    let tern = Running(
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
    (tern, way)
}

/// kestrel's node under `home`, its links paced as the file `pace`
/// says and one kept to tern by `way`, saying what it says in `said`.
fn kestrel_paced(home: &Path, pace: &Path, way: &Path, said: &Path) -> Running {
    let node = Running(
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
        .stderr(fs::File::create(said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts"),
    );
    made(
        &home.join("r"),
        &home.join("r").join("mycelium").join("work.sock"),
        PATIENCE,
    );
    node
}

/// Shares `quest` from the node under `home` with tern, and waits for
/// tern to hold it; `said` is where that node says what it says.
fn shared_with_tern(home: &Path, quest: &str, said: &Path) {
    shared_with_tern_within(home, quest, said, 30);
}

/// Shares `quest` with tern as [`shared_with_tern`] does, waiting no
/// longer than `seconds` for tern to hold it, which is a guard against
/// a hang.
fn shared_with_tern_within(home: &Path, quest: &str, said: &Path, seconds: u64) {
    let shared = share_with_tern(home, quest, seconds);
    assert!(
        shared.status.success(),
        "tern never held the quest: {}, the node saying {}",
        String::from_utf8_lossy(&shared.stdout),
        fs::read_to_string(said).unwrap_or_default()
    );
}

/// What sharing `quest` from the node under `home` with tern came to,
/// waiting no longer than `seconds` for tern to hold it.
fn share_with_tern(home: &Path, quest: &str, seconds: u64) -> std::process::Output {
    mycelium(
        home,
        &[
            "share",
            quest,
            "--to",
            "tern",
            "--wait",
            "--within",
            &seconds.to_string(),
        ],
    )
    .output()
    .expect("mycelium runs")
}

/// What the node has said in `said` once that holds `words`, looked at
/// again until then for no longer than [`PATIENCE`], which is a guard
/// against a hang: without them, what it has said is given as it
/// stands, for the test to fail on.
fn said_with(said: &Path, words: &str) -> String {
    said_times(said, words, 1)
}

/// What the node has said in `said` once that holds `words` `times`
/// over, looked at again until then for no longer than [`PATIENCE`],
/// as [`said_with`] does.
fn said_times(said: &Path, words: &str, times: usize) -> String {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let text = fs::read_to_string(said).unwrap_or_default();
        if text.matches(words).count() >= times || Instant::now() >= deadline {
            return text;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// A node under `home` given the pace file `pace`, linked to nothing,
/// saying what it says in `said`.
fn node_paced(home: &Path, pace: &Path, said: &Path) -> Running {
    runtime_in(home);
    let node = Running(
        mycelium(
            home,
            &["node", "--pace-shares", &pace.display().to_string()],
        )
        .stderr(fs::File::create(said).expect("somewhere to say"))
        .spawn()
        .expect("the node starts"),
    );
    let socket = home.join("r").join("mycelium").join("work.sock");
    made(&home.join("r"), &socket, PATIENCE);
    node
}

/// The rates a node says once it reads the pace these tests change
/// theirs to.
const CHANGED: &str = "go at most 3000000 bytes a minute while the person is at the machine \
                       and unpaced while away";

// core.nix#8073's council (F1) and #8108's (F8): a node read its pace
// once, so a pace changed reached it only as it was restarted, and a
// restart ends every lend and run its links carry.
#[test]
fn a_node_whose_pace_file_changes_as_it_runs_says_the_new_rates() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(
        &pace,
        r#"{"bytesPerMinute": 6000000, "awayBytesPerMinute": 40000000}"#,
    );
    let mut node = node_paced(home, &pace, &said);

    pace_written(&pace, r#"{"bytesPerMinute": 3000000}"#);
    let told = said_with(&said, CHANGED);
    assert!(
        told.contains(CHANGED),
        "the node never said the pace its file changed to: {told}"
    );
    assert!(
        node.0
            .try_wait()
            .expect("the node is asked after")
            .is_none(),
        "the node ended as its pace changed: {told}"
    );
}

// A file written in place may be read half written, and one that names
// no rate would send nothing at all: either leaves the pace as it was,
// said once, and the next the node can take is taken.
#[test]
fn a_pace_file_that_names_no_rate_as_the_node_runs_leaves_the_pace_last_read() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let mut node = node_paced(home, &pace, &said);

    pace_written(&pace, r#"{"bytesPerMinute": 0}"#);
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains("bytesPerMinute is 0") && told.contains(kept),
        "the node never said why it kept its pace: {told}"
    );
    assert!(
        told.contains("a node would not start with it"),
        "the node never said it wouldn't start with the file as it stands: {told}"
    );
    assert!(
        node.0
            .try_wait()
            .expect("the node is asked after")
            .is_none(),
        "the node ended over a pace it couldn't take: {told}"
    );

    pace_written(&pace, r#"{"bytesPerMinute": 3000000}"#);
    let told = said_with(&said, CHANGED);
    assert!(
        told.contains(CHANGED),
        "the node never took the pace written after the one it refused: {told}"
    );
    assert_eq!(
        told.matches(kept).count(),
        1,
        "a pace refused and then put right is said once: {told}"
    );
}

/// A quest whose README is what a slow pace lets go in twelve seconds.
const SLOW: &str = "QEST-20261205-PACED4";

// Round judge-20261205T040128380-000042 (F5): that a refusal is said
// once, however often the file is read, was held by a wait of six
// seconds on nothing. A file owed a wait at the pace last read goes
// only once the node has read the refused file several times more.
#[test]
fn a_pace_file_refused_is_said_once_while_files_wait_out_the_pace_last_read() {
    let (home, far) = (
        tempfile::tempdir().expect("a home"),
        tempfile::tempdir().expect("tern's home"),
    );
    let (home, far) = (home.path(), far.path());
    // Twelve hundred bytes at six thousand a minute: what follows them
    // waits eleven seconds, five of the node's reads and more.
    record_of(home, SLOW, &"paced ".repeat(200));
    record_in(home, LATER);
    let mark = home.join("mark");
    fs::write(&mark, "").expect("the mark is made");
    let paced = |here: u64| {
        format!(
            r#"{{"bytesPerMinute": {here}, "mark": "{}"}}"#,
            mark.display()
        )
    };
    let pace = home.join("pace.json");
    pace_written(&pace, &paced(6000));
    let (_tern, way) = tern_beside(home, far);
    let said = home.join("said");
    let _node = kestrel_paced(home, &pace, &way, &said);

    pace_written(&pace, &paced(0));
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains(kept),
        "the node never said why it kept its pace: {told}"
    );
    shared_with_tern(home, SLOW, &said);
    shared_with_tern_within(home, LATER, &said, 60);
    let told = fs::read_to_string(&said).unwrap_or_default();
    assert_eq!(
        told.matches(kept).count(),
        1,
        "a pace refused is said once, however often it is read: {told}"
    );
}

// The same round (F1): to word a refusal the node opened the refused
// file a second time, waiting on it as a start does, so a pace file
// that had become a pipe held the thread that reads it for good,
// before a word was said, and no file after it was ever read.
#[test]
fn a_pace_file_that_becomes_a_pipe_is_refused_and_the_file_after_it_taken() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let _node = node_paced(home, &pace, &said);

    let aside = home.join("pipe.aside");
    let piped = Command::new("mkfifo")
        .arg(&aside)
        .status()
        .expect("mkfifo runs");
    assert!(piped.success(), "the pipe is made");
    fs::rename(&aside, &pace).expect("the pipe is moved into place");
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains("it isn't a plain file") && told.contains(kept),
        "the node never refused a pace file that is a pipe: {told}"
    );
    // Round judge-20261205T043740847-000048 (F5): it was said to be a
    // file no node would start with, while a start still waited on a
    // pipe and took whatever was written to it. A start is now held
    // to what these reads are, so it is.
    assert!(
        told.contains("and a node would not start with it"),
        "the node never said what its next start makes of a pipe: {told}"
    );

    pace_written(&pace, r#"{"bytesPerMinute": 3000000}"#);
    let told = said_with(&said, CHANGED);
    assert!(
        told.contains(CHANGED),
        "the node never took the file written over the pipe: {told}"
    );
}

// The same round (F2): a refusal was said only once two reads running
// found the file as it was, so one written again before each read, by
// a script or by whoever may write it, was never said at all.
#[test]
fn a_pace_file_refused_and_written_again_before_each_read_is_still_said() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let _node = node_paced(home, &pace, &said);

    let kept = "shares keep the pace last read";
    let deadline = Instant::now() + PATIENCE;
    let told = loop {
        pace_written_as(&pace, r#"{"bytesPerMinute": 3000000}"#, 0o666);
        let told = fs::read_to_string(&said).unwrap_or_default();
        if told.contains(kept) || Instant::now() >= deadline {
            break told;
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(
        told.contains(kept),
        "a refused file written again before each read was never said: {told}"
    );
    assert!(
        !told.contains(CHANGED),
        "the node took a pace others may write: {told}"
    );
}

// The same round (F7): a file written again was told by the time it
// was written alone, which a link pointed at another file need not
// move: where settings are built, every file carries one time. The
// two files here are told apart by their device and number only where
// the times they last changed fall in one tick of the clock, since
// setting when each was written moves that time too.
#[test]
fn a_refused_pace_link_pointed_at_another_refused_alike_is_said_again() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    let (one, other) = (home.join("one.json"), home.join("other.json"));
    let written = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1);
    for (file, rate) in [(&one, 6_000_000), (&other, 3_000_000)] {
        pace_written_as(file, &format!(r#"{{"bytesPerMinute": {rate}}}"#), 0o666);
        fs::File::options()
            .write(true)
            .open(file)
            .and_then(|file| file.set_modified(written))
            .expect("its time set");
    }
    // A start takes no file others may write, so the node starts on
    // one its owner alone may, and its link is pointed at each after.
    let started = home.join("started.json");
    pace_written(&started, r#"{"bytesPerMinute": 6000000}"#);
    let pointed_at = |file: &Path| {
        let aside = home.join("pace.aside");
        std::os::unix::fs::symlink(file, &aside).expect("the link is made aside");
        fs::rename(&aside, &pace).expect("the link is moved into place");
    };
    pointed_at(&started);
    let _node = node_paced(home, &pace, &said);
    pointed_at(&one);
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains(kept),
        "the node never said it won't follow the file its link came to name: {told}"
    );

    pointed_at(&other);
    let told = said_times(&said, kept, 2);
    assert_eq!(
        told.matches(kept).count(),
        2,
        "a refused link pointed at another file is said once more: {told}"
    );
}

// The file names a program the node runs to learn whether a call is on,
// so one others may write is taken no more than a links file is.
#[test]
fn a_pace_file_others_may_write_is_not_read_again_as_the_node_runs() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let _node = node_paced(home, &pace, &said);

    pace_written_as(&pace, r#"{"bytesPerMinute": 3000000}"#, 0o666);
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains("its group or anyone may write it") && told.contains(kept),
        "the node never refused a pace others may write: {told}"
    );
    assert!(
        !told.contains(CHANGED),
        "the node took a pace others may write: {told}"
    );
    // #954's judge (F56): the line named the mode, which invites
    // setting it where the file lies, and said a start may take it.
    assert!(
        told.contains("and a node would not start with it; write it anew and move it into place"),
        "the node never said how such a file is put right: {told}"
    );
}

// Round judge-20261205T052054061-000054 (F9): the refused files
// named no program, so a node that told its pace of one before
// judging the file, and ran what it named, failed nothing.
#[test]
fn a_refused_pace_files_program_is_never_run() {
    let (home, far) = (
        tempfile::tempdir().expect("a home"),
        tempfile::tempdir().expect("tern's home"),
    );
    let (home, far) = (home.path(), far.path());
    record_in(home, QUEST);
    let (first, planted) = (home.join("asked-first"), home.join("asked-planted"));
    let pace = home.join("pace.json");
    paced_with(&pace, 6_000_000, &call_saying(home, "first", &first));
    let (_tern, way) = tern_beside(home, far);
    let said = home.join("said");
    let _node = kestrel_paced(home, &pace, &way, &said);

    let call = call_saying(home, "planted", &planted);
    pace_written_as(
        &pace,
        &format!(
            r#"{{"bytesPerMinute": 3000000, "call": ["{}"]}}"#,
            call.display()
        ),
        0o666,
    );
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains(kept),
        "the node never refused a pace others may write: {told}"
    );
    shared_with_tern(home, QUEST, &said);
    assert!(
        first.exists(),
        "the file went with the person never asked after as the pace last read says"
    );
    assert!(
        !planted.exists(),
        "the node ran the program a file it refused names"
    );
}

// Round judge-20261205T032137885-000038: a file the reads of a
// running node refuse was said once, seconds in, and never again, so
// a rate lowered in it later changed nothing and said nothing. A
// start then took such a file; it no longer does, so the file is
// made one others may write once the node runs.
#[test]
fn a_pace_file_refused_as_the_node_runs_is_said_again_once_written_again() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let _node = node_paced(home, &pace, &said);
    pace_written_as(&pace, r#"{"bytesPerMinute": 6000000}"#, 0o666);
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains(kept),
        "the node never said it won't follow a file others may write: {told}"
    );

    pace_written_as(&pace, r#"{"bytesPerMinute": 3000000}"#, 0o666);
    let told = said_times(&said, kept, 2);
    assert_eq!(
        told.matches(kept).count(),
        2,
        "a file refused, then written again, is said once more: {told}"
    );
    assert!(
        !told.contains(CHANGED),
        "the node took a pace others may write: {told}"
    );
}

// The same round: once a refusal was said, a file put right said
// nothing unless its settings changed too, so the last word stayed
// that it couldn't be taken.
#[test]
fn a_pace_file_put_right_is_said_to_be_taken_again() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let _node = node_paced(home, &pace, &said);
    fs::set_permissions(&pace, fs::Permissions::from_mode(0o666)).expect("its mode set");
    let kept = "shares keep the pace last read";
    let told = said_with(&said, kept);
    assert!(
        told.contains(kept),
        "the node never refused a pace others may write: {told}"
    );

    // Written anew and moved into place, as the refusal says to: a
    // mode put right where the file lies leaves it open to whoever
    // had it open to write.
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let again = "is taken as this node's pace again";
    let told = said_with(&said, again);
    assert!(
        told.contains(again),
        "the node never said it follows the file again: {told}"
    );
}

// The same round: a file that changed only how the person is asked
// after was said as a change of rates, the old numbers over again.
#[test]
fn a_pace_file_that_changes_only_how_the_person_is_asked_after_says_the_rates_stand() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    pace_written(&pace, r#"{"bytesPerMinute": 6000000}"#);
    let _node = node_paced(home, &pace, &said);

    pace_written(&pace, r#"{"bytesPerMinute": 6000000, "afterSeconds": 60}"#);
    let stand = "still go at most 6000000 bytes a minute while the person is at the machine \
                 and unpaced while away";
    let told = said_with(&said, stand);
    assert!(
        told.contains(stand),
        "the node never said its rates stand as the way it asks changed: {told}"
    );
}

// Where the settings are built, the file a node is given is a link to
// one that never changes, and a change is the link pointed at another:
// a node that found the file once and read that from then on would
// follow the old one for good.
#[test]
fn a_pace_file_that_is_a_link_pointed_elsewhere_is_read_where_it_then_points() {
    let home = tempfile::tempdir().expect("a home");
    let home = home.path();
    let (pace, said) = (home.join("pace.json"), home.join("said"));
    let (one, other) = (home.join("one.json"), home.join("other.json"));
    pace_written(&one, r#"{"bytesPerMinute": 6000000}"#);
    pace_written(&other, r#"{"bytesPerMinute": 3000000}"#);
    std::os::unix::fs::symlink(&one, &pace).expect("the link is made");
    let _node = node_paced(home, &pace, &said);

    let aside = home.join("pace.aside");
    std::os::unix::fs::symlink(&other, &aside).expect("the link is made aside");
    fs::rename(&aside, &pace).expect("the link is moved into place");
    let told = said_with(&said, CHANGED);
    assert!(
        told.contains(CHANGED),
        "the node never read the file its link came to point at: {told}"
    );
}

/// A quest whose README is past what a slow pace lets go in an hour.
const HEAVY: &str = "QEST-20261205-PACED3";

// Round judge-20261205T040128380-000042 (F3): nothing failed if a
// pace told again let go of what was owed, so a rate lowered sent the
// next file at once, as though nothing had gone at the rate before.
#[test]
fn what_was_sent_before_a_pace_is_lowered_is_still_owed_after_it() {
    let (home, far) = (
        tempfile::tempdir().expect("a home"),
        tempfile::tempdir().expect("tern's home"),
    );
    let (home, far) = (home.path(), far.path());
    // Six thousand bytes at six hundred a minute: what follows them
    // waits ten minutes, and at six a minute most of a day.
    record_of(home, HEAVY, &"paced ".repeat(1000));
    record_in(home, LATER);
    let mark = home.join("mark");
    fs::write(&mark, "").expect("the mark is made");
    let paced = |here: u64| {
        format!(
            r#"{{"bytesPerMinute": {here}, "mark": "{}"}}"#,
            mark.display()
        )
    };
    let pace = home.join("pace.json");
    pace_written(&pace, &paced(600));
    let (_tern, way) = tern_beside(home, far);
    let said = home.join("said");
    let mut node = kestrel_paced(home, &pace, &way, &said);
    shared_with_tern(home, HEAVY, &said);

    pace_written(&pace, &paced(6));
    let lowered = "go at most 6 bytes a minute while the person is at the machine";
    let told = said_with(&said, lowered);
    assert!(
        told.contains(lowered),
        "the node never said the pace its file was lowered to: {told}"
    );
    // A file that waits on nothing lands in a moment, and at six
    // bytes a minute what is owed is owed for most of a day. The
    // share fails for any fault, so it is held to this one: tern has
    // taken the quest up and lacks its file, and the node still runs.
    let shared = share_with_tern(home, LATER, 30);
    let found = String::from_utf8_lossy(&shared.stdout);
    let reached: serde_json::Value = found
        .lines()
        .last()
        .and_then(|line| serde_json::from_str(line).ok())
        .unwrap_or_default();
    assert_eq!(
        (&reached["reason"], &reached["lacking"]),
        (
            &serde_json::json!("behind"),
            &serde_json::json!(["record/README.md"])
        ),
        "the file after a rate was lowered waits behind what is owed, and nothing else \
         keeps it: {found}, the node saying {}",
        fs::read_to_string(&said).unwrap_or_default()
    );
    assert!(
        node.0
            .try_wait()
            .expect("the node is asked after")
            .is_none(),
        "the node ended as its pace was lowered"
    );
}

// Round judge-20261205T032137885-000038: nothing failed if the rates a
// file changed to were said and never reached the allowance its links
// send by. A file asked after the change waits on what went before it
// only at the new rate; one already told its wait keeps it.
#[test]
fn a_file_asked_after_a_pace_is_raised_waits_on_what_went_before_at_the_new_rate() {
    let (home, far) = (
        tempfile::tempdir().expect("a home"),
        tempfile::tempdir().expect("tern's home"),
    );
    let (home, far) = (home.path(), far.path());
    // Six thousand bytes at sixty a minute: what follows them waits a
    // hundred minutes.
    record_of(home, HEAVY, &"paced ".repeat(1000));
    record_in(home, LATER);
    // The person is there, so the rate that applies is theirs.
    let mark = home.join("mark");
    fs::write(&mark, "").expect("the mark is made");
    let paced = |here: u64| {
        format!(
            r#"{{"bytesPerMinute": {here}, "mark": "{}"}}"#,
            mark.display()
        )
    };
    let pace = home.join("pace.json");
    pace_written(&pace, &paced(60));
    let (_tern, way) = tern_beside(home, far);
    let said = home.join("said");
    let _node = kestrel_paced(home, &pace, &way, &said);
    // The first file waits on nothing sent before it.
    shared_with_tern(home, HEAVY, &said);

    pace_written(&pace, &paced(3_000_000));
    let told = said_with(&said, CHANGED);
    assert!(
        told.contains(CHANGED),
        "the node never said the pace its file changed to: {told}"
    );
    // At the rate before, this file is owed its hundred minutes, and
    // the share gives up long before.
    shared_with_tern(home, LATER, &said);
}

/// Opens the pipe `pipe` to write once something has it open to read,
/// looked at again for no longer than [`PATIENCE`]. While what it
/// hands back is held and nothing is written, that reader hears
/// nothing and no end.
fn read_by_another(pipe: &Path) -> rustix::fd::OwnedFd {
    use rustix::fs::{Mode, OFlags};
    let deadline = Instant::now() + PATIENCE;
    loop {
        // A pipe nothing reads can't be opened to write without
        // waiting.
        let opened = rustix::fs::open(
            pipe,
            OFlags::WRONLY | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        );
        if let Ok(opened) = opened {
            return opened;
        }
        assert!(Instant::now() < deadline, "nothing ever read the pipe");
        std::thread::sleep(Duration::from_millis(20));
    }
}

// The same round: a pace told again waited for the link asking after
// the person, so where that ask never came back, as one reading a
// record on a disk that hangs doesn't, no change to the file reached
// the node again, and nothing said so.
#[test]
fn a_pace_changed_while_word_of_the_person_never_comes_still_takes_hold() {
    let (home, far) = (
        tempfile::tempdir().expect("a home"),
        tempfile::tempdir().expect("tern's home"),
    );
    let (home, far) = (home.path(), far.path());
    record_in(home, QUEST);
    record_in(home, LATER);
    // A record of the person's minutes that is a pipe nobody writes:
    // the read of it never comes back.
    let seen = home.join("seen");
    let piped = Command::new("mkfifo")
        .arg(&seen)
        .status()
        .expect("mkfifo runs");
    assert!(piped.success(), "the pipe is made");
    let pace = home.join("pace.json");
    pace_written(
        &pace,
        &format!(
            r#"{{"bytesPerMinute": 6000000, "seen": "{}"}}"#,
            seen.display()
        ),
    );
    let (_tern, way) = tern_beside(home, far);
    let said = home.join("said");
    let _node = kestrel_paced(home, &pace, &way, &said);
    // The share is left waiting on tern, which holds the quest only
    // once the link gives up on its ask.
    let _sharing = Running(
        mycelium(
            home,
            &["share", QUEST, "--to", "tern", "--wait", "--within", "30"],
        )
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("mycelium runs"),
    );
    let _unanswered = read_by_another(&seen);

    let asked = home.join("asked");
    paced_with(&pace, 3_000_000, &call_saying(home, "call", &asked));
    let told = said_with(&said, CHANGED);
    assert!(
        told.contains(CHANGED),
        "the node never took a pace changed while a link's ask was out: {told}"
    );
    // The way that never answers no longer stands between a file and
    // the way the file now names. This file goes behind the one whose
    // ask never came back, which its link gives up on only after a
    // quarter of a minute, so it is given longer.
    shared_with_tern_within(home, LATER, &said, 90);
    assert!(
        asked.exists(),
        "the person was never asked after the way the file came to name"
    );
}

// The pace is one for every link of the node, given to each as it is
// made: a link made before the file changed must send by what the file
// says now, asking after the person the way it now names.
#[test]
fn a_link_kept_since_before_its_nodes_pace_changed_sends_files_by_the_new_one() {
    let (home, far) = (
        tempfile::tempdir().expect("a home"),
        tempfile::tempdir().expect("tern's home"),
    );
    let (home, far) = (home.path(), far.path());
    record_in(home, QUEST);
    record_in(home, LATER);
    let (first, second) = (home.join("asked-first"), home.join("asked-second"));
    let pace = home.join("pace.json");
    paced_with(&pace, 6_000_000, &call_saying(home, "first", &first));
    let (_tern, way) = tern_beside(home, far);
    let said = home.join("said");
    let _node = kestrel_paced(home, &pace, &way, &said);
    shared_with_tern(home, QUEST, &said);
    assert!(
        first.exists(),
        "the link to tern sent a file with the pace never asked how long it waits"
    );

    paced_with(&pace, 3_000_000, &call_saying(home, "second", &second));
    let told = said_with(&said, CHANGED);
    assert!(
        told.contains(CHANGED),
        "the node never said the pace its file changed to: {told}"
    );
    // The program named before is asked no more from here on, so what
    // it left is taken away to show it.
    fs::remove_file(&first).expect("what the first program left is taken away");
    shared_with_tern(home, LATER, &said);
    assert!(
        second.exists(),
        "the link kept asking after the person as the file said before it changed"
    );
    assert!(
        !first.exists(),
        "the program the file named before it changed was asked again"
    );
}
