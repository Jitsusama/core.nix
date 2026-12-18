//! A client of the worker socket, as a worker's session is one.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::super::super::Shared;
use crate::store::memory::Memory;

/// This process's end of a connection to `machine`'s worker socket,
/// served as the node serves each and kept among `holdings`: the
/// kernel names this process at its other end. It stays on the
/// runtime that serves it, for a case that asks there.
pub(in crate::node) fn served(
    machine: &Shared<Memory>,
    holdings: &super::super::Holdings,
) -> tokio::net::UnixStream {
    let (ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
    tokio::spawn(super::super::serve(
        theirs,
        machine.clone(),
        super::super::socket::Answers {
            uid: super::own_uid(),
            senses: false,
        },
        holdings.clone(),
    ));
    ours
}

/// This process's end of a connection to `machine`'s worker socket,
/// where that socket answers the sessions of the account `sessions`,
/// served as to a client the kernel named `its`, by its account and
/// its process: a case's own process is of one account alone, and
/// who a client is told to be is the kernel's word and nothing a
/// client says.
pub(in crate::node) fn served_to(
    machine: &Shared<Memory>,
    sessions: u32,
    its: (u32, i32),
) -> tokio::net::UnixStream {
    let (ours, theirs) = tokio::net::UnixStream::pair().expect("a pair of sockets");
    let answers = super::super::socket::Answers {
        uid: sessions,
        senses: false,
    };
    let holdings = super::super::Holdings::default();
    let named = Some((its.0, Some(its.1)));
    tokio::spawn(super::super::serve_named(
        theirs,
        machine.clone(),
        answers,
        holdings,
        named,
    ));
    ours
}

/// A client of the worker socket, once the node has bound it.
pub(in crate::node) struct Client {
    pub(in crate::node::worker) lines: BufReader<UnixStream>,
    pub(in crate::node::worker) writing: UnixStream,
}

impl Client {
    pub(in crate::node) fn connect(socket: &Path) -> Self {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match UnixStream::connect(socket) {
                Ok(stream) => {
                    let writing = stream.try_clone().expect("the stream clones");
                    return Self {
                        lines: BufReader::new(stream),
                        writing,
                    };
                }
                Err(_) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(error) => panic!("the worker socket never took a client: {error}"),
            }
        }
    }

    pub(in crate::node) fn ask(&mut self, asked: &Value) -> Value {
        self.say(asked);
        self.next()
    }

    /// This client, failing a read that waits past `patience` rather
    /// than waiting for good, for a line that may never come.
    pub(in crate::node) fn patient(self, patience: Duration) -> Self {
        self.writing
            .set_read_timeout(Some(patience))
            .expect("the stream takes a timeout");
        self
    }

    /// Sends `said` as a line, waiting for no answer.
    pub(in crate::node::worker) fn say(&mut self, said: &Value) {
        let mut line = said.to_string();
        line.push('\n');
        self.writing
            .write_all(line.as_bytes())
            .expect("the line is sent");
    }

    /// Whether the node hung up, saying nothing more.
    pub(in crate::node::worker) fn hung_up(&mut self) -> bool {
        let mut line = String::new();
        matches!(self.lines.read_line(&mut line), Ok(0))
    }

    pub(in crate::node) fn next(&mut self) -> Value {
        let mut line = String::new();
        self.lines.read_line(&mut line).expect("the node answers");
        serde_json::from_str(&line).expect("a line of JSON")
    }
}
