//! What his editor's `ga` says of the letter under its cursor, said
//! of the square under the window's own: the letter between angle
//! brackets, its number as counted, in hex and in octal, and the two
//! keys his editor types it by where it has them (Joel, 2026-12-12:
//! "various edge cases of invalid inputs and shit look way different
//! … from what my neovim config looks like"; his portal's journal of
//! 11 December 2026 holds `g a` twice said not to be here).
//!
//! The words are his editor's, letter for letter, and are held to
//! Neovim 0.12.6 with no configuration (ascii.neovim.txt): a letter
//! of one byte is said one way and any other another, a letter joined
//! onto the one in the square is said after it with a blank before
//! it, and a line with nothing under the cursor is `NUL`. The keys
//! are the ones that editor named for each of the 1306 letters it
//! has them for (ascii.digraphs.neovim.txt).

/// The keys his editor types each letter by: a line is the letter's
/// number in hex, a tab, and the two keys.
const DIGRAPHS: &str = include_str!("ascii.digraphs.neovim.txt");

/// The two keys his editor types `letter` by, where it has them.
fn typed_by(letter: char) -> Option<&'static str> {
    let number = format!("{:04x}", u32::from(letter));
    let mut keys = DIGRAPHS.lines().filter_map(|line| line.split_once('\t'));
    keys.find(|(of, _)| *of == number).map(|(_, keys)| keys)
}

/// How his editor names what it says in octal, and what it says of
/// a letter's keys after it: the name whole where it has none.
fn keyed(letter: char) -> (&'static str, String) {
    typed_by(letter).map_or(("Octal", String::new()), |keys| {
        ("Oct", format!(", Digr {keys}"))
    })
}

/// A letter of one byte, as his editor says it: one that prints
/// nothing by the caret and the letter it is typed by with Ctrl.
fn one_byte(letter: char) -> String {
    let number = u32::from(letter);
    let shown = match number {
        0x7f => "^?".to_owned(),
        0..0x20 => format!("^{}", char::from_u32(number + 0x40).unwrap_or('?')),
        _ => letter.to_string(),
    };
    let (octal, keys) = keyed(letter);
    format!("<{shown}>  {number},  Hex {number:02x},  {octal} {number:03o}{keys}")
}

/// A letter of more bytes, as his editor says it, with a blank
/// before one that is `joined` onto the letter of its square.
fn more_bytes(letter: char, joined: bool) -> String {
    let number = u32::from(letter);
    let blank = if joined { " " } else { "" };
    let hex = if number < 0x1_0000 {
        format!("{number:04x}")
    } else {
        format!("{number:08x}")
    };
    let (octal, keys) = keyed(letter);
    format!("<{blank}{letter}> {number}, Hex {hex}, {octal} {number:o}{keys}")
}

/// What his editor's `ga` says of the letters in the square under a
/// cursor, the first being the square's own and the rest joined onto
/// it; `NUL` where the square holds none.
pub fn says(beneath: &str) -> String {
    let mut letters = beneath.chars();
    let Some(first) = letters.next() else {
        return "NUL".to_owned();
    };
    let first = if first.is_ascii() {
        one_byte(first)
    } else {
        more_bytes(first, false)
    };
    let joined = letters.map(|joined| more_bytes(joined, true));
    let said: Vec<String> = std::iter::once(first).chain(joined).collect();
    said.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neovim's own word on the letter under its cursor: a line is
    /// the letters of one square by their numbers in hex, a tab, and
    /// what `ga` then said, whole. Left out are the letters his
    /// editor shows by their number between angle brackets, which
    /// are said here as the letter itself.
    const NEOVIM: &str = include_str!("ascii.neovim.txt");

    #[test]
    fn the_letter_under_the_cursor_is_said_in_neovim_s_words_for_it() {
        let mut said = 0;
        for line in NEOVIM.lines() {
            let (numbers, message) = line.split_once('\t').expect("letters, a tab, a message");
            let beneath: String = numbers
                .split_whitespace()
                .map(|hex| u32::from_str_radix(hex, 16).expect("a number in hex"))
                .map(|number| char::from_u32(number).expect("a letter's number"))
                .collect();
            assert_eq!(says(&beneath), message, "of {numbers}");
            said += 1;
        }
        assert_eq!(said, 33, "the squares Neovim was asked of");
    }

    #[test]
    fn every_letter_neovim_has_keys_for_is_said_with_them_and_no_other_is() {
        let mut keyed = 0;
        for line in DIGRAPHS.lines() {
            let (number, keys) = line.split_once('\t').expect("a number, a tab, two keys");
            let number = u32::from_str_radix(number, 16).expect("a number in hex");
            let letter = char::from_u32(number).expect("a letter's number");
            let said = says(&letter.to_string());
            assert!(said.ends_with(&format!(", Digr {keys}")), "{said}");
            keyed += 1;
        }
        assert_eq!(keyed, 1306, "the letters Neovim has keys for");
        for bare in ['a', 'Z', '7', '<', '\u{256d}', '\u{1f642}'] {
            let said = says(&bare.to_string());
            assert!(said.contains("Octal") && !said.contains("Digr"), "{said}");
        }
    }
}
