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

/// Every line of the day files in `folder` from `since` on that reads as
/// a `T`, in day order; a folder not yet made holds none, and a line that
/// doesn't read is passed over, as one cut short by a crash would be.
///
/// # Errors
///
/// When the folder is there and can't be listed, or a day's file can't
/// be read.
pub fn lines<T: serde::de::DeserializeOwned>(
    folder: &Path,
    since: jiff::civil::Date,
) -> io::Result<Vec<T>> {
    let mut lines = Vec::new();
    for path in crate::placements::days_since(folder, since)? {
        let text = fs::read_to_string(path)?;
        lines.extend(
            text.lines()
                .filter_map(|line| serde_json::from_str(line).ok()),
        );
    }
    Ok(lines)
}

/// Takes away the days' files in `folder` older than the `days` that end
/// on `day`, answering how many went: asked with 14, `day` and the 13
/// before it stay. Only a file named as [`line`] names a day's is one,
/// so the latest and whatever else lies there stay.
///
/// # Errors
///
/// When the folder can't be read or a file can't be taken away; those
/// read before it are gone.
pub fn forget(folder: &Path, day: jiff::civil::Date, days: i32) -> io::Result<usize> {
    let oldest = day.saturating_sub(jiff::Span::new().days(days.saturating_sub(1)));
    let mut gone = 0;
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let of = name.strip_suffix(".jsonl").and_then(|day| day.parse().ok());
        // A name that reads as a day and isn't written as `line` writes
        // one is another's file.
        let Some(of) = of.filter(|of: &jiff::civil::Date| format!("{of}.jsonl") == name) else {
            continue;
        };
        if of < oldest {
            fs::remove_file(&path)?;
            gone += 1;
        }
    }
    Ok(gone)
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
