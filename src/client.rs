//! A client of a node's socket: one request and its reply, or a watch's
//! events as they come.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use crate::wire::{Answer, Event, Reply, Request};

/// A connection to a node.
pub struct Client {
    reading: BufReader<UnixStream>,
    writing: UnixStream,
    /// How long a request has to be written whole, and an answer to be
    /// read whole, and the most bytes an answer may be, where the asker
    /// gives up on a node past either ([`Self::connect_whole_within`]).
    whole: Option<(Duration, u64)>,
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
    let until = Instant::now() + within;
    let mut line = Vec::new();
    loop {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let set = stream.set_read_timeout(Some(left));
        if !unset_for_an_end_gone(&set) {
            set?;
        }
        let held = match reading.fill_buf() {
            Ok(held) => held,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if held.is_empty() {
            return Ok(line);
        }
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
    }
}

/// Writes `bytes` to `stream` whole, giving up once `within` has
/// passed since it began, however often a little more of them went.
pub(crate) fn written_within(
    mut stream: &UnixStream,
    mut bytes: &[u8],
    within: Duration,
) -> io::Result<()> {
    let until = Instant::now() + within;
    while !bytes.is_empty() {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let set = stream.set_write_timeout(Some(left));
        if !unset_for_an_end_gone(&set) {
            set?;
        }
        match stream.write(bytes) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(wrote) => bytes = &bytes[wrote..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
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
            whole: None,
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
        client.whole = Some((within, most));
        Ok(client)
    }

    /// Connects to the node serving `socket`, giving up on any one read
    /// or write that takes longer than `within`, as a reader that must end
    /// in time does.
    pub fn connect_within(socket: &Path, within: Duration) -> io::Result<Self> {
        let client = Self::connect(socket)?;
        client.writing.set_read_timeout(Some(within))?;
        client.writing.set_write_timeout(Some(within))?;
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
        let written = match self.whole {
            Some((within, _)) => written_within(&self.writing, &line, within),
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
        if let Some((within, most)) = self.whole {
            let read = line_within(&self.writing, &mut self.reading, most, within)?;
            line = String::from_utf8(read).map_err(io::Error::other)?;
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
