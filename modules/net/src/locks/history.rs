//! A lock's log, read over the air: each time its bolt was asked to move,
//! by whom and how, and each time it moved by hand or by itself, newest
//! first. The lock keeps its own log, so this reads what happened while
//! nothing of net's was listening, as the door opened by hand.
//!
//! The ask carries where to start, `ffffffff` for the newest, a mask
//! of `ff 00` taking every kind of entry, and how many to send. The lock
//! answers each entry in a frame of its own, 24 bytes padded to a block,
//! `cf`, a status, how many were asked, which this is (from one), when by
//! its own clock, what happened, how, and who; or one frame of status 5
//! where its log ends first. It's read only: nothing in the log is cleared.

use serde::Serialize;

use super::wire::{START, Unread, crc};

/// What a history reply's frames open with past their length.
const ANSWERED: u8 = 0xcf;

/// The status of the frame that says the log ended before what was asked.
const ENDED: u8 = 5;

/// How long each entry's frame is.
const ENTRY: usize = 24;

/// The most entries one ask of the log is answered with: past it, the
/// lock sends a page and waits to be asked for the next by a cursor, so
/// an ask for more is taken as one for this many.
pub const PAGE: u32 = 10;

/// How many entries a read asks for: one page, the newest.
pub const ASKED: u32 = PAGE;

/// The owner's account, as the log names who asked.
const OWNER: u32 = super::wire::OWNER;

/// What a log read carries: from the newest, every kind of entry, `asked`
/// of them.
#[must_use]
pub fn asking(asked: u32) -> Vec<u8> {
    let mut carried = vec![0xff; 4];
    carried.extend_from_slice(&[0xff, 0x00]);
    carried.extend_from_slice(&asked.min(PAGE).to_le_bytes());
    carried
}

/// One entry of the log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// When, by the lock's own clock, which keeps its place's time and
    /// says no zone: `2026-12-17T23:19:45`. None where it isn't a time.
    pub at: Option<String>,
    /// What happened, in a few words: `unlocked`, `lock refused`.
    pub what: String,
    /// How it was asked or moved: `code`, `fingerprint`, `bluetooth`,
    /// `by hand` or `by itself`, where the entry says.
    pub how: Option<&'static str>,
    /// Who asked it: `owner`, or a user by the lock's number, where the
    /// entry says.
    pub who: Option<String>,
}

/// A log read put together from what the lock sent, one opened notice at
/// a time.
#[derive(Debug)]
pub struct Log {
    asked: u32,
    bytes: Vec<u8>,
    pub entries: Vec<Entry>,
    ended: bool,
}

impl Log {
    #[must_use]
    pub fn new(asked: u32) -> Log {
        Log {
            asked: asked.min(PAGE),
            bytes: Vec::new(),
            entries: Vec::new(),
            ended: false,
        }
    }

    /// Whether every entry asked for has come, or the log said it ended.
    #[must_use]
    pub fn whole(&self) -> bool {
        self.ended
    }

    /// Takes an opened notice, reading each whole frame in what has come.
    ///
    /// # Errors
    ///
    /// A frame whose checksum fails, that the lock refused, or that isn't
    /// the next entry.
    pub fn take(&mut self, opened: &[u8]) -> Result<(), Unread> {
        self.bytes.extend_from_slice(opened);
        while !self.ended {
            // Each frame is padded with noughts to a block's end.
            let start = self.bytes.iter().position(|byte| *byte != 0);
            self.bytes.drain(..start.unwrap_or(self.bytes.len()));
            if self.bytes.first().is_some_and(|first| *first != START) {
                return Err(Unread::Garbled);
            }
            let Some(length) = self.bytes.get(1..3) else {
                return Ok(());
            };
            let length = usize::from(u16::from_le_bytes([length[0], length[1]])) + 3;
            if self.bytes.len() < length {
                return Ok(());
            }
            let frame: Vec<u8> = self.bytes.drain(..length).collect();
            self.read(&frame)?;
        }
        Ok(())
    }

    /// Reads one whole frame.
    fn read(&mut self, frame: &[u8]) -> Result<(), Unread> {
        let last = frame.len() - 1;
        if frame.len() < 6 || crc(&frame[3..last]) != frame[last] {
            return Err(Unread::Garbled);
        }
        // A notice of the bolt's own can come between, unasked.
        if frame[3] != ANSWERED {
            return Ok(());
        }
        match frame[4] {
            ENDED => {
                self.ended = true;
                return Ok(());
            }
            0 => {}
            status => return Err(Unread::Refused(status)),
        }
        if frame.len() != ENTRY {
            return Err(Unread::Short);
        }
        let field = |at: usize| {
            u32::from_le_bytes([frame[at], frame[at + 1], frame[at + 2], frame[at + 3]])
        };
        let number = usize::try_from(field(9)).unwrap_or(usize::MAX);
        if field(5) != self.asked || number != self.entries.len() + 1 {
            return Err(Unread::Other(ANSWERED));
        }
        self.entries
            .push(entry(field(13), frame[17], frame[18], field(19)));
        self.ended = number == usize::try_from(self.asked).unwrap_or(usize::MAX);
        Ok(())
    }
}

/// An entry from its time, what happened, its source and its argument.
fn entry(time: u32, event: u8, source: u8, argument: u32) -> Entry {
    let asked = (0x21..=0x25).contains(&event);
    let how = match (event, source) {
        (0x26, 6) => Some("by itself"),
        (0x26 | 0x27, 7) => Some("by hand"),
        // The lockout's refusal names its source without the top bit.
        _ if asked => match source | 0x80 {
            0x80 => Some("code"),
            0x81 => Some("fingerprint"),
            0x83 => Some("bluetooth"),
            _ => None,
        },
        _ => None,
    };
    let what = match event {
        0x21 => "unlock allowed".to_owned(),
        0x22 => "unlock refused".to_owned(),
        0x23 => "lock allowed".to_owned(),
        0x24 => "lock refused".to_owned(),
        0x25 => "unlock refused, owner only".to_owned(),
        0x26 => "locked".to_owned(),
        0x27 => "unlocked".to_owned(),
        0x10 if source == 0x0e => "set to owner only".to_owned(),
        other => format!("entry {other:#04x}"),
    };
    let who = match argument {
        _ if !asked || event == 0x25 => None,
        u32::MAX => None,
        OWNER => Some("owner".to_owned()),
        user => Some(format!("user {user}")),
    };
    Entry {
        at: clock(time),
        what,
        how,
        who,
    }
}

/// A time as the lock packs it, its year past 2000 in the top six bits,
/// then month, day, hour, minute and second, said as its clock says it.
fn clock(packed: u32) -> Option<String> {
    let part = |shift: u32, bits: u32| (packed >> shift) & ((1 << bits) - 1);
    let (year, month, day) = (part(26, 6) + 2000, part(22, 4), part(17, 5));
    let (hour, minute, second) = (part(12, 5), part(6, 6), part(0, 6));
    let fits = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60;
    fits.then(|| format!("{year}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}"))
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
