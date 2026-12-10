//! What a record's text landed as, where marking it again wouldn't
//! read back what crossed.
//!
//! A record's text crosses with its sender's home folder as a mark,
//! and lands with the mark written as the taker's own
//! ([`super::disk`]). A text may also name a place under the taker's
//! home folder as its sender wrote it: that lands as it is, beside the
//! places that crossed marked, and on the taker's disk the two read
//! alike. Marked again there, such a text is one that never crossed:
//! a taker that hashed it so held it as its own change, and one that
//! sent it on sent a text nobody wrote. So the taker keeps which
//! places of such a file landed by name, with the hash of its bytes
//! as they landed, and reads the file as it crossed for as long as
//! those bytes stand.

use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::disk::{HOME, find, is_name_byte, portable};
use super::tree::{Place, Quest, Shared, content};

/// How many places a file may land naming for what it landed as to
/// be kept: each is a number in the quest's ledger, written whole at
/// every keeping, and whoever writes the text picks how many it
/// names. A text naming more is read as any text is.
pub const NAMED_MOST: usize = 256;

/// What a file landed as on this disk, where it names a place under
/// this account's home folder that crossed by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landed {
    /// The hash of its bytes as they landed.
    pub hash: String,
    /// Where in those bytes each place under the home folder stands
    /// that crossed by name, and so is marked by no reading of them,
    /// rising, and [`NAMED_MOST`] at most.
    pub named: Vec<usize>,
}

impl Landed {
    /// What `body`, as it crossed, lands as under `home`
    /// ([`super::disk::local`]): none where it names no place under
    /// `home` by name, as nearly every text, or more than
    /// [`NAMED_MOST`], and none where the bytes it lands as, marked
    /// again but for the places found named, wouldn't read `body`
    /// back, so nothing is kept that can't give back what crossed.
    #[must_use]
    pub fn of(body: &[u8], home: &Path) -> Option<Self> {
        let home = home.as_os_str().as_bytes();
        if home.is_empty() {
            return None;
        }
        let mut written = Vec::with_capacity(body.len());
        let mut marked = BTreeSet::new();
        let mut rest = body;
        while let Some(at) = find(rest, HOME) {
            written.extend_from_slice(&rest[..at]);
            marked.insert(written.len());
            written.extend_from_slice(home);
            rest = &rest[at + HOME.len()..];
        }
        written.extend_from_slice(rest);
        let mut named = Vec::new();
        let _ = marking(&written, home, |at| {
            if !marked.contains(&at) && named.len() <= NAMED_MOST {
                named.push(at);
            }
            true
        });
        if named.is_empty() || named.len() > NAMED_MOST {
            return None;
        }
        let landed = Self {
            hash: content(&written).hash,
            named,
        };
        let reads_back = landed.marked(&written, home) == body;
        reads_back.then_some(landed)
    }

    /// `bytes` as they crossed, where they are the bytes that landed:
    /// each place under `home` marked but those that crossed by name.
    /// None for any other bytes, which are read as any text is, and
    /// under a home folder with no name, where no place is.
    #[must_use]
    pub fn crossed(&self, bytes: &[u8], home: &Path) -> Option<Vec<u8>> {
        let home = home.as_os_str().as_bytes();
        let stands = !home.is_empty() && content(bytes).hash == self.hash;
        stands.then(|| self.marked(bytes, home))
    }

    /// `bytes` with each place under `home` marked but those named:
    /// one pass, the places named walked beside the places found,
    /// both rising, and each one named a place found, as in the
    /// bytes that landed.
    fn marked(&self, bytes: &[u8], home: &[u8]) -> Vec<u8> {
        let mut named = self.named.iter().copied().peekable();
        marking(bytes, home, |at| named.next_if_eq(&at).is_none())
    }
}

/// `bytes` with each place under `home`, the whole folder's name and
/// no longer one that begins with it, written as the mark where
/// `marks` says so of where it stands, and as it is elsewhere. Asked
/// of each place in turn, first to last; `home` holds a name.
pub(super) fn marking(bytes: &[u8], home: &[u8], mut marks: impl FnMut(usize) -> bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let (mut rest, mut read) = (bytes, 0);
    while let Some(at) = find(rest, home) {
        let after = rest.get(at + home.len()).copied();
        out.extend_from_slice(&rest[..at]);
        let place = after.is_none_or(|byte| !is_name_byte(byte));
        if place && marks(read + at) {
            out.extend_from_slice(HOME);
        } else {
            out.extend_from_slice(home);
        }
        read += at + home.len();
        rest = &rest[at + home.len()..];
    }
    out.extend_from_slice(rest);
    out
}

impl Quest {
    /// The same quest, reading each file of its record that `landed`
    /// names as it crossed, while it stands as it landed.
    #[must_use]
    pub fn landing(self, landed: BTreeMap<String, Landed>) -> Self {
        Self { landed, ..self }
    }

    /// What `body`, as it crossed, lands as in file `shared` of this
    /// quest ([`Landed::of`]): none for a file that crosses as it is.
    #[must_use]
    pub fn lands_as(&self, shared: &Shared, body: &[u8]) -> Option<Landed> {
        let record = shared.place == Place::Record && super::disk::translates(shared);
        record.then(|| Landed::of(body, &self.home)).flatten()
    }

    /// `bytes`, what file `shared` of the record holds on this disk,
    /// as they cross: as they crossed where they stand as they landed
    /// ([`Landed::crossed`]), and with each place under the home
    /// folder marked otherwise.
    pub(super) fn as_it_crosses(&self, shared: &Shared, bytes: &[u8]) -> Vec<u8> {
        let landed = self.landed.get(&shared.path);
        landed
            .and_then(|landed| landed.crossed(bytes, &self.home))
            .unwrap_or_else(|| portable(bytes, &self.home))
    }
}
