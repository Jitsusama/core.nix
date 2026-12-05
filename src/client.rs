//! A client of a node's socket: one request and its reply, or a watch's
//! events as they come.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use crate::wire::{Answer, Event, Reply, Request};

/// A connection to a node.
pub struct Client {
    reading: BufReader<UnixStream>,
    writing: UnixStream,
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
        Ok(Self { reading, writing })
    }

    /// Connects to the node serving `socket`, giving up on any one read
    /// or write that takes longer than `within`, as a reader that must end
    /// in time does.
    pub fn connect_within(socket: &Path, within: std::time::Duration) -> io::Result<Self> {
        let client = Self::connect(socket)?;
        client.writing.set_read_timeout(Some(within))?;
        client.writing.set_write_timeout(Some(within))?;
        Ok(client)
    }

    /// Sends `request` and reads the node's reply.
    pub fn ask(&mut self, request: &Request) -> io::Result<Reply> {
        self.say(request)?;
        self.hear()
    }

    /// Sends `request` and reads nothing, for an asker that must tell
    /// a request the node never had whole from one it had and left
    /// unanswered: a write that fails reached the node as no line.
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
        self.writing.write_all(&line)
    }

    /// The next event of a watch, or nothing once the node has gone.
    pub fn next_event(&mut self) -> io::Result<Option<Event>> {
        self.next()
    }

    /// The next of what a run says, or nothing once the node has gone.
    pub fn next_ran(&mut self) -> io::Result<Option<crate::wire::Ran>> {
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
        if self.reading.read_line(&mut line)? == 0 {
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
