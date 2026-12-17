//! A folder of the harness's JSON files read whole or said short: a
//! guard out of open files lists a folder and opens none of its
//! files, and what a file unread holds nobody can say.

use serde::de::DeserializeOwned;
use std::fs;
use std::io;
use std::path::Path;

/// What the JSON file at `path` holds: none where it is torn or
/// can't be read; and the fault of the moment that kept it from
/// being read, as `parks::passing` tells one, where it says nothing.
pub(super) fn told_at<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    // One refused by a fault that stays holds nothing a later try
    // would read, as a folder left where a file goes: the harness
    // writes each file whole.
    match fs::read(path) {
        Ok(read) => Ok(serde_json::from_slice(&read).ok()),
        Err(error) if crate::parks::passing(&error) => Err(error),
        Err(_) => Ok(None),
    }
}

/// What `at` reads of each entry of `folder`, or why they don't read
/// whole: the folder is there and won't list, an entry of it won't,
/// or a fault of the moment keeps a file from being read. Why names
/// the folder, never the file, which is another at each try for a
/// guard out of open files. No folder holds nothing, as where no
/// host runs and no broker ever cut a tree; a folder that is a link
/// to one that is gone is there and won't list, as the account's
/// reader of the same folders takes it (`holds`).
pub(super) fn each_in<T>(
    folder: &Path,
    at: impl Fn(io::Result<fs::DirEntry>) -> io::Result<Option<T>>,
) -> Result<Vec<T>, String> {
    let why = |error: io::Error| format!("{}: {error}", crate::quoted(folder));
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error)
            if error.kind() == io::ErrorKind::NotFound && fs::symlink_metadata(folder).is_err() =>
        {
            return Ok(Vec::new());
        }
        Err(error) => return Err(why(error)),
    };
    let read: io::Result<Vec<T>> = entries.filter_map(|entry| at(entry).transpose()).collect();
    read.map_err(why)
}
