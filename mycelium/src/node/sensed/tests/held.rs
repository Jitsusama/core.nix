//! An agents' machine's ask held by the node until what it asks of moves,
//! as the node's socket serves it: a machine asks once a source and is told
//! when something moves, rather than asking again each minute.

use std::time::Duration;

use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::OwnedWriteHalf;
use tokio::task::JoinHandle;

use super::machines::asked_by_its_link;
use super::*;

/// What answers wren's ask of `units` of changes after `after`, put
/// to `shared` over its socket as the end of wren's link puts it: the
/// answers as lines, the half that asked, whose drop hangs up, and
/// the task serving it.
async fn held_ask(
    shared: &Shared<Memory>,
    units: &[&str],
    after: u64,
) -> (
    tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    OwnedWriteHalf,
    JoinHandle<()>,
) {
    let (ours, nodes) = UnixStream::pair().expect("a pair of sockets");
    let served = tokio::spawn(crate::node::serve(nodes, shared.clone()));
    let (reading, mut writing) = ours.into_split();
    let ask = json!({"RoomSenses": {"room": "wren", "source": "changes", "units": units,
                                    "after": after, "ask": 1, "opened": 1}});
    writing
        .write_all(format!("{ask}\n").as_bytes())
        .await
        .expect("it asks");
    (BufReader::new(reading).lines(), writing, served)
}

// A row of 10 December 2026: a room's ask was answered at once with
// nothing, so a room looked again each minute for each source, and
// thirty rooms would look sixty times a minute. Held, a quiet room
// costs one held ask a source and asks nothing more.
#[tokio::test(start_paused = true)]
async fn a_machines_ask_of_what_hasnt_moved_is_held_until_it_moves() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let (mut answers, _asking, _served) = held_ask(&shared, &[TERN], tray.seq()).await;

    let early = tokio::time::timeout(Duration::from_secs(1), answers.next_line()).await;
    assert!(
        early.is_err(),
        "nothing it asks of moved, so nothing is answered yet: {early:?}"
    );
    for _ in 0..6 {
        tokio::time::advance(Duration::from_secs(60)).await;
    }
    let moved = found(tray, &[line(12, json!({"draft": "no"}))], 2);
    assert_eq!(
        moved.moved, 1,
        "what a held ask is of stays kept for the room past five minutes, since it is \
         asked of while it is held"
    );
    let answer = tokio::time::timeout(Duration::from_secs(1), answers.next_line())
        .await
        .expect("answered once it moves")
        .expect("read")
        .expect("a line");
    let answer: Value = serde_json::from_str(&answer).expect("an answer");
    assert_eq!(
        answer["Ok"]["RoomSensed"]["lines"],
        json!([{"unit": format!("{TERN}/12"), "fields": {"draft": "no"}, "ends": false}]),
        "and told what moved: {answer}"
    );
}

// A worker's ask is held, and one of a change that lay unsensed is
// told nothing as it comes. The saying that says the change again as
// it was moves nothing, and is still the reading the worker waits on.
#[tokio::test(start_paused = true)]
async fn a_machines_held_ask_is_answered_as_a_change_that_lay_unsensed_is_said_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let change = format!("{TERN}/12");
    // A cell senses the change, it is read, and the cell goes.
    tray.stand(&one(&[&change]), 1_000);
    found(tray, &[line(12, json!({"draft": "no"}))], 2);
    tray.stand(&BTreeMap::new(), 3_000);
    let (mut answers, _asking, _served) = held_ask(&shared, &[&change], tray.seq()).await;
    let early = tokio::time::timeout(Duration::from_secs(1), answers.next_line()).await;
    assert!(
        early.is_err(),
        "what was read for the cell that went is told to no worker: {early:?}"
    );
    let again = found(tray, &[line(12, json!({"draft": "no"}))], 60);
    assert_eq!((again.same, again.moved), (1, 0), "said as it was");
    let answer = tokio::time::timeout(Duration::from_secs(1), answers.next_line())
        .await
        .expect("answered as the change is said again, not at the hold's next look")
        .expect("read")
        .expect("a line");
    let answer: Value = serde_json::from_str(&answer).expect("an answer");
    let told = answer["Ok"]
        .as_object()
        .and_then(|said| said.values().next());
    assert_eq!(
        told.map(|told| &told["lines"][0]["unit"]),
        Some(&json!(change)),
        "and told how the change stands: {answer}"
    );
}

#[tokio::test(start_paused = true)]
async fn what_a_held_ask_kept_lapses_once_its_asker_hangs_up() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let (answers, asking, served) = held_ask(&shared, &[TERN], tray.seq()).await;
    tokio::time::advance(Duration::from_secs(1)).await;

    drop((answers, asking));
    served.await.expect("the node lets the ask go");
    tokio::time::advance(Duration::from_secs(6 * 60)).await;

    let late = found(tray, &[line(12, json!({"draft": "no"}))], 2);
    assert_eq!(
        (late.moved, late.unwanted),
        (0, 1),
        "a room that hung up is held nothing, and what it asked of lapses"
    );
}

#[tokio::test(start_paused = true)]
async fn a_held_ask_nothing_moved_for_is_told_so_within_the_hour() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let (mut answers, _asking, _served) = held_ask(&shared, &[TERN], tray.seq()).await;

    let hour = Duration::from_secs(60 * 60 + 1);
    let answer = tokio::time::timeout(hour, answers.next_line())
        .await
        .expect("answered within the hour")
        .expect("read")
        .expect("a line");

    let answer: Value = serde_json::from_str(&answer).expect("an answer");
    assert_eq!(
        answer["Ok"]["RoomSensed"]["lines"],
        json!([]),
        "told that nothing moved: {answer}"
    );
}

// A worker machine whose cells let go of the one unit of a source
// they sensed stops asking of it. The ask its maker holds for it
// would keep that unit for up to an hour, and the maker's reader
// would read what nobody wants. The machine's later ask of the
// source, of nothing, ends the held one.
#[tokio::test(start_paused = true)]
async fn a_machines_later_ask_of_nothing_ends_its_held_ask_and_what_it_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    let (_held, _asking, _served) = held_ask(&shared, &[TERN], tray.seq()).await;
    tokio::time::advance(Duration::from_secs(1)).await;

    let (mut nothing, _left, _ended) = held_ask(&shared, &[], tray.seq()).await;
    let answer = tokio::time::timeout(Duration::from_secs(1), nothing.next_line()).await;
    assert!(
        matches!(answer, Ok(Ok(Some(_)))),
        "an ask of nothing waits on nothing, so it is answered at once: {answer:?}"
    );
    tokio::time::advance(Duration::from_secs(6 * 60)).await;

    let late = found(tray, &[line(12, json!({"draft": "no"}))], 2);
    assert_eq!(
        (late.moved, late.unwanted),
        (0, 1),
        "the held ask that came before keeps nothing in place of the later one"
    );
}
