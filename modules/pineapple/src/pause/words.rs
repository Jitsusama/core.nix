//! The words a journal line is told in: what another machine or
//! systemd said made plain and short, so it can't write lines of its
//! own, and why a step failed in one line.

pub(super) fn and(names: &[&str]) -> String {
    let plain: Vec<String> = names.iter().map(|name| one_line(name, " ")).collect();
    match plain.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The most characters of any one part another machine may shape, its
/// name or its words, that a journal line keeps: well under journald's
/// 48K a line, past which it cuts a record of its own.
pub const SAID_MOST: usize = 400;

/// How many of the last characters of a part cut to [`SAID_MOST`] are
/// kept, since how a run ended, its exit status, is said last.
const SAID_LAST: usize = 100;

/// The most characters a line [`said`] keeps, however many machines it
/// names: each part is cut to [`SAID_MOST`], and thirty-odd of them in
/// characters four bytes wide would pass journald's 48K a line.
pub const LINE_MOST: usize = 8_000;

/// `said` on one short line, as the journal is told what another machine
/// said or calls itself: each run of characters that [`breaks`] becomes
/// `gap`, so its words can't write journal lines or priorities of their
/// own or turn the line around as it's read, and past [`SAID_MOST`]
/// characters only its start and its end are kept.
#[must_use]
pub fn one_line(said: &str, gap: &str) -> String {
    let whole = said
        .split(breaks)
        .filter(|piece| !piece.is_empty())
        .collect::<Vec<_>>()
        .join(gap);
    cut(whole, SAID_MOST)
}

/// Whether a character another machine says breaks its words rather than
/// being shown: a control character, which can end a journal line or
/// move a terminal's cursor, or one that is never drawn but changes how
/// the rest reads, a direction mark, override or isolate, a zero-width
/// one, a line or paragraph separator, or a tag.
fn breaks(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

/// `whole` as it is when it holds at most `most` characters, and past
/// that its start and its last [`SAID_LAST`] characters, counted by
/// character so no cut lands inside one.
pub(super) fn cut(whole: String, most: usize) -> String {
    let count = whole.chars().count();
    if count <= most {
        return whole;
    }
    let start: String = whole.chars().take(most - SAID_LAST).collect();
    let end: String = whole.chars().skip(count - SAID_LAST).collect();
    format!("{start} ... {end}")
}

/// That the machine couldn't `what`, and the first line of `why`.
pub(super) fn couldnt(what: &str, why: &str) -> String {
    let why = one_line(why.lines().next().unwrap_or("it failed").trim(), " ");
    format!("couldn't {what}: {why}")
}
