//! What is said of a hold that isn't held any more, and of a start
//! of its program that failed: how it ended and the last it showed,
//! as its holder kept them, and what its holder tried that didn't
//! start ([`unstarted`]), which `mycelium holds ID` says of a hold
//! that still stands too.

use std::io;
use std::path::Path;

use mycelium::hold::outcome::unstarted::{self, Unstarted};
use mycelium::hold::{self, Held};

/// That nothing is held as `id` in `dir`: how it ended and the last its
/// program showed when its holder kept them, else where to look for what
/// is held, and after either the last start of its program that failed,
/// where its holder kept one ([`failed_start`]).
pub(super) fn not_held(dir: &Path, id: &str) -> io::Error {
    let said = match hold::outcome::read(dir, id) {
        Err(error) => format!("nothing is held as {id}: it ended, but how can't be read: {error}"),
        Ok(None) => format!("nothing is held as {id}; `mycelium holds` lists what is"),
        // What a program typed in shows may hold what was typed.
        Ok(Some(ended)) if ended.typed && ended.tail.is_empty() => format!(
            "nothing is held as {id}: it {} at {}; what it showed isn't kept, as a key \
             was typed in it",
            ended.how(),
            ended.at,
        ),
        Ok(Some(ended)) if ended.tail.is_empty() => format!(
            "nothing is held as {id}: it {} at {}, showing nothing",
            ended.how(),
            ended.at,
        ),
        // One line, as every line said is, each of its words quoted.
        Ok(Some(ended)) => format!(
            "nothing is held as {id}: it {} at {}, its last words: {}",
            ended.how(),
            ended.at,
            ended
                .tail
                .iter()
                .map(|line| format!("{line:?}"))
                .collect::<Vec<_>>()
                .join(", "),
        ),
    };
    io::Error::new(io::ErrorKind::NotFound, said + &failed_start(dir, id))
}

/// What is said, after how the hold `id` in `dir` ended, of the last
/// start of its program that failed: the program its holder ran,
/// when, and the system's error, last since it has no bound; nothing
/// where its holder kept none. The program and the error are the
/// system's words of a start and none of the login's, so a machine
/// asking over its link key is told them too.
pub(super) fn failed_start(dir: &Path, id: &str) -> String {
    unstarted::read(dir, id).map_or_else(String::new, |tried| {
        format!(
            "; its last start that failed was of {} at {}: {}",
            tried.program, tried.at, tried.error
        )
    })
}

/// The record of a hold as `mycelium holds ID` prints it: what its
/// holder keeps, and under `unstarted` what that holder tried when a
/// start of its program last failed, where it keeps that.
#[derive(serde::Serialize)]
pub(super) struct Said<'a> {
    #[serde(flatten)]
    held: &'a Held,
    #[serde(skip_serializing_if = "Option::is_none")]
    unstarted: Option<Unstarted>,
}

/// What `mycelium holds ID` prints of `held`, a hold in `dir`.
pub(super) fn said<'a>(dir: &Path, held: &'a Held) -> Said<'a> {
    Said {
        held,
        unstarted: unstarted::read(dir, &held.id),
    }
}

#[cfg(test)]
mod tests {
    use mycelium::hold::outcome::{self, Outcome};

    use super::*;

    /// What a holder keeps of a bare `pi` it couldn't find, read from
    /// the members its file holds: this program knows the record by
    /// its file alone.
    fn tried(id: &str) -> Unstarted {
        let error = "No such file or directory (os error 2)";
        let kept = serde_json::json!({
            "id": id, "at": "2026-12-18T05:44:10Z", "named": "again", "program": "pi",
            "words": 3, "error": error, "errno": 2, "failed": "program",
            "as_held": "unstarted",
        });
        serde_json::from_value(kept).expect("what a holder keeps")
    }

    // A hold whose start failed and that then ended said how it ended
    // and nothing of the start: whoever asked after it read an exit
    // code, and no word of the program that was never found.
    #[test]
    fn a_hold_that_ended_says_its_last_start_that_failed_after_how_it_ended() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ended = Outcome {
            id: "u1".to_owned(),
            command: vec!["pi".to_owned()],
            since: "2026-12-18T05:00:00Z".to_owned(),
            at: "2026-12-18T06:00:00Z".to_owned(),
            code: Some(3),
            signal: None,
            tail: Vec::new(),
            asked: false,
            typed: false,
            pid: None,
            counted: None,
        };
        outcome::write(dir.path(), &ended).expect("it is kept");
        assert_eq!(failed_start(dir.path(), "u1"), "", "none kept, none said");
        unstarted::keep(dir.path(), &tried("u1")).expect("what it tried is kept");
        assert_eq!(
            not_held(dir.path(), "u1").to_string(),
            "nothing is held as u1: it exited 3 at 2026-12-18T06:00:00Z, showing nothing; its \
             last start that failed was of pi at 2026-12-18T05:44:10Z: No such file or \
             directory (os error 2)"
        );
    }

    // A hold that fell back still stands, so nothing says it ended:
    // its own line is where a reader on its machine finds what its
    // holder tried.
    #[test]
    fn a_hold_that_stands_says_what_its_holder_tried_in_its_own_line() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let held = Held {
            id: "u2".to_owned(),
            command: vec!["pi".to_owned()],
            folder: dir.path().to_owned(),
            holder: 7,
            pid: 8,
            parked: false,
            since: "2026-12-18T05:00:00Z".to_owned(),
            joined: Some(0),
            unjoined_since: None,
            windows: Vec::new(),
        };
        let plain = serde_json::to_value(&held).expect("a record");
        let line = |dir: &Path| serde_json::to_value(said(dir, &held)).expect("a line");
        assert_eq!(line(dir.path()), plain, "with none kept, the record alone");
        unstarted::keep(dir.path(), &tried("u2")).expect("what it tried is kept");
        let said = line(dir.path());
        assert_eq!(
            said["unstarted"],
            serde_json::to_value(tried("u2")).expect("what it tried"),
            "wanted: what its holder tried, under `unstarted`: {said}"
        );
        assert_eq!(said["id"], "u2", "beside the record's own members: {said}");
    }
}
