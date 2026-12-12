//! A value that is handed on and never said: a secret the person
//! released for one command, on its way from the login that holds it
//! to the machine that runs that command.
//!
//! [`Hidden`] holds the bytes in memory and nowhere else. It has no
//! `Display`, and its `Debug` says `hidden` and nothing more, so no
//! line of a log, no refusal, no debug print and no panic that says
//! a request, a frame or an answer can say the value, its length or
//! anything of it. On the wire it is base64 inside the one JSON line
//! that carries it. Its `Clone` shares the one buffer and copies no
//! byte, since the requests and frames that hold it are cloned as
//! they are handed on. The buffer is overwritten as the last holder
//! lets it go.
//!
//! What the overwriting reaches, and what it doesn't. It reaches the
//! bytes this type holds, and each line a place of this program
//! writes or reads the value through where that place overwrites
//! the line after use ([`scrub`], [`scrub_text`]). `unsafe` is
//! denied in this crate, so it is a plain fill that the optimiser
//! is told not to drop ([`std::hint::black_box`]), no more. It
//! doesn't reach the kernel's pipe and socket buffers, ssh's own
//! memory, the inner buffer of a buffered reader, which holds a
//! line's last bytes until later lines overwrite them, what the
//! JSON parser keeps while it reads a line, a machine that swaps, or
//! a core that is dumped. What it gives: a value that stays in
//! memory, is said nowhere, and isn't kept by this program past its
//! handing on; never a promise that no byte of it lingers.

use std::fmt;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Overwrites `bytes` with nothing, and tells the optimiser they are
/// read after, so the fill isn't dropped as a write nothing reads.
pub fn scrub(bytes: &mut [u8]) {
    bytes.fill(0);
    std::hint::black_box(&*bytes);
}

/// Overwrites what `text` held, as [`scrub`] does, and lets it go.
pub fn scrub_text(text: String) {
    let mut bytes = text.into_bytes();
    scrub(&mut bytes);
}

/// The bytes themselves, overwritten as they are let go.
struct Bytes(Vec<u8>);

impl Drop for Bytes {
    fn drop(&mut self) {
        scrub(&mut self.0);
    }
}

/// A value held in memory and never said (the module's own words say
/// what that reaches).
#[derive(Clone)]
pub struct Hidden(Arc<Bytes>);

impl Hidden {
    /// The value `bytes` are, held from here on by this alone.
    #[must_use]
    pub fn of(bytes: Vec<u8>) -> Self {
        Self(Arc::new(Bytes(bytes)))
    }

    /// How many bytes it holds, for a bound to be judged by; never
    /// for a line to say.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.0.len()
    }

    /// Whether it holds no byte.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.0.is_empty()
    }

    /// The bytes, for the one place that hands them on: named so
    /// that each such place is found by its name.
    #[must_use]
    pub fn reveal(&self) -> &[u8] {
        &self.0.0
    }
}

impl fmt::Debug for Hidden {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("hidden")
    }
}

impl PartialEq for Hidden {
    fn eq(&self, other: &Self) -> bool {
        self.0.0 == other.0.0
    }
}

impl Eq for Hidden {}

impl Serialize for Hidden {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let text = STANDARD.encode(self.reveal());
        let said = serializer.serialize_str(&text);
        scrub_text(text);
        said
    }
}

impl<'de> Deserialize<'de> for Hidden {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(Read)
    }
}

/// Reads a [`Hidden`] off the text that carries it, straight into
/// its own buffer. What it refuses it refuses in fixed words: an
/// error that quoted the text, or said where it stopped reading,
/// would say some of the value.
struct Read;

impl serde::de::Visitor<'_> for Read {
    type Value = Hidden;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a hidden value")
    }

    fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Hidden, E> {
        let mut bytes = vec![0; text.len()];
        if let Ok(len) = STANDARD.decode_slice(text, &mut bytes) {
            bytes.truncate(len);
            Ok(Hidden::of(bytes))
        } else {
            scrub(&mut bytes);
            Err(E::custom("a hidden value that doesn't read"))
        }
    }
}
