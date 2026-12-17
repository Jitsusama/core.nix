//! What a node asks of the account its machine's sessions run as, of
//! an ended quest's scratch: `pi-carry shed`.
//!
//! A stand-in that asks nothing, so the cases of the asking can be
//! read against it: the asking itself is the commit after this one.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

/// How long after an answer that a scratch stays, or that its removal
/// is unfinished, it is asked of again.
pub const ASKED_AGAIN: Duration = Duration::from_secs(60);

/// How many times a quest's scratch is asked of before it is said to
/// stay.
pub const ASKED_AT_MOST: u32 = 5;

/// Has nothing ask through `sheds`, in this stand-in.
#[cfg(test)]
#[must_use]
pub(crate) fn in_this_case(sheds: &Arc<Sheds>) -> InCase {
    let _ = sheds;
    InCase
}

/// A case's asking, which ends with it.
#[cfg(test)]
pub(crate) struct InCase;

/// The asks of `pi-carry shed` a node makes.
pub struct Sheds {
    program: PathBuf,
}

/// What follows an ask.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Next {
    /// Nothing more is asked of this scratch.
    Done,
    /// It is asked of again, this long on.
    Again(Duration),
}

impl Sheds {
    /// The asking of `program`.
    #[must_use]
    pub fn new(program: impl Into<PathBuf>) -> Arc<Self> {
        let program = program.into();
        Arc::new(Self { program })
    }

    /// Asks nothing of quest `id`'s scratch, in this stand-in.
    pub(crate) fn ask(self: &Arc<Self>, id: &str, scratch: &Path) {
        let _ = (&self.program, id, scratch);
    }

    /// Asks nothing and says nothing, in this stand-in.
    pub(crate) fn asked(&self, id: &str, scratch: &Path, tried: u32) -> Next {
        let _ = (&self.program, id, scratch);
        if tried > ASKED_AT_MOST {
            Next::Again(ASKED_AGAIN)
        } else {
            Next::Done
        }
    }

    /// Waits on nothing, in this stand-in.
    #[cfg(test)]
    pub(crate) fn rests(&self) {}
}

/// A `pi-carry` in `dir` that writes down what it is given, a line
/// each time, in `given` beside it, then runs `body`.
#[cfg(test)]
pub(crate) fn stand_in(dir: &Path, body: &str) -> PathBuf {
    let text = dir.join("shed.sh");
    let given = dir.join("given");
    let script = format!("#!/bin/sh\necho \"$*\" >> {}\n{body}\n", given.display());
    fs::write(&text, script).expect("the program's text is written");
    let program = dir.join("pi-carry");
    // Put in place by a process of its own: a file this process
    // wrote can be held open by another test's fork, which would
    // keep it from running.
    let mut put = Command::new("install");
    put.arg("-m755").arg(&text).arg(&program);
    let put = put.status().expect("install runs");
    assert!(put.success(), "wanted the program put in place");
    program
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "QEST-20261126-SKIFF1";

    /// A folder, the scratch of [`ID`] in it, and a program there that
    /// answers `did` of that scratch with `more` among its words, and
    /// exits with `code`.
    fn answering(did: &str, more: &str, code: u8) -> (tempfile::TempDir, PathBuf, Arc<Sheds>) {
        let dir = tempfile::tempdir().expect("a folder");
        let scratch = dir.path().join("scratch").join(ID);
        fs::create_dir_all(&scratch).expect("the scratch is made");
        let path = scratch.display();
        let body = format!(
            "echo '{{\"kind\":\"scratch\",\"path\":\"{path}\",\"did\":\"{did}\"{more}}}'\n\
             echo '{{\"kind\":\"shed\",\"hypha\":\"{ID}\"}}'\nexit {code}"
        );
        let sheds = Sheds::new(stand_in(dir.path(), &body));
        (dir, scratch, sheds)
    }

    /// The lines the log said of the sessions' account.
    fn said() -> Vec<String> {
        crate::lines::said_holding("the account this machine's sessions run as")
    }

    #[test]
    fn a_scratch_the_sessions_account_lets_go_is_said_with_its_bytes() {
        let (_dir, scratch, sheds) = answering("let go", ",\"bytes\":4096", 0);
        assert_eq!(
            (sheds.asked(ID, &scratch, 1), said()),
            (
                Next::Done,
                vec![format!(
                    "{ID}'s scratch here, which this node couldn't empty, is taken away by \
                     the account this machine's sessions run as: 4096 bytes"
                )]
            ),
            "the log says what the sessions' account took, and nothing more is asked"
        );
    }

    #[test]
    fn a_scratch_already_gone_there_is_asked_of_once_and_said_by_no_line() {
        let (dir, scratch, sheds) = answering("gone", "", 0);
        sheds.ask(ID, &scratch);
        sheds.rests();
        // A program never asked wrote nothing down, which reads as that.
        let given = fs::read_to_string(dir.path().join("given")).unwrap_or_default();
        let again = sheds.asked(ID, &scratch, 2);
        assert_eq!(
            (given, again, said()),
            (format!("shed {ID}\n"), Next::Done, Vec::new()),
            "the program is asked by the quest's id, once, and the log says nothing of it"
        );
    }

    #[test]
    fn a_scratch_only_listed_is_asked_of_again_at_once() {
        let (_dir, scratch, sheds) = answering("listed", ",\"bytes\":4096", 1);
        assert_eq!(
            (sheds.asked(ID, &scratch, 1), said()),
            (Next::Again(Duration::ZERO), Vec::new()),
            "a machine's first ask only lists, so the next is made at once, unsaid"
        );
    }

    #[test]
    fn a_scratch_that_stays_is_asked_of_a_minute_on_and_five_times_at_most() {
        let (_dir, unfinished, kept) = answering("kept", "", 1);
        let first = kept.asked(ID, &unfinished, 1);
        let (_dir, scratch, sheds) = answering("stays", ",\"why\":\"a process works in it\"", 1);
        let fourth = sheds.asked(ID, &scratch, 4);
        let fifth = (sheds.asked(ID, &scratch, 5), said());
        let stays = format!(
            "{ID}'s scratch at {} stays, though the account this machine's sessions run as \
             was asked 5 times to take it away, and is asked no more: a process works in it",
            scratch.display()
        );
        let again = Next::Again(ASKED_AGAIN);
        assert_eq!(
            (first, fourth, fifth),
            (again, Next::Again(ASKED_AGAIN), (Next::Done, vec![stays])),
            "one whose removal is unfinished, or that stays, is asked of again a minute on, \
             up to the fifth ask, which says that it stays, and why"
        );
    }

    #[test]
    fn an_answer_of_another_folder_is_believed_of_nothing() {
        let (dir, scratch, sheds) = answering("let go", ",\"bytes\":4096", 0);
        let other = dir.path().join("other").join(ID);
        let believed = format!(
            "the account this machine's sessions run as answered of {:?} where it was asked \
             of {ID}'s scratch at {}, so nothing it said is believed",
            scratch.display().to_string(),
            other.display()
        );
        assert_eq!(
            (sheds.asked(ID, &other, 1), said()),
            (Next::Done, vec![believed]),
            "what is said of a folder that isn't this node's scratch takes nothing as gone"
        );
    }

    #[test]
    fn an_answer_that_names_no_scratch_is_said_with_its_why() {
        let dir = tempfile::tempdir().expect("a folder");
        let body = "echo '{\"kind\":\"failed\",\"why\":\"its record here is live\"}'\nexit 1";
        let sheds = Sheds::new(stand_in(dir.path(), body));
        let nothing = format!(
            "the account this machine's sessions run as was asked to take {ID}'s scratch \
             here away, and said nothing of it: its record here is live"
        );
        assert_eq!(
            (sheds.asked(ID, &dir.path().join(ID), 1), said()),
            (Next::Done, vec![nothing]),
            "an answer with no line of the scratch is said with the reason it gave"
        );
    }

    #[test]
    fn a_program_that_doesnt_run_is_said_once_for_all_it_is_asked() {
        let dir = tempfile::tempdir().expect("a folder");
        let sheds = Sheds::new(dir.path().join("no-such"));
        let asked = [
            sheds.asked(ID, &dir.path().join(ID), 1),
            sheds.asked("QEST-20261126-SKIFF2", &dir.path().join(ID), 1),
        ];
        let said = said();
        assert_eq!(
            (asked, said.len()),
            ([Next::Done, Next::Done], 1),
            "wanted one line for both asks, and got {said:?}"
        );
    }
}
