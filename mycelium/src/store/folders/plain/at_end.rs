//! An object's words laid at the end of the file that holds it, and
//! read however a writer left them.
//!
//! A file written whole for each word more costs its length each
//! time. So a word is laid at the end of the file that stands, over
//! its closing brace and in one write: what parts it from the entry
//! before, a line's end, the word under its name, and the brace
//! again ([`AtEnd`]). The file is one object, and what a word more
//! writes is its own bytes, whatever the file holds. Nothing is
//! taken out of a file in place: a name said twice stands twice, and
//! its reader takes each in the order they lie.
//!
//! A write in place is no rename, so a file may be found torn: cut
//! short, by a reader in the instant of the write and by every
//! reader after a writer that died in it, or as long as it was to
//! be and ending in bytes that are no words, after a machine that
//! reset in it. Each word laid in place begins a line of its own,
//! so the tear is in the last line, and a reader is handed each
//! entry whole before the first fault of an object that opened
//! ([`read`]).
//!
//! Two files are kept so: a machine's sessions gone
//! ([`super::super::gone`]), which many writers lay into by turns,
//! and what moved in the claims ([`super::super::together`]), which
//! one does.

use std::fs;
use std::io;
use std::marker::PhantomData;
use std::os::unix::fs::FileExt as _;

use serde::Deserialize;
use serde::de::{MapAccess, Visitor};

/// How the words of a file end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::store::folders) enum Ends {
    /// As one object, closed.
    Closed,
    /// In a fault, once an object opened: short of its close, as a
    /// writer that died laying a word leaves it, or in words that
    /// are none.
    Torn,
    /// In words that open no object.
    Otherwise,
}

/// Hands each entry of an object on as it is read, so those read
/// before a fault in the object's words are had: none until an
/// object opens.
struct Each<'a, T, F> {
    /// What takes each entry.
    takes: F,
    /// Whether an object opened.
    opened: &'a mut bool,
    of: PhantomData<fn() -> T>,
}

impl<'de, T: Deserialize<'de>, F: FnMut(String, T)> Visitor<'de> for Each<'_, T, F> {
    type Value = ();

    fn expecting(&self, says: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        says.write_str("an object of words, by their names")
    }

    fn visit_map<A: MapAccess<'de>>(mut self, mut said: A) -> Result<(), A::Error> {
        *self.opened = true;
        while let Some((name, one)) = said.next_entry::<String, T>()? {
            (self.takes)(name, one);
        }
        Ok(())
    }
}

/// Hands `each` every entry `bytes` say, in the order they lie, a
/// name said twice handed twice, and answers how the words end. Of a
/// file torn they are each entry whole before the first fault,
/// whatever the fault: words that run out, bytes that are no words,
/// an entry of another shape. Of one that opens no object, none.
pub(in crate::store::folders) fn read<'de, T: Deserialize<'de>>(
    bytes: &'de [u8],
    each: impl FnMut(String, T),
) -> Ends {
    let mut opened = false;
    let mut text = serde_json::Deserializer::from_slice(bytes);
    let taking = Each {
        takes: each,
        opened: &mut opened,
        of: PhantomData,
    };
    let read = serde::Deserializer::deserialize_map(&mut text, taking);
    match (read.and_then(|()| text.end()), opened) {
        (Ok(()), true) => Ends::Closed,
        (Err(_), true) => Ends::Torn,
        (_, false) => Ends::Otherwise,
    }
}

/// Whether `bytes`, whose words end as `ends` says, are an object a
/// word may be laid at the end of: one closed, its brace the last
/// byte.
pub(in crate::store::folders) fn closed(bytes: &[u8], ends: Ends) -> bool {
    ends == Ends::Closed && bytes.last() == Some(&b'}')
}

/// The words laid at the end of a file for one object's entries.
#[derive(Debug)]
pub(in crate::store::folders) struct AtEnd {
    /// Where in the file they begin: at its closing brace.
    pub(in crate::store::folders) from: u64,
    /// The words: what parts the entries from the one before, the
    /// entries under their names, and the brace again.
    words: Vec<u8>,
}

impl AtEnd {
    /// The words that lay the entries of `object`, an object's text,
    /// at the end of a file of `length` bytes that closes as an
    /// object does ([`closed`]) and holds an entry, or none where
    /// `after` is not so.
    pub(in crate::store::folders) fn of(object: &[u8], length: u64, after: bool) -> Self {
        let parted: &[u8] = if after { b",\n" } else { b"\n" };
        Self {
            from: length.saturating_sub(1),
            words: [parted, object.get(1..).unwrap_or_default()].concat(),
        }
    }

    /// How long the file is once these are laid.
    pub(in crate::store::folders) fn ends_at(&self) -> u64 {
        let words = u64::try_from(self.words.len()).unwrap_or(u64::MAX);
        self.from.saturating_add(words)
    }

    /// Lays them in `file`, in one write.
    ///
    /// # Errors
    ///
    /// When the write fails: the file may then be torn.
    pub(in crate::store::folders) fn laid(&self, file: &fs::File) -> io::Result<()> {
        file.write_all_at(&self.words, self.from)
    }
}
