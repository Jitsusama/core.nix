//! The session a verified connection carries: every byte each way goes in
//! frames of at most 1024 bytes, each its two-byte little-endian length,
//! then that many bytes sealed with ChaCha20-Poly1305 under that way's key
//! (pairing.rs `Keys`), the length as the sealed data's associated data,
//! and the nonce four zeros then the frame's count each way as eight
//! little-endian bytes, from zero (HAP's section 6.5.2).

use std::io::{self, Read, Write};
use std::time::{Duration, Instant};

use super::http::{self, Response};
use super::pairing::{Exchange, Keys, opened, sealed};

/// The most plain bytes one frame carries.
const FRAME: usize = 1024;

/// The tag each frame's sealed bytes end with.
const TAG: usize = 16;

/// A verified connection to an accessory.
pub struct Session<S> {
    stream: S,
    keys: Keys,
    sent: u64,
    heard: u64,
    /// How long a whole answer may take.
    whole: Duration,
    /// When the answer being read must be whole by, while one is.
    by: Option<Instant>,
}

fn counted(count: u64) -> [u8; 12] {
    let mut nonce = [0; 12];
    nonce[4..].copy_from_slice(&count.to_le_bytes());
    nonce
}

impl<S: Read + Write> Session<S> {
    pub fn new(stream: S, keys: Keys) -> Session<S> {
        Session {
            stream,
            keys,
            sent: 0,
            heard: 0,
            whole: http::WHOLE,
            by: None,
        }
    }

    /// The session with each whole answer bounded by `whole`.
    #[must_use]
    pub fn whole_within(mut self, whole: Duration) -> Session<S> {
        self.whole = whole;
        self
    }

    /// Sends `plain`, in as many frames as it takes.
    pub fn send(&mut self, plain: &[u8]) -> io::Result<()> {
        let mut out = Vec::new();
        for piece in plain.chunks(FRAME) {
            // A piece is at most 1024 long, so its length fits two bytes.
            let length = u16::try_from(piece.len()).unwrap_or(u16::MAX).to_le_bytes();
            out.extend_from_slice(&length);
            let frame = sealed(&self.keys.write, counted(self.sent), &length, piece)
                .map_err(|_| io::Error::other("a frame couldn't be sealed"))?;
            out.extend(frame);
            self.sent += 1;
        }
        self.stream.write_all(&out)?;
        self.stream.flush()
    }

    /// How many bytes of `buffer` the stream filled before it ended, each
    /// read checked against the answer's deadline, so a peer trickling a
    /// byte inside each read's own wait is still held to the whole
    /// answer's, inside a frame as between them.
    fn filled(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let mut at = 0;
        while at < buffer.len() {
            if self.by.is_some_and(|by| Instant::now() >= by) {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!(
                        "its answer wasn't whole within {} seconds",
                        self.whole.as_secs()
                    ),
                ));
            }
            match self.stream.read(&mut buffer[at..]) {
                Ok(0) => break,
                Ok(read) => at += read,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
        Ok(at)
    }

    /// The plain bytes of the next frame the accessory sends; none at its
    /// end of the connection.
    pub fn receive(&mut self) -> io::Result<Vec<u8>> {
        let cut = || {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the accessory stopped inside a frame",
            )
        };
        let mut length = [0; 2];
        match self.filled(&mut length)? {
            0 => return Ok(Vec::new()),
            2 => {}
            _ => return Err(cut()),
        }
        let size = usize::from(u16::from_le_bytes(length));
        if size > FRAME {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the accessory sent a frame longer than HAP allows",
            ));
        }
        let mut frame = vec![0; size + TAG];
        if self.filled(&mut frame)? < frame.len() {
            return Err(cut());
        }
        let plain =
            opened(&self.keys.read, counted(self.heard), &length, &frame).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "a frame from the accessory didn't open under the session's key",
                )
            })?;
        self.heard += 1;
        Ok(plain)
    }

    /// Asks `method` on `path` with a JSON `body`, if any, and answers the
    /// accessory's response.
    pub fn ask(&mut self, method: &str, path: &str, body: Option<&[u8]>) -> io::Result<Response> {
        let kind = body.map(|_| "application/hap+json");
        self.send(&http::request(method, path, kind, body.unwrap_or_default()))?;
        self.answer()
    }

    /// The accessory's answer to what was just sent, whole within
    /// `whole`, however its bytes trickle in.
    fn answer(&mut self) -> io::Result<Response> {
        let whole = self.whole;
        self.by = Some(Instant::now() + whole);
        let answer = http::response(|| self.receive(), whole);
        self.by = None;
        answer
    }

    /// The stream under the session, for a test to read what was sent.
    #[cfg(test)]
    pub fn into_stream(self) -> S {
        self.stream
    }
}

/// A pairing step inside the session, as removing a pairing is.
impl<S: Read + Write> Exchange for Session<S> {
    fn post(&mut self, path: &str, body: &[u8]) -> io::Result<Vec<u8>> {
        let request = http::request("POST", path, Some("application/pairing+tlv8"), body);
        self.send(&request)?;
        let response = self.answer()?;
        if response.status != 200 {
            return Err(io::Error::other(format!(
                "it answered {path} with HTTP {}",
                response.status
            )));
        }
        Ok(response.body)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::Cursor;

    use super::*;

    /// Session keys for a test, the command's side, which the command's
    /// own tests (`mod_tests.rs`) script an accessory against too.
    pub(crate) fn keys() -> Keys {
        Keys {
            write: [1; 32],
            read: [2; 32],
        }
    }

    /// The accessory's side: what it reads with the controller's write key
    /// and writes with its read key.
    pub(crate) fn mirrored() -> Keys {
        Keys {
            write: [2; 32],
            read: [1; 32],
        }
    }

    #[test]
    fn what_one_side_sends_the_other_receives_across_frames() {
        let long: Vec<u8> = (0..2500)
            .map(|at| u8::try_from(at % 256).expect("fits"))
            .collect();
        let mut ours = Session::new(Cursor::new(Vec::new()), keys());
        ours.send(&long).expect("sent");
        ours.send(b"after").expect("sent");
        let wire = ours.stream.into_inner();
        assert_eq!(
            wire.len(),
            2500 + 5 + 4 * (2 + TAG),
            "2500 bytes go in three frames and five in a fourth"
        );
        let mut theirs = Session::new(Cursor::new(wire), mirrored());
        let mut heard = Vec::new();
        for _ in 0..3 {
            heard.extend(theirs.receive().expect("a frame"));
        }
        assert_eq!(heard, long, "the three frames join to what was sent");
        assert_eq!(
            theirs.receive().expect("a frame"),
            b"after",
            "the fourth is its own"
        );
        assert_eq!(
            theirs.receive().expect("the end"),
            b"",
            "then the connection ends"
        );
    }

    /// An accessory that sends a byte a millisecond, each well inside any
    /// read's own wait, and takes whatever it's sent.
    struct Trickling(Cursor<Vec<u8>>);

    impl Read for Trickling {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            std::thread::sleep(Duration::from_millis(1));
            let end = buffer.len().min(1);
            self.0.read(&mut buffer[..end])
        }
    }

    impl Write for Trickling {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_frame_trickled_in_is_held_to_the_whole_answers_time() {
        // One full frame, which a byte a millisecond takes a second to
        // send: the answer's 20 ms is passed inside it.
        let mut accessory = Session::new(Cursor::new(Vec::new()), mirrored());
        accessory.send(&[b'a'; FRAME]).expect("sealed");
        let mut wire = accessory.stream;
        wire.set_position(0);
        let mut ours =
            Session::new(Trickling(wire), keys()).whole_within(Duration::from_millis(20));
        let began = Instant::now();
        let error = ours.ask("GET", "/accessories", None).expect_err("too slow");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut, "{error}");
        assert!(
            began.elapsed() < Duration::from_millis(500),
            "it gave up inside the frame, not after it: {:?}",
            began.elapsed()
        );
    }

    #[test]
    fn a_frame_cut_short_is_refused() {
        // Inside its body, and inside its length, where one byte alone
        // was once read as the connection's end.
        let whole = sent(b"heat to 21");
        for (cut, at) in [(whole.len() - 1, "its body"), (1, "its length")] {
            let mut theirs = Session::new(Cursor::new(whole[..cut].to_vec()), mirrored());
            let error = theirs.receive().expect_err("cut short");
            assert_eq!(
                (error.kind(), error.to_string()),
                (
                    io::ErrorKind::UnexpectedEof,
                    "the accessory stopped inside a frame".to_owned()
                ),
                "a frame cut inside {at}"
            );
        }
    }

    #[test]
    fn a_connection_ended_between_frames_is_its_end() {
        let mut theirs = Session::new(Cursor::new(Vec::new()), mirrored());
        assert_eq!(
            theirs.receive().expect("its end"),
            Vec::<u8>::new(),
            "an end between frames isn't said as one cut short"
        );
    }

    #[test]
    fn a_frame_out_of_its_turn_is_refused() {
        let mut ours = Session::new(Cursor::new(Vec::new()), keys());
        ours.send(b"one").expect("sent");
        ours.send(b"two").expect("sent");
        let wire = ours.stream.into_inner();
        // The second frame alone, read as if it were the first.
        let second = wire[2 + 3 + TAG..].to_vec();
        let mut theirs = Session::new(Cursor::new(second), mirrored());
        let error = theirs.receive().expect_err("out of turn");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
    }

    #[test]
    fn a_frame_longer_than_hap_allows_is_refused() {
        // Sealed as a frame would be, so only the bound refuses it.
        let length = 1025_u16.to_le_bytes();
        let mut wire = length.to_vec();
        wire.extend(sealed(&keys().write, counted(0), &length, &[0; 1025]).expect("it seals"));
        let mut theirs = Session::new(Cursor::new(wire), mirrored());
        let error = theirs.receive().expect_err("too long");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
        assert!(
            error.to_string().contains("longer than HAP allows"),
            "refused for its length: {error}"
        );
    }

    #[test]
    fn a_frame_is_laid_out_as_hap_says() {
        // Worked apart from ring, by Python's cryptography package: the
        // length, then ChaCha20-Poly1305 of "hello" under the key of ones,
        // the length as associated data, and the counted nonce.
        let mut ours = Session::new(Cursor::new(Vec::new()), keys());
        ours.send(b"hello").expect("sent");
        ours.send(b"hello").expect("sent");
        assert_eq!(
            crate::television::kept::hex(&ours.stream.into_inner()),
            "0500694221bd8147594c007a2d99cd1a12d9ed8c486bc9\
             0500255f477fe779846473c0c3a0b987a10548b8c91d21",
            "the first frame under nonce 0, the second under 1"
        );
    }

    fn sent(plain: &[u8]) -> Vec<u8> {
        let mut ours = Session::new(Cursor::new(Vec::new()), keys());
        ours.send(plain).expect("sent");
        ours.stream.into_inner()
    }

    #[test]
    fn a_tampered_frame_is_refused() {
        let mut wire = sent(b"heat to 21");
        wire[4] ^= 1;
        let mut theirs = Session::new(Cursor::new(wire), mirrored());
        let error = theirs.receive().expect_err("tampered");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
    }

    #[test]
    fn a_frame_read_under_the_other_ways_key_is_refused() {
        let mut theirs = Session::new(Cursor::new(sent(b"heat to 21")), keys());
        let error = theirs.receive().expect_err("the wrong key");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{error}");
    }
}
