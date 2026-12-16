//! The words a document says, as a chemosense matches them
//! ([`super::chemosense`]): its parts, each a run of letters and
//! digits, kept as small keys so a node holds which documents say a
//! word and none of their text; and the stretch of a text where the
//! most of an ask's words stand together, cut as a passage.
//!
//! A word of an ask is its parts, what stands between its `-` and
//! `_`. A text says it where those parts stand one after another,
//! joined by one `-` or `_` or with only blanks between them, so
//! `pr-42` is said by `PR 42`. Nothing is matched but letters and
//! digits, each without case.

use crate::wire::Row;

/// The most characters of one part a key is kept of: a longer run is
/// a hash or a path's piece, which no ask's word can say.
const PART_MOST: usize = crate::wire::Chemosense::LETTERS;

/// The key of `part`, without case: FNV-1a over its letters in lower
/// case. Two parts of one key are taken as one, which costs a
/// document read for a passage it then doesn't hold, and no more.
pub(super) fn key(part: &str) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    let mut bytes = [0; 4];
    for each in part.chars().flat_map(char::to_lowercase) {
        for byte in each.encode_utf8(&mut bytes).bytes() {
            hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
        }
    }
    hash
}

/// Where each part of `text` stands, as the bytes it begins and ends
/// at.
fn parts(text: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut begun = None;
    for (at, each) in text.char_indices() {
        match (each.is_alphanumeric(), begun) {
            (true, None) => begun = Some(at),
            (false, Some(from)) => {
                found.push((from, at));
                begun = None;
            }
            _ => {}
        }
    }
    if let Some(from) = begun {
        found.push((from, text.len()));
    }
    found
}

/// The key of each part `text` says, each once, in order.
pub(super) fn keys(text: &str) -> Box<[u32]> {
    let mut keys: Vec<u32> = parts(text)
        .into_iter()
        .map(|(from, to)| &text[from..to])
        .filter(|part| part.chars().count() <= PART_MOST)
        .map(key)
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_boxed_slice()
}

/// Whether `between`, what stands between two parts, joins them as
/// one word's: one `-` or `_`, or blanks alone.
fn joins(between: &str) -> bool {
    matches!(between, "-" | "_")
        || (!between.is_empty() && between.chars().all(char::is_whitespace))
}

/// Whether `said`, a part of a text, is `part`, a part of an ask in
/// lower case.
fn same(said: &str, part: &str) -> bool {
    said.chars().flat_map(char::to_lowercase).eq(part.chars())
}

/// One place a word of the ask stands in a text.
struct Place {
    /// Which word, by its place in the ask.
    word: usize,
    /// The character it begins at, and the one after its last.
    chars: (usize, usize),
}

/// Each place a word of `asked` stands in `text`, in the order they
/// begin.
fn places(text: &str, asked: &[Vec<String>]) -> Vec<Place> {
    let parts = parts(text);
    let mut found = Vec::new();
    for (at, &(from, _)) in parts.iter().enumerate() {
        for (word, wanted) in asked.iter().enumerate() {
            let Some(run) = parts.get(at..at + wanted.len()) else {
                continue;
            };
            let said = |(one, part): (usize, &String)| {
                let (begins, ends) = run[one];
                same(&text[begins..ends], part)
                    && (one == 0 || joins(&text[run[one - 1].1..begins]))
            };
            if !wanted.is_empty() && wanted.iter().enumerate().all(said) {
                found.push((word, from, run[wanted.len() - 1].1));
            }
        }
    }
    // Bytes to characters, in one walk of the text.
    let mut marks: Vec<usize> = found.iter().flat_map(|&(_, from, to)| [from, to]).collect();
    marks.sort_unstable();
    marks.dedup();
    let mut counted = std::collections::HashMap::with_capacity(marks.len());
    let mut next = marks.into_iter().peekable();
    for (chars, (at, _)) in text.char_indices().enumerate() {
        if next.peek() == Some(&at) {
            counted.insert(at, chars);
            next.next();
        }
    }
    let whole = text.chars().count();
    let chars = |at: usize| counted.get(&at).copied().unwrap_or(whole);
    let place = |(word, from, to)| Place {
        word,
        chars: (chars(from), chars(to)),
    };
    found.into_iter().map(place).collect()
}

/// The stretch of `text`, [`Row::PASSAGE`] characters at the most,
/// where the most of `asked`'s words stand together, the first such
/// where several hold as many, on one line; and how many of the
/// words it says. None where the text says none of them.
pub(super) fn passage(text: &str, asked: &[Vec<String>]) -> Option<(String, usize)> {
    let places = places(text, asked);
    let mut within = vec![0_usize; asked.len()];
    let (mut said, mut best, mut to) = (0_usize, None::<(usize, usize, usize)>, 0_usize);
    for (from, first) in places.iter().enumerate() {
        while let Some(next) = places.get(to)
            && next.chars.1 - first.chars.0 <= Row::PASSAGE
        {
            said += usize::from(within[next.word] == 0);
            within[next.word] += 1;
            to += 1;
        }
        if to > from && best.is_none_or(|(most, _, _)| said > most) {
            let ends = places[from..to].iter().map(|place| place.chars.1).max();
            best = Some((said, first.chars.0, ends.unwrap_or(first.chars.1)));
        }
        // A word longer than a passage stands in none.
        if to > from {
            within[first.word] -= 1;
            said -= usize::from(within[first.word] == 0);
        } else {
            to = from + 1;
        }
    }
    let (said, begins, ends) = best?;
    Some((cut(text, begins, ends), said))
}

/// How many characters before its first word a passage begins, where
/// the text and the passage's length leave as many.
const LEAD: usize = 80;

/// The passage of `text` about the characters `begins` to `ends`:
/// begun [`LEAD`] before them and run to [`Row::PASSAGE`], each end
/// moved in to a blank where it would stand inside a word, then said
/// on one line of single blanks with no letter that doesn't show.
fn cut(text: &str, begins: usize, ends: usize) -> String {
    let spare = Row::PASSAGE.saturating_sub(ends - begins);
    let from = begins.saturating_sub(LEAD.min(spare));
    let chars: Vec<char> = text.chars().skip(from).take(Row::PASSAGE).collect();
    let (first, last) = (begins - from, (ends - from).min(chars.len()));
    let blank = |each: &char| each.is_whitespace();
    let start = match from {
        0 => 0,
        _ => chars[..first].iter().position(blank).unwrap_or(first),
    };
    let more_follows = text.chars().nth(from + chars.len()).is_some();
    let end = match chars[last..].iter().rposition(blank) {
        Some(at) if more_follows => last + at,
        _ => chars.len(),
    };
    on_one_line(chars[start..end].iter().copied())
}

/// `text` on one line of single blanks, with no letter that doesn't
/// show.
pub(super) fn on_one_line(text: impl Iterator<Item = char>) -> String {
    let shown = |each: char| {
        if each.is_whitespace() || crate::declared::escaped(each) {
            ' '
        } else {
            each
        }
    };
    let line: String = text.map(shown).collect();
    line.split(' ')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
