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
//! two pages, an eighth of a second where a page is 4 KiB. On 8 December
//! that lost both sides of a call, and the one line said, "stays small",
//! gave no size. So what's said here is the size read back, never the one
//! asked for; an ask refused is made for half as much, and half again,
//! since an account near its limit may be let a smaller pipe; and the
//! whole ask is made again as the sound is read: the account's other
//! pipes close as their programs end, and a later ask is then granted.
//! That day they were a node's and its tunnels', 1,298 in all, which end
//! as their links do; the machine's limit is raised beside this
//! (modules/memory), and this is for the account that passes that too.

use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd};
use std::time::{Duration, Instant};

use dictation::mel::RATE;

/// How much a recorder's pipe is asked to hold: 1 MiB, about 16 s of its
/// sound, the most an account may ask for.
const WANTED: usize = 1 << 20;

/// How long after a refused ask the next is made, while the recorder's
/// sound is read: often enough that a call doesn't go far on a small
/// pipe once there's room, and a few system calls each time.
const ASK_AGAIN: Duration = Duration::from_secs(5);

/// What an ask came to: why the kernel refused all that was asked for,
/// if it did, and what the pipe holds after it, if that can be read.
type Answer = (Option<io::Error>, io::Result<usize>);

/// Asks the kernel to let a pipe hold `bytes`, giving what it then holds,
/// which is `bytes` rounded up to a power of two of pages.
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

/// Asks for `wanted`, and for half as much each time that's refused,
/// for as long as it's more than the `held` a pipe has, so nothing asked
/// can shrink it. Gives why the first was refused, if it was.
fn ask_down(
    wanted: usize,
    held: usize,
    mut ask: impl FnMut(usize) -> io::Result<usize>,
) -> Option<io::Error> {
    let mut why = None;
    let mut bytes = wanted;
    while bytes > held {
        match ask(bytes) {
            Ok(_) => break,
            Err(refused) => {
                why.get_or_insert(refused);
            }
        }
        bytes /= 2;
    }
    why
}

/// Asks the kernel for `wanted` of a pipe, or the most under it that it
/// grants, and reads back what the pipe then holds.
fn grow<P: AsFd>(pipe: &P, wanted: usize) -> Answer {
    let why = holds(pipe)
        .ok()
        .and_then(|held| ask_down(wanted, held, |bytes| ask(pipe, bytes)));
    (why, holds(pipe))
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
             loses sound. It's asked again every {} s while its sound is read",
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
    /// How long after an ask the next is made.
    again: Duration,
    /// What asks the kernel, [`grow`] but in a test.
    grow: fn(&P, usize) -> Answer,
}

impl<P: AsFd> Roomy<P> {
    /// Asks for `WANTED` at once, saying what the pipe holds if that's
    /// refused. `whose` names the recorder in what's said.
    pub fn over(pipe: P, whose: &str) -> Self {
        Self::asking(pipe, whose, WANTED, ASK_AGAIN, grow::<P>)
    }

    fn asking(
        pipe: P,
        whose: &str,
        wanted: usize,
        again: Duration,
        grow: fn(&P, usize) -> Answer,
    ) -> Self {
        let mut roomy = Self {
            pipe,
            whose: whose.to_owned(),
            room: Room::of(wanted),
            asked: Instant::now(),
            again,
            grow,
        };
        roomy.ask();
        roomy
    }

    /// Asks once and says what's worth saying of the answer. A pipe whose
    /// size can't be read is said so and not asked about again.
    fn ask(&mut self) {
        self.asked = Instant::now();
        let (why, held) = (self.grow)(&self.pipe, self.room.wanted);
        match held {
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
        if self.room.small() && self.asked.elapsed() >= self.again {
            self.ask();
        }
        self.pipe.read(into)
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io::{PipeReader, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};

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
            "asked for 1 byte of a pipe made at {made}, it holds {held}: less than it was \
             made with, and no less than a page, was expected"
        );
    }

    #[test]
    fn an_ask_past_what_an_account_may_have_is_refused_with_the_kernel_s_reason() {
        let (out, _into) = io::pipe().expect("a pipe is made");
        let made = holds(&out).expect("a new pipe says what it holds");
        let most: usize = fs::read_to_string("/proc/sys/fs/pipe-max-size")
            .expect("the kernel says the most a pipe may be asked to hold")
            .trim()
            .parse()
            .expect("the most a pipe may hold is a number");
        // Twice the most an account without privilege may ask for, which
        // one with it is granted; a machine whose most is past 512 MiB
        // grants it to either.
        match ask(&out, (most * 2).min(1 << 30)) {
            Ok(set) => assert_eq!(
                holds(&out).expect("a grown pipe says what it holds"),
                set,
                "a granted ask answered {set}, and the pipe reads otherwise"
            ),
            Err(why) => {
                assert_eq!(
                    why.kind(),
                    io::ErrorKind::PermissionDenied,
                    "an ask past the most of {most} was refused as {why}"
                );
                assert_eq!(
                    holds(&out).expect("a refused pipe says what it holds"),
                    made,
                    "an ask refused ({why}) moved a pipe made at {made}"
                );
            }
        }
    }

    #[test]
    fn an_ask_no_int_holds_and_a_file_that_s_no_pipe_are_errors_not_sizes() {
        let (out, _into) = io::pipe().expect("a pipe is made");
        let made = holds(&out).expect("a new pipe says what it holds");
        let asked = ask(&out, usize::MAX);
        assert!(asked.is_err(), "an ask of usize::MAX answered {asked:?}");
        assert_eq!(
            holds(&out).expect("the pipe still says what it holds"),
            made,
            "an ask never made moved a pipe made at {made}"
        );
        let null = File::open("/dev/null").expect("/dev/null opens");
        let held = holds(&null);
        assert!(held.is_err(), "/dev/null was read to hold {held:?}");
        let roomy = Roomy::over(null, MINE);
        assert!(
            !roomy.room.small(),
            "what's no pipe is asked about again: {:?}",
            roomy.room
        );
    }

    #[test]
    fn a_refused_ask_is_made_for_half_as_much_and_never_for_less_than_is_held() {
        let mut asked = Vec::new();
        let why = ask_down(WANTED, 8192, |bytes| {
            asked.push(bytes);
            if bytes > 262_144 {
                Err(refused())
            } else {
                Ok(bytes)
            }
        });
        assert_eq!(
            asked,
            [1_048_576, 524_288, 262_144],
            "an account let 256 KiB wasn't asked for it after two refusals"
        );
        assert_eq!(
            why.map(|why| why.kind()),
            Some(io::ErrorKind::PermissionDenied),
            "why the whole ask was refused wasn't kept"
        );
        let mut asked = Vec::new();
        let why = ask_down(WANTED, 65536, |bytes| {
            asked.push(bytes);
            Err(refused())
        });
        assert_eq!(
            asked,
            [1_048_576, 524_288, 262_144, 131_072],
            "a pipe holding 64 KiB was asked to hold that or less, which would shrink it"
        );
        assert!(why.is_some(), "every ask refused gave no reason");
        let granted = ask_down(WANTED, 65536, Ok);
        assert!(
            granted.is_none(),
            "an ask granted gave a reason: {granted:?}"
        );
    }

    // On 8 December a pipe refused as its call began stayed small for the
    // whole call, asked once.
    #[test]
    fn a_small_pipe_is_asked_again_as_it_s_read_until_it_grows() {
        static ASKS: AtomicUsize = AtomicUsize::new(0);
        // Refused once and then granted, whatever this account's kernel
        // would say of it.
        fn refused_once(_: &PipeReader, wanted: usize) -> Answer {
            if ASKS.fetch_add(1, Ordering::SeqCst) == 0 {
                (Some(refused()), Ok(8192))
            } else {
                (None, Ok(wanted))
            }
        }
        let (out, mut into) = io::pipe().expect("a pipe is made");
        let mut roomy = Roomy::asking(out, MINE, WANTED, Duration::ZERO, refused_once);
        assert!(
            roomy.room.small(),
            "a pipe refused as it's made isn't asked about again: {:?}",
            roomy.room
        );
        into.write_all(b"sound").expect("a pipe takes five bytes");
        let mut heard = [0; 5];
        roomy
            .read_exact(&mut heard)
            .expect("a pipe gives what it holds");
        assert_eq!(&heard, b"sound", "the pipe gave {heard:?}");
        let asks = ASKS.load(Ordering::SeqCst);
        assert_eq!(asks, 2, "a read of a small pipe left it asked {asks} times");
        assert!(
            !roomy.room.small(),
            "a pipe that grew is asked about again: {:?}",
            roomy.room
        );
        into.write_all(b"more").expect("a pipe takes four bytes");
        drop(into);
        let mut rest = Vec::new();
        roomy
            .read_to_end(&mut rest)
            .expect("a pipe gives what it holds");
        assert_eq!(rest, b"more", "the pipe gave {rest:?}");
        let asks = ASKS.load(Ordering::SeqCst);
        assert_eq!(asks, 2, "a pipe that grew was asked {asks} times");
    }

    #[test]
    fn a_small_pipe_isn_t_asked_again_before_its_time() {
        static ASKS: AtomicUsize = AtomicUsize::new(0);
        fn refused_each_time(_: &PipeReader, _: usize) -> Answer {
            ASKS.fetch_add(1, Ordering::SeqCst);
            (Some(refused()), Ok(8192))
        }
        let (out, mut into) = io::pipe().expect("a pipe is made");
        let hour = Duration::from_secs(3600);
        let mut roomy = Roomy::asking(out, MINE, WANTED, hour, refused_each_time);
        into.write_all(b"sound").expect("a pipe takes five bytes");
        drop(into);
        let mut heard = Vec::new();
        roomy
            .read_to_end(&mut heard)
            .expect("a pipe gives what it holds");
        let asks = ASKS.load(Ordering::SeqCst);
        assert_eq!(asks, 1, "a pipe asked an hour apart was asked {asks} times");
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
            "every 5 s while its sound is read",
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
        let mut roomy = Roomy::asking(out, MINE, page, ASK_AGAIN, grow::<PipeReader>);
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
