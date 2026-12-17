//! A session that says its end in a hold that starts it again: the
//! node holds that end, and the presence stands as it was last
//! said, until the session presents again or nothing vouches for a
//! start.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::super::{Holdings, Said};
use super::super::leases::present_as;
use super::super::{Client, alone_with, own_uid, presence, reads, worker_within};
use super::{connects, left, moded, records, runs_below, says, stands};
use crate::carry::through;
use crate::node::Shared;
use crate::node::tests::P4242;
use crate::store::Store;
use crate::store::memory::Memory;

/// A presence of `session` that says it ended, as a harness says
/// one before it hangs up.
pub(super) fn ended(session: &str, address: &str) -> Value {
    let mut said = presence(session, address);
    said["ended"] = json!("2026-11-24T07:05:00Z");
    said
}

/// Whether `store` keeps a presence of `session` that says it
/// ended.
pub(super) fn says_ended(store: &impl Store, session: &str) -> bool {
    let ended = |body: &Value| body.get("ended").is_some_and(|ended| !ended.is_null());
    (store.presences().iter()).any(|kept| kept.session == session && ended(&kept.body))
}

/// Whether a link here would say `session` as living, by what it
/// reads of the presence `store` keeps: this machine's own, living,
/// standing as a link reads it, and saying no end.
pub(super) fn lives_to_a_link(store: &impl Store, session: &str) -> bool {
    store.presences().iter().any(|kept| {
        kept.session == session
            && kept.elsewhere.is_none()
            && kept.lives
            && crate::link::stands(kept)
            && !says_ended(store, session)
    })
}

/// Has the hold whose record is at `hold` keep a command that
/// starts `session` again.
fn names(hold: &Path, session: &str) {
    records(hold, "command", json!(["pi", "--session", session]));
}

/// What becomes of a hold between two looks, done to its record.
type Becomes<'a> = &'a dyn Fn(&Path);

/// How many lines this thread's log holds that say the end of
/// `session` was held, and that it was written since `why`.
pub(super) fn said_of(session: &str, why: &str) -> (usize, usize) {
    let held = format!(
        "a worker's presence of {session} said it ended, and that end is held and not \
         written: the hold it ran in lives, and starts that session again"
    );
    let written = format!(
        "the end a worker's presence of {session} said, held while its hold was to start \
         that session again, is written now: {why}"
    );
    (says(&held), says(&written))
}

// A session's program that quit unasked is started again at once
// by its holder, as the session its hold's command names. As it
// quits, its harness says the session ended and hangs up. Were
// that end written, this machine's link would read the session as
// ended and every peer would refuse what is said to it until the
// program presents again. So the end is held and not written:
// while the connection is open, once it closed, at a look thirty
// seconds on, and as the program comes back as that session, which
// takes over what stood. An end taken over is written nowhere,
// however long the session then lives.
#[tokio::test(start_paused = true)]
async fn a_session_that_says_its_end_in_a_hold_that_starts_it_again_reads_as_living() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    names(&shared.held.join("5e551011.json"), "09a1");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09a1", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");

    let answer = present.be(ended("09a1", "3WRKR5"));
    assert!(
        matches!(answer, Ok(Said::Present)),
        "the end is answered as a presence kept: {answer:?}"
    );
    assert!(
        lives_to_a_link(&shared.store, "09a1"),
        "it reads as living while its connection is open"
    );
    present.leave();
    assert!(
        lives_to_a_link(&shared.store, "09a1"),
        "and as its connection closes"
    );
    tokio::time::advance(Duration::from_secs(30)).await;
    holdings.let_go_ended(&shared);
    assert!(
        lives_to_a_link(&shared.store, "09a1"),
        "and at a look thirty seconds on, its program not back yet"
    );

    let again = connects(&shared, &holdings, Some(500));
    let answer = again.be(presence("09a1", "3WRKR5"));
    assert!(answer.is_ok(), "its program is back as it: {answer:?}");
    tokio::time::advance(Duration::from_secs(6 * 60)).await;
    holdings.let_go_ended(&shared);
    assert!(
        lives_to_a_link(&shared.store, "09a1"),
        "an end taken over is written nowhere"
    );
    assert_eq!(
        said_of("09a1", "5 min have passed since it was first said"),
        (1, 0),
        "the log says once that the end was held, and never that it was written"
    );

    // One that says a presence with no end, on the connection that
    // said the end, lives on: the end held is dropped.
    let answer = again.be(ended("09a1", "3WRKR5"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
    let answer = again.be(presence("09a1", "3WRKR5"));
    assert!(answer.is_ok(), "it says it lives: {answer:?}");
    tokio::time::advance(Duration::from_secs(6 * 60)).await;
    holdings.let_go_ended(&shared);
    assert!(
        lives_to_a_link(&shared.store, "09a1"),
        "an end its session took back is written nowhere"
    );
}

// The same through the worker socket of a node, as the harness of
// a worker machine asks it: the end is answered as a presence kept,
// the store keeps the presence as it was said before, and the
// program that comes back as that session is held anew.
#[tokio::test]
async fn an_end_said_at_a_worker_socket_in_a_hold_that_starts_its_session_again_is_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(P4242));
    names(&given.held.join("5e551011.json"), "09b1");
    let (stop, node) = alone_with(&store, &socket, given);
    let (kept, folder) = (store.clone(), dir.path().to_owned());
    tokio::task::spawn_blocking(move || {
        let mut present = present_as(&worker, "09b1", "7WRKR1");
        let said = present.ask(&json!({"Presence": {"presence": ended("09b1", "7WRKR1")}}));
        assert_eq!(said, json!({"Ok": "Present"}), "the end is answered");
        // Its process has ended by the time the node takes its
        // hang-up, so the kernel shows it below no hold by then.
        runs_below(&folder, 1);
        drop(present);
        left(&worker, "09b1");
        assert!(
            lives_to_a_link(&kept, "09b1"),
            "the store keeps it living, saying no end, its connection closed"
        );

        runs_below(&folder, P4242);
        let _again = present_as(&worker, "09b1", "7WRKR1");
        let watching = Client::connect(&worker).ask(&json!({"Watch": {"session": "09b1"}}));
        assert_eq!(watching, json!({"Ok": "Watching"}), "and it is held anew");
        assert!(lives_to_a_link(&kept, "09b1"), "living as it was");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

// An end held is written, as it was said, once nothing vouches for
// a start of its session: until then it reads as living. Each way
// is said in the log by its own words. Each leaves the presence
// standing and saying its end: a hold that parked or ended has the
// node hold the session no more, so the end stands for its last
// word (`last_word.rs`); one whose command names another session
// now, and one whose end was first said five minutes ago, keep it
// as one written at once stood.
#[tokio::test(start_paused = true)]
async fn an_end_held_is_written_once_nothing_vouches_for_a_start_of_its_session() {
    // What a look finds of the hold, the words the log says of it,
    // and whether the presence still stands after.
    let parks = |hold: &Path| records(hold, "parked", json!(true));
    let ends = |hold: &Path| fs::remove_file(hold).expect("the hold's record is taken away");
    let renames = |hold: &Path| names(hold, "0another");
    let waits = |_: &Path| {};
    let ways: [(&str, Becomes, u64, &str, bool); 4] = [
        (
            "09c1",
            &parks,
            0,
            "the hold it ran in has ended, parked or been asked to end",
            true,
        ),
        (
            "09c2",
            &ends,
            0,
            "the hold it ran in has ended, parked or been asked to end",
            true,
        ),
        (
            "09c3",
            &renames,
            0,
            "the hold it ran in starts that session no more",
            true,
        ),
        (
            "09c4",
            &waits,
            5 * 60,
            "5 min have passed since it was first said",
            true,
        ),
    ];
    for (session, becomes, after, why, stood) in ways {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = reads::worker_machine(dir.path(), None);
        let hold = shared.held.join("5e551011.json");
        names(&hold, session);
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(session, "3WRKR5"));
        assert!(answer.is_ok(), "{session} is present: {answer:?}");
        let answer = present.be(ended(session, "3WRKR5"));
        assert!(matches!(answer, Ok(Said::Present)), "{session}: {answer:?}");
        present.leave();
        holdings.let_go_ended(&shared);
        assert!(
            lives_to_a_link(&shared.store, session),
            "{session} reads as living while its hold is to start it again"
        );

        becomes(&hold);
        tokio::time::advance(Duration::from_secs(after)).await;
        holdings.let_go_ended(&shared);
        assert_eq!(said_of(session, why), (1, 1), "{session}: the log says why");
        assert_eq!(
            (
                stands(&shared.store, session),
                says_ended(&shared.store, session)
            ),
            (stood, stood),
            "{session}: whether it stands, and says its end where it does"
        );
    }

    // An end said again while one is held is held since the first,
    // so a program that keeps saying it is waited on no longer.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    names(&shared.held.join("5e551011.json"), "09c5");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09c5", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    for after in [4 * 60, 61] {
        let answer = present.be(ended("09c5", "3WRKR5"));
        assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
        tokio::time::advance(Duration::from_secs(after)).await;
        holdings.let_go_ended(&shared);
    }
    assert!(
        says_ended(&shared.store, "09c5"),
        "written five minutes after it was first said"
    );
    assert_eq!(
        said_of("09c5", "5 min have passed since it was first said").1,
        1,
        "the log says why"
    );
}

// Another session that presents in the hold ends the one that
// stood, as it did, and the end held for that one is written,
// said in its own words; and the end held on a connection that
// closes once its hold is gone is written as it closes. Each
// stands then, saying its end, for its last word.
#[tokio::test(start_paused = true)]
async fn an_end_held_is_written_as_another_presents_or_its_connection_closes_unheld() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let hold = shared.held.join("5e551011.json");
    names(&hold, "09d1");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09d1", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = present.be(ended("09d1", "3WRKR5"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
    present.leave();
    assert!(lives_to_a_link(&shared.store, "09d1"), "held as it closes");
    let another = connects(&shared, &holdings, Some(500));
    let answer = another.be(presence("09d2", "3WRKR6"));
    assert!(answer.is_ok(), "another presents there: {answer:?}");
    assert!(says_ended(&shared.store, "09d1"), "its end is written");
    assert_eq!(
        said_of("09d1", "another session presents in the hold it ran in"),
        (1, 1),
        "the log says the end was written, and why"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let hold = shared.held.join("5e551011.json");
    names(&hold, "09d3");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09d3", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = present.be(ended("09d3", "3WRKR5"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
    assert!(lives_to_a_link(&shared.store, "09d3"), "held while open");
    fs::remove_file(&hold).expect("the hold's record is taken away");
    present.leave();
    assert!(says_ended(&shared.store, "09d3"), "its end is written");
    assert_eq!(
        said_of(
            "09d3",
            "its connection closed, and its presence stands for no hold"
        ),
        (1, 1),
        "the log says the end was written, and why"
    );
}

// An end held of a session is held still where its connection
// then says a presence of another session that the node doesn't
// keep: the connection holds the first as it did, so the end is
// written at the look that finds nothing vouching for a start of
// it. Dropped as the other presence was said, before that presence
// was kept, the first read as living until its connection closed.
#[tokio::test(start_paused = true)]
async fn an_end_held_outlasts_a_presence_of_another_session_that_isnt_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    names(&shared.held.join("5e551011.json"), "09e1");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09e1", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = present.be(ended("09e1", "3WRKR5"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");

    // A folder the account may not write refuses the other once.
    shared
        .store
        .refuse_own_presence(std::io::ErrorKind::PermissionDenied);
    let answer = present.be(presence("09e2", "3WRKR6"));
    let refused = answer.expect_err("the other presence isn't kept");
    assert!(
        refused.starts_with("the presence of 09e2 isn't kept: "),
        "and its asker is told so: {refused}"
    );
    assert!(
        !stands(&shared.store, "09e2") && lives_to_a_link(&shared.store, "09e1"),
        "the first stands as it did, and the other nowhere"
    );

    tokio::time::advance(Duration::from_secs(5 * 60)).await;
    holdings.let_go_ended(&shared);
    assert!(
        says_ended(&shared.store, "09e1"),
        "the end held of the first is written once five minutes have passed"
    );
    assert_eq!(
        said_of("09e1", "5 min have passed since it was first said"),
        (1, 1),
        "the log says the end was held, and written, and why"
    );
}

// A presence of another session that is kept takes the place of the
// one its connection held, whose presence is let go with the end
// held of it, written nowhere. So an end the other then says is
// held since it was said, not since the first's was.
#[tokio::test(start_paused = true)]
async fn an_end_held_goes_with_its_session_as_another_is_kept_in_its_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let hold = shared.held.join("5e551011.json");
    names(&hold, "09e3");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09e3", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = present.be(ended("09e3", "3WRKR5"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
    tokio::time::advance(Duration::from_secs(4 * 60)).await;

    names(&hold, "09e4");
    let answer = present.be(presence("09e4", "3WRKR6"));
    assert!(answer.is_ok(), "another is kept in its place: {answer:?}");
    assert!(!stands(&shared.store, "09e3"), "the first is let go");
    let answer = present.be(ended("09e4", "3WRKR6"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
    tokio::time::advance(Duration::from_secs(61)).await;
    holdings.let_go_ended(&shared);
    assert!(
        lives_to_a_link(&shared.store, "09e4"),
        "its end is held a minute after it was said, five after the first's"
    );
    assert_eq!(
        said_of("09e3", "").1,
        0,
        "and the log says no end of the first was written"
    );
}

// An end is written as it is said where no hold starts its session
// again. A record whose holder has gone vouches for nothing; nor
// does a hold whose command names no session, or another; nor one
// parked, or asked to end; and an end that is a connection's first
// word is of no session it holds.
#[tokio::test]
async fn an_end_said_where_no_hold_starts_its_session_again_is_written_as_it_is_said() {
    let gone_holder = |hold: &Path| records(hold, "holder", json!(2_000_000_000));
    let unnamed = |hold: &Path| records(hold, "command", json!(["pi"]));
    let anothers = |hold: &Path| names(hold, "0another");
    let parked = |hold: &Path| records(hold, "parked", json!(true));
    let ending = |hold: &Path| {
        fs::write(hold.with_extension("ending"), P4242.to_string()).expect("an end asked for");
    };
    let ways: [(&str, Becomes); 5] = [
        ("09e1", &gone_holder),
        ("09e2", &unnamed),
        ("09e3", &anothers),
        ("09e4", &parked),
        ("09e5", &ending),
    ];
    for (session, vouches_for_nothing) in ways {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = reads::worker_machine(dir.path(), None);
        let hold = shared.held.join("5e551011.json");
        names(&hold, session);
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(session, "3WRKR5"));
        assert!(answer.is_ok(), "{session} is present: {answer:?}");
        vouches_for_nothing(&hold);
        let answer = present.be(ended(session, "3WRKR5"));
        assert!(answer.is_ok(), "{session} says its end: {answer:?}");
        assert!(
            says_ended(&shared.store, session),
            "{session}: the end is written as it is said"
        );
    }

    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    names(&shared.held.join("5e551011.json"), "09e6");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(ended("09e6", "3WRKR5"));
    assert!(answer.is_ok(), "an end is its first word: {answer:?}");
    assert!(
        says_ended(&shared.store, "09e6"),
        "an end of a session the connection held none of is written"
    );
}

/// A worker machine in `dir` that shares a scratch, where its
/// sessions hand over what a carry takes.
pub(super) fn carrying_worker_machine(dir: &Path) -> Shared<Memory> {
    let mut shared = machine(dir);
    shared.scratch = Some(dir.join("scratch"));
    shared
}

/// Writes the done file by which `session`, of the quest its
/// presence names, says it left for a carry `minutes` ago, as a
/// session told to carry does before it ends.
pub(super) fn left_for_a_carry(shared: &Shared<Memory>, session: &str, minutes: i64) {
    let scratch = shared.scratch.as_ref().expect("it shares a scratch");
    let quest = presence(session, "3WRKR5")["quest"]
        .as_str()
        .map(str::to_owned);
    let handover = through::handover(scratch, &quest.expect("its quest"), &shared.hostname);
    fs::create_dir_all(&handover).expect("its handover");
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let done = json!({"session": session, "at": at.to_string()});
    fs::write(
        handover.join(format!("{session}.done.json")),
        done.to_string(),
    )
    .expect("it left");
}

// A session told to carry puts down what it holds, writes its done
// file and ends by itself, and whoever carries it waits on that end
// before anything is started where it goes. So the end a session
// says once its done file says it left is written as it is said,
// though the hold it ran in lives and names it: a carry's close
// waits on nothing it did not wait on before.
#[tokio::test]
async fn an_end_said_by_a_session_that_left_for_a_carry_is_written_as_it_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    names(&shared.held.join("5e551011.json"), "09f1");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09f1", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    left_for_a_carry(&shared, "09f1", 0);
    let answer = present.be(ended("09f1", "3WRKR5"));
    assert!(answer.is_ok(), "it says its end: {answer:?}");
    assert!(
        says_ended(&shared.store, "09f1"),
        "the end of a session that left for a carry is written as it is said"
    );
}

// A done file vouches for an end said within the fifteen minutes a
// carry waits, all told, for its sessions to carry and to end, and
// the log says that the end was not held, and why; an end that
// names no quest is read by the presence before it. One older is of
// a carry that gave the session up or brought it back since, and
// the end its session says now is held as any; so is one of a
// session whose node keeps no scratch to read a done file in, and
// one whose presence names its quest by a word that is no plain
// one, though it leads to that done file, since no file is read
// for such a word.
#[tokio::test]
async fn a_done_file_vouches_for_an_end_said_while_its_carry_waits() {
    let unheld = |session: &str| {
        says(&format!(
            "a worker's presence of {session} said it ended, and that end is not held, though \
             the hold it ran in lives and starts that session again: its done file says it \
             left for a carry within the last 15 min"
        ))
    };
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    names(&shared.held.join("5e551011.json"), "09g1");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09g1", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    left_for_a_carry(&shared, "09g1", 14);
    let answer = present.be(ended("09g1", "3WRKR5"));
    assert!(answer.is_ok(), "it says its end: {answer:?}");
    assert!(
        says_ended(&shared.store, "09g1"),
        "its carry's end is written"
    );
    assert_eq!(
        unheld("09g1"),
        1,
        "and the log says it was not held, and why"
    );

    // An end that names no quest is its session's all the same: the
    // presence kept before it names the quest its done file is in.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = carrying_worker_machine(dir.path());
    names(&shared.held.join("5e551011.json"), "09g5");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09g5", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    left_for_a_carry(&shared, "09g5", 0);
    let mut bare = ended("09g5", "3WRKR5");
    bare.as_object_mut().expect("an object").remove("quest");
    let answer = present.be(bare);
    assert!(
        answer.is_ok(),
        "it says its end, naming no quest: {answer:?}"
    );
    assert!(
        says_ended(&shared.store, "09g5"),
        "its carry's end is written"
    );
    assert_eq!(
        unheld("09g5"),
        1,
        "and the log says it was not held, and why"
    );

    // What a done file doesn't vouch for: the minutes since it was
    // written, whether the node keeps a scratch, and the way the
    // end's presence names its quest, here through a folder aside.
    let ways: [(&str, i64, bool, &str); 3] = [
        ("09g2", 16, true, ""),
        ("09g3", 0, false, ""),
        ("09g4", 0, true, "aside/../"),
    ];
    for (session, minutes, scratch, by_way_of) in ways {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut shared = carrying_worker_machine(dir.path());
        left_for_a_carry(&shared, session, minutes);
        fs::create_dir_all(dir.path().join("scratch").join("aside")).expect("a folder aside");
        if !scratch {
            shared.scratch = None;
        }
        names(&shared.held.join("5e551011.json"), session);
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(session, "3WRKR5"));
        assert!(answer.is_ok(), "{session} is present: {answer:?}");
        let mut says_its_end = ended(session, "3WRKR5");
        let quest = says_its_end["quest"].as_str().expect("its quest");
        let quest = format!("{by_way_of}{quest}");
        says_its_end["quest"] = json!(quest);
        let answer = present.be(says_its_end);
        assert!(matches!(answer, Ok(Said::Present)), "{session}: {answer:?}");
        assert!(
            lives_to_a_link(&shared.store, session),
            "{session}: an end its done file doesn't vouch for is held"
        );
        assert_eq!(
            unheld(session),
            0,
            "{session}: and the log says none let through"
        );
    }
}

/// Has the hold whose record is at `hold` keep a sprout's command,
/// which names no session, and be named `command` as what it
/// starts with next, in the file `named` (`again`, its program's
/// own word, or `next`, anyone's from outside).
pub(super) fn named_for(hold: &Path, named: &str, command: &Value) {
    let sprouts = crate::sprout::command("hello", None);
    records(hold, "command", json!(sprouts));
    fs::write(hold.with_extension(named), command.to_string()).expect("its start is named");
}

/// The node of a machine laid under `dir`, as each case here lays
/// one.
pub(super) fn machine(dir: &Path) -> Shared<Memory> {
    reads::worker_machine(dir, None)
}

// A session that begins again in place names itself to its node as
// what its hold starts with next, and quits, its harness saying its
// end as it goes. The node read only the command the hold kept,
// and a sprout's names no session, so that end was written: this
// machine's link said the session ended, the machine that made it
// carried the end out 20 s on, and the program that began again
// presented some 25 s later, to be told as one that went and came
// back, with a portal joined to it told it had ended. What is named
// for a hold is what it starts with next, so the end of the
// session it names is held: through the close, through its
// holder's start of what was named, which takes the naming away
// and keeps the command as the hold's own, and at the look after.
#[tokio::test(start_paused = true)]
async fn an_end_said_in_a_hold_named_a_start_of_its_session_reads_as_living() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = machine(dir.path());
    let hold = shared.held.join("5e551011.json");
    named_for(&hold, "again", &json!(["pi", "--session", "09h1"]));
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let answer = present.be(presence("09h1", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = present.be(ended("09h1", "3WRKR5"));
    assert!(matches!(answer, Ok(Said::Present)), "held: {answer:?}");
    assert!(
        lives_to_a_link(&shared.store, "09h1"),
        "it reads as living while its connection is open"
    );
    present.leave();
    holdings.let_go_ended(&shared);
    assert!(
        lives_to_a_link(&shared.store, "09h1"),
        "and once its program has gone, its hold named a start of it"
    );

    names(&hold, "09h1");
    fs::remove_file(hold.with_extension("again")).expect("its holder takes the naming");
    tokio::time::advance(Duration::from_secs(30)).await;
    holdings.let_go_ended(&shared);
    assert!(
        lives_to_a_link(&shared.store, "09h1"),
        "and at a look thirty seconds on, what was named not present yet"
    );
    let again = connects(&shared, &holdings, Some(500));
    let answer = again.be(presence("09h1", "3WRKR5"));
    assert!(answer.is_ok(), "what was named is back as it: {answer:?}");
    assert_eq!(
        said_of("09h1", "the hold it ran in starts that session no more"),
        (1, 0),
        "the log says once that the end was held, and never that it was written"
    );
}

// And an end so held is written once the naming is taken back, as
// a session whose quit failed takes its own back: the hold then
// starts what it kept, which names that session no more. So of
// the command a hold is resumed by, which stands in for the one it
// keeps.
#[tokio::test(start_paused = true)]
async fn an_end_held_by_a_start_named_is_written_once_the_naming_is_taken_back() {
    for (named, session) in [("again", "09h2"), ("resume", "09h4")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = machine(dir.path());
        let hold = shared.held.join("5e551011.json");
        named_for(&hold, named, &json!(["pi", "--session", session]));
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence(session, "3WRKR5"));
        assert!(answer.is_ok(), "{session} is present: {answer:?}");
        let answer = present.be(ended(session, "3WRKR5"));
        assert!(matches!(answer, Ok(Said::Present)), "{session}: {answer:?}");
        fs::remove_file(hold.with_extension(named)).expect("the naming is taken back");
        holdings.let_go_ended(&shared);
        assert_eq!(
            said_of(session, "the hold it ran in starts that session no more"),
            (1, 1),
            "{session}, named in {named}: the end was held, then written, and why"
        );
        assert!(says_ended(&shared.store, session), "and it says its end");
    }
}

// What a start named holds is the end of the session it names and
// no other's: one named for another session, by the hold's program
// or from outside over the program's own word, starts the session
// that says its end no more, so that end is written as it is said.
#[tokio::test(start_paused = true)]
async fn an_end_said_in_a_hold_named_a_start_of_another_session_is_written() {
    let its_own = json!(["pi", "--session", "09h3"]);
    let anothers = json!(["pi", "--session", "0another"]);
    for outside in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = machine(dir.path());
        let hold = shared.held.join("5e551011.json");
        if outside {
            named_for(&hold, "again", &its_own);
            named_for(&hold, "next", &anothers);
        } else {
            named_for(&hold, "again", &anothers);
        }
        let holdings = Holdings::default();
        let present = connects(&shared, &holdings, Some(500));
        let answer = present.be(presence("09h3", "3WRKR5"));
        assert!(answer.is_ok(), "it is present: {answer:?}");
        let answer = present.be(ended("09h3", "3WRKR5"));
        assert!(answer.is_ok(), "its end is taken: {answer:?}");
        assert!(
            says_ended(&shared.store, "09h3"),
            "written as said, named from outside: {outside}"
        );
        assert_eq!(said_of("09h3", "").0, 0, "and the log says none held");
    }
}

// A folder of holds that lists and can't be searched opens no
// record, so the hold of an end held read as gone, and the end was
// written while that hold was still to start its session again. Such
// a folder says nothing of its holds, as one that can't be listed.
#[tokio::test(start_paused = true)]
async fn an_end_held_stays_held_at_a_look_that_cant_search_its_holds() {
    if own_uid() == 0 {
        // An account that is refused nothing searches any folder.
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = machine(dir.path());
    names(&shared.held.join("5e551011.json"), "09c6");
    let holdings = Holdings::default();
    let present = connects(&shared, &holdings, Some(500));
    let said = present.be(presence("09c6", "3WRKR5"));
    assert!(said.is_ok(), "it is present: {said:?}");
    let said = present.be(ended("09c6", "3WRKR5"));
    assert!(matches!(said, Ok(Said::Present)), "it is held: {said:?}");
    present.leave();

    moded(&shared.held, 0o400);
    holdings.let_go_ended(&shared);
    moded(&shared.held, 0o700);
    let gone = "the hold it ran in has ended, parked or been asked to end";
    assert_eq!(
        said_of("09c6", gone).1,
        0,
        "an end held is written by holds that couldn't be searched"
    );
    assert!(
        lives_to_a_link(&shared.store, "09c6"),
        "it reads as living while its hold is to start it again"
    );
}
