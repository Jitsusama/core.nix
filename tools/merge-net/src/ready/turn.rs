//! `ready` waits its turn behind the run it started at the head it is
//! asked of.
//!
//! Where a head's pass is stale `ready` starts changed-checks at it,
//! in the tree asked from, and that run speaks for the head: nothing
//! narrower is weighed over it (`overlap.rs`). Until 8 December 2026 an
//! ask made while it went said so and ended, and its writer asked again
//! once the run had: a line that asked nothing of them but to wait,
//! and one of three causes ruled quiet that day.
//!
//! So `ready` waits for that run itself, saying that it does and, each
//! [`SAYS`], that it still does, and then answers as it would have
//! been asked again: a run that passed is the head's own pass, and one
//! that didn't is said as it was. It waits [`MOST`] by the clock at
//! the longest, where such a run takes a quarter hour or more
//! (`rerun.rs`), and then says the run wasn't seen to end and ends
//! the ask with no yes. The wait holds nothing and starts nothing, so
//! an asker who stops it, or whose own bound does, loses nothing but
//! the wait.
//!
//! Only that run, seen going, is waited for (`rerun::goes`). A gate
//! that goes in the tree names no head, so waiting for one would hold
//! every ask made from its tree, and a yes that took seconds would
//! take the gate's time or be lost to it (council 000057, F2). A run
//! started from another tree and one stopped with no ending in its log
//! give no sign of their end. Each speaks for the head still, and is
//! said as before. Nor is a run this ask starts waited for: that ask
//! says the run was started, and the next one waits. And a head that
//! origin's main already holds isn't made to wait: it is told nothing
//! of it is left to merge, which no run changes (000060, F29). The
//! tree is told by its folder's last name, as the run's unit is named,
//! so a run from another tree of that name is waited for too, and the
//! wait's lines name no tree: it is the run at the same head, and its
//! log, kept by the commit, is the one read (000060, F32). That folder
//! is named once, as the wait begins: named afresh at each look, a
//! tree moved while an ask waited read as a run stopped (000063, F59).
//!
//! Only the run's log gaining its ending ends a wait as the run's
//! end. A run that goes no more and whose log has none was stopped,
//! by a hand or by its machine: the ask says so and ends with no yes,
//! since weighing on would start that run again under whoever stopped
//! it (000060, F42). A manager that gives no answer, or refuses one,
//! says nothing of the run, and nor does a log that is there and
//! can't be read (000063, F58). As the ask begins it is asked [`FIRST`]
//! times, since it answers slowest while a run builds, and then the
//! head is told as before; while the wait is under way it is asked
//! again at the next look: read as the run's end, the ask would go on
//! to say of a run still going that it didn't pass or can't be asked
//! after (000057, F1; 000060, F27 and F28).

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

/// How many times a manager that says nothing of the run is asked as
/// the ask begins, [`EACH`] apart, before the head is told as before.
const FIRST: u32 = 3;

/// How a wait for the run at a head ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waited {
    /// No run was seen going, or main holds the head already: nothing
    /// was waited for or said.
    Nothing,
    /// The run ended within the wait: its log says how.
    Ended,
    /// The run stopped within the wait with no ending in its log, and
    /// was said to.
    Stopped,
    /// The run wasn't seen to end in the longest wait, and was said so.
    Still,
}

/// What a wait asks of `ready` and its machine.
pub struct Turn<'a> {
    /// Whether origin's main already holds the head.
    pub held: &'a dyn Fn() -> bool,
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
    // Main is read only where a run goes, so an ask no run holds
    // fetches nothing more than it did.
    if !begins(turn) || (turn.held)() {
        return Waited::Nothing;
    }
    let most = MOST.as_secs() / 60;
    (turn.tells)(&format!(
        "merge-net's own run of changed-checks at {short} goes: this ask waits for it to \
         end, {most} minutes at the longest, and answers then; stopping the ask stops no \
         run, and an ask made from a tree of another name isn't held"
    ));
    let mut said = Duration::ZERO;
    loop {
        (turn.rests)(EACH);
        // The run's end is looked for before the clock is read, so one
        // that ends at the last look is answered.
        match (turn.goes)() {
            Seen::Over => return Waited::Ended,
            Seen::Gone => {
                (turn.tells)(&format!(
                    "the run at {short} stopped with no ending in its log, so {short} \
                     isn't answered and this ask starts no run in its place: merge again \
                     to have what stands said, and a run started where one is owed"
                ));
                return Waited::Stopped;
            }
            // A manager that says nothing now says nothing of the
            // run's end, so it is asked again at the next look.
            Seen::Going | Seen::Unasked => {}
        }
        let waited = (turn.since)();
        if waited >= MOST {
            break;
        }
        if waited >= said + SAYS {
            said = waited;
            (turn.tells)(&format!(
                "the run at {short} wasn't seen to end, {} minutes on, and this ask still \
                 waits",
                waited.as_secs() / 60
            ));
        }
    }
    (turn.tells)(&format!(
        "that run wasn't seen to end in {most} minutes, so {short} isn't answered: merge \
         again once it ends"
    ));
    Waited::Still
}

/// Whether the run is seen going as the ask begins. A manager that
/// says nothing of it is asked [`FIRST`] times, a rest between: it
/// answers slowest while a run builds, so one look would skip the wait
/// most often where it is owed (council 000060, F28).
fn begins(turn: &Turn) -> bool {
    for look in 1..=FIRST {
        match (turn.goes)() {
            Seen::Going => return true,
            Seen::Over | Seen::Gone => return false,
            Seen::Unasked if look < FIRST => (turn.rests)(EACH),
            Seen::Unasked => {}
        }
    }
    false
}

/// [`wait`], of the head at `commit`, in the tree asked from, on this
/// machine, where `held` says whether origin's main holds that head.
pub fn here(commit: &str, held: &dyn Fn() -> bool) -> Waited {
    // A folder that can't be named is no tree a run is seen going in:
    // its head is told as before.
    let Ok(folder) = std::env::current_dir() else {
        return Waited::Nothing;
    };
    let began = Instant::now();
    wait(
        crate::state::short(commit),
        &Turn {
            held,
            goes: &|| crate::rerun::goes(&folder, commit),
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
    /// clock and main doesn't hold the head: how it ended, what was
    /// told and how many rests it took.
    fn waited(seen: &dyn Fn(u64) -> Seen, each: Duration) -> (Waited, Vec<String>, u32) {
        waited_at(seen, each, false)
    }

    /// [`waited`], where main holds the head as `held` says.
    fn waited_at(
        seen: &dyn Fn(u64) -> Seen,
        each: Duration,
        held: bool,
    ) -> (Waited, Vec<String>, u32) {
        let (asks, rests) = (Cell::new(0), Cell::new(0));
        let told = RefCell::new(Vec::new());
        let ended = wait(
            "abc",
            &Turn {
                held: &|| held,
                goes: &|| {
                    asks.set(asks.get() + 1);
                    seen(asks.get())
                },
                // Council 000063, F65: a wait that rested for no time,
                // or the wrong one, was seen by no case.
                rests: &|long| {
                    assert_eq!(long, EACH, "a rest between two looks wasn't ten seconds");
                    rests.set(rests.get() + 1);
                },
                since: &|| each * rests.get(),
                tells: &|said| told.borrow_mut().push(said.to_owned()),
            },
        );
        (ended, told.into_inner(), rests.get())
    }

    #[test]
    fn a_head_with_no_run_seen_going_is_answered_at_once_and_told_nothing() {
        for seen in [Seen::Over, Seen::Gone] {
            assert_eq!(
                waited(&|_| seen, EACH),
                (Waited::Nothing, Vec::new(), 0),
                "a head whose run is {seen:?} as the ask begins was made to wait, or told \
                 of a wait"
            );
        }
    }

    // Council 000060, F28: one look the manager left unanswered as the
    // ask began skipped the wait, and it answers slowest while the run
    // the wait is for builds.
    #[test]
    fn a_manager_silent_as_the_ask_begins_is_asked_thrice_before_the_wait_is_given_up() {
        assert_eq!(
            waited(&|_| Seen::Unasked, EACH),
            (Waited::Nothing, Vec::new(), 2),
            "a manager that never said of the run wasn't asked three times, a rest \
             between, and then left with nothing told"
        );
        let late = |ask| match ask {
            1 | 2 => Seen::Unasked,
            3 => Seen::Going,
            _ => Seen::Over,
        };
        let (ended, told, rests) = waited(&late, EACH);
        assert_eq!(
            (ended, told.len(), rests),
            (Waited::Ended, 1, 3),
            "a run its manager first said of at the third look wasn't waited for: {told:?}"
        );
    }

    // Council 000060, F29: a head main already held waited up to 45
    // minutes to be told nothing of it is left to merge.
    #[test]
    fn a_head_main_already_holds_is_not_made_to_wait_for_its_run() {
        assert_eq!(
            waited_at(&|_| Seen::Going, EACH, true),
            (Waited::Nothing, Vec::new(), 0),
            "a head main holds was made to wait for its run, or told of a wait"
        );
    }

    // Council 000063, F64: with the two asks turned about, every ask
    // of `ready` fetched main once more and no case failed.
    #[test]
    fn main_is_read_only_of_a_head_whose_run_is_seen_going() {
        for (seen, reads) in [(Seen::Over, 0), (Seen::Gone, 0), (Seen::Going, 1)] {
            let read = Cell::new(0);
            let ended = wait(
                "abc",
                &Turn {
                    held: &|| {
                        read.set(read.get() + 1);
                        true
                    },
                    goes: &|| seen,
                    rests: &|_| {},
                    since: &|| Duration::ZERO,
                    tells: &|_| {},
                },
            );
            assert_eq!(
                (ended, read.get()),
                (Waited::Nothing, reads),
                "a head whose run is {seen:?} had main read for it other than once where \
                 the run goes, or was made to wait though main holds it"
            );
        }
    }

    #[test]
    fn a_run_that_goes_is_waited_for_until_it_ends_and_said_once() {
        let thrice = |ask| if ask <= 3 { Seen::Going } else { Seen::Over };
        let (ended, told, rests) = waited(&thrice, EACH);
        assert_eq!(
            (ended, rests),
            (Waited::Ended, 3),
            "a run seen going at three asks wasn't waited for until the fourth"
        );
        assert!(
            matches!(told.as_slice(), [said] if said.contains("abc")
                && said.contains("waits for it to end, 45 minutes at the longest")
                && said.ends_with("an ask made from a tree of another name isn't held")),
            "the wait wasn't said once, with its head, how long it may be and that an \
             ask from a tree of another name isn't held: {told:?}"
        );
    }

    // Council 000060, F42: a run stopped while an ask waited was read
    // as ended, and that ask went on to start it again within seconds,
    // under whoever stopped it.
    #[test]
    fn a_run_stopped_mid_wait_ends_the_ask_and_is_said_to_have_stopped() {
        let stopped = |ask| if ask <= 2 { Seen::Going } else { Seen::Gone };
        let (ended, told, rests) = waited(&stopped, EACH);
        assert_eq!(
            (ended, rests),
            (Waited::Stopped, 2),
            "a run that went no more, its log unended, wasn't told from one that ended"
        );
        let last = told.last().map_or("", String::as_str);
        assert!(
            told.len() == 2
                && last.contains("stopped with no ending in its log")
                && last.contains("starts no run in its place"),
            "a run stopped mid-wait wasn't said to have stopped, once: {told:?}"
        );
    }

    // Council 000060, F36: with the clock read before the run's end
    // was looked for, a run that ended at the last look lost its yes.
    #[test]
    fn a_run_that_ends_at_the_last_look_is_answered_and_not_said_to_outlast_the_wait() {
        let last = |ask| if ask <= 90 { Seen::Going } else { Seen::Over };
        let (ended, told, rests) = waited(&last, EACH * 3);
        assert_eq!(
            (ended, rests),
            (Waited::Ended, 90),
            "a run whose end was seen at the look the wait's 45 minutes ran out on was \
             said to outlast it: {told:?}"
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
            _ => Seen::Over,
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
        // Council 000060, F37: a manager silent from the second look to
        // the bound is waited through as a run that goes is, and what
        // is said of either claims no more than was seen.
        let silent = |ask| if ask == 1 { Seen::Going } else { Seen::Unasked };
        for seen in [&(|_| Seen::Going) as &dyn Fn(u64) -> Seen, &silent] {
            let (ended, told, rests) = waited(seen, EACH * 3);
            assert_eq!(
                (ended, rests),
                (Waited::Still, 90),
                "a run never seen to end, each look taking thrice its rest, wasn't \
                 waited for 45 minutes by the clock and no more"
            );
            let still = |said: &&String| said.contains("and this ask still waits");
            assert_eq!(
                (told.iter().filter(still).count(), told.len()),
                (8, 10),
                "a wait of 45 minutes didn't say each five that it still waits: {told:?}"
            );
            let last = told.last().map_or("", String::as_str);
            assert!(
                last.contains("wasn't seen to end in 45 minutes")
                    && last.ends_with("merge again once it ends")
                    && !told.iter().any(|said| said.contains("still goes")),
                "a run that outlasted the wait wasn't said to, or was said to go on \
                 looks nothing answered: {told:?}"
            );
        }
    }
}
