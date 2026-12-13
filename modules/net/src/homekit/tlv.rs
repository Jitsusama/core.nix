//! TLV8, the form every `HomeKit` pairing message takes: a type byte, a
//! length byte and that many bytes of value. A value longer than 255 bytes
//! goes as several items of the same type in a row, each full but the
//! last, which a reader joins back into one; two values of one type that
//! must stay apart have a separator item between them.

/// The types the pairing messages use (HAP's table 5-6).
pub mod kind {
    pub const METHOD: u8 = 0x00;
    pub const IDENTIFIER: u8 = 0x01;
    pub const SALT: u8 = 0x02;
    pub const PUBLIC_KEY: u8 = 0x03;
    pub const PROOF: u8 = 0x04;
    pub const ENCRYPTED: u8 = 0x05;
    pub const STATE: u8 = 0x06;
    pub const ERROR: u8 = 0x07;
    pub const SIGNATURE: u8 = 0x0a;
}

/// Items in the order they're written, each value whole.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Items(Vec<(u8, Vec<u8>)>);

impl Items {
    pub fn new() -> Items {
        Items::default()
    }

    /// These items with `value` of `kind` after them.
    #[must_use]
    pub fn with(mut self, kind: u8, value: &[u8]) -> Items {
        self.0.push((kind, value.to_vec()));
        self
    }

    /// The first value of `kind`, if any.
    pub fn get(&self, kind: u8) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|(said, _)| *said == kind)
            .map(|(_, value)| value.as_slice())
    }

    /// The first value of `kind` as one byte, if it is one.
    pub fn byte(&self, kind: u8) -> Option<u8> {
        match self.get(kind)? {
            [byte] => Some(*byte),
            _ => None,
        }
    }

    /// The items as bytes, each value cut into items of at most 255.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (kind, value) in &self.0 {
            if value.is_empty() {
                out.extend([*kind, 0]);
            }
            for piece in value.chunks(255) {
                out.push(*kind);
                // A chunk is at most 255 long.
                out.push(u8::try_from(piece.len()).unwrap_or(u8::MAX));
                out.extend_from_slice(piece);
            }
        }
        out
    }

    /// The items `bytes` hold, an item following a full one of its type
    /// joined to it; none where an item runs past the end.
    pub fn read(bytes: &[u8]) -> Option<Items> {
        let mut items: Vec<(u8, Vec<u8>)> = Vec::new();
        let mut at = 0;
        let mut joins = false;
        while at < bytes.len() {
            let kind = *bytes.get(at)?;
            let length = usize::from(*bytes.get(at + 1)?);
            let value = bytes.get(at + 2..at + 2 + length)?;
            match items.last_mut() {
                Some((last, whole)) if joins && *last == kind => whole.extend_from_slice(value),
                _ => items.push((kind, value.to_vec())),
            }
            joins = length == 255;
            at += 2 + length;
        }
        Some(Items(items))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_read_back_as_they_were_written() {
        let items = Items::new()
            .with(kind::STATE, &[1])
            .with(kind::METHOD, &[0])
            .with(kind::IDENTIFIER, b"net");
        assert_eq!(
            items.bytes(),
            [6, 1, 1, 0, 1, 0, 1, 3, b'n', b'e', b't'],
            "each item is its type, its length and its value"
        );
        assert_eq!(Items::read(&items.bytes()), Some(items), "it reads back");
    }

    #[test]
    fn a_long_value_goes_in_pieces_and_reads_back_whole() {
        let key: Vec<u8> = (0..384)
            .map(|at| u8::try_from(at % 251).expect("fits"))
            .collect();
        let items = Items::new()
            .with(kind::PUBLIC_KEY, &key)
            .with(kind::STATE, &[3]);
        let bytes = items.bytes();
        assert_eq!(
            (bytes[0], bytes[1], bytes[257], bytes[258]),
            (kind::PUBLIC_KEY, 255, kind::PUBLIC_KEY, 129),
            "384 bytes go as a full piece of 255 and one of 129"
        );
        let read = Items::read(&bytes).expect("it reads");
        assert_eq!(
            read.get(kind::PUBLIC_KEY),
            Some(key.as_slice()),
            "the key joins up"
        );
        assert_eq!(
            read.byte(kind::STATE),
            Some(3),
            "the item after it is its own"
        );
    }

    #[test]
    fn a_value_of_exactly_255_is_not_joined_to_a_different_type_after_it() {
        let full = vec![7; 255];
        let items = Items::new()
            .with(kind::SALT, &full)
            .with(kind::PROOF, &[1, 2]);
        let read = Items::read(&items.bytes()).expect("it reads");
        assert_eq!(
            read.get(kind::SALT),
            Some(full.as_slice()),
            "the salt stays whole"
        );
        assert_eq!(
            read.get(kind::PROOF),
            Some([1, 2].as_slice()),
            "the proof is its own"
        );
    }

    #[test]
    fn an_item_running_past_the_end_is_refused() {
        for bytes in [&[6][..], &[6, 2, 1][..]] {
            assert_eq!(Items::read(bytes), None, "{bytes:?} runs past its end");
        }
    }

    #[test]
    fn a_byte_is_only_a_value_one_long() {
        let items = Items::new().with(kind::ERROR, &[2, 3]);
        assert_eq!(items.byte(kind::ERROR), None, "two bytes aren't one");
        assert_eq!(items.byte(kind::STATE), None, "a missing item is none");
    }
}
