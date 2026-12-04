//! A peer's words as a carry's reason quotes them: on one line, between
//! quotes nothing of theirs can close or draw on, and cut to a length.
//!
//! A refusal holds what a peer declares of itself, free text the reason
//! carries to the steer and to the arriving session's start. Quoted, it
//! reads as what the peer said, never as an act of the steer's own, so
//! long as nothing in it passes for our closing quote. A quote of any
//! kind we know goes as its code. So does a mark, which can draw a quote
//! on whatever it rides, unless it is a script's own mark on a letter of
//! that script, as Hindi's vowel signs and Thai's tones are: those spell
//! the script's words and ride nothing of ours. What joins what is asked
//! of Unicode's tables, never of a list written out here.

use unicode_normalization::char::is_combining_mark;
use unicode_script::{Script, UnicodeScript as _};
use unicode_segmentation::UnicodeSegmentation as _;

/// The most characters of one refusal a carry's reason holds.
pub(super) const MOST_OF_A_REFUSAL: usize = 200;

/// The most marks kept in a row on one letter, as a syllable stacks a
/// vowel sign, a tone and one more at most, and as a swarm's short keeps
/// them, so a pile of them can't draw over what is around its letter,
/// our closing quote among it.
const MOST_MARKS: usize = 3;

/// The zero-width non-joiner, which parts letters that would join.
const NON_JOINER: char = '\u{200C}';

/// The zero-width joiner, which joins letters or emoji that wouldn't.
const JOINER: char = '\u{200D}';

/// What the character last written leaves for the next to ride or join.
#[derive(Clone, Copy)]
enum Bears {
    /// Nothing: one of ours, a code, a space, a stop, an apostrophe, or a
    /// letter of no one script.
    Nothing,
    /// A letter of this script, with this many of its marks on it so far.
    Letter(Script, usize),
    /// An emoji, and whether a selector or a tone has settled how it's
    /// drawn, after which only a joiner may follow.
    Emoji { settled: bool },
}

/// One character as it's written, and what it leaves.
struct Written {
    /// The character itself, or its code.
    text: String,
    /// What the next character may ride or join.
    bears: Bears,
    /// Whether it only joins what follows it, so it goes where a cut
    /// takes that.
    joins_on: bool,
}

/// `said` as [`forage::one_line`](crate::forage::one_line) lays it out,
/// so no separator breaks the line and no mark turns it backwards, quoted
/// as [`written`] writes each character, and cut to [`MOST_OF_A_REFUSAL`]
/// characters inside the quotes, codes counted, with three dots past the
/// quote where it was cut. A joiner or a letter that only joins what
/// follows it goes with a cut that takes what it joined. Quoted, a peer's
/// words read as what it said, never as an act of the steer's own.
pub(super) fn one_line(said: &str) -> String {
    let each: Vec<char> = crate::forage::one_line(said).chars().collect();
    let mut quoted = String::from('"');
    let mut kept = 0;
    let mut bears = Bears::Nothing;
    // Where the quote ended before the characters at its end that only
    // join what follows them.
    let mut joining_from = None;
    for at in 0..each.len() {
        let now = written(&each, at, bears);
        let width = now.text.chars().count();
        if kept + width > MOST_OF_A_REFUSAL {
            quoted.truncate(joining_from.unwrap_or(quoted.len()));
            quoted.push_str("\"...");
            return quoted;
        }
        joining_from = if now.joins_on {
            joining_from.or(Some(quoted.len()))
        } else {
            None
        };
        kept += width;
        bears = now.bears;
        quoted.push_str(&now.text);
    }
    quoted.push('"');
    quoted
}

/// The character at `at` in `each` as it goes inside a refusal's quotes,
/// after one that left `bears`. As itself where it draws only its own
/// script's word or its own emoji:
///
/// - a mark on a letter of its own script, [`MOST_MARKS`] at most in a
///   row, as is a sign Unicode counts a letter yet joins to what's
///   before it, as Thai's sara am is;
/// - a joiner or non-joiner after such a letter and its marks, where
///   Unicode's rules for identifiers keep one (as a swarm's short does)
///   and a letter of the same script follows, or a mark of it that is
///   kept in its turn, as the virama after Bengali's joined ra is;
/// - a letter Unicode joins to what follows it, as Malayalam's dot reph
///   is, before a letter of its own script that doesn't join on itself;
/// - an emoji's selector or tone straight after the emoji, and a joiner
///   between two emoji.
///
/// Any other mark, joiner, selector, tone or joining letter goes as its
/// code, since it would ride or join what is ours or draw nothing a
/// person sees: a mark of no one script, as an accent apart from its
/// letter is, since those are the marks that draw a quote on anything;
/// one script's mark on another's letter; a mark on a space, a stop, an
/// apostrophe, an ASCII letter or a code. The rest go as [`escaped`]
/// writes them, a quote of any kind we know before all of this.
fn written(each: &[char], at: usize, bears: Bears) -> Written {
    let now = each[at];
    let after = each.get(at + 1).copied();
    let kept = |bears, joins_on| Written {
        text: now.to_string(),
        bears,
        joins_on,
    };
    let coded = || Written {
        text: code(now),
        bears: Bears::Nothing,
        joins_on: false,
    };
    if now.is_ascii() || passes_for_a_quote(now) {
        return Written {
            text: escaped(now),
            bears: Bears::Nothing,
            joins_on: false,
        };
    }
    if matches!(now, JOINER | NON_JOINER) {
        let spells = match bears {
            Bears::Letter(script, marks) => {
                let rides = |after: char| {
                    is_combining_mark(after) && after.script() == script && marks < MOST_MARKS
                };
                after.is_some_and(|after| letter(after) == Some(script) || rides(after))
                    && crate::swarm::joiner_kept(each, at)
            }
            Bears::Emoji { .. } => now == JOINER && after.is_some_and(pictograph),
            Bears::Nothing => false,
        };
        return if spells { kept(bears, true) } else { coded() };
    }
    if matches!(now, '\u{FE0E}' | '\u{FE0F}' | '\u{1F3FB}'..='\u{1F3FF}') {
        return match bears {
            Bears::Emoji { settled: false } => kept(Bears::Emoji { settled: true }, false),
            _ => coded(),
        };
    }
    if is_combining_mark(now) || joins_back(now) {
        return match bears {
            Bears::Letter(script, marks) if now.script() == script && marks < MOST_MARKS => {
                kept(Bears::Letter(script, marks + 1), false)
            }
            _ => coded(),
        };
    }
    if joins_on(now) {
        let own = letter(now);
        let joined = after.filter(|after| !joins_on(*after)).and_then(letter);
        return if own.is_some() && joined == own {
            kept(Bears::Nothing, true)
        } else {
            coded()
        };
    }
    let text = escaped(now);
    let bears = if !text.chars().eq([now]) {
        Bears::Nothing
    } else if let Some(script) = letter(now) {
        Bears::Letter(script, 0)
    } else if pictograph(now) {
        Bears::Emoji { settled: false }
    } else {
        Bears::Nothing
    };
    Written {
        text,
        bears,
        joins_on: false,
    }
}

/// The script `each` is a letter of, where it is one a mark of that
/// script may ride: a letter by the tables the Rust toolchain carries,
/// not itself a mark or a sign that joins what's before it, written as
/// itself, and of one script. A letter of every script, as a modifier
/// apostrophe is, bears none, nor does one of a script Unicode doesn't
/// know yet.
fn letter(each: char) -> Option<Script> {
    let script = each.script();
    (each.is_alphabetic()
        && !is_combining_mark(each)
        && !joins_back(each)
        && !matches!(script, Script::Common | Script::Inherited | Script::Unknown)
        && escaped(each).chars().eq([each]))
    .then_some(script)
}

/// Whether `first` and `then`, with `last` after them if there is one,
/// are drawn as one character, as Unicode's rules for where a drawn
/// character ends (UAX #29, its extended grapheme clusters) say, by the
/// tables unicode-segmentation carries.
fn drawn_as_one(first: char, then: char, last: Option<char>) -> bool {
    let together: String = [Some(first), Some(then), last]
        .into_iter()
        .flatten()
        .collect();
    together.graphemes(true).nth(1).is_none()
}

/// Whether `each` joins the character before it, whatever that is: a
/// mark, a joiner, a tone, or a sign Unicode counts a letter, as Thai's
/// sara am is. After a letter of ours it would be drawn as one with it.
fn joins_back(each: char) -> bool {
    drawn_as_one('x', each, None)
}

/// Whether `each` joins the character after it, whatever that is, as
/// Malayalam's dot reph does, a letter drawn on the one that follows. At
/// a refusal's end it would be drawn as one with our closing quote.
fn joins_on(each: char) -> bool {
    drawn_as_one(each, 'x', None)
}

/// Whether `each` is an emoji a joiner joins to another: past ASCII,
/// written as itself, and drawn as one with itself through a joiner,
/// which Unicode's rules allow only pictographs. One that joins what's
/// before it, as a tone does, is drawn as one with anything, so it is
/// none.
fn pictograph(each: char) -> bool {
    !each.is_ascii()
        && !joins_back(each)
        && escaped(each).chars().eq([each])
        && drawn_as_one(each, JOINER, Some(each))
}

/// Whether `each` is a quote of a kind we know a reader may take for
/// ours, a mark drawn as two ticks among them. The list can't hold every
/// shape a reader might take for one.
const fn passes_for_a_quote(each: char) -> bool {
    matches!(
        each,
        '\u{AB}'
            | '\u{BB}'
            | '\u{2BA}'
            | '\u{2DD}'
            | '\u{2EE}'
            | '\u{5F4}'
            | '\u{201C}'..='\u{201F}'
            | '\u{2033}'
            | '\u{2036}'
            | '\u{275D}'
            | '\u{275E}'
            | '\u{2760}'
            | '\u{2E42}'
            | '\u{3003}'
            | '\u{300C}'..='\u{300F}'
            | '\u{301D}'..='\u{301F}'
            | '\u{309B}'
            | '\u{FF02}'
            | '\u{FF9E}'
            | '\u{1F676}'..='\u{1F678}'
    )
}

/// `each` as its code, as Rust writes one in a string.
fn code(each: char) -> String {
    format!("\\u{{{:x}}}", u32::from(each))
}

/// `each` as it goes inside a refusal's quotes where nothing joins it to
/// its neighbours: a backslash or an ASCII quote behind a backslash; a
/// quote of another kind that [`passes_for_a_quote`], as its code; an
/// apostrophe as it is; and any other as Rust's debug form of a string
/// writes it, as main's quoting did, so one that wouldn't print as
/// itself goes as its code.
fn escaped(each: char) -> String {
    match each {
        '\\' | '"' => format!("\\{each}"),
        each if passes_for_a_quote(each) => code(each),
        '\'' => each.to_string(),
        _ => each.escape_debug().collect(),
    }
}
