//! The beat a reader of the store's changes wakes for presence on: at
//! once where none was handed on just before, and once more as the
//! beat ends, however many came within it, while a message goes as it
//! is told and takes a change of presence held ahead of it.

use std::time::Duration;

use serde_json::json;
use tokio::time::{Instant, timeout, timeout_at};

use crate::store::{Beat, Change, Changes, Store, memory};

/// The beat, said here as PROTOCOL.md says it.
const BEAT: Duration = Duration::from_millis(500);

/// Writes `session`'s presence, as a session of this machine's does.
fn present(store: &memory::Memory, session: &str) {
    store.start_here(session, json!({ "session": session }), true);
}

/// What `changes` hands on next, which a test waits on no longer than
/// four beats, so a change never handed on fails it rather than holds
/// it for good.
async fn next(changes: &mut Changes) -> Option<Vec<Change>> {
    timeout(BEAT * 4, changes.gathered())
        .await
        .expect("a change is handed on within four beats")
}

/// Whether `changes` hands nothing on in the next four beats.
async fn quiet(changes: &mut Changes) -> bool {
    timeout(BEAT * 4, changes.gathered()).await.is_err()
}

/// A store and its changes, a change of presence handed on just now.
async fn handed_one() -> (memory::Memory, Changes) {
    let store = memory::Memory::default();
    let mut changes = store.changes().expect("a memory store tells its changes");
    present(&store, "s0");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    (store, changes)
}

/// Whether `began` was a beat ago, to the clock's own grain.
fn a_beat_since(began: Instant) -> bool {
    (BEAT..BEAT + Duration::from_millis(2)).contains(&began.elapsed())
}

/// Home's node was woken five times a second by its sessions' writes on
/// 6 December, each wake judging every session and reading each link's
/// living ones: however many come within a beat, they are one wake.
#[tokio::test(start_paused = true)]
async fn changes_of_presence_within_the_beat_are_handed_on_once_as_it_ends() {
    let (store, mut changes) = handed_one().await;
    let began = Instant::now();
    for session in ["s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10"] {
        present(&store, session);
    }
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(a_beat_since(began), "handed on as the beat ends");
    assert!(quiet(&mut changes).await, "and once, however many came");
}

/// The writes that cost home most of a core came about a fifth of a
/// second apart and never stopped: a beat that each write put off would
/// hand nothing on, and one that didn't start again as it ended would
/// hand on twice as often.
#[tokio::test(start_paused = true)]
async fn a_steady_run_of_writes_wakes_a_reader_twice_a_second() {
    let (store, mut changes) = handed_one().await;
    let began = Instant::now();
    let mut woken = 0;
    // A write each 130 ms, for a little under three seconds.
    for step in 1..=23 {
        present(&store, "s1");
        let until = began + Duration::from_millis(130) * step;
        if let Ok(told) = timeout_at(until, changes.gathered()).await {
            assert_eq!(told, Some(vec![Change::Presence]));
            woken += 1;
            tokio::time::sleep_until(until).await;
        }
    }
    assert_eq!(woken, 5, "once as each half second ends");
}

/// A reader told as the beat ends has read presence then, so what is
/// written next waits a beat from that, not from the one before.
#[tokio::test(start_paused = true)]
async fn a_change_handed_on_as_the_beat_ends_starts_the_next() {
    let (store, mut changes) = handed_one().await;
    present(&store, "s1");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    let again = Instant::now();
    present(&store, "s2");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(a_beat_since(again), "a beat after the last handed on");
}

#[tokio::test(start_paused = true)]
async fn a_message_goes_at_once_and_a_change_of_presence_behind_it_waits() {
    let (store, mut changes) = handed_one().await;
    let began = Instant::now();
    store.send_here("m1", json!({}));
    present(&store, "s1");
    assert_eq!(
        next(&mut changes).await,
        Some(vec![Change::Message("m1".to_owned())])
    );
    assert_eq!(
        began.elapsed(),
        Duration::ZERO,
        "a message waits on no beat"
    );
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(
        a_beat_since(began),
        "and what was held goes as the beat ends"
    );
}

/// A change of presence found behind a message, the beat over, goes
/// with it, and is one handed on: the next waits a beat from it.
#[tokio::test(start_paused = true)]
async fn a_change_of_presence_handed_on_behind_a_message_starts_a_beat() {
    let (store, mut changes) = handed_one().await;
    tokio::time::advance(BEAT).await;
    let later = Instant::now();
    store.send_here("m1", json!({}));
    present(&store, "s1");
    assert_eq!(
        next(&mut changes).await,
        Some(vec![Change::Message("m1".to_owned()), Change::Presence])
    );
    assert_eq!(later.elapsed(), Duration::ZERO, "both at once");
    present(&store, "s2");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(a_beat_since(later), "a beat after the one handed on");
}

/// A rescan has presence read whole, so nothing held is owed after it.
#[tokio::test(start_paused = true)]
async fn a_rescan_stands_for_a_change_of_presence_held() {
    let (store, mut changes) = handed_one().await;
    let began = Instant::now();
    present(&store, "s1");
    store.overflow();
    assert_eq!(next(&mut changes).await, Some(vec![Change::Rescan]));
    assert_eq!(began.elapsed(), Duration::ZERO, "a rescan waits on no beat");
    assert!(quiet(&mut changes).await, "the one held went with it");
}

/// A watch overflows when writes are dense, so a change of presence
/// right behind a rescan is the usual shape: the reader acts on the
/// rescan after both were told, and reads that write with it.
#[tokio::test(start_paused = true)]
async fn a_change_of_presence_behind_a_rescan_is_read_with_it() {
    let (store, mut changes) = handed_one().await;
    store.overflow();
    present(&store, "s1");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Rescan]));
    assert!(quiet(&mut changes).await, "nothing is owed for it");
}

/// A reader told of a rescan reads presence whole then, so a write
/// after it waits a beat as one after a change of presence does.
#[tokio::test(start_paused = true)]
async fn a_change_of_presence_told_after_a_rescan_waits_the_beat() {
    let (store, mut changes) = handed_one().await;
    tokio::time::advance(BEAT).await;
    let later = Instant::now();
    store.overflow();
    assert_eq!(next(&mut changes).await, Some(vec![Change::Rescan]));
    present(&store, "s1");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(a_beat_since(later), "a beat after the rescan");
}

/// The node and each link wait on their changes in a `select!`, which
/// drops the wait whenever another arm is taken.
#[tokio::test(start_paused = true)]
async fn a_wait_dropped_within_the_beat_loses_no_change_held() {
    let (store, mut changes) = handed_one().await;
    let began = Instant::now();
    present(&store, "s1");
    assert!(
        timeout(BEAT / 2, changes.gathered()).await.is_err(),
        "held until the beat ends"
    );
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(
        a_beat_since(began),
        "by the beat it came in, not the wait's"
    );
}

/// Nothing waits where nothing was handed on just before, so a lone
/// write, as a session's first is, is acted on as it is told; nor does
/// one told a beat after the last.
#[tokio::test(start_paused = true)]
async fn a_lone_change_of_presence_is_handed_on_at_once() {
    let store = memory::Memory::default();
    let mut changes = store.changes().expect("a memory store tells its changes");
    let began = Instant::now();
    present(&store, "s0");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert_eq!(
        began.elapsed(),
        Duration::ZERO,
        "the first waits on nothing"
    );
    tokio::time::advance(BEAT).await;
    let later = Instant::now();
    present(&store, "s1");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert_eq!(later.elapsed(), Duration::ZERO, "nor one a beat after");
}

/// A far end takes a worker's word only of a session it holds a
/// presence for, and lets one over 64 KiB go where it holds none: a
/// session's first write and its first word, told in that order within
/// a beat, are handed on in that order, the message waiting on nothing.
#[tokio::test(start_paused = true)]
async fn a_message_takes_a_change_of_presence_held_ahead_of_it() {
    let (store, mut changes) = handed_one().await;
    let began = Instant::now();
    present(&store, "s1");
    store.send_here("m1", json!({}));
    present(&store, "s2");
    assert_eq!(
        next(&mut changes).await,
        Some(vec![Change::Presence, Change::Message("m1".to_owned())])
    );
    assert_eq!(
        began.elapsed(),
        Duration::ZERO,
        "a message waits on no beat"
    );
    assert!(quiet(&mut changes).await, "and what was held went with it");
}

/// A reader ends as its store stops telling, and must not end owed a
/// change it was never handed.
#[tokio::test(start_paused = true)]
async fn a_change_of_presence_held_as_the_store_stops_telling_is_the_last_told() {
    let (store, mut changes) = handed_one().await;
    present(&store, "s1");
    drop(store);
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert_eq!(next(&mut changes).await, None);
}

/// The beat runs from the last handed on, not from the write held: a
/// write 200 ms into it waits the 300 ms left, not a half second more.
#[tokio::test(start_paused = true)]
async fn a_change_of_presence_held_goes_a_beat_after_the_last_not_after_its_write() {
    let (store, mut changes) = handed_one().await;
    let began = Instant::now();
    tokio::time::advance(Duration::from_millis(200)).await;
    present(&store, "s1");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(a_beat_since(began), "300 ms after the write held");
}

/// A change of presence that went ahead of a message is one handed on,
/// so the next waits a beat from the message: where messages come
/// between the writes, presence is handed on with each.
#[tokio::test(start_paused = true)]
async fn a_change_of_presence_taken_ahead_of_a_message_starts_a_beat() {
    let (store, mut changes) = handed_one().await;
    tokio::time::advance(Duration::from_millis(200)).await;
    present(&store, "s1");
    store.send_here("m1", json!({}));
    let went = Instant::now();
    assert_eq!(
        next(&mut changes).await,
        Some(vec![Change::Presence, Change::Message("m1".to_owned())])
    );
    assert_eq!(went.elapsed(), Duration::ZERO, "with the message, at once");
    present(&store, "s2");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(a_beat_since(went), "a beat after the one the message took");
}

/// What a machine says and carries go as told and are no word of a
/// session's, so neither waits on the beat nor takes the one held.
#[tokio::test(start_paused = true)]
async fn what_a_machine_says_and_carries_takes_no_change_of_presence_held() {
    let (telling, told) = tokio::sync::mpsc::unbounded_channel();
    let mut changes = Changes {
        changes: told,
        keep: Box::new(()),
        beat: Beat::default(),
    };
    let tell = |change: Change| telling.send(change).expect("the change is told");
    tell(Change::Presence);
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    let began = Instant::now();
    tell(Change::Presence);
    tell(Change::Machine("wren".to_owned()));
    tell(Change::Carries("wren".to_owned()));
    assert_eq!(
        next(&mut changes).await,
        Some(vec![
            Change::Machine("wren".to_owned()),
            Change::Carries("wren".to_owned())
        ])
    );
    assert_eq!(began.elapsed(), Duration::ZERO, "neither waits on the beat");
    assert_eq!(next(&mut changes).await, Some(vec![Change::Presence]));
    assert!(a_beat_since(began), "and the one held goes as it ends");
}
