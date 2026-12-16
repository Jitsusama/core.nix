//! A bulk stream dialled: SSH, run with the words a way gives for
//! the ask ([`Asked`]), its input and output the stream.
//!
//! What SSH and the far machine say on its error output is passed on
//! to the log as a link's is ([`refused::turned_away`]), and read
//! here for one thing more: a far machine whose node is from before
//! the bulk ask refuses it in the words it refuses every ask it
//! doesn't know, and its stream ends with nothing answered, as one
//! out of reach does. Only those words tell the two apart, so a
//! sender says which it met.

use std::io;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWriteExt as _};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::task::JoinHandle;

use crate::link::dial::bulk::Asked;
use crate::link::refused;

/// What ends the line a pinned key's ask is refused in where the far
/// machine's node knows no such ask ([`crate::ssh`]): of a bulk
/// stream, a node from before it.
pub const NO_SUCH_ASK: &str = "all a link key may ask";

/// How long a stream's process is waited on for the end of what it
/// says, once its stream is over: SSH finds a dead connection within
/// 45 seconds, and past this it is stopped.
const ENDS_WITHIN: Duration = Duration::from_secs(60);

/// How much of a line of the error output is kept to read its end.
const END_KEPT: usize = 256;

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
pub struct Ended {
    unasked: JoinHandle<bool>,
    _process: Child,
}

impl Stream {
    /// Dials the stream `asked` over SSH.
    ///
    /// # Errors
    ///
    /// When SSH can't be started.
    pub fn dialled(asked: &Asked) -> io::Result<Self> {
        Self::through("ssh", asked)
    }

    /// The stream `asked`, run as `program`, which a case names a
    /// stand-in for SSH.
    pub(super) fn through(program: &str, asked: &Asked) -> io::Result<Self> {
        let mut process = Command::new(program)
            .args(&asked.words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let pipes = (
            process.stdout.take(),
            process.stdin.take(),
            process.stderr.take(),
        );
        let (Some(reading), Some(writing), Some(said)) = pipes else {
            return Err(io::Error::other("the stream's program gave no pipes"));
        };
        let from = format!("bulk stream to {}", asked.destination);
        Ok(Self {
            reading,
            writing,
            ended: Ended {
                unasked: tokio::spawn(unasked(said, from)),
                _process: process,
            },
        })
    }
}

impl Ended {
    /// Whether the far machine's node refused the ask as one it
    /// doesn't know, read once the stream's process has said all it
    /// says: the stream's own pipes are to be dropped first, so the
    /// process ends. One that still says more [`ENDS_WITHIN`] on is
    /// stopped, and read as having said no such thing.
    pub async fn unasked(mut self) -> bool {
        let said = tokio::time::timeout(ENDS_WITHIN, &mut self.unasked).await;
        matches!(said, Ok(Ok(true)))
    }
}

/// Passes on to the log each line `said` holds, behind `from`, and
/// gives whether one of them ends as the refusal of an ask its
/// machine's node doesn't know ([`NO_SUCH_ASK`]).
async fn unasked(mut said: impl AsyncRead + Unpin, from: String) -> bool {
    let (mut passed_on, passed) = tokio::io::duplex(8 * 1024);
    let relayed = tokio::spawn(refused::turned_away(passed, from));
    let (mut unasked, mut line) = (false, Vec::new());
    let mut read = [0; 4096];
    loop {
        let many = match said.read(&mut read).await {
            Ok(0) | Err(_) => break,
            Ok(many) => many,
        };
        for byte in &read[..many] {
            if *byte == b'\n' {
                unasked |= ends_unasked(&line);
                line.clear();
            } else {
                line.push(*byte);
                if line.len() > 2 * END_KEPT {
                    line.drain(..END_KEPT);
                }
            }
        }
        // Read on where the log's reader ended: the process is never
        // left to block on what it says.
        let _ = passed_on.write_all(&read[..many]).await;
    }
    unasked |= ends_unasked(&line);
    drop(passed_on);
    let _ = relayed.await;
    unasked
}

/// Whether `line` ends as the refusal of an ask its machine's node
/// doesn't know.
fn ends_unasked(line: &[u8]) -> bool {
    line.trim_ascii_end().ends_with(NO_SUCH_ASK.as_bytes())
}
