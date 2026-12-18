//! A session carried from one worker to another, which comes up on
//! the second before it ends on the first: whose word of it a home
//! node keeps, by the carries each worker's node told of, and what
//! the first worker's words of it come to after.
//!
//! Skiff is the home node, tern and wren its workers. Lane01 stands
//! through one of them as a case opens, and the carries a worker's
//! node told are laid under its name once its link has opened, since
//! a worker's link lets go of what stood there as it opens.

use std::sync::atomic::AtomicUsize;

use super::*;

/// When the earlier of two carries was ordered, as its line says it.
const EARLIER: &str = "2026-12-01T05:00:00Z";

/// When the later of two carries was ordered, as its line says it.
const LATER: &str = "2026-12-01T05:10:00Z";

/// The line a worker's node tells of its carry of lane01 from
/// `from` to `to`, ordered at `at`.
fn went(from: &str, to: &str, at: &str) -> Value {
    json!({"session": "lane01", "address": "SAK9FZ", "from": from, "to": to, "at": at,
           "left": true})
}

/// A worker's link to skiff as a case holds it: what keeps it
/// standing, and what the worker says over.
type Worker = (HeldLink, WriteHalf<DuplexStream>);

/// The link of `worker` to skiff, a home node, opened and heard:
/// the worker has said a session of its own, named for it, and
/// skiff keeps that.
async fn linked(skiff: &Memory, dir: &std::path::Path, worker: &str) -> Worker {
    let (end, reading, mut writing) = home_over(skiff.clone(), true, dir);
    says(&mut writing, &opening(worker)).await;
    let own = format!("{worker}s");
    says(&mut writing, &[present(&own)]).await;
    until(skiff, |store| standing(store, &own)).await;
    ((end, reading), writing)
}

/// Tern's and wren's links to skiff, in that order, with lane01
/// standing through `first` of the two, which said it.
async fn lane_through(skiff: &Memory, dir: &std::path::Path, first: &str) -> (Worker, Worker) {
    let mut tern = linked(skiff, dir, "tern").await;
    let mut wren = linked(skiff, dir, "wren").await;
    let writing = if first == "tern" {
        &mut tern.1
    } else {
        &mut wren.1
    };
    says(writing, &[lane()]).await;
    until(skiff, |store| through(store, "lane01", first)).await;
    (tern, wren)
}

/// The worker says `frames` over `writing` and then a session named
/// `heard`, which skiff keeps: a link takes what it hears in order,
/// so each of `frames` is judged by then.
async fn says_and_is_heard(
    skiff: &Memory,
    writing: &mut WriteHalf<DuplexStream>,
    frames: &[Frame],
    heard: &str,
) {
    says(writing, frames).await;
    says(writing, &[present(heard)]).await;
    until(skiff, |store| standing(store, heard)).await;
}

/// Lane01 stands through tern, whose node told of its carry to
/// wren, and wren has spoken for it: what holds the two links and
/// what each worker says over.
async fn carried_to_wren(skiff: &Memory, dir: &std::path::Path) -> (Worker, Worker) {
    let (tern, mut wren) = lane_through(skiff, dir, "tern").await;
    skiff
        .put_told_carries("tern", &[went("tern", "wren", EARLIER)])
        .expect("tern's carries told");
    says_and_is_heard(skiff, &mut wren.1, &[lane()], "spoken").await;
    (tern, wren)
}

/// Which machine `store` keeps lane01 through, where it keeps it.
fn lane_stands_through(store: &Memory) -> Option<String> {
    let kept = store.presences();
    let one = kept.iter().find(|one| one.session == "lane01");
    one.and_then(|one| one.elsewhere.clone())
}

// A session comes up on the worker it is carried to before it ends
// on the one it left, and a home node holds that one's word of its
// end twenty seconds for a flap's return. Held to that end, the
// session read at home as on the machine it had left for those
// twenty seconds and a look after each carry. The second worker's
// word, with the first's own word of the carry to it, is the
// session's arrival, and it stands through the second from then.
#[tokio::test(start_paused = true)]
async fn a_session_a_worker_told_it_carried_to_another_stands_through_that_one_as_it_speaks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let before = crate::lines::said().len();
    let _links = carried_to_wren(&skiff, dir.path()).await;

    assert_eq!(
        lane_stands_through(&skiff).as_deref(),
        Some("wren"),
        "which worker the session stands through once the one it was carried to spoke \
         for it, the one it left having said no end: {:?}",
        said_past(before, "lane01")
    );
}

// The first worker's word of the session goes and the second's is
// kept with nothing awaited between, so no change of presence the
// store tells finds the session standing through neither: nothing
// read by those changes says it ended and came back.
#[tokio::test(start_paused = true)]
async fn a_session_carried_between_two_workers_reads_as_ended_at_no_change_between() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (_tern, mut wren) = lane_through(&skiff, dir.path(), "tern").await;
    skiff
        .put_told_carries("tern", &[went("tern", "wren", EARLIER)])
        .expect("tern's carries told");
    let mut changes = skiff.changes().expect("a memory store tells its changes");
    let watched = skiff.clone();
    let gone = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&gone);
    let _watch = tokio::spawn(async move {
        while changes.changes.recv().await.is_some() {
            if !standing(&watched, "lane01") {
                counted.fetch_add(1, Ordering::SeqCst);
            }
        }
    });

    says_and_is_heard(&skiff, &mut wren.1, &[lane()], "spoken").await;
    assert_eq!(
        (
            lane_stands_through(&skiff).as_deref(),
            gone.load(Ordering::SeqCst)
        ),
        (Some("wren"), 0),
        "which worker the session stands through, and at how many changes of presence it \
         stood through none"
    );
}

// The worker a session left says its end after, and the home node
// holds that end its twenty seconds as any end said: the store
// keeps the session through the other worker by then, and an end
// carried out of a session a machine no longer carries ends
// nothing.
#[tokio::test(start_paused = true)]
async fn the_end_the_worker_it_left_says_after_ends_nothing_of_a_session_carried_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (mut tern, mut wren) = carried_to_wren(&skiff, dir.path()).await;
    let arrived = lane_stands_through(&skiff);

    says(&mut tern.1, &[ends("lane01")]).await;
    passes(&skiff, &mut wren.1, ENDS_AFTER + LOOK_EVERY * 3, "later").await;
    assert_eq!(
        (arrived.as_deref(), lane_stands_through(&skiff).as_deref()),
        (Some("wren"), Some("wren")),
        "which worker the session stood through as the one it was carried to spoke, and \
         which once the end the one it left said was held out and carried out: {:?}",
        skiff.gone()
    );
}

// The worker a session left may speak for it again before it says
// its end, as a session's presence changes while it quits. That
// word is of a session standing through another worker, whose node
// told of no carry back: it waits as any such word does, takes
// nothing back, and goes as the worker says the session's end.
#[tokio::test(start_paused = true)]
async fn a_word_the_worker_it_left_says_after_takes_nothing_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (mut tern, mut wren) = carried_to_wren(&skiff, dir.path()).await;
    let arrived = lane_stands_through(&skiff);

    let again = with(lane(), "title", json!("quitting"));
    says_and_is_heard(&skiff, &mut tern.1, &[again], "quit").await;
    let said_again = lane_stands_through(&skiff);
    says(&mut tern.1, &[ends("lane01")]).await;
    passes(&skiff, &mut wren.1, ENDS_AFTER + LOOK_EVERY * 3, "later").await;
    assert_eq!(
        [
            arrived.as_deref(),
            said_again.as_deref(),
            lane_stands_through(&skiff).as_deref()
        ],
        [Some("wren"); 3],
        "which worker the session stood through as the one it was carried to spoke, once \
         the one it left spoke for it again, and once that one's end of it was carried out"
    );
}

// A session carried to a worker and back within a day has a carry
// told by each: the newer says where it went last. So the worker it
// came back to takes it by the other's newer word, and that other,
// speaking for it again before it says its end, takes nothing back
// by the older carry that brought the session to it.
#[tokio::test(start_paused = true)]
async fn a_session_carried_back_stands_by_the_newer_of_the_carries_the_two_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (mut tern, mut wren) = lane_through(&skiff, dir.path(), "wren").await;
    skiff
        .put_told_carries("tern", &[went("tern", "wren", EARLIER)])
        .expect("tern's carries told");
    skiff
        .put_told_carries("wren", &[went("wren", "tern", LATER)])
        .expect("wren's carries told");

    says_and_is_heard(&skiff, &mut tern.1, &[lane()], "back").await;
    let came_back = lane_stands_through(&skiff);
    let again = with(lane(), "title", json!("quitting"));
    says_and_is_heard(&skiff, &mut wren.1, &[again], "quit").await;
    assert_eq!(
        (came_back.as_deref(), lane_stands_through(&skiff).as_deref()),
        (Some("tern"), Some("tern")),
        "which worker the session stood through as the one it was carried back to spoke, \
         and which once the one it left spoke for it again"
    );
}

// A carry that fails after the session came up where it went ends
// it there, and it runs on where it was. A word the worker it never
// left said meanwhile waited on the other's end, as a word of a
// session standing through another worker does, and is kept as
// that end is carried out, so the session stands through the worker
// it runs on.
#[tokio::test(start_paused = true)]
async fn a_session_whose_carry_failed_stands_through_the_worker_it_never_left_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (mut tern, mut wren) = carried_to_wren(&skiff, dir.path()).await;
    let arrived = lane_stands_through(&skiff);

    let again = with(lane(), "title", json!("carrying on"));
    says_and_is_heard(&skiff, &mut tern.1, &[again], "stayed").await;
    says(&mut wren.1, &[ends("lane01")]).await;
    passes(&skiff, &mut wren.1, ENDS_AFTER + LOOK_EVERY * 3, "later").await;
    until(&skiff, |store| through(store, "lane01", "tern")).await;
    assert_eq!(
        (arrived.as_deref(), lane_stands_through(&skiff).as_deref()),
        (Some("wren"), Some("tern")),
        "which worker the session stood through as the one it was carried to spoke, and \
         which once that one's end of it was carried out"
    );
}

/// Lane01 stands through tern, whose node told `terns` and wren's
/// `wrens`, and wren has spoken for it: which worker it stands
/// through then, and the lines since the case opened that say
/// wren's word waits on tern's end.
async fn spoken_for_by_wren(terns: &[Value], wrens: &[Value]) -> (Option<String>, Vec<String>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let before = crate::lines::said().len();
    let (_tern, mut wren) = lane_through(&skiff, dir.path(), "tern").await;
    skiff
        .put_told_carries("tern", terns)
        .expect("tern's carries told");
    skiff
        .put_told_carries("wren", wrens)
        .expect("wren's carries told");
    says_and_is_heard(&skiff, &mut wren.1, &[lane()], "spoken").await;
    let waits = said_past(
        before,
        "wren spoke for lane01, which stands through tern, so it is held back",
    );
    (lane_stands_through(&skiff), waits)
}

// Only the first worker's own word of the session's carry to the
// worker that speaks lets that one in ahead of the first's end. A
// carry it told to another machine, one of another session, and one
// that says no time it was ordered at, which can't be read against a
// carry back, each leave the second worker's word waiting on the
// first's end, as a word does where no carry was told at all.
#[tokio::test(start_paused = true)]
async fn a_word_waits_on_the_first_workers_end_where_it_told_no_carry_of_the_session_to_it() {
    let mut another = went("tern", "wren", EARLIER);
    another["session"] = json!("lane02");
    let mut untimed = went("tern", "wren", EARLIER);
    untimed
        .as_object_mut()
        .expect("a carry's line is an object")
        .remove("at");
    let told = [
        ("no carry", Vec::new()),
        ("a carry to another", vec![went("tern", "gull", EARLIER)]),
        ("another session's carry", vec![another]),
        ("a carry of no time", vec![untimed]),
    ];
    for (which, terns) in told {
        let (through, waits) = spoken_for_by_wren(&terns, &[]).await;
        assert_eq!(
            (through.as_deref(), waits.len()),
            (Some("tern"), 1),
            "which worker the session stands through, and how often the log says the \
             second's word waits, where the first told {which}: {waits:?}"
        );
    }
}

// A worker that carried the session back to the one it came from
// told a carry newer than the one that brought it. Its word of the
// session, said again after, is of a session that left it: the
// older carry to it lets it in for nothing, and its word waits.
#[tokio::test(start_paused = true)]
async fn a_word_waits_where_the_worker_that_speaks_told_a_newer_carry_of_the_session_back() {
    let terns = [went("tern", "wren", EARLIER)];
    let wrens = [went("wren", "tern", LATER)];
    let (through, waits) = spoken_for_by_wren(&terns, &wrens).await;
    assert_eq!(
        (through.as_deref(), waits.len()),
        (Some("tern"), 1),
        "which worker the session stands through, and how often the log says the word \
         of the worker it left waits: {waits:?}"
    );
}

// A worker's node reads its own session as ended for a moment
// inside a carry, says so, and says the session again, before the
// session has come up where it goes. The carry it told moves
// nothing by itself: the end is held and taken back as any is, and
// the session stands through the worker it is still on.
#[tokio::test(start_paused = true)]
async fn a_flap_before_the_second_worker_speaks_leaves_the_session_through_the_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = Memory::default();
    let (mut tern, _wren) = lane_through(&skiff, dir.path(), "tern").await;
    skiff
        .put_told_carries("tern", &[went("tern", "wren", EARLIER)])
        .expect("tern's carries told");

    says(&mut tern.1, &[ends("lane01")]).await;
    passes(&skiff, &mut tern.1, ENDS_AFTER / 2, "flapped").await;
    let held = lane_stands_through(&skiff);
    says(&mut tern.1, &[lane()]).await;
    passes(&skiff, &mut tern.1, ENDS_AFTER + LOOK_EVERY * 3, "later").await;
    assert_eq!(
        (held.as_deref(), lane_stands_through(&skiff).as_deref()),
        (Some("tern"), Some("tern")),
        "which worker the session stood through while its end was held, and which once \
         the time that end was held for had passed: {:?}",
        skiff.gone()
    );
}
