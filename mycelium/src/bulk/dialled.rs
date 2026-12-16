//! A bulk stream dialled: SSH, run with the words a way gives for
//! the ask ([`Asked`]), its input and output the stream.

use std::io;

use tokio::process::{ChildStdin, ChildStdout};

use crate::link::dial::bulk::Asked;

/// A bulk stream to a machine, and the process that carries it.
#[derive(Debug)]
pub struct Stream {
    /// What the landing end answers.
    pub reading: ChildStdout,
    /// What this end sends.
    pub writing: ChildStdin,
    /// How it ended, once it has.
    pub ended: Ended,
}

/// The process that carried a bulk stream, until it is dropped, which
/// stops it.
#[derive(Debug)]
pub struct Ended(());

impl Stream {
    /// The stream `asked`, run as `program`, which a case names a
    /// stand-in for SSH.
    pub(super) fn through(program: &str, asked: &Asked) -> io::Result<Self> {
        todo!("{program} carries the stream to {}", asked.destination)
    }
}

impl Ended {
    /// Whether the far machine's node refused the ask as one it
    /// doesn't know, read once the stream's process has said all it
    /// says.
    pub async fn unasked(self) -> bool {
        todo!("whether the far node knows the ask")
    }
}
