//! A client of the worker socket, as a worker's session is one.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::Value;

/// A client of the worker socket, once the node has bound it.
pub(in crate::node) struct Client {
    pub(in crate::node::worker) lines: BufReader<UnixStream>,
    pub(in crate::node::worker) writing: UnixStream,
}

impl Client {
    pub(in crate::node::worker) fn connect(socket: &Path) -> Self {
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
    pub(in crate::node::worker) fn patient(self, patience: Duration) -> Self {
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
