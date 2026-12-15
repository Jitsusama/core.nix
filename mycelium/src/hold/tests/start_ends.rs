//! A hold's end, as whoever started it is told. A start may name
//! who is told once the holder it began has ended: the hold's id,
//! how its holder ended and how long after it held. Only the process
//! that started a holder is its parent, so only it hears the end the
//! moment it comes, and what it is told is from no file of the hold.
//! A holder that never held is told of to nobody, and what a node's
//! log says of a hold that failed early is said beside the telling.
//!
//! Each case but the last starts a hold through a starter whose
//! holder is a stand-in that says it holds and then ends as told.

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::ExitStatus;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::hold::start::{Ends, How, Scope, Starter, ends};

/// How long a case waits to be told of an end: far past the instant a
/// stand-in takes to end, for a machine building much else, and never
/// waited out by a case that passes, which is told at once.
const PATIENCE: Duration = Duration::from_secs(30);

/// What a start is told of its hold's end: the hold's id, how its
/// holder ended and how long after it held.
type Told = (String, Option<ExitStatus>, Duration);

/// A starter of holds whose holder is a stand-in at `program` that
/// does as `does` says.
fn starter(program: &Path, does: &str) -> Starter {
    crate::stand_in::program(program, &format!("#!/bin/sh\n{does}\n"));
    Starter {
        program: program.to_owned(),
        scope: Scope::None,
        kit: None,
        worker_socket: None,
    }
}

/// Who is told a hold's end, as `tells` hears it.
fn telling(tells: mpsc::Sender<Told>) -> Ends {
    Box::new(move |id, status, after| {
        tells
            .send((id.to_owned(), status, after))
            .expect("its case still listens");
    })
}

/// Starts a hold of `starter` in `folder`, as a node does `by_a_node`
/// and as a terminal does otherwise, whose end is told to `tells`.
fn started(
    starter: &Starter,
    folder: &Path,
    by_a_node: bool,
    tells: mpsc::Sender<Told>,
) -> io::Result<String> {
    let command = ["true".to_owned()];
    let told = (&[][..], &command[..]);
    let mode = (by_a_node, How::default());
    let told_to = (|_| (), Some(telling(tells)));
    starter
        .start_ending(
            crate::hold::new_id(),
            "harbour",
            folder,
            told,
            mode,
            told_to,
        )
        .map(|(id, _)| id)
}

/// What a node's log says of hold `id` once its holder has ended as
/// `how` says, with what it ended as and how long after it held, no
/// outcome of it kept in `held`, its end told to `tells`.
fn said_as_it_ended(
    held: &Path,
    id: &str,
    (status, after): (ExitStatus, Duration),
    tells: mpsc::Sender<Told>,
) -> Vec<String> {
    ends::ended(id, (Some(status), after), Some(held), Some(telling(tells)));
    crate::lines::said_holding(id)
}

// A node that started a hold heard of its end only from the hold's
// files, by its watch of them. A hold ended by the machine's want of
// memory keeps no file to hear of, and its holder's own parent is
// the one process that is handed how it ended.
#[test]
fn a_start_is_told_its_holds_end_by_how_its_holder_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tells, told) = mpsc::channel();
    let before = Instant::now();
    let left = starter(&dir.path().join("leaves"), "echo held\nexit 7");
    let id = started(&left, dir.path(), true, tells.clone()).expect("its holder held");
    let (ended, status, after) = told.recv_timeout(PATIENCE).expect("its end is told");
    assert_eq!(ended, id, "the hold whose end it is, by its id");
    assert_eq!(
        status.as_ref().and_then(ExitStatus::code),
        Some(7),
        "how its holder ended, as its parent was handed it: {status:?}"
    );
    assert!(
        Duration::ZERO < after && after <= before.elapsed(),
        "how long after it held, which is some time and no longer than since before its \
         start: {after:?}"
    );
    // One a signal ended, started as a terminal starts its own, is
    // told by the signal.
    let killed = starter(&dir.path().join("killed"), "echo held\nkill -9 $$");
    let id = started(&killed, dir.path(), false, tells).expect("its holder held");
    let (ended, status, _) = told.recv_timeout(PATIENCE).expect("its end is told");
    assert_eq!(ended, id, "the second hold, by its id");
    assert_eq!(
        status.as_ref().and_then(ExitStatusExt::signal),
        Some(9),
        "the signal that ended its holder: {status:?}"
    );
    assert_eq!(
        told.recv_timeout(PATIENCE),
        Err(mpsc::RecvTimeoutError::Disconnected),
        "each end is told once, and whoever was to be told is let go after it"
    );
}

#[test]
fn a_holder_that_never_held_has_no_end_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (tells, told) = mpsc::channel();
    let full = starter(&dir.path().join("full"), "echo 'no room'\nexit 7");
    let refused = started(&full, dir.path(), true, tells);
    assert!(refused.is_err(), "it holds nothing: {refused:?}");
    assert_eq!(
        told.recv_timeout(PATIENCE),
        Err(mpsc::RecvTimeoutError::Disconnected),
        "a holder that held nothing ended no hold, so nothing is told and whoever was to \
         be told is let go"
    );
}

#[test]
fn a_nodes_hold_that_failed_early_is_said_on_its_log_and_told_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let left = ExitStatus::from_raw(7 << 8);
    let (tells, told) = mpsc::channel();
    let soon = Duration::from_secs(41);
    assert_eq!(
        said_as_it_ended(dir.path(), "a1", (left, soon), tells.clone()),
        ["hold a1 kept no outcome, as its holder exited 7, 41s after it was started"],
        "what the log said of a hold that failed early, before a start could be told its \
         end, is said as it was"
    );
    assert_eq!(
        told.try_recv(),
        Ok(("a1".to_owned(), Some(left), soon)),
        "and its start is told the same end, by the time the log has said it"
    );
    // Past the minute the log says nothing of it, and the telling is
    // no less whole.
    let late = crate::hold::start::ENDS_EARLY;
    assert_eq!(
        said_as_it_ended(dir.path(), "b2", (left, late), tells),
        Vec::<String>::new(),
        "an end past the minute is no early one"
    );
    assert_eq!(
        told.try_recv(),
        Ok(("b2".to_owned(), Some(left), late)),
        "and its start is told it all the same"
    );
}
