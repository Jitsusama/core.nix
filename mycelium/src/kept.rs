//! What a follower keeps of each reading it takes: a line of its day's
//! file, for whoever reads the day later, and the latest whole, for a
//! node to serve as a kind of its own. `mycelium balance --follow` and
//! `mycelium vita --follow` keep theirs the same way, so a reader of one
//! folder reads the other.

use std::fs;
use std::io::{self, Write as _};
use std::path::Path;

/// Keeps `reading` in `folder` as a line of the day's file, `<day>.jsonl`,
/// which hindsight reads.
///
/// # Errors
///
/// When the day's file can't be written.
pub fn line(
    folder: &Path,
    reading: &impl serde::Serialize,
    day: jiff::civil::Date,
) -> io::Result<()> {
    let mut line = serde_json::to_vec(reading).map_err(io::Error::other)?;
    line.push(b'\n');
    // Appended in one write, so two writers' lines can't interleave.
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join(format!("{day}.jsonl")))?
        .write_all(&line)
}

/// Keeps `reading` whole in `folder`'s file `name`, for a node to serve:
/// written to a file of this process's own, made new so no link there is
/// followed, synced, then renamed into place, so a reader never sees half
/// a reading, even with two followers on one folder or a crash between.
/// It stays once readings stop, so a reader judges how fresh it is by its
/// `at`.
///
/// # Errors
///
/// When it can't be written; nothing is left beside it then.
pub fn latest(folder: &Path, name: &str, reading: &impl serde::Serialize) -> io::Result<()> {
    let whole = serde_json::to_vec(reading).map_err(io::Error::other)?;
    let writing = folder.join(format!("{name}.{}.new", std::process::id()));
    let written = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&writing)
        .and_then(|mut file| {
            file.write_all(&whole)?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&writing, folder.join(name)));
    if written.is_err() {
        // Best effort: what is left is only a staging file, and the error
        // that made it is the one worth saying.
        let _ = fs::remove_file(&writing);
    }
    written
}
