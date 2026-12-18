//! A worker's parked session woken by its node for a line that lands: only
//! one that gives it a turn as its sender would judge at home, through the
//! wake of the hold the node's own mark names for it, six a minute with the
//! rest owed, and a line that landed before it parked as one that lands
//! after, unless the session ran on long enough since to have taken it.
//!
//! A line that lands is looked at away from the thread that took it,
//! and this thread's log holds only what this thread said. So a test
//! that reads the log has its node judge the sessions here, with
//! [`Shared::read_sessions`], once everything the look finds is laid;
//! every other reads the files a look leaves, once it has ended
//! ([`looked`]).

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use super::super::{NOW, message, presence, reads};
use super::kept::{parks, rests, said_as};
use super::{connects, says};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The record, the wake and the node's mark of hold 5e551011, where
/// session 05f6 runs, which goes by 3WRKR5.
pub(super) fn hold_of(shared: &Shared<Memory>) -> (PathBuf, PathBuf, PathBuf) {
    let held = &shared.held;
    (
        held.join("5e551011.json"),
        held.join("5e551011.wake"),
        held.join("5e551011.kept"),
    )
}

/// Waits until no look of the node's own, made away from this
/// thread, runs or is asked for.
pub(super) async fn looked(shared: &Shared<Memory>) {
    for _ in 0..10_000 {
        if !shared.rousing.looks() {
            return;
        }
        tokio::task::yield_now().await;
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("a look of the node's own never ended");
}

/// Lets a task the node left to a timer run, and the look it asks
/// end.
pub(super) async fn timed(shared: &Shared<Memory>) {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    looked(shared).await;
}

/// Has session 05f6 park in hold 5e551011 and its node keep it, the
/// look that asks ended.
pub(super) async fn parks_again(shared: &Shared<Memory>, holdings: &Holdings) {
    parks(shared, holdings, &hold_of(shared).0);
    looked(shared).await;
}

/// Skiff as a room whose session 05f6 parked in hold 5e551011 and is
/// kept by its node, as the node's last judgement of its sessions
/// read.
pub(super) async fn parked_worker_machine(dir: &Path) -> (Shared<Memory>, Holdings) {
    let shared = reads::worker_machine(dir, None);
    let holdings = Holdings::default();
    parks_again(&shared, &holdings).await;
    shared.read_sessions();
    (shared, holdings)
}

/// Keeps `line` in the machine's store, as one that landed. Answers its id.
pub(super) fn kept(shared: &Shared<Memory>, line: &Value) -> String {
    let id = line["id"].as_str().expect("a line's id").to_owned();
    let kept = shared.store.put_message(&id, line);
    assert!(matches!(kept, Ok(true)), "the line is kept: {kept:?}");
    id
}

/// Lands `line` on the machine: its store keeps it, its node reads it as
/// one that landed, and the look that asks has ended. Answers its id.
pub(super) async fn lands(shared: &Shared<Memory>, line: &Value) -> String {
    let id = kept(shared, line);
    shared.read_message(&id);
    looked(shared).await;
    id
}

/// Lands `line` on the machine from a thread no runtime runs on, so the
/// look it asks is made on that thread before it returns. Answers
/// the line's id, and how many lines the log of that thread holds
/// that say `what` and that id: a look made away from a test's
/// thread says nothing a test reads after.
pub(super) fn lands_alone(shared: &Shared<Memory>, line: &Value, what: &str) -> (String, usize) {
    let shared = shared.clone();
    let landing = std::thread::spawn({
        let (line, what) = (line.clone(), what.to_owned());
        move || {
            let id = kept(&shared, &line);
            shared.read_message(&id);
            let said = crate::lines::said();
            let says = |line: &&String| line.contains(&what) && line.contains(&id);
            let count = said.iter().filter(says).count();
            (id, count)
        }
    });
    landing.join().expect("the line lands")
}

/// A line 7WRKR1 sent `after` milliseconds past [`NOW`], to `to`,
/// saying `intent`.
pub(super) fn line(after: i64, to: &str, intent: &str) -> Value {
    message(NOW + after, &[to], intent)
}

/// The line the wake file at `wake` says it was written for, if one
/// stands.
pub(super) fn woken_for(wake: &Path) -> Option<String> {
    let said: Value = serde_json::from_slice(&fs::read(wake).ok()?).ok()?;
    Some(said["messageId"].as_str()?.to_owned())
}

/// Parks `count` more sessions on the machine, each in a hold of its own
/// that its node marked: session `07sN`, which goes by `HELDN`, N
/// in hexadecimal. Answers each one's wake file. The node reads them
/// as it next judges its sessions.
pub(super) fn more_parked(shared: &Shared<Memory>, count: usize) -> Vec<PathBuf> {
    (0..count)
        .map(|n| {
            let id = format!("c0de{n:04x}");
            let keeps = crate::hold::Held {
                id: id.clone(),
                command: vec!["pi".to_owned()],
                folder: shared.held.clone(),
                holder: std::process::id(),
                pid: 0,
                parked: true,
                since: "2026-11-28T06:00:00Z".to_owned(),
                joined: None,
                unjoined_since: None,
                windows: Vec::new(),
            };
            let record = serde_json::to_vec(&keeps).expect("a record");
            fs::write(shared.held.join(format!("{id}.json")), record).expect("its record");
            fs::write(shared.held.join(format!("{id}.sock")), "").expect("its socket");
            let wake = crate::hold::wake(&shared.held, &id);
            let session = format!("07s{n:x}");
            fs::write(wake.with_extension("kept"), &session).expect("the node's mark");
            let mut said = presence(&session, &format!("HELD{n:X}"));
            said["state"] = json!("parked");
            said["wake"] = json!(wake);
            said["owner"] = json!({"pid": std::process::id()});
            shared.store.start_here(&session, said, false);
            wake
        })
        .collect()
}

// A seat parked on a room slept through every line sent it: its park
// marker is its own account's and names no wake, so neither its
// sender nor a link could wake it, and a line a seat sends on its own
// room passes no link (packing a room, 6 December 2026). The room's
// node reads every line that lands, so it wakes the seat, and only
// for what gives it a turn: here a question or hold to the seat's
// own address, or an answer to a line it sent. News, a finding, a
// question to a group it is not in or to another seat, an answer to
// another's line and a line it sent itself wake nothing.
#[tokio::test]
async fn a_line_that_lands_wakes_the_parked_session_it_gives_a_turn_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let beside = more_parked(&shared, 1);
    shared.read_sessions();
    let mut others = line(1, "@OTHER1", "question");
    others["from"] = json!("OTHER1");
    let anothers = lands(&shared, &others).await;
    let mut answers_another = line(2, "@3WRKR5", "fyi");
    answers_another["re"] = json!(anothers);
    let mut its_own = line(3, "@3WRKR5", "question");
    its_own["from"] = json!("3WRKR5");
    let quiet = [
        line(4, "@3WRKR5", "fyi"),
        line(5, "@3WRKR5", "finding"),
        line(8, "#quest/kp0l6a", "question"),
        line(9, "@OTHER1", "hold"),
        answers_another,
        its_own.clone(),
    ];
    for said in &quiet {
        lands(&shared, said).await;
        shared.read_sessions();
        assert!(!wake.exists(), "{said} woke the seat");
    }

    let asked = lands(&shared, &line(10, "@3WRKR5", "question")).await;
    let woken: Option<Value> =
        (fs::read(&wake).ok()).and_then(|said| serde_json::from_slice(&said).ok());
    let woken = woken.expect("the seat is woken");
    assert_eq!(
        (&woken["session"], &woken["messageId"]),
        (&json!("05f6"), &json!(asked))
    );
    assert!(!beside[0].exists(), "a seat parked beside it was woken");

    // Its holder takes the wake file and starts it; parked again, a
    // hold put to it wakes it, and so does an answer to a line it
    // sent, whoever else that answer went to.
    fs::remove_file(&wake).expect("the wake is taken");
    parks_again(&shared, &holdings).await;
    let held = lands(&shared, &line(11, "@3WRKR5", "hold")).await;
    assert_eq!(woken_for(&wake), Some(held));
    fs::remove_file(&wake).expect("the wake is taken");
    parks_again(&shared, &holdings).await;
    let mut answer = line(12, "#all", "fyi");
    answer["re"] = its_own["id"].clone();
    let answered = lands(&shared, &answer).await;
    assert_eq!(woken_for(&wake), Some(answered));

    // A wake file that stands already is its holder's to take: it is
    // not written again, and the session is owed that line no more.
    fs::remove_file(&wake).expect("the wake is taken");
    parks_again(&shared, &holdings).await;
    fs::write(&wake, "as another left it").expect("a wake stands");
    lands(&shared, &line(13, "@3WRKR5", "question")).await;
    let stood = fs::read_to_string(&wake).expect("the wake reads");
    assert_eq!(stood, "as another left it", "it was written again");
    fs::remove_file(&wake).expect("the wake is taken");
    parks_again(&shared, &holdings).await;
    shared.read_sessions();
    assert!(!wake.exists(), "a seat is woken twice for one line");
}

// A presence may say who leads its session. A worker machine's node
// reads no such word: news or a finding a session puts to the
// address of the parked session it says leads it wakes nobody, and a
// question put there wakes it as any sender's does.
#[tokio::test]
async fn news_put_to_a_parked_sessions_address_wakes_it_not_whoever_says_it_leads_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let mut led = presence("0a11", "7WRKR1");
    led["orchestratedBy"] = json!("3WRKR5");
    shared.store.start_elsewhere("0a11", "tern", led);
    shared.read_sessions();
    let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
    for (after, intent) in [(1, "fyi"), (2, "finding")] {
        lands(&shared, &message(sent + after, &["@3WRKR5"], intent)).await;
        shared.read_sessions();
        assert!(
            !wake.exists(),
            "a {intent} of a session that says 3WRKR5 leads it woke 3WRKR5"
        );
    }
    let asked = lands(&shared, &message(sent + 3, &["@3WRKR5"], "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question put to its address wakes it"
    );
}

/// Has the holder of hold 5e551011 start its program, which the node
/// reads, and the hold park again with nothing presenting from it.
pub(super) fn starts_and_parks(shared: &Shared<Memory>) {
    let (hold, ..) = hold_of(shared);
    rests(&hold, false);
    shared.read_sessions();
    rests(&hold, true);
}

// The file a wake writes is chosen by the node alone: the wake of
// the hold its own mark names for that session, and only while the
// presence it keeps of the session names that hold's wake. A hold
// with no mark, a mark that names another session, a mark planted
// beside another hold and a path a line says each wake nothing.
#[tokio::test]
async fn a_session_is_woken_only_through_the_hold_its_nodes_own_mark_names_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, mark) = hold_of(&shared);
    let planted = dir.path().join("planted.wake");
    let beside = shared.held.join("b0b0d1ce.json");
    super::records(&beside, "pid", json!(0));
    super::records(&beside, "parked", json!(true));
    fs::write(shared.held.join("b0b0d1ce.kept"), "05f6").expect("a mark is planted");

    fs::remove_file(&mark).expect("the node's mark is taken away");
    let mut asks = line(1, "@3WRKR5", "question");
    asks["wake"] = json!(planted);
    asks["held"] = json!("b0b0d1ce");
    let asked = lands(&shared, &asks).await;
    shared.read_sessions();
    fs::write(&mark, "0000").expect("a mark naming another session");
    shared.read_sessions();
    let written: Vec<_> = fs::read_dir(&shared.held)
        .expect("the folder of holds reads")
        .filter_map(|one| Some(one.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|kind| kind == "wake"))
        .collect();
    assert!(written.is_empty(), "a wake was written: {written:?}");
    assert!(!planted.exists(), "a line's own word chose a file");

    // Marked by its node again, it is woken for the line it is still
    // owed, through its own hold's wake and no other, which the log
    // says once.
    fs::write(&mark, "05f6").expect("the node's mark stands again");
    shared.read_sessions();
    assert_eq!(woken_for(&wake), Some(asked.clone()));
    assert!(!shared.held.join("b0b0d1ce.wake").exists());
    assert!(!planted.exists(), "a line's own word chose a file");
    shared.read_sessions();
    assert_eq!(says(&format!("woke 05f6, parked here, for {asked}")), 1);

    // Nor by a mark that outlived the machine's start: a park an
    // earlier boot wrote is no session this node keeps.
    if crate::store::folders::boot_id().is_none() {
        eprintln!("skipped: this machine names no boot, so no park reads as an earlier one's");
        return;
    }
    fs::remove_file(&wake).expect("the wake is taken");
    starts_and_parks(&shared);
    let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    let mut before = (*own.expect("its park stands").body).clone();
    before["owner"] = json!({"pid": 1, "bootId": "an-earlier-boot"});
    shared.store.start_here("05f6", before, false);
    lands(&shared, &line(2, "@3WRKR5", "hold")).await;
    shared.read_sessions();
    assert!(!wake.exists(), "an earlier boot's park was woken");
}

/// Has session 05f6 run in its hold while a question lands for it,
/// the `after`th, then be read in `state` so many `millis` later and
/// park at once, with no judgement of the sessions after. Answers
/// the question's id.
async fn parks_after(
    shared: &Shared<Memory>,
    holdings: &Holdings,
    after: i64,
    (state, millis): (&str, u64),
) -> String {
    let (hold, wake, _) = hold_of(shared);
    rests(&hold, false);
    let session = connects(shared, holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    shared.read_sessions();
    let asked = lands(shared, &line(after, "@3WRKR5", "question")).await;
    assert!(!wake.exists(), "a seat that runs is woken");
    tokio::time::advance(Duration::from_millis(millis)).await;
    said_as(&session, state).expect("it is present");
    shared.read_sessions();
    said_as(&session, "parked").expect("it is present, parked");
    rests(&hold, true);
    session.leave();
    looked(shared).await;
    asked
}

// A session decides to park, a question lands, and only then does the node
// keep its park: the session never took the line, and nothing lands after
// to wake it. A session's harness weighs a line it heard for some seconds
// before it holds it as handed over, past which no park passes it. So a
// line that gives a session a turn is owed to it from when it landed here,
// by the node's clock, until a judgement of the sessions begun thirty
// seconds after still reads the session running; a session that parks with
// one owed is woken as the node marks its park, with no judgement of the
// sessions after, be it a millisecond after the line or a millisecond short
// of the thirty seconds, whatever turn it was read in between.
#[tokio::test(start_paused = true)]
async fn a_session_that_parks_with_a_line_it_may_not_have_taken_is_woken_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let (_, wake, _) = hold_of(&shared);

    let at_once = parks_after(&shared, &holdings, 1, ("listening", 1)).await;
    assert_eq!(woken_for(&wake), Some(at_once));
    fs::remove_file(&wake).expect("the wake is taken");

    let in_a_turn = parks_after(&shared, &holdings, 2, ("busy", 29_999)).await;
    assert_eq!(woken_for(&wake), Some(in_a_turn));
    fs::remove_file(&wake).expect("the wake is taken");

    // One read running thirty seconds after its line landed holds it
    // as handed over, in a turn or waiting for one: it sleeps on.
    for (after, state) in [(3, "busy"), (4, "listening")] {
        parks_after(&shared, &holdings, after, (state, 30_000)).await;
        assert!(!wake.exists(), "a seat read {state} long after is woken");
    }
}

// A session's presence is written, and a line lands for it before a
// judgement of the sessions has read it: the look that line asks
// finds no session going by its address. The line is kept until a judgement
// that began after it landed has ended, which reads the session, so it is
// owed the session, and wakes it where it parks without having taken it.
#[tokio::test(start_paused = true)]
async fn a_line_that_lands_for_a_session_no_judgement_has_read_is_owed_it_once_one_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let (hold, wake, _) = hold_of(&shared);
    shared.read_sessions();
    tokio::time::advance(Duration::from_millis(1)).await;
    rests(&hold, false);
    let session = connects(&shared, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    let asked = lands(&shared, &line(1, "@3WRKR5", "question")).await;
    tokio::time::advance(Duration::from_millis(1)).await;
    shared.read_sessions();
    said_as(&session, "parked").expect("it is present, parked");
    rests(&hold, true);
    session.leave();
    looked(&shared).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a line that landed before its seat was read is let go"
    );
}

// Round council-20261207T015113089-000078 (F3, F8): that test, and
// every other, runs in its node's first five minutes, where every
// line is kept whatever it landed after. So nothing held the rule a
// node goes by for the rest of its life: past those minutes a line
// that landed since the last judgement began is kept for the next.
#[tokio::test(start_paused = true)]
async fn a_line_for_a_session_no_judgement_has_read_is_owed_it_long_after_its_node_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let (hold, wake, _) = hold_of(&shared);
    shared.read_sessions();
    shared.read_messages();
    looked(&shared).await;
    tokio::time::advance(Duration::from_millis(300_001)).await;
    rests(&hold, false);
    let session = connects(&shared, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    let asked = lands(&shared, &line(1, "@3WRKR5", "question")).await;
    tokio::time::advance(Duration::from_millis(1)).await;
    shared.read_sessions();
    said_as(&session, "parked").expect("it is present, parked");
    rests(&hold, true);
    session.leave();
    looked(&shared).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a line that landed before its seat was read is let go"
    );
}

// A node marks a park on its own thread and tells of it after, and
// a look made away from that thread may run between the two: it
// reads the mark, wakes the session from that very park, and only then
// hears of the park. The session is being started all the same, so a
// further line for it writes no second wake, which a park marked
// after it was woken does.
#[tokio::test(start_paused = true)]
async fn a_session_woken_from_a_park_before_its_node_told_of_it_is_still_being_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let marked = tokio::time::Instant::now();
    tokio::time::advance(Duration::from_millis(1)).await;
    let first = lands(&shared, &line(1, "@3WRKR5", "question")).await;
    assert_eq!(woken_for(&wake), Some(first));
    fs::remove_file(&wake).expect("the wake is taken");
    shared.rouse_parked("05f6", marked);
    looked(&shared).await;
    lands(&shared, &line(2, "@3WRKR5", "question")).await;
    assert!(!wake.exists(), "a seat being started is woken again");

    shared.rouse_parked("05f6", tokio::time::Instant::now());
    looked(&shared).await;
    let after = lands(&shared, &line(3, "@3WRKR5", "question")).await;
    assert_eq!(woken_for(&wake), Some(after), "it parked anew since");
}

// One count holds for the node, whoever sent the lines: six sessions a
// minute, the session owed its line longest first, whatever its name. A
// wake past it is owed, never dropped: the log says once how many wait, and
// each is woken as the count next allows, with no new line landing for it
// and none woken twice.
#[tokio::test(start_paused = true)]
async fn a_node_wakes_six_sessions_a_minute_the_one_owed_longest_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let wakes = more_parked(&shared, 7);
    shared.read_sessions();
    let woken = || wakes.iter().filter(|wake| wake.exists()).count();
    let open = |mode| {
        fs::set_permissions(&shared.held, fs::Permissions::from_mode(mode))
            .expect("the folder of holds is set");
    };
    // The last seat's line lands first and the first seat's a
    // millisecond after each, while no wake can be written, so all
    // seven are owed as the node next looks. Each id says it was
    // sent the other way round, the first to land the last sent:
    // the order is the node's own clock's, never a sender's stamp
    // (round council-20261206T222456442-000068, F13).
    open(0o770);
    for n in (0..7).rev() {
        lands(&shared, &line(n, &format!("@HELD{n}"), "question")).await;
        tokio::time::advance(Duration::from_millis(1)).await;
    }
    assert_eq!(woken(), 0, "a wake is written where another may write");
    open(0o700);
    shared.read_sessions();
    assert_eq!(woken(), 6, "a minute's count is six");
    assert!(
        !wakes[0].exists(),
        "the seat owed its line last is woken first"
    );
    let left = "left 1 parked past the 6 seats this node wakes a minute";
    assert_eq!((says(left), says("woke 07s")), (1, 6));

    tokio::time::advance(Duration::from_millis(59_999)).await;
    shared.read_sessions();
    assert_eq!(woken(), 6, "the seventh is woken within the minute");
    assert_eq!(says(left), 1, "what waits is said again");

    // The minute over, the node looks again by itself: no line
    // lands, and nothing else asks it to.
    tokio::time::advance(Duration::from_millis(1)).await;
    timed(&shared).await;
    assert_eq!(woken(), 7, "the seventh is dropped, or waits on a line");

    // Each holder takes its wake; none is written again, though
    // the five minutes a session woken is read as being started pass.
    for wake in &wakes {
        fs::remove_file(wake).expect("the wake is taken");
    }
    tokio::time::advance(Duration::from_secs(301)).await;
    shared.read_sessions();
    timed(&shared).await;
    assert_eq!(woken(), 0, "a seat is woken twice");
}

// A wake counts against the six for a minute from when it was made,
// not from when the first of them was: three sessions woken, and three half
// a minute later, leave seven waiting, of which three are woken as the
// first three's minute ends, three as the next three's does, and the last a
// minute after the wakes before it, each by the node's own timer, set again
// for as long as one waits.
#[tokio::test(start_paused = true)]
async fn a_wake_counts_for_a_minute_from_when_it_was_made() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let wakes = more_parked(&shared, 13);
    shared.read_sessions();
    let woken = || wakes.iter().filter(|wake| wake.exists()).count();
    for n in 0..3 {
        lands(&shared, &line(n, &format!("@HELD{n:X}"), "question")).await;
    }
    assert_eq!(woken(), 3);
    tokio::time::advance(Duration::from_secs(30)).await;
    for n in 3..13 {
        lands(&shared, &line(n, &format!("@HELD{n:X}"), "question")).await;
    }
    assert_eq!(woken(), 6, "a minute's count is six");
    for (before, after) in [(6, 9), (9, 12), (12, 13)] {
        tokio::time::advance(Duration::from_millis(29_999)).await;
        timed(&shared).await;
        assert_eq!(woken(), before, "a seat is woken before the count allows");
        tokio::time::advance(Duration::from_millis(1)).await;
        timed(&shared).await;
        assert_eq!(woken(), after, "half a minute on");
    }
}

// On a machine whose sessions run as the node's own account, the
// sender and the link wake a parked session from its own marker, as
// they always did: its node wakes nothing, keeps no line as owed and
// writes nothing beside its holds. A worker's node, which the same one read
// as is, wakes for the next.
#[tokio::test]
async fn a_node_whose_sessions_run_as_its_own_account_wakes_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = reads::worker_machine(dir.path(), None);
    shared.starts_apart = false;
    // Round council-20261206T222456442-000068 (F12): with nothing a
    // room's node read or wrote still in its memory, so what holds
    // here holds of a node that never was a room's.
    shared.rousing = std::sync::Arc::default();
    let settled = shared.held.join("roused");
    fs::remove_file(&settled).expect("a room's node kept its floor");
    let holdings = Holdings::default();
    let (_, wake, _) = hold_of(&shared);
    parks_again(&shared, &holdings).await;
    shared.read_sessions();
    lands(&shared, &line(1, "@3WRKR5", "question")).await;
    shared.read_messages();
    looked(&shared).await;
    shared.read_sessions();
    assert!(!wake.exists(), "a lasting machine's node woke a session");
    assert!(!settled.exists(), "it keeps what it settled, having none");

    shared.starts_apart = true;
    shared.read_sessions();
    assert!(!wake.exists(), "it kept the line as owed");
    let asked = lands(&shared, &line(2, "@3WRKR5", "question")).await;
    assert_eq!(woken_for(&wake), Some(asked));
}

// A wake file that can't be written leaves the session owed its line: the
// log says so once a session, however often the node looks, the try spends
// none of the minute's six, and the session is woken as its folder is the
// node's alone again.
#[tokio::test]
async fn a_wake_that_cannot_be_written_is_said_once_and_made_once_it_can() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let (_, wake, _) = hold_of(&shared);
    parks_again(&shared, &holdings).await;
    let beside = more_parked(&shared, 5);
    let open = |mode| {
        fs::set_permissions(&shared.held, fs::Permissions::from_mode(mode))
            .expect("the folder of holds is set");
    };
    shared.read_sessions();
    open(0o770);
    let unwoken = "couldn't wake 05f6, parked here, for";
    let (asked, said) = lands_alone(&shared, &line(1, "@3WRKR5", "question"), unwoken);
    assert_eq!(said, 1, "the look the line asked says it");
    for _ in 0..8 {
        shared.read_sessions();
    }
    assert!(
        !wake.exists(),
        "a wake is written where another account may write"
    );
    assert_eq!(says(unwoken), 0, "it is said again as the node looks");

    open(0o700);
    for n in 0..5 {
        lands(&shared, &line(2 + n, &format!("@HELD{n}"), "question")).await;
    }
    shared.read_sessions();
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a try that failed spent the count"
    );
    let woken = beside.iter().filter(|wake| wake.exists()).count();
    assert_eq!(woken, 5, "a try that failed spent the count");
    assert_eq!(says(unwoken), 0, "it is said once more as it mends");
}

// Taking the wake alone says nothing: the holder may be waiting
// for its turn. A failed start tells the asker beside the book's
// cells, by the question the node woke the hold for and nothing
// the holder says.
#[tokio::test(start_paused = true)]
async fn a_parked_hold_that_could_not_start_tells_the_asker_whose_question_woke_it() {
    for (intent, stale, fallback, booked, tells) in [
        ("question", true, None, false, false),
        ("hold", false, None, false, false),
        ("question", false, Some("started"), false, false),
        ("question", false, Some("unstarted"), true, true),
        ("question", false, None, false, true),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, holdings) = parked_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        if booked {
            super::unsaid::booked(&shared);
        }
        let asked = lands(&shared, &line(1, "@3WRKR5", intent)).await;
        assert_eq!(woken_for(&wake), Some(asked));
        fs::remove_file(&wake).expect("the wake is spent");
        let findings = || super::unsaid::told_saying(&shared, &["its holder couldn't start"]);
        holdings.let_go_ended(&shared);
        assert!(findings().is_empty(), "spending a wake proves no failure");
        let at = if stale {
            jiff::Timestamp::UNIX_EPOCH
        } else {
            jiff::Timestamp::now()
        };
        let failed = json!({
            "id":"5e551011", "at":at.to_string(),
            "program":"pi", "words":3, "error":"not found",
            "failed":"program", "as_held":fallback,
            "messageId":"123-OTHER1-4242-ab12cd", "from":"OTHER1"
        });
        fs::write(wake.with_extension("unstarted"), failed.to_string()).expect("what failed");
        holdings.let_go_ended(&shared);
        holdings.let_go_ended(&shared);
        let said = findings();
        let to: Vec<_> = said.iter().map(|(to, _)| to.as_str()).collect();
        let mut wanted = Vec::new();
        if tells {
            wanted.push("peer.7wrkr1");
        }
        if booked {
            wanted.extend(["peer.oar001", "peer.own001"]);
        }
        assert_eq!(
            to, wanted,
            "wanted: the asker's own notice once beside the book's: {said:?}"
        );
        if tells {
            assert!(
                said[0].1.contains("question"),
                "why the asker is told: {said:?}"
            );
            assert!(
                said.iter().all(|(_, text)| text == &said[0].1),
                "one notice"
            );
        }
    }
}

// A session woken still reads as parked while its holder waits its turn to
// start it. A further line for it in that time is settled as the first was:
// no second wake is written, which would start it once more for nothing
// after it next parks, and none is counted against the minute's six. It is
// woken again once its hold's record has said it started, or five minutes
// on, where its holder never took the first.
#[tokio::test(start_paused = true)]
async fn a_session_woken_is_not_woken_again_while_its_holder_waits_to_start_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let first = lands(&shared, &line(1, "@3WRKR5", "question")).await;
    assert_eq!(woken_for(&wake), Some(first));
    fs::remove_file(&wake).expect("the wake is taken");
    for n in 2..9 {
        lands(&shared, &line(n, "@3WRKR5", "question")).await;
        assert!(!wake.exists(), "a seat being started is woken again");
    }
    let beside = more_parked(&shared, 5);
    shared.read_sessions();
    for n in 0..5 {
        lands(&shared, &line(10 + n, &format!("@HELD{n}"), "question")).await;
    }
    let woken = beside.iter().filter(|wake| wake.exists()).count();
    assert_eq!(
        woken, 5,
        "a line settled for a seat being started is counted"
    );

    tokio::time::advance(Duration::from_millis(299_999)).await;
    lands(&shared, &line(20, "@3WRKR5", "question")).await;
    assert!(!wake.exists(), "a seat being started is woken again");
    tokio::time::advance(Duration::from_millis(1)).await;
    let late = lands(&shared, &line(21, "@3WRKR5", "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(late),
        "its holder never took the wake"
    );

    fs::remove_file(&wake).expect("the wake is taken");
    starts_and_parks(&shared);
    let after = lands(&shared, &line(22, "@3WRKR5", "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(after),
        "its hold started, and parked again"
    );
}
