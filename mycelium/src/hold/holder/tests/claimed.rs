//! A parked hold under its node's claim. A node that is to pack a
//! session where it lies, with no program started, lays a mark
//! beside the hold's record, `<id>.claimed`, and packs only once the
//! holder has answered the mark in its record, so it has to know
//! that the holder starts nothing from then until the mark goes.
//!
//! These hold a holder to that: it says from its first record that
//! it honours such a mark; parked, it answers one whose claimer
//! runs, and never while its program runs or is starting; under the
//! mark a key, its wake file, a steer and its own pause each start
//! nothing, what came is kept and its windows are told; once the
//! mark goes it acts once on what came, and stays parked where
//! nothing did; a mark whose claimer runs no more holds nothing
//! back, and one that can't be read holds.
//!
//! Each mark here is written as a node writes one, by hand, so the
//! cases hold the holder to the mark's shape and not to a writer's.
//! The calls a node lays, reads and lifts a mark by, and the wait
//! that answers one, are held in the files under `claimed`.

mod marked;
pub(super) mod waited;

use std::fs;
use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::super::super::named::next;
use super::super::super::{steers, wake, watch};
use super::{
    Given, Joined, PATIENCE, WINDOW, holding_in, holding_sh, listed_parked, resuming, socket,
    steer_lands, turnstile,
};

/// The id every hold of these cases is held as.
const ID: &str = "trial1";

/// What a window is told as a wake is kept under a claim, as these
/// cases look for it.
const KEPT_SAYS: &str = "Being moved to another machine";

/// What the log says of a mark whose claimer runs no more, as these
/// cases look for it.
const ENDED_SAYS: &str = "names a process that runs no more";

/// The mark a node lays beside the record of the hold in `dir`.
fn mark(dir: &Path) -> PathBuf {
    dir.join(format!("{ID}.claimed"))
}

/// This process and when it started, as the kernel counts it: a
/// claimer that runs for as long as its case does.
fn this_process() -> (u32, u64) {
    let pid = std::process::id();
    let started = crate::receptor::started_at(pid).expect("this system says when it started");
    (pid, started)
}

/// Lays `said` as the mark on the hold in `dir` as a node does,
/// staged and renamed.
fn lays_saying(dir: &Path, said: &Value) {
    let staged = dir.join(format!(".{ID}.claimed.tmp"));
    fs::write(&staged, said.to_string()).expect("the mark is staged");
    fs::rename(&staged, mark(dir)).expect("the mark is laid");
}

/// Lays the mark of the run `run` on the hold in `dir`, its
/// claimer the process `claimer`, named with when it started.
fn lays(dir: &Path, run: &str, claimer: (u32, u64)) {
    let (pid, started) = claimer;
    let said = json!({"carry": "c-1", "run": run, "pid": pid, "pid_started": started});
    lays_saying(dir, &said);
}

/// Takes the mark on the hold in `dir` away, as its node does.
fn lifts(dir: &Path) {
    fs::remove_file(mark(dir)).expect("the mark is taken away");
}

/// What the record of the hold in `dir` says now; nothing where it
/// can't be read.
fn record(dir: &Path) -> Value {
    fs::read(dir.join(format!("{ID}.json")))
        .ok()
        .and_then(|said| serde_json::from_slice(&said).ok())
        .unwrap_or_default()
}

/// Waits until the record of the hold in `dir` says it is parked and
/// answers the claim of `run`, or none where `run` is none.
async fn answers(dir: &Path, changes: &mut mpsc::UnboundedReceiver<()>, run: Option<&str>) {
    let found = tokio::time::timeout(PATIENCE, async {
        loop {
            let said = record(dir);
            if said["parked"] == true && said["claimed"].as_str() == run {
                return;
            }
            changes.recv().await;
        }
    })
    .await;
    assert!(
        found.is_ok(),
        "wanted: a parked record whose `claimed` says {run:?}; it says {}",
        record(dir)
    );
}

/// Waits until the record of the hold in `dir` says `joined`
/// terminals are joined, answering what it says then.
async fn counts(dir: &Path, changes: &mut mpsc::UnboundedReceiver<()>, joined: u64) -> Value {
    let found = tokio::time::timeout(PATIENCE, async {
        loop {
            let said = record(dir);
            if said["joined"] == joined {
                return said;
            }
            changes.recv().await;
        }
    })
    .await;
    found.unwrap_or_else(|_| {
        panic!(
            "wanted: a record of {joined} joined; it says {}",
            record(dir)
        )
    })
}

/// Waits until the log has said `words` of the hold's claim,
/// answering each line that does.
async fn said_of_its_claim(words: &str) -> Vec<String> {
    let mut look = tokio::time::interval(Duration::from_millis(20));
    let found = tokio::time::timeout(PATIENCE, async {
        loop {
            let said = crate::lines::said_holding(words);
            if !said.is_empty() {
                return said;
            }
            look.tick().await;
        }
    })
    .await;
    found.unwrap_or_else(|_| {
        panic!(
            "wanted: the log to say {words:?}; it said {:?}",
            crate::lines::said()
        )
    })
}

/// Parks the shell `window` types into, and waits until its hold in
/// `dir` is listed as parked.
async fn parks(window: &mut Joined, dir: &Path, changes: &mut mpsc::UnboundedReceiver<()>) {
    window.types("exit 75\r").await;
    listed_parked(dir, changes, true).await;
}

/// Parks the shell `window` types into, lays the mark of the run
/// `run-1` on its hold in `dir`, its claimer this process, and waits
/// until the holder answers it.
async fn parks_claimed(window: &mut Joined, dir: &Path, changes: &mut mpsc::UnboundedReceiver<()>) {
    parks(window, dir, changes).await;
    lays(dir, "run-1", this_process());
    answers(dir, changes, Some("run-1")).await;
}

/// Asserts that the hold in `dir` stands parked, running nothing,
/// with `why` saying what was to start nothing.
fn stands_parked(dir: &Path, why: &str) {
    let said = record(dir);
    assert!(
        said["parked"] == true && said["pid"] == 0,
        "wanted: nothing started by {why} under the claim; its record says {said}"
    );
}

#[tokio::test]
async fn a_holder_says_from_its_first_record_that_it_honours_a_claim() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, _held, _holder) = holding_sh(root.path()).await;

    let said = record(&dir);

    assert_eq!(
        said["honours"],
        json!(["claimed"]),
        "wanted: the first record a holder writes to say it honours a claim: {said}"
    );
    assert!(
        said.get("claimed").is_none(),
        "wanted: no claim answered where none was laid: {said}"
    );
}

#[tokio::test]
async fn a_holder_answers_a_claim_only_while_its_program_is_parked() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    counts(&dir, &mut changes, 1).await;
    lays(&dir, "run-1", this_process());

    // Its record is written again under the mark while its program
    // runs, as a second window joins.
    let _second = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let running = counts(&dir, &mut changes, 2).await;
    assert!(
        running.get("claimed").is_none() && running.get("parked").is_none(),
        "wanted: no claim answered by a record written while its program runs: {running}"
    );

    parks(&mut window, &dir, &mut changes).await;
    answers(&dir, &mut changes, Some("run-1")).await;
}

#[tokio::test]
async fn a_key_under_a_claim_starts_nothing_until_the_mark_goes() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks_claimed(&mut window, &dir, &mut changes).await;

    window.types("x").await;
    window.sees(KEPT_SAYS).await;
    stands_parked(&dir, "a key");
    assert_eq!(
        record(&dir)["claimed"],
        "run-1",
        "wanted: the claim answered still, with the key kept"
    );

    lifts(&dir);
    let again = listed_parked(&dir, &mut changes, false).await;
    assert!(
        again.pid != 0,
        "wanted: the key kept under the claim to start it once the mark went: {again:?}"
    );
    assert!(
        record(&dir).get("claimed").is_none(),
        "wanted: no claim answered by a program that runs: {}",
        record(&dir)
    );
    // The key that was kept is the wake's, never the program's.
    window.types("echo again $((6 * 7))\r").await;
    window.sees("again 42").await;
}

#[tokio::test]
async fn a_wake_file_under_a_claim_is_left_where_it_is_and_starts_nothing() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks_claimed(&mut window, &dir, &mut changes).await;

    let waking = wake(&dir, &held.id);
    fs::write(&waking, b"{}").expect("the wake is written");
    window.sees(KEPT_SAYS).await;
    stands_parked(&dir, "its wake file");
    assert!(
        waking.exists(),
        "wanted: the wake file left where it is under the claim"
    );

    lifts(&dir);
    listed_parked(&dir, &mut changes, false).await;
    assert!(
        !waking.exists(),
        "wanted: the wake spent once it started the program, the mark gone"
    );
    window.types("echo woken $((6 * 7))\r").await;
    window.sees("woken 42").await;
}

// A mark may say more than a holder goes by, as when its node made
// the claim, which is saved for the program that settles the carry.
// A holder goes by the carry, the run and the claimer alone, so it
// answers such a mark and holds under it as under one that says no
// more, whichever build of the holder began the hold.
#[tokio::test]
async fn a_mark_that_says_when_its_claim_was_made_is_answered_and_holds() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks(&mut window, &dir, &mut changes).await;
    let (pid, started) = this_process();

    lays_saying(
        &dir,
        &json!({
            "carry": "c-1", "run": "run-1", "pid": pid, "pid_started": started,
            "at": "2026-12-18T15:59:58.123456789Z",
        }),
    );

    answers(&dir, &mut changes, Some("run-1")).await;
    fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
    window.sees(KEPT_SAYS).await;
    stands_parked(&dir, "its wake file");
}

// A node that gives a claim up names the command the hold starts
// with next and lifts the mark last (HTYFEI ec91b0b5), so the wake
// kept under the mark starts that command and never the one held.
#[tokio::test]
async fn a_command_named_under_a_claim_is_what_starts_once_the_mark_goes() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks_claimed(&mut window, &dir, &mut changes).await;

    let named = next(&dir, &held.id);
    fs::write(
        &named,
        r#"["sh","-c","echo named $((6 * 7)); read -r how; eval $how"]"#,
    )
    .expect("the command is named");
    fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
    window.sees(KEPT_SAYS).await;
    stands_parked(&dir, "its wake file");
    assert!(
        named.exists(),
        "wanted: the command named left unread while the claim holds"
    );

    lifts(&dir);
    window.sees("named 42").await;
    let started = listed_parked(&dir, &mut changes, false).await;
    assert_eq!(
        started.command[..2],
        ["sh", "-c"],
        "wanted: the record to say the command named, which is what started"
    );
    assert!(
        !named.exists(),
        "wanted: the command named taken once it was read for the start"
    );
}

#[tokio::test]
async fn a_steer_under_a_claim_starts_nothing_until_the_mark_goes() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let inbox = root.path().join("steer").join("ZJ62K2");
    fs::create_dir_all(&inbox).expect("the inbox is made");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let said = format!(
        r#"{{"inboxes":["{}"],"wakes":{{"acts":[],"talk":true,"resumeWithWords":true}}}}"#,
        inbox.display()
    );
    window
        .types(&format!(
            "printf '%s' '{said}' > \"$MYCELIUM_STEERS\"; exit 75\r"
        ))
        .await;
    listed_parked(&dir, &mut changes, true).await;
    assert!(
        steers(&dir, &held.id).exists(),
        "the program said where its steers land"
    );
    lays(&dir, "run-1", this_process());
    answers(&dir, &mut changes, Some("run-1")).await;

    steer_lands(&inbox, "1-a.json", r#"{"text":"are you there?"}"#);
    window.sees(KEPT_SAYS).await;
    stands_parked(&dir, "a steer");

    lifts(&dir);
    listed_parked(&dir, &mut changes, false).await;
    assert!(
        inbox.join("1-a.json").exists(),
        "wanted: the steer left for the program to take"
    );
    window.types("echo woken $((6 * 7))\r").await;
    window.sees("woken 42").await;
}

#[tokio::test]
async fn a_pause_that_ends_under_a_claim_starts_nothing_until_the_mark_goes() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    // Laid before its program goes, so the mark is answered as its
    // pause begins, however slowly this case runs beside it.
    lays(&dir, "run-1", this_process());
    window
        .types("echo \"$$ away\" > \"$MYCELIUM_GONE\"; exit 69\r")
        .await;
    window.sees("pi host is away").await;
    answers(&dir, &mut changes, Some("run-1")).await;

    // No key and no wake: its pause is up, and it would try again by
    // itself.
    window.sees(KEPT_SAYS).await;
    stands_parked(&dir, "its own pause");

    lifts(&dir);
    listed_parked(&dir, &mut changes, false).await;
    let said = crate::lines::said_holding(&format!("hold {ID}'s parked program"));
    assert_eq!(
        said.len(),
        1,
        "wanted: one line for the one start: {said:?}"
    );
    assert!(
        said[0].contains("starts again with nothing having woken it"),
        "wanted: the start said as one nothing woke: {said:?}"
    );
    window.types("echo back $((6 * 7))\r").await;
    window.sees("back 42").await;
}

#[tokio::test]
async fn a_mark_laid_as_a_program_starts_is_not_answered_and_the_program_runs() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let node = root.path().join("work.sock");
    let turns = turnstile(&node);
    turns.places.add_permits(1);
    let (dir, held, _holder) = holding_in(
        root.path(),
        Vec::new(),
        Given(Vec::new()),
        resuming(),
        Some(node),
    )
    .await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    assert_eq!(
        record(&dir)["honours"],
        json!(["claimed"]),
        "wanted: a holder that honours a claim, or no answer says nothing"
    );
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    window.sees("resumed-01a1-ab").await;
    parks(&mut window, &dir, &mut changes).await;

    // A word wakes it, and it waits its turn to start: parked in its
    // record still, and starting.
    fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
    let mut look = tokio::time::interval(Duration::from_millis(20));
    tokio::time::timeout(PATIENCE, async {
        while turns.asked.load(Ordering::SeqCst) < 2 {
            look.tick().await;
        }
    })
    .await
    .expect("woken, it asks its node for a turn");
    lays(&dir, "run-1", this_process());
    // Its record is written again under the mark as it waits.
    let _second = Joined::join(socket(&dir, &held.id), WINDOW, None);
    let waiting = counts(&dir, &mut changes, 2).await;
    assert!(
        waiting["parked"] == true && waiting.get("claimed").is_none(),
        "wanted: no claim answered by a holder that is starting: {waiting}"
    );

    turns.places.add_permits(1);
    let runs = listed_parked(&dir, &mut changes, false).await;
    assert!(
        runs.pid != 0,
        "wanted: its program to run under the mark: {runs:?}"
    );
    assert!(
        record(&dir).get("claimed").is_none(),
        "wanted: no claim answered by a program that runs: {}",
        record(&dir)
    );
}

#[tokio::test]
async fn a_hold_whose_mark_goes_acts_once_on_what_came_and_stays_parked_where_nothing_did() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks_claimed(&mut window, &dir, &mut changes).await;
    window.types("x").await;
    window.sees(KEPT_SAYS).await;
    lifts(&dir);
    listed_parked(&dir, &mut changes, false).await;

    // Parked again, the key that started it is spent: it answers a
    // second claim, which only a parked holder does.
    parks(&mut window, &dir, &mut changes).await;
    lays(&dir, "run-2", this_process());
    answers(&dir, &mut changes, Some("run-2")).await;

    // Nothing came under this one, so its going starts nothing: the
    // record says the answer gone and the program parked.
    lifts(&dir);
    answers(&dir, &mut changes, None).await;
    stands_parked(&dir, "a mark that went with nothing kept");

    // It is woken as any parked program from then.
    window.types("x").await;
    listed_parked(&dir, &mut changes, false).await;
    window.types("echo again $((6 * 7))\r").await;
    window.sees("again 42").await;
}

#[tokio::test]
async fn a_mark_whose_claimer_runs_no_more_is_not_answered_and_holds_nothing_back() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks(&mut window, &dir, &mut changes).await;

    // This process's number, started at another time: the claimer
    // went, and another process took its number.
    let (pid, started) = this_process();
    lays(&dir, "run-1", (pid, started + 1));
    let said = said_of_its_claim(ENDED_SAYS).await;
    assert!(
        said[0].contains(ID) && said[0].contains("run-1"),
        "wanted: the line to name its hold and the run: {said:?}"
    );
    assert!(
        record(&dir).get("claimed").is_none(),
        "wanted: no answer to a claimer that runs no more: {}",
        record(&dir)
    );

    window.types("x").await;
    listed_parked(&dir, &mut changes, false).await;
    window.types("echo again $((6 * 7))\r").await;
    window.sees("again 42").await;
    assert_eq!(
        crate::lines::said_holding(ENDED_SAYS).len(),
        1,
        "wanted: the mark said once, however often it was looked at"
    );
}

#[tokio::test]
async fn a_claimer_that_ends_after_its_answer_holds_back_no_wake_that_comes_then() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks(&mut window, &dir, &mut changes).await;
    let mut claimer = std::process::Command::new("sleep")
        .arg("1000")
        .spawn()
        .expect("a claimer runs");
    let started = crate::receptor::started_at(claimer.id()).expect("when the claimer started");
    lays(&dir, "run-1", (claimer.id(), started));
    answers(&dir, &mut changes, Some("run-1")).await;

    claimer.kill().expect("the claimer is ended");
    claimer.wait().expect("the claimer is waited on");
    window.types("x").await;

    let again = listed_parked(&dir, &mut changes, false).await;
    assert!(
        again.pid != 0,
        "wanted: the key to start it, its claimer gone: {again:?}"
    );
    let said = said_of_its_claim(ENDED_SAYS).await;
    assert_eq!(said.len(), 1, "wanted: the mark said once: {said:?}");
    assert!(
        mark(&dir).exists(),
        "wanted: the mark left for its node, which alone takes one away"
    );
}

#[tokio::test]
async fn a_mark_that_cant_be_read_is_not_answered_and_holds_all_the_same() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let (dir, held, _holder) = holding_sh(root.path()).await;
    let (_watching, mut changes) = watch(&dir).expect("the folder is watched");
    let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
    parks(&mut window, &dir, &mut changes).await;
    fs::write(mark(&dir), b"{\"carry\": \"c-1\", \"ru").expect("a mark cut short is laid");

    window.types("x").await;
    window.sees(KEPT_SAYS).await;
    stands_parked(&dir, "a key");
    assert!(
        record(&dir).get("claimed").is_none(),
        "wanted: no answer to a mark that names no run: {}",
        record(&dir)
    );

    lifts(&dir);
    listed_parked(&dir, &mut changes, false).await;
    window.types("echo again $((6 * 7))\r").await;
    window.sees("again 42").await;
}

#[tokio::test]
async fn a_holder_starting_takes_away_a_mark_left_from_before_it() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let dir = root.path().join("held");
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&dir)
        .expect("the folder of holds is made");
    lays(&dir, "run-0", this_process());

    let (dir, _held, _holder) = holding_sh(root.path()).await;

    assert!(
        !mark(&dir).exists(),
        "wanted: a mark laid before its record was written to be taken away"
    );
}
