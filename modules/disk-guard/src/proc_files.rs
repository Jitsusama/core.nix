//! What `/proc` tells of one process in a file of its own, read the one
//! way by everything that asks: as bytes, and telling a process gone
//! from a file that is there and won't read.

use std::fs;
use std::io;
use std::path::PathBuf;

/// `PF_KTHREAD` in a process's flags: a kernel thread, which holds no
/// files and writes nothing of its own to freeze.
pub const PF_KTHREAD: u64 = 0x0020_0000;

/// What `/proc` tells of a process in the file at `path`, or none when
/// its process is gone. A process's name is any bytes it chose, cut at
/// fifteen wherever that falls, so the file is read as bytes: held to
/// text, a process named outside it would read as gone, and hold
/// nothing and write nothing. Each character cut short and each byte
/// that begins none is said as one U+FFFD, so a name cut inside a
/// character ends in one mark, and two bytes of no text are two.
///
/// # Errors
///
/// Why the file wouldn't read, where its process isn't gone: descriptors
/// run out part way through a scan, or a `/proc` mounted to hide it.
pub fn told(path: PathBuf) -> io::Result<Option<String>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        // Gone since it was listed or asked of: its file isn't there, or
        // it ended as the file was read.
        Err(error)
            if error.kind() == io::ErrorKind::NotFound
                || error.raw_os_error() == Some(libc::ESRCH) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// A stat's name and its fields from the state (the third) on, so field n
/// is at n - 3. The name sits in parentheses and may hold any of them.
#[must_use]
pub fn stat_fields(stat: &str) -> Option<(&str, Vec<&str>)> {
    let (open, close) = (stat.find('(')?, stat.rfind(')')?);
    Some((
        stat.get(open + 1..close)?,
        stat.get(close + 1..)?.split_whitespace().collect(),
    ))
}
