//! The end a holder keeps twice: as its program ends, with the tail as
//! read so far, and again once the program's last output is read. A
//! reader that finds the file between the two can't tell its tail from
//! the program's last, so the file says `unread` until the second.
//!
//! No case here reads the file between the two by looking in time:
//! the holder waits half a second there at the most, and a thread
//! held longer than that reads the second. One case stands where the
//! holder's wait stands and reads the file from inside it. The other
//! has a real holder end and reads the file it leaves.
//!
//! The program of that one leaves a child that keeps its terminal
//! open, so the holder waits its whole patience for last output. It
//! shows nothing, so the tail is the same in both. The child is deaf
//! to a hangup: a shell may take the terminal as its own as it
//! starts, which hangs the terminal up as the shell exits, and a
//! child that heeds that dies with it and keeps nothing open.

use std::path::Path;

use super::super::super::outcome::{self, Outcome};
use super::super::twice::keeps_twice;
use super::super::{Ending, Holding};
use super::{Given, SystemJournal, exited, holding_in, shown};

/// What the file kept of the hold `id` in `dir` says, key by key.
fn kept_as_said(dir: &Path, id: &str) -> serde_json::Value {
    let said = std::fs::read(outcome::path(dir, id)).expect("a kept end");
    serde_json::from_slice(&said).expect("a kept end is JSON")
}

/// How a hold's program ended, as a holder first keeps it: with the
/// code 3, four seconds after the hold began, having shown nothing.
fn ended_with_three() -> Outcome {
    let ended = serde_json::json!({
        "id": "trial1", "command": ["sh"], "code": 3,
        "since": "2026-01-01T00:00:00Z", "at": "2026-01-01T00:00:04Z",
    });
    serde_json::from_value(ended).expect("an outcome")
}

/// Has a holder keep `ended` twice in `dir`, as it does at its
/// program's end, waiting on `read` where it waits for the program's
/// last output.
async fn kept_twice_in(dir: &Path, ended: Outcome, read: impl Future<Output = ()>) {
    let command = ["sh".to_owned()];
    let (environment, journal) = (Given(Vec::new()), SystemJournal::at(&dir.join("journal")));
    let holding = Holding {
        dir,
        realm: "harbour",
        id: "trial1",
        command: &command,
        through: &[],
        folder: dir,
        environment: &environment,
        journal: &journal,
        ending: Ending::Unsignalled,
        node: None,
        never_joined: false,
        timed: None,
    };
    keeps_twice(&holding, ended, &shown(), read).await;
}

// A reader that finds a kept end between the two takes its tail for
// the program's last only where the file says the holder has read the
// last output; so the first file says it hasn't, and the file is kept
// again even where the tail stands as it was, or it would say so for
// good. The file is read from inside the wait the holder keeps
// between the two, so the reading comes between them whatever the
// clock does.
#[tokio::test]
async fn a_kept_end_says_unread_until_its_holder_has_read_the_last_output() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let dir = root.path();
    let mut between = None;
    let read = async { between = Some(kept_as_said(dir, "trial1")) };
    kept_twice_in(dir, ended_with_three(), read).await;
    let first = between.expect("the holder waits for the last output between its two keeps");
    assert_eq!(
        first.get("unread"),
        Some(&serde_json::Value::Bool(true)),
        "the file as first kept says its last output is unread: {first}"
    );
    let last = kept_as_said(dir, "trial1");
    assert_eq!(
        last.get("unread"),
        None,
        "the file once the holder's wait is over says no such key: {last}"
    );
}

// A holder that has ended has waited for its program's last output
// and kept its end again, so the file it leaves says `unread` no
// more: a reader takes the tail it finds there for the program's
// last. The file is read once the holder has gone, so no reading
// here has to come inside the holder's wait.
#[tokio::test]
async fn a_holder_that_has_ended_leaves_its_kept_end_saying_unread_no_more() {
    let root = tempfile::tempdir().expect("a temporary folder");
    let command = ["sh", "-c", "trap '' HUP; sleep 2 & exit 3"].map(str::to_owned);
    let (dir, _held, holder) = holding_in(
        root.path(),
        Vec::new(),
        Given(Vec::new()),
        command.to_vec(),
        None,
    )
    .await;
    assert_eq!(exited(holder).await, Some(3), "the program exits 3");
    let last = kept_as_said(&dir, "trial1");
    assert_eq!(
        last.get("unread"),
        None,
        "the file a holder that has ended leaves says no such key: {last}"
    );
    assert_eq!(
        last.get("code"),
        Some(&serde_json::Value::from(3)),
        "and the code its program left with: {last}"
    );
}
