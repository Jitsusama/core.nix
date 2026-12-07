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

/// That the machine couldn't `what`, and the first line of `why` that
/// says something once [`one_line`] has made it plain: a line of
/// nothing but blanks and characters never drawn, ahead of the cause,
/// would be told as no cause at all. Where no line says a thing, it
/// failed.
pub(super) fn couldnt(what: &str, why: &str) -> String {
    let why = why
        .lines()
        .map(|line| one_line(line.trim(), " ").trim().to_owned())
        .find(|line| !line.is_empty())
        .unwrap_or_else(|| "it failed".to_owned());
    format!("couldn't {what}: {why}")
}

/// The most names [`named`] tells before it only counts the rest.
pub(super) const NAMED_MOST: usize = 40;

/// `names` as a journal line tells them, units or timers as systemd or
/// a stop's record names them: each made plain by [`one_line`], and
/// past [`NAMED_MOST`] of them the rest only counted, so however much
/// of agents' work runs the line stays one journald keeps whole, and
/// a name can't write a line of its own. Those told are cut to
/// [`LINE_MOST`] characters together, as [`cut`] cuts.
pub(super) fn named(names: &[String]) -> String {
    let plain: Vec<String> = names
        .iter()
        .take(NAMED_MOST)
        .map(|name| one_line(name, " "))
        .collect();
    let told = cut(plain.join(", "), LINE_MOST);
    match names.len().saturating_sub(NAMED_MOST) {
        0 => told,
        more => format!("{told} and {more} more"),
    }
}

#[cfg(test)]
mod tests {
    use super::{LINE_MOST, NAMED_MOST, couldnt, named};

    #[test]
    fn a_cause_is_the_first_line_that_says_something_made_plain() {
        assert_eq!(
            couldnt(
                "stop",
                "\u{200b}\u{1b}\n \t\n  its node\u{1b}is gone \nlater"
            ),
            "couldn't stop: its node is gone",
            "lines of nothing drawn and of blanks are passed over for the first that \
             says something, told plain and alone"
        );
        for nothing in ["", "\n", " \u{200b}\n\u{1b}\u{feff} \n"] {
            assert_eq!(
                couldnt("stop", nothing),
                "couldn't stop: it failed",
                "where no line says a thing, that it failed is all there is: {nothing:?}"
            );
        }
    }

    #[test]
    fn names_are_told_plain_and_past_the_most_only_counted() {
        let names: Vec<String> = (0..NAMED_MOST + 3)
            .map(|n| format!("work-{n}.scope"))
            .collect();
        let most = names[..NAMED_MOST].join(", ");
        assert_eq!(
            (named(&[]), named(&names[..NAMED_MOST]), named(&names)),
            (String::new(), most.clone(), format!("{most} and 3 more")),
            "as many as a line names are each told, and those past them counted"
        );
        assert_eq!(
            named(&["a\nb.scope".to_owned(), "c\u{202e}.timer".to_owned()]),
            "a b.scope, c .timer",
            "a name's line break, and a mark that turns the line, are each told as a blank"
        );
        let wide: Vec<String> = vec!["\u{e9}".repeat(400); NAMED_MOST + 1];
        let told = named(&wide);
        assert!(
            told.chars().count() == LINE_MOST + " ... ".len() + " and 1 more".len()
                && told.ends_with("\u{e9} and 1 more"),
            "names that are each as long as one may be are cut together, the count \
             kept: {}",
            told.chars().count()
        );
    }
}
