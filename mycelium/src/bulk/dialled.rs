//! A bulk stream dialled: SSH or a provider's program, run with the
//! words a way gives for the ask ([`Asked`]), its input and output
//! the stream.
//!
//! What it and the far machine say on its error output is passed on
//! to the log as a link's is ([`refused::turned_away`]), escaped and
//! bounded, and read here for one thing more: a far machine whose
//! node is from before the bulk ask refuses it in the words it
//! refuses every ask it doesn't know, and its stream ends with
//! nothing answered, as one out of reach does. Only those words tell
//! the two apart, so the end that dialled says which it met.
//!
//! A provider's program from before the ask has no word for a
//! stream. It says so in words of its own, which nothing here can
//! know, so what is read is how it ends ([`How::Unheard`]): with
//! nothing come from its output and a code that is neither none nor
//! SSH's for a way that dropped, which a program hands on. A far
//! machine's own end hands its code on the same way, where its node
//! is down, shares no hyphae or is from before the ask in words not
//! read here, so the reading says what was seen and no cause.
//! Nothing is kept of it: the next stream asked runs the program
//! again.

use std::io;
use std::path::Path;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt as _, AsyncWriteExt as _, ReadBuf};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::task::JoinHandle;

use crate::link::dial::bulk::{Asked, Through};
use crate::link::refused;
use crate::rejoin::DROPPED;

/// What ends the line a pinned key's ask is refused in where the far
/// machine's node knows no such ask ([`crate::ssh`]): of a bulk
/// stream, a node from before it.
pub const NO_SUCH_ASK: &str = "all a link key may ask";

/// How long a stream's process is waited on for the end of what it
/// says, once its stream is over: SSH finds a dead connection within
/// 45 seconds, and past this it is stopped.
const ENDS_WITHIN: Duration = Duration::from_secs(60);

/// How long a program that closed its error output is waited on for
/// the code it ends with, before it is read as having ended with
/// none.
const CODE_WITHIN: Duration = Duration::from_secs(5);

/// How much of a line of the error output is kept to read its end.
const END_KEPT: usize = 256;

/// The file name of the program at `path`, as a sentence names it:
/// the whole word where it has none.
fn named(path: &str) -> String {
    let name = Path::new(path).file_name();
    name.and_then(std::ffi::OsStr::to_str)
        .map_or_else(|| path.to_owned(), str::to_owned)
}

/// A bulk stream to a machine, and the process that carries it.
#[derive(Debug)]
pub struct Stream {
    /// What the far end says.
    pub reading: Marking,
    /// What this end says.
    pub writing: ChildStdin,
    /// How it ended, once it has.
    pub ended: Ended,
}

/// The process that carried a bulk stream, until it is dropped, which
/// stops it.
#[derive(Debug)]
pub struct Ended {
    unasked: JoinHandle<bool>,
    process: Child,
    /// Set once anything came from the process's output.
    heard: Arc<AtomicBool>,
    /// The provider's program it is, by its path, where it is one.
    program: Option<String>,
}

/// How a stream's process ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum How {
    /// The far machine's node refused the ask as one it doesn't
    /// know: it is from before the bulk ask.
    Unasked,
    /// The provider's program that carried it ended with a code of
    /// its own and nothing come from its output, as one with no word
    /// for a stream would, and as a far end that can't land one
    /// would.
    Unheard {
        /// The program, by its file's name.
        program: String,
        /// The code it ended with.
        code: u8,
    },
    /// Any other way, as a stream that dropped or one that ran its
    /// course.
    Otherwise,
}

impl Stream {
    /// Dials the stream `asked`, through what it names.
    ///
    /// # Errors
    ///
    /// When what it is run through can't be started.
    pub fn dialled(asked: &Asked) -> io::Result<Self> {
        match &asked.through {
            Through::Ssh => Self::run("ssh", asked),
            Through::Program(path) => Self::run(path, asked),
        }
    }

    /// The stream `asked`, run as `program`, which a case names a
    /// stand-in for SSH.
    pub(crate) fn run(program: &str, asked: &Asked) -> io::Result<Self> {
        let mut process = Command::new(program)
            .args(&asked.words)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            // A stream given up on ends with its asker.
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
        let heard = Arc::new(AtomicBool::new(false));
        Ok(Self {
            reading: Marking {
                reading,
                heard: Arc::clone(&heard),
            },
            writing,
            ended: Ended {
                unasked: tokio::spawn(unasked(said, from)),
                process,
                heard,
                program: match &asked.through {
                    Through::Ssh => None,
                    Through::Program(path) => Some(path.clone()),
                },
            },
        })
    }
}

impl Ended {
    /// How the stream's process ended, read once it has said all it
    /// says: the stream's own pipes are to be dropped first, so the
    /// process ends. One that still says more [`ENDS_WITHIN`] on is
    /// stopped, and read as having ended in no way that is told
    /// apart.
    pub async fn how(mut self) -> How {
        let said = tokio::time::timeout(ENDS_WITHIN, &mut self.unasked).await;
        match said {
            Ok(Ok(true)) => return How::Unasked,
            Ok(_) => {}
            Err(_) => return How::Otherwise,
        }
        let Some(program) = self.program.take() else {
            return How::Otherwise;
        };
        if self.heard.load(Ordering::Relaxed) {
            return How::Otherwise;
        }
        let ended = tokio::time::timeout(CODE_WITHIN, self.process.wait()).await;
        // One a signal ended gives no code, and says nothing of what
        // words it has.
        let code = match ended {
            Ok(Ok(status)) => status.code(),
            Ok(Err(_)) | Err(_) => None,
        };
        match code.map(u8::try_from) {
            Some(Ok(code)) if code != 0 && i32::from(code) != DROPPED => How::Unheard {
                program: named(&program),
                code,
            },
            _ => How::Otherwise,
        }
    }
}

/// What a stream's process sends, marking that anything came of it:
/// a program that has no word for a stream sends nothing.
#[derive(Debug)]
pub struct Marking {
    reading: ChildStdout,
    /// Set once a read brings anything.
    heard: Arc<AtomicBool>,
}

impl AsyncRead for Marking {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let held = buffer.filled().len();
        let read = Pin::new(&mut self.reading).poll_read(context, buffer);
        let brought = buffer.filled().len() > held;
        self.heard.fetch_or(brought, Ordering::Relaxed);
        read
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
