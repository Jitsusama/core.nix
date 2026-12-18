//! What `pi-carry ahead` said, read: the one line it answers a pass
//! asked on the machine its session runs on, and the one it answers
//! a pass kept as landed.
//!
//! The harness says everything on its output, a line of JSON, and
//! ends 0 where it answered the ask, 1 where a pass was due and none
//! was packed, and 64 where it was asked wrongly, as a harness from
//! before a pass ahead reads the ask. Its last line that is JSON and
//! names a `kind` is its answer; what it says beside is no answer.

/// What the harness answered a pass asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Packed {
    /// It packed a pass: its number, how many parts the node is to
    /// send, and whether it names the session's trees alone,
    /// holding nothing of the scratch, which its line says as `bare`.
    Pass {
        /// The pass's number, from one.
        pass: u64,
        /// How many parts it lies in.
        parts: u64,
        /// Whether it holds nothing of the scratch.
        no_scratch: bool,
    },
    /// Nothing changed since a pass that stands whole at the
    /// landing: its number, and whether its file names the session's
    /// trees anew, so the landing reads it again.
    Stands {
        /// The number of the pass that stands.
        pass: u64,
        /// Whether its file was written anew.
        renamed: bool,
    },
    /// No pass is due, and why, in the harness's words.
    Not(String),
}

/// Why no pass was packed though one was due.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpacked {
    /// Why, in the harness's words, or how it ended where it said
    /// none.
    pub why: String,
    /// Whether only a pass that holds the scratch whole can be
    /// packed next.
    pub whole_next: bool,
}

impl Unpacked {
    /// One that says nothing of a whole pass.
    #[must_use]
    pub const fn of(why: String) -> Self {
        Self {
            why,
            whole_next: false,
        }
    }
}

/// What `pi-carry ahead` answered a pass asked, from the `code` it
/// exited with, none where a signal ended it, and its `output`.
///
/// # Errors
///
/// Where no pass was packed though one was due: why, in the
/// harness's words, and whether it said only a whole pass can be
/// packed next; and where it answered nothing that reads as an
/// answer, how it ended.
pub fn packed(_code: Option<i32>, _output: &[u8]) -> Result<Packed, Unpacked> {
    Err(Unpacked::of(String::new()))
}

/// Whether `pi-carry ahead --landed` kept pass `pass` as landed,
/// from the `code` it exited with and its `output`.
///
/// # Errors
///
/// Why it kept none, in the harness's words, or how it ended where
/// it said none.
pub fn kept(_code: Option<i32>, _output: &[u8], _pass: u64) -> Result<(), String> {
    Err(String::new())
}
