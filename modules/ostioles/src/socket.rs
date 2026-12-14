//! A window's own socket, as the daemon reaches it: which process is at
//! its other end, by the kernel's word, and one line of what it says, no
//! longer than a window says.
//!
//! A socket in the windows' folder is named for a process, and any
//! program of the account can lay one there under any number. The kernel
//! says which process listens on a socket to whoever connects to it, so
//! the daemon asks, and takes a socket as a window's only where that
//! process is the one its name says: an ostiole makes its socket and
//! listens on it itself, and makes it again in the same process where it
//! starts itself anew.
//!
//! A window's record is a few hundred bytes on a line. A line past the
//! longest taken here is no window's, and is read no further, so nothing
//! a socket says can grow the daemon without end.

use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;

/// The longest line taken from a window, in bytes: a record with every
/// field it has is a few hundred.
pub const LONGEST: u64 = 64 * 1024;

/// The process at the other end of `stream`, as the kernel took it when
/// the connection was made, or none where it names none this daemon can
/// see. For a connection the daemon made, that is the process that
/// listened on the socket.
#[must_use]
pub fn other_end(stream: &UnixStream) -> Option<u32> {
    let mut said = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = libc::socklen_t::try_from(size_of::<libc::ucred>()).ok()?;
    // SAFETY: SO_PEERCRED writes one ucred, of the size `length` gives,
    // into `said`, and the socket is open for the call.
    let read = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut said).cast(),
            &raw mut length,
        )
    };
    if read != 0 {
        return None;
    }
    // A process this daemon can't see, as one outside its own namespace
    // of processes, is given as none.
    u32::try_from(said.pid).ok().filter(|&process| process != 0)
}

/// What came of reading one line.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    /// The line, its end with it.
    Said(String),
    /// The other end hung up, or what it said can't be read as words.
    Ended,
    /// What it said ran past [`LONGEST`] with no end.
    TooLong,
    /// The wait its stream is set to passed first.
    Silent,
}

/// Reads the next line of `lines`, waiting no longer than its stream is
/// set to, and taking no more than [`LONGEST`] of it.
pub fn line(lines: &mut BufReader<&UnixStream>) -> Line {
    let mut line = String::new();
    match lines.by_ref().take(LONGEST).read_line(&mut line) {
        Ok(_) if line.ends_with('\n') => Line::Said(line),
        Ok(read) if u64::try_from(read).is_ok_and(|read| read >= LONGEST) => Line::TooLong,
        Err(why) if matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
            Line::Silent
        }
        Ok(_) | Err(_) => Line::Ended,
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    use super::*;

    /// Both ends of a connection this process makes to itself, the one
    /// that connected first.
    fn connected(case: &str) -> (UnixStream, UnixStream) {
        let socket = std::env::temp_dir().join(format!("ostioles-s-{case}-{}", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket is made");
        let ours = UnixStream::connect(&socket).expect("it is connected to");
        let (theirs, _) = listener.accept().expect("the connection is taken");
        let _ = std::fs::remove_file(&socket);
        (ours, theirs)
    }

    #[test]
    fn the_process_that_listens_is_named_to_the_one_that_connects() {
        let (ours, _theirs) = connected("named");

        assert_eq!(other_end(&ours), Some(std::process::id()));
    }

    #[test]
    fn a_line_is_read_with_its_end() {
        let (ours, mut theirs) = connected("line");
        theirs.write_all(b"one\ntwo\n").expect("two lines are said");

        let mut lines = BufReader::new(&ours);

        assert_eq!(line(&mut lines), Line::Said("one\n".to_owned()));
        assert_eq!(line(&mut lines), Line::Said("two\n".to_owned()));
    }

    #[test]
    fn an_end_hung_up_on_is_ended_whatever_it_said_last() {
        let (ours, mut theirs) = connected("hung-up");
        theirs.write_all(b"half a li").expect("half a line is said");
        drop(theirs);

        assert_eq!(line(&mut BufReader::new(&ours)), Line::Ended);
    }

    #[test]
    fn words_that_cant_be_read_are_an_end() {
        let (ours, mut theirs) = connected("unread");
        theirs.write_all(b"\xff\xfe\n").expect("bytes are said");

        assert_eq!(line(&mut BufReader::new(&ours)), Line::Ended);
    }

    #[test]
    fn a_line_past_the_longest_is_read_no_further() {
        let (ours, theirs) = connected("too-long");
        let longest = usize::try_from(LONGEST).expect("the longest line fits");
        // Written apart, since more than a socket holds is written only
        // as it is read.
        let writes = std::thread::spawn(move || {
            let mut theirs = theirs;
            let _ = theirs.write_all(&vec![b'x'; longest + 1]);
            let _ = theirs.write_all(b"\n");
        });

        assert_eq!(line(&mut BufReader::new(&ours)), Line::TooLong);
        drop(ours);
        writes.join().expect("the other end was written to");
    }

    #[test]
    fn the_longest_line_itself_is_read() {
        let (ours, theirs) = connected("longest");
        let longest = usize::try_from(LONGEST).expect("the longest line fits");
        let mut said = vec![b'x'; longest - 1];
        said.push(b'\n');
        let writes = std::thread::spawn(move || {
            let mut theirs = theirs;
            let _ = theirs.write_all(&said);
        });

        let read = line(&mut BufReader::new(&ours));

        assert!(
            matches!(&read, Line::Said(line) if line.len() == longest),
            "a line of the longest length wasn't read whole"
        );
        writes.join().expect("the other end was written to");
    }

    #[test]
    fn an_end_that_says_nothing_in_the_wait_is_silent() {
        let (ours, _theirs) = connected("silent");
        // Nothing is said, so the case passes however short the wait is.
        ours.set_read_timeout(Some(Duration::from_millis(20)))
            .expect("the wait is set");

        assert_eq!(line(&mut BufReader::new(&ours)), Line::Silent);
    }
}
