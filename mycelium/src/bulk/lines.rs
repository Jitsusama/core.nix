//! The lines of a bulk stream: each one line of JSON ended by a
//! newline. The sender says a part and then its chunks, each chunk's
//! bytes following its line raw; the landing end answers each.

use std::io;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufRead, AsyncWrite};

/// One part of a session's scratch, as its sender names it: the first
/// line of a stream, and the first of each part after. It names no
/// path: where the part lies is the landing end's to choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// The quest the session works on, by its id.
    pub quest: String,
    /// The session, by its id.
    pub session: String,
    /// The part's file, a bare name: `<session>.scratch.<n>.tar`.
    pub file: String,
    /// How many bytes the part holds.
    pub bytes: u64,
    /// The SHA-256 of those bytes, in lower-case hex.
    pub sha256: String,
    /// How many bytes all the session's parts hold together.
    pub sum: u64,
}

/// One chunk of the part in hand, whose bytes follow its line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chunk {
    /// Where in the part it starts: the bytes the landing end holds
    /// staged.
    pub at: u64,
    /// How many bytes it holds, [`super::CHUNK`] at the most.
    pub bytes: u64,
    /// The SHA-256 of those bytes, in lower-case hex.
    pub sha256: String,
}

/// A line the sender says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sent {
    /// A part begins, or goes on from what is staged of it.
    Part(Part),
    /// A chunk of the part in hand follows.
    Chunk(Chunk),
}

/// A part that landed, as the landing end says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landed {
    /// The part's file.
    pub file: String,
    /// How many bytes lie there.
    pub bytes: u64,
    /// Their SHA-256 as the landing end hashed them from its disk.
    pub sha256: String,
}

/// A line the landing end answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Answered {
    /// How many bytes of the part in hand it holds staged: the next
    /// chunk starts there.
    Staged(u64),
    /// The part lies whole where it belongs, its sum held.
    Landed(Landed),
    /// Why it takes no more, after which its stream ends.
    Refused(String),
}

/// The next line of `from`, or none where it ended before one began.
///
/// # Errors
///
/// [`io::ErrorKind::InvalidData`] where the line is longer than
/// [`super::LINE_MOST`], ends without its newline or isn't the JSON
/// asked for; else as the read fails.
pub async fn read<T: DeserializeOwned>(
    from: &mut (impl AsyncBufRead + Unpin),
) -> io::Result<Option<T>> {
    let _ = from;
    todo!("a line is read")
}

/// Writes `line` to `to` as one line, sent at once.
///
/// # Errors
///
/// As the write fails.
pub async fn write<T: Serialize>(to: &mut (impl AsyncWrite + Unpin), line: &T) -> io::Result<()> {
    let _ = (to, line);
    todo!("a line is written")
}

/// The SHA-256 of `bytes`, in lower-case hex.
#[must_use]
pub fn sum_of(bytes: &[u8]) -> String {
    todo!("{} bytes are summed", bytes.len())
}
