//! What the window writes for its terminal, handed to it from a thread
//! of its own. A terminal takes a frame as fast as its link does, and
//! a write to a slow one waits for it: written from the window's own
//! thread, a frame on a thin link held every key of Joel's behind it
//! for as long as it took, `:q` among them. So the window only gathers
//! what it would write, hands it over whole at a frame's end and is
//! told once the terminal has taken it. It draws no frame until then,
//! and hears everything else meanwhile.
//!
//! What it says aside from its frames, a copy for his clipboard, a
//! title, a bell, is handed over apart from them, as it's said. A
//! window that closes cuts the frame being written short, since
//! nobody will look at it, and writes no frame after it; what was said
//! aside is still written whole, since a copy he asked for is his
//! whether or not the window stays, and a string cut short would
//! swallow whatever followed it.
//!
//! Everything is written a part at a time, and each part asks first
//! whether the terminal is still the window's: one given back is
//! written to no more.

use std::io::{self, Write};
use std::mem;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

/// The most written to the terminal at once: little enough that a
/// slow one takes it in a moment, since a window that closes waits
/// for as much of a frame.
pub const PART: usize = 1024;

/// One thing handed over to be written.
enum Unit {
    /// A frame, which is cut short once the window closes, and said
    /// to be taken once it's written whole.
    Frame(Vec<u8>),
    /// What was said aside from the frames, written whole.
    Aside(Vec<u8>),
    /// The window has closed: nothing follows.
    Close,
}

/// What's gathered for the terminal, handed over whole when flushed:
/// the window's frames, or what it says aside from them.
pub struct Handed {
    gathered: Vec<u8>,
    hands: Sender<Unit>,
    /// Whether this is what's said aside from the frames.
    aside: bool,
}

/// The window's ways to its terminal.
pub struct Hands {
    /// Where its frames are written, each ended by a flush.
    pub frames: Handed,
    /// Where what it says aside from them is, handed over at a flush.
    pub asides: Handed,
    pub closes: Closes,
}

/// How a window that closes ends the thread that writes for it.
pub struct Closes {
    closing: Arc<AtomicBool>,
    hands: Sender<Unit>,
    writer: JoinHandle<()>,
}

impl Handed {
    /// Starts the thread that writes what's handed over. `writes`
    /// writes one part, and says false where the terminal is no
    /// longer the window's, after which nothing more is written or
    /// said; `took` is told once each frame is written whole, or
    /// that the terminal couldn't be written to, after which nothing
    /// is.
    pub fn to(
        mut writes: impl FnMut(&[u8]) -> io::Result<bool> + Send + 'static,
        took: impl Fn(io::Result<()>) + Send + 'static,
    ) -> Hands {
        let (hands, handed) = mpsc::channel();
        let closing = Arc::new(AtomicBool::new(false));
        let cut = Arc::clone(&closing);
        let spawned = thread::spawn(move || {
            for unit in handed {
                let (wrote, frame) = match &unit {
                    Unit::Close => return,
                    Unit::Frame(frame) => {
                        let closed = || cut.load(Ordering::SeqCst);
                        (all(frame, &mut writes, closed), true)
                    }
                    Unit::Aside(aside) => (all(aside, &mut writes, || false), false),
                };
                match wrote {
                    Ok(Wrote::All) if frame => took(Ok(())),
                    Ok(Wrote::All | Wrote::Cut) => {}
                    Ok(Wrote::Refused) => return,
                    Err(why) => {
                        took(Err(why));
                        return;
                    }
                }
            }
        });
        let handed = |aside| Self {
            gathered: Vec::new(),
            hands: hands.clone(),
            aside,
        };
        Hands {
            frames: handed(false),
            asides: handed(true),
            closes: Closes {
                closing,
                hands,
                writer: spawned,
            },
        }
    }
}

/// How far something handed over was written.
enum Wrote {
    All,
    /// The window closed before all of it was.
    Cut,
    /// The terminal is no longer the window's.
    Refused,
}

/// Writes `whole` a part at a time, asking before each whether it's
/// to be `cut` short.
fn all(
    whole: &[u8],
    writes: &mut impl FnMut(&[u8]) -> io::Result<bool>,
    cut: impl Fn() -> bool,
) -> io::Result<Wrote> {
    for part in whole.chunks(PART) {
        if cut() {
            return Ok(Wrote::Cut);
        }
        if !writes(part)? {
            return Ok(Wrote::Refused);
        }
    }
    Ok(Wrote::All)
}

impl Write for Handed {
    fn write(&mut self, written: &[u8]) -> io::Result<usize> {
        self.gathered.extend_from_slice(written);
        Ok(written.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        // A frame is handed over however little it holds, since the
        // window waits to hear it taken; nothing said aside is
        // nothing to hand over.
        if self.aside && self.gathered.is_empty() {
            return Ok(());
        }
        let whole = mem::take(&mut self.gathered);
        let unit = if self.aside {
            Unit::Aside(whole)
        } else {
            Unit::Frame(whole)
        };
        // A thread that has ended has said why, where the terminal
        // couldn't be written to, or the terminal is given back and
        // the window is closing: either way nothing is left to say
        // of what it's handed now.
        let _ = self.hands.send(unit);
        Ok(())
    }
}

impl Closes {
    /// Cuts short the frame being written and every frame after it.
    pub fn cut(&self) {
        self.closing.store(true, Ordering::SeqCst);
    }

    /// Ends the thread once it has written what was said aside before
    /// this, and no more of any frame than the part being written,
    /// and waits for it: the terminal is given back after its last
    /// word and not under it.
    pub fn close(self) {
        self.cut();
        // A thread that has already ended hears nothing, and one that
        // broke has said so through the hook that gives the terminal
        // back.
        let _ = self.hands.send(Unit::Close);
        let _ = self.writer.join();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::mpsc::Receiver;
    use std::time::Duration;

    use super::*;

    /// How long a thread that has something to say may take to say it
    /// on a busy host, and how long one that should say nothing is
    /// listened to.
    const PATIENCE: Duration = Duration::from_secs(10);
    const QUIET: Duration = Duration::from_millis(100);

    /// The next part given to a terminal that tells of each on
    /// `parts`: kept here once, for the window's tests as well.
    pub(crate) fn given(parts: &Receiver<Vec<u8>>) -> Vec<u8> {
        parts
            .recv_timeout(PATIENCE)
            .expect("the terminal was given nothing")
    }

    /// What a terminal that takes each part only when told to hears,
    /// and what the window hears of it.
    struct Slow {
        hands: Hands,
        /// Each part the terminal was given, as it's given.
        parts: Receiver<Vec<u8>>,
        /// What the terminal says of each part: whether it's still
        /// the window's, or that it can't be written to.
        takes: Sender<io::Result<bool>>,
        took: Receiver<io::Result<()>>,
    }

    fn slow() -> Slow {
        let (gives, parts) = mpsc::channel();
        let (takes, answers) = mpsc::channel::<io::Result<bool>>();
        let (tells, took) = mpsc::channel();
        let hands = Handed::to(
            move |part| {
                gives.send(part.to_vec()).expect("the test listens");
                // A test that has ended takes nothing more.
                answers.recv().unwrap_or(Ok(false))
            },
            move |wrote| {
                let _ = tells.send(wrote);
            },
        );
        Slow {
            hands,
            parts,
            takes,
            took,
        }
    }

    impl Slow {
        /// The next part the terminal is given.
        fn given(&self) -> Vec<u8> {
            given(&self.parts)
        }

        fn takes(&self, said: io::Result<bool>) {
            self.takes.send(said).expect("the thread listens");
        }

        /// Hands over a frame.
        fn draws(&mut self, frame: &[u8]) {
            self.hands.frames.write_all(frame).expect("it's gathered");
            self.hands.frames.flush().expect("it's handed over");
        }

        /// Hands over something said aside from the frames.
        fn says(&mut self, aside: &[u8]) {
            self.hands.asides.write_all(aside).expect("it's gathered");
            self.hands.asides.flush().expect("it's handed over");
        }
    }

    #[test]
    fn what_s_written_reaches_the_terminal_only_once_flushed_and_whole_in_parts() {
        let mut slow = slow();
        let letters = b"abcdefghijklmnopqrstuvwxyz".iter().copied().cycle();
        let frame: Vec<u8> = letters.take(PART * 2 + 7).collect();
        let frames = &mut slow.hands.frames;
        frames.write_all(&frame[..10]).expect("it's gathered");
        frames.write_all(&frame[10..]).expect("it's gathered");
        assert!(
            slow.parts.recv_timeout(QUIET).is_err(),
            "the terminal was given a frame not yet whole"
        );
        slow.hands.frames.flush().expect("it's handed over");
        let mut given = Vec::new();
        for length in [PART, PART, 7] {
            let part = slow.given();
            // By the time a part is given, whatever was said of the
            // one before has been: the window isn't told of a frame
            // the terminal has yet to take all of.
            assert!(slow.took.try_recv().is_err(), "it was said taken early");
            assert_eq!(part.len(), length, "a part is another length");
            given.extend(part);
            slow.takes(Ok(true));
        }
        assert_eq!(given, frame, "the terminal was given something else");
        let took = slow.took.recv_timeout(PATIENCE).expect("it's said taken");
        assert!(took.is_ok(), "a frame taken was said to have failed");
    }

    #[test]
    fn each_frame_is_said_taken_once_and_the_next_follows_it() {
        let mut slow = slow();
        slow.draws(b"first");
        slow.draws(b"second");
        assert_eq!(slow.given(), b"first");
        assert!(
            slow.parts.recv_timeout(QUIET).is_err(),
            "the second was written under the first"
        );
        slow.takes(Ok(true));
        slow.took
            .recv_timeout(PATIENCE)
            .expect("the first is said taken")
            .expect("it was written");
        assert_eq!(slow.given(), b"second");
        slow.takes(Ok(true));
        slow.took
            .recv_timeout(PATIENCE)
            .expect("the second is said taken")
            .expect("it was written");
        assert!(slow.took.recv_timeout(QUIET).is_err(), "one was said twice");
    }

    #[test]
    fn what_s_said_aside_is_written_in_its_turn_and_never_said_taken() {
        let mut slow = slow();
        slow.hands.asides.flush().expect("nothing is handed over");
        slow.draws(b"frame");
        slow.says(b"aside");
        assert_eq!(slow.given(), b"frame");
        slow.takes(Ok(true));
        slow.took
            .recv_timeout(PATIENCE)
            .expect("the frame is said taken")
            .expect("it was written");
        // Nothing said aside was nothing handed over, so what's
        // given next is what was said.
        assert_eq!(slow.given(), b"aside");
        slow.takes(Ok(true));
        assert!(
            slow.took.recv_timeout(QUIET).is_err(),
            "what was said aside was said taken, as a frame is"
        );
        // A frame that holds nothing is one the window waits on all
        // the same, so it's said taken though no part of it is given.
        slow.draws(b"");
        slow.took
            .recv_timeout(PATIENCE)
            .expect("a frame of nothing is said taken")
            .expect("it was written");
        assert!(
            slow.parts.try_recv().is_err(),
            "a part of nothing was given"
        );
    }

    #[test]
    fn a_window_that_closes_cuts_its_frames_short_and_writes_what_it_said_aside_whole() {
        let mut slow = slow();
        slow.draws(&[b'x'; PART * 3]);
        slow.says(&[b'c'; PART + 5]);
        slow.draws(b"a frame nobody will see");
        slow.says(b"last");
        assert_eq!(slow.given().len(), PART);
        // It closes with the frame's first part still being taken.
        slow.hands.closes.cut();
        slow.takes(Ok(true));
        let mut said = Vec::new();
        for _ in 0..3 {
            said.extend(slow.given());
            slow.takes(Ok(true));
        }
        let mut aside = vec![b'c'; PART + 5];
        aside.extend(b"last");
        assert_eq!(said, aside, "the terminal was given something else");
        slow.hands.closes.close();
        assert!(slow.parts.try_recv().is_err(), "more was written");
        assert!(slow.took.try_recv().is_err(), "a frame cut short was said");
    }

    #[test]
    fn a_terminal_given_back_is_written_no_more_and_nothing_is_said_of_it() {
        let mut slow = slow();
        slow.draws(&[b'x'; PART * 3]);
        slow.says(b"aside");
        slow.draws(b"after");
        slow.given();
        slow.takes(Ok(true));
        slow.given();
        slow.takes(Ok(false));
        assert!(
            slow.parts.recv_timeout(QUIET).is_err(),
            "a terminal given back was written to"
        );
        assert!(slow.took.try_recv().is_err(), "a frame cut short was said");
        // A thread that has ended is waited for no longer.
        slow.hands.closes.close();
    }

    #[test]
    fn a_terminal_that_can_t_be_written_to_is_said_and_written_no_more() {
        let mut slow = slow();
        slow.says(b"aside");
        slow.draws(b"after");
        slow.given();
        slow.takes(Err(io::ErrorKind::BrokenPipe.into()));
        let took = slow.took.recv_timeout(PATIENCE).expect("it's said");
        assert_eq!(
            took.expect_err("a write that failed was said to be taken")
                .kind(),
            io::ErrorKind::BrokenPipe
        );
        assert!(
            slow.parts.recv_timeout(QUIET).is_err(),
            "a terminal that failed was written to again"
        );
    }
}
