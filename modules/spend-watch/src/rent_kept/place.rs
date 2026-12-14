//! Where the reading of the samples file stopped, and what the file is
//! known by at the next pass: how the last line read that says
//! something opens, and the byte it begins at. A file not known is
//! begun again, and what keeps one begun again from counting twice is
//! not kept here: it is the last sample counted, which `take` passes
//! over every sample no later than. So the pass that forgets where a
//! reading stopped says so, and what of the last sample stands, before
//! it forgets: stopped between the two, a watch says it again at its
//! next pass, where forgetting first would have said it never.

use super::{LAST, LINE, LINE_AT, LINES_UNREAD, OPENING, READ, Sample, parse};
use crate::history::History;
use std::fmt::Write as _;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// `bytes` as hex, so the opening of a line that's no text is kept too.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut said, byte| {
        let _ = write!(said, "{byte:02x}");
        said
    })
}

/// Keeps where the reading stopped, past `taken` read from `read` on,
/// and how the last line of it that says something opens and where, to
/// know the file by at the next pass. A blank line opens as every
/// blank line does, and kept as the opening it knew a file by a
/// newline, so a file written anew with a line ending at that byte was
/// taken for the one read. So where `taken` is blank throughout, what
/// the file is known by stays as the pass found it, which it had just
/// held the file to ([`read_to`]), and only the place moves. A file
/// blank from its start has nothing else to be known by, and the last
/// line of it is kept as it is. `taken` holds a byte at least: `take`
/// goes on only past a line's end or with a pass filled by a byte or
/// more.
pub(super) fn stopped(history: &History, taken: &[u8], read: u64) -> Result<(), String> {
    let whole = taken.len();
    let bytes = |count: usize| read + u64::try_from(count).unwrap_or(0);
    let says = match taken.trim_ascii_end().len() {
        0 if read > 0 => return history.set_meta(READ, &bytes(whole).to_string()),
        0 => whole - 1,
        says => says,
    };
    let ended = taken[..says].iter().rposition(|byte| *byte == b'\n');
    let begins = ended.map_or(0, |end| end + 1);
    let opening = hex(&taken[begins..whole.min(begins + OPENING)]);
    history.set_meta(LINE, &opening)?;
    history.set_meta(LINE_AT, &bytes(begins).to_string())?;
    history.set_meta(READ, &bytes(whole).to_string())
}

/// Forgets how far the file was read and how many of its lines didn't
/// read, as for one gone, emptied or written anew: the count is of the
/// file as it stands, and one written again as it was is read again,
/// the last sample counted passing over what it counted before. It
/// writes only what isn't so yet, since a file that stays away is met
/// every pass.
pub(super) fn anew(history: &History) -> Result<(), String> {
    for key in [LINES_UNREAD, READ] {
        if history.meta(key).as_deref() != Some("0") {
            history.set_meta(key, "0")?;
        }
    }
    Ok(())
}

/// How far into `file`, `length` bytes long, was read before: nothing
/// where the last line read no longer opens, where it began, as it did
/// then, as in a file cut short or written anew; where how it opened
/// isn't kept, which is all a file is known by; or where either place
/// is kept past the file's end. No place past the end is sought: most
/// read nothing there and began the file again all the same, but one
/// past what a seek takes failed the pass, and every pass after.
pub(super) fn read_to(
    history: &History,
    file: &mut std::fs::File,
    length: u64,
) -> std::io::Result<u64> {
    let kept = |key: &str| {
        history
            .meta(key)
            .and_then(|value| value.parse::<u64>().ok())
    };
    let within = |place: &u64| *place <= length;
    let places = (kept(READ).filter(within), kept(LINE_AT).filter(within));
    let opening = history.meta(LINE).filter(|kept| !kept.is_empty());
    let ((Some(read), Some(at)), Some(opening)) = (places, opening) else {
        return Ok(0);
    };
    let mut there = vec![0; opening.len() / 2];
    file.seek(SeekFrom::Start(at))?;
    let same = file.read_exact(&mut there).is_ok() && hex(&there) == opening;
    Ok(if same && at < read { read } else { 0 })
}

/// How a file read before came to have its place forgotten.
#[derive(Clone, Copy)]
pub(super) enum Left {
    /// It is there and the history doesn't know it: cut short, written
    /// anew, or what it is known by not kept.
    Unknown,
    /// It is there and holds nothing.
    Empty,
    /// It isn't there.
    Gone,
}

/// What of the last sample counted stands in the history, which is all
/// that keeps a file read again from counting twice.
#[derive(Clone, Copy)]
pub(super) enum Mark {
    /// One is kept that reads, stamp and all: no sample at or before
    /// it is counted again.
    Stands,
    /// One is kept that doesn't read, so what was counted before is
    /// counted again from a file that still holds it. `take` makes
    /// none such; it comes of a history written by other hands.
    Unread,
    /// None is kept, so no span was counted and none can be again: a
    /// pass keeps one with the first sample it takes.
    Never,
}

impl Mark {
    /// The mark as `history` keeps it.
    fn of(history: &History) -> Self {
        let Some(line) = history.meta(LAST) else {
            return Self::Never;
        };
        let last = serde_json::from_str::<Sample>(&line).ok();
        if last.is_some_and(|last| parse(&last.at).is_some()) {
            Self::Stands
        } else {
            Self::Unread
        }
    }
}

/// What the journal is told of `samples` as the place its reading had
/// stopped at, `place` bytes in, is forgotten.
pub(super) fn said(place: u64, how: Left, mark: Mark, samples: &Path) -> String {
    let (what, next) = match how {
        Left::Unknown => (
            "is read again from its start",
            "it was cut short or written anew, or the history doesn't know it",
        ),
        Left::Empty => ("is empty", "what it gains is read from its start"),
        Left::Gone => ("is gone", "if it comes back it is read from its start"),
    };
    let counted = match mark {
        Mark::Stands => "no sample at or before the last one counted is counted again",
        Mark::Unread => "no last sample counted reads, so any span counted before is counted again",
        Mark::Never => "no sample was counted before, so none is counted again",
    };
    format!(
        "{} {what}, where its reading had stopped {place} bytes in: {next}; {counted}",
        samples.display()
    )
}

/// Forgets where the reading of `samples` stopped ([`anew`]), having
/// told `say` so first where it had stopped past the file's start
/// ([`said`]): once, since the place it names is then forgotten.
/// Nothing is said of a file never read past its start, which every
/// pass before a first line is, nor of a place kept as no number.
pub(super) fn forget(
    history: &History,
    how: Left,
    samples: &Path,
    say: &mut dyn FnMut(String),
) -> Result<(), String> {
    let place = history.meta(READ).and_then(|kept| kept.parse::<u64>().ok());
    if let Some(place) = place.filter(|place| *place > 0) {
        say(said(place, how, Mark::of(history), samples));
    }
    anew(history)
}

/// Where a pass goes on from in `file`, `length` bytes long
/// ([`read_to`]); where that is its start the history is made to say
/// so, and `say` told if the file was read further before
/// ([`forget`]).
pub(super) fn resumed(
    history: &History,
    file: &mut std::fs::File,
    length: u64,
    samples: &Path,
    say: &mut dyn FnMut(String),
) -> Result<u64, String> {
    let read = read_to(history, file, length)
        .map_err(|error| format!("{}: {error}", samples.display()))?;
    if read == 0 {
        let how = if length == 0 {
            Left::Empty
        } else {
            Left::Unknown
        };
        forget(history, how, samples, say)?;
    }
    Ok(read)
}
