//! `ready` waits its turn behind the run it started at the head it is
//! asked of.
//!
//! Where a head's pass is stale `ready` starts changed-checks at it,
//! in the tree asked from, and that run speaks for the head: nothing
//! narrower is weighed over it (`overlap.rs`). Until 8 December an ask
//! made while it went said so and ended, and its writer asked again
//! once the run had: a line that asked nothing of them but to wait,
//! and one of three causes ruled quiet that day.
//!
//! So `ready` waits for that run itself, saying that it does and, each
//! [`SAYS`], that it still does, and then answers as it would have
//! been asked again: a run that passed is the head's own pass, and one
//! that didn't is said as it was. It waits [`MOST`] by the clock at
//! the longest, where such a run takes a quarter hour or more
//! (`rerun.rs`), and then says the run still goes and ends the ask
//! with no yes. The wait holds nothing and starts nothing, so an asker
//! who stops it, or whose own bound does, loses nothing but the wait.
//!
//! Only that run, seen going, is waited for (`rerun::goes`). A gate
//! that goes in the tree names no head, so waiting for one would hold
//! every ask made from its tree, and a yes that took seconds would
//! take the gate's time or be lost to it (council 000057, F2). A run
//! started from another tree and one stopped with no ending in its log
//! give no sign of their end. Each speaks for the head still, and is
//! said as before. Nor is a run this ask starts waited for: that ask
//! says the run was started, and the next one waits.
//!
//! A manager that gives no answer as the ask begins leaves the head
//! told as before, since nothing says a run goes. One that gives none
//! while the wait is under way is asked again at the next look: read
//! as the run's end, the ask would go on to say of a run still going
//! that it didn't pass or can't be asked after (000057, F1).

use std::time::{Duration, Instant};

use crate::rerun::Seen;

/// How long `ready` waits for a run to end, at the longest.
const MOST: Duration = Duration::from_mins(45);

/// How long it rests between asking whether the run still goes.
const EACH: Duration = Duration::from_secs(10);

/// How long it waits between saying that it still does: an asker that
/// bounds the ask, or a person who watches it, reads a wait that says
/// nothing as one that hangs.
const SAYS: Duration = Duration::from_mins(5);

/// How a wait for the run at a head ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    /// No run was seen going: nothing was waited for or said.
    Nothing,
    /// The run ended within the wait.
    Ended,
    /// The run still goes after the longest wait, and was said to.
    Still,
}

/// What a wait asks of `ready` and its machine.
pub struct Turn<'a> {
    /// Whether the run is seen going at the head.
    pub goes: &'a dyn Fn() -> Seen,
    /// Rest this long.
    pub rests: &'a dyn Fn(Duration),
    /// How long it has been since the wait began.
    pub since: &'a dyn Fn() -> Duration,
    /// Tell the asker this.
    pub tells: &'a dyn Fn(&str),
}

/// Wait while the run `ready` started at the head `short` names goes,
/// as `turn` says it, and say how the wait ended.
pub fn wait(short: &str, turn: &Turn) -> Waited {
    if (turn.goes)() != Seen::Going {
        return Waited::Nothing;
    }
    let most = MOST.as_secs() / 60;
    (turn.tells)(&format!(
        "merge-net's own run of changed-checks at {short} goes in this tree: this ask \
         waits for it to end, {most} minutes at the longest, and answers then; stopping \
         the ask stops no run"
    ));
    let mut said = Duration::ZERO;
    loop {
        (turn.rests)(EACH);
        // A manager that gives no answer now says nothing of the run's
        // end, so it is asked again at the next look.
        if (turn.goes)() == Seen::Not {
            return Waited::Ended;
        }
        let waited = (turn.since)();
        if waited >= MOST {
            break;
        }
        if waited >= said + SAYS {
            said = waited;
            (turn.tells)(&format!(
                "the run at {short} still goes, {} minutes on, and this ask still waits",
                waited.as_secs() / 60
            ));
        }
    }
    (turn.tells)(&format!(
        "that run still goes after {most} minutes, so {short} isn't answered: merge again \
         once it ends"
    ));
    Waited::Still
}

/// [`wait`], of the head at `commit`, in the tree asked from, on this
/// machine.
pub fn here(commit: &str) -> Waited {
    let began = Instant::now();
    wait(
        crate::state::short(commit),
        &Turn {
            goes: &|| crate::rerun::goes(commit),
            rests: &|long| std::thread::sleep(long),
            since: &|| began.elapsed(),
            tells: &|said| eprintln!("merge-net: {said}"),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// A wait for a run seen as `seen` says at each ask, by its count
    /// from one, on a machine where each rest takes `each` by the
    /// clock: how it ended, what was told and how many rests it took.
    fn waited(seen: &dyn Fn(u64) -> Seen, each: Duration) -> (Waited, Vec<String>, u32) {
        let (asks, rests) = (Cell::new(0), Cell::new(0));
        let told = RefCell::new(Vec::new());
        let ended = wait(
            "abc",
            &Turn {
                goes: &|| {
                    asks.set(asks.get() + 1);
                    seen(asks.get())
                },
                rests: &|_| rests.set(rests.get() + 1),
                since: &|| each * rests.get(),
                tells: &|said| told.borrow_mut().push(said.to_owned()),
            },
        );
        (ended, told.into_inner(), rests.get())
    }

    #[test]
    fn a_head_with_no_run_seen_going_is_answered_at_once_and_told_nothing() {
        for seen in [Seen::Not, Seen::Unasked] {
            assert_eq!(
                waited(&|_| seen, EACH),
                (Waited::Nothing, Vec::new(), 0),
                "a head whose run is {seen:?} as the ask begins was made to wait, or told \
                 of a wait"
            );
        }
    }

    #[test]
    fn a_run_that_goes_is_waited_for_until_it_ends_and_said_once() {
        let thrice = |ask| if ask <= 3 { Seen::Going } else { Seen::Not };
        let (ended, told, rests) = waited(&thrice, EACH);
        assert_eq!(
            (ended, rests),
            (Waited::Ended, 3),
            "a run seen going at three asks wasn't waited for until the fourth"
        );
        assert!(
            matches!(told.as_slice(), [said] if said.contains("abc")
                && said.contains("waits for it to end, 45 minutes at the longest")),
            "the wait wasn't said once, with its head and how long it may be: {told:?}"
        );
    }

    // Council 000057, F1: one ask the manager didn't answer was read as
    // the run's end, and the ask went on to say of a run still going
    // that it didn't pass or couldn't be asked after.
    #[test]
    fn a_manager_silent_mid_wait_is_asked_again_and_ends_no_wait() {
        let seen = |ask| match ask {
            1 | 3 => Seen::Going,
            2 => Seen::Unasked,
            _ => Seen::Not,
        };
        let (ended, _, rests) = waited(&seen, EACH);
        assert_eq!(
            (ended, rests),
            (Waited::Ended, 3),
            "a wait didn't go on through the one ask its manager left unanswered"
        );
    }

    // Council 000057, F5: the wait counted its rests, so on a machine
    // where each look took long it outlasted what it told the asker.
    #[test]
    fn a_run_that_outlasts_the_longest_wait_by_the_clock_ends_the_ask_and_is_said_to() {
        let (ended, told, rests) = waited(&|_| Seen::Going, EACH * 3);
        assert_eq!(
            (ended, rests),
            (Waited::Still, 90),
            "a run that never ended, each look taking thrice its rest, wasn't waited for \
             45 minutes by the clock and no more"
        );
        let still = |said: &&String| said.contains("and this ask still waits");
        assert_eq!(
            (told.iter().filter(still).count(), told.len()),
            (8, 10),
            "a wait of 45 minutes didn't say each five that it still waits: {told:?}"
        );
        let last = told.last().map_or("", String::as_str);
        assert!(
            last.contains("still goes after 45 minutes")
                && last.ends_with("merge again once it ends"),
            "a run that outlasted the wait wasn't said to, last: {told:?}"
        );
    }
}
