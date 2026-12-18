//! What goes over the air to an Ultraloq lock and back: its frames, their
//! checksum, the cipher each 16-byte block is sealed with, and the replies
//! read out of them.
//!
//! A frame is `7f`, the length of what follows the length less its
//! checksum (two bytes, little-endian), the command, what the command
//! carries and a CRC-8 (Dallas/Maxim) over the command and what it
//! carries. Each 16 bytes of it, the last padded with zeros, is sealed on
//! its own by AES-128 under the key the exchange agreed (`curve`), the way
//! the lock's own app does it: CBC from a zero vector, one block at a time.

use aes::Aes128;
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};

/// What every frame opens with.
pub const START: u8 = 0x7f;

/// The asking account the owner's code belongs to: the lock's owner,
/// as every lock set up in the U home app knows it.
pub const OWNER: u32 = 0xF000_0000;

/// The asks net makes of a lock, by the byte the lock knows each by. A
/// reply carries its ask's byte with the top bit set, but for the login,
/// whose reply is `a0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Proves the owner's code; the turns below need it first.
    Login,
    /// Whether it's locked, the door, the battery, its mode and its sound.
    Status,
    /// How long it waits to lock by itself, and whether it does.
    AutoLock,
    /// Throws the bolt.
    Lock,
    /// Draws the bolt back.
    Unlock,
    /// Its log, newest first (history.rs).
    History,
    /// Sets how long it waits to lock by itself, or that it doesn't.
    SetAutoLock,
    /// Silences its beeps, or lets them sound.
    SetMuted,
}

impl Ask {
    /// The byte the lock knows the ask by.
    pub fn byte(self) -> u8 {
        match self {
            Ask::Login => 0x20,
            Ask::Status => 0x50,
            Ask::AutoLock => 0x5a,
            Ask::Lock => 0x56,
            Ask::Unlock => 0x55,
            Ask::History => 0x4f,
            Ask::SetAutoLock => 0x59,
            Ask::SetMuted => 0x54,
        }
    }

    /// The byte its reply carries.
    pub fn answered_by(self) -> u8 {
        match self {
            Ask::Login => 0xa0,
            other => other.byte() | 0x80,
        }
    }

    /// Whether the lock takes the ask only with the owner's code in it.
    fn proven(self) -> bool {
        matches!(self, Ask::Login | Ask::Lock | Ask::Unlock)
    }
}

/// An owner's code as the lock takes it: four to eight digits.
#[derive(Clone, PartialEq, Eq)]
pub struct Code(String);

impl Code {
    /// The code typed, or `None` where it isn't four to eight digits.
    pub fn new(typed: &str) -> Option<Code> {
        let digits = typed.trim();
        let fits = (4..=8).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit());
        fits.then(|| Code(digits.to_owned()))
    }

    /// The code as kept: its digits.
    pub fn digits(&self) -> &str {
        &self.0
    }

    /// The four bytes the code goes as: its number, little-endian, with
    /// how many digits it has in the top four bits, so `0123` and `123`
    /// differ.
    fn bytes(&self) -> [u8; 4] {
        let number: u32 = self.0.parse().unwrap_or(0);
        let mut bytes = number.to_le_bytes();
        let digits = u8::try_from(self.0.len()).unwrap_or(0);
        bytes[3] |= digits << 4;
        bytes
    }
}

impl std::fmt::Debug for Code {
    // A code is never written out, even by a test's failure.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Code(..)")
    }
}

/// The frame for `ask`, carrying the owner's account and code where the
/// lock wants them.
pub fn frame(ask: Ask, code: &Code) -> Vec<u8> {
    frame_carrying(ask, code, &[])
}

/// The frame for `ask` carrying `carried` after the owner's account and
/// code, where the lock wants them: a setting's value, or what of its log
/// is asked.
pub fn frame_carrying(ask: Ask, code: &Code, carried: &[u8]) -> Vec<u8> {
    let mut body = vec![ask.byte()];
    if ask.proven() {
        body.extend_from_slice(&OWNER.to_le_bytes());
        body.extend_from_slice(&code.bytes());
    }
    body.extend_from_slice(carried);
    let length = u16::try_from(body.len() + 1).unwrap_or(u16::MAX);
    let mut frame = vec![START];
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(&body);
    frame.push(crc(&body));
    frame
}

/// CRC-8 as Dallas/Maxim reckon it: polynomial 0x31 reflected, from zero.
pub fn crc(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |sum, byte| {
        (0..8).fold(sum ^ byte, |c, _| {
            if c & 1 == 1 { (c >> 1) ^ 0x8c } else { c >> 1 }
        })
    })
}

/// `frame` sealed for the air under `key`, each 16 bytes on its own.
pub fn seal(key: &[u8; 16], frame: &[u8]) -> Vec<u8> {
    let cipher = Aes128::new(key.into());
    let mut sealed = Vec::with_capacity(frame.len().div_ceil(16) * 16);
    for chunk in frame.chunks(16) {
        let mut block = [0u8; 16];
        block[..chunk.len()].copy_from_slice(chunk);
        let mut block = block.into();
        cipher.encrypt_block(&mut block);
        sealed.extend_from_slice(&block);
    }
    sealed
}

/// What came over the air opened under `key`, block by block. Bytes past
/// the last whole block are left out, since the lock sends none.
pub fn open(key: &[u8; 16], sealed: &[u8]) -> Vec<u8> {
    let cipher = Aes128::new(key.into());
    let mut opened = Vec::with_capacity(sealed.len());
    for chunk in sealed.as_chunks::<16>().0 {
        let mut block = aes::Block::from(*chunk);
        cipher.decrypt_block(&mut block);
        opened.extend_from_slice(&block);
    }
    opened
}

/// A reply put together from what the lock sent, one opened notice at a
/// time.
#[derive(Debug, Default)]
pub struct Reply {
    bytes: Vec<u8>,
}

/// Why a whole reply can't be read.
#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    /// It answers another ask than the one made.
    Other(u8),
    /// Its checksum isn't its bytes'.
    Garbled,
    /// The lock said no: the code is wrong, or it can't now.
    Refused(u8),
    /// It's too short for what it answers.
    Short,
}

impl Reply {
    /// Adds an opened notice. One that doesn't open a frame, before any
    /// has, is dropped, as the lock's own app drops it.
    pub fn take(&mut self, opened: &[u8]) {
        if !self.bytes.is_empty() || opened.first() == Some(&START) {
            self.bytes.extend_from_slice(opened);
        }
    }

    /// The whole frame's length, once its length has come.
    fn length(&self) -> Option<usize> {
        let length = self.bytes.get(1..3)?;
        Some(usize::from(u16::from_le_bytes([length[0], length[1]])) + 3)
    }

    /// Whether the whole frame has come.
    pub fn whole(&self) -> bool {
        self.length()
            .is_some_and(|length| self.bytes.len() >= length)
    }

    /// What the reply to `ask` carries past its status byte, once it's
    /// whole, its checksum holds and the lock said yes.
    pub fn carried(&self, ask: Ask) -> Result<&[u8], Unread> {
        let length = self
            .length()
            .filter(|_| self.whole())
            .ok_or(Unread::Short)?;
        let body = &self.bytes[3..length - 1];
        if crc(body) != self.bytes[length - 1] {
            return Err(Unread::Garbled);
        }
        let (&answers, rest) = body.split_first().ok_or(Unread::Short)?;
        if answers != ask.answered_by() {
            return Err(Unread::Other(answers));
        }
        match rest.split_first() {
            Some((0, carried)) => Ok(carried),
            Some((&status, _)) => Err(Unread::Refused(status)),
            None => Err(Unread::Short),
        }
    }
}

/// Where the bolt is, by the lock's own word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bolt {
    Unlocked,
    Locked,
    /// It tried to move and couldn't.
    Jammed,
    /// A byte it hasn't said before.
    Other(u8),
}

/// How full its batteries are, in the four steps it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Battery {
    Critical,
    Low,
    Medium,
    High,
    Other(u8),
}

/// How it locks: as usual, held open, or refusing everyone but the owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Normal,
    /// It stays unlocked, whatever auto-lock says.
    Passage,
    /// It opens for nobody's code but the owner's.
    Lockout,
    Other(u8),
}

/// What a status reply says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub bolt: Bolt,
    pub battery: Option<Battery>,
    pub mode: Option<Mode>,
    pub muted: Option<bool>,
}

/// Reads what a status reply carries: the bolt, the door's sensor (which
/// a lock without one says nothing of), the battery, the mode and whether
/// it's silenced, the last three left out by some firmware.
pub fn status(carried: &[u8]) -> Result<Status, Unread> {
    let (&bolt, rest) = carried.split_first().ok_or(Unread::Short)?;
    let after_door = rest.get(1..).unwrap_or_default();
    Ok(Status {
        bolt: match bolt {
            1 => Bolt::Unlocked,
            2 => Bolt::Locked,
            3 => Bolt::Jammed,
            other => Bolt::Other(other),
        },
        battery: after_door.first().map(|&level| match level {
            0 => Battery::Critical,
            1 => Battery::Low,
            2 => Battery::Medium,
            3 => Battery::High,
            other => Battery::Other(other),
        }),
        mode: after_door.get(1).map(|&mode| match mode {
            0 => Mode::Normal,
            1 => Mode::Passage,
            2 => Mode::Lockout,
            other => Mode::Other(other),
        }),
        muted: after_door.get(2).map(|&muted| muted != 0),
    })
}

/// Reads an auto-lock reply: how many seconds it waits before locking by
/// itself, or `None` where it doesn't.
pub fn auto_lock(carried: &[u8]) -> Result<Option<u16>, Unread> {
    let seconds = carried.get(..2).ok_or(Unread::Short)?;
    let seconds = u16::from_le_bytes([seconds[0], seconds[1]]);
    Ok((seconds != 0).then_some(seconds))
}

/// What an auto-lock set carries: the seconds it waits, then whether it
/// counts from the bolt rather than a door sensor, which a U-Bolt hasn't;
/// all nought where it doesn't lock by itself.
pub fn auto_lock_set(seconds: Option<u16>) -> [u8; 3] {
    match seconds.filter(|seconds| *seconds != 0) {
        Some(seconds) => {
            let [low, high] = seconds.to_le_bytes();
            [low, high, 1]
        }
        None => [0; 3],
    }
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
