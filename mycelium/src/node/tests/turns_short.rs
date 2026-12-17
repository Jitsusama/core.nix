//! The turns a node gives its resumed sessions, by what its look to
//! ease its machine last read of its memory. While that look holds
//! the machine short of memory one turn is given at a time, the next
//! as that one ends and none dropped; four go at once again from the
//! look that reads its memory clear for as long as the sessions it
//! asked to park stay asked. A look that reads memory to spare, its
//! processor over or not, and a node whose kernel says nothing of
//! its memory leave four turns at once.

use super::worker_machine_eases::short_of_its_memory;
use super::*;
use crate::node::turns::{AT_ONCE, Asked, LONGEST_TURN};

/// The sessions whose holders ask a turn, in the order they ask.
const RESUMED: [&str; 6] = ["s-a", "s-b", "s-c", "s-d", "s-e", "s-f"];

/// Skiff's node at `socket`, easing itself, knowing each of
/// [`RESUMED`] as a session that listened here before it went, so
/// the holder resuming each waits its turn.
async fn skiff_with_sessions_to_resume(socket: &Path) -> Shared<Memory> {
    let machine = easing_skiff_with(socket, &["remote"], &json!({}), &harbour_quests()).await;
    let at = jiff::Timestamp::now().to_string();
    for session in RESUMED {
        let said = heard_listening(session, &at);
        machine.store.start_here(session, said, false);
    }
    machine.read_sessions();
    machine
}

/// Has `machine`'s node look once to ease itself, `at`, by `easing`.
async fn looks(machine: &Shared<Memory>, easing: &mut Easing, at: jiff::Timestamp) {
    let onto = std::collections::BTreeSet::new();
    let sampler = easing::Sampler::default();
    let _ = machine
        .look_to_ease(easing, (&onto, None), sampler, at)
        .await;
}

/// Has the holder resuming each of `sessions` ask `machine`'s node
/// its turn, in that order: each session with its wait.
fn ask_turns<'a>(
    machine: &Shared<Memory>,
    sessions: &[&'a str],
) -> Vec<(&'a str, tokio::sync::oneshot::Receiver<()>)> {
    let asked = sessions.iter().map(|session| {
        let Asked::Wait { go, .. } = machine.ask_turn(session) else {
            panic!("{session} is a session its node knows, so its holder is kept a wait");
        };
        (*session, go)
    });
    asked.collect()
}

/// The sessions of `waits` given their turn since this was last
/// asked, in the order they asked.
fn given<'a>(waits: &mut [(&'a str, tokio::sync::oneshot::Receiver<()>)]) -> Vec<&'a str> {
    let given = waits
        .iter_mut()
        .filter_map(|(session, go)| go.try_recv().is_ok().then_some(*session));
    given.collect()
}

/// Has `machine`'s node look at its turns as at `then`, as a waiting
/// holder's look does: each turn begun [`LONGEST_TURN`] or more
/// before `then` is over, and the next waiting take the places left.
fn looks_at_turns(machine: &Shared<Memory>, then: tokio::time::Instant) {
    let mut inner = machine.lock();
    let sessions = inner.state.sessions();
    inner.turns.pass(&sessions, then);
}

// Four resumed sessions starting together are nothing to a machine
// with memory free, and stall what its person runs on one with
// little: so while the look that eases the machine holds it short,
// the node gives one turn at a time.
#[tokio::test]
async fn a_machine_short_of_memory_gives_one_turn_at_a_time_and_drops_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let machine = skiff_with_sessions_to_resume(&socket).await;
    over_its_processor(&socket);
    short_of_its_memory(&socket);
    looks(&machine, &mut Easing::default(), jiff::Timestamp::now()).await;
    let mut waits = ask_turns(&machine, &RESUMED[..5]);
    let asked = tokio::time::Instant::now();
    assert_eq!(
        given(&mut waits),
        RESUMED[..1],
        "of five that wait one goes, its machine read short of memory"
    );
    looks_at_turns(&machine, asked);
    assert_eq!(
        given(&mut waits),
        Vec::<&str>::new(),
        "and no other while that one's turn lasts"
    );
    let mut after = Vec::new();
    for ended in 1..5 {
        looks_at_turns(&machine, asked + LONGEST_TURN * ended);
        after.push(given(&mut waits));
    }
    assert_eq!(
        after,
        RESUMED[1..5].chunks(1).collect::<Vec<_>>(),
        "the next goes as each turn ends, one a look, and none is dropped"
    );
}

// The asks to park stand until the machine's readings have been clear
// of its memory limit for five minutes, and the turns go by the same
// reading: one short of that still gives one, and the look that
// reaches it gives four again, beside the one that runs.
#[tokio::test]
async fn a_machine_read_clear_of_its_memory_limit_again_gives_four_turns_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let machine = skiff_with_sessions_to_resume(&socket).await;
    over_its_processor(&socket);
    short_of_its_memory(&socket);
    let mut easing = Easing::default();
    let short_at = jiff::Timestamp::now();
    looks(&machine, &mut easing, short_at).await;
    let mut waits = ask_turns(&machine, &RESUMED);
    let asked = tokio::time::Instant::now();
    assert_eq!(
        given(&mut waits),
        RESUMED[..1],
        "of six that wait one goes, its machine read short of memory"
    );
    // Memory to spare from here on, as the kernel says it.
    over_its_processor(&socket);
    let clear_at = short_at + ease::COOL_FOR;
    let a_second_short = clear_at - jiff::SignedDuration::from_secs(1);
    looks(&machine, &mut easing, a_second_short).await;
    looks_at_turns(&machine, asked + LONGEST_TURN);
    assert_eq!(
        given(&mut waits),
        RESUMED[1..2],
        "a second short of five minutes clear, still one: the next as the first ends"
    );
    looks(&machine, &mut easing, clear_at).await;
    looks_at_turns(&machine, asked + LONGEST_TURN);
    assert_eq!(
        given(&mut waits),
        RESUMED[2..5],
        "read clear for the five minutes, three more go beside the one that runs"
    );
}

// The control: only memory is read, so a machine over its processor
// with memory to spare gives its turns as one no look was made on.
#[tokio::test]
async fn a_look_that_reads_memory_to_spare_leaves_four_turns_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let machine = skiff_with_sessions_to_resume(&socket).await;
    over_its_processor(&socket);
    looks(&machine, &mut Easing::default(), jiff::Timestamp::now()).await;
    let mut waits = ask_turns(&machine, &RESUMED[..5]);
    let asked = tokio::time::Instant::now();
    assert_eq!(
        given(&mut waits),
        RESUMED[..AT_ONCE],
        "four of the five go at once, its memory read as free"
    );
    looks_at_turns(&machine, asked + LONGEST_TURN);
    assert_eq!(
        given(&mut waits),
        RESUMED[AT_ONCE..5],
        "and the fifth once their turns are over"
    );
}

#[tokio::test]
async fn a_node_whose_kernel_says_nothing_of_its_memory_gives_four_turns_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let machine = skiff_with_sessions_to_resume(&socket).await;
    assert!(
        !procs_of(&socket).join("meminfo").exists(),
        "nothing is laid where its kernel would say its memory"
    );
    looks(&machine, &mut Easing::default(), jiff::Timestamp::now()).await;
    let mut waits = ask_turns(&machine, &RESUMED[..5]);
    assert_eq!(
        given(&mut waits),
        RESUMED[..AT_ONCE],
        "four of the five go at once, as on a node that makes no such look"
    );
}
