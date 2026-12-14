//! A name as a line says it beside words of its own: one rule for a
//! machine's and a realm's on a give's lines, on the line of a
//! machine left out, on the lines of one a press is unsure of and
//! of one let go, on the one line told of a stop on everything or
//! its undo, in the list of stops and in a typed resume. A
//! stop's own name is under it on the left-out line and on a
//! give's line that names words to type, and on no other. A
//! machine of no name stands as empty quotes under its mark on
//! those two, and is said in words ([`machine`]) on the others.
//! No other line is under it: each says a name as its own doc
//! gives, Joel's row among them.

use super::{SAID_MOST, closed, cut, one_line, quoted, typed};

/// A machine's `name` as a line that names no words to type says
/// it: as [`near`] says a name, and in words, as one of no name,
/// where nothing of it is drawn, and not as empty quotes or as
/// nothing between two blanks.
pub(in crate::pause) fn machine(name: &str) -> String {
    if shown(name).is_empty() {
        NAMELESS.to_owned()
    } else {
        near(name)
    }
}

/// `said`, where it says a machine of whose name nothing is drawn
/// ([`machine`]), as `several` such that are said alike: by their
/// number, since a count after those words would say one machine
/// and then several named, with what follows them, a realm in its
/// brackets, as it was. Nothing where `said` names a machine: no
/// name is said as those words are, one of more than a word
/// standing in quotes.
pub(in crate::pause) fn nameless(said: &str, several: usize) -> Option<String> {
    let after = said.strip_prefix(NAMELESS)?;
    Some(format!("{several} machines with no usable name{after}"))
}

/// What a machine of whose name nothing is drawn is said as: words
/// that end on a noun, so they read as one thing ahead of a line's
/// own `go without` or `the stop`.
const NAMELESS: &str = "a machine with no usable name";

/// What marks a name the line shows other than as it is.
const NOT: &str = "(not to the letter)";

/// What marks a name the line shows as it is, and can't tell whether
/// a terminal draws, each shell reads or an eye takes as it is: one
/// holding a single quote or a backtick, which only an eye
/// misreads ([`whole`]), is marked so too.
const PERHAPS: &str = "(perhaps not to the letter)";

/// What a name of ASCII can't hold and be whole, so no words to
/// type are taken from one that does ([`whole`]): a backslash,
/// which one shell reads inside quotes as an escape, and a single
/// quote and a backtick, which each shell reads rightly there and
/// an eye may not.
const UNTYPED: &str = "\\'`";

/// One-word names that are words English says where a name would
/// stand, or between two names: those that stand for a thing or a
/// person, or for none, without naming it, that ask which, that
/// count things, that point, and that join or deny. A line says
/// such a name in quotes ([`unnamed`]). It holds none for a place,
/// no article, none that joins a line's own verb, as `up` does
/// `gave`, and none of another language: a machine so called is
/// said bare.
const UNNAMING: &[&str] = &[
    "nothing",
    "none",
    "nobody",
    "no-one",
    "noone",
    "no",
    "not",
    "everything",
    "everyone",
    "everybody",
    "all",
    "each",
    "every",
    "both",
    "either",
    "neither",
    "any",
    "anything",
    "anyone",
    "anybody",
    "some",
    "something",
    "someone",
    "somebody",
    "several",
    "many",
    "most",
    "few",
    "more",
    "much",
    "less",
    "fewer",
    "enough",
    "half",
    "rest",
    "else",
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "dozen",
    "twenty",
    "hundred",
    "thousand",
    "another",
    "other",
    "others",
    "it",
    "its",
    "itself",
    "they",
    "them",
    "their",
    "theirs",
    "themselves",
    "he",
    "she",
    "we",
    "i",
    "us",
    "you",
    "me",
    "him",
    "her",
    "his",
    "hers",
    "our",
    "ours",
    "your",
    "yours",
    "my",
    "mine",
    "himself",
    "herself",
    "myself",
    "yourself",
    "ourselves",
    "who",
    "whom",
    "whose",
    "what",
    "which",
    "whoever",
    "whatever",
    "whichever",
    "this",
    "that",
    "these",
    "those",
    "and",
    "or",
    "nor",
    "but",
];

/// Whether `word`, a whole name, reads on a line as no name,
/// which matters of one bare word alone, any other being in
/// quotes already: as one of English's words for a thing unnamed
/// ([`UNNAMING`]), in any case, so that `gave nothing the stop`
/// would say no machine was given it; or, holding no letter, as
/// something other than a name, a count or a mark, so that
/// `left 3 out` would say three were and `on room and ...` that
/// the line was cut there, and an address or a date of digits
/// is quoted with them. A word of no character, which no caller
/// asks of, holds no letter either.
fn unnamed(word: &str) -> bool {
    !word.chars().any(|one| one.is_ascii_alphabetic())
        || UNNAMING.iter().any(|one| one.eq_ignore_ascii_case(word))
}

/// `word` as a line shows a name: plain and on one line, each run of
/// blanks and of what is never drawn closed ([`closed`]) before it
/// is kept short, so a run counts as one blank toward what is kept,
/// and as nothing at either end, and a name of them alone isn't
/// shown as the mark of a cut; and closed once more, so a cut that
/// lands after a blank leaves no two together.
fn shown(word: &str) -> String {
    closed(&cut(closed(word), SAID_MOST))
}

/// Whether a line can tell `word` to the letter, as a word to type:
/// it holds something, only the letters, digits and marks of ASCII
/// that are drawn, but for a backslash, a single quote and a
/// backtick ([`UNTYPED`]), with single blanks between, and the
/// line shows it [`unchanged`]. So one cut short, one holding a
/// character no terminal draws, two blanks together or a blank at
/// either end,
/// which no eye counts in a journal, isn't whole; nor is one holding
/// a letter from outside ASCII, which may be drawn as another's is,
/// or not at all, for all this can tell; nor one of nothing, which a
/// person types only knowing it is so; nor one holding a backslash,
/// which fish reads inside quotes as an escape, so that the quotes
/// a drop's words are typed in would name another there, or run
/// what follows; nor one holding a single quote, which each shell
/// reads rightly, closed and opened again, and an eye reads as the
/// name's end, so that what follows it would pass for words of the
/// line's own, a realm in its brackets among them; nor one holding
/// a backtick, which each shell reads rightly inside quotes and
/// some faces draw much as a single quote. Such a name is marked
/// where a line says it, and loses the drop spelled out for it. A
/// whole name wider than a terminal is drawn there with the kit's
/// own mark of a cut, which is outside ASCII, so no whole name
/// holds it.
pub(in crate::pause) fn whole(word: &str) -> bool {
    let drawn = |one: char| one == ' ' || (one.is_ascii_graphic() && !UNTYPED.contains(one));
    !word.is_empty() && word.chars().all(drawn) && unchanged(word)
}

/// Whether making `word` plain for a line and closing it change
/// nothing of it, so the line shows each character it holds.
fn unchanged(word: &str) -> bool {
    one_line(word, " ") == word && closed(word) == word
}

/// `word` as a line says a name: as a shell takes it where it is
/// [`whole`], bare where it is one word of letters, digits, dots,
/// dashes and underscores, and in quotes where it is anything
/// more, so a name of more than a word can't pass for the line's
/// own words; and in quotes too where it is one word that reads
/// as no name ([`unnamed`]), so a machine that calls itself
/// `nothing` isn't read as none. Any other is said cut where it is
/// long, with a blank where what isn't drawn stood and its blanks
/// closed ([`shown`]),
/// always in quotes ([`worded`]), so what it holds is typed as a
/// word and never as a command and one of nothing drawn stands as
/// empty quotes. Its mark stands ahead of it, so nothing the name
/// holds, a quote from outside ASCII and words like the line's own
/// among them, is read before the mark, and it reads as no whole
/// name's: one shown other than as it is
/// isn't to the letter, and one shown as it is may not be drawn or
/// read so, by a terminal, a shell or an eye. Two names that aren't
/// whole and are shown alike are said alike.
pub(in crate::pause) fn near(word: &str) -> String {
    if whole(word) {
        return if unnamed(word) {
            quoted(word)
        } else {
            typed(word)
        };
    }
    let shown = shown(word);
    let mark = if shown == word { PERHAPS } else { NOT };
    format!("{mark} {}", worded(&shown))
}

/// `shown` as one word in single quotes for sh, bash, zsh, dash and
/// fish alike: each quote and each backslash of its own stands
/// outside the quotes, where all of them read `\'` as a quote and
/// `\\` as one backslash. Inside them fish alone reads a backslash
/// as an escape, so a name holding `\'` would end the quotes there
/// and run what follows. An empty run of quotes stands where a
/// backslash opens or ends it or two stand together, and reads as
/// nothing.
fn worded(shown: &str) -> String {
    let parts: Vec<String> = shown
        .split('\\')
        .map(|part| part.replace('\'', r"'\''"))
        .collect();
    format!("'{}'", parts.join(r"'\\'"))
}

#[cfg(test)]
mod tests;
