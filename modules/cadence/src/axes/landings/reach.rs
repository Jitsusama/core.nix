//! When one merge of core's reached the laptop, asked a merge at a time,
//! for the hour's count of the pieces Joel has seen. What a merge moved
//! outside the harness's folder reached him when the first update that
//! built a core holding it ended, and what it moved inside the folder
//! when his install first moved to a commit holding it: a merge that
//! moved both reached him at the later of the two, and one whose way
//! didn't read hasn't. That is stricter than the days' count of what
//! reached him ([`super::reached`]), which counts each change once, by
//! the first way it came: here a piece read as on his machine too soon
//! is a landing read as seen, and a session's run dropped from the card.
//!
//! Two ways it can still read too soon are known and left. A merge
//! reads as reached from the first update that built it, whatever came
//! after: update-to-main writes no ending for a rollback by hand, so a
//! machine rolled back behind a merge reads as holding it still. And
//! his install's moves are found by pi-packages' name in the account's
//! journal, which any program of his can write under, as the days'
//! count finds them.
//!
//! The hour reads no journal for its mains, since ten days of the two
//! journals filled its memory (`axes/repository.rs`). These are read one
//! after the other, each once and within [`READ_WITHIN`], from no
//! earlier than the oldest merge asked of, two days and an hour back at
//! most, and only in an hour with something to ask. What such a read
//! takes of the hour's memory on the laptop hasn't been measured.

use std::collections::BTreeSet;
use std::io;
use std::process::Stdio;
use std::time::Duration;

use super::mirror::{self, IN_CORE};
use super::{built, updates_since};
use crate::records::{self, Look};
use crate::units::journal::answered;
use crate::watch::down::ended;

/// How long the hour waits for journalctl's reading of one of the two
/// journals before reading it as unread, as it does for the relay's
/// (`hour/measures/way_out/relay.rs`): a journalctl held on a journal's
/// file would else hold the card until the hour's unit is ended, half
/// an hour on.
const READ_WITHIN: Duration = Duration::from_secs(60);

/// What a run of journalctl gave: the code it exited with, none where a
/// signal ended it, and what it wrote; or why it couldn't be run or
/// read, or that it was stopped at its deadline.
pub type Ended = io::Result<(Option<i32>, String)>;

/// journalctl run with `asked`, stopped after [`READ_WITHIN`], for the
/// hour: its own complaints go to the hour's journal as it says them.
pub fn aloud(asked: &[&str]) -> Ended {
    ended("journalctl", asked, READ_WITHIN, Stdio::inherit())
}

/// journalctl run with `asked`, stopped after [`READ_WITHIN`], for a
/// look someone typed: its own complaints are dropped, since the look's
/// stderr holds only what the look says, and under JSON only an error
/// as JSON. A read that failed is still said, by its code.
pub fn quietly(asked: &[&str]) -> Ended {
    ended("journalctl", asked, READ_WITHIN, Stdio::null())
}

/// What says when a merge of core's main reached the laptop.
#[derive(Debug, Default)]
pub struct Reach {
    /// The commits of core's main over the days asked of, newest first.
    pub(crate) main: Vec<String>,
    /// Each update's look at main, as the commit of core it built.
    pub(crate) updates: Vec<Look>,
    /// Each move of his install, as the commit it moved to.
    pub(crate) moves: Vec<Look>,
}

/// What journalctl answers to `asked`, by `run`, which runs it: no line
/// where its match found none, which it says by a failure's code, and
/// why where it didn't read, as the tick tells the two ([`answered`]).
/// Its own word of a failure isn't read here: where `run` lets it
/// through, it stands in the hour's journal beside this one. One that
/// isn't there, or may not be run, is said as not run, as on a machine
/// that keeps no journal. One that ran past its time is said in the
/// run's own words of it. Any other failure is said as no answer, be
/// it one that came once it was running or one that kept it from
/// starting, as a machine out of processes or memory does: the run
/// hands back one error for both, whose own words, said after, tell
/// which.
fn journal(asked: &[&str], run: impl FnOnce(&[&str]) -> Ended) -> Result<String, String> {
    let (code, said) = run(asked).map_err(|error| match error.kind() {
        io::ErrorKind::TimedOut => error.to_string(),
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied => {
            format!("journalctl couldn't be run: {error}")
        }
        _ => format!("journalctl gave no answer: {error}"),
    })?;
    let asked: Vec<String> = asked.iter().map(|one| (*one).to_owned()).collect();
    answered(&asked, code, said.as_bytes(), b"")
        .map_err(|why| why.trim_end_matches([':', ' ']).to_owned())
}

/// The looks `journal` holds as `read` reads them, or why it wasn't
/// read. One read that holds no line is said by nothing.
fn looks(
    what: &str,
    journal: Result<String, String>,
    read: impl Fn(&str) -> Vec<Look>,
) -> Result<Vec<Look>, String> {
    journal.map(|journal| read(&journal)).map_err(|error| {
        format!("{what} wasn't read, so no landing that waits on it is read as seen: {error}")
    })
}

impl Reach {
    /// Reads from the machine each update and each move of his install
    /// since `since`, in seconds, to be asked of the commits of `main`,
    /// newest first, with why each journal that didn't read didn't.
    /// `run` runs journalctl with the arguments given ([`aloud`] or
    /// [`quietly`]). Nothing is fetched, and a journal that doesn't
    /// read holds nothing, so none of what waits on it reads as
    /// reached.
    #[must_use]
    pub fn read(
        main: Vec<String>,
        since: i64,
        run: impl Fn(&[&str]) -> Ended,
    ) -> (Self, Vec<String>) {
        let updates = looks(
            "update-to-main's journal",
            updates_since(since, |asked| journal(asked, &run)),
            records::parse_looks,
        );
        let moves = looks(
            "pi-packages' journal of his install's moves",
            mirror::moved_since(since, |asked| journal(asked, &run)),
            mirror::moves,
        );
        let unread = [&updates, &moves]
            .into_iter()
            .filter_map(|read| read.as_ref().err().cloned())
            .collect();
        let reach = Reach {
            main,
            updates: updates.unwrap_or_default(),
            moves: moves.unwrap_or_default(),
        };
        (reach, unread)
    }

    /// When the merge `sha` of core's main, which moved `files`, reached
    /// the laptop, in seconds; none where a part of it hasn't, or the
    /// commits read don't hold it. A merge that moved no file is an
    /// update's, as one whose files aren't known would be.
    #[must_use]
    pub fn at(&self, sha: &str, files: &BTreeSet<String>) -> Option<i64> {
        let installed = |file: &String| {
            file.strip_prefix(IN_CORE)
                .is_some_and(|below| below.starts_with('/'))
        };
        let update = if files.is_empty() || !files.iter().all(installed) {
            Some(self.first_built(&self.updates, sha)?)
        } else {
            None
        };
        let install = if files.iter().any(installed) {
            Some(self.first_built(&self.moves, sha)?)
        } else {
            None
        };
        // One of the two is asked of every merge, and the later is when
        // the last of it came.
        update.max(install)
    }

    /// When the first of `looks` to build the merge `sha`, or a later
    /// commit of main, ended. A look at a commit the main read doesn't
    /// hold, as one built from a branch, says nothing of it.
    fn first_built(&self, looks: &[Look], sha: &str) -> Option<i64> {
        // Newest first, so a commit holds every one at or after its place.
        let place = self.main.iter().position(|one| one == sha)?;
        looks
            .iter()
            .filter(|look| {
                self.main
                    .iter()
                    .position(|one| built(look, one))
                    .is_some_and(|held| held <= place)
            })
            .map(|look| look.at)
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::super::mirror::tests::look;
    use super::*;

    /// A sha of one hex digit forty times, so no two share a prefix.
    fn sha(n: u8) -> String {
        format!("{n:x}").repeat(40)
    }

    /// A main of so many commits, numbered from 1, newest first.
    fn main(commits: u8) -> Vec<String> {
        (1..=commits).rev().map(sha).collect()
    }

    fn files(moved: &[&str]) -> BTreeSet<String> {
        moved.iter().map(|file| (*file).to_owned()).collect()
    }

    #[test]
    fn each_journal_is_read_by_its_own_reader_and_one_that_didnt_read_is_said() {
        // Each journal as journalctl writes it: an update that built a
        // core at 5000, and his install's move at 6000.
        let both = |asked: &[&str]| -> Ended {
            let said = if asked.contains(&"update-to-main.service") {
                r#"5000.0 host update[1]: {"step":"done","followed":{"core":"aaaa"}}"#
            } else {
                "6000.5 host pi-packages[7]: agentic-harness.pi: moved from 1111111 to 2222222"
            };
            Ok((Some(0), format!("{said}\n")))
        };
        let held = |looks: &[Look]| -> Vec<(i64, String)> {
            looks.iter().map(|one| (one.at, one.core.clone())).collect()
        };
        let (reach, unread) = Reach::read(main(2), 100, both);
        assert_eq!(
            (held(&reach.updates), held(&reach.moves), unread.len()),
            (
                vec![(5000, "aaaa".to_owned())],
                vec![(6000, "2222222".to_owned())],
                0
            ),
            "a journal wasn't read by its own reader, or one that read was said unread"
        );
        assert_eq!(reach.main, main(2), "main's commits weren't kept to ask of");
        let (reach, unread) = Reach::read(main(2), 100, |asked| {
            if asked.contains(&"--user") {
                Ok((Some(1), String::new()))
            } else {
                both(asked)
            }
        });
        assert_eq!(
            (reach.updates.len(), reach.moves.len(), unread),
            (
                1,
                0,
                vec![
                    "pi-packages' journal of his install's moves wasn't read, so no landing \
                     that waits on it is read as seen: journalctl exited 1"
                        .to_owned()
                ]
            ),
            "a journal that didn't read held a look, took the other with it, or wasn't said"
        );
    }

    #[test]
    fn a_journal_whose_match_found_none_is_no_line_and_one_unread_says_why() {
        let run = |code: Option<i32>, said: &'static str| {
            move |_: &[&str]| -> Ended { Ok((code, said.to_owned())) }
        };
        // Each journal as the hour asks for it, from 100 seconds on.
        let asks = [
            updates_since(100, |asked| asked.join(" ")),
            mirror::moved_since(100, |asked| asked.join(" ")),
        ];
        assert!(
            asks.iter()
                .all(|asked| asked.contains(" --since=@100 ") && asked.contains(" --grep=")),
            "a journal wasn't asked from the time given, or by a match, without which one \
             that holds no line reads as unread: {asks:?}"
        );
        let moved = |code, said| {
            mirror::moved_since(100, |asked| journal(asked, run(code, said)))
                .map(|journal| mirror::moves(&journal).len())
        };
        let a_move = "1795810200.5 host pi-packages[7]: agentic-harness.pi: moved from \
                      1111111 to 2222222\n";
        assert_eq!(
            (moved(Some(0), a_move), moved(Some(1), "-- No entries --\n")),
            (Ok(1), Ok(0)),
            "a journal's lines weren't read, or one whose match found none was unread"
        );
        let failed = moved(Some(1), "");
        assert_eq!(
            failed,
            Err("journalctl exited 1".to_owned()),
            "a journal that didn't read was read as holding no line, or didn't say how it \
             ended and no more, its own word being journalctl's to say"
        );
        let failing = |kind: std::io::ErrorKind| {
            let why = journal(&["--grep=a"], |_| Err(std::io::Error::from(kind)));
            why.expect_err("a journalctl that failed read")
        };
        let began = |kind| {
            let why = failing(kind);
            why.split_once(": ").map(|(began, _)| began.to_owned())
        };
        assert_eq!(
            [
                began(std::io::ErrorKind::NotFound),
                began(std::io::ErrorKind::PermissionDenied),
                began(std::io::ErrorKind::InvalidData),
            ]
            .map(Option::unwrap_or_default),
            [
                "journalctl couldn't be run",
                "journalctl couldn't be run",
                "journalctl gave no answer",
            ],
            "a journalctl that isn't there or may not be run wasn't said as not run, or \
             one that failed once running was"
        );
        let stopped = journal(&["--grep=a"], |_| {
            Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "journalctl took over 60s",
            ))
        });
        assert_eq!(
            stopped.clone(),
            Err("journalctl took over 60s".to_owned()),
            "a journal stopped at its deadline didn't say so"
        );
        assert_eq!(
            looks("a journal", stopped, mirror::moves),
            Err(
                "a journal wasn't read, so no landing that waits on it is read as seen: \
                 journalctl took over 60s"
                    .to_owned()
            ),
            "a journal that didn't read held a look, or didn't say what that leaves unseen"
        );
    }

    #[test]
    fn a_merge_reached_him_at_the_first_update_that_built_it_or_a_later_one() {
        let reach = Reach {
            main: main(4),
            updates: vec![
                look(9000, &sha(4)),
                look(5000, &sha(1)),
                look(7000, &sha(3)),
                // Built from a branch: no commit of main's.
                look(6000, &sha(9)),
            ],
            moves: Vec::new(),
        };
        let at = |n: u8| reach.at(&sha(n), &files(&["modules/a/a.rs"]));
        assert_eq!(at(1), Some(5000), "the update that built it");
        assert_eq!(at(2), Some(7000), "the first update past it");
        assert_eq!(at(3), Some(7000), "its own update, not a later");
        assert_eq!(at(4), Some(9000), "the newest, built last");
        assert_eq!(at(9), None, "a commit main doesn't hold");
        assert_eq!(
            reach.at(&sha(2), &BTreeSet::new()),
            Some(7000),
            "a merge that moved no file wasn't an update's"
        );
    }

    #[test]
    fn a_merge_no_update_has_built_hasnt_reached_him() {
        let reach = Reach {
            main: main(3),
            updates: vec![look(5000, &sha(1))],
            moves: Vec::new(),
        };
        let moved = files(&["modules/a/a.rs"]);
        assert_eq!(
            reach.at(&sha(2), &moved),
            None,
            "an update at an older commit built it"
        );
        assert_eq!(
            Reach::default().at(&sha(1), &moved),
            None,
            "a merge reached him with nothing read"
        );
    }

    #[test]
    fn what_a_merge_moved_in_the_harness_reached_him_when_his_install_moved() {
        // An update built past the second merge at 5000, and his install
        // moved to it at 8000, named short as pi-packages names a version.
        let reach = Reach {
            main: main(3),
            updates: vec![look(5000, &sha(3))],
            moves: vec![look(8000, &sha(2)[..8])],
        };
        let harness = files(&["harness/extensions/a.ts", "harness/lib/b.ts"]);
        let both = files(&["harness/lib/b.ts", "modules/a/a.rs"]);
        let beside = files(&["harness.nix", "harnesses/a.rs"]);
        assert_eq!(
            reach.at(&sha(2), &harness),
            Some(8000),
            "a merge to the harness alone reached him by an update, not his install"
        );
        assert_eq!(
            reach.at(&sha(2), &both),
            Some(8000),
            "a merge to both reached him before the later of the two"
        );
        assert_eq!(
            reach.at(&sha(2), &beside),
            Some(5000),
            "a file named like the harness's folder was read as within it"
        );
        assert_eq!(
            reach.at(&sha(3), &harness),
            None,
            "a merge to the harness reached him with his install still behind it"
        );
        // The harness's side unread: no move is known, and an update
        // alone brings none of the folder.
        let unread = Reach {
            moves: Vec::new(),
            ..reach
        };
        assert_eq!(
            (unread.at(&sha(2), &harness), unread.at(&sha(2), &both)),
            (None, None),
            "with his install's moves unread a merge to the harness reached him"
        );
    }
}
