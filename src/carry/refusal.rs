//! A peer's words as a carry's reason quotes them: on one line, between
//! quotes nothing of theirs can close or draw on, and cut to a length.
//!
//! A refusal holds what a peer declares of itself, free text the reason
//! carries to the steer and to the arriving session's start. Quoted, it
//! reads as what the peer said, never as an act of the steer's own, so
//! long as nothing in it passes for our closing quote. A quote of any
//! kind we know goes as its code. So does a mark, which can draw a quote
//! on whatever it rides, unless it is a script's own mark on a letter of
//! that script and one its words are spelt with, as Hindi's vowel signs
//! and Thai's tones are: those ride nothing of ours. What joins what,
//! which marks spell words and what a terminal gives a cell are asked of
//! Unicode's tables, never of a list written out here.

use unicode_normalization::char::is_combining_mark;
use unicode_script::{Script, UnicodeScript as _};
use unicode_security::GeneralSecurityProfile as _;
use unicode_segmentation::UnicodeSegmentation as _;
use unicode_width::UnicodeWidthChar as _;

/// The most characters of one refusal a carry's reason holds.
pub(super) const MOST_OF_A_REFUSAL: usize = 200;

/// The most marks kept in a row on one letter, as a swarm's short keeps
/// them: most syllables stack a vowel sign, a tone and one more at most,
/// and a pile of them draws over what is around its letter, our closing
/// quote among it. A syllable that stacks a fourth, as some of Burmese's
/// do, has it as a code.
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
/// follows it goes with a cut that takes what it joined; one such is
/// never kept before another. Quoted, a peer's words read as what it
/// said, never as an act of the steer's own.
pub(super) fn one_line(said: &str) -> String {
    let each: Vec<char> = crate::forage::one_line(said).chars().collect();
    let mut quoted = String::from('"');
    let mut kept = 0;
    let mut bears = Bears::Nothing;
    // Where the quote ended before a character at its end that only
    // joins what follows it.
    let mut joining_from = None;
    for at in 0..each.len() {
        let now = written(&each, at, bears);
        let width = now.text.chars().count();
        if kept + width > MOST_OF_A_REFUSAL {
            quoted.truncate(joining_from.unwrap_or(quoted.len()));
            quoted.push_str("\"...");
            return quoted;
        }
        joining_from = now.joins_on.then_some(quoted.len());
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
///   row, where Unicode's rules for identifiers (UTS #39) allow the
///   mark, as they do those a living script's words are spelt with; as
///   is a sign Unicode counts a letter yet draws on what's before it,
///   as Thai's sara am is, or a Hangul vowel apart from its syllable;
/// - a joiner or non-joiner after such a letter and its marks, where
///   those rules keep one (as a swarm's short does) and a letter of the
///   same script follows that is kept and doesn't itself join on, or a
///   mark of it that is kept in its turn, as the virama after Bengali's
///   joined ra is;
/// - a letter Unicode joins to what follows it, as Malayalam's dot reph
///   is, between letters of its own script: after one and its marks,
///   since a terminal gives it no cell, and before one that doesn't
///   join on itself;
/// - an emoji's selector straight after an emoji that already takes two
///   cells, its tone where the emoji takes one too, and a joiner after
///   such an emoji before another.
///
/// Any other mark, joiner, selector, tone or joining letter goes as its
/// code, since it would ride or join what is ours or draw nothing a
/// person sees: a mark of no one script, as an accent apart from its
/// letter is, since those are the marks that draw a quote on anything;
/// a mark identifiers don't hold, as one drawn round its letter or a
/// scholar's accent drawn as two ticks is; one script's mark on
/// another's letter; a mark on a space, a stop, an apostrophe, an ASCII
/// letter or a code; a selector or tone on an emoji of one cell, which
/// it would widen onto what follows, and so a joiner after one; a tone
/// on an emoji that takes none; a letter given no cell on a letter of
/// one; the selector for a text drawing, which spells nothing. The rest
/// go as [`escaped`] writes them, a quote of any kind we know before
/// all of this.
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
                let stays = |after: char| letter(after) == Some(script) && !joins_on(after);
                after.is_some_and(|after| stays(after) || rides(after, script, marks))
                    && crate::swarm::joiner_kept(each, at)
            }
            // One of a single cell is drawn as two once joined, as a
            // heart joined to a fire is, over the cell after the run.
            Bears::Emoji { settled } => {
                now == JOINER
                    && after.is_some_and(pictograph)
                    && (settled || at.checked_sub(1).is_some_and(|before| wide(each[before])))
            }
            Bears::Nothing => false,
        };
        return if spells { kept(bears, true) } else { coded() };
    }
    if matches!(now, '\u{FE0E}' | '\u{FE0F}' | '\u{1F3FB}'..='\u{1F3FF}') {
        // A selector or a tone picks the emoji's wide drawing, which a
        // terminal that gave the emoji one cell draws over the cell after
        // it; the selector for a text drawing takes a cell away instead.
        // A tone on an emoji that takes none is a swatch of its own, two
        // cells more, which a terminal that counts the tone as part of
        // the emoji gives no cell: the tables say which by the cells
        // they give the two together.
        let emoji = at.checked_sub(1).map(|before| each[before]);
        let fits = emoji.is_some_and(|emoji| wide(emoji) && cells_of(emoji, now) == Some(2));
        return match bears {
            Bears::Emoji { settled: false } if fits && now != '\u{FE0E}' => {
                kept(Bears::Emoji { settled: true }, false)
            }
            _ => coded(),
        };
    }
    // Asked before what joins back, since a terminal gives one that joins
    // on no cell either: it is drawn in the cell before it, so that is a
    // letter of its script's, and at a refusal's end it is our quote it
    // joins.
    if joins_on(now) {
        let own = spelt(now);
        let borne = matches!(bears, Bears::Letter(script, _) if Some(script) == own);
        let joined = after.filter(|after| !joins_on(*after)).and_then(letter);
        return if borne && joined == own {
            kept(Bears::Nothing, true)
        } else {
            coded()
        };
    }
    if is_combining_mark(now) || joins_back(now) {
        return match bears {
            Bears::Letter(script, marks) if rides(now, script, marks) && has_room(each, at) => {
                kept(Bears::Letter(script, marks + 1), false)
            }
            _ => coded(),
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

/// Whether `each`, a mark or a sign drawn on what's before it, is kept
/// on a letter of `script` bearing `marks` so far: of that script, within
/// [`MOST_MARKS`], not one that joins what follows it instead, and,
/// where it is a mark, one Unicode's rules for identifiers allow. Those
/// leave out a mark drawn round its letter, as
/// Cyrillic's millions sign is, and the accents only scholars write, as
/// Hebrew's gershayim, drawn as two ticks, is: what a script's words
/// aren't spelt with may draw on what is ours, or as a quote.
fn rides(each: char, script: Script, marks: usize) -> bool {
    marks < MOST_MARKS
        && each.script() == script
        && !joins_on(each)
        && if is_combining_mark(each) {
            each.identifier_allowed()
        } else {
            joins_back(each)
        }
}

/// Whether a terminal gives `each` two cells.
fn wide(each: char) -> bool {
    each.width() == Some(2)
}

/// The cells a terminal gives `first` and `then` together, by the
/// tables unicode-width carries, which count a tone on an emoji that
/// takes one as no cell more.
fn cells_of(first: char, then: char) -> Option<usize> {
    let mut together = [0; 8];
    let mut end = first.encode_utf8(&mut together).len();
    end += then.encode_utf8(&mut together[end..]).len();
    str::from_utf8(&together[..end])
        .ok()
        .map(unicode_width::UnicodeWidthStr::width)
}

/// Whether what `each[at]` rides has the cells it is drawn in. A mark
/// is drawn within its letter's, and a sign with a cell brings its own.
/// A letter a terminal gives no cell, as a Hangul vowel or final apart
/// from its syllable is, is drawn for a syllable's two, so on a letter
/// of one cell, as a halfwidth one is, it reaches the cell beside it:
/// it has room only on a letter two cells wide.
fn has_room(each: &[char], at: usize) -> bool {
    let now = each[at];
    if is_combining_mark(now) || now.width() != Some(0) {
        return true;
    }
    each[..at]
        .iter()
        .rev()
        .find(|before| !is_combining_mark(**before) && before.width() != Some(0))
        .is_some_and(|ridden| wide(*ridden))
}

/// The script `each` is a letter of, where it is one a mark of that
/// script may ride: one its words are [`spelt`] with that isn't a sign
/// drawn on what's before it, nor one a terminal gives no cell.
fn letter(each: char) -> Option<Script> {
    spelt(each).filter(|_| !joins_back(each))
}

/// The script whose words `each` spells as a letter: a letter by the
/// tables the Rust toolchain carries, not itself a mark, written as
/// itself, and of one script. A letter of every script, as a modifier
/// apostrophe is, is of none, nor is one of a script Unicode doesn't
/// know yet.
fn spelt(each: char) -> Option<Script> {
    let script = each.script();
    (each.is_alphabetic()
        && !is_combining_mark(each)
        && !matches!(script, Script::Common | Script::Inherited | Script::Unknown)
        && escaped(each).chars().eq([each]))
    .then_some(script)
}

/// Whether `first` and `then`, with `last` after them if there is one,
/// are drawn as one character, as Unicode's rules for where a drawn
/// character ends (UAX #29, its extended grapheme clusters) say, by the
/// tables unicode-segmentation carries.
fn drawn_as_one(first: char, then: char, last: Option<char>) -> bool {
    // Three characters at most, four bytes each, so nothing is
    // allocated for a question asked several times of every character.
    let mut together = [0; 12];
    let mut end = 0;
    for each in [Some(first), Some(then), last].into_iter().flatten() {
        end += each.encode_utf8(&mut together[end..]).len();
    }
    str::from_utf8(&together[..end]).is_ok_and(|together| together.graphemes(true).nth(1).is_none())
}

/// Whether `each` is drawn on the character before it, whatever that
/// is: a mark, a joiner, a tone, or a sign Unicode counts a letter, as
/// Thai's sara am is, all of which Unicode's rules join to it; or one a
/// terminal gives no cell, as a Hangul vowel or final apart from its
/// syllable is, which it draws in the cell before, whatever those rules
/// say. After a letter of ours it would be drawn as one with it.
fn joins_back(each: char) -> bool {
    drawn_as_one('x', each, None) || each.width() == Some(0)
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
