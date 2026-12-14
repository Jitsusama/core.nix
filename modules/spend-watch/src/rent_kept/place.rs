//! Where the reading of the samples file stopped, and what the file is
//! known by at the next pass: how the last line read that says
//! something opens, and the byte it begins at. A file not known is
//! begun again, and what keeps one begun again from counting twice is
//! not kept here: it is the last sample counted, which `take` passes
//! over every sample no later than.

use super::{LINE, LINE_AT, LINES_UNREAD, OPENING, READ};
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
/// taken for the one read; where `taken` is blank throughout, the last
/// line of it is kept as it is. `taken` holds a byte at least: `take`
/// goes on only past a line's end or with a pass filled by a byte or
/// more.
pub(super) fn stopped(history: &History, taken: &[u8], read: u64) -> Result<(), String> {
    let whole = taken.len();
    let says = match taken.trim_ascii_end().len() {
        0 => whole - 1,
        says => says,
    };
    let ended = taken[..says].iter().rposition(|byte| *byte == b'\n');
    let begins = ended.map_or(0, |end| end + 1);
    let bytes = |count: usize| read + u64::try_from(count).unwrap_or(0);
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

/// What the journal is told as a file read before is begun again,
/// where its reading had stopped `place` bytes in; nothing of a file
/// never read past its start, which every pass before a first line is.
/// `marked` is whether a last sample counted is kept that reads, stamp
/// and all: with one, no sample at or before it is counted again, and
/// with none the spans the file holds are, which only this says.
pub(super) fn begun_again(place: Option<u64>, marked: bool, samples: &Path) -> Option<String> {
    let place = place.filter(|place| *place > 0)?;
    let counted = if marked {
        "no sample at or before the last one counted is counted again"
    } else {
        "no last sample counted reads, so the spans it holds are counted again"
    };
    Some(format!(
        "{} is read again from its start, where its reading had stopped {place} bytes in: it \
         was cut short or written anew, or the history doesn't know it; {counted}",
        samples.display()
    ))
}

/// Where a pass goes on from in `file`, `length` bytes long
/// ([`read_to`]), and where that is its start, with the history made
/// to say so ([`anew`]), what the journal is to be told if the file
/// was read further before ([`begun_again`]): once, since the place it
/// names is then forgotten.
pub(super) fn resumed(
    history: &History,
    file: &mut std::fs::File,
    length: u64,
    marked: bool,
    samples: &Path,
) -> Result<(u64, Option<String>), String> {
    let before = history.meta(READ).and_then(|kept| kept.parse().ok());
    let read = read_to(history, file, length)
        .map_err(|error| format!("{}: {error}", samples.display()))?;
    if read > 0 {
        return Ok((read, None));
    }
    anew(history)?;
    Ok((0, begun_again(before, marked, samples)))
}
