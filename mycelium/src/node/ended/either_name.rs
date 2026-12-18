//! The file a node keeps each hold's session in ([`super::seats`]), by
//! either of its names.
//!
//! The file is `seats-<realm>.jsonl` and is to be
//! `hold-sessions-<realm>.jsonl`. It keeps which holds are marked as
//! having named their own command, and a node that knows of no mark
//! takes a marked hold's command as its starter's word: it would give
//! that hold the session its program named, and the hold's end is then
//! that session's end in a record that trees are purged by. So no
//! build may run that misses what the build before it kept, whichever
//! of the two is the older build: a machine is stepped back to an
//! older build as well as on to a newer.
//!
//! So the name moves in steps, readers first. Every build from this
//! one reads the file by both names wherever both stand, and writes
//! one: this build the earlier, as each before it, and a later build
//! the later, only once no build runs anywhere that reads the earlier
//! alone. Neither file is taken away or written for the other, so the
//! one a node doesn't write stands as the last build to write it left
//! it, and no build ever looks for the later name alone.
//!
//! Nothing tells which of the two was written last: the times a
//! machine gives its files are its clock's, and a clock set back would
//! flip two written seconds apart. Both are read whole instead, and
//! what reads them takes a mark in either, which is the safe side: a
//! mark that is stale costs a hold's command its word and no session
//! its place. A session both keep is in the hold it was taken as later, by
//! the time each line keeps of that, and where those are one time, as the
//! file the node writes says. That time is a clock's too: flipped, the
//! session is seen out of its place while the hold it runs in lives, and no
//! end is taken of it meanwhile.

use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::forage;

/// What the file's name begins with, before its realm: the later, and
/// the earlier.
const NAMES: [&str; 2] = ["hold-sessions-", "seats-"];

/// The file beside `file` by the other of its names, or none where
/// `file` has neither.
fn other(file: &Path) -> Option<PathBuf> {
    let name = file.file_name()?.to_str()?;
    let [later, earlier] = NAMES;
    let (begins, rest) = match (name.strip_prefix(later), name.strip_prefix(earlier)) {
        (Some(rest), _) => (earlier, rest),
        (None, Some(rest)) => (later, rest),
        (None, None) => return None,
    };
    Some(file.with_file_name(format!("{begins}{rest}")))
}

/// What `file` keeps and what the file by its other name does, that
/// one's lines first, or none where nothing stands at either. Each is
/// read where it is a plain file of `most` bytes at most, never
/// through a link.
///
/// # Errors
///
/// The first of the two at which something stands that can't be read
/// so, that one's own first: a node that can't read either may be
/// missing a mark, so it reads neither.
pub(super) fn read(file: &Path, most: u64) -> Result<Option<Vec<u8>>, PathBuf> {
    let mut kept = None::<Vec<u8>>;
    let both = [Some(file.to_path_buf()), other(file)];
    for one in both.into_iter().flatten() {
        let absent = |error: io::Error| error.kind() == io::ErrorKind::NotFound;
        match forage::read_at_most(&one, most) {
            Some(mut bytes) => {
                // The other's lines go first: of two lines that keep
                // one thing alike, what reads them takes the later,
                // which is then the line of the file the node writes.
                bytes.push(b'\n');
                bytes.extend(kept.take().unwrap_or_default());
                kept = Some(bytes);
            }
            None if fs::symlink_metadata(&one).is_err_and(absent) => {}
            None => return Err(one),
        }
    }
    Ok(kept)
}
