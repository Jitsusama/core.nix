//! Companion Link's frames: a byte saying the frame's kind, its length in
//! three big-endian bytes, then that many bytes, an OPACK map in every
//! frame net sends or reads (pyatv's protocol notes, Binary Format).
//!
//! Before verify, a frame carries a pairing step: `HomeKit`'s own TLV8,
//! the same pair-setup and pair-verify an accessory takes over HTTP
//! (homekit/pairing.rs), under the map's `_pd`. Pair-setup's frames say
//! they prove a code shown on screen (`_pwTy` 1), and verify's first says
//! which kind of pairing it checks (`_auTy` 4), as pyatv sends them.

use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use super::opack::Opack;
use crate::homekit::pairing::Exchange;
use crate::homekit::tlv::{Items, kind};

/// The kinds of frame net sends and reads.
pub mod frame {
    pub const SETUP_START: u8 = 0x03;
    pub const SETUP_NEXT: u8 = 0x04;
    pub const VERIFY_START: u8 = 0x05;
    pub const VERIFY_NEXT: u8 = 0x06;
}

/// The most a frame net reads may hold: an Apple TV's list of apps is a
/// few kilobytes, so a length past this is refused before anything is
/// read into it.
const LARGEST: usize = 1 << 20;

/// The most three bytes of length say.
const LONGEST: usize = 0x00ff_ffff;

/// A frame's four bytes of header: its `kind`, then `length` in three
/// big-endian bytes; none where three bytes can't say the length.
pub fn header(kind: u8, length: usize) -> Option<[u8; 4]> {
    if length > LONGEST {
        return None;
    }
    let [_, high, middle, low] = u32::try_from(length).ok()?.to_be_bytes();
    Some([kind, high, middle, low])
}

/// Sends `payload` as one frame of `kind`.
pub fn send(stream: &mut impl Write, kind: u8, payload: &[u8]) -> io::Result<()> {
    let header = header(kind, payload.len())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "a frame too long to send"))?;
    stream.write_all(&[&header[..], payload].concat())
}

/// The next frame `stream` gives, its kind and payload, whole within
/// `within` however its bytes come; a frame claiming more than `LARGEST`
/// is refused unread.
pub fn receive(stream: &mut impl Read, within: Duration) -> io::Result<(u8, Vec<u8>)> {
    let until = Instant::now() + within;
    let mut header = [0; 4];
    read_by(stream, &mut header, until)?;
    let [kind, high, middle, low] = header;
    let length = usize::try_from(u32::from_be_bytes([0, high, middle, low]))
        .map_err(|_| unlike("a frame longer than this machine holds"))?;
    if length > LARGEST {
        return Err(unlike("a frame longer than any an Apple TV sends"));
    }
    let mut payload = vec![0; length];
    read_by(stream, &mut payload, until)?;
    Ok((kind, payload))
}

/// Fills `buffer` from `stream`, refusing once `until` has passed, so a
/// peer sending a byte inside each read's own wait can't hold it longer.
fn read_by(stream: &mut impl Read, buffer: &mut [u8], until: Instant) -> io::Result<()> {
    let mut filled = 0;
    while filled < buffer.len() {
        if Instant::now() > until {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "its answer didn't come whole in time",
            ));
        }
        match stream.read(&mut buffer[filled..]) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

fn unlike(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_owned())
}

/// The connection before verify: each pairing step a frame, each answer
/// whole within its second field.
pub struct Plain<'a, S>(pub &'a mut S, pub Duration);

impl<S: Read + Write> Exchange for Plain<'_, S> {
    fn post(&mut self, path: &str, body: &[u8]) -> io::Result<Vec<u8>> {
        let first = Items::read(body).and_then(|items| items.byte(kind::STATE)) == Some(1);
        let (sent, answered, beside) = match (path, first) {
            ("/pair-setup", true) => (frame::SETUP_START, frame::SETUP_NEXT, Some(("_pwTy", 1))),
            ("/pair-setup", false) => (frame::SETUP_NEXT, frame::SETUP_NEXT, Some(("_pwTy", 1))),
            ("/pair-verify", true) => (frame::VERIFY_START, frame::VERIFY_NEXT, Some(("_auTy", 4))),
            ("/pair-verify", false) => (frame::VERIFY_NEXT, frame::VERIFY_NEXT, None),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    format!("Companion Link has no {path}"),
                ));
            }
        };
        let mut said = vec![(Opack::Text("_pd".to_owned()), Opack::Data(body.to_vec()))];
        said.extend(beside.map(|(key, value)| (Opack::Text(key.to_owned()), Opack::Int(value))));
        send(self.0, sent, &Opack::Map(said).bytes())?;
        let (kind, payload) = receive(self.0, self.1)?;
        if kind != answered {
            return Err(unlike("it answered with a frame of another kind"));
        }
        Opack::read(&payload)
            .and_then(|answer| answer.get("_pd")?.data().map(<[u8]>::to_vec))
            .ok_or_else(|| unlike("its answer carries no pairing step"))
    }
}

#[cfg(test)]
#[path = "link_tests.rs"]
mod tests;
