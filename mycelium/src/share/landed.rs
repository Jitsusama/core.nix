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
//!
//! A copy that landed before any of this was kept is held as changed
//! here, under the hash of its bytes marked whole. Its bytes are
//! still the text as it landed, so the hash the other end holds it
//! under tells which of its places landed by name: the one way of
//! reading them that hashes to it ([`Landed::held_as`]).

use std::collections::BTreeSet;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::disk::{HOME, find, is_name_byte, portable};
use super::ledger::part::Part;
use super::ledger::stretches::Stretches;
use super::tree::{Place, Quest, Shared, content};

/// How many places a file may land naming for what it landed as to
/// be kept: each is a number in the quest's ledger, written whole at
/// every keeping, and whoever writes the text picks how many it
/// names. A text naming more is read as any text is.
pub const NAMED_MOST: usize = 256;

/// How many places under the home folder a file held here may hold
/// for it to be weighed as another end's text as it landed
/// ([`Landed::held_as`]): each way of reading some of them as
/// written by name is one hashing of the file, 255 ways for eight.
pub const WEIGHED_PLACES: usize = 8;

/// How many bytes are hashed at most to weigh one file, its length
/// times the ways its places may be read, and at most over all the
/// files weighed as one `Holds` is heard.
pub const WEIGHED_BYTES: usize = 64 << 20;

/// What a file held here under another hash than another end holds
/// it under weighs as, against that end's hash ([`Landed::held_as`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Weighed {
    /// That end's text as it landed here, and what it landed as.
    Landed(Landed),
    /// Not that text by any way of reading its places, this many.
    Apart(usize),
    /// Not weighed: it holds more places than [`WEIGHED_PLACES`], or
    /// reading them each way would hash more than [`WEIGHED_BYTES`].
    Past,
    /// It names no place under the home folder, so it reads one way.
    Plain,
    /// Not weighed yet: its ways would hash more than is left to hash
    /// for the `Holds` it was heard in.
    Later,
}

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
        // Nearly every text: where the home folder's name stands
        // nowhere in what crossed, no place under it crossed by name.
        if home.is_empty() || find(body, home).is_none() {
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
        // One past the most is kept, so a text naming more is told
        // from one naming just that many.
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

    /// What `bytes`, a file as it stands under `home` and is held
    /// there under another hash, weighs as against `hash`, the one
    /// another end holds it under: that end's text as it landed, where
    /// one way of reading some of the places in `bytes` under `home`
    /// as written by name hashes to `hash` and lands as `bytes` again
    /// ([`Self::of`]), so the bytes prove it and nothing is taken on
    /// the other end's word but which text to look for. Each way is
    /// one hashing of the file, so a file of more than
    /// [`WEIGHED_PLACES`] places, or more than [`WEIGHED_BYTES`] to
    /// hash over all its ways, is not weighed. Answered with the
    /// bytes its ways hash: where those are more than `most` nothing
    /// is hashed, and it is weighed another time ([`Weighed::Later`]).
    #[must_use]
    pub fn held_as(bytes: &[u8], home: &Path, hash: &str, most: usize) -> (Weighed, usize) {
        let folder = home.as_os_str().as_bytes();
        if folder.is_empty() || find(bytes, folder).is_none() {
            return (Weighed::Plain, 0);
        }
        let mut places = Vec::new();
        let _ = marking(bytes, folder, |at| {
            if places.len() <= WEIGHED_PLACES {
                places.push(at);
            }
            true
        });
        if places.is_empty() {
            return (Weighed::Plain, 0);
        }
        let ways = 1_usize << places.len().min(WEIGHED_PLACES);
        let hashed = bytes.len().saturating_mul(ways);
        if places.len() > WEIGHED_PLACES || hashed > WEIGHED_BYTES {
            return (Weighed::Past, 0);
        }
        if hashed > most {
            return (Weighed::Later, 0);
        }
        let stands = content(bytes).hash;
        // The way that names none is the hash it is held under here.
        for way in 1..ways {
            let named = places.iter().enumerate();
            let named = named.filter(|(nth, _)| (way >> nth) & 1 == 1);
            let tried = Self {
                hash: stands.clone(),
                named: named.map(|(_, at)| *at).collect(),
            };
            let crossed = tried.marked(bytes, folder);
            if content(&crossed).hash == hash && Self::of(&crossed, home).as_ref() == Some(&tried) {
                return (Weighed::Landed(tried), hashed);
            }
        }
        (Weighed::Apart(ways - 1), hashed)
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
    pub fn landing(self, landed: Part<Stretches<Landed>>) -> Self {
        Self { landed, ..self }
    }

    /// What `body`, as it crossed, lands as in file `shared` of this
    /// quest ([`Landed::of`]): none for a file that crosses as it is.
    #[must_use]
    pub fn lands_as(&self, shared: &Shared, body: &[u8]) -> Option<Landed> {
        let record = shared.place == Place::Record && super::disk::translates(shared);
        record.then(|| Landed::of(body, &self.home)).flatten()
    }

    /// What file `shared` landed as, where it stands on this disk as
    /// `crossed` lands ([`Landed::of`]): none for any other bytes,
    /// for a text that names no place under the home folder, which
    /// is known with the file unread, and for a file longer than
    /// [`WEIGHED_BYTES`], which is not read either.
    #[must_use]
    pub fn stands_as(&self, shared: &Shared, crossed: &[u8]) -> Option<Landed> {
        let record = shared.place == Place::Record && super::disk::translates(shared);
        let landed = record.then(|| Landed::of(crossed, &self.home)).flatten()?;
        let path = self.unlinked(shared).ok().flatten()?;
        let short = std::fs::metadata(&path).ok()?.len() <= WEIGHED_BYTES as u64;
        let bytes = short.then(|| std::fs::read(path).ok()).flatten()?;
        (landed.hash == content(&bytes).hash).then_some(landed)
    }

    /// What file `shared`, as it stands on this disk, weighs as
    /// against `hash`, the one another end holds it under, with the
    /// bytes hashed for it ([`Landed::held_as`]): plain for a file
    /// that crosses as it is, past the bound for one longer than
    /// [`WEIGHED_BYTES`], which is not read, and none for one that
    /// can't be read now.
    #[must_use]
    pub fn held_as(&self, shared: &Shared, hash: &str, most: usize) -> Option<(Weighed, usize)> {
        if shared.place != Place::Record || !super::disk::translates(shared) {
            return Some((Weighed::Plain, 0));
        }
        let path = self.unlinked(shared).ok().flatten()?;
        let long = std::fs::metadata(&path).ok()?.len() > WEIGHED_BYTES as u64;
        if long {
            return Some((Weighed::Past, 0));
        }
        let bytes = std::fs::read(path).ok()?;
        Some(Landed::held_as(&bytes, &self.home, hash, most))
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
