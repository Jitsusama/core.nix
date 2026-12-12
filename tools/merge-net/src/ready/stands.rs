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

use std::cell::{Cell, RefCell};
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
    /// Whether the weighing in hand on this thread ended on a no that
    /// learnt nothing of its head ([`unjudged`]).
    static UNJUDGED: Cell<bool> = const { Cell::new(false) };
    /// What GitHub was read to hold on the head of the ask in hand on
    /// this thread, once it was read ([`forewarn`]).
    static STOOD: RefCell<Option<super::stamped::Stood>> = const { RefCell::new(None) };
}

/// `answer`, given back as it is, of a weighing that says no yes and
/// learnt nothing of its head: its build was stopped, nix said
/// nothing of its VM tests, its main or its draft couldn't be read
/// again, no run of it is kept on this machine, or the ask was
/// handed to another merge-net, which tells its own no. Such a no
/// is written over no yes (`stamped.rs`): the head's next ask, which
/// may learn of it, answers for it.
pub fn unjudged<T>(answer: T) -> T {
    UNJUDGED.set(true);
    answer
}

/// Reads what GitHub holds on the head at `commit` and says a yes
/// found there, or why none could be read, once in an ask: called
/// before the head is weighed by the merge-net that weighs it, so
/// one that hands its ask on reads and says nothing, and what is
/// said comes before the answer.
pub fn forewarn(commit: &str) {
    if STOOD.with_borrow(Option::is_some) {
        return;
    }
    let stood = super::stamped::yes_stands(commit);
    if let Some(line) = super::stamped::forewarned(commit, &stood) {
        eprintln!("merge-net: {line}");
    }
    STOOD.set(Some(stood));
}

/// What is said after a no said of the head at `head`, where the yes
/// GitHub held on it, as `yes` says it did, was left standing all
/// the same as far as the ask knows, and why; a write that gave no
/// answer in time is one GitHub may have taken. Nothing is said
/// where none stood, where origin's main, read by `now`, `holds` the
/// head, whose yes was true, or where `write` wrote the no over it,
/// which the ask said it would before it weighed.
fn left_standing(
    head: &str,
    yes: bool,
    now: &dyn Fn() -> Result<String, String>,
    holds: &dyn Fn(&str) -> bool,
    write: &dyn Fn() -> Result<(), String>,
) -> Option<String> {
    if !yes {
        return None;
    }
    let left = |why: &str| {
        format!(
            "the yes GitHub held on {} is left there as far as this ask knows, though \
             it refused the head, since {why}; where it stands, a rule on main that asks \
             for that status would let the merge by",
            short(head)
        )
    };
    match now() {
        Err(why) => Some(left(&format!(
            "origin's main couldn't be read again to tell whether it holds the head: {why}"
        ))),
        Ok(main) if holds(&main) => None,
        Ok(_) => write()
            .err()
            .map(|why| left(&format!("the no couldn't be written: {why}"))),
    }
}

/// How many times main is fetched where a fetch beside this one held
/// the lock of the name both write: two asks in two trees of one
/// repository did on 9 December, and the one that lost said no yes.
const FETCHES: usize = 3;

/// Whether `why`, what a failed fetch said, is git saying a fetch
/// beside this one had the name this one writes: its lock was there,
/// or the name was no longer where this fetch read it. Git refuses a
/// name's lock for other causes that never clear, a name in the way
/// of another among them, and those are said at once.
fn lost_lock(why: &str) -> bool {
    let beside = why.contains("but expected") || why.contains("File exists");
    why.contains("cannot lock ref") && beside
}

/// Fetch with `fetch`, again where git says another fetch had the
/// name this one writes ([`lost_lock`]), up to [`FETCHES`] times,
/// saying each with `say`. The one that had it has written main as it
/// read it, so fetching again reads main no older; any other failure
/// is said as it is, and one after a fetch made again says how many.
fn fetched_with(
    fetch: &dyn Fn() -> Result<String, String>,
    say: &dyn Fn(&str),
) -> Result<(), String> {
    let mut tried = 1;
    loop {
        match fetch() {
            Err(why) if lost_lock(&why) && tried < FETCHES => {
                tried += 1;
                say(&format!(
                    "a fetch beside this one had main's name in this repository, so \
                     main is fetched again: fetch {tried} of at most {FETCHES}"
                ));
            }
            Err(why) if tried > 1 => return Err(format!("{why} (fetched {tried} times)")),
            other => return other.map(drop),
        }
    }
}

/// Origin's main as it is now.
fn mains_head() -> Result<String, String> {
    mains_head_in(Path::new("."))
}

/// [`mains_head`], of the repository `repo` is in.
fn mains_head_in(repo: &Path) -> Result<String, String> {
    let fetch = || crate::git_at(repo, &["fetch", "--quiet", "origin", "main"]);
    fetched_with(&fetch, &|line| eprintln!("merge-net: {line}"))?;
    let main = crate::git_at(repo, &["rev-parse", "refs/remotes/origin/main"])?;
    // Nix is handed main to read, and what merges into it.
    super::partial::fetched(repo, &main);
    Ok(main)
}

/// What `weigh` answers of `commit` against origin's main, its yes said
/// through [`yes`], so only where main still stood. A no that judged
/// the head is written over the yes GitHub holds on it, where
/// [`forewarn`] found one and main, read again, doesn't hold the
/// head (`stamped.rs`). The commit is named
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
        let say = |line: &str| eprintln!("merge-net: {line}");
        STOOD.set(None);
        let refused = |main: &str| {
            let yes = STOOD.with_borrow(|stood| *stood == Some(super::stamped::Stood::Yes));
            let holds = |now: &str| git(&["merge-base", "--is-ancestor", &commit, now]).is_ok();
            let write = || super::stamped::refused(&commit, Some(main));
            if let Some(line) = left_standing(&commit, yes, &mains_head, &holds, &write) {
                say(&line);
            }
        };
        asked_with(&|main| weigh(&commit, main), &mains_head, &say, &refused)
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

/// [`asked`], reading main with `now` and saying its own lines with
/// `say`; `refused` is told the main a no was said at: a weighing
/// that answered and said no yes, at a main that didn't move under
/// it. One that couldn't be learnt, that said it learnt nothing of
/// the head ([`unjudged`]), or that every round's main moved under,
/// is no judgement of the head and is told to nobody.
fn asked_with(
    weigh: &dyn Fn(&str) -> Result<ExitCode, String>,
    now: &dyn Fn() -> Result<String, String>,
    say: &dyn Fn(&str),
    refused: &dyn Fn(&str),
) -> Result<ExitCode, String> {
    let mut main = now()?;
    for round in 1..=ROUNDS {
        WEIGHED.set(Some((main.clone(), None)));
        UNJUDGED.set(false);
        let answer = weigh(&main);
        let judged = !UNJUDGED.take();
        let Some(moved) = WEIGHED.take().and_then(|(_, moved)| moved) else {
            if judged && answer.as_ref().is_ok_and(|code| *code != ExitCode::SUCCESS) {
                refused(&main);
            }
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
    yes_or_unread(&mains_head, say, &|line| eprintln!("merge-net: {line}"))
}

/// [`yes`], reading main with `now` and saying with `tell` why no yes
/// is said where main couldn't be read again: a no that learnt
/// nothing of the head, which had passed.
fn yes_or_unread(
    now: &dyn Fn() -> Result<String, String>,
    say: &dyn Fn() -> ExitCode,
    tell: &dyn Fn(&str),
) -> ExitCode {
    yes_with(now, say).unwrap_or_else(|why| {
        tell(&format!(
            "no yes is said, as origin's main couldn't be read again: {why}"
        ));
        unjudged(ExitCode::FAILURE)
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
/// with its pull request no draft (`draft.rs`). The yes is written on
/// the head at GitHub too, with the main read when it was said, and
/// stands where that write fails (`stamped.rs`).
pub fn merges(head: &str, files: &[String], ready: &str, _: super::draft::Marked) -> ExitCode {
    println!("{ready}");
    eprintln!("merge-net: {}", left_to_merge(head));
    crate::answers::keep(head, crate::answers::Verdict::Ok, files);
    let weighed = WEIGHED.with_borrow(|weighed| weighed.as_ref().map(|(at, _)| at.clone()));
    eprintln!(
        "merge-net: {}",
        super::stamped::written(head, weighed.as_deref())
    );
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
        // A name git can't lock for a cause that never clears.
        let stuck = "error: cannot lock ref 'refs/remotes/origin/main/x': \
                     'refs/remotes/origin/main' exists; cannot create it";
        let fetched = |fails: usize, why: &str| {
            let (made, said) = (RefCell::new(0), RefCell::new(0));
            let fetch = || {
                *made.borrow_mut() += 1;
                if *made.borrow() > fails {
                    Ok(String::new())
                } else {
                    Err(why.to_owned())
                }
            };
            let came = fetched_with(&fetch, &|_| *said.borrow_mut() += 1);
            (came, made.into_inner(), said.into_inner())
        };
        assert_eq!(
            [fetched(0, lost), fetched(1, lost), fetched(2, lost)],
            [(Ok(()), 1, 0), (Ok(()), 2, 1), (Ok(()), 3, 2)],
            "a fetch that lost the lock of main's name to one beside it wasn't made \
             again, or that wasn't said, or one that passed was"
        );
        assert_eq!(
            [fetched(3, lost), fetched(1, stuck)],
            [
                (Err(format!("{lost} (fetched 3 times)")), FETCHES, 2),
                (Err(stuck.to_owned()), 1, 0)
            ],
            "a fetch that kept losing the lock was made without end or its failure \
             didn't say how often, or a name git can never lock was fetched again"
        );
    }

    #[test]
    fn main_is_fetched_again_where_gits_own_words_say_its_names_lock_is_held() {
        use crate::tests::{git_in, scratch};
        let from = scratch("fetch-lock");
        let put = |words: &str| {
            std::fs::write(from.join("w"), words).unwrap();
            git_in(&from, &["add", "w"]);
            git_in(&from, &["commit", "-qm", words.trim()]);
            git_in(&from, &["rev-parse", "HEAD"])
        };
        put("one\n");
        let clone = from.with_extension("clone");
        let _ = std::fs::remove_dir_all(&clone);
        let to = clone.to_str().unwrap();
        git_in(&from, &["clone", "-q", from.to_str().unwrap(), to]);
        let main = put("two\n");
        // A fetch beside this one, part way: the lock of main's name.
        let lock = clone.join(".git/refs/remotes/origin/main.lock");
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        std::fs::write(&lock, "").unwrap();
        let held = mains_head_in(&clone);
        std::fs::remove_file(&lock).unwrap();
        let free = mains_head_in(&clone);
        let _ = std::fs::remove_dir_all(&from);
        let _ = std::fs::remove_dir_all(&clone);
        assert!(
            held.as_ref()
                .is_err_and(|why| lost_lock(why) && why.ends_with("(fetched 3 times)")),
            "what git itself says of a name whose lock is held isn't read as a lock \
             lost, or main wasn't fetched again for it: {held:?}"
        );
        assert_eq!(
            free,
            Ok(main),
            "main wasn't read as origin has it once the name's lock was free"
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

    thread_local! {
        /// The mains the newest [`ask`] on this thread told a no at.
        static REFUSED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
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
        REFUSED.set(Vec::new());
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
            &|main| REFUSED.with_borrow_mut(|told| told.push(main.to_owned())),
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
        assert_eq!(
            REFUSED.take(),
            names(&[]),
            "a yes was told as a no, which would write over it at GitHub"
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
        assert_eq!(
            REFUSED.take(),
            names(&["aaaa"]),
            "a no wasn't told once, at the main it was said at, for the yes GitHub may \
             hold on its head"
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
        assert_eq!(
            REFUSED.take(),
            names(&["bbbb"]),
            "the no wasn't told once, at the main that is and not the one the yes was unsaid at"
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
        assert_eq!(
            REFUSED.take(),
            names(&[]),
            "a main that kept moving was told as a no said of the head, which judged nothing"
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
        assert_eq!(
            REFUSED.take(),
            names(&[]),
            "an ask that couldn't be learnt was told as a no said of the head"
        );
    }

    // As `ready` asks it: a yes whose main can't be read again is a
    // no, and one that learnt nothing of a head that had passed.
    #[test]
    fn a_no_that_learnt_nothing_of_the_head_is_told_to_nobody() {
        let (told, said) = (RefCell::new(Vec::new()), RefCell::new(Vec::new()));
        let tell = |main: &str| told.borrow_mut().push(main.to_owned());
        let reads = Cell::new(0);
        let now = || {
            reads.set(reads.get() + 1);
            if reads.get() == 1 {
                Ok("aaaa".to_owned())
            } else {
                Err("origin doesn't answer".to_owned())
            }
        };
        let unread = asked_with(
            &|_| {
                Ok(yes_or_unread(&now, &|| ExitCode::SUCCESS, &|line| {
                    said.borrow_mut().push(line.to_owned());
                }))
            },
            &now,
            &|_| {},
            &tell,
        );
        assert_eq!(
            (unread, told.take(), said.take()),
            (
                Ok(ExitCode::FAILURE),
                vec![],
                vec![
                    "no yes is said, as origin's main couldn't be read again: origin doesn't \
                     answer"
                        .to_owned()
                ]
            ),
            "a yes whose main couldn't be read again wasn't a no said with why, or was \
             told as a no said of the head, which would write over its yes at GitHub"
        );
        let still = || Ok("aaaa".to_owned());
        let stopped = asked_with(&|_| Ok(unjudged(ExitCode::FAILURE)), &still, &|_| {}, &tell);
        let judged = asked_with(&|_| Ok(ExitCode::FAILURE), &still, &|_| {}, &tell);
        assert_eq!(
            (stopped, judged, told.take()),
            (
                Ok(ExitCode::FAILURE),
                Ok(ExitCode::FAILURE),
                names(&["aaaa"])
            ),
            "a no that learnt nothing of the head was told, or it kept the no of the \
             ask after it, which judged its head, from being told"
        );
    }

    /// What is said after a no of a head GitHub held a yes on or not,
    /// as `yes` says, where
    /// main reads as `main`, holds the head or not as `merged` says,
    /// and the write goes as `wrote`; with how often main was read
    /// and the no written.
    fn after_a_no(
        yes: bool,
        main: Result<&str, &str>,
        merged: bool,
        wrote: Result<(), &str>,
    ) -> (Option<String>, usize, usize) {
        let (reads, writes) = (Cell::new(0), Cell::new(0));
        let said = left_standing(
            "0123456789abcdef",
            yes,
            &|| {
                reads.set(reads.get() + 1);
                main.map(str::to_owned).map_err(str::to_owned)
            },
            &|now| merged && now == "bbbb",
            &|| {
                writes.set(writes.get() + 1);
                wrote.map_err(str::to_owned)
            },
        );
        (said, reads.get(), writes.get())
    }

    #[test]
    fn a_no_is_written_over_a_yes_github_holds_on_a_head_main_doesnt_hold() {
        assert_eq!(
            after_a_no(true, Ok("bbbb"), false, Ok(())),
            (None, 1, 1),
            "a no said of a head GitHub holds a yes on wasn't written once, with main \
             read once more, or was spoken of after the refusal"
        );
        assert_eq!(
            [
                after_a_no(false, Ok("bbbb"), false, Ok(())),
                after_a_no(true, Ok("bbbb"), true, Ok(())),
            ],
            [(None, 0, 0), (None, 1, 0)],
            "a no was written on a head GitHub holds no yes on, or on one origin's \
             main, read again, holds, whose yes was true"
        );
    }

    #[test]
    fn a_yes_left_standing_after_a_no_is_said_with_why() {
        let (said, reads, writes) = after_a_no(true, Err("origin doesn't answer"), false, Ok(()));
        assert!(
            (reads, writes) == (1, 0)
                && said.as_deref().is_some_and(|said| {
                    said.starts_with("the yes GitHub held on 0123456789ab is left there")
                        && said.contains("as far as this ask knows")
                        && said.contains("couldn't be read again")
                        && said.contains(": origin doesn't answer; where it stands, a rule")
                }),
            "a no was written with main unread, which may hold the head, or the yes \
             left wasn't said with why: {said:?}"
        );
        let (said, _, writes) = after_a_no(true, Ok("bbbb"), false, Err("gh api: HTTP 403"));
        assert!(
            writes == 1
                && said.as_deref().is_some_and(|said| {
                    said.contains("the no couldn't be written: gh api: HTTP 403;")
                        && said.ends_with("would let the merge by")
                }),
            "a no GitHub refused wasn't said with why and what a rule would make of \
             the yes left: {said:?}"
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
