//! How much a recorder's pipe holds, asked of the kernel, read back from
//! it, and asked again while it's refused.
//!
//! A recorder runs in background.slice, behind everything Joel uses, so on
//! a loaded machine its reader can wait seconds for its turn, and a full
//! pipe loses the call's sound. A pipe holds about a second of it as made,
//! so follow.rs asks for 16.
//!
//! The kernel refuses that to an account whose pipes together are past
//! `fs.pipe-user-pages-soft`, and makes each new pipe of such an account
//! two pages, an eighth of a second. On 8 December that lost both sides of
//! a call, and the one line said, "stays small", gave no size. So what's
//! said here is the size read back, never the one asked for, and the ask
//! is made again as the sound is read: the account's other pipes close as
//! their programs end, and the next ask is then granted.

use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd};
use std::time::{Duration, Instant};

use dictation::mel::RATE;

/// How much a recorder's pipe is asked to hold: 1 MiB, about 16 s of its
/// sound, the most an account may ask for.
const WANTED: usize = 1 << 20;

/// How long after a refused ask the next is made: often enough that a
/// call doesn't go far on a small pipe once there's room, and one system
/// call each time.
const ASK_AGAIN: Duration = Duration::from_secs(5);

/// Asks the kernel to let a pipe hold `bytes`, giving what it then holds,
/// which is `bytes` rounded up to whole pages.
fn ask(pipe: &impl AsFd, bytes: usize) -> io::Result<usize> {
    let bytes = libc::c_int::try_from(bytes).map_err(io::Error::other)?;
    // SAFETY: the descriptor is open while `pipe` is borrowed, and
    // F_SETPIPE_SZ takes one int.
    let held = unsafe { libc::fcntl(pipe.as_fd().as_raw_fd(), libc::F_SETPIPE_SZ, bytes) };
    usize::try_from(held).map_err(|_| io::Error::last_os_error())
}

/// How many bytes a pipe holds, as the kernel says.
fn holds(pipe: &impl AsFd) -> io::Result<usize> {
    // SAFETY: the descriptor is open while `pipe` is borrowed, and
    // F_GETPIPE_SZ takes nothing more.
    let held = unsafe { libc::fcntl(pipe.as_fd().as_raw_fd(), libc::F_GETPIPE_SZ) };
    usize::try_from(held).map_err(|_| io::Error::last_os_error())
}

/// How long a recorder's sound takes to fill `bytes`, in milliseconds: it
/// gives `RATE` samples a second of four bytes each.
const fn lasts(bytes: usize) -> usize {
    bytes * 1000 / (4 * RATE)
}

/// What a pipe was last read to hold beside what's wanted of it, which
/// decides what's worth saying: a pipe that's small, once for each size,
/// and one that was small and no longer is, once.
#[derive(Debug)]
struct Room {
    wanted: usize,
    /// The size last said to be small, if one was.
    said: Option<usize>,
}

impl Room {
    const fn of(wanted: usize) -> Self {
        Self { wanted, said: None }
    }

    /// The line an ask's answer is worth, if any: `held` is what the pipe
    /// holds after it, and `why` what the kernel said if it refused.
    fn heard(&mut self, whose: &str, held: usize, why: Option<&io::Error>) -> Option<String> {
        if held >= self.wanted {
            return self.said.take().map(|was| {
                format!(
                    "call-transcripts: the pipe of {whose} now holds {held} bytes, about {} ms \
                     of its sound, up from {was}",
                    lasts(held)
                )
            });
        }
        if self.said == Some(held) {
            return None;
        }
        self.said = Some(held);
        let why = why.map_or_else(
            || "the kernel gave no reason".to_owned(),
            ToString::to_string,
        );
        Some(format!(
            "call-transcripts: the pipe of {whose} holds {held} bytes, about {} ms of its \
             sound, not the {} asked for ({why}): a reader kept waiting longer than that \
             loses sound. Asking again every {} s",
            lasts(held),
            self.wanted,
            ASK_AGAIN.as_secs()
        ))
    }

    /// Whether the pipe is still to be asked about.
    const fn small(&self) -> bool {
        self.said.is_some()
    }
}

/// A recorder's pipe, read as it is, and asked to hold more for as long
/// as the kernel won't let it.
pub struct Roomy<P> {
    pipe: P,
    whose: String,
    room: Room,
    asked: Instant,
}

impl<P: AsFd> Roomy<P> {
    /// Asks for `WANTED` at once, saying what the pipe holds if that's
    /// refused. `whose` names the recorder in what's said.
    pub fn over(pipe: P, whose: &str) -> Self {
        Self::wanting(pipe, whose, WANTED)
    }

    fn wanting(pipe: P, whose: &str, wanted: usize) -> Self {
        let mut roomy = Self {
            pipe,
            whose: whose.to_owned(),
            room: Room::of(wanted),
            asked: Instant::now(),
        };
        roomy.ask();
        roomy
    }

    /// Asks once and says what's worth saying of the answer. A pipe whose
    /// size can't be read is said so and not asked about again.
    fn ask(&mut self) {
        self.asked = Instant::now();
        let why = ask(&self.pipe, self.room.wanted).err();
        match holds(&self.pipe) {
            Ok(held) => {
                if let Some(line) = self.room.heard(&self.whose, held, why.as_ref()) {
                    eprintln!("{line}");
                }
            }
            Err(unread) => {
                self.room.said = None;
                eprintln!(
                    "call-transcripts: the pipe of {} wouldn't say what it holds: {unread}",
                    self.whose
                );
            }
        }
    }
}

impl<P: AsFd + Read> Read for Roomy<P> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.room.small() && self.asked.elapsed() >= ASK_AGAIN {
            self.ask();
        }
        self.pipe.read(into)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    /// A recorder's name, as follow.rs gives one.
    const MINE: &str = "call-transcripts-mine-1";

    fn refused() -> io::Error {
        io::Error::from_raw_os_error(libc::EPERM)
    }

    #[test]
    fn a_pipe_shrunk_reads_back_what_the_kernel_set_not_what_was_asked() {
        let (out, _into) = io::pipe().expect("a pipe is made");
        let made = holds(&out).expect("a new pipe says what it holds");
        let set = ask(&out, 1).expect("a pipe may always be shrunk");
        let held = holds(&out).expect("a shrunk pipe says what it holds");
        assert_eq!(
            held, set,
            "F_GETPIPE_SZ read {held} after F_SETPIPE_SZ answered {set}"
        );
        assert!(
            1 < held && held < made,
            "asked for 1 byte of a pipe made at {made}, it holds {held}: a page was expected"
        );
    }

    #[test]
    fn whichever_way_an_ask_goes_the_size_read_is_the_kernel_s() {
        let (out, _into) = io::pipe().expect("a pipe is made");
        let made = holds(&out).expect("a new pipe says what it holds");
        // More than any account without privilege may ask for; with it,
        // the kernel may grant it.
        let most = usize::try_from(libc::c_int::MAX).expect("an int's most fits a usize");
        match ask(&out, most) {
            Ok(set) => assert_eq!(
                holds(&out).expect("a grown pipe says what it holds"),
                set,
                "a granted ask answered {set}, and the pipe reads otherwise"
            ),
            Err(why) => assert_eq!(
                holds(&out).expect("a refused pipe says what it holds"),
                made,
                "an ask refused ({why}) moved a pipe made at {made}"
            ),
        }
    }

    #[test]
    fn a_pipe_given_what_s_wanted_says_nothing() {
        let mut room = Room::of(WANTED);
        let line = room.heard(MINE, WANTED, None);
        assert_eq!(line, None, "a pipe holding all that's wanted said {line:?}");
        assert!(!room.small(), "a whole pipe is asked about again: {room:?}");
    }

    #[test]
    fn a_refused_pipe_says_its_own_size_once_and_is_asked_about_again() {
        let mut room = Room::of(WANTED);
        let line = room
            .heard(MINE, 8192, Some(&refused()))
            .expect("a pipe an eighth of a second long is said");
        for part in [
            "the pipe of call-transcripts-mine-1 holds 8192 bytes",
            "about 128 ms",
            "not the 1048576 asked for",
            "Operation not permitted",
            "every 5 s",
        ] {
            assert!(line.contains(part), "{part:?} isn't in {line:?}");
        }
        assert!(
            room.small(),
            "a small pipe isn't asked about again: {room:?}"
        );
        let again = room.heard(MINE, 8192, Some(&refused()));
        assert_eq!(again, None, "the same size was said twice: {again:?}");
    }

    #[test]
    fn a_small_pipe_of_another_size_is_said_again() {
        let mut room = Room::of(WANTED);
        room.heard(MINE, 8192, Some(&refused()));
        let line = room
            .heard(MINE, 65536, Some(&refused()))
            .expect("a pipe that changed size and is still small is said");
        assert!(
            line.contains("holds 65536 bytes"),
            "the new size isn't in {line:?}"
        );
    }

    #[test]
    fn a_pipe_that_grows_says_so_once_and_is_asked_no_more() {
        let mut room = Room::of(WANTED);
        room.heard(MINE, 8192, Some(&refused()));
        let line = room
            .heard(MINE, WANTED, None)
            .expect("a pipe that grew is said");
        for part in [
            "the pipe of call-transcripts-mine-1 now holds 1048576 bytes",
            "16384 ms",
            "up from 8192",
        ] {
            assert!(line.contains(part), "{part:?} isn't in {line:?}");
        }
        assert!(!room.small(), "a grown pipe is asked about again: {room:?}");
        let again = room.heard(MINE, WANTED, None);
        assert_eq!(again, None, "a grown pipe was said twice: {again:?}");
    }

    #[test]
    fn a_roomy_pipe_gives_what_was_written_to_it() {
        let (out, mut into) = io::pipe().expect("a pipe is made");
        let page = ask(&out, 1).expect("a pipe may always be shrunk");
        // Wanting no more than it holds, so the ask can't be refused
        // wherever this runs.
        let mut roomy = Roomy::wanting(out, MINE, page);
        assert!(
            !roomy.room.small(),
            "a pipe holding the {page} wanted is asked about again: {:?}",
            roomy.room
        );
        into.write_all(b"sound").expect("a pipe takes five bytes");
        drop(into);
        let mut read = Vec::new();
        roomy
            .read_to_end(&mut read)
            .expect("a pipe gives what it holds");
        assert_eq!(read, b"sound", "the pipe gave {read:?}");
    }
}
