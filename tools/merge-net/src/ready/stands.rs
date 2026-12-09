//! A yes speaks for the main it was weighed against, and `ready` read
//! main once, as it began. Weighing takes minutes where a head's pass
//! is stale, 3 min 49 s for one on 7 December, and main moves every
//! few: three times in seven minutes that evening. Two changes that
//! each fit under a whole-tree figure and land within that time redden
//! main, and every head behind it was then refused until one was mended
//! (`ready/merged/red.rs` has since let those by that fail nothing
//! else). Two did that evening, 67 seconds apart, over the held count of repeated
//! lines; that pair by a merge no `ready` was asked for, which this
//! doesn't cure, but a `ready` asked then had the same hole for as
//! long as it weighed.
//!
//! So main is read again before the yes is said, printed or kept, and
//! where it moved the head is weighed again at the main that is, up to
//! [`ROUNDS`] times; a main that moves under each is told to ask again.
//! A no is given as it is, since nothing merges on it, and so is what
//! a merge-net handed the ask answered, which read main for itself.
//! A weighing again costs a writer little that it didn't pay before:
//! the merge asks `ready` once more, which weighed at the moved main
//! then. What it adds is the no after the last round, at a main that
//! moves faster than a head is weighed, and no bound on the ask's time
//! but each build's own. What is left open is the moment between the
//! last read and the merge itself, which only the forge's own merge
//! could close.

use std::cell::RefCell;
use std::path::Path;
use std::process::ExitCode;

use crate::git;
use crate::state::short;

/// How many times a head is weighed in one ask: main moved three times
/// in seven minutes on 7 December, and past that an ask begun afresh
/// is no worse off than one that goes on.
pub const ROUNDS: usize = 3;

thread_local! {
    /// The main the ask on this thread weighs its head against, and the
    /// main it was found moved to before a yes, where it was.
    static WEIGHED: RefCell<Option<(String, Option<String>)>> = const { RefCell::new(None) };
}

/// How many times main is fetched where a fetch beside this one held
/// the lock of the name both write: two asks in two trees of one
/// repository did on 9 December, and the one that lost said no yes.
const FETCHES: usize = 3;

/// Fetch with `fetch`, again where git says another fetch held the
/// lock of the name this one writes, up to [`FETCHES`] times. The one
/// that held it has written main as it read it, so fetching again
/// reads main no older; any other failure is said as it is.
fn fetched_with(fetch: &dyn Fn() -> Result<String, String>) -> Result<(), String> {
    let lost = |why: &str| why.contains("cannot lock ref");
    let mut tried = 1;
    loop {
        match fetch() {
            Err(why) if lost(&why) && tried < FETCHES => tried += 1,
            other => return other.map(drop),
        }
    }
}

/// Origin's main as it is now.
fn mains_head() -> Result<String, String> {
    fetched_with(&|| git(&["fetch", "--quiet", "origin", "main"]))?;
    let main = git(&["rev-parse", "refs/remotes/origin/main"])?;
    // Nix is handed main to read, and what merges into it.
    super::partial::fetched(Path::new("."), &main);
    Ok(main)
}

/// What `weigh` answers of `commit` against origin's main, its yes said
/// through [`yes`], so only where main still stood. The commit is named
/// once: `HEAD`, asked of a tree that commits meanwhile, would have a
/// later round weigh another head. The run `ready` started at it,
/// where it goes, is waited for first (`turn.rs`), before the head is
/// weighed, so it is weighed against the main that is once that run
/// has ended.
pub fn asked(
    commit: &str,
    weigh: &dyn Fn(&str, &str) -> Result<ExitCode, String>,
) -> Result<ExitCode, String> {
    let commit = git(&["rev-parse", "--verify", &format!("{commit}^{{commit}}")])?;
    super::partial::fetched(Path::new("."), &commit);
    after(super::turn::here(&commit, &|| held(&commit)), &|| {
        asked_with(&|main| weigh(&commit, main), &mains_head, &|line| {
            eprintln!("merge-net: {line}");
        })
    })
}

/// Whether origin's main, read now, already holds the head at `commit`:
/// such a head is told nothing of it is left to merge, whatever run
/// goes at it.
fn held(commit: &str) -> bool {
    held_with(commit, &mains_head, &|asked| git(asked))
}

/// [`held`], reading main with `now` and asking git with `git`.
fn held_with(
    commit: &str,
    now: &dyn Fn() -> Result<String, String>,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
) -> bool {
    // A main that can't be read holds nothing this can tell of: the
    // head's run is waited for, and the weighing after it says why
    // main can't be read.
    now().is_ok_and(|main| git(&["merge-base", "--is-ancestor", commit, &main]).is_ok())
}

/// What `weigh` answers once the head's own run was `waited` for, or
/// no yes, unweighed, where that run wasn't seen to end or was stopped:
/// the wait said which. A stopped run is weighed by no ask that waited
/// for it, since weighing starts the run again (council 000060, F42).
fn after(
    waited: super::turn::Waited,
    weigh: &dyn Fn() -> Result<ExitCode, String>,
) -> Result<ExitCode, String> {
    match waited {
        super::turn::Waited::Still | super::turn::Waited::Stopped => Ok(ExitCode::FAILURE),
        super::turn::Waited::Nothing | super::turn::Waited::Ended => weigh(),
    }
}

/// [`asked`], reading main with `now` and saying its own lines with `say`.
fn asked_with(
    weigh: &dyn Fn(&str) -> Result<ExitCode, String>,
    now: &dyn Fn() -> Result<String, String>,
    say: &dyn Fn(&str),
) -> Result<ExitCode, String> {
    let mut main = now()?;
    for round in 1..=ROUNDS {
        WEIGHED.set(Some((main.clone(), None)));
        let answer = weigh(&main);
        let Some(moved) = WEIGHED.take().and_then(|(_, moved)| moved) else {
            return answer;
        };
        let (from, to) = (short(&main), short(&moved));
        if round == ROUNDS {
            say(&format!(
                "origin's main moved under each of {ROUNDS} weighings, last from {from} to {to}, \
                 so no yes is said: ask merge-net ready again"
            ));
            break;
        }
        say(&format!(
            "origin's main moved from {from} to {to} while this was weighed, so no yes is said \
             for a main that is gone, and the head is weighed again at {to}"
        ));
        main = moved;
    }
    Ok(ExitCode::FAILURE)
}

/// What `say` answers, which says a yes, prints it and keeps it, where
/// origin's main still stands as the ask in hand weighed against it;
/// where it moved, nothing is said and the ask weighs again. A yes said
/// outside an ask, as a case says one, reads nothing.
pub fn yes(say: &dyn Fn() -> ExitCode) -> ExitCode {
    yes_with(&mains_head, say).unwrap_or_else(|why| {
        eprintln!("merge-net: no yes is said, as origin's main couldn't be read again: {why}");
        ExitCode::FAILURE
    })
}

/// [`yes`], reading main with `now`.
fn yes_with(
    now: &dyn Fn() -> Result<String, String>,
    say: &dyn Fn() -> ExitCode,
) -> Result<ExitCode, String> {
    let weighed = WEIGHED.with_borrow(|weighed| weighed.as_ref().map(|(at, _)| at.clone()));
    let Some(at) = weighed else {
        return Ok(say());
    };
    let is = now()?;
    if is == at {
        return Ok(say());
    }
    WEIGHED.set(Some((at, Some(is))));
    Ok(ExitCode::FAILURE)
}

/// Says the change at `head` is ready, as `ready` words it, with what is
/// left to its writer, and keeps the answer by its `files`: said only
/// with its pull request no draft (`draft.rs`).
pub fn merges(head: &str, files: &[String], ready: &str, _: super::draft::Marked) -> ExitCode {
    println!("{ready}");
    eprintln!("merge-net: {}", left_to_merge(head));
    crate::answers::keep(head, crate::answers::Verdict::Ok, files);
    ExitCode::SUCCESS
}

/// What a head `ready` passes still needs, said beside its pass: nothing
/// queues a head, and one that may merge is left to its writer's merge.
/// On 3 December #7999 and #8001 were each told they
/// were ready and sat about three hours, since their owners read it as
/// queued, until asked again.
pub fn left_to_merge(head: &str) -> String {
    format!(
        "nothing has queued {}, so it lands only once merged: merge it now, as \
         review_offer merge does, which asks this again first",
        short(head)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fetch_that_lost_the_names_lock_is_made_again_and_any_other_failure_said() {
        // What git said to the ask that lost, on 9 December.
        let lost = "git fetch --quiet origin main failed: error: cannot lock ref \
                    'refs/remotes/origin/main': is at b404c026 but expected 68ebc000";
        let fetched = |fails: usize, why: &str| {
            let made = RefCell::new(0);
            let came = fetched_with(&|| {
                *made.borrow_mut() += 1;
                if *made.borrow() > fails {
                    Ok(String::new())
                } else {
                    Err(why.to_owned())
                }
            });
            (came, made.into_inner())
        };
        assert_eq!(
            [fetched(0, lost), fetched(1, lost), fetched(2, lost)],
            [(Ok(()), 1), (Ok(()), 2), (Ok(()), 3)],
            "a fetch that lost the lock of main's name to one beside it wasn't made \
             again, or one that passed was"
        );
        assert_eq!(
            [fetched(3, lost), fetched(1, "no such remote")],
            [
                (Err(lost.to_owned()), FETCHES),
                (Err("no such remote".to_owned()), 1)
            ],
            "a fetch that kept losing the lock was made without end or its failure \
             unsaid, or one that failed otherwise was made again"
        );
    }

    #[test]
    fn a_ready_head_is_told_nothing_queued_it() {
        // On 3 December #7999 and #8001 sat about three hours after a pass,
        // read as queued when nothing had queued them.
        let said = left_to_merge("5906b3a2f0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5");
        assert!(
            said.starts_with("nothing has queued 5906b3a2f0c1,"),
            "the head it names, by its short form: {said}"
        );
        assert!(
            said.contains("merge it now"),
            "what its owner does next: {said}"
        );
    }

    // Council 000057, F9: the lines that wire the wait in could be
    // taken out or turned about with every case green. A run that
    // outlasts the wait ends the ask with no yes and nothing weighed,
    // and any other wait goes on to what the weighing answers.
    #[test]
    fn a_head_is_weighed_after_its_wait_unless_its_run_stopped_or_wasnt_seen_to_end() {
        use super::super::turn::Waited;
        for (waited, weighs) in [
            (Waited::Nothing, true),
            (Waited::Ended, true),
            (Waited::Still, false),
            (Waited::Stopped, false),
        ] {
            let weighed = std::cell::Cell::new(false);
            let answer = after(waited, &|| {
                weighed.set(true);
                Ok(ExitCode::SUCCESS)
            });
            let yes = [ExitCode::FAILURE, ExitCode::SUCCESS][usize::from(weighs)];
            assert_eq!(
                (answer, weighed.get()),
                (Ok(yes), weighs),
                "{waited:?}: a head whose run stopped or wasn't seen to end was weighed or \
                 told yes, or one whose wait was over wasn't weighed or lost its answer"
            );
        }
    }

    // Council 000063, F63: turned about, the ancestor test said of
    // every head that main holds it, which skips the wait, and no
    // case failed.
    #[test]
    fn a_head_is_held_only_where_main_as_read_now_comes_after_it() {
        for (main, after, holds) in [
            (Ok("m1"), true, true),
            (Ok("m1"), false, false),
            (Err("no remote"), true, false),
        ] {
            let asked = RefCell::new(Vec::new());
            let now = || main.map(str::to_owned).map_err(str::to_owned);
            let held = held_with("c1", &now, &|words| {
                asked.borrow_mut().push(words.join(" "));
                if after {
                    Ok(String::new())
                } else {
                    Err("c1 isn't an ancestor".to_owned())
                }
            });
            let asks = match main {
                Ok(_) => vec!["merge-base --is-ancestor c1 m1".to_owned()],
                Err(_) => Vec::new(),
            };
            assert_eq!(
                (held, asked.into_inner()),
                (holds, asks),
                "main read as {main:?}: a head was said held where main doesn't come \
                 after it, or git wasn't asked whether the head is among main's own"
            );
        }
    }

    /// What an ask came to: its answer, the mains weighed against, the
    /// mains a yes was said at, the lines said and how often main was
    /// read.
    #[derive(Debug, PartialEq)]
    struct Came {
        answer: Result<ExitCode, String>,
        weighed: Vec<String>,
        yeses: Vec<String>,
        said: Vec<String>,
        reads: usize,
    }

    /// What an ask comes to where main reads as each of `mains` in turn,
    /// the last from then on, and the head would be answered yes at the
    /// mains `passes` says.
    fn ask(mains: &[&str], passes: &dyn Fn(&str) -> bool) -> Came {
        let (reads, weighed, yeses, said) = (
            RefCell::new(0),
            RefCell::new(Vec::new()),
            RefCell::new(Vec::new()),
            RefCell::new(Vec::new()),
        );
        let now = || {
            let at = (*reads.borrow()).min(mains.len() - 1);
            *reads.borrow_mut() += 1;
            match mains[at] {
                "" => Err("origin doesn't answer".to_owned()),
                main => Ok(main.to_owned()),
            }
        };
        let answer = asked_with(
            &|main| {
                weighed.borrow_mut().push(main.to_owned());
                if !passes(main) {
                    return Ok(ExitCode::FAILURE);
                }
                yes_with(&now, &|| {
                    yeses.borrow_mut().push(main.to_owned());
                    ExitCode::SUCCESS
                })
            },
            &now,
            &|line| said.borrow_mut().push(line.to_owned()),
        );
        Came {
            answer,
            weighed: weighed.into_inner(),
            yeses: yeses.into_inner(),
            said: said.into_inner(),
            reads: reads.into_inner(),
        }
    }

    fn names(mains: &[&str]) -> Vec<String> {
        mains.iter().map(|main| (*main).to_owned()).collect()
    }

    #[test]
    fn a_yes_is_said_where_main_still_stands_as_it_was_weighed_against() {
        assert_eq!(
            ask(&["aaaa"], &|_| true),
            Came {
                answer: Ok(ExitCode::SUCCESS),
                weighed: names(&["aaaa"]),
                yeses: names(&["aaaa"]),
                said: vec![],
                reads: 2,
            },
            "a main that stood still wasn't answered by one weighing, one read more and no word"
        );
    }

    #[test]
    fn a_no_is_given_as_it_is_with_main_read_no_more() {
        assert_eq!(
            ask(&["aaaa", "bbbb"], &|_| false),
            Came {
                answer: Ok(ExitCode::FAILURE),
                weighed: names(&["aaaa"]),
                yeses: vec![],
                said: vec![],
                reads: 1,
            },
            "a no was weighed again, spoken of, or had main read after it"
        );
    }

    // As on 7 December: main moved while a head was weighed. The yes
    // for the main before is never said, printed or kept.
    #[test]
    fn a_yes_main_moved_under_is_unsaid_and_weighed_again_at_the_main_that_is() {
        let came = ask(&["aaaa", "bbbb"], &|_| true);
        assert_eq!(
            (came.answer, came.weighed, came.yeses),
            (
                Ok(ExitCode::SUCCESS),
                names(&["aaaa", "bbbb"]),
                names(&["bbbb"])
            ),
            "a head main moved under had its yes said for the main that was, or wasn't weighed \
             again at the main that is"
        );
        assert!(
            came.said.len() == 1 && came.said[0].contains("moved from aaaa to bbbb"),
            "the move isn't said once, with both mains: {:?}",
            came.said
        );
    }

    // What the second read is for: two changes that each pass alone.
    #[test]
    fn a_head_that_passed_at_the_main_that_was_and_fails_at_the_main_that_is_gets_a_no() {
        let came = ask(&["aaaa", "bbbb"], &|main| main == "aaaa");
        assert_eq!(
            (came.answer, came.weighed, came.yeses, came.said.len()),
            (Ok(ExitCode::FAILURE), names(&["aaaa", "bbbb"]), vec![], 1),
            "a head that fails at the main that is was passed on what it was at the main before"
        );
    }

    #[test]
    fn a_main_that_moves_under_each_weighing_ends_the_ask_as_a_no_with_no_yes_said() {
        let came = ask(&["aaaa", "bbbb", "cccc", "dddd"], &|_| true);
        assert_eq!(
            (came.answer, came.weighed.len(), came.yeses),
            (Ok(ExitCode::FAILURE), ROUNDS, vec![]),
            "a yes was said for a main that had moved, or the head was weighed without end"
        );
        assert!(
            came.said.len() == ROUNDS
                && came.said[ROUNDS - 1].contains("from cccc to dddd")
                && came.said[ROUNDS - 1].ends_with("ask merge-net ready again"),
            "the last line doesn't say main kept moving and to ask again: {:?}",
            came.said
        );
    }

    #[test]
    fn a_main_that_cant_be_read_again_has_no_yes_said() {
        let came = ask(&["aaaa", ""], &|_| true);
        assert_eq!(
            (came.answer, came.weighed.len(), came.yeses),
            (Err("origin doesn't answer".to_owned()), 1, vec![]),
            "a yes was said with main unread after it"
        );
    }

    // A case that says a yes itself begins no ask, and an ask that
    // ended leaves none behind it on its thread.
    #[test]
    fn a_yes_said_outside_an_ask_reads_nothing() {
        let _ = ask(&["aaaa", "bbbb", "cccc", "dddd"], &|_| true);
        assert_eq!(
            yes_with(&|| Err("read".to_owned()), &|| ExitCode::SUCCESS),
            Ok(ExitCode::SUCCESS),
            "a yes said with no ask in hand read main, or an ask that ended was still in hand"
        );
    }
}
