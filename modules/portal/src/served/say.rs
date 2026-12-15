//! A line said at the window's own socket: the second ask of a
//! window's own in the house's interface. A program of his that
//! brought the window up and then has something to tell him, as a
//! launcher whose row brought no cell has, asks the window to say
//! one line on its row, where he is already looking.
//!
//! The words are a program's and are drawn on a row he reads as
//! the window's, so what they may be is an allow-list and nothing
//! is mended: letters and figures of any script, the plain space,
//! the punctuation a keyboard has and the few marks a sentence of
//! the house is written with. Anything else refuses the line
//! whole, so no character that moves a cursor, turns a line about
//! or hides one is ever handed to the window, and a caller learns
//! at once that its words were not said rather than said in part.
//!
//! A window takes a few lines a minute and no more: each takes
//! his eye, and a program that says without end would hold the
//! row. The count is the socket's, apart from the shows it holds.
//!
//! A line is held to whom a show is held: who asked is read
//! before the words are, a pi session's is refused as its show
//! is, and the journal says who asked and why and never the
//! words, which a refused session chose; his own program's line
//! refused for its words is said there the same way, so a caller
//! that says nothing of a refusal still leaves a trace. The window is told a
//! line it may say and says what came of it as it does of a
//! show: one it lets go unheard is `no-answer` at once, and its
//! silence is `too-slow`, after which the line may yet be said.

use std::collections::VecDeque;
use std::ops::RangeInclusive;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use daemon_serve::asks::error;
use serde_json::{Value, json};
use unicode_width::UnicodeWidthChar;
use who_asked::{Asker, Refused};

use super::KIND;
use super::pace::{Kind, Pace, counted};
use super::show::{BUSY, NO_ANSWER};
use crate::door::{Code, Line, Outside};
use crate::journal::Journal;

/// The ask's name.
pub(super) const ASK: &str = "say";

/// The code of words a row doesn't take.
const BAD_WORDS: &str = "bad-words";

/// What an ask whose words are no line is told a line is.
const NO_LINE: &str = "say takes one line of 1 to 80 characters: letters, figures, plain spaces, \
    a keyboard's punctuation and \u{ab} \u{bb} \u{2018} \u{2019} \u{201c} \u{201d} \u{2013} \
    \u{2014} \u{2026} \u{b7}, with no space first or last; nothing was said, so say it again \
    within that";

/// Why a line of words no row takes was refused, as the journal
/// says it beside the process that asked, and never the words.
const UNSAYABLE: &str = "its words are no one line a row takes";

/// Why a line past the most a window takes was refused, as the
/// journal says it beside the process that asked.
const OFTEN: &str = "this window took six lines in the last minute";

/// The same for whoever reads the answer, with a way on.
const TOO_OFTEN: &str = "this window took six lines in the last minute and takes no more until \
    one of them is a minute old, so this one was not said; say it again then";

/// What a line the window let go unheard is answered.
const UNHEARD: &str = "this window let the line go unsaid, as one that is ending does; list \
    the kind \"window\" to find another, or say it again";

/// What a line the window said nothing of in time is answered.
const SILENT: &str = "this window said nothing in five seconds, so the line may yet be said on \
    its row; say it again where a line said twice does no harm";

/// What a line the window heard and refused is answered: the
/// socket's own words, whatever the window's were.
const HEARD: &str = "this window heard the line and did not say it; say it again";

/// The most characters of a line: a wide row's worth beside the
/// mark that says whose it is. A narrower row sheds the words and
/// keeps the mark, and `:messages` reads them back.
const LONGEST: usize = 80;

/// The marks a line may hold beside a keyboard's: those a sentence
/// of the house is written with.
const MARKS: &str = "\u{ab}\u{bb}\u{2018}\u{2019}\u{201c}\u{201d}\u{2013}\u{2014}\u{2026}\u{b7}";

/// Letters by their class that draw as nothing: fillers of one
/// script, which would pass for space a line may not begin with.
const FILLERS: &str = "\u{115f}\u{1160}\u{3164}\u{ffa0}";

/// Letters and figures by their class that are drawn in a ring or
/// a square, some of them as pictures: the two blocks of enclosed
/// letters and figures.
const ENCLOSED: [RangeInclusive<char>; 2] = ['\u{2460}'..='\u{24ff}', '\u{1f100}'..='\u{1f2ff}'];

/// One more letter by its class that a terminal may draw as a
/// picture: the sign for information.
const SIGN: char = '\u{2139}';

/// The most lines a window takes in any [`SPAN`].
const LINES: usize = 6;

/// How long a line taken counts against the next.
const SPAN: Duration = Duration::from_secs(60);

/// Whether `words` are a line the window says as it was asked:
/// one to [`LONGEST`] characters, each a letter or a figure of any
/// script, a plain space, a keyboard's punctuation or one of
/// [`MARKS`], and neither begun nor ended with a space. A letter
/// counts as written in one character: one sent as a base and a
/// mark apart is refused, since a mark alone is no letter. Some
/// marks are listed as letters all the same, so a letter must
/// draw in a cell of its own as well: one the row's measure gives
/// no width stacks on the letter before it, and is refused. So is
/// one of [`ENCLOSED`] and [`SIGN`], which are pictures to the eye
/// whatever their class.
pub(super) fn sayable(words: &str) -> bool {
    let drawn = |c: char| c.width().is_some_and(|cells| cells > 0);
    let pictured = |c: char| c == SIGN || ENCLOSED.iter().any(|block| block.contains(&c));
    let plain = |c: char| drawn(c) && !pictured(c) && !FILLERS.contains(c);
    let letter = |c: char| c.is_alphanumeric() && plain(c);
    let taken = |c: char| letter(c) || c == ' ' || c.is_ascii_punctuation() || MARKS.contains(c);
    let spaced = words.starts_with(' ') || words.ends_with(' ');
    let long = words.chars().count();
    (1..=LONGEST).contains(&long) && !spaced && words.chars().all(taken)
}

/// When the window took each of its last lines, so that it takes
/// no more than [`LINES`] in any [`SPAN`].
#[derive(Debug, Default)]
pub(super) struct Rate(Mutex<VecDeque<Instant>>);

impl Rate {
    /// Whether the window takes one line more at `now`, which is
    /// then counted: not where it took [`LINES`] less than a
    /// [`SPAN`] ago, and a line turned away is not counted.
    pub(super) fn room(&self, now: Instant) -> bool {
        // A count is whole whatever thread died holding it.
        let mut taken = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let aged = |at: &Instant| now.saturating_duration_since(*at) >= SPAN;
        while taken.front().is_some_and(aged) {
            taken.pop_front();
        }
        if taken.len() >= LINES {
            return false;
        }
        taken.push_back(now);
        true
    }
}

/// What a line refused for who asked it is answered, without its
/// id: `by` asked it and `why` says what it is refused for. The
/// journal is told who asked and why, and never the words, which
/// are a refused session's to choose; once a minute at most, by
/// `pace` as it stands at `now`.
pub(super) fn refused(
    journal: &Journal,
    pace: &Pace,
    by: &Asker,
    why: &Refused,
    now: Instant,
) -> Value {
    if let Some(unsaid) = pace.due(Kind::Line, now) {
        let process = by.caller.as_ref().map(|caller| caller.process);
        journal.say_refused(process, &counted(&why.journalled(), unsaid));
    }
    who_asked::line::refusal(why)
}

/// Why a line was turned away with the window told nothing of it,
/// where who asked it was the person's own.
#[derive(Clone, Copy, Debug)]
pub(super) enum Turned {
    /// Its words are no one line a row takes.
    Words,
    /// The window took all the lines it takes in a minute.
    Often,
}

/// Says in the journal that a line the process `by` asked for was
/// turned away, and `why`; once a minute at most for each reason,
/// by `pace` as it stands at `now`, and never the line's words.
pub(super) fn turned_away(
    journal: &Journal,
    pace: &Pace,
    by: Option<u32>,
    why: Turned,
    now: Instant,
) {
    let (kind, why) = match why {
        Turned::Words => (Kind::Words, UNSAYABLE),
        Turned::Often => (Kind::Often, OFTEN),
    };
    if let Some(unsaid) = pace.due(kind, now) {
        journal.say_refused(by, &counted(why, unsaid));
    }
}

/// What `said`, a line the process `by` asked for at `now`, is
/// answered, without its id: the window is told of it through
/// `tell` where its words are a line and the window, by `rate`,
/// takes one more, and is given `patience` to say what came of
/// it. Where it is turned away first, `turned` is told why.
pub(super) fn answer(
    said: &Value,
    by: Option<u32>,
    now: Instant,
    patience: Duration,
    rate: &Rate,
    tell: &dyn Fn(Outside),
    turned: &dyn Fn(Turned),
) -> Value {
    let refused = |code: &str, why: &str| error(&Value::Null, code, why);
    let words = said["words"].as_str();
    let Some(words) = words.filter(|words| sayable(words)) else {
        turned(Turned::Words);
        return refused(BAD_WORDS, NO_LINE);
    };
    if !rate.room(now) {
        turned(Turned::Often);
        return refused(BUSY, TOO_OFTEN);
    }
    let (answer, answered) = mpsc::channel();
    tell(Outside::Say(Line {
        words: words.to_owned(),
        by,
        at: now,
        answer,
    }));
    match answered.recv_timeout(patience) {
        Ok(Ok(())) => {
            let key = format!("{KIND}:{}", std::process::id());
            json!({"said": {"window": key}})
        }
        Ok(Err(refusal)) => refused(refusal.code.word(), HEARD),
        // The window let the line go and will say nothing of it.
        Err(RecvTimeoutError::Disconnected) => refused(NO_ANSWER, UNHEARD),
        Err(RecvTimeoutError::Timeout) => refused(Code::TooLate.word(), SILENT),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_one_to_eighty_characters_however_many_bytes_each_is() {
        assert!(sayable("a"), "one letter");
        assert!(sayable(&"a".repeat(80)), "eighty letters");
        assert!(sayable(&"\u{e9}".repeat(80)), "eighty of two bytes each");
        assert!(!sayable(""), "no word at all");
        assert!(!sayable(&"a".repeat(81)), "eighty-one letters");
        assert!(!sayable(&"\u{e9}".repeat(81)), "eighty-one of two bytes");
    }

    #[test]
    fn a_line_holds_letters_figures_spaces_and_a_sentence_s_marks() {
        let plain = "Reopen brought no cell: its pi ended at once (exit 1), try `pi -r`?";
        assert!(sayable(plain), "a keyboard's letters and punctuation");
        let house = "\u{ab}up \u{b7} not raised\u{bb} \u{2014} \u{201c}so\u{201d}\u{2026} \
                     it\u{2019}s \u{2018}here\u{2019} \u{2013} ok";
        assert!(sayable(house), "the marks a sentence of the house holds");
        let scripts = "na\u{ef}ve caf\u{e9} \u{65e5}\u{672c}\u{8a9e} \
                       \u{3a9}\u{3bc}\u{3ad}\u{3b3}\u{3b1} 123 \u{bd}";
        assert!(sayable(scripts), "letters and figures of other scripts");
    }

    #[test]
    fn a_line_with_anything_else_in_it_is_no_line() {
        let refused = [
            ("a\nb", "a new line"),
            ("a\tb", "a tab"),
            ("a\u{1b}[31mb", "an escape"),
            ("a\u{7f}b", "a delete"),
            ("a\u{85}b", "a control of the upper set"),
            ("a\u{202e}b", "an override of the line's direction"),
            ("a\u{2066}b", "an isolate of the line's direction"),
            ("a\u{200b}b", "a space of no width"),
            ("a\u{200d}b", "a joiner"),
            ("a\u{feff}b", "a byte order mark"),
            ("a\u{ad}b", "a soft hyphen"),
            ("a\u{a0}b", "a space that doesn't break"),
            ("a\u{2028}b", "a line separator"),
            ("a\u{3000}b", "a wide space"),
            ("e\u{301}", "a mark apart from its letter"),
            ("a\u{345}", "a mark below that counts as a letter"),
            ("\u{5d1}\u{5b0}", "a point under a Hebrew letter"),
            ("\u{628}\u{64b}", "a mark over an Arabic letter"),
            ("\u{627}\u{653}", "a mark that stacks on an Arabic letter"),
            ("a\u{115f}b", "a filler that begins a Hangul syllable"),
            ("a\u{1160}b", "a filler in the middle of one"),
            ("a\u{3164}b", "a filler that draws as nothing"),
            ("a\u{ffa0}b", "a filler of half width"),
            ("a\u{1f44d}b", "a picture"),
            ("a\u{1f170}b", "a squared letter that draws as a picture"),
            ("a\u{1f150}b", "a letter in a black circle"),
            ("a\u{24c2}b", "a circled letter that draws as a picture"),
            ("a\u{2460}b", "a circled figure"),
            ("a\u{2139}b", "a letter that draws as a sign"),
        ];
        for (words, what) in refused {
            assert!(!sayable(words), "{what} was taken");
        }
    }

    #[test]
    fn a_line_neither_begins_nor_ends_with_a_space_and_is_not_spaces_alone() {
        assert!(sayable("a b"), "a space between words");
        assert!(!sayable(" "), "a space alone");
        assert!(!sayable("   "), "spaces alone");
        assert!(!sayable(" a"), "begun with a space");
        assert!(!sayable("a "), "ended with a space");
    }

    #[test]
    fn a_window_takes_six_lines_in_any_minute_and_counts_none_it_turned_away() {
        let rate = Rate::default();
        let began = Instant::now();
        let after = |seconds: u64| began + Duration::from_secs(seconds);
        for nth in 0..6 {
            assert!(rate.room(after(nth * 10)), "the line at {nth}0 s");
        }
        assert!(!rate.room(after(55)), "a seventh inside the minute");
        let nearly = began + Duration::from_millis(59_999);
        assert!(
            !rate.room(nearly),
            "one a moment before the first is a minute old"
        );
        // The two turned away took no place: the first has aged out.
        assert!(rate.room(after(60)), "one as the first is a minute old");
        assert!(
            !rate.room(after(61)),
            "one more while five and that one stand"
        );
        assert!(rate.room(after(70)), "one as the second is a minute old");
    }
}
