//! A verified Companion Link connection: past pair-verify every frame's
//! payload is sealed with ChaCha20-Poly1305 under the key its way drew
//! (`Labels::COMPANION`), its nonce a count of the frames sent that way,
//! little-endian in its first eight bytes, and its header bound in as the
//! associated data, the length counting the tag (pyatv's connection.py).
//!
//! Messages are OPACK maps: `_i` names what's asked or told, `_t` says
//! whether it's an event, a request or a response, `_c` carries what it
//! says, and `_x` pairs a response with its request. An Apple TV refusing
//! a request answers with `_em`, its reason.

use std::error::Error;
use std::fmt;
use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use super::link;
use super::opack::Opack;
use crate::homekit::pairing::{self, Keys};

/// The frame every message goes in once the session is sealed.
pub const E_OPACK: u8 = 0x08;

/// The bytes Poly1305's tag adds to each sealed payload.
const TAG: usize = 16;

/// What a message is, by its `_t`; an event, 1, is what the Apple TV
/// tells unasked.
mod said {
    pub const EVENT: i64 = 1;
    pub const REQUEST: i64 = 2;
    pub const RESPONSE: i64 = 3;
}

/// How many frames an ask reads past while waiting for its answer: an
/// Apple TV tells of what changes on its own, between answers, and a few
/// dozen such in one ask's seconds is already more than it sends.
const PASSED: usize = 64;

/// The nonce of the frame that is `count`th its way.
fn nonce(count: u64) -> [u8; 12] {
    let mut nonce = [0; 12];
    nonce[..8].copy_from_slice(&count.to_le_bytes());
    nonce
}

/// An Apple TV's refusal of a request, its `_em` said whole.
#[derive(Debug)]
pub struct Refused(pub String);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "it refused, saying {:?}", self.0)
    }
}

impl Error for Refused {}

/// The reason an Apple TV gave for refusing, where `error` is a refusal.
pub fn refusal(error: &io::Error) -> Option<&str> {
    error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Refused>())
        .map(|refused| refused.0.as_str())
}

fn unlike(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_owned())
}

/// The session, each ask's answer whole within its `within`.
pub struct Session<S> {
    stream: S,
    keys: Keys,
    sent: u64,
    read: u64,
    next: i64,
    within: Duration,
}

impl<S: Read + Write> Session<S> {
    pub fn new(stream: S, keys: Keys, within: Duration) -> Self {
        Session {
            stream,
            keys,
            sent: 0,
            read: 0,
            next: 1,
            within,
        }
    }

    /// Sends `plain` sealed, as a frame of `kind`.
    fn send(&mut self, kind: u8, plain: &[u8]) -> io::Result<()> {
        let header = link::header(kind, plain.len() + TAG)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "a frame too long"))?;
        let sealed = pairing::sealed(&self.keys.write, nonce(self.sent), &header, plain)
            .map_err(|_| io::Error::other("net couldn't seal a frame"))?;
        self.sent += 1;
        self.stream.write_all(&[&header[..], &sealed].concat())
    }

    /// The next frame, opened, whole within `within`; one with nothing in
    /// it carries no tag, so it's taken as it came.
    fn receive(&mut self, within: Duration) -> io::Result<(u8, Vec<u8>)> {
        let (kind, payload) = link::receive(&mut self.stream, within)?;
        if payload.is_empty() {
            return Ok((kind, payload));
        }
        let header = link::header(kind, payload.len()).ok_or_else(|| unlike("a frame too long"))?;
        let plain = pairing::opened(&self.keys.read, nonce(self.read), &header, &payload)
            .ok_or_else(|| unlike("a frame that won't open under the session's key"))?;
        self.read += 1;
        Ok((kind, plain))
    }

    /// Sends the request `id` carrying `content`, and answers its `_x`.
    fn request(&mut self, id: &str, content: Opack) -> io::Result<i64> {
        self.message(said::REQUEST, id, content)
    }

    /// Sends a message of the kind `kind`, `id` carrying `content`, and
    /// answers its `_x`.
    fn message(&mut self, kind: i64, id: &str, content: Opack) -> io::Result<i64> {
        let x = self.next;
        self.next += 1;
        let message = Opack::map([
            ("_i", Opack::Text(id.to_owned())),
            ("_t", Opack::Int(kind)),
            ("_c", content),
            ("_x", Opack::Int(x)),
        ]);
        self.send(E_OPACK, &message.bytes())?;
        Ok(x)
    }

    /// Tells the Apple TV `id` carrying `content`, as an event, which it
    /// answers nothing.
    pub fn tell(&mut self, id: &str, content: Opack) -> io::Result<()> {
        self.message(said::EVENT, id, content).map(drop)
    }

    /// What the Apple TV next tells as the event `id`, passing all else,
    /// or none where it tells none within `within`.
    pub fn heard(&mut self, id: &str, within: Duration) -> io::Result<Option<Opack>> {
        let until = Instant::now() + within;
        for _ in 0..PASSED {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            let (kind, plain) = match self.receive(left) {
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                    ) =>
                {
                    return Ok(None);
                }
                received => received?,
            };
            if kind != E_OPACK || plain.is_empty() {
                continue;
            }
            let message =
                Opack::read(&plain).ok_or_else(|| unlike("a message that isn't OPACK"))?;
            let telling = message.get("_t").and_then(Opack::int) == Some(said::EVENT)
                && message.get("_i").and_then(Opack::text) == Some(id);
            if telling {
                return Ok(Some(message.get("_c").cloned().unwrap_or(Opack::Null)));
            }
        }
        Ok(None)
    }

    /// Asks `id` with `content`, and answers what the Apple TV's response
    /// carries, passing what it tells meanwhile.
    pub fn ask(&mut self, id: &str, content: Opack) -> io::Result<Opack> {
        let x = self.request(id, content)?;
        let until = Instant::now() + self.within;
        for _ in 0..PASSED {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            let (kind, plain) = self.receive(left)?;
            if kind != E_OPACK || plain.is_empty() {
                continue;
            }
            let message =
                Opack::read(&plain).ok_or_else(|| unlike("a message that isn't OPACK"))?;
            let answering = message.get("_t").and_then(Opack::int) == Some(said::RESPONSE)
                && message.get("_x").and_then(Opack::int) == Some(x);
            if !answering {
                continue;
            }
            if let Some(reason) = message.get("_em") {
                let reason = reason.text().unwrap_or("nothing it wrote as text");
                return Err(io::Error::other(Refused(reason.to_owned())));
            }
            return Ok(message.get("_c").cloned().unwrap_or(Opack::Null));
        }
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("it didn't answer {id} in time"),
        ))
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
pub(crate) mod tests;
