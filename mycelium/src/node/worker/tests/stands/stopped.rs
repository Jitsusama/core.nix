//! What a worker's node keeps toward waking its parked sessions
//! ([`super::rouse`]) across a stop longer than the hour a floor is
//! held back by, and how the floor it keeps in its first minutes
//! stands and moves on.
//!
//! A node started again reads its clock, not a test's, so the lines
//! here are sent near now.

use std::fs;
use std::time::Duration;

use super::super::reads;
use super::rouse::{kept, looked, more_parked, parked_worker_machine, timed};
use super::roused::{floor_kept, sent, started_again};
use crate::node::Shared;
use crate::store::memory::Memory;

/// Rewrites the floor the node of `shared` kept beside its holds to
/// `back` milliseconds before now, what it settled left as it is.
/// Answers that floor.
fn floor_left(shared: &Shared<Memory>, back: i64) -> i64 {
    let roused = shared.held.join("roused");
    let said = fs::read_to_string(&roused).unwrap_or_default();
    let pairs = said.split_once('\n').map_or("", |(_, pairs)| pairs);
    let floor = jiff::Timestamp::now().as_millisecond() - back;
    fs::write(&roused, format!("until {floor}\n{pairs}")).expect("a floor that far back");
    floor
}

// Round council-20261207T030013611-000084 (F11): in a node's first
// minutes a line owed a seat still held the floor by the hour at
// most, where one yet to be judged holds it as far back as the node
// before left it. What a seat is owed is kept in the node's memory
// alone, and a line owed may be let go of those yet to be judged.
// So after a stop of more than seventy minutes, a seat the minute's
// count left unwoken was passed over by a node started before the
// minute was out, and slept on its line.
#[tokio::test(start_paused = true)]
async fn a_session_the_count_left_after_a_long_stop_is_woken_by_the_node_started_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = reads::worker_machine(dir.path(), None);
    let wakes = more_parked(&before, 7);
    before.read_sessions();
    looked(&before).await;
    // The node before left its floor two hours back. While none
    // ran, a line landed for each of seven parked sessions ninety minutes
    // back, and 257 after them for a session that isn't here.
    floor_left(&before, 7_200_000);
    for n in 0..7 {
        let session = format!("@HELD{n}");
        kept(&before, &sent(5_400_000 + n * 1_000, &[session.as_str()]));
    }
    for n in 0..257 {
        kept(&before, &sent(1_800_000 + n * 1_000, &["@9WRKR9"]));
    }
    let woken = || wakes.iter().filter(|wake| wake.exists()).count();

    let apart = tempfile::tempdir().expect("a temporary folder");
    let second = started_again(apart.path(), &before).await;
    assert_eq!(woken(), 6, "a minute's count is six");
    let later = tempfile::tempdir().expect("a temporary folder");
    let third = started_again(later.path(), &second).await;
    // The minute's count outlasts the start, so it is woken as the
    // count next allows.
    tokio::time::advance(Duration::from_secs(60)).await;
    timed(&third).await;
    assert_eq!(
        woken(),
        7,
        "the seat the count left is passed over by the node started next"
    );
}

// Round council-20261207T035951752-000089 (F24), and the desk's
// word on it: the count of seats woken in a minute bounds how fast
// seats start on a room, each start spending the person's budget
// and the room's load on a line any sender may lay. It was kept in
// the node's memory alone, so each start began it at nought: a node
// started again and again woke six more seats at every start. The
// wakes of the last minute are kept beside the holds with what was
// settled, and a node started within that minute counts them.
#[tokio::test(start_paused = true)]
async fn the_count_of_sessions_woken_in_a_minute_outlasts_a_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = reads::worker_machine(dir.path(), None);
    let wakes = more_parked(&before, 7);
    before.read_sessions();
    looked(&before).await;
    // The node before left its floor ten minutes back, and a line
    // landed for each of seven parked sessions while none ran.
    floor_left(&before, 600_000);
    for n in 0..7 {
        let session = format!("@HELD{n}");
        kept(&before, &sent(300_000 - n * 1_000, &[session.as_str()]));
    }
    let woken = || wakes.iter().filter(|wake| wake.exists()).count();

    let apart = tempfile::tempdir().expect("a temporary folder");
    let second = started_again(apart.path(), &before).await;
    assert_eq!(woken(), 6, "a minute's count is six");
    let later = tempfile::tempdir().expect("a temporary folder");
    let third = started_again(later.path(), &second).await;
    assert_eq!(
        woken(),
        6,
        "a node started within the minute began its count of wakes at nought"
    );
    tokio::time::advance(Duration::from_secs(60)).await;
    timed(&third).await;
    assert_eq!(
        woken(),
        7,
        "the seat the count left is woken once the minute is out"
    );
}

// Round council-20261207T030013611-000084 (F3, F4): in a node's
// first minutes a line yet to be judged holds the floor where the
// node before left it, no further back though the line was sent
// before that, and no nearer; and once those minutes end the floor
// moves on, so a node started after reads the stop's lines no more.
#[tokio::test(start_paused = true)]
async fn a_floor_held_where_the_node_before_left_it_moves_on_as_the_first_minutes_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, _holdings) = parked_worker_machine(dir.path()).await;
    // The node before left its floor twenty minutes back. Two lines
    // landed for a session that isn't here while none ran: one sent five
    // minutes before that floor, and one five minutes after.
    let left = floor_left(&before, 1_200_000);
    kept(&before, &sent(1_500_000, &["@9WRKR9"]));
    kept(&before, &sent(900_000, &["@9WRKR9"]));
    let apart = tempfile::tempdir().expect("a temporary folder");
    let second = started_again(apart.path(), &before).await;
    assert_eq!(
        floor_kept(&second),
        left,
        "a line yet to be judged holds the floor elsewhere than the node before left it"
    );

    tokio::time::advance(Duration::from_secs(300)).await;
    second.read_sessions();
    looked(&second).await;
    let now = jiff::Timestamp::now().as_millisecond();
    assert!(
        floor_kept(&second) > now - 60_000,
        "past a node's first minutes a line no seat is owed holds the floor back {} ms",
        now - floor_kept(&second)
    );
}
