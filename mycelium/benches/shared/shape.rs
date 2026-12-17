//! The shape of a home's shared hyphae: one row a ledger, each a
//! handful of counts, as recorded ([`crate::home`]) or as a file of
//! another home's says them.

use std::fs;
use std::io;
use std::path::Path;

use crate::home::RECORDED;

/// How many counts a row holds, in this order: the ledger's bytes as
/// written whole; its files; then the machines named and the keys
/// under them in all for what the person's other machine holds, what
/// each worker read, the copies each worker's writes build on, the
/// copies each was sent and what each wrote; the bytes of the lines
/// beside it; the bytes of its journey; and its keys forgotten, away
/// and weighed.
const COUNTS: usize = 17;

/// How many machines one of a ledger's maps by machine names, and
/// how many keys they hold under it between them.
#[derive(Clone, Copy)]
pub struct Named {
    /// The machines named.
    pub machines: usize,
    /// The keys under them in all.
    pub keys: usize,
}

/// One ledger as counts.
#[derive(Clone, Copy)]
pub struct Row {
    /// Its bytes as written whole.
    pub bytes: u64,
    /// Its files.
    pub files: usize,
    /// What the person's other machine holds of them.
    pub theirs: Named,
    /// What each worker read.
    pub read: Named,
    /// The copies each worker's writes build on.
    pub held_by: Named,
    /// The copies each worker was sent.
    pub sent: Named,
    /// What each worker wrote.
    pub written: Named,
    /// The bytes of the lines kept beside it: how much of it moved
    /// since it was last written whole.
    pub lines: u64,
    /// The bytes of its journey.
    pub journey: usize,
    /// Its deletions forgotten.
    pub forgotten: usize,
    /// Its files away with a scratch folder taken whole.
    pub away: usize,
    /// Its files weighed.
    pub weighed: usize,
}

impl Row {
    /// The row `counts` says, in the order [`COUNTS`] names.
    fn of(counts: [usize; COUNTS]) -> Self {
        let [bytes, files, counts @ ..] = counts;
        let [theirs, theirs_keys, read, read_keys, counts @ ..] = counts;
        let [held_by, held_by_keys, sent, sent_keys, counts @ ..] = counts;
        let [written, written_keys, lines, counts @ ..] = counts;
        let [journey, forgotten, away, weighed] = counts;
        let named = |machines, keys| Named { machines, keys };
        Self {
            bytes: u64::try_from(bytes).unwrap_or(u64::MAX),
            files,
            theirs: named(theirs, theirs_keys),
            read: named(read, read_keys),
            held_by: named(held_by, held_by_keys),
            sent: named(sent, sent_keys),
            written: named(written, written_keys),
            lines: u64::try_from(lines).unwrap_or(u64::MAX),
            journey,
            forgotten,
            away,
            weighed,
        }
    }
}

/// The recorded home's rows.
///
/// # Errors
///
/// As [`said`], were a recorded line miswritten.
pub fn recorded() -> io::Result<Vec<Row>> {
    said(RECORDED)
}

/// The rows the file at `path` says.
///
/// # Errors
///
/// When the file can't be read, or as [`said`].
pub fn read(path: &Path) -> io::Result<Vec<Row>> {
    said(&fs::read_to_string(path)?)
}

/// The rows `text` says: each line how many ledgers are alike and
/// then the counts of each, in the order [`COUNTS`] names, with
/// spaces or tabs between; a line that opens with no digit is passed
/// over as a heading.
///
/// # Errors
///
/// When a line holds other than a number of ledgers and [`COUNTS`]
/// whole numbers.
fn said(text: &str) -> io::Result<Vec<Row>> {
    let counted = |line: &&str| line.starts_with(|first: char| first.is_ascii_digit());
    let mut rows = Vec::new();
    for line in text.lines().filter(counted) {
        let counts: Result<Vec<usize>, _> = line.split_whitespace().map(str::parse).collect();
        let counts = counts.ok().and_then(|counts| {
            let (alike, counts) = counts.split_first()?;
            let counts: [usize; COUNTS] = counts.try_into().ok()?;
            Some((*alike, counts))
        });
        let Some((alike, counts)) = counts else {
            let why = format!("{line:?} is not a number of ledgers and {COUNTS} counts");
            return Err(io::Error::new(io::ErrorKind::InvalidData, why));
        };
        rows.extend(std::iter::repeat_n(Row::of(counts), alike));
    }
    Ok(rows)
}
