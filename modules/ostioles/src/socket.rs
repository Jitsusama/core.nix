//! A window's own socket, as the daemon reaches it: a connection made in
//! no longer than it's given, which process is at its other end, by the
//! kernel's word, and one line of what it says, no longer than a window
//! says and waited on no longer than it's given.
//!
//! A socket in the windows' folder is named for a process, and any
//! program of the account can lay one there under any number. The kernel
//! says which process listens on a socket to whoever connects to it, so
//! the daemon asks, and takes a socket as a window's only where that
//! process is the one its name says: an ostiole makes its socket and
//! listens on it itself, and makes it again in the same process where it
//! starts itself anew.
//!
//! The kernel's word is of the process that began to listen, as the
//! connection was made. A process that listens under its own number,
//! hands the socket to another and ends has left a socket that still
//! passes, for as long as the other holds it: the name is held to its
//! maker, and not to whoever its maker handed it to.
//!
//! A window's record is a few hundred bytes on a line. A line past the
//! longest taken here is no window's, and is read no further, so no one
//! line a socket says can grow the daemon without end.
//!
//! Both waits are bounded where the kernel would wait for ever. A socket
//! whose queue of connections is full takes no more until it has room,
//! and the kernel waits on that as long as a write may take, which is
//! for ever unless it's told otherwise. And a line is waited on to its
//! end by one clock, however its letters come: a wait told to the
//! stream alone starts afresh at each letter. A line written is held
//! to one clock the same way.

use std::io::{self, BufRead, BufReader, ErrorKind};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::io::Errno;
use rustix::net::sockopt::{Timeout, set_socket_timeout};
use rustix::net::{
    AddressFamily, SendFlags, SocketAddrUnix, SocketFlags, SocketType, connect, send, socket_with,
};

/// The longest line taken from a window, in bytes: a record with every
/// field it has is a few hundred.
pub const LONGEST: usize = 64 * 1024;

/// A connection to `socket` made in no longer than `within`, which is
/// also the longest a write to it then waits.
///
/// # Errors
///
/// The socket isn't there, isn't listened on, or took no connection in
/// that long.
pub fn reached(socket: &Path, within: Duration) -> io::Result<UnixStream> {
    // A wait of nothing is told to the kernel as a wait for ever.
    if within.is_zero() {
        return Err(ErrorKind::TimedOut.into());
    }
    let ours = socket_with(
        AddressFamily::UNIX,
        SocketType::STREAM,
        SocketFlags::CLOEXEC,
        None,
    )?;
    set_socket_timeout(&ours, Timeout::Send, Some(within))?;
    connect(&ours, &SocketAddrUnix::new(socket)?)?;
    Ok(UnixStream::from(ours))
}

/// Writes `line` whole to `stream` by `by`, however slowly its other
/// end takes it. The wait a connection was made with is each write's
/// anew, so a reader that takes a little within each would keep one
/// line being written for as long as it liked. Here the socket is
/// waited on for room by one clock, and written only as far as it has
/// room.
///
/// # Errors
///
/// The line wasn't taken whole by then, which reads as a wait that ran
/// out, or the other end hung up.
pub fn sent(stream: &UnixStream, mut line: &[u8], by: Instant) -> io::Result<()> {
    while !line.is_empty() {
        let left = by.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        let left = Timespec::try_from(left).map_err(|_| ErrorKind::InvalidInput)?;
        let mut room = [PollFd::new(stream, PollFlags::OUT)];
        match poll(&mut room, Some(&left)) {
            // Waited on again, by what the clock then says is left.
            Ok(_) | Err(Errno::INTR) => {}
            Err(why) => return Err(why.into()),
        }
        match send(stream, line, SendFlags::DONTWAIT | SendFlags::NOSIGNAL) {
            Ok(taken) => line = &line[taken..],
            // No room yet, which the next wait is for.
            Err(Errno::AGAIN | Errno::INTR) => {}
            Err(why) => return Err(why.into()),
        }
    }
    Ok(())
}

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
    /// The other end hung up.
    Ended,
    /// A line it said can't be read as words.
    Unread,
    /// What it said ran past [`LONGEST`] with no end.
    TooLong,
    /// Its end hadn't come by when it was waited on until.
    Silent,
}

/// Reads the next line of `lines`, its end to have come by `by`, or
/// waited on for as long as it takes where there is none, and taking no
/// more than [`LONGEST`] of it.
pub fn line(lines: &mut BufReader<&UnixStream>, by: Option<Instant>) -> Line {
    let mut line = Vec::new();
    loop {
        let wait = by.map(|by| by.saturating_duration_since(Instant::now()));
        if wait.is_some_and(|wait| wait.is_zero()) {
            return Line::Silent;
        }
        if lines.get_ref().set_read_timeout(wait).is_err() {
            return Line::Ended;
        }
        let said = match lines.fill_buf() {
            Ok(said) => said,
            Err(why) if matches!(why.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return Line::Silent;
            }
            Err(why) if why.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return Line::Ended,
        };
        if said.is_empty() {
            return Line::Ended;
        }
        let room = LONGEST - line.len();
        let end = said.iter().take(room).position(|&byte| byte == b'\n');
        let taken = end.map_or(said.len().min(room), |end| end + 1);
        line.extend_from_slice(&said[..taken]);
        lines.consume(taken);
        if end.is_some() {
            return String::from_utf8(line).map_or(Line::Unread, Line::Said);
        }
        if line.len() >= LONGEST {
            return Line::TooLong;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_line_past_what_a_socket_holds_is_written_whole() {
        let (ours, mut theirs) = connected("whole");
        let line = vec![b'x'; 4 << 20];
        let written = line.clone();
        let by = Instant::now() + Duration::from_secs(20);
        let writes = std::thread::spawn(move || sent(&ours, &written, by));
        let mut read = Vec::new();

        theirs
            .read_to_end(&mut read)
            .expect("what was sent is read");

        let wrote = writes.join().expect("the writing ends");
        assert!(
            wrote.is_ok(),
            "a line its reader took wasn't written: {wrote:?}"
        );
        assert!(
            read == line,
            "{} bytes were read of the {} sent",
            read.len(),
            line.len()
        );
    }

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

        assert_eq!(line(&mut lines, None), Line::Said("one\n".to_owned()));
        assert_eq!(line(&mut lines, None), Line::Said("two\n".to_owned()));
    }

    #[test]
    fn an_end_hung_up_on_is_ended_whatever_it_said_last() {
        let (ours, mut theirs) = connected("hung-up");
        theirs.write_all(b"half a li").expect("half a line is said");
        drop(theirs);

        assert_eq!(line(&mut BufReader::new(&ours), None), Line::Ended);
    }

    #[test]
    fn a_line_that_cant_be_read_as_words_is_said_so_and_the_next_is_read() {
        let (ours, mut theirs) = connected("unread");
        theirs
            .write_all(b"\xff\xfe\none\n")
            .expect("bytes are said");
        let mut lines = BufReader::new(&ours);

        assert_eq!(line(&mut lines, None), Line::Unread);
        assert_eq!(line(&mut lines, None), Line::Said("one\n".to_owned()));
    }

    #[test]
    fn a_line_past_the_longest_is_read_no_further() {
        let (ours, theirs) = connected("too-long");
        // Written apart, since more than a socket holds is written only
        // as it is read.
        let writes = std::thread::spawn(move || {
            let mut theirs = theirs;
            // One more than is taken, its end counted.
            let _ = theirs.write_all(&vec![b'x'; LONGEST]);
            let _ = theirs.write_all(b"\n");
        });

        assert_eq!(line(&mut BufReader::new(&ours), None), Line::TooLong);
        drop(ours);
        writes.join().expect("the other end was written to");
    }

    #[test]
    fn the_longest_line_itself_is_read() {
        let (ours, theirs) = connected("longest");
        let mut said = vec![b'x'; LONGEST - 1];
        said.push(b'\n');
        let writes = std::thread::spawn(move || {
            let mut theirs = theirs;
            let _ = theirs.write_all(&said);
        });

        let read = line(&mut BufReader::new(&ours), None);

        assert!(
            matches!(&read, Line::Said(line) if line.len() == LONGEST),
            "a line of the longest length wasn't read whole"
        );
        writes.join().expect("the other end was written to");
    }

    #[test]
    fn an_end_that_says_nothing_in_the_wait_is_silent() {
        let (ours, _theirs) = connected("silent");
        // Nothing is said, so the case passes however short the wait is.
        let by = Instant::now() + Duration::from_millis(20);

        assert_eq!(line(&mut BufReader::new(&ours), Some(by)), Line::Silent);
    }

    #[test]
    fn half_a_line_said_is_silent_once_its_wait_has_passed() {
        let (ours, mut theirs) = connected("half");
        theirs.write_all(b"half a li").expect("half a line is said");
        // No end comes, so the case passes however short the wait is.
        let by = Instant::now() + Duration::from_millis(20);

        assert_eq!(line(&mut BufReader::new(&ours), Some(by)), Line::Silent);
    }

    #[test]
    fn a_wait_that_has_passed_reads_nothing() {
        let (ours, mut theirs) = connected("passed");
        theirs.write_all(b"one\n").expect("a line is said");

        let read = line(&mut BufReader::new(&ours), Some(Instant::now()));

        assert_eq!(read, Line::Silent);
    }

    /// A place for a case's socket, with nothing at it.
    fn place(case: &str) -> std::path::PathBuf {
        let socket = std::env::temp_dir().join(format!("ostioles-r-{case}-{}", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        socket
    }

    #[test]
    fn a_socket_listened_on_is_reached() {
        let socket = place("reached");
        let _listener = UnixListener::bind(&socket).expect("a socket is made");

        let ours = reached(&socket, Duration::from_secs(10)).expect("it is reached");

        assert_eq!(other_end(&ours), Some(std::process::id()));
    }

    #[test]
    fn a_socket_that_isnt_there_is_not_reached() {
        let none = reached(&place("nowhere"), Duration::from_secs(10));

        assert_eq!(none.err().map(|why| why.kind()), Some(ErrorKind::NotFound));
    }

    #[test]
    fn a_socket_given_no_time_is_not_waited_on_for_ever() {
        let socket = place("no-time");
        let _listener = UnixListener::bind(&socket).expect("a socket is made");

        let none = reached(&socket, Duration::ZERO);

        assert_eq!(none.err().map(|why| why.kind()), Some(ErrorKind::TimedOut));
    }
}
