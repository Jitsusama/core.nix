//! One hold of a machine follows a newly laid harness first: the
//! node names the first that asks its start at once, and answers
//! every other hold that the lay is waiting, until the first's
//! session is present from a program begun since; where the first
//! ends without that, the rest are told the lay stopped and run on
//! as they are, until a harness is laid anew.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::super::super::{Holdings, Shared};
use super::super::presence;
use super::super::reads::{client_of, client_with, worker_below};
use super::launched::AS_THE_NODE_BEGINS;
use crate::hold::outcome::unstarted::{Failed, Unstarted};
use crate::node::tests::{P4242, P4343, P4444};
use crate::store::memory::Memory;

mod said;

/// The hold this process first runs in, and the one beside it.
const FIRST: &str = "5e551011";
const SECOND: &str = "b0b0d1ce";

/// Has the link `dir`'s machine starts its sessions under name the
/// harness `named` in its store, as a lay moves it.
fn lays(dir: &Path, named: &str) {
    let link = dir.join("profiles").join(crate::take::harness::NAME);
    let _ = fs::remove_file(&link);
    std::os::unix::fs::symlink(dir.join("store").join(named), link).expect("the harness is laid");
}

/// Says, in `dir`'s stand-in for `/proc`, that this process runs
/// below `program` and started `ticks` after the machine did.
fn below(dir: &Path, program: u32, ticks: u64) {
    let pid = std::process::id();
    let its = dir.join("proc").join(pid.to_string());
    fs::write(its.join("status"), format!("Name:\tpi\nPPid:\t{program}\n"))
        .expect("its status is written");
    let zeros = "0 ".repeat(17);
    fs::write(
        its.join("stat"),
        format!("{pid} (pi) S 1 {zeros}{ticks} 0 0\n"),
    )
    .expect("when it started is written");
}

/// A machine laid under `dir` whose node said the agent fence of both
/// its holds, each begun as a node begins one, its sessions starting
/// under a harness laid as `one`; this process runs below the first
/// hold's program.
fn machine(dir: &Path) -> Shared<Memory> {
    let mut machine = worker_below(dir, Some("\"fence\""), Some(P4242));
    let file = machine.held.join(format!("{SECOND}.fenced"));
    fs::write(&file, "\"fence\"").expect("its fence is said");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600))
        .expect("its fence is the node's alone to write");
    // This process stands for the holder of each hold, so its words
    // name both.
    let mut words: Vec<&str> = AS_THE_NODE_BEGINS.to_vec();
    words.splice(4..4, ["--id", SECOND]);
    let line: String = words.iter().flat_map(|word| [*word, "\0"]).collect();
    let pid = std::process::id().to_string();
    fs::write(dir.join("proc").join(pid).join("cmdline"), line)
        .expect("the holder's words are written");
    fs::create_dir_all(dir.join("profiles")).expect("the folder of profiles");
    fs::create_dir_all(dir.join("store")).expect("the store");
    machine.builds.harness.profiles = dir.join("profiles");
    machine.builds.store = dir.join("store");
    lays(dir, "one");
    machine
}

/// What `machine`'s node answers this process as it names its hold's
/// start at once, pi reopening `session`.
fn follows(machine: &Shared<Memory>, session: &str) -> Value {
    let ask = json!({"AgainOwn": {"command": ["pi", "--session", session], "at_once": true}});
    client_of(machine).ask(&ask)
}

/// Whether anything is written for the hold `id` to start with.
fn named(held: &Path, id: &str) -> bool {
    ["again", "wake"]
        .iter()
        .any(|file| held.join(format!("{id}.{file}")).exists())
}

/// The record of the hold `id` in `held`, where it lies.
fn record(held: &Path, id: &str) -> PathBuf {
    held.join(format!("{id}.json"))
}

/// Has the holder of `id` in `held` run `program` now, as it does
/// once the program before it has quit.
fn begins(held: &Path, id: &str, program: u32) {
    let file = record(held, id);
    let mut keeps: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    keeps["pid"] = json!(program);
    fs::write(file, keeps.to_string()).expect("its record is written");
}

/// Ends the hold `id` in `held`, as its holder leaves nothing of it.
fn ends(held: &Path, id: &str) {
    fs::remove_file(record(held, id)).expect("its record goes");
    fs::remove_file(held.join(format!("{id}.sock"))).expect("its socket goes");
}

/// What the holder of `id` keeps where a start of the command named
/// for it failed and it started the command it held before.
fn tried(id: &str) -> Unstarted {
    use crate::hold::outcome::unstarted::{AsHeld, Named};
    Unstarted {
        id: id.to_owned(),
        at: jiff::Timestamp::now().to_string(),
        named: Some(Named::Again),
        program: "pi".to_owned(),
        words: 3,
        error: "No such file or directory (os error 2)".to_owned(),
        errno: Some(2),
        failed: Failed::Program,
        build: None,
        as_held: Some(AsHeld::Started),
    }
}

/// Has a holder keep `tried` in `held` as what failed now, as one
/// that falls back does.
fn falls_back(held: &Path, tried: &Unstarted) {
    let now = Unstarted {
        at: jiff::Timestamp::now().to_string(),
        ..tried.clone()
    };
    crate::hold::outcome::unstarted::keep(held, &now).expect("what its holder tried is kept");
}

/// What `machine`'s node answers this process as it says the first
/// hold's session present on a connection among `holdings`: asked
/// until it is taken, since the node takes up the close of the
/// connection that said it before in its own time.
fn present(machine: &Shared<Memory>, holdings: &Holdings) -> Value {
    let said = json!({"Presence": {"presence": presence("01a2-ab", "7WRKR1")}});
    let asked = std::time::Instant::now();
    loop {
        let answered = client_with(machine, holdings).ask(&said);
        let over = asked.elapsed() > std::time::Duration::from_secs(30);
        if answered["Ok"].is_string() || over {
            return answered;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// The first hold follows the harness laid in `dir` and is named its
/// start, and the second, which this process then runs below, is
/// answered that the lay is waiting and is named none.
fn the_first_goes_and_the_second_waits(machine: &Shared<Memory>, dir: &Path) {
    let went = follows(machine, "01a2-ab");
    assert_eq!(went["Ok"]["Named"]["held"], FIRST, "the first goes: {went}");
    below(dir, P4343, 500);
    let waits = follows(machine, "01b2");
    assert_eq!(waits["lay"], "waiting", "the second waits: {waits}");
    assert!(
        waits["Err"].as_str().is_some_and(|why| why.contains(FIRST)),
        "and is told which hold went: {waits}"
    );
    assert!(
        !named(&machine.held, SECOND),
        "nothing is written for it to start with"
    );
}

/// The first hold ends with no session present from it, and the
/// second, asking again, is told the lay stopped: what it was told.
fn the_first_ends_and_the_lay_stops(machine: &Shared<Memory>) -> Value {
    ends(&machine.held, FIRST);
    let stopped = follows(machine, "01b2");
    assert_eq!(stopped["lay"], "stopped", "the lay stopped: {stopped}");
    stopped
}

// Every session of a cloud machine sees a harness laid within the
// same minutes and quits to follow it. A harness that starts nothing
// then leaves the machine no session to say so. One goes, and the
// rest wait on what becomes of it: its session present from a program
// begun since, and nothing its old program says.
#[tokio::test]
async fn the_second_hold_to_follow_a_laid_harness_waits_until_the_first_is_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        the_first_goes_and_the_second_waits(&machine, &dir);

        // The first's old program is present still: it has not quit.
        // Both programs' connections are one node's, so the second
        // takes the session over from the first.
        let holdings = Holdings::default();
        below(&dir, P4242, 500);
        let old = present(&machine, &holdings);
        assert_eq!(old, json!({"Ok": "Present"}), "its old program says it");
        below(&dir, P4343, 500);
        let waits = follows(&machine, "01b2");
        assert_eq!(
            waits["lay"], "waiting",
            "its old program proves nothing: {waits}"
        );

        // Its holder starts what it named, and that program's session
        // is present.
        begins(&machine.held, FIRST, P4444);
        below(&dir, P4444, 900);
        let back = present(&machine, &holdings);
        assert_eq!(back, json!({"Ok": "Present"}), "its new program says it");

        below(&dir, P4343, 900);
        let goes = follows(&machine, "01b2");
        assert_eq!(
            goes["Ok"]["Named"]["held"], SECOND,
            "the second follows: {goes}"
        );
        assert!(named(&machine.held, SECOND), "and is named its start");
    })
    .await
    .expect("the worker's run");
}

// A first that never comes back says the harness may start nothing,
// so no other hold is sent after it: each is told once that the lay
// stopped, by a mark its harness reads, and runs on as it is.
#[tokio::test]
async fn where_the_first_hold_ends_unpresented_the_rest_are_told_the_lay_stopped_and_run_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        the_first_goes_and_the_second_waits(&machine, &dir);
        let stopped = the_first_ends_and_the_lay_stops(&machine);
        let why = stopped["Err"].as_str().unwrap_or_default();
        assert!(
            why.contains(FIRST) && why.contains("the hold ended"),
            "it says which hold went and what became of it: {stopped}"
        );
        assert!(
            why.len() <= 240,
            "in a line a session reads whole: {} bytes",
            why.len()
        );
        assert!(!named(&machine.held, SECOND), "and it runs on as it is");
    })
    .await
    .expect("the worker's run");
}

// What stopped was that harness. One laid after it has started
// nothing yet, so the next hold to ask goes first on it.
#[tokio::test]
async fn a_lay_that_stopped_is_followed_again_once_a_harness_is_laid_anew() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        the_first_goes_and_the_second_waits(&machine, &dir);
        the_first_ends_and_the_lay_stops(&machine);

        lays(&dir, "two");
        let goes = follows(&machine, "01b2");
        assert_eq!(
            goes["Ok"]["Named"]["held"], SECOND,
            "it goes first on it: {goes}"
        );
    })
    .await
    .expect("the worker's run");
}

/// The first hold of `machine` follows the harness laid in `dir` and
/// its program ends at once, its holder starting nothing else and
/// keeping `how` (`code` or `signal`) as `number`: the second is told
/// the lay stopped, and this is why, in a line a session reads whole.
fn the_first_ends_at_its_start(
    machine: &Shared<Memory>,
    dir: &Path,
    how: &str,
    number: i32,
) -> String {
    the_first_goes_and_the_second_waits(machine, dir);
    let now = jiff::Timestamp::now().to_string();
    let mut outcome = json!({"id": FIRST, "command": ["pi"], "since": now, "at": now});
    outcome[how] = json!(number);
    fs::write(
        machine.held.join(format!("{FIRST}.ended")),
        outcome.to_string(),
    )
    .expect("how it ended is kept");
    let stopped = the_first_ends_and_the_lay_stops(machine);
    assert!(
        !named(&machine.held, SECOND),
        "the second runs on as it is: {stopped}"
    );
    let why = stopped["Err"].as_str().unwrap_or_default().to_owned();
    assert!(why.len() <= 240, "{} bytes: {why}", why.len());
    why
}

// A launcher that starts and can't run what it names exits 126 inside
// its first second, and its holder, with nothing else to start, ends
// the hold. No session was ever present from it, so the lay stops at
// that one hold, and the rest read the code its holder kept.
#[tokio::test]
async fn a_first_whose_program_exits_126_at_its_start_stops_the_lay_and_says_the_code() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    let exits = move || the_first_ends_at_its_start(&machine, &dir, "code", 126);
    let why = (tokio::task::spawn_blocking(exits).await).expect("the worker's run");
    assert!(
        why.contains(FIRST) && why.ends_with("the hold ended, code 126"),
        "it says which hold went and the code it exited with: {why}"
    );
}

// One killed at its start exited with no code: the signal is said.
#[tokio::test]
async fn a_first_whose_program_is_killed_at_its_start_stops_the_lay_and_says_the_signal() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    let killed = move || the_first_ends_at_its_start(&machine, &dir, "signal", 9);
    let why = (tokio::task::spawn_blocking(killed).await).expect("the worker's run");
    assert!(
        why.contains(FIRST) && why.ends_with("the hold ended, signal 9"),
        "it says which hold went and the signal that ended it: {why}"
    );
}

// A session whose quit failed takes its naming back and runs on
// (`UnnameOwn`): it went nowhere, so nothing waits on it.
#[tokio::test]
async fn a_first_hold_that_takes_its_naming_back_leaves_the_next_to_go_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        the_first_goes_and_the_second_waits(&machine, &dir);
        below(&dir, P4242, 500);
        let taken = client_of(&machine).ask(&json!({"UnnameOwn": {}}));
        assert_eq!(taken["Ok"]["Unnamed"]["held"], FIRST, "it stays: {taken}");

        below(&dir, P4343, 500);
        let goes = follows(&machine, "01b2");
        assert_eq!(
            goes["Ok"]["Named"]["held"], SECOND,
            "the next goes first: {goes}"
        );
    })
    .await
    .expect("the worker's run");
}

/// The first hold follows the harness laid in `dir`, its holder
/// can't start what it named and starts the command it held before,
/// and that program's session is present on a connection among
/// `holdings`: the second is answered that the lay stopped, and why,
/// which is what it was told. `tried` is what the holder kept.
fn the_first_falls_back_and_the_lay_stops(
    machine: &Shared<Memory>,
    dir: &Path,
    holdings: &Holdings,
    tried: &Unstarted,
) -> Value {
    the_first_goes_and_the_second_waits(machine, dir);
    falls_back(&machine.held, tried);
    begins(&machine.held, FIRST, P4444);
    below(dir, P4444, 900);
    let present = present(machine, holdings);
    assert_eq!(
        present,
        json!({"Ok": "Present"}),
        "the program it fell back to says it"
    );

    below(dir, P4343, 900);
    let stopped = follows(machine, "01b2");
    assert_eq!(stopped["lay"], "stopped", "the lay stopped: {stopped}");
    let why = stopped["Err"].as_str().unwrap_or_default();
    assert!(
        why.contains(FIRST) && why.contains("its program didn't start"),
        "it says which hold went and what became of it: {stopped}"
    );
    assert!(!named(&machine.held, SECOND), "and it runs on as it is");
    stopped
}

// What a holder keeps of a start that failed holds the system's
// error, which names the folder where the folder is what failed: a
// word of the session that asked for it. The refusal goes to every
// other hold of the machine, so it says the node's own words and
// the system's number, and nothing the holder kept in words.
#[tokio::test]
async fn a_lay_stopped_by_a_failed_start_tells_other_holds_no_word_its_holder_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let in_its_folder = Unstarted {
            error: "Permission denied (os error 13): /srv/asked-of-one".to_owned(),
            errno: Some(13),
            failed: Failed::Folder,
            ..tried(FIRST)
        };
        let holdings = Holdings::default();
        let stopped =
            the_first_falls_back_and_the_lay_stops(&machine, &dir, &holdings, &in_its_folder);
        let why = stopped["Err"].as_str().unwrap_or_default();
        assert!(
            why.ends_with("its program didn't start (os error 13)"),
            "the node's words and the system's number: {stopped}"
        );
        for kept in ["asked-of-one", "/srv", "Permission denied"] {
            assert!(!why.contains(kept), "no word its holder kept: {stopped}");
        }

        // On the next harness laid it goes first again, and its
        // holder keeps no number this time: none is said.
        lays(&dir, "two");
        below(&dir, P4444, 1300);
        let went = follows(&machine, "01a2-ab");
        assert_eq!(went["Ok"]["Named"]["held"], FIRST, "it goes anew: {went}");
        let unnumbered = Unstarted {
            errno: None,
            ..in_its_folder
        };
        falls_back(&machine.held, &unnumbered);
        below(&dir, P4343, 1300);
        let stopped = follows(&machine, "01b2");
        let why = stopped["Err"].as_str().unwrap_or_default();
        assert!(
            why.ends_with("its program didn't start"),
            "the node's words alone: {stopped}"
        );
    })
    .await
    .expect("the worker's run");
}

// A holder that can't start the command named for its hold falls
// back to the one it held, and that program's session is present
// within seconds. It says nothing of the start that was named:
// counted as the first's coming back, every other hold would be
// named the same start, to fail the same way, and the first, on the
// harness it ran before, would ask again.
#[tokio::test]
async fn a_first_hold_whose_named_start_failed_isnt_back_though_its_session_is_present() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let holdings = Holdings::default();
        the_first_falls_back_and_the_lay_stops(&machine, &dir, &holdings, &tried(FIRST));

        // Present again from the program it fell back to, it is no
        // more back than before: the second and the first itself are
        // told the lay stopped.
        below(&dir, P4444, 900);
        let present = present(&machine, &holdings);
        assert_eq!(present, json!({"Ok": "Present"}), "it says it again");
        let again = follows(&machine, "01a2-ab");
        assert_eq!(again["lay"], "stopped", "the first asks no more: {again}");
        below(&dir, P4343, 900);
        let stopped = follows(&machine, "01b2");
        assert_eq!(stopped["lay"], "stopped", "the lay stopped: {stopped}");
    })
    .await
    .expect("the worker's run");
}

// A holder takes away what it kept of a start that failed once a
// start named for its hold succeeds. A session present from that
// program is one the laid harness started after all.
#[tokio::test]
async fn a_first_hold_whose_start_failed_is_back_once_a_start_named_for_it_succeeds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let holdings = Holdings::default();
        the_first_falls_back_and_the_lay_stops(&machine, &dir, &holdings, &tried(FIRST));

        crate::hold::outcome::unstarted::forget(&machine.held, FIRST);
        begins(&machine.held, FIRST, P4242);
        below(&dir, P4242, 1300);
        let present = present(&machine, &holdings);
        assert_eq!(
            present,
            json!({"Ok": "Present"}),
            "the program named for it says it"
        );

        below(&dir, P4343, 1300);
        let goes = follows(&machine, "01b2");
        assert_eq!(
            goes["Ok"]["Named"]["held"], SECOND,
            "the second follows: {goes}"
        );
    })
    .await
    .expect("the worker's run");
}

// A harness in the node's store is one root took once, an older one
// among them: the node alone starts a session on one, where the one
// laid didn't come back. A session that named one for itself would
// choose the harness it is fenced by.
#[tokio::test]
async fn a_session_names_no_harness_in_its_nodes_store_for_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let older = dir.join("store").join("older");
        fs::create_dir(&older).expect("an older harness");
        let linked = dir.join("linked");
        std::os::unix::fs::symlink(&older, &linked).expect("a link to it");
        for tree in [&older, &linked] {
            let ask = json!({"AgainOwn": {"at_once": true, "command":
                ["pi", "--session", "01a2-ab", "--harness-tree", tree]}});
            let said = client_of(&machine).ask(&ask);
            assert!(
                said["Err"].is_string(),
                "{} is named none: {said}",
                tree.display()
            );
            assert!(
                said.get("lay").is_none(),
                "and the lay is as it was: {said}"
            );
            assert!(!named(&machine.held, FIRST), "nothing is written for it");
        }
    })
    .await
    .expect("the worker's run");
}
