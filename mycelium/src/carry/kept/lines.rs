//! The lines of a machine's record of carries as they are read: each
//! that is whole text, each of those that reads, and whether the
//! record ends part way into one.

use std::fs::{self, File};
use std::io;
use std::path::Path;

use serde_json::Value;

/// The lines of `bytes` that are whole text, in order: one torn part way
/// into a letter, or holding a byte no letter has, is passed over, so it
/// is never read as some other line.
pub fn lines_of(bytes: &[u8]) -> impl Iterator<Item = &str> {
    bytes
        .split(|byte| *byte == b'\n')
        .filter_map(|line| std::str::from_utf8(line).ok())
}

/// Whether `file`, open to read, ends part way into a line, as a write
/// cut short leaves it; the next line kept then starts a line of its own.
///
/// # Errors
///
/// When the file can't be read.
pub fn cut_short(file: &mut File) -> io::Result<bool> {
    use std::io::{Read, Seek, SeekFrom};
    if file.metadata()?.len() == 0 {
        return Ok(false);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0];
    file.read_exact(&mut last)?;
    Ok(last != *b"\n")
}

/// Each whole line `file` keeps that reads, in order; none where the
/// file isn't there.
pub(super) fn lines_kept(file: &Path) -> io::Result<Vec<Value>> {
    Ok(that_read(&held(file)?))
}

/// What `file` holds, byte for byte; nothing where the file isn't
/// there.
pub(super) fn held(file: &Path) -> io::Result<Vec<u8>> {
    match fs::read(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        held => held,
    }
}

/// Each whole line of `bytes` that reads, in order.
pub(super) fn that_read(bytes: &[u8]) -> Vec<Value> {
    // A line torn by a write cut short is passed over, though it end part
    // way into a letter.
    lines_of(bytes)
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// Each line of `bytes` as it was written, in order, whether or not
/// it reads: a last one no newline ends is a line, and nothing after
/// the last newline is none.
pub(super) fn written(bytes: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = bytes.split(|byte| *byte == b'\n').collect();
    lines.pop_if(|last| last.is_empty());
    lines
}
