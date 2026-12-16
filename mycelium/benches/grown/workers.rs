//! A cell on a worker machine, as its node knows one: a connection on
//! the worker socket that opens with the session's presence and stays
//! open for as long as it lives, on which it says its presence anew and
//! sends what it says. It writes no file: the node does.

use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::bounds::{self, Measure};
use crate::home::to_f64;

/// How long a worker's node is waited on to answer one line.
const ANSWERS_WITHIN: Duration = Duration::from_secs(120);

/// One cell's connection to its worker's node.
pub struct Hold {
    stream: UnixStream,
    unread: Vec<u8>,
}

impl Hold {
    /// Opens a cell's connection on the worker socket at `socket`.
    pub fn opened(socket: &Path) -> io::Result<Self> {
        let stream = UnixStream::connect(socket)?;
        stream.set_read_timeout(Some(ANSWERS_WITHIN))?;
        Ok(Self {
            stream,
            unread: Vec::new(),
        })
    }

    /// Says `line` to the node and reads its answer: what it refused
    /// it with, where it did, and else what it answered.
    fn said(&mut self, line: &Value) -> io::Result<Result<Value, String>> {
        self.stream.write_all(format!("{line}\n").as_bytes())?;
        let mut buffer = [0_u8; 4096];
        let end = loop {
            if let Some(end) = self.unread.iter().position(|&byte| byte == b'\n') {
                break end;
            }
            let read = self.stream.read(&mut buffer)?;
            if read == 0 {
                return Err(io::Error::other("the worker's node hung up on a cell"));
            }
            self.unread.extend_from_slice(&buffer[..read]);
        };
        let answer: Value =
            serde_json::from_slice(&self.unread[..end]).map_err(io::Error::other)?;
        self.unread.drain(..=end);
        Ok(match answer.get("Err") {
            Some(why) => Err(why.as_str().map_or_else(|| why.to_string(), str::to_owned)),
            None => Ok(answer),
        })
    }
}

/// What the workers' nodes answered every cell's words with.
#[derive(Default)]
pub struct Said {
    /// Presences a node refused.
    presences_refused: usize,
    /// Messages a node refused to send.
    sends_refused: usize,
    /// Groups a node left out of a presence as ones it doesn't count.
    uncounted: usize,
    /// The first refusal, and the first group left out.
    first: Option<String>,
    /// How long each answer to a message took, in milliseconds.
    sends: Vec<f64>,
    /// How long each answer to a presence took, in milliseconds.
    presences: Vec<f64>,
}

impl Said {
    /// Says `presence` on `hold`, and keeps what the node answered.
    pub fn presence(&mut self, hold: &mut Hold, presence: &Value) -> io::Result<()> {
        let begun = Instant::now();
        let answer = hold.said(&json!({"Presence": {"presence": presence}}))?;
        self.presences.push(begun.elapsed().as_secs_f64() * 1000.0);
        match answer {
            Ok(answer) => {
                if let Some(uncounted) = answer["Ok"]["Present"]["uncounted"].as_array() {
                    self.uncounted += uncounted.len();
                    self.first
                        .get_or_insert_with(|| format!("left out: {}", answer["Ok"]["Present"]));
                }
            }
            Err(why) => {
                self.presences_refused += 1;
                self.first.get_or_insert(why);
            }
        }
        Ok(())
    }

    /// Sends `message` on `hold`, and keeps what the node answered.
    pub fn send(&mut self, hold: &mut Hold, message: &Value) -> io::Result<()> {
        let begun = Instant::now();
        let answer = hold.said(&json!({"Send": {"message": message}}))?;
        self.sends.push(begun.elapsed().as_secs_f64() * 1000.0);
        if let Err(why) = answer {
            self.sends_refused += 1;
            self.first.get_or_insert(why);
        }
        Ok(())
    }

    /// How many presences a node refused.
    pub const fn refused(&self) -> usize {
        self.presences_refused
    }

    /// What the nodes answered, as measures.
    pub fn measures(&mut self) -> Vec<Measure> {
        self.sends.sort_by(f64::total_cmp);
        self.presences.sort_by(f64::total_cmp);
        let noted = |measure: Measure| match &self.first {
            Some(first) => measure.noted(first.chars().take(240).collect::<String>()),
            None => measure,
        };
        vec![
            noted(
                Measure::said(
                    "workers",
                    "presences a worker's node refused",
                    to_f64(self.presences_refused),
                    "",
                )
                .within(0.0, "a cell its node refuses is in no realm"),
            ),
            Measure::said(
                "workers",
                "messages a worker's node refused to send",
                to_f64(self.sends_refused),
                "",
            )
            .within(0.0, "a line its node refuses reaches nobody"),
            Measure::said(
                "workers",
                "groups a worker's node left out of a presence",
                to_f64(self.uncounted),
                "",
            ),
            Measure::said(
                "workers",
                "a presence said to its answer, p99",
                bounds::at(&self.presences, 990),
                "ms",
            ),
            Measure::said(
                "workers",
                "a message sent to its answer, p99",
                bounds::at(&self.sends, 990),
                "ms",
            )
            .within(
                2000.0,
                "a session's send waits on its node's answer, so past this it stalls a turn \
                 (this bench's bar)",
            ),
        ]
    }
}
