//! The node's lock while the day's messages are folded into ties: let
//! go, so every other reader of the node goes on while a fold reads.
//! Held by what another thread does with the lock meanwhile, against
//! what it does while the same messages are folded with no lock at
//! all, and not by a clock: `tests/ties.rs` held the taking of the messages to 5 ms of
//! the processor's time until 8 December 2026, which a room at a load
//! near its cores went past with nothing wrong, and which never ran
//! the node's own fold.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use super::*;

/// How many times the cells talk before the fold, each way: a day's
/// talk long enough that a fold of it is far longer than the taking
/// and letting go of a lock.
const TALKS: usize = 3_000;

/// How many times another thread must take the lock while the same
/// messages are folded apart from the node, with the lock certainly
/// free, for that turn to be judged: fewer, and it was hardly run at
/// all on a machine busy with a whole suite, so the turn says nothing.
const RAN_AT_LEAST: usize = 10_000;

/// The share of those takes it must have within the node's own fold
/// of the same messages, as one in so many. A fold that reads with
/// the lock let go lets it in about as often as the fold apart does;
/// one that held the lock as it read lets it in only before it takes
/// the lock and after it lets it go, one time in some four hundred
/// (864 against 305,211 on a room, 8 December 2026).
const ONE_IN: usize = 4;

/// How many turns are tried at most while none has yet shown the lock
/// free: on a busy machine the other thread may run through one fold
/// and not the other.
const TURNS_AT_MOST: i64 = 50;

// By hand: with `Shared::ties_named` folding `state.messages()` under
// the lock it takes, in place of what `shared_messages` gave it once
// let go, the other reader takes the lock within the node's fold one
// time in four hundred of those it takes within the fold apart, on
// every turn, and this fails.
#[tokio::test]
async fn the_nodes_lock_is_free_while_a_fold_reads_the_days_messages() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [
        ("s-kelp", "KELP01", json!({}), true),
        ("s-tern", "TERN01", json!({}), true),
    ];
    let (shared, store) = skiff_woven(dir.path(), &present);
    for _ in 0..TALKS {
        talked(&store, "TERN01", "KELP01");
    }
    shared.read_messages();
    let who = shared.who();
    let now = jiff::Timestamp::now().as_millisecond();
    assert!(
        !shared.ties_named(&who, now).ties.is_empty(),
        "the day's talk folds into ties"
    );

    let inner = Arc::clone(&shared.inner);
    let (folding, done) = (AtomicBool::new(false), AtomicBool::new(false));
    let (free, beats) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let mut shown = (0, 0);
    std::thread::scope(|scope| {
        // Another reader of the node: it takes the lock and lets it go,
        // over and over, counting each time it had it within a fold.
        scope.spawn(|| {
            while !done.load(Ordering::SeqCst) {
                let held = inner
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if folding.load(Ordering::SeqCst) {
                    free.fetch_add(1, Ordering::SeqCst);
                }
                drop(held);
                beats.fetch_add(1, Ordering::SeqCst);
                std::hint::spin_loop();
            }
        });
        // How often the other reader had the lock while `fold` ran.
        let within = |fold: &dyn Fn()| {
            free.store(0, Ordering::SeqCst);
            folding.store(true, Ordering::SeqCst);
            fold();
            folding.store(false, Ordering::SeqCst);
            free.load(Ordering::SeqCst)
        };
        for turn in 1..=TURNS_AT_MOST {
            // Once the other reader is seen to run, so a fold isn't
            // over before it began.
            let before = beats.load(Ordering::SeqCst);
            while beats.load(Ordering::SeqCst) == before {
                std::thread::yield_now();
            }
            // A minute on each turn, so the day's messages are folded
            // anew and not answered from the fold before.
            let at = now + turn * 60_000;
            // The same fold apart from the node, whose lock nothing
            // of it holds: what a free lock lets the other reader do
            // in a fold's time, on this machine as busy as it is now.
            let taken = shared.lock().state.shared_messages();
            let apart = within(&|| {
                drop(tie::records(talk(
                    taken.iter().map(AsRef::as_ref),
                    &who,
                    at,
                )));
            });
            let nodes = within(&|| drop(shared.ties_named(&who, at)));
            shown = (nodes, apart);
            if apart >= RAN_AT_LEAST && nodes * ONE_IN >= apart {
                break;
            }
        }
        done.store(true, Ordering::SeqCst);
    });
    let (nodes, apart) = shown;
    eprintln!(
        "another reader took the node's lock {nodes} times within the node's fold of {} \
         messages, and {apart} times within the same fold apart from it",
        2 * TALKS
    );
    assert!(
        apart >= RAN_AT_LEAST && nodes * ONE_IN >= apart,
        "another reader took the node's lock {nodes} times within the node's fold and \
         {apart} times within the same fold apart from the node, on the last of \
         {TURNS_AT_MOST} turns: the fold holds the lock while it reads, or the other \
         reader was never run"
    );
}
