//! A file read as a session may have laid it: by one open that
//! waits on no pipe, judged by the handle the open gave, and no
//! further than a bound; and through no link, but for a README a
//! look reads by its path.
//!
//! A session writes its quests' folders. A look at a name and then
//! a read of it are two acts a session can come between, the open
//! of a pipe waits for an other end it need never give, and a read
//! with no bound is as long as the session made the file. So what
//! is read here is opened once, asked what it is by its handle, and
//! read to a bound its caller names.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;

/// What a read here says of a name that is there and no plain file.
const NO_PLAIN: &str = "it is no plain file";

/// What a read here says of a file that is no text.
const NO_TEXT: &str = "stream did not contain valid UTF-8";

/// The folder at `path`, opened as itself and through no link at
/// its own name, to open what lies in it by ([`text_in`]). The open
/// waits on no pipe: one laid at the name is refused as no folder
/// by the flag, whichever a kernel judges first. No open here
/// takes a terminal it finds for the node's own.
///
/// # Errors
///
/// When it isn't there or can't be opened, and, in so many words,
/// when it is a link or anything else that is no folder.
pub(crate) fn folder(path: &Path) -> io::Result<File> {
    let flags = OFlags::RDONLY
        | OFlags::DIRECTORY
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::NOCTTY
        | OFlags::CLOEXEC;
    match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(folder) => Ok(File::from(folder)),
        // What a link answers an open that follows none.
        Err(Errno::NOTDIR | Errno::LOOP | Errno::MLINK) => Err(io::Error::other("it is no folder")),
        Err(error) => Err(error.into()),
    }
}

/// The text of the plain file `name` in the opened `folder`, or
/// none where no such name is there. The open follows no link and
/// waits on no pipe, and what it opened is asked what it is before
/// a byte of it is read.
///
/// # Errors
///
/// When what is there is no plain file, holds more than `most`
/// bytes, is no text or can't be read.
pub(crate) fn text_in(folder: &File, name: &str, most: u64) -> io::Result<Option<String>> {
    let flags =
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match rustix::fs::openat(folder, name, flags, Mode::empty()) {
        Ok(file) => File::from(file),
        Err(Errno::NOENT) => return Ok(None),
        Err(Errno::LOOP | Errno::MLINK) => return Err(io::Error::other(NO_PLAIN)),
        Err(error) => return Err(error.into()),
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::other(NO_PLAIN));
    }
    // Read as bytes and made text after: a read that stops past
    // the bound may stop inside a letter, which is no fault of the
    // text's.
    let mut bytes = Vec::new();
    file.take(most.saturating_add(1)).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).is_ok_and(|read| read > most) {
        return Err(io::Error::other(format!("it holds more than {most} bytes")));
    }
    // In the words a read of the whole file as text says, which
    // every other reader of a README gives.
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, NO_TEXT))
}

/// The plain file at `path` as text, no further than its first
/// `most` bytes, and whether it holds more; none where nothing is
/// there: a README as a look reads it, by one open that waits on
/// no pipe, asked what it is before a byte of it is read. A link
/// at the name is followed, as a look's read of a README follows
/// one: what a README that is a link then counts for is its
/// reader's to say. One that holds more is cut back to the last
/// whole line among those bytes, so a letter or a line the read
/// stopped inside is no part of what it says: to nothing, where
/// they hold no whole line.
///
/// # Errors
///
/// When what is there is no plain file, is no text as far as it
/// is read, or can't be read.
pub(crate) fn head_at(path: &Path, most: u64) -> io::Result<Option<(String, bool)>> {
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(file) => File::from(file),
        Err(Errno::NOENT) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::other(NO_PLAIN));
    }
    let mut bytes = Vec::new();
    file.take(most.saturating_add(1)).read_to_end(&mut bytes)?;
    let more = u64::try_from(bytes.len()).is_ok_and(|read| read > most);
    if more {
        bytes.pop();
        let whole = bytes.iter().rposition(|byte| *byte == b'\n');
        bytes.truncate(whole.map_or(0, |at| at + 1));
    }
    String::from_utf8(bytes)
        .map(|text| Some((text, more)))
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, NO_TEXT))
}
