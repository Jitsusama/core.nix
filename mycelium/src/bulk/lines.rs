//! The lines of a bulk stream: each one line of JSON ended by a
//! newline, [`LINE_MOST`] bytes at the most. The sender says a part
//! and then its chunks, each chunk's bytes following its line raw;
//! the landing end answers each. The end that dialled sends
//! ([`Sent`]), unless its first line asks the end it reached to
//! ([`Fetch`]): that end then says the sender's lines ([`Served`])
//! and the end that dialled answers them.

use std::fmt::Write as _;
use std::io;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use sha2::Digest as _;
use tokio::io::{AsyncBufRead, AsyncBufReadExt as _, AsyncReadExt as _};
use tokio::io::{AsyncWrite, AsyncWriteExt as _};

use super::LINE_MOST;

/// The longest a quest's id or a session's id is on a bulk stream.
pub const NAME_MOST: usize = 64;

/// The most parts a session's scratch crosses in, which bounds the
/// number a part's file is named by.
pub const PARTS_MOST: u64 = 9999;

/// What follows its name in the file an act handed its asker
/// ([`Part::handed`]): `<name>.handed`, beside a session's
/// `<session>.scratch.<n>.tar`.
pub const HANDED: &str = ".handed";

/// What stands between its session's id and its pass in the file of
/// a part sent ahead of any carry ([`Part::ahead`]):
/// `<session>.ahead.<pass>.<n>.tar`.
pub const AHEAD: &str = ".ahead.";

/// One part of a session's scratch, as its sender names it: the first
/// line of a stream, and the first of each part after. It names no
/// path: where the part lies is the landing end's to choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// The quest the session works on, by its id.
    pub quest: String,
    /// The session, by its id; for a file an act handed its asker,
    /// which is no session's, the name it was handed by.
    pub session: String,
    /// The part's file, a bare name: `<session>.scratch.<n>.tar`, a
    /// pass ahead's `<session>.ahead.<pass>.<n>.tar`, or a handed
    /// file's `<name>.handed`.
    pub file: String,
    /// How many bytes the part holds.
    pub bytes: u64,
    /// The SHA-256 of those bytes, in lower-case hex.
    pub sha256: String,
    /// How many bytes all the session's parts hold together; of a
    /// pass ahead, all that pass's parts.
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

/// What the end that dialled asks the end it reached to send it: the
/// parts of one session's scratch, named as a send names them. It
/// names no machine: the machine fetched for is the one a key
/// proved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    /// The hypha the session works on, by its id.
    pub quest: String,
    /// The session, by its id.
    pub session: String,
}

impl Fetch {
    /// Whether each word of the fetch is a plain name no path can
    /// be made of.
    #[must_use]
    pub fn shaped(&self) -> bool {
        is_name(&self.quest) && is_name(&self.session)
    }
}

/// A line the end that dialled a stream says: all a pinned key may
/// say on one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sent {
    /// A part begins, or goes on from what is staged of it.
    Part(Part),
    /// A chunk of the part in hand follows.
    Chunk(Chunk),
    /// The end reached is asked to send, as a stream's first line
    /// and nowhere else.
    Fetch(Fetch),
}

/// A line the end a fetch reached says: the sender's own, or why it
/// sends no more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Served {
    /// A part begins, or goes on from what is staged of it.
    Part(Part),
    /// A chunk of the part in hand follows.
    Chunk(Chunk),
    /// Why it serves no fetch, or gave a part up, after which its
    /// stream ends.
    Refused(String),
}

/// A line of the end that sends, whichever end that is, as the end
/// that lands reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// A part begins, or goes on from what is staged of it.
    Part(Part),
    /// A chunk of the part in hand follows.
    Chunk(Chunk),
    /// A fetch is asked.
    Fetch(Fetch),
    /// The end a fetch reached sends no more, for these words.
    Refused(String),
}

impl From<Sent> for Said {
    fn from(sent: Sent) -> Self {
        match sent {
            Sent::Part(part) => Self::Part(part),
            Sent::Chunk(chunk) => Self::Chunk(chunk),
            Sent::Fetch(fetch) => Self::Fetch(fetch),
        }
    }
}

impl From<Served> for Said {
    fn from(served: Served) -> Self {
        match served {
            Served::Part(part) => Self::Part(part),
            Served::Chunk(chunk) => Self::Chunk(chunk),
            Served::Refused(why) => Self::Refused(why),
        }
    }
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
/// [`LINE_MOST`], ends without its newline or isn't the JSON asked
/// for; else as the read fails.
pub async fn read<T: DeserializeOwned>(
    from: &mut (impl AsyncBufRead + Unpin),
) -> io::Result<Option<T>> {
    let mut line = Vec::new();
    let most = u64::try_from(LINE_MOST).unwrap_or(u64::MAX);
    from.take(most).read_until(b'\n', &mut line).await?;
    if line.is_empty() {
        return Ok(None);
    }
    if line.last() != Some(&b'\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "a line with no end",
        ));
    }
    serde_json::from_slice(&line)
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Writes `line` to `to` as one line, sent at once.
///
/// # Errors
///
/// As the write fails.
pub async fn write<T: Serialize>(to: &mut (impl AsyncWrite + Unpin), line: &T) -> io::Result<()> {
    let mut said = serde_json::to_vec(line)?;
    said.push(b'\n');
    to.write_all(&said).await?;
    to.flush().await
}

/// The SHA-256 of `bytes`, in lower-case hex.
#[must_use]
pub fn sum_of(bytes: &[u8]) -> String {
    hex(&sha2::Sha256::digest(bytes))
}

/// `sum` in lower-case hex.
#[must_use]
pub fn hex(sum: &[u8]) -> String {
    let mut said = String::with_capacity(sum.len() * 2);
    for byte in sum {
        let _ = write!(said, "{byte:02x}");
    }
    said
}

/// Whether `sum` is shaped as a SHA-256 in lower-case hex.
#[must_use]
pub fn is_sum(sum: &str) -> bool {
    sum.len() == 64
        && sum
            .bytes()
            .all(|digit| matches!(digit, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `name` is one plain name a path can't be made of: letters,
/// digits, dashes, underscores and dots, beginning with a letter or a
/// digit, [`NAME_MOST`] bytes at the most.
#[must_use]
pub fn is_name(name: &str) -> bool {
    name.len() <= NAME_MOST
        && name.starts_with(|first: char| first.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

/// Whether `n` numbers a part: from 1 to [`PARTS_MOST`], written with
/// no leading zero.
fn numbers_a_part(n: &str) -> bool {
    !n.starts_with('0')
        && n.parse::<u64>()
            .is_ok_and(|n| (1..=PARTS_MOST).contains(&n))
}

/// The pass `numbers` says, where it is what follows [`AHEAD`] in
/// the file of a pass's part less its `.tar`: `<pass>.<n>`, each a
/// number as a part's is ([`numbers_a_part`]).
fn pass_of(numbers: &str) -> Option<u64> {
    let (pass, n) = numbers.split_once('.')?;
    (numbers_a_part(pass) && numbers_a_part(n))
        .then(|| pass.parse().ok())
        .flatten()
}

/// Whether `name` is a part's own, laid or staged: some session's
/// `<session>.scratch.<n>.tar`, a pass ahead's
/// `<session>.ahead.<pass>.<n>.tar` or a handed file's
/// `<name>.handed`, or any of them with `.partial` after it. A
/// folder of parts lies in a scratch its sessions write, so what the
/// landing end takes away there is a file so named and nothing else.
#[must_use]
pub fn names_a_part(name: &str) -> bool {
    let laid = name.strip_suffix(".partial").unwrap_or(name);
    let tar = laid.strip_suffix(".tar");
    let numbered = tar
        .and_then(|rest| rest.rsplit_once(".scratch."))
        .is_some_and(|(session, n)| is_name(session) && numbers_a_part(n));
    let ahead = tar
        .and_then(|rest| rest.rsplit_once(AHEAD))
        .is_some_and(|(session, numbers)| is_name(session) && pass_of(numbers).is_some());
    numbered || ahead || laid.strip_suffix(HANDED).is_some_and(is_name)
}

impl Part {
    /// Whether each word of the part is shaped as what it names: the
    /// quest and the session plain names, the file the session's
    /// `<session>.scratch.<n>.tar` with `n` from 1 to [`PARTS_MOST`]
    /// written with no leading zero, or a pass ahead's
    /// ([`Self::ahead`]), the sum a SHA-256, and no more bytes in
    /// the part than in all the parts; or the one file an act handed
    /// ([`Self::handed`]), which is all its parts.
    #[must_use]
    pub fn shaped(&self) -> bool {
        let numbered = self
            .file
            .strip_prefix(self.session.as_str())
            .and_then(|rest| rest.strip_prefix(".scratch."))
            .and_then(|rest| rest.strip_suffix(".tar"))
            .is_some_and(numbers_a_part);
        let counted = numbered || self.ahead().is_some();
        is_name(&self.quest)
            && is_name(&self.session)
            && is_sum(&self.sha256)
            && ((counted && self.bytes <= self.sum) || (self.handed() && self.bytes == self.sum))
    }

    /// The pass the part is of, where it is one sent ahead of any
    /// carry of its session: its file is the session's
    /// `<session>.ahead.<pass>.<n>.tar`, the pass and `n` each from
    /// 1 to [`PARTS_MOST`] written with no leading zero.
    #[must_use]
    pub fn ahead(&self) -> Option<u64> {
        self.file
            .strip_prefix(self.session.as_str())
            .and_then(|rest| rest.strip_prefix(AHEAD))
            .and_then(|rest| rest.strip_suffix(".tar"))
            .and_then(pass_of)
    }

    /// Whether the part is a file an act handed its asker and no
    /// session's: its file is the name it was handed by, which its
    /// `session` holds, with [`HANDED`] after it.
    #[must_use]
    pub fn handed(&self) -> bool {
        self.file.strip_suffix(HANDED) == Some(self.session.as_str())
    }
}
