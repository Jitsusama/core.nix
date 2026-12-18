//! The tests of how a worker's places are shared among the holds that ask
//! how its take went, and of the memory each hold's lines are said out of:
//! a module of `../reads.rs` that shares `stood.rs`'s helpers. Each test
//! asks from holds, and of workers, named for itself alone: the places and
//! what the log remembers are the process's, which every test here shares.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use serde_json::{Value, json};
use tokio::io::{BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::task::JoinHandle;

use super::super::Client;
use super::stood::{asked, beside, handed_nothing, next, refused, soon, unanswered, went};
use super::{client_of, worker_below};
use crate::node::Shared;
use crate::node::tests::carried::{carried, handed, said};
use crate::node::tests::{P5151, P5252, P5353};
use crate::store::memory::Memory;

/// Skiff as [`worker_below`] makes it, with this process in a hold of
/// the test's own, `id`, whose program is `program` and which its
/// node started in a fence it said. Each such worker is a node's state of
/// its own; the holds meet in the places and the memory of lines said,
/// which the process keeps for every node in it.
fn in_hold(dir: &Path, id: &str, program: u32) -> Shared<Memory> {
    let machine = worker_below(dir, None, Some(program));
    let held = dir.join("held");
    let keeps = crate::hold::Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder: std::process::id(),
        pid: program,
        parked: false,
        since: "2026-11-28T06:00:00Z".to_owned(),
        joined: None,
        unjoined_since: None,
        windows: Vec::new(),
    };
    let record = serde_json::to_vec(&keeps).expect("a record");
    std::fs::write(held.join(format!("{id}.json")), record).expect("the record is written");
    std::fs::write(held.join(format!("{id}.sock")), "").expect("its socket stands");
    let fenced = held.join(format!("{id}.fenced"));
    std::fs::write(&fenced, "\"fence\"").expect("its fence is said");
    std::fs::set_permissions(&fenced, std::fs::Permissions::from_mode(0o600))
        .expect("its fence is the node's alone to write");
    machine
}

/// How `machine`'s take went, as [`went`] has it, after `restarts`
/// restarts: a reply told from another's by that count, so a seat is
/// shown to hear its own ask's answer (council 202, F12).
fn went_after(machine: &str, restarts: u64) -> Value {
    let mut went = went(machine);
    went["Ok"]["Stood"]["restarts"] = json!(restarts);
    went
}

/// A session of `machine`'s that has asked `ask` and waits on it: a read of
/// the realm was answered after it, so the node has had its line, the link
/// on `lines` was handed nothing, and nothing has answered it.
async fn waiting(
    machine: &Shared<Memory>,
    ask: &Value,
    lines: &mut Lines<BufReader<OwnedReadHalf>>,
) -> Client {
    let mut session = client_of(machine);
    session.say(ask);
    let read = handed_nothing(lines, asked(machine, json!("Builders")))
        .await
        .expect("the seat's run");
    assert!(read["Ok"]["Builders"].is_array(), "a read between: {read}");
    assert!(unanswered(&session), "it waits its turn");
    session
}

/// Answers ask `ask` over the link `writing` is the far end of with
/// `reply`, and holds that `seat`, whose ask that was, hears it.
async fn answered(
    writing: &mut OwnedWriteHalf,
    ask: u64,
    reply: &Value,
    session: JoinHandle<Value>,
) {
    said(writing, &json!({"ask": ask, "reply": reply})).await;
    assert_eq!(&session.await.expect("the seat's run"), reply);
}

/// How many of the node's log lines read `line`.
fn times_said(line: &str) -> usize {
    let said = crate::lines::said();
    said.iter().filter(|one| *one == line).count()
}

// HBZALA's LOW row on cut 3 of `Stood` and council 202 (F2, F15,
// F22), 7 December 2026: a room's four places were anyone's, so one
// hold that asked and asked again held all four and every other
// hold was refused that room's word for a link's wait apiece. A
// hold has two of the four, and one refused takes no place.
#[tokio::test]
async fn a_hold_with_two_asks_of_a_machine_in_hand_is_refused_a_third_and_another_hold_is_taken() {
    let (ours, theirs) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("a temporary folder"),
    );
    let own = in_hold(ours.path(), "5a5a0001", P5151);
    let other = in_hold(theirs.path(), "5a5a0002", P5252);
    let (mut lines, mut writing) = carried(&own, &beside("pratincole")).await;
    let (mut others, mut to_others) = carried(&other, &beside("pratincole")).await;
    let of_pratincole = json!({"Stood": {"machine": "pratincole"}});
    let mut first = asked(&own, of_pratincole.clone());
    assert_eq!(
        handed(&mut lines, &mut first).await,
        json!({"ask": 0, "asked": "Stood"}),
        "pratincole's link is handed the hold's first ask"
    );
    let second = waiting(&own, &of_pratincole, &mut lines).await;
    assert_eq!(
        soon(handed_nothing(&mut lines, refused(&own, &of_pratincole))).await,
        "2 asks of how pratincole's take went are with this node or wait on it already for \
         this session's hold, as many as one hold has of a machine's 4, through its worker \
         socket: ask again once one is answered",
        "the hold's third is told so and takes no place"
    );
    assert_eq!(
        times_said(
            "the worker's session in 5a5a0001 is refused how pratincole's take went, 2 asks \
             of it being in hand for that hold"
        ),
        1,
        "the refusal is said once, by its hold and the room: {:?}",
        crate::lines::said()
    );
    // Another hold's ask of that machine is taken, behind the two.
    let theirs = waiting(&other, &of_pratincole, &mut others).await;
    answered(&mut writing, 0, &went_after("pratincole", 1), first).await;
    let mut second = next(second);
    assert_eq!(
        handed(&mut lines, &mut second).await,
        json!({"ask": 1, "asked": "Stood"}),
        "the hold's second has its turn next"
    );
    answered(&mut writing, 1, &went_after("pratincole", 2), second).await;
    let mut theirs = next(theirs);
    assert_eq!(
        handed(&mut others, &mut theirs).await,
        json!({"ask": 0, "asked": "Stood"}),
        "then the other hold's, over its own node's link"
    );
    answered(&mut to_others, 0, &went_after("pratincole", 3), theirs).await;
    // Its two places are the hold's again: one refused kept none.
    let mut again = asked(&own, of_pratincole.clone());
    assert_eq!(
        handed(&mut lines, &mut again).await,
        json!({"ask": 2, "asked": "Stood"}),
        "one asked once they are answered is taken"
    );
    let behind = waiting(&own, &of_pratincole, &mut lines).await;
    answered(&mut writing, 2, &went_after("pratincole", 4), again).await;
    let mut behind = next(behind);
    assert_eq!(
        handed(&mut lines, &mut behind).await,
        json!({"ask": 3, "asked": "Stood"}),
        "and one behind it"
    );
    answered(&mut writing, 3, &went_after("pratincole", 5), behind).await;
}

// Council 202 (F22), 7 December 2026: the line of an ask refused
// for a room's four in hand named the hold refused and never whose
// the four were, so the hold that kept another from a room's word
// showed nowhere. The log names each hold they are in hand for and
// how many are its; the seat refused is told how many and not whose.
// And each that waits is answered in the order it asked, which each
// reply's own count shows (F12).
#[tokio::test]
async fn a_machine_with_four_in_hand_refuses_a_third_hold_and_the_log_says_whose_they_are() {
    let dirs: Vec<_> = (0..3)
        .map(|_| tempfile::tempdir().expect("a temporary folder"))
        .collect();
    let first = in_hold(dirs[0].path(), "5b5b0001", P5151);
    let second = in_hold(dirs[1].path(), "5b5b0002", P5252);
    let third = in_hold(dirs[2].path(), "5b5b0003", P5353);
    let (mut lines, mut writing) = carried(&first, &beside("garganey")).await;
    let (mut seconds, mut to_seconds) = carried(&second, &beside("garganey")).await;
    let (mut thirds, _to_thirds) = carried(&third, &beside("garganey")).await;
    let of_garganey = json!({"Stood": {"machine": "garganey"}});
    let mut with_it = asked(&first, of_garganey.clone());
    assert_eq!(
        handed(&mut lines, &mut with_it).await,
        json!({"ask": 0, "asked": "Stood"}),
        "garganey's link is handed the first hold's ask"
    );
    let behind = [
        waiting(&first, &of_garganey, &mut lines).await,
        waiting(&second, &of_garganey, &mut seconds).await,
        waiting(&second, &of_garganey, &mut seconds).await,
    ];
    assert_eq!(
        soon(handed_nothing(&mut thirds, refused(&third, &of_garganey))).await,
        "4 asks of how garganey's take went are with this node or wait on it already, \
         through its worker socket: ask again once one is answered",
        "a third hold's is told how many, and not whose"
    );
    assert_eq!(
        times_said(
            "the worker's session in 5b5b0003 is refused how garganey's take went, 4 asks \
             of it being in hand: 2 of 5b5b0001's, 2 of 5b5b0002's"
        ),
        1,
        "the log says whose the four are: {:?}",
        crate::lines::said()
    );
    said(
        &mut writing,
        &json!({"ask": 0, "reply": went_after("garganey", 0)}),
    )
    .await;
    assert_eq!(
        with_it.await.expect("the seat's run"),
        went_after("garganey", 0)
    );
    // The first hold's second over its link, then the second hold's
    // two over theirs, each answered by a count of its own.
    let mut sessions: Vec<JoinHandle<Value>> = Vec::new();
    for ((ask, restarts), session) in [(1, 1), (0, 2), (1, 3)].into_iter().zip(behind) {
        let mut session = next(session);
        let (link, to_link) = if restarts == 1 {
            (&mut lines, &mut writing)
        } else {
            (&mut seconds, &mut to_seconds)
        };
        assert_eq!(
            handed(link, &mut session).await,
            json!({"ask": ask, "asked": "Stood"}),
            "the next that waited has its turn"
        );
        said(
            to_link,
            &json!({"ask": ask, "reply": went_after("garganey", restarts)}),
        )
        .await;
        sessions.push(session);
    }
    for (restarts, session) in (1..).zip(sessions) {
        assert_eq!(
            session.await.expect("the seat's run"),
            went_after("garganey", restarts),
            "each hears its own ask's answer, in the order it asked"
        );
    }
}

// Council 202 (F17, F24), 7 December 2026: the node remembered the
// lines its reads said in one memory of 64 for every reader, and a
// line of how a room's take went names a room of the hold's
// choosing. So a hold that asked of as many rooms pushed every other
// reader's lines out, each to be said again at its next ask. A hold's
// lines are said out of a memory of its own: 64 within the minute,
// and that more were left unsaid once.
#[tokio::test]
async fn a_hold_that_asks_of_many_machines_has_its_lines_bounded_and_pushes_no_other_holds_out() {
    // What a hold's memory keeps lapses a minute after it was said,
    // so a run that took most of one shows nothing of it: such a run
    // is made again, by holds and of rooms of its own, and not judged
    // (council 000017, F3, F12, F18 and F19).
    for run in 0..3 {
        if many_machines_asked_inside_the_minute(run).await {
            return;
        }
    }
    panic!("three runs each took most of a minute, so none could be judged");
}

/// Has one hold ask of its own machine, another of 66 workers a link
/// reaches, and the first of its own again, as run `run` of the test
/// above, and holds what the log said of each. False, having held
/// nothing past the first line, where the run took most of the
/// minute a line is remembered for.
async fn many_machines_asked_inside_the_minute(run: u32) -> bool {
    let started = std::time::Instant::now();
    let (ours, theirs) = (
        tempfile::tempdir().expect("a temporary folder"),
        tempfile::tempdir().expect("a temporary folder"),
    );
    let (asks, floods) = (format!("5d5d{run:02}01"), format!("5d5d{run:02}02"));
    let own = in_hold(ours.path(), &asks, P5151);
    let other = in_hold(theirs.path(), &floods, P5252);
    let of_skiff = json!({"Stood": {"machine": "skiff"}});
    let own_line = format!("the worker's session in {asks} reads how skiff's take went");
    let first = asked(&own, of_skiff.clone()).await.expect("the seat's run");
    assert_eq!(first["Ok"]["Stood"]["machine"], "skiff", "{first}");
    assert_eq!(times_said(&own_line), 1, "its own room's line is said");
    // The other hold asks of 66 workers a link reaches, each answered.
    for number in 0..66 {
        let machine = format!("smew{run}n{number}");
        let (mut lines, mut writing) = carried(&other, &beside(&machine)).await;
        let mut session = asked(&other, json!({"Stood": {"machine": machine}}));
        let handed = handed(&mut lines, &mut session).await;
        let reply = json!({"ask": handed["ask"], "reply": went(&machine)});
        said(&mut writing, &reply).await;
        assert_eq!(session.await.expect("the seat's run"), went(&machine));
    }
    let again = asked(&own, of_skiff).await.expect("the seat's run");
    assert_eq!(again["Ok"]["Stood"]["machine"], "skiff", "{again}");
    let reads = |number: u32| {
        times_said(&format!(
            "the worker's session in {floods} reads how smew{run}n{number}'s take went"
        ))
    };
    let said = (reads(0), reads(63), reads(64), reads(65));
    let left = times_said(&format!(
        "the worker's session in {floods} has had 64 lines of how a take went said within a \
         minute, and more of its are left unsaid until one lapses"
    ));
    let own_said = times_said(&own_line);
    if started.elapsed() >= std::time::Duration::from_secs(45) {
        return false;
    }
    assert_eq!(
        said,
        (1, 1, 0, 0),
        "its first 64 lines are said, and those past them, within the minute, are not"
    );
    assert_eq!(
        left,
        1,
        "that some were left unsaid is said once: {:?}",
        crate::lines::said()
    );
    assert_eq!(
        own_said, 1,
        "the first hold's line is remembered still, and not said again"
    );
    true
}
