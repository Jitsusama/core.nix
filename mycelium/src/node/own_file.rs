//! A list the node keeps whole in one file of its own, across its
//! restarts: read as the node starts, moved aside where it is no list,
//! copied aside before a write that drops entries of it, and written
//! whole at each change, beside itself first.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// How the log's lines of one such file name what it holds.
pub(super) struct Words {
    /// What one entry of it is, as `bidding`.
    pub one: &'static str,
    /// What an asker has kept in it, as `bid`.
    pub ask: &'static str,
}

/// The entries `file` lists, none where it doesn't exist yet, and
/// whether `file` may be written. One that is no list is moved aside
/// first, so what it held can still be seen once it is written anew;
/// one that can't be opened, or moved aside, is left where it is and
/// may not be written.
pub(super) fn read<Entry: DeserializeOwned>(file: &Path, words: &Words) -> (Vec<Entry>, bool) {
    let bytes = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return (Vec::new(), true),
        Err(error) => {
            said!(
                "{} can't be read ({error}); no {} is held from it, and it is left \
                 as it is, so no {} is kept until it is put right and the node starts again",
                file.display(),
                words.one,
                words.ask
            );
            return (Vec::new(), false);
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(listed) => (listed, true),
        Err(error) => (Vec::new(), set_aside(file, &error.to_string(), words)),
    }
}

/// Moves `file`, which is no list for `why`, aside beside it as
/// `<file>.bad.<millis>`, saying so, since the next write would go
/// over it. Says whether it moved, and so whether `file` may be written.
fn set_aside(file: &Path, why: &str, words: &Words) -> bool {
    let mut aside = file.as_os_str().to_owned();
    aside.push(format!(".bad.{}", Timestamp::now().as_millisecond()));
    let aside = PathBuf::from(aside);
    let moved = if aside.exists() {
        Err(io::Error::other(
            "a file set aside this millisecond holds its name",
        ))
    } else {
        fs::rename(file, &aside)
    };
    match moved {
        Ok(()) => {
            said!(
                "{} can't be read ({why}); no {} is held from it, and it is kept as {}",
                file.display(),
                words.one,
                aside.display()
            );
        }
        Err(error) => {
            said!(
                "{} can't be read ({why}); no {} is held from it, and it can't be \
                 kept aside ({error}), so it is left as it is and no {} is kept until it \
                 is put right and the node starts again",
                file.display(),
                words.one,
                words.ask
            );
        }
    }
    !file.exists()
}

/// Copies `file` as it stands beside it as `<file>.left-out.<millis>`,
/// flushed to the disk, and says where: what a write is about to drop
/// of it can still be seen there. None where `file` is gone, and
/// nothing is left beside it where the copy fails.
pub(super) fn copied_aside(file: &Path) -> io::Result<Option<PathBuf>> {
    let mut from = match fs::File::open(file) {
        Ok(from) => from,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut aside = file.as_os_str().to_owned();
    aside.push(format!(".left-out.{}", Timestamp::now().as_millisecond()));
    let aside = PathBuf::from(aside);
    let mut to = fs::File::options()
        .write(true)
        .create_new(true)
        .open(&aside)?;
    let copied = io::copy(&mut from, &mut to).and_then(|_| to.sync_all());
    if let Err(error) = copied {
        let _ = fs::remove_file(&aside);
        return Err(error);
    }
    Ok(Some(aside))
}

/// Writes `list` to `file` whole, beside it first, flushed to the disk
/// and renamed into place, so a reader never finds it half written,
/// then flushes the folder, so the rename outlasts a power loss. A
/// write that fails leaves nothing beside the file.
///
/// A folder that can't be flushed refuses nothing: the file already
/// holds what was asked, so refusing it would leave the node holding
/// other than its next start reads.
pub(super) fn written<Entry: Serialize>(
    file: &Path,
    list: &[&Entry],
    words: &Words,
) -> io::Result<()> {
    let beside = file.with_extension("json.new");
    let placed = laid(&beside, list).and_then(|()| fs::rename(&beside, file));
    if placed.is_err() {
        let _ = fs::remove_file(&beside);
        return placed;
    }
    let folder = match file.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    if let Err(error) = fs::File::open(folder).and_then(|folder| folder.sync_all()) {
        said!(
            "{}'s folder can't be flushed to the disk ({error}); the {} is kept, and a \
             power loss before the disk settles may bring back what stood there",
            file.display(),
            words.ask
        );
    }
    Ok(())
}

/// Writes `list` to `beside` whole and flushes it to the disk.
fn laid<Entry: Serialize>(beside: &Path, list: &[&Entry]) -> io::Result<()> {
    let mut new = fs::File::create(beside)?;
    io::Write::write_all(&mut new, &serde_json::to_vec(list)?)?;
    new.sync_all()
}
