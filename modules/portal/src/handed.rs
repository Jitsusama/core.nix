//! What the window writes for its terminal, handed to it from a thread
//! of its own. A terminal takes a frame as fast as its link does, and
//! a write to a slow one waits for it: written from the window's own
//! thread, a frame on a thin link held every key of Joel's behind it
//! for as long as it took, `:q` among them. So the window only gathers
//! what it would write, hands it over whole at a frame's end and is
//! told once the terminal has taken it. It draws no frame until then,
//! and hears everything else meanwhile.
//!
//! A frame is written a part at a time, and each part asks first
//! whether the terminal is still the window's: one given back is
//! written to no more, so a window that closes waits on one part at
//! most and never on the rest of a frame.

use std::io::{self, Write};
use std::mem;
use std::sync::mpsc::{self, Sender};
use std::thread;

/// The most written to the terminal at once: little enough that a
/// slow one takes it in a moment, since a window that closes waits
/// for as much.
pub const PART: usize = 1024;

/// What's gathered for the terminal, handed over whole when flushed.
pub struct Handed {
    gathered: Vec<u8>,
    hands: Sender<Vec<u8>>,
}

impl Handed {
    /// Starts the thread that writes what's handed over, which lasts
    /// until this is dropped. `writes` writes one part, and says
    /// false where the terminal is no longer the window's, after
    /// which nothing more is written or said; `took` is told how each
    /// thing handed over was written once all of it was, and nothing
    /// is written after one that couldn't be.
    pub fn to(
        mut writes: impl FnMut(&[u8]) -> io::Result<bool> + Send + 'static,
        took: impl Fn(io::Result<()>) + Send + 'static,
    ) -> Self {
        let (hands, handed) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            for whole in handed {
                match all(&whole, &mut writes) {
                    Ok(true) => took(Ok(())),
                    Ok(false) => return,
                    Err(why) => {
                        took(Err(why));
                        return;
                    }
                }
            }
        });
        Self {
            gathered: Vec::new(),
            hands,
        }
    }
}

/// Writes `whole` a part at a time, and says whether all of it was
/// written: false once the terminal is no longer the window's.
fn all(whole: &[u8], writes: &mut impl FnMut(&[u8]) -> io::Result<bool>) -> io::Result<bool> {
    for part in whole.chunks(PART) {
        if !writes(part)? {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Write for Handed {
    fn write(&mut self, written: &[u8]) -> io::Result<usize> {
        self.gathered.extend_from_slice(written);
        Ok(written.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        // A thread that has ended has said why, where the terminal
        // couldn't be written to, or the terminal is given back and
        // the window is closing: either way nothing is left to say
        // of what it's handed now.
        let _ = self.hands.send(mem::take(&mut self.gathered));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::Receiver;
    use std::time::Duration;

    use super::*;

    /// How long a thread that has something to say may take to say it
    /// on a busy host, and how long one that should say nothing is
    /// listened to.
    const PATIENCE: Duration = Duration::from_secs(10);
    const QUIET: Duration = Duration::from_millis(100);

    /// What a terminal that takes each part only when told to hears,
    /// and what the window hears of it.
    struct Slow {
        handed: Handed,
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
        let handed = Handed::to(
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
            handed,
            parts,
            takes,
            took,
        }
    }

    impl Slow {
        /// The next part the terminal is given.
        fn given(&self) -> Vec<u8> {
            self.parts
                .recv_timeout(PATIENCE)
                .expect("the terminal was given nothing")
        }

        fn takes(&self, said: io::Result<bool>) {
            self.takes.send(said).expect("the thread listens");
        }
    }

    #[test]
    fn what_s_written_reaches_the_terminal_only_once_flushed_and_whole_in_parts() {
        let mut slow = slow();
        let letters = b"abcdefghijklmnopqrstuvwxyz".iter().copied().cycle();
        let frame: Vec<u8> = letters.take(PART * 2 + 7).collect();
        slow.handed.write_all(&frame[..10]).expect("it's gathered");
        slow.handed.write_all(&frame[10..]).expect("it's gathered");
        assert!(
            slow.parts.recv_timeout(QUIET).is_err(),
            "the terminal was given a frame not yet whole"
        );
        slow.handed.flush().expect("it's handed over");
        let mut given = Vec::new();
        for length in [PART, PART, 7] {
            // The window isn't told of a frame the terminal has yet
            // to take all of.
            assert!(slow.took.try_recv().is_err(), "it was said taken early");
            let part = slow.given();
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
        for frame in ["first", "second"] {
            slow.handed.write_all(frame.as_bytes()).expect("gathered");
            slow.handed.flush().expect("it's handed over");
        }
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
    fn a_terminal_given_back_is_written_no_more_of_a_frame_and_nothing_is_said_of_it() {
        let mut slow = slow();
        let frame = vec![b'x'; PART * 3];
        slow.handed.write_all(&frame).expect("it's gathered");
        slow.handed.flush().expect("it's handed over");
        slow.handed.write_all(b"after").expect("it's gathered");
        slow.handed.flush().expect("it's handed over");
        slow.given();
        slow.takes(Ok(true));
        slow.given();
        slow.takes(Ok(false));
        assert!(
            slow.parts.recv_timeout(QUIET).is_err(),
            "a terminal given back was written to"
        );
        assert!(slow.took.try_recv().is_err(), "a frame cut short was said");
    }

    #[test]
    fn a_terminal_that_can_t_be_written_to_is_said_and_written_no_more() {
        let mut slow = slow();
        slow.handed.write_all(&[b'x'; PART + 1]).expect("gathered");
        slow.handed.flush().expect("it's handed over");
        slow.handed.write_all(b"after").expect("it's gathered");
        slow.handed.flush().expect("it's handed over");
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
