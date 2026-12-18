//! A folder of the harness's JSON files read whole or said short: a
//! guard out of open files lists a folder and opens none of its
//! files, and what a file unread holds nobody can say.

use serde::de::DeserializeOwned;
use std::fs;
use std::io::{self, Read};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// The most of a record or a roster that is read, in bytes: a host's
/// roster names each session it holds in a line or two, so one this
/// long is no roster.
pub(super) const READ: u64 = 4 << 20;

/// The file at `path` and what kind it is: opened once, never
/// through a link and never waited on, as a marker is
/// (`parks::small`), since whoever may write the folder may leave
/// there a pipe that never answers or a link to what never ends, and
/// a guard or an account that waited on one would answer nobody.
pub(super) fn opened(path: &Path) -> io::Result<(fs::File, fs::FileType)> {
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let kind = file.metadata()?.file_type();
    Ok((file, kind))
}

/// What `file` holds, read no further than `READ`: none where it
/// holds more.
pub(super) fn within(file: fs::File) -> io::Result<Option<Vec<u8>>> {
    let mut text = Vec::new();
    file.take(READ + 1).read_to_end(&mut text)?;
    let long = u64::try_from(text.len()).is_ok_and(|read| read > READ);
    Ok((!long).then_some(text))
}

/// What the JSON file at `path` holds: none where it is torn, gone
/// or a folder; and why it says nothing where nobody can say what it
/// holds: the fault that kept it from being read, one of the moment
/// bare (`parks::passing`) and one that stays by the entry's name,
/// or what it is in a file's place, a link, a pipe or more than a
/// roster. Read through or waited on (`opened`), a pipe left there
/// stopped the guard at that step with nothing in its log.
pub(super) fn told_at<T: DeserializeOwned>(path: &Path) -> io::Result<Option<T>> {
    let refused = |what: &str| {
        let name = Path::new(path.file_name().unwrap_or(path.as_os_str()));
        io::Error::other(format!("its {} is {what}", crate::quoted(name)))
    };
    let read = match opened(path) {
        // A folder left where a file goes holds nothing, as it did
        // read as a file.
        Ok((_, kind)) if kind.is_dir() => return Ok(None),
        Ok((_, kind)) if !kind.is_file() => return Err(refused("no file")),
        Ok((file, _)) => within(file),
        // A link may lead to a roster or a record, which nobody
        // reads through it: the harness left none there.
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
            return Err(refused("a link, which nobody reads through"));
        }
        // One gone since it was listed holds nothing.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => Err(error),
    };
    match read {
        Ok(Some(read)) => Ok(serde_json::from_slice(&read).ok()),
        Ok(None) => Err(refused(&format!("more than {READ} bytes"))),
        Err(error) if crate::parks::passing(&error) => Err(error),
        // What one a fault that stays keeps unread holds nobody can
        // say either, and it is the same file at each try.
        Err(error) => Err(refused(&format!("unread: {error}"))),
    }
}

/// What `at` reads of each entry of `folder`, or why they don't read
/// whole: the folder is there and won't list, an entry of it won't,
/// or a fault of the moment keeps a file from being read. Why names
/// the folder, never the file, which is another at each try for a
/// guard out of open files, or the file where it is no file to
/// read, which stays. No folder holds nothing, as where no host runs
/// and no broker ever cut a tree; a folder that is a link to one
/// that is gone, or that lies past such a link, is there and won't
/// list (`parks::there`), as the account's reader of the same
/// folders takes it (`holds`).
pub(super) fn each_in<T>(
    folder: &Path,
    at: impl Fn(io::Result<fs::DirEntry>) -> io::Result<Option<T>>,
) -> Result<Vec<T>, String> {
    let why = |error: io::Error| format!("{}: {error}", crate::quoted(folder));
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound && !crate::parks::there(folder) => {
            return Ok(Vec::new());
        }
        Err(error) => return Err(why(error)),
    };
    let read: io::Result<Vec<T>> = entries.filter_map(|entry| at(entry).transpose()).collect();
    read.map_err(why)
}
