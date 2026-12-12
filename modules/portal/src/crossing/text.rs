//! Bytes as base64 text (RFC 4648, with its padding), which is how
//! a picture rides in a run's words: an argument can't hold a zero
//! byte, and the far end's `base64 -d` reads the text back. It is
//! written out here, being twenty lines, so the portal names no
//! crate for it and its lock stays as it was.

/// The 64 letters, in the order of the six bits each stands for.
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `bytes` as base64 text, four letters for each three bytes and
/// the last four filled out with `=`.
pub(super) fn base64(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let mut bits = 0;
        for (at, byte) in three.iter().enumerate() {
            bits |= usize::from(*byte) << (16 - 8 * at);
        }
        // A letter for each six bits that hold any of a byte.
        for at in 0..4 {
            let letter = LETTERS[(bits >> (18 - 6 * at)) & 63];
            let filled = at <= three.len();
            text.push(if filled { char::from(letter) } else { '=' });
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_are_spelled_as_the_standard_s_examples_spell_them() {
        // RFC 4648, section 10.
        for (of, text) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(of.as_bytes()), text, "the text of {of:?}");
        }
        // The last two letters, which no example of its reaches.
        assert_eq!(base64(&[0xfb, 0xff, 0xfe]), "+//+", "the last letters");
    }
}
