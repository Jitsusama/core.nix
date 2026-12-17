//! The hold a session on a worker machine runs in, asked of its
//! node by `mycelium holds` for no longer than a bound.

use std::io;
use std::path::Path;
use std::time::Duration;

use mycelium::hold;

/// How long `mycelium holds` waits to send its node the ask of the
/// hold it runs in, and again for the answer: a node that takes the
/// ask and never answers holds the command no longer, and what the
/// session's own account holds is then listed without that record.
const WITHIN: Duration = Duration::from_secs(5);

/// The record of the hold this process runs in, as the node at the
/// worker socket `worker` answers `{"HeldOwn": {}}`, or why it gave
/// none. The ask is written whole within [`WITHIN`] and its answer
/// read whole within as long again, however often a little more of
/// either goes or comes ([`mycelium::client::line_asked_within`]);
/// a node given up on is said so ([`given_up`]). It is read as the
/// records of the folder of holds are, so it prints as they do.
pub(super) fn own_held(worker: &Path) -> io::Result<hold::Held> {
    let asked = b"{\"HeldOwn\":{}}\n";
    let answer = mycelium::client::line_asked_within(worker, asked, WITHIN).map_err(given_up)?;
    let mut answer: serde_json::Value =
        serde_json::from_slice(&answer).map_err(io::Error::other)?;
    if let Some(why) = answer.get("Err").and_then(serde_json::Value::as_str) {
        return Err(io::Error::other(why.to_owned()));
    }
    answer
        .pointer_mut("/Ok/HeldOwn")
        .map(serde_json::Value::take)
        .and_then(|record| serde_json::from_value(record).ok())
        .ok_or_else(|| io::Error::other("its worker socket answered no record"))
}

/// `why` an ask of the node failed, said in words of its own where
/// the ask or its answer was given up on for taking longer than
/// [`WITHIN`]: the socket's own word for that names no node and no
/// bound. Any other failure is as it was.
fn given_up(why: io::Error) -> io::Error {
    match why.kind() {
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => io::Error::new(
            why.kind(),
            format!(
                "its node took the ask and didn't answer within {} seconds",
                WITHIN.as_secs()
            ),
        ),
        _ => why,
    }
}
