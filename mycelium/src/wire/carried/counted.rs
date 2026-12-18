//! What the node of the machine a carried session landed on counted
//! of the scratch laid there, outside every fence, handed with its
//! ask that the scratch left be taken.
//!
//! The arrival file handed with that ask is the session's word: a
//! fenced command of its hypha writes it. What is here is the
//! node's: it heard its own run of `pi-carry`, as the sessions'
//! account in no fence, say what stands laid of each part the
//! scratch crossed in. So it lies beside the arrival and never in
//! it, and the machine left holds each part's count against its
//! own copy of that part. The node that hands it judges nothing of
//! it but its shape and its bounds.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a landing's node counted of the scratch its session's carry
/// laid: which carry, and each part that carry crossed in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FromCounted {
    /// When the carry's done file says it was written, by which the
    /// machine left knows which carry of the session was counted.
    pub carry: String,
    /// Each part that carry's done file names, in its order.
    pub parts: Vec<CountedPart>,
}

/// One part of a scratch as it stands laid where its session
/// landed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountedPart {
    /// The part's file name, as the done file gives it.
    pub file: String,
    /// How many of its entries stand laid.
    pub entries: u64,
    /// The bytes of the files among them.
    pub bytes: u64,
    /// The SHA-256 over what stands of it, as 64 small hexadecimal
    /// characters: of each entry its path, kind and size.
    pub sha256: String,
}

impl FromCounted {
    /// The most parts one may name.
    pub const PARTS_MOST: usize = 512;

    /// The most bytes a part's file name may be.
    pub const FILE_MOST: usize = 255;

    /// The most bytes the carry's time may be.
    pub const CARRY_MOST: usize = 64;

    /// How long a part's sum is.
    pub const SUM_LONG: usize = 64;

    /// The most bytes one may be as it is written: as many as the
    /// arrival it lies beside, so an ask that hands both is twice
    /// that at the most.
    pub const WRITTEN_MOST: usize = 256 * 1024;

    /// Which bound this passes, in words for a log, or nothing
    /// where it is within each: a carry's time and no more than
    /// [`Self::CARRY_MOST`] bytes of it, at least one part and no
    /// more than [`Self::PARTS_MOST`], and of each part a file
    /// name of no more than [`Self::FILE_MOST`] bytes that is one
    /// plain name, and a sum of [`Self::SUM_LONG`] small
    /// hexadecimal characters, and the whole no more than
    /// [`Self::WRITTEN_MOST`] bytes as it is written.
    #[must_use]
    pub fn past(&self) -> Option<&'static str> {
        let sum = |sum: &str| {
            sum.len() == Self::SUM_LONG
                && sum.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        };
        let named = |file: &str| {
            file.len() <= Self::FILE_MOST
                && std::path::Path::new(file).file_name() == Some(file.as_ref())
                && !file.chars().any(char::is_control)
        };
        if self.carry.is_empty() || self.carry.len() > Self::CARRY_MOST {
            Some("it names no carry, or one by more bytes than a time is written in")
        } else if self.parts.is_empty() {
            Some("it names no part")
        } else if self.parts.len() > Self::PARTS_MOST {
            Some("it names more parts than an ask hands")
        } else if !self.parts.iter().all(|part| named(&part.file)) {
            Some("a part's file is no plain name, or a longer one than a file takes")
        } else if !self.parts.iter().all(|part| sum(&part.sha256)) {
            Some("a part's sum is no SHA-256 as it is written")
        } else if serde_json::to_vec(self).map_or(true, |said| said.len() > Self::WRITTEN_MOST) {
            Some("it is written in more bytes than an ask hands")
        } else {
            None
        }
    }

    /// What `word` says, where it reads as one within its bounds
    /// ([`Self::past`]): a frame says it as a word of any shape, so
    /// that one misshapen costs its ask the count and nothing else.
    #[must_use]
    pub fn read(word: Value) -> Option<Self> {
        let counted: Self = serde_json::from_value(word).ok()?;
        counted.past().is_none().then_some(counted)
    }
}
