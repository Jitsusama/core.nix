//! A page's connection, waited on for both its turns at once: what the
//! page asks, and what its watches and asks have for it. A WebSocket
//! over a plain stream can't be read on one thread and written on
//! another, so one thread does both, and has to learn of a line owed to
//! the page while it waits for the page to speak. It once learnt by
//! giving up its read every 20 ms to look, which woke the server fifty
//! times a second for each feed any tab held open, looked at or not: on
//! 18 December eight such feeds cost it 57 seconds of processor an hour,
//! half of it tungstenite zeroing its read buffer before each of those
//! reads. So the connection's read waits on two things instead, the
//! page's stream and a socket of its own that whoever has a line for
//! the page writes a byte to, and wakes for nothing while neither comes.
//!
//! A read woken for a line answers as one that timed out does, so the
//! page's turn ends and its lines are sent (page.rs).

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use serde_json::Value;

/// A page's stream, read by waiting for the page to speak or for a line
/// owed to it, whichever comes first.
#[derive(Debug)]
pub struct Turned {
    stream: TcpStream,
    /// Where a byte arrives for each line owed to the page.
    woken: UnixStream,
    /// How long a read waits for either; for ever where none.
    patience: Option<Duration>,
}

/// Where a page's lines go: each is queued for its connection, which is
/// woken to send it.
#[derive(Debug, Clone)]
pub struct Teller {
    lines: Sender<Value>,
    wakes: Arc<UnixStream>,
}

/// The lines owed to a page, as its connection takes them.
#[derive(Debug)]
pub struct Owed {
    lines: Receiver<Value>,
}

impl Turned {
    /// The page's `stream`, each read of which waits `patience` at most,
    /// with where its lines go and where they are taken from.
    ///
    /// # Errors
    ///
    /// Where the machine gives no socket to wake it by.
    pub fn new(stream: TcpStream, patience: Duration) -> io::Result<(Self, Teller, Owed)> {
        let (woken, wakes) = UnixStream::pair()?;
        // Neither end waits: a wake that finds the socket full is one of
        // many unread, and a read that finds it empty has read them all.
        woken.set_nonblocking(true)?;
        wakes.set_nonblocking(true)?;
        let (lines, owed) = mpsc::channel();
        let turned = Self {
            stream,
            woken,
            patience: Some(patience),
        };
        let teller = Teller {
            lines,
            wakes: Arc::new(wakes),
        };
        Ok((turned, teller, Owed { lines: owed }))
    }

    /// Has each read from now on wait for ever, as a feed's does once
    /// its page is admitted: a page that has nothing to ask, and is owed
    /// nothing, costs nothing.
    pub const fn waits_for_ever(&mut self) {
        self.patience = None;
    }

    /// Waits until the page has spoken, or hung up, which answers true,
    /// or a line is owed to it, which answers false.
    fn spoken(&self) -> io::Result<bool> {
        let waited = |stream: i32| libc::pollfd {
            fd: stream,
            events: libc::POLLIN,
            revents: 0,
        };
        let mut waited = [
            waited(self.stream.as_raw_fd()),
            waited(self.woken.as_raw_fd()),
        ];
        // A patience past what poll can count is as good as for ever.
        let patience = self.patience.map_or(-1, |patience| {
            i32::try_from(patience.as_millis()).unwrap_or(-1)
        });
        loop {
            // SAFETY: `waited` is two descriptors this holds open, and
            // poll writes only their `revents`.
            let ready = unsafe { libc::poll(waited.as_mut_ptr(), 2, patience) };
            match ready {
                -1 => {
                    let why = io::Error::last_os_error();
                    if why.kind() != io::ErrorKind::Interrupted {
                        return Err(why);
                    }
                }
                0 => return Err(io::ErrorKind::TimedOut.into()),
                // The page's stream first: a wake left unread only ends
                // the next read at once, which sends what is owed.
                _ => return Ok(waited[0].revents != 0),
            }
        }
    }
}

impl Read for Turned {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.spoken()? {
            return self.stream.read(into);
        }
        // Every wake so far is taken at once: the lines they were for
        // are all sent in the turn this read's end begins.
        let mut wakes = [0; 64];
        while matches!((&self.woken).read(&mut wakes), Ok(read) if read > 0) {}
        Err(io::ErrorKind::WouldBlock.into())
    }
}

impl Write for Turned {
    fn write(&mut self, from: &[u8]) -> io::Result<usize> {
        self.stream.write(from)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

impl Teller {
    /// Queues `line` for the page and wakes its connection to send it;
    /// false where the page has gone.
    pub fn tell(&self, line: Value) -> bool {
        let queued = self.lines.send(line).is_ok();
        // Woken after the line is queued, so the turn it begins finds
        // it. A socket full of wakes unread wakes it as well as one
        // more would, and one whose page has gone has nobody to wake.
        let _ = (&*self.wakes).write(&[0]);
        queued
    }
}

impl Owed {
    /// The next line owed to the page, or none where none is yet.
    pub fn next(&self) -> Option<Value> {
        self.lines.try_recv().ok()
    }
}

#[cfg(test)]
pub mod tests {
    use std::net::TcpListener;
    use std::thread;
    use std::time::Instant;

    use serde_json::json;

    use super::*;

    /// How long a case waits for what it is owed.
    const PATIENCE: Duration = Duration::from_secs(10);

    /// Where a case's lines go and where it takes them from, with no
    /// connection to wake.
    pub fn told() -> (Teller, Owed) {
        let (_, wakes) = UnixStream::pair().expect("a socket to wake by");
        wakes.set_nonblocking(true).expect("a wake never waits");
        let (lines, owed) = mpsc::channel();
        let wakes = Arc::new(wakes);
        (Teller { lines, wakes }, Owed { lines: owed })
    }

    /// A page's connection and the page's own end of it.
    fn connected(patience: Duration) -> (Turned, Teller, Owed, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let port = listener.local_addr().expect("its port");
        let page = TcpStream::connect(port).expect("the page connects");
        let (stream, _) = listener.accept().expect("the connection");
        let (turned, teller, owed) = Turned::new(stream, patience).expect("a wake");
        (turned, teller, owed, page)
    }

    #[test]
    fn a_read_ends_at_once_for_a_line_owed_and_the_line_is_there() {
        let (mut turned, teller, owed, _page) = connected(PATIENCE);
        turned.waits_for_ever();
        let telling = thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            teller.tell(json!({"id": 1}));
        });
        let began = Instant::now();
        let read = turned.read(&mut [0; 8]).map_err(|why| why.kind());
        assert_eq!(read, Err(io::ErrorKind::WouldBlock));
        assert!(began.elapsed() < PATIENCE, "the read waited out its line");
        assert_eq!(owed.next(), Some(json!({"id": 1})));
        telling.join().expect("the teller");
    }

    #[test]
    fn many_wakes_end_one_read_and_the_next_waits() {
        let (mut turned, teller, owed, mut page) = connected(PATIENCE);
        for line in 0..1000 {
            assert!(teller.tell(json!(line)), "the page is there to be told");
        }
        let read = turned.read(&mut [0; 8]).map_err(|why| why.kind());
        assert_eq!(read, Err(io::ErrorKind::WouldBlock));
        assert_eq!(std::iter::from_fn(|| owed.next()).count(), 1000);
        // Nothing is owed now, so the next read waits for the page.
        page.write_all(b"ask").expect("the page speaks");
        let mut heard = [0; 8];
        let read = turned.read(&mut heard).expect("what the page said");
        assert_eq!(&heard[..read], b"ask");
    }

    #[test]
    fn a_page_that_speaks_as_a_line_is_owed_loses_neither() {
        let (mut turned, teller, owed, mut page) = connected(PATIENCE);
        page.write_all(b"ask").expect("the page speaks");
        teller.tell(json!("owed"));
        // Until the page's bytes are in, only the wake is ready, and a
        // read it ends takes no byte of the page's.
        let mut heard = [0; 8];
        let began = Instant::now();
        let read = loop {
            match turned.read(&mut heard) {
                Ok(read) => break read,
                Err(why) if began.elapsed() < PATIENCE => {
                    assert_eq!(why.kind(), io::ErrorKind::WouldBlock);
                }
                Err(why) => panic!("the page's words never came: {why}"),
            }
        };
        assert_eq!(&heard[..read], b"ask");
        assert_eq!(owed.next(), Some(json!("owed")));
    }

    #[test]
    fn a_read_gives_up_once_its_patience_has_passed() {
        let (mut turned, _teller, _owed, _page) = connected(Duration::from_millis(20));
        let read = turned.read(&mut [0; 8]).map_err(|why| why.kind());
        assert_eq!(read, Err(io::ErrorKind::TimedOut));
    }

    #[test]
    fn a_page_that_hangs_up_ends_the_read_it_was_waited_on_for() {
        let (mut turned, _teller, _owed, page) = connected(PATIENCE);
        turned.waits_for_ever();
        drop(page);
        assert_eq!(turned.read(&mut [0; 8]).ok(), Some(0));
    }

    #[test]
    fn a_teller_whose_page_has_gone_says_so() {
        let (turned, teller, owed, _page) = connected(PATIENCE);
        drop((turned, owed));
        assert!(!teller.tell(json!("late")), "a line for nobody was told");
    }
}
