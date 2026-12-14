//! A pipe filled and read without waiting, by a description of the
//! case's own, so nothing changes for whoever else holds the pipe:
//! for the cases of a standard error that takes no more, the
//! engine's alone (aside/mod.rs) and a daemon's (daemon.rs).

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::fs::OpenOptionsExt;

/// What `of` is of, opened again by its name under /proc as a
/// description that doesn't wait, for writing or for reading.
fn unwaiting(of: &impl AsFd, writes: bool) -> File {
    std::fs::OpenOptions::new()
        .read(!writes)
        .write(writes)
        .custom_flags(libc::O_NONBLOCK)
        .open(format!("/proc/self/fd/{}", of.as_fd().as_raw_fd()))
        .expect("a pipe is opened again by its name under /proc")
}

/// Fills the pipe `to` writes to until it takes no more, and answers
/// how many bytes that took.
pub fn fill(to: &impl AsFd) -> usize {
    let mut own = unwaiting(to, true);
    let some = [b'.'; 4096];
    let mut filled = 0;
    while let Ok(taken) = own.write(&some) {
        filled += taken;
    }
    filled
}

/// All the pipe `from` reads holds now.
pub fn drained(from: &impl AsFd) -> String {
    let mut own = unwaiting(from, false);
    let mut heard = Vec::new();
    let mut some = [0; 4096];
    while let Ok(length) = own.read(&mut some) {
        if length == 0 {
            break;
        }
        heard.extend_from_slice(&some[..length]);
    }
    String::from_utf8_lossy(&heard).into_owned()
}
