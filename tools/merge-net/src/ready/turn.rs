//! `ready` waits its turn behind a full run that goes at the head it
//! is asked of.
//!
//! A gate that goes in the tree asked from, or the run of
//! changed-checks `ready` started there at the head, speaks for that
//! head, and nothing narrower is weighed over it (`overlap.rs`). Until
//! 8 December `ready` said so and ended, and its writer asked again
//! once the run had: a line that asked nothing of them but to wait,
//! and one of three causes ruled quiet that day.
//!
//! So `ready` waits for such a run itself, saying once that it does,
//! and then answers as it would have been asked again: a run that
//! passed is the head's own pass, and one that didn't is said as it
//! was. It waits `MOST` at the longest, where such a run takes a
//! quarter hour or more (`rerun.rs`), and then says the run still goes
//! and ends the ask with no yes. The wait holds nothing, so an asker
//! who stops it loses nothing.
//!
//! Only a run seen going is waited for (`rerun::goes`). One started
//! from another tree, one stopped with no ending in its log and one a
//! silent manager may hold speak for the head still, and nothing says
//! when they end, so their head is told as before. Nor is a run this
//! ask starts waited for: that ask says the run was started, and the
//! next one waits.

use std::time::Duration;

/// How long `ready` waits for a run to end, at the longest.
const MOST: Duration = Duration::from_secs(45 * 60);

/// How long it rests between asking whether the run still goes.
const EACH: Duration = Duration::from_secs(10);

/// How a wait for the run at a head ended.
#[derive(Debug, PartialEq, Eq)]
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
    /// Whether a full run is seen going at the head.
    pub goes: &'a dyn Fn() -> bool,
    /// Rest this long.
    pub rests: &'a dyn Fn(Duration),
    /// Tell the asker this.
    pub tells: &'a dyn Fn(&str),
}

/// Wait while a full run goes at the head `short` names, as `turn`
/// says it, and say how the wait ended.
pub fn wait(short: &str, turn: &Turn) -> Waited {
    if !(turn.goes)() {
        return Waited::Nothing;
    }
    let most = MOST.as_secs() / 60;
    (turn.tells)(&format!(
        "a gate goes in this tree, or merge-net's own run of changed-checks at {short} \
         does: this ask waits for it to end, {most} minutes at the longest, and answers \
         then; stopping the ask stops no run"
    ));
    let mut waited = Duration::ZERO;
    while waited < MOST {
        (turn.rests)(EACH);
        waited += EACH;
        if !(turn.goes)() {
            return Waited::Ended;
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
    wait(
        crate::state::short(commit),
        &Turn {
            goes: &|| crate::rerun::goes(commit),
            rests: &|long| std::thread::sleep(long),
            tells: &|said| eprintln!("merge-net: {said}"),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// A wait for a run that is seen going at each of the first `goes`
    /// asks: how it ended, what was told and how long it rested.
    fn waited(goes: u64) -> (Waited, Vec<String>, Duration) {
        let (asks, rested) = (Cell::new(0), Cell::new(Duration::ZERO));
        let told = RefCell::new(Vec::new());
        let ended = wait(
            "abc",
            &Turn {
                goes: &|| {
                    asks.set(asks.get() + 1);
                    asks.get() <= goes
                },
                rests: &|long| rested.set(rested.get() + long),
                tells: &|said| told.borrow_mut().push(said.to_owned()),
            },
        );
        (ended, told.into_inner(), rested.get())
    }

    #[test]
    fn a_head_with_no_run_going_is_answered_at_once_and_told_nothing() {
        assert_eq!(
            waited(0),
            (Waited::Nothing, Vec::new(), Duration::ZERO),
            "a head no run goes at was made to wait, or told of a wait"
        );
    }

    #[test]
    fn a_run_that_goes_is_waited_for_until_it_ends_and_said_once() {
        let (ended, told, rested) = waited(3);
        assert_eq!(
            (ended, rested),
            (Waited::Ended, EACH * 3),
            "a run seen going at three asks wasn't waited for until the fourth"
        );
        assert!(
            matches!(told.as_slice(), [said] if said.contains("abc")
                && said.contains("waits for it to end, 45 minutes at the longest")),
            "the wait wasn't said once, with its head and how long it may be: {told:?}"
        );
    }

    #[test]
    fn a_run_that_outlasts_the_longest_wait_ends_the_ask_and_is_said_to() {
        let (ended, told, rested) = waited(u64::MAX);
        assert_eq!(
            (ended, rested),
            (Waited::Still, MOST),
            "a run that never ended wasn't waited for the longest wait and no more"
        );
        assert!(
            matches!(told.as_slice(), [_, said] if said.contains("still goes after 45 minutes")
                && said.ends_with("merge again once it ends")),
            "a run that outlasted the wait wasn't said to, last: {told:?}"
        );
    }
}
