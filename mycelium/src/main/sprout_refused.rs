//! How `mycelium sprout` refuses what it never asks a node, or asks
//! no more of one: as a failure, however its answer is printed. With `-o json` the
//! refusal is printed first, as a socket answers one, and the command
//! then ends as it does where it says the refusal in words: the same
//! line last on its error stream and the same exit. A program that
//! runs the command reads how it ended, so one that ended well on a
//! refusal read as a lane begun.

use std::io;

use mycelium::flow::Refusal;
use mycelium::wire::Answer;

use super::{Output, print_line};

/// Refuses a sprout judged on this machine's own disk, before its
/// node is asked: the command's own error, and with `-o json` printed
/// first as the node answers a refusal.
pub(super) fn judged_here(output: &Output, refused: Refusal) -> io::Result<()> {
    let why = io::Error::new(io::ErrorKind::InvalidInput, refused.why.clone());
    said(output, &Answer::Refused(refused), why)
}

/// Refuses a sprout for what `refused` says, before its node is asked
/// or once a node from before one of its options has refused it: the
/// command's own error, and with `-o json` printed first as either
/// socket answers a failure.
pub(super) fn failing(output: &Output, refused: io::Error) -> io::Result<()> {
    said(output, &Answer::Err(refused.to_string()), refused)
}

/// Fails as `why`, `answer` printed first where JSON is asked for.
fn said(output: &Output, answer: &Answer, why: io::Error) -> io::Result<()> {
    if output.json() {
        print_line(answer)?;
    }
    Err(why)
}
