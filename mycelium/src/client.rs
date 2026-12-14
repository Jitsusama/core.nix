//! A client of a node's socket: one request and its reply, or a watch's
//! events as they come.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::wire::{Answer, Event, Reply, Request};

mod connected;

/// A connection to a node.
pub struct Client {
    reading: BufReader<UnixStream>,
    writing: UnixStream,
    /// How long a request has to be written and an answer to be read,
    /// the most bytes an answer may be, and what that long bounds
    /// ([`Bounds`]): the whole of each where the asker gives up on a
    /// node past either ([`Self::connect_whole_within`]), and each
    /// read and write alone where it gives up on one that takes too
    /// long ([`Self::connect_within`]).
    bound: Option<(Duration, u64, Bounds)>,
}

/// What the bound on a line read from a socket, or on bytes written
/// to one, is kept for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Bounds {
    /// The whole line, or all the bytes, from when it began, however
    /// often a little more of it came or went: as an asker keeps it
    /// that must never be held.
    Whole,
    /// Each read or write alone, the bound begun anew with each that
    /// moved something: a long answer still coming is read on, and
    /// only an end that moves nothing for that long is given up on.
    Each,
}

/// Whether `set`, the setting of a timeout on a socket, failed only
/// because the socket's other end has gone: macOS refuses the
/// setting as invalid once the other end has closed, where Linux
/// takes it. The read or write that follows says at once how the
/// end went, so it waits on nothing for want of the timeout.
fn unset_for_an_end_gone(set: &io::Result<()>) -> bool {
    cfg!(target_os = "macos")
        && matches!(set, Err(error) if error.kind() == io::ErrorKind::InvalidInput)
}

/// Fills `reading`, where it holds nothing, by one read of `stream`
/// that waits no later than `until`, and answers how many bytes
/// `reading` then holds: none at the stream's end. A read that was
/// interrupted is made again until `until` as it stood, never for
/// longer: made again for its whole wait anew, as the standard
/// library makes again a read under a timeout the socket was set
/// once, a bound was none against an end that says nothing while
/// signals keep coming.
fn filled(stream: &UnixStream, reading: &mut impl BufRead, until: Instant) -> io::Result<usize> {
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let set = stream.set_read_timeout(Some(left));
        if !unset_for_an_end_gone(&set) {
            set?;
        }
        match reading.fill_buf() {
            Ok(held) => return Ok(held.len()),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

/// Reads a line of `stream` through `reading`, its end with it,
/// giving up once `within` has passed since it began, however often
/// a little more of it came, and on one of more than `most` bytes
/// before its end. A line with no end is one its sayer hung up on.
pub(crate) fn line_within(
    stream: &UnixStream,
    reading: &mut impl BufRead,
    most: u64,
    within: Duration,
) -> io::Result<Vec<u8>> {
    line_bounded(stream, reading, most, within, Bounds::Whole)
}

/// Reads a line of `stream` through `reading`, its end with it, as
/// [`line_within`] does where `bounds` is the whole line's, and
/// where it is each read's giving up on any one read that takes
/// longer than `within`, however long the line is in coming: a read
/// that was interrupted is made again for what is left of its own
/// wait, and the wait begins anew only with a read that brought
/// something.
pub(crate) fn line_bounded(
    stream: &UnixStream,
    reading: &mut impl BufRead,
    most: u64,
    within: Duration,
    bounds: Bounds,
) -> io::Result<Vec<u8>> {
    let mut until = Instant::now() + within;
    let mut line = Vec::new();
    loop {
        if filled(stream, reading, until)? == 0 {
            return Ok(line);
        }
        // Held since the read above, so nothing more is read for it.
        let held = reading.fill_buf()?;
        let end = held.iter().position(|byte| *byte == b'\n');
        let taken = end.map_or(held.len(), |at| at + 1);
        line.extend_from_slice(&held[..taken]);
        reading.consume(taken);
        let said = line.len() - usize::from(end.is_some());
        if u64::try_from(said).is_ok_and(|said| said > most) {
            let long = format!("the node said more than {most} bytes in one line");
            return Err(io::Error::new(io::ErrorKind::InvalidData, long));
        }
        if end.is_some() {
            return Ok(line);
        }
        if bounds == Bounds::Each {
            until = Instant::now() + within;
        }
    }
}

/// Writes `bytes` to `stream` whole, giving up once `within` has
/// passed since it began, however often a little more of them went.
pub(crate) fn written_within(
    stream: &UnixStream,
    bytes: &[u8],
    within: Duration,
) -> io::Result<()> {
    written_bounded(stream, bytes, within, Bounds::Whole)
}

/// Writes `bytes` to `stream` whole, as [`written_within`] does where
/// `bounds` is the whole's, and where it is each write's giving up on
/// any one write that takes longer than `within`, however long they
/// all take: a write that was interrupted is made again for what is
/// left of its own wait, and the wait begins anew only with a write
/// that took something.
pub(crate) fn written_bounded(
    stream: &UnixStream,
    bytes: &[u8],
    within: Duration,
    bounds: Bounds,
) -> io::Result<()> {
    let waits = |left: Duration| {
        let set = stream.set_write_timeout(Some(left));
        if unset_for_an_end_gone(&set) {
            return Ok(());
        }
        set
    };
    let mut writing = stream;
    written_through(&mut writing, waits, bytes, within, bounds)
}

/// Writes `bytes` whole through `writing`, whose every write waits
/// no longer than `waits` was last told, as [`written_bounded`] says
/// of a socket: the one place a write is bounded and made again.
fn written_through(
    writing: &mut impl Write,
    waits: impl Fn(Duration) -> io::Result<()>,
    mut bytes: &[u8],
    within: Duration,
    bounds: Bounds,
) -> io::Result<()> {
    let mut until = Instant::now() + within;
    while !bytes.is_empty() {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        waits(left)?;
        match writing.write(bytes) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(wrote) => {
                bytes = &bytes[wrote..];
                if bounds == Bounds::Each {
                    until = Instant::now() + within;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// Asks what answers at `socket` the line `asked` and gives the one
/// line it says back, its end with it: the ask written whole within
/// `within` and then the answer read whole within `within`, however
/// often a little more of either went or came ([`Bounds::Whole`]).
/// A line with no end is one its sayer hung up on.
///
/// # Errors
///
/// Where nothing answers at `socket`, which is reached in no set
/// time; and as the write and the read end, each given up on once it
/// has taken longer than `within`, so the two may take twice that.
/// One given up on is told as a wait that ran out
/// ([`io::ErrorKind::WouldBlock`]), where the socket's own wait ended
/// a write or a read, or as timed out ([`io::ErrorKind::TimedOut`]),
/// where none of `within` was left before one.
pub fn line_asked_within(socket: &Path, asked: &[u8], within: Duration) -> io::Result<Vec<u8>> {
    let stream = UnixStream::connect(socket)?;
    written_within(&stream, asked, within)?;
    line_within(&stream, &mut BufReader::new(&stream), u64::MAX, within)
}

/// What a node says on a connection, read through a buffer, each
/// read of it waiting no longer than a bound of its own
/// ([`Bounds::Each`]): for a reader that takes lines as they come,
/// however long they are.
pub(crate) struct Answers {
    stream: UnixStream,
    reading: BufReader<UnixStream>,
    within: Duration,
}

impl Answers {
    /// What `stream` says from here on, each read of it waiting no
    /// longer than `within`.
    pub(crate) fn of(stream: UnixStream, within: Duration) -> io::Result<Self> {
        let reading = BufReader::new(stream.try_clone()?);
        Ok(Self {
            stream,
            reading,
            within,
        })
    }
}

impl io::Read for Answers {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let held = self.fill_buf()?;
        let taken = held.len().min(buffer.len());
        buffer[..taken].copy_from_slice(&held[..taken]);
        self.consume(taken);
        Ok(taken)
    }
}

impl BufRead for Answers {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.reading.buffer().is_empty() {
            let until = Instant::now() + self.within;
            filled(&self.stream, &mut self.reading, until)?;
        }
        Ok(self.reading.buffer())
    }

    fn consume(&mut self, taken: usize) {
        self.reading.consume(taken);
    }
}

impl Client {
    /// Connects to the node serving `socket`.
    pub fn connect(socket: &Path) -> io::Result<Self> {
        let writing = UnixStream::connect(socket).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("no node answers at {}: {error}", socket.display()),
            )
        })?;
        let reading = BufReader::new(writing.try_clone()?);
        Ok(Self {
            reading,
            writing,
            bound: None,
        })
    }

    /// Connects to the node serving `socket`, giving up on a request
    /// that isn't written whole within `within` and on an answer that
    /// isn't read whole within it, however little at a time either
    /// moves, and on an answer of more than `most` bytes: as an asker
    /// does that a node, or whatever answers where one should, must
    /// never hold.
    pub fn connect_whole_within(socket: &Path, within: Duration, most: u64) -> io::Result<Self> {
        let mut client = Self::connect(socket)?;
        client.bound = Some((within, most, Bounds::Whole));
        Ok(client)
    }

    /// As [`Self::connect_whole_within`], giving up on the connect
    /// too once `within` has passed, where a node that stands and
    /// takes no connection would hold it: what is left of `within`
    /// once connected is what a request has to be written in, and
    /// an answer to be read in, so the asker waits no longer than
    /// twice `within` in all.
    pub fn connect_bounded(socket: &Path, within: Duration, most: u64) -> io::Result<Self> {
        let began = Instant::now();
        let writing = connected::connected_within(socket, within)?;
        let reading = BufReader::new(writing.try_clone()?);
        let left = within.saturating_sub(began.elapsed());
        Ok(Self {
            reading,
            writing,
            bound: Some((left, most, Bounds::Whole)),
        })
    }

    /// Connects to the node serving `socket`, giving up on any one read
    /// or write that takes longer than `within`, as a reader that must end
    /// in time does: each read's bound and each write's, never an
    /// answer's whole ([`Bounds::Each`]). One that was interrupted is
    /// made again for what is left of its own wait.
    pub fn connect_within(socket: &Path, within: Duration) -> io::Result<Self> {
        let mut client = Self::connect(socket)?;
        // Every ask sets its own wait before each write and each read
        // ([`written_bounded`], [`filled`]), so these two stand only
        // until its first: for what a node says unasked
        // ([`Self::next`]), which nothing made here reads yet.
        client.writing.set_read_timeout(Some(within))?;
        client.writing.set_write_timeout(Some(within))?;
        client.bound = Some((within, u64::MAX, Bounds::Each));
        Ok(client)
    }

    /// The account that what answers here runs as, as the system says
    /// it of this connection's far end, so an asker judges what it
    /// reached and not a path, which can name another socket by the
    /// time it is connected to. Read through the runtime's own socket,
    /// which reads it on Linux and macOS alike; that asks for a socket
    /// that doesn't block, so this one is held so for the read and
    /// set back, with nothing read or written meanwhile.
    ///
    /// # Errors
    ///
    /// When the system doesn't say it.
    pub fn answered_by(&self) -> io::Result<u32> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_io()
            .build()?;
        let socket = self.writing.try_clone()?;
        socket.set_nonblocking(true)?;
        let read = {
            let _within = runtime.enter();
            tokio::net::UnixStream::from_std(socket).and_then(|socket| socket.peer_cred())
        };
        self.writing.set_nonblocking(false)?;
        Ok(read?.uid())
    }

    /// Sends `request` and reads the node's reply.
    pub fn ask(&mut self, request: &Request) -> io::Result<Reply> {
        self.say(request)?;
        self.hear()
    }

    /// Sends `request` and reads nothing, for an asker that must tell
    /// a request the node never had whole from one it had and left
    /// unanswered: a write that fails reached the node as no whole
    /// line.
    pub fn say(&mut self, request: &Request) -> io::Result<()> {
        self.write(request)
    }

    /// Reads the node's reply to what [`Self::say`] sent. One is
    /// there to read behind a request that broke off, where the node
    /// refused it unread before it hung up.
    pub fn hear(&mut self) -> io::Result<Reply> {
        self.read()
    }

    /// Sends `request`, one a flow may refuse, and reads the node's answer.
    pub fn answer(&mut self, request: &Request) -> io::Result<Answer> {
        self.write(request)?;
        self.read()
    }

    fn write(&mut self, request: &Request) -> io::Result<()> {
        let mut line = serde_json::to_vec(request).map_err(io::Error::other)?;
        line.push(b'\n');
        let written = match self.bound {
            Some((within, _, bounds)) => written_bounded(&self.writing, &line, within, bounds),
            None => self.writing.write_all(&line),
        };
        // A request may hold a value that is said nowhere
        // ([`crate::hidden`]), so the line it was written from is
        // overwritten, whichever request it was.
        crate::hidden::scrub(&mut line);
        written
    }

    /// The next event of a watch, or nothing once the node has gone.
    pub fn next_event(&mut self) -> io::Result<Option<Event>> {
        self.next()
    }

    /// Feeds the run this connection asked for `input`, as the lines
    /// that follow a fed run's ask ([`crate::run::fed::sent`]), from a
    /// thread of its own: what the run says is read here meanwhile,
    /// so neither waits on the other. A node that hangs up before it
    /// took them all is told by what is read, not by this.
    ///
    /// # Errors
    ///
    /// When the connection can't be written from another thread.
    pub fn feed(&self, input: Vec<u8>) -> io::Result<()> {
        let writing = self.writing.try_clone()?;
        std::thread::spawn(move || {
            // A run that ended before it read its input whole takes
            // no more of it, and its reader says how it ended.
            let _ = crate::run::fed::sent(writing, &input);
        });
        Ok(())
    }

    /// The next of what a run says, or nothing once the node has gone.
    pub fn next_ran(&mut self) -> io::Result<Option<crate::wire::Ran>> {
        self.next()
    }

    /// The next of what a node says of a session's entries, or
    /// nothing once the node has gone.
    pub fn next_entered(&mut self) -> io::Result<Option<crate::wire::Entered>> {
        self.next()
    }

    fn next<T: for<'de> serde::Deserialize<'de>>(&mut self) -> io::Result<Option<T>> {
        let mut line = String::new();
        if self.reading.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        serde_json::from_str(&line)
            .map(Some)
            .map_err(io::Error::other)
    }

    fn read<T: for<'de> serde::Deserialize<'de>>(&mut self) -> io::Result<T> {
        let mut line = String::new();
        if let Some((within, most, bounds)) = self.bound {
            let read = line_bounded(&self.writing, &mut self.reading, most, within, bounds)?;
            let read = String::from_utf8(read);
            line = read.map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        } else {
            self.reading.read_line(&mut line)?;
        }
        if line.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the node hung up",
            ));
        }
        // A node ends every answer's line, so one with no end is the
        // start of an answer it went part way through, and no JSON to
        // fail to read.
        if !line.ends_with('\n') {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the node hung up part way through its answer",
            ));
        }
        serde_json::from_str(&line).map_err(io::Error::other)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{self, BufRead, BufReader, Read, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::PathBuf;
    use std::thread::JoinHandle;
    use std::time::Duration;

    use super::{Bounds, Client, line_asked_within, line_bounded, written_through};
    use crate::wire::{Request, Response};

    mod bounded;
    mod interrupted;
    mod made_again;

    /// A stand-in for what a socket is read and written through,
    /// whose reads and writes each take `each` and end interrupted,
    /// `times` over, before one gives `line` or takes what it is
    /// given: what a signal does to a thread in a read or a write,
    /// with no signal.
    struct Interrupts {
        times: usize,
        each: Duration,
        line: &'static [u8],
        /// Whether a read has given `line` that nothing took yet:
        /// as a buffer, it is read for no more until something has.
        held: bool,
    }

    impl Interrupts {
        /// Takes `each`, and answers interrupted while any of
        /// `times` is left.
        fn interrupted(&mut self) -> io::Result<()> {
            std::thread::sleep(self.each);
            if self.times == 0 {
                return Ok(());
            }
            self.times -= 1;
            Err(io::ErrorKind::Interrupted.into())
        }
    }

    impl Read for Interrupts {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let held = self.fill_buf()?;
            let taken = held.len().min(buffer.len());
            buffer[..taken].copy_from_slice(&held[..taken]);
            self.consume(taken);
            Ok(taken)
        }
    }

    impl BufRead for Interrupts {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            if !self.held {
                self.interrupted()?;
                self.held = true;
            }
            Ok(self.line)
        }

        fn consume(&mut self, taken: usize) {
            self.line = &self.line[taken..];
            self.held = false;
        }
    }

    impl Write for Interrupts {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.interrupted()?;
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// One interrupted forty times, a quarter of the bound below
    /// each time: ten bounds in all before it gives or takes a
    /// line.
    fn interrupted_past_the_bound() -> Interrupts {
        Interrupts {
            times: 40,
            each: Duration::from_millis(25),
            line: b"said\n",
            held: false,
        }
    }

    /// The bound those interrupts run past.
    const WITHIN: Duration = Duration::from_millis(100);

    /// A read and a write bounded whole give up once the bound is
    /// over, however often they were interrupted: the whole's bound
    /// never began anew.
    #[test]
    fn a_read_and_a_write_bounded_whole_give_up_though_interrupted_past_the_bound() {
        let (near, _far) = UnixStream::pair().expect("a pair of sockets");
        let mut reading = interrupted_past_the_bound();
        let mut writing = interrupted_past_the_bound();
        let waits = |_: Duration| Ok(());

        let read = line_bounded(&near, &mut reading, u64::MAX, WITHIN, Bounds::Whole);
        let written = written_through(&mut writing, waits, b"asked\n", WITHIN, Bounds::Whole);

        let read = read.expect_err("no read ended inside the bound").kind();
        assert_eq!(read, io::ErrorKind::TimedOut, "the read's bound is over");
        let written = written.expect_err("no write ended inside the bound").kind();
        assert_eq!(
            written,
            io::ErrorKind::TimedOut,
            "the write's bound is over"
        );
    }

    /// A read bounded each alone gives up once its own wait is over,
    /// however often it was interrupted: made again for its wait
    /// anew, as the standard library makes again a read under a
    /// timeout the socket was set once, the bound was none against
    /// an end that never answers while signals keep coming (the
    /// owner's order of 10 December 2026 on our read of the three
    /// timed asks).
    #[test]
    fn a_read_bounded_each_alone_gives_up_though_interrupted_past_its_wait() {
        let (near, _far) = UnixStream::pair().expect("a pair of sockets");
        let mut reading = interrupted_past_the_bound();

        let read = line_bounded(&near, &mut reading, u64::MAX, WITHIN, Bounds::Each);

        let kind = read.expect_err("no read ended inside its wait").kind();
        assert_eq!(kind, io::ErrorKind::TimedOut, "its wait is over");
        assert!(
            reading.times > 0,
            "and it read no longer: {}",
            reading.times
        );
    }

    /// A write bounded each alone gives up the same way.
    #[test]
    fn a_write_bounded_each_alone_gives_up_though_interrupted_past_its_wait() {
        let mut writing = interrupted_past_the_bound();
        let waits = |_: Duration| Ok(());

        let written = written_through(&mut writing, waits, b"asked\n", WITHIN, Bounds::Each);

        let kind = written.expect_err("no write ended inside its wait").kind();
        assert_eq!(kind, io::ErrorKind::TimedOut, "its wait is over");
        assert!(
            writing.times > 0,
            "and it wrote no longer: {}",
            writing.times
        );
    }

    /// What says a line a byte at a time, each after `each`.
    struct Drips {
        each: Duration,
        line: &'static [u8],
        /// Whether a byte was given that nothing took yet.
        held: bool,
    }

    impl Read for Drips {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let held = self.fill_buf()?;
            let taken = held.len().min(buffer.len());
            buffer[..taken].copy_from_slice(&held[..taken]);
            self.consume(taken);
            Ok(taken)
        }
    }

    impl BufRead for Drips {
        fn fill_buf(&mut self) -> io::Result<&[u8]> {
            if !self.held {
                std::thread::sleep(self.each);
                self.held = true;
            }
            Ok(&self.line[..self.line.len().min(1)])
        }

        fn consume(&mut self, taken: usize) {
            self.line = &self.line[taken..];
            self.held = false;
        }
    }

    /// A line that comes a byte at a time, every read well inside
    /// the bound and all of them longer than it, is read whole where
    /// the bound is each read's, begun anew by each read that brought
    /// something, and given up on where it is the whole line's: a
    /// long answer still coming is read on, as the sessions answer
    /// is.
    #[test]
    fn a_line_longer_in_coming_than_the_bound_is_read_on_where_each_read_is_bounded() {
        let (near, _far) = UnixStream::pair().expect("a pair of sockets");
        let within = Duration::from_secs(2);
        let drips = || Drips {
            each: Duration::from_millis(300),
            line: b"a line!\n",
            held: false,
        };

        let each = line_bounded(&near, &mut drips(), u64::MAX, within, Bounds::Each);
        let whole = line_bounded(&near, &mut drips(), u64::MAX, within, Bounds::Whole);

        assert_eq!(
            each.expect("read on"),
            b"a line!\n",
            "each read inside its bound"
        );
        let whole = whole.expect_err("longer than the bound").kind();
        assert_eq!(
            whole,
            io::ErrorKind::TimedOut,
            "the whole line's bound is over"
        );
    }

    /// A far end at a socket of its own that takes one asker, reads
    /// the first line it is asked and says `answer` a byte at a
    /// time, each after `each`, until its asker hangs up: its run
    /// answers how many bytes it said.
    fn dripping(
        answer: &'static [u8],
        each: Duration,
    ) -> (tempfile::TempDir, PathBuf, JoinHandle<usize>) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let socket = dir.path().join("node.sock");
        let listening = UnixListener::bind(&socket).expect("it binds");
        let saying = std::thread::spawn(move || {
            let (mut asker, _) = listening.accept().expect("an asker");
            let mut first = String::new();
            let _ = BufReader::new(&asker).read_line(&mut first);
            let mut said = 0;
            for byte in answer {
                std::thread::sleep(each);
                if asker.write_all(std::slice::from_ref(byte)).is_err() {
                    break;
                }
                said += 1;
            }
            said
        });
        (dir, socket, saying)
    }

    /// The bound of the askers below, and how long their far end
    /// takes between the bytes of an answer: each byte comes well
    /// inside the bound, and an answer of twenty bytes or more is
    /// longer than it in coming.
    const PATIENCE: Duration = Duration::from_millis(1500);
    const EACH: Duration = Duration::from_millis(100);

    // An asker made by `connect_within`, as the health read, a
    // join's read of what still runs and a take's start are, gives
    // up on any one read that takes longer than its bound and never
    // on an answer for being long in coming. So it stood before one
    // reader kept every bound (#2543), and no case held it then
    // (our council 000160).
    #[test]
    fn an_asker_bounded_each_read_alone_reads_on_an_answer_longer_in_coming_than_its_bound() {
        const ANSWER: &[u8] = b"{\"Ok\":{\"Sessions\":[]}}\n";
        let (_dir, socket, saying) = dripping(ANSWER, EACH);
        let mut asker = Client::connect_within(&socket, PATIENCE).expect("it connects");

        let answered = asker.ask(&Request::Sessions);

        let answered = answered.expect("an answer still coming is read on");
        assert_eq!(answered, Ok(Response::Sessions(Vec::new())), "whole");
        let said = saying.join().expect("the far end's run");
        assert_eq!(said, ANSWER.len(), "every byte of it, a bound and more on");
    }

    // An answer that is no UTF-8 is told as data that is none, as
    // it was read by the standard library's line reader before one
    // reader kept every bound (#2543), which told it as an error
    // of no kind (our council 000160).
    #[test]
    fn an_answer_that_is_no_utf8_is_told_as_data_that_is_none() {
        let (_dir, socket, saying) = dripping(b"\xff\n", Duration::ZERO);
        let mut asker = Client::connect_within(&socket, PATIENCE).expect("it connects");

        let answered = asker.ask(&Request::Sessions);

        let kind = answered.err().map(|error| error.kind());
        assert_eq!(kind, Some(io::ErrorKind::InvalidData), "no line of words");
        assert_eq!(saying.join().expect("the far end's run"), 2);
    }

    // The swarm's asks keep each read's bound the same way: an
    // answer of every session is long in coming, and is read on
    // while it comes.
    #[test]
    fn the_swarms_asks_read_on_answers_longer_in_coming_than_their_bound() {
        const ANSWERS: &[u8] = b"{\"id\":0}\n{\"id\":1,\"records\":[]}\n";
        let (_dir, socket, saying) = dripping(ANSWERS, EACH);
        let asks = [serde_json::json!({"ask": "list", "kind": "carry"})];

        let answers = crate::swarm::asked(&socket, PATIENCE, &asks);

        let answers = answers.expect("answers still coming are read on");
        let records = answers.get(&1).map(|answer| answer["records"].clone());
        assert_eq!(records, Some(serde_json::json!([])), "the one asked for");
        let said = saying.join().expect("the far end's run");
        assert_eq!(
            said,
            ANSWERS.len(),
            "every byte of them, a bound and more on"
        );
    }

    // An ask of a worker socket that is answered a piece at a time,
    // all inside its bound, has its answer whole: only the giving
    // up was held by a case the merge's checks run (our council
    // 000160).
    #[test]
    fn an_ask_answered_in_pieces_inside_its_bound_has_its_answer_whole() {
        const ANSWER: &[u8] = b"{\"Ok\":\"Stood\"}\n";
        let (_dir, socket, saying) = dripping(ANSWER, Duration::from_millis(5));
        // Long enough that no builder's load is told as the answer's.
        let within = Duration::from_secs(60);

        let answer = line_asked_within(&socket, b"{\"StoodOwn\":{}}\n", within);

        assert_eq!(answer.expect("answered in time"), ANSWER, "every piece");
        assert_eq!(saying.join().expect("the far end's run"), ANSWER.len());
    }
}
