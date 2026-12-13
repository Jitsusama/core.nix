//! Where a line goes that the journal didn't take: standard error,
//! by a write that can't wait.
//!
//! A line is sent to the journal without waiting, since it is sent
//! with the asks held, and one the journal refused was then written
//! to standard error as any line is. That write waits where standard
//! error takes no more: it is a pipe a shell reads, or the journal's
//! own stream, and a journal that refuses a line is the one least
//! likely to be reading its stream. So the line that was sent without
//! waiting waited after all, with every ask held behind it (two
//! councils, 2026-12-13).
//!
//! Asking standard error first whether it takes a line, then
//! writing as any print does, left two waits (a council,
//! 2026-12-13). Others write there too, a password manager and each
//! plain print of a daemon's own, and one of them could take the
//! room between the question and the write. And a print takes the
//! lock the standard library keeps on standard error, which a
//! thread held up part-way through a print of its own keeps. So
//! here nothing is asked and that lock is never taken: each line is
//! written once, by a write that comes back at once whatever it
//! found (`By` says how for each kind of thing standard error is).
//! The price of leaving that lock alone: a plain print is written
//! piece by piece under it, so a line said here can land between
//! two pieces of another thread's print, or of a password
//! manager's. The line here is whole; the other's is cut by it.
//!
//! A line that wasn't taken is left unsaid and counted. The count
//! is said before the next line taken here, and told to the journal
//! itself once the journal takes a line again, so a keeper reads
//! that lines were lost and how many whichever of the two comes
//! back first. A daemon that is ended with lines counted takes the
//! count with it.
//!
//! A line is written whole or not at all wherever that can be
//! held: what is written at once is kept under what a pipe takes in
//! one piece. A stream or a terminal may still take part of one.
//! The rest is then left unwritten, the line counted, and the next
//! begun on a line of its own. A count that was taken whole ahead
//! of such a line is not said again: only the line cut is counted
//! from there (a council, 2026-12-13).
//!
//! Where standard error can't be written without a wait at all,
//! each line is counted, the count says why once it is said, and
//! the next line tries again: a shortage of descriptors as the
//! first line was said passes, and shut the door for the daemon's
//! whole life with nothing to say so (a council, 2026-12-13).

use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};
use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::told;

/// More than the line that says how many went unsaid comes to,
/// with why where it says that.
const MOST_COUNT: usize = 640;

/// The most characters kept of why standard error can't be written
/// without a wait, which holds every reason the system words.
const MOST_WHY: usize = 96;

// A line of the engine's with its level, its name and its end, and
// the count before it, stand inside what a pipe takes in one piece:
// a write of more may be taken in part and wait for the rest.
const _: () = assert!(
    told::MOST + MOST_COUNT + 64 <= libc::PIPE_BUF,
    "a line and the count said before it come to more than a pipe takes in one piece"
);

/// How a line is written so that the write can't wait, by what it
/// is written to.
enum By {
    /// A socket, as the journal's own stream is: each line is sent
    /// as a message that doesn't wait, which changes nothing for
    /// whoever else holds the socket.
    Sent,
    /// A file on a disk, which has no reader to wait on: written as
    /// it is.
    Written,
    /// A pipe or a terminal, by a description of this program's own
    /// that doesn't wait, opened beside the one it was given. Whether
    /// a write waits is a flag of the description, and the one given
    /// is shared with every other process that writes there, so the
    /// flag set on that one would make their writes fail where they
    /// waited.
    Own(File),
    /// Nothing can be written without a wait, and why: a pipe or a
    /// terminal that can't be opened again, or a thing of no kind
    /// above. Every line is counted.
    Shut(String),
}

impl By {
    /// How lines are written to `to`.
    fn of(to: BorrowedFd<'_>) -> By {
        let kind = match to
            .try_clone_to_owned()
            .map(File::from)
            .and_then(|same| same.metadata())
            .map(|read| read.file_type())
        {
            Ok(kind) => kind,
            Err(why) => return By::Shut(format!("what it is can't be read: {why}")),
        };
        if kind.is_socket() {
            By::Sent
        } else if kind.is_file() {
            By::Written
        } else if kind.is_fifo() || kind.is_char_device() {
            // The kernel opens what a descriptor is of again by its
            // name under /proc, as a description of its own. That
            // fails where /proc is hidden, where the pipe or
            // terminal is another user's, where descriptors have
            // run out, and for a pipe with a name that nobody reads
            // any longer. The pipe a shell gives a daemon has no
            // name and opens with nobody reading: each write to it
            // then fails and is counted. That write raises a signal
            // first, which the runtime has had ignored since before
            // `main` and nothing here sets back; a send to a socket
            // says so itself, and a write has no way to.
            match std::fs::OpenOptions::new()
                .write(true)
                .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY)
                .open(format!("/proc/self/fd/{}", to.as_raw_fd()))
            {
                Ok(own) => By::Own(own),
                Err(why) => By::Shut(format!("it can't be opened again: {why}")),
            }
        } else {
            By::Shut("it is no socket, file, pipe or terminal".to_owned())
        }
    }
}

/// What lines are written to, and how.
struct Door<W> {
    to: W,
    by: By,
    /// Whether the last write was taken in part, so the next begins
    /// by ending that line.
    torn: bool,
    /// Why a line counted since the count was last said couldn't be
    /// written without a wait, where that is why one was counted.
    why: Option<String>,
}

impl<W: AsFd> Door<W> {
    /// Writes `whole` once, without waiting, and answers how many
    /// bytes were taken.
    fn offer(&self, whole: &[u8]) -> std::io::Result<usize> {
        let (to, sent) = match &self.by {
            By::Sent => (self.to.as_fd(), true),
            By::Written => (self.to.as_fd(), false),
            By::Own(own) => (own.as_fd(), false),
            By::Shut(_) => return Err(std::io::ErrorKind::WouldBlock.into()),
        };
        loop {
            // SAFETY: `whole` is a slice that lives through the
            // call, given with its own length, and `to` is a
            // descriptor held open by `self`. Neither call keeps
            // the bytes past its return.
            let taken = unsafe {
                if sent {
                    libc::send(
                        to.as_raw_fd(),
                        whole.as_ptr().cast(),
                        whole.len(),
                        libc::MSG_DONTWAIT | libc::MSG_NOSIGNAL,
                    )
                } else {
                    libc::write(to.as_raw_fd(), whole.as_ptr().cast(), whole.len())
                }
            };
            if let Ok(taken) = usize::try_from(taken) {
                return Ok(taken);
            }
            let why = std::io::Error::last_os_error();
            if why.kind() != std::io::ErrorKind::Interrupted {
                return Err(why);
            }
        }
    }
}

/// Somewhere lines are said that the journal didn't take, and how
/// many it has left unsaid since it last took one.
pub struct Aside<W> {
    /// The daemon in whose name the count is said: the lines it
    /// counts may be any of that daemon's.
    program: &'static str,
    /// Changed only with `door` held, and read without it, so a
    /// line the journal took costs no lock to learn nothing is owed.
    unsaid: AtomicUsize,
    door: Mutex<Door<W>>,
}

impl<W: AsFd> Aside<W> {
    /// Lines said to `to`, and the count of those unsaid said in the
    /// name of `program`.
    pub fn new(program: &'static str, to: W) -> Aside<W> {
        let by = By::of(to.as_fd());
        Aside {
            program,
            unsaid: AtomicUsize::new(0),
            door: Mutex::new(Door {
                to,
                by,
                torn: false,
                why: None,
            }),
        }
    }

    /// How many lines went unsaid since one was last taken.
    pub fn unsaid(&self) -> usize {
        self.unsaid.load(Ordering::SeqCst)
    }

    /// What is said of `unsaid` lines that weren't taken, whatever
    /// kept each from being: no room, a write that failed, a line
    /// too long to write in one piece. Where standard error couldn't
    /// be written without a wait at all, `why` says so: read without
    /// it, the count is of a standard error that was full.
    fn counted(unsaid: usize, why: Option<&str>) -> String {
        let lines = if unsaid == 1 { "line" } else { "lines" };
        let why = why.map_or_else(String::new, |why| {
            let kept: String = why.chars().take(MOST_WHY).collect();
            format!(", which takes none without a wait: {kept}")
        });
        format!("{unsaid} {lines} the journal didn't take went unsaid on standard error{why}")
    }

    /// Says `line`, and before it how many went unsaid, where that
    /// is taken at once; counts it unsaid where it isn't: where
    /// nothing more is taken, where the write fails, as to a pipe
    /// nobody reads any longer, where the line is longer than is
    /// written in one piece, and where only part of it was taken.
    /// It waits on nothing.
    pub fn say(&self, line: &str) {
        let mut door = self.door.lock().unwrap_or_else(PoisonError::into_inner);
        self.said(&mut door, line, Door::offer);
    }

    /// As `say` does, with the door held and the one write given as
    /// `offer`, so a case can have a write take part of a line, which
    /// no kernel is steadily made to, and still run all that keeps
    /// what became of it (a council, 2026-12-13).
    fn said(
        &self,
        door: &mut Door<W>,
        line: &str,
        offer: impl FnOnce(&Door<W>, &[u8]) -> std::io::Result<usize>,
    ) {
        if matches!(door.by, By::Shut(_)) {
            door.by = By::of(door.to.as_fd());
        }
        if let By::Shut(why) = &door.by {
            door.why = Some(why.clone());
        }
        let unsaid = self.unsaid();
        let mut whole = String::new();
        if door.torn {
            whole.push('\n');
        }
        let ended = whole.len();
        if unsaid > 0 {
            let count = Self::counted(unsaid, door.why.as_deref());
            whole.push_str(&told::line_of(self.program, 4, &count));
            whole.push('\n');
        }
        let counted = whole.len();
        whole.push_str(line);
        whole.push('\n');
        // One longer than a pipe takes in one piece could be taken
        // in part; none the engine makes is.
        let taken = if whole.len() <= libc::PIPE_BUF {
            offer(door, whole.as_bytes()).unwrap_or(0)
        } else {
            0
        };
        // What was taken ends where a line does, at the end of the
        // line cut before, of the count or of it all, or it leaves
        // the next to end a line first.
        door.torn = if taken < ended {
            true
        } else {
            taken != ended && taken != counted && taken != whole.len()
        };
        if taken == whole.len() {
            door.why = None;
            self.unsaid.store(0, Ordering::SeqCst);
        } else if unsaid > 0 && taken >= counted {
            // The count was taken whole, so its lines were said
            // lost: said again with this one, a tally of the counts
            // came to more than was lost.
            door.why = None;
            self.unsaid.store(1, Ordering::SeqCst);
        } else {
            self.unsaid.store(unsaid + 1, Ordering::SeqCst);
        }
    }

    /// Tells the journal at `journal` how many lines went unsaid,
    /// where any did, and forgets the count where the journal took
    /// that. For the moment the journal takes a line again: said
    /// only before a later line that it refused, a count was never
    /// said by a journal that came back for good. It waits on
    /// nothing.
    pub fn owed(&self, journal: &Path) {
        if self.unsaid() == 0 {
            return;
        }
        let mut door = self.door.lock().unwrap_or_else(PoisonError::into_inner);
        let unsaid = self.unsaid();
        let count = Self::counted(unsaid, door.why.as_deref());
        let said = told::fields_of(self.program, 4, &count);
        if unsaid > 0 && told::send(journal, &said).is_ok() {
            door.why = None;
            self.unsaid.store(0, Ordering::SeqCst);
        }
    }
}

/// The daemon this program is, where it said.
static PROGRAM: OnceLock<&'static str> = OnceLock::new();

/// Has what goes unsaid on this program's standard error counted in
/// the name of `program`: a daemon that runs the engine inside
/// itself says its own, before its first line.
pub fn name(program: &'static str) {
    let _ = PROGRAM.set(program);
}

/// This program's standard error, and what it left unsaid.
static STANDARD_ERROR: OnceLock<Aside<std::io::Stderr>> = OnceLock::new();

/// This program's standard error, as somewhere to say a line the
/// journal didn't take. It is one for the whole program, so the
/// count of what went unsaid is one count.
pub fn standard_error() -> &'static Aside<std::io::Stderr> {
    STANDARD_ERROR.get_or_init(|| {
        Aside::new(
            PROGRAM.get().copied().unwrap_or("secret-asks"),
            std::io::stderr(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::{UnixDatagram, UnixStream};
    use std::sync::mpsc;
    use std::time::Duration;

    /// What a stream holds of `count` lines said to have gone unsaid.
    fn count(count: usize) -> String {
        let lines = if count == 1 { "line" } else { "lines" };
        format!(
            "<4>secret-asks: {count} {lines} the journal didn't take went unsaid on standard \
             error\n"
        )
    }

    /// A door to a stream, and the stream's other end.
    fn a_door() -> (Aside<UnixStream>, UnixStream) {
        let (to, from) = UnixStream::pair().expect("a pair is made");
        (Aside::new("secret-asks", to), from)
    }

    /// Says `line` by a write that takes its first `most` bytes and
    /// no more, or refuses it where `most` is 0. A stream may take
    /// part of a line where its buffer is small, and a terminal
    /// where its other end reads slowly, but which writes a kernel
    /// takes in part isn't the same from one kernel to the next. So
    /// the part is written by the door's own write, and all that
    /// `say` does with a write's answer runs on it.
    fn said_in_part(aside: &Aside<UnixStream>, line: &str, most: usize) {
        let mut door = aside.door.lock().expect("the door is free");
        aside.said(&mut door, line, |door, whole| {
            if most == 0 {
                Err(std::io::ErrorKind::WouldBlock.into())
            } else {
                door.offer(&whole[..most.min(whole.len())])
            }
        });
    }

    /// All the stream holds once its door has gone.
    fn held(aside: Aside<UnixStream>, from: &UnixStream) -> String {
        drop(aside);
        let mut read = String::new();
        std::io::Read::read_to_string(&mut &*from, &mut read).expect("the stream is read");
        read
    }

    #[test]
    fn a_line_taken_in_part_is_counted_and_the_next_begins_on_a_line_of_its_own() {
        let (aside, from) = a_door();
        said_in_part(&aside, "a line cut short", 10);
        assert_eq!(
            aside.unsaid(),
            1,
            "the lines counted unsaid once one was taken in part"
        );
        aside.say("the next");
        assert_eq!(
            held(aside, &from),
            format!("a line cut\n{}the next\n", count(1)),
            "what a stream holds of a line taken in part and the line said after it"
        );
    }

    #[test]
    fn a_count_taken_whole_ahead_of_a_line_cut_counts_that_line_alone() {
        // The count and its line are one write, and a write cut
        // past the count had its lines counted again with the line
        // cut: two lost and then a third read as five by whoever
        // adds the counts up (a council, 2026-12-13). The write is
        // cut four bytes into the line, and at the count's own end.
        for (past, ended) in [(4, "\n"), (0, "")] {
            let (aside, from) = a_door();
            said_in_part(&aside, "the first", 0);
            said_in_part(&aside, "the second", 0);
            said_in_part(&aside, "the third", count(2).len() + past);
            assert_eq!(
                aside.unsaid(),
                1,
                "the lines counted unsaid once a count of two was taken whole and its line cut \
                 {past} bytes in"
            );
            aside.say("the fourth");
            assert_eq!(
                held(aside, &from),
                format!(
                    "{}{}{ended}{}the fourth\n",
                    count(2),
                    &"the third"[..past],
                    count(1)
                ),
                "what a stream holds of a count taken whole, its line cut {past} bytes in, and \
                 the line said after"
            );
        }
    }

    #[test]
    fn a_count_taken_in_part_is_said_again_whole_with_the_line_behind_it() {
        let (aside, from) = a_door();
        said_in_part(&aside, "the first", 0);
        said_in_part(&aside, "the second", 0);
        said_in_part(&aside, "the third", 5);
        assert_eq!(
            aside.unsaid(),
            3,
            "the lines counted unsaid once a count of two was cut five bytes in"
        );
        aside.say("the fourth");
        assert_eq!(
            held(aside, &from),
            format!("<4>se\n{}the fourth\n", count(3)),
            "what a stream holds of a count cut five bytes in and the line said after"
        );
    }

    #[test]
    fn a_line_cut_is_ended_once_whatever_is_taken_after_it() {
        // The next write begins by ending the line that was cut. A
        // write refused whole leaves that owed, and one that took
        // the ending alone has paid it.
        let (aside, from) = a_door();
        said_in_part(&aside, "a line cut short", 4);
        said_in_part(&aside, "one refused whole", 0);
        said_in_part(&aside, "one whose first byte is taken", 1);
        assert_eq!(
            aside.unsaid(),
            3,
            "the lines counted unsaid once one was cut, one refused and one's first byte taken"
        );
        aside.say("the last");
        assert_eq!(
            held(aside, &from),
            format!("a li\n{}the last\n", count(3)),
            "what a stream holds of a line cut, a write refused, the cut line's ending taken \
             alone, and the line said after"
        );
    }

    #[test]
    fn each_kind_of_thing_is_written_by_what_takes_a_line_without_a_wait() {
        // A device was laid only as the one that takes anything, by
        // a line said to it, which any way of writing passes: one
        // written as a file is, by the description every other
        // writer shares, waited where a terminal took no more (a
        // council, 2026-12-13). So what the door chose is read.
        fn how(to: &impl AsFd) -> String {
            match By::of(to.as_fd()) {
                By::Sent => "sent".to_owned(),
                By::Written => "written as it is".to_owned(),
                By::Own(_) => "by a description of the door's own".to_owned(),
                By::Shut(why) => why,
            }
        }
        let (socket, _other) = UnixStream::pair().expect("a pair is made");
        let file = File::open(std::env::current_exe().expect("this program has a path"))
            .expect("this program's file opens");
        let (_from, pipe) = std::io::pipe().expect("a pipe is made");
        let device = File::options()
            .write(true)
            .open("/dev/null")
            .expect("the device that takes anything opens");
        let folder = File::open("/").expect("a folder opens");
        assert_eq!(
            [
                how(&socket),
                how(&file),
                how(&pipe),
                how(&device),
                how(&folder)
            ],
            [
                "sent",
                "written as it is",
                "by a description of the door's own",
                "by a description of the door's own",
                "it is no socket, file, pipe or terminal"
            ],
            "how a socket, a file, a pipe, a device and a folder are each written"
        );
    }

    #[test]
    fn why_a_door_is_shut_is_kept_short_enough_for_the_counts_line() {
        let why = "\u{10348}".repeat(200);
        let line = told::line_of(
            "secret-asks",
            4,
            &Aside::<UnixStream>::counted(usize::MAX, Some(&why)),
        );
        assert!(
            line.len() <= MOST_COUNT && line.ends_with(&"\u{10348}".repeat(MOST_WHY)),
            "a count's line with a reason of 200 characters of four bytes each is {} bytes, \
             ending {:?}",
            line.len(),
            line.chars().rev().take(4).collect::<String>()
        );
    }

    #[test]
    fn a_line_the_journal_takes_waits_on_no_door_another_thread_holds() {
        // A line the journal takes with nothing counted reads the
        // count and touches no lock, so a thread part-way through a
        // line aside holds up no line the journal would take. No
        // case held it: a door locked to learn that nothing is owed
        // passed them all (a council, 2026-12-13).
        let folder =
            std::env::temp_dir().join(format!("secret-asks-aside-held-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let path = folder.join("journal.sock");
        let journal = UnixDatagram::bind(&path).expect("the journal stand-in binds");
        journal
            .set_nonblocking(true)
            .expect("the journal stand-in is read without waiting");
        let (aside, _from) = a_door();
        let door = aside.door.lock().expect("the door is free");
        let (done, ended) = mpsc::channel();
        let heard = std::thread::scope(|scope| {
            scope.spawn(|| {
                told::say_by(&path, 6, "a line the journal takes", &aside);
                let _ = done.send(());
            });
            // A minute's bound only so a line that waits on the door
            // fails the case rather than never ending it: it takes
            // no part in a pass. The door is let go either way, so
            // a thread that waited on it ends.
            let heard = ended.recv_timeout(Duration::from_secs(60));
            drop(door);
            heard
        });
        assert!(
            heard.is_ok(),
            "a line the journal took waited on the door another thread held"
        );
        let mut line = vec![0; 4096];
        let length = journal.recv(&mut line).expect("the journal holds a line");
        assert_eq!(
            String::from_utf8_lossy(&line[..length]),
            told::fields(6, "a line the journal takes"),
            "what the journal was told while the door was held"
        );
    }
}
