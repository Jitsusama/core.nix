//! The lines of what moved in a machine's record of what was held
//! back, as the claims folder keeps them beside the record: read
//! with it, added to at a keep, and taken away as the record is
//! written whole.
//!
//! What a line says is [`crate::store::held_back::since`]'s to say.
//! Here is when a keep adds one and when it writes the whole: a line
//! where the disk holds what this store last found or wrote there,
//! whole and lines, each of those lines read, the record is kept
//! the same way as before, by what isn't held back or by what is,
//! and the lines stay within their bound ([`LINES_AT_LEAST`]); the
//! whole wherever one of those fails, so a write is whole where a
//! line is in doubt. Where nothing of the record moved, nothing is
//! written.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use super::super::{Folders, fails_for_the_file, read_plain, write_whole};
use crate::store::held_back::Hour;
use crate::store::held_back::since::{self, Stamp, Stood};

/// What ends the name of the file of lines beside a machine's
/// record. No listing of the claims takes a name so ended, and no
/// machine's name holds a dot.
const HELD_SINCE: &str = ".heldsince";

/// The bytes of lines a record keeps at the least before it is
/// written whole for their size, however small its whole: they may
/// run to the whole's own bytes where that is more, so a whole is
/// written at most once for as many bytes of lines.
const LINES_AT_LEAST: u64 = 16 * 1024;

/// What tells the file `found` is of from another without reading
/// it: its device, inode, length and change time. A whole is
/// written to a new file and renamed into place, which gives its
/// path an inode it didn't have just before.
pub(super) fn stamp(found: &fs::Metadata) -> Stamp {
    let changed = (found.ctime(), found.ctime_nsec());
    (found.dev(), found.ino(), found.len(), changed.0, changed.1)
}

/// The inode and length of the file at `path`, or nothing where
/// none is there.
fn lines_at(path: &Path) -> io::Result<Option<(u64, u64)>> {
    match fs::metadata(path) {
        Ok(found) => Ok(Some((found.ino(), found.len()))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The name a whole of the bytes `text` is followed under.
fn named(text: &[u8]) -> String {
    blake3::hash(text).to_hex().to_string()
}

impl Folders {
    /// The record `hour`, as `name`'s whole of the bytes `text`
    /// reads, with what each line kept beside it since says moved
    /// in it, and that noted as what the disk holds where the whole
    /// read is the one stamped `before` still. Lines that are no
    /// file a record is read from are said, and the whole is read
    /// without them.
    ///
    /// # Errors
    ///
    /// When the file of lines can't be opened, for a cause that may
    /// pass.
    pub(super) fn held_joined(
        &self,
        name: &str,
        text: &[u8],
        mut hour: Hour,
        before: Option<Stamp>,
    ) -> io::Result<Hour> {
        let lines = self.claims.join(format!("{name}{HELD_SINCE}"));
        let named = named(text);
        let mut len = 0;
        let read = match read_plain(&lines) {
            Ok(text) => {
                len = u64::try_from(text.len()).unwrap_or(u64::MAX);
                Some(since::joined(&mut hour, &named, &text))
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) if fails_for_the_file(&error) => {
                said!(
                    "what moved of what was held back from {name} since its record was \
                     written whole, kept in {name}{HELD_SINCE}, can't be read, so the record \
                     is read as it was written whole: {error}"
                );
                Some(since::Read {
                    sound: false,
                    passed: 0,
                })
            }
            Err(error) => {
                let why = format!("{name}{HELD_SINCE}: {error}");
                return Err(io::Error::new(error.kind(), why));
            }
        };
        if let Some(passed) = read.map(|read| read.passed).filter(|passed| *passed > 0) {
            said!(
                "a line of {name}{HELD_SINCE}, which keeps what moved of what was held back \
                 from {name} since its record was written whole, doesn't read, so it and \
                 each line after it, {passed} in all, are passed over, and the record is \
                 read as the lines before them leave it"
            );
        }
        let whole = self.claims.join(format!("{name}.held"));
        let after = fs::metadata(&whole).ok().map(|found| stamp(&found));
        // The length is as the read took it, so a line added since
        // shows at the next keep as a file it didn't find.
        let found = lines_at(&lines).ok().flatten();
        let found = found.map(|(inode, _)| (inode, len));
        let stood = (after.filter(|_| after == before)).map(|whole| Stood {
            whole,
            named,
            lines: found,
            sound: read.is_none_or(|read| read.sound),
            hour: hour.clone(),
        });
        self.held_keeps.stood(name, |known| *known = stood);
        Ok(hour)
    }

    /// Keeps `hour` as `name`'s record: as a line of what moved in
    /// it since the disk's, where a line holds that, and whole where
    /// none does (this file's own note says each such).
    pub(super) fn keep_hour(&self, name: &str, hour: Hour) -> io::Result<()> {
        self.held_keeps.stood(name, |known| {
            let hour = match known.as_mut() {
                Some(stood) => match self.kept_as_line(name, stood, hour) {
                    None => return Ok(()),
                    Some(hour) => hour,
                },
                None => hour,
            };
            *known = None;
            *known = self.kept_whole(name, hour)?;
            Ok(())
        })
    }

    /// Writes `hour` whole as `name`'s record, whatever stands
    /// there, and takes its lines away.
    pub(super) fn keep_hour_whole(&self, name: &str, hour: Hour) -> io::Result<()> {
        self.held_keeps.stood(name, |known| {
            *known = None;
            *known = self.kept_whole(name, hour)?;
            Ok(())
        })
    }

    /// Adds to `name`'s lines what moved from the record the disk
    /// holds, `stood`, to `hour`, and notes `hour` as what it holds
    /// then; or hands `hour` back where it is to be written whole.
    /// A line that can't be added leaves the whole to say why, if
    /// it can't be written either.
    fn kept_as_line(&self, name: &str, stood: &mut Stood, hour: Hour) -> Option<Hour> {
        let whole = self.claims.join(format!("{name}.held"));
        let lines = self.claims.join(format!("{name}{HELD_SINCE}"));
        let as_found = fs::metadata(&whole).is_ok_and(|found| stamp(&found) == stood.whole)
            && lines_at(&lines).is_ok_and(|found| found == stood.lines);
        let moved = (as_found && stood.sound)
            .then(|| stood.hour.moved_to(&hour))
            .flatten();
        let Some(moved) = moved else {
            return Some(hour);
        };
        if moved.is_nothing() {
            return None;
        }
        let opens = stood.lines.is_none().then_some(stood.named.as_str());
        let Ok(text) = moved.written(opens) else {
            return Some(hour);
        };
        let held = stood.lines.map_or(0, |(_, len)| len);
        let added = u64::try_from(text.len()).unwrap_or(u64::MAX);
        if held.saturating_add(added) > stood.whole.2.max(LINES_AT_LEAST) {
            return Some(hour);
        }
        let added = fs::OpenOptions::new()
            .append(true)
            .create_new(stood.lines.is_none())
            .open(&lines)
            .and_then(|mut file| {
                file.write_all(&text)?;
                file.metadata()
            });
        let Ok(after) = added else {
            return Some(hour);
        };
        stood.lines = Some((after.ino(), after.len()));
        stood.hour = hour;
        None
    }

    /// Writes `hour` whole as `name`'s record, by rename so no
    /// reader sees half of it, takes its lines away, since the whole
    /// holds what they held, and answers what the disk holds then.
    /// Lines that can't be taken away follow another whole from then
    /// on, and are passed over.
    fn kept_whole(&self, name: &str, hour: Hour) -> io::Result<Option<Stood>> {
        let file = format!("{name}.held");
        let body = serde_json::to_value(&hour).map_err(io::Error::other)?;
        let named = named(&serde_json::to_vec(&body).map_err(io::Error::other)?);
        write_whole(&self.claims, &file, &body)?;
        let lines = self.claims.join(format!("{name}{HELD_SINCE}"));
        // One that was never there is the usual case, and one that
        // can't be taken away names a whole that stands no more.
        let _ = fs::remove_file(&lines);
        let left = lines_at(&lines).ok().flatten();
        // The whole is written by then, so a stamp that can't be
        // read only has the next keep write it whole again.
        let found = fs::metadata(self.claims.join(&file)).ok();
        Ok(found.map(|found| Stood {
            whole: stamp(&found),
            named,
            lines: left,
            sound: left.is_none(),
            hour,
        }))
    }
}
