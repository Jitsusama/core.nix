//! A hash for the maps a pass fills and empties again, by keys that are
//! the history's own: where a name's text is held, a session's id.
//!
//! The standard maps hash so that no stranger choosing the keys can make
//! them slow, and pay for it a key at a time. A pass groups every piece
//! of its window under each of ten cuts by where its fields' texts are
//! held, nine words a piece, and on 17 December that hashing alone was
//! 3.2 of the 10.2 billion instructions a pass ran over 338,090 hour
//! rows. No stranger chooses those keys, so they are folded here a word
//! at a time instead. Which group a key finds is decided by the key, as
//! before; only how soon it is found differs.

use std::hash::{BuildHasherDefault, Hasher};

/// The maps' hasher: [`Folded`], begun the same for every map.
pub(crate) type Fold = BuildHasherDefault<Folded>;

/// An odd number with its bits spread, so that multiplying by it carries
/// every bit of a word up into the high ones.
const SPREAD: u64 = 0xf135_7aea_2e62_a9c5;

/// How far the folded words are turned at the end: a multiplication
/// leaves a word's low bits depending on the low bits alone, which are
/// zeros in an address, and a map looks a key up by its hash's low bits.
const TURN: u32 = 26;

/// The words of a key, folded into one.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Folded(u64);

impl Folded {
    fn fold(&mut self, word: u64) {
        self.0 = self.0.wrapping_add(word).wrapping_mul(SPREAD);
    }
}

impl Hasher for Folded {
    fn finish(&self) -> u64 {
        self.0.rotate_left(TURN)
    }

    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        for word in words {
            self.fold(u64::from_le_bytes(*word));
        }
        if let Ok(count) = u8::try_from(rest.len())
            && count > 0
        {
            // The last bytes are fewer than eight, so the eighth is free
            // to say how many they are: a text ending in zeros would fold
            // as the text without them otherwise.
            let mut last = [0, 0, 0, 0, 0, 0, 0, count];
            last[..rest.len()].copy_from_slice(rest);
            self.fold(u64::from_le_bytes(last));
        }
    }

    fn write_u8(&mut self, byte: u8) {
        self.fold(u64::from(byte));
    }

    fn write_u64(&mut self, word: u64) {
        self.fold(word);
    }

    fn write_usize(&mut self, word: usize) {
        // A `usize` is no wider than 64 bits on any machine this runs on.
        self.fold(word as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::hash::{BuildHasher, Hash};

    fn hash(key: &impl Hash) -> u64 {
        Fold::default().hash_one(key)
    }

    /// Keys as a pass makes them, one text's place after another's as an
    /// allocator hands them out: sixteen bytes apart, each with a length
    /// and an hour.
    fn places() -> impl Iterator<Item = ([(usize, usize); 4], i64)> {
        (0..10_000_usize).map(|nth| {
            let at = 0x7f00_0000_0000 + nth * 16;
            ([(at, 36), (at + 48, 4), (at % 4096, 7), (8, 0)], 500_000)
        })
    }

    #[test]
    fn keys_that_differ_fold_to_hashes_that_differ() {
        let hashes: HashSet<u64> = places().map(|key| hash(&key)).collect();
        assert_eq!(hashes.len(), 10_000, "two places folded to one hash");
        let ids: HashSet<u64> = (0..10_000)
            .map(|nth| hash(&format!("01a1271f-aaaa-4bbb-8ccc-{nth:012}").as_str()))
            .collect();
        assert_eq!(ids.len(), 10_000, "two sessions' ids folded to one hash");
    }

    /// A map of 16,384 places looks a key up by its hash's low fourteen
    /// bits, and tells keys there apart by its high seven: addresses hold
    /// zeros in their low bits, so a fold that kept them there would look
    /// every key up in a sixteenth of the places.
    #[test]
    fn the_bits_a_map_looks_a_key_up_by_are_spread() {
        let low: HashSet<u64> = places().map(|key| hash(&key) & 0x3fff).collect();
        assert!(
            low.len() > 7_000,
            "10,000 keys were looked up in {} of 16,384 places",
            low.len()
        );
        let high: HashSet<u64> = places().map(|key| hash(&key) >> 57).collect();
        assert_eq!(high.len(), 128, "the high seven bits took too few values");
    }

    #[test]
    fn a_text_s_last_bytes_are_folded_in() {
        assert_ne!(hash(&"session-a"), hash(&"session-b"));
        assert_ne!(hash(&"abcdefgh1"), hash(&"abcdefgh2"));
        assert_ne!(hash(&""), hash(&"\0"));
    }
}
