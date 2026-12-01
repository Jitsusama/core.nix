//! How `ready --wait` asks again while its change is held for its turn:
//! each hold marks the ask that said it, the wait asks again while the
//! last ask was marked, and a hold is said once rather than on every ask.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// How often `ready`, holding a change for its turn, asks again: often
/// enough that a turn ending is heard within a minute, while each ask
/// fetches main only once.
pub const ASK_AGAIN: u64 = 30;

/// Whether the last ask held its change for its turn, as [`hold`] marks
/// it, which [`ready_in_turn`] reads to know whether to ask again.
static HELD: AtomicBool = AtomicBool::new(false);

/// What the last hold said, up to how long it has left, so asking again
/// says a hold once rather than each time.
static SAID: Mutex<String> = Mutex::new(String::new());

/// What the last hold kept in answers.jsonl said, apart from [`SAID`],
/// since boarding and running again say a hold they keep no line for, and
/// a later ask held the same way must still keep its one.
static KEPT: Mutex<String> = Mutex::new(String::new());

/// Asks `ready` until it ends other than held for its turn, as `held` says
/// after each ask, waiting [`ASK_AGAIN`] seconds through `wait` between
/// asks. A hold ends by itself within `PATIENCE` and `GRACE` (`turn.rs`),
/// so after `longest` seconds of waiting the last answer stands, held or
/// not.
pub fn in_turn<T>(
    mut ready: impl FnMut() -> T,
    held: &dyn Fn() -> bool,
    wait: &mut dyn FnMut(u64),
    longest: u64,
) -> T {
    let mut waited = 0;
    loop {
        let said = ready();
        if !held() || waited >= longest {
            return said;
        }
        wait(ASK_AGAIN);
        waited += ASK_AGAIN;
    }
}

/// Asks `ready` as [`in_turn`] does, reading whether each ask was held
/// from what [`hold`] marked during it, so a change held for an earlier
/// gate or for a reader of the kit asks again until its turn ends. A wait
/// that ends at `longest` still held says so, since its last hold's words
/// were said long before and the caller would read only a failure.
pub fn ready_in_turn<T>(
    mut ready: impl FnMut() -> T,
    wait: &mut dyn FnMut(u64),
    longest: u64,
) -> T {
    let said = in_turn(
        || {
            HELD.store(false, Ordering::Relaxed);
            ready()
        },
        &|| HELD.load(Ordering::Relaxed),
        wait,
        longest,
    );
    if HELD.load(Ordering::Relaxed) {
        eprintln!(
            "merge-net: this one waited {} minutes and is still held; ask again, or merge \
             what holds it first",
            longest / 60
        );
    }
    said
}

/// Clears whatever this ask marked held before it went, so a hold a
/// caller only asked after on the way, or one said before a pass, never
/// keeps [`ready_in_turn`] asking a change that may merge.
pub fn went() {
    HELD.store(false, Ordering::Relaxed);
}

/// Marks this ask as held for its turn, for [`ready_in_turn`], and says
/// whether `why` differs from the hold said before, up to how long it has
/// left, so asking again says a hold once rather than each time.
pub fn hold(why: &str) -> bool {
    HELD.store(true, Ordering::Relaxed);
    first_in(&SAID, why)
}

/// Keeps the hold `why` through `keep` unless the hold last kept in
/// answers.jsonl said the same, up to how long it has left, so a hold is
/// kept once however often it's asked. It counts as kept only once
/// `keep` says its line was written, so a failed write is tried again on
/// the next ask rather than lost for the rest of the wait.
pub fn keep_once(why: &str, keep: impl FnOnce() -> bool) -> bool {
    let hold = up_to_its_time(why);
    let mut last = KEPT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if *last == hold || !keep() {
        return false;
    }
    *last = hold;
    true
}

/// Whether `why`, up to how long it has left, differs from what `last`
/// holds, which it then holds.
fn first_in(last: &Mutex<String>, why: &str) -> bool {
    let hold = up_to_its_time(why);
    let mut last = last
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if *last == hold {
        return false;
    }
    *last = hold;
    true
}

/// A hold's words up to how long it has left, which change on every ask.
fn up_to_its_time(why: &str) -> String {
    why.split("; this one waits")
        .next()
        .unwrap_or(why)
        .to_owned()
}
