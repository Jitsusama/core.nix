//! A yes speaks for the main it was weighed against, and `ready` read
//! main once, as it began. Weighing takes minutes where a head's pass
//! is stale, 3 min 49 s for one on 7 December, and main moves every
//! few: three times in seven minutes that evening. Two changes that
//! each fit under a whole-tree figure and land within that time redden
//! main, and every head behind it is refused until one is mended. Two
//! did that evening, 67 seconds apart, over the held count of repeated
//! lines; that pair by a merge no `ready` was asked for, which this
//! doesn't cure, but a `ready` asked then had the same hole for as
//! long as it weighed.
//!
//! So before a yes is given, main is read again, and where it moved the
//! head is weighed again at the main that is, up to [`ROUNDS`] times; a
//! main that moves under each is told to ask again. A no is given as it
//! is, since nothing merges on it. What is left is the moment between
//! the last read and the merge itself, which only the forge's own
//! merge could close.

use std::process::ExitCode;

use crate::git;
use crate::state::short;

/// How many times a head is weighed in one ask: main moved three times
/// in under ten minutes on 7 December, and an ask that outlasts that
/// tells its writer more by ending than by going on.
pub const ROUNDS: usize = 3;

/// Origin's main as it is now.
fn mains_head() -> Result<String, String> {
    git(&["fetch", "--quiet", "origin", "main"])?;
    git(&["rev-parse", "refs/remotes/origin/main"])
}

/// What `weigh` answers of a head against origin's main, a yes only
/// where main still stood as it was weighed against.
pub fn asked(weigh: &dyn Fn(&str) -> Result<ExitCode, String>) -> Result<ExitCode, String> {
    asked_with(weigh, &mains_head, &|line| eprintln!("merge-net: {line}"))
}

/// [`asked`], reading main with `now` and saying its lines with `say`.
fn asked_with(
    weigh: &dyn Fn(&str) -> Result<ExitCode, String>,
    now: &dyn Fn() -> Result<String, String>,
    say: &dyn Fn(&str),
) -> Result<ExitCode, String> {
    let mut main = now()?;
    for round in 1..=ROUNDS {
        let answer = weigh(&main)?;
        if answer != ExitCode::SUCCESS {
            return Ok(answer);
        }
        let moved = now()?;
        if moved == main {
            return Ok(answer);
        }
        let (from, to) = (short(&main), short(&moved));
        if round == ROUNDS {
            say(&format!(
                "origin's main moved under each of {ROUNDS} answers, last from {from} to {to}, \
                 so no yes above speaks for the main that is: ask merge-net ready again"
            ));
            break;
        }
        say(&format!(
            "origin's main moved from {from} to {to} while this was weighed, so the yes above \
             speaks for a main that is gone, and the head is weighed again at {to}"
        ));
        main = moved;
    }
    Ok(ExitCode::FAILURE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// What an ask came to where main reads as each of `mains` in turn,
    /// the last from then on, and a head is answered `yes` or no: the
    /// answer, the mains weighed against, and the lines said.
    fn ask(mains: &[&str], yes: bool) -> (Result<ExitCode, String>, Vec<String>, Vec<String>) {
        let (read, weighed, said) = (
            RefCell::new(0),
            RefCell::new(Vec::new()),
            RefCell::new(Vec::new()),
        );
        let answer = asked_with(
            &|main| {
                weighed.borrow_mut().push(main.to_owned());
                Ok(if yes {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                })
            },
            &|| {
                let at = (*read.borrow()).min(mains.len() - 1);
                *read.borrow_mut() += 1;
                match mains[at] {
                    "" => Err("origin doesn't answer".to_owned()),
                    main => Ok(main.to_owned()),
                }
            },
            &|line| said.borrow_mut().push(line.to_owned()),
        );
        (answer, weighed.into_inner(), said.into_inner())
    }

    #[test]
    fn a_yes_is_given_where_main_still_stands_as_it_was_weighed_against() {
        let (answer, weighed, said) = ask(&["aaaa"], true);
        assert_eq!(
            (answer, weighed, said),
            (Ok(ExitCode::SUCCESS), vec!["aaaa".to_owned()], vec![]),
            "a main that stood still wasn't answered by one weighing and no word"
        );
    }

    #[test]
    fn a_no_is_given_as_it_is_whatever_main_did_meanwhile() {
        let (answer, weighed, said) = ask(&["aaaa", "bbbb"], false);
        assert_eq!(
            (answer, weighed, said),
            (Ok(ExitCode::FAILURE), vec!["aaaa".to_owned()], vec![]),
            "a no was weighed again, or spoken of"
        );
    }

    // As on 7 December: main moved while a head was weighed, and the
    // yes spoke for the main before.
    #[test]
    fn a_yes_main_moved_under_is_weighed_again_at_the_main_that_is() {
        let (answer, weighed, said) = ask(&["aaaa", "bbbb"], true);
        assert_eq!(
            (answer, weighed),
            (
                Ok(ExitCode::SUCCESS),
                vec!["aaaa".to_owned(), "bbbb".to_owned()]
            ),
            "a head main moved under wasn't weighed again at where main moved to"
        );
        assert!(
            said.len() == 1 && said[0].contains("moved from aaaa to bbbb"),
            "the move isn't said once, with both mains: {said:?}"
        );
    }

    #[test]
    fn a_main_that_moves_under_each_answer_ends_the_ask_as_a_no() {
        let (answer, weighed, said) = ask(&["aaaa", "bbbb", "cccc", "dddd"], true);
        assert_eq!(
            (answer, weighed.len()),
            (Ok(ExitCode::FAILURE), ROUNDS),
            "a yes was given for a main that had moved, or the head was weighed without end"
        );
        assert!(
            said.len() == ROUNDS
                && said[ROUNDS - 1].contains("from cccc to dddd")
                && said[ROUNDS - 1].ends_with("ask merge-net ready again"),
            "the last line doesn't say main kept moving and to ask again: {said:?}"
        );
    }

    #[test]
    fn a_main_that_cant_be_read_again_gives_no_yes() {
        let (answer, weighed, _) = ask(&["aaaa", ""], true);
        assert_eq!(
            (answer, weighed.len()),
            (Err("origin doesn't answer".to_owned()), 1),
            "a yes was given with main unread after it"
        );
    }
}
