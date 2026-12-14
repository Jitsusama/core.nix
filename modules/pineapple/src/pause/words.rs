//! The words a journal line is told in: what another machine or
//! systemd said made plain and short, so it can't write lines of its
//! own, and why a step failed in one line.

use terminal_kit::layout::{blanked, spaced};

pub(super) fn and(names: &[&str]) -> String {
    let plain: Vec<String> = names.iter().map(|name| one_line(name, " ")).collect();
    listed(&plain)
}

/// `parts` as a line lists them, each as it stands: what is already
/// said plain and short, and longer than one name may be, isn't cut
/// again.
pub(super) fn listed(parts: &[String]) -> String {
    match parts {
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

/// The most characters a line [`said`](super::said) keeps, however many
/// machines it names: each part is cut to [`SAID_MOST`], and thirty-odd
/// of them in characters four bytes wide would pass journald's 48K a
/// line.
pub const LINE_MOST: usize = 8_000;

/// The most characters of names [`named`] tells, five parts' worth: a
/// line that names them has its cause and its count beside them, and
/// one [`said`](super::said) cuts to [`LINE_MOST`] has other machines'
/// parts too, which names given the whole of it would push out.
const NAMES_MOST: usize = 2_000;

/// `said` on one short line, as the journal is told what another machine
/// said or calls itself: each run of characters that [`breaks`] becomes
/// `gap`, so its words can't write journal lines or priorities of their
/// own or turn the line around as it's read, and past [`SAID_MOST`]
/// characters only its start and its end are kept.
#[must_use]
pub fn one_line(said: &str, gap: &str) -> String {
    cut(plain(said, gap), SAID_MOST)
}

/// `word` as a person types it at a shell: as it is where it holds
/// only letters, digits, dots, dashes and underscores, and in single
/// quotes otherwise.
#[must_use]
pub fn typed(word: &str) -> String {
    let plain = |one: char| one.is_ascii_alphanumeric() || "._-".contains(one);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        quoted(word)
    }
}

/// A machine's `name` as a line says it beside words of its own:
/// plain and on one line, each run of blanks and of what is never
/// drawn closed ([`closed`]) before it is kept short, so a run
/// counts as one blank toward what is kept, and as nothing at either
/// end, and a name of them alone isn't said as the mark of a cut; in
/// quotes where it is more than a word of letters, digits, dots,
/// dashes and underscores, as one that was cut is, so a name of more
/// than a word can't pass for the line's own words, unless it holds
/// a single quote, which closes those quotes as sh writes one,
/// though a name that is such a word is said bare, whatever word it
/// is; and said as nameless where nothing of it is drawn.
pub(super) fn machine(name: &str) -> String {
    let plain = cut(closed(name), SAID_MOST);
    if plain.is_empty() {
        NAMELESS.to_owned()
    } else {
        typed(&plain)
    }
}

/// What a machine of whose name nothing is drawn is said as.
pub(super) const NAMELESS: &str = "a machine with no name to go by";

/// A realm's `name` as a line says it beside words of its own, as
/// [`machine`] says a machine's: each run of blanks and of what is
/// never drawn closed before it is kept short, and in quotes where
/// it is more than such a word, so a realm of more than a word
/// can't pass for the line's own words or for a second machine's,
/// unless it holds a single quote, and two that close alike are
/// said alike, whatever each is drawn as: a character never drawn
/// closes to a blank, so `work` with one inside is said as two
/// words. One nothing of which is drawn is said as empty quotes.
pub(super) fn realm(name: &str) -> String {
    typed(&cut(closed(name), SAID_MOST))
}

/// `text` as one word for sh, in single quotes.
pub(super) fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// `said` with each run of characters that [`breaks`] told as `gap`,
/// whole however long it is.
fn plain(said: &str, gap: &str) -> String {
    said.split(breaks)
        .filter(|piece| !piece.is_empty())
        .collect::<Vec<_>>()
        .join(gap)
}

/// `said` whole on one line, as a path another left among the stops
/// is told with why it couldn't be read: a blank where anything that
/// [`breaks`] stood, a blank too where the terminal kit keeps a
/// character from a terminal or where one stood that is [`unseen`],
/// and then laid out as the kit lays out words from outside. Each run
/// of blanks, of whatever kind, is closed to one space, a blank at
/// either end goes, and so does a word between two blanks that draws
/// nothing. No character that stood between two words is taken out
/// without a blank left there, so a name that differs from a
/// record's by a character the kit keeps from a terminal, a soft
/// hyphen, a selector or a vowel's filler isn't said as the
/// record's; a name holding any of these is said near enough to find
/// it by, not to the letter. A mark drawn onto the letter before it,
/// and any other character neither rule names, is said as it comes,
/// whatever a terminal makes of it. The list of stops draws its
/// words through the kit, which changes nothing of what this answers, so a
/// press's warning, a look's of what a stop paused and a resume's
/// line say a path as the list does, to the character, and none pads
/// a line to where a terminal wraps it into a row of its own.
pub(super) fn closed(said: &str) -> String {
    spaced(&blanked(&plain(said, " ")).replace(unseen, " "))
}

/// Whether a character another machine says breaks its words rather than
/// being shown: a control character, which can end a journal line or
/// move a terminal's cursor, or one that is never drawn but changes how
/// the rest reads, a direction mark, override or isolate, a zero-width
/// one, a line or paragraph separator, or a tag; or one that is a
/// [`noncharacter`], which hides the whole line from who reads the
/// journal.
fn breaks(character: char) -> bool {
    character.is_control()
        || noncharacter(character)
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

/// Whether Unicode sets `character` aside as never a character: the
/// last two of each plane and the thirty-two from U+FDD0. journald
/// keeps a line holding one, and journalctl shows the line as
/// `[NNB blob data]` in place of its words unless asked for all of
/// it, as it does one holding a control character other than a tab,
/// so a name holding one would hide the only line that tells of it.
fn noncharacter(character: char) -> bool {
    let code = u32::from(character);
    (0xFDD0..=0xFDEF).contains(&code) || code & 0xFFFE == 0xFFFE
}

/// What stands where [`cut`] took the middle of a part out.
pub(super) const CUT: &str = " ... ";

/// `whole` as it is when it holds at most `most` characters, and past
/// that its start and its last [`SAID_LAST`] characters with [`CUT`]
/// between them, counted by character so no cut lands inside one.
pub(super) fn cut(whole: String, most: usize) -> String {
    let count = whole.chars().count();
    if count <= most {
        return whole;
    }
    let start: String = whole.chars().take(most - SAID_LAST).collect();
    let end: String = whole.chars().skip(count - SAID_LAST).collect();
    format!("{start}{CUT}{end}")
}

/// `line` without each terminal sequence in it that is whole: one that
/// opens with an escape and `[` and runs through its parameters to the
/// character that ends it, as a colour or a cursor's move is asked, or
/// one that opens with an escape and `]` and runs to a bell or to an
/// escape and `\`, as a title or a link is. A terminal draws none of
/// one, so with only its escape taken out the rest would stand in the
/// line as words. One that doesn't end in the line is left for
/// [`one_line`] to make plain, as is an escape that opens neither; so
/// given more than a line, as [`super::units`] gives it all a run said,
/// no title or link runs on from one line to take the next out.
///
/// A parameter is a digit or one of `:;<=>?`, and nothing else may
/// stand before the end: a run cut off inside a sequence is told with
/// how it ended set after it, a blank first, and a blank read as part
/// of one would let what the run left open take the start of those
/// words out. So the few sequences that hold a blank or a mark before
/// their end, as a cursor's shape does, are left as an unended one is.
pub(super) fn unsequenced(line: &str) -> String {
    let mut kept = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find('\u{1b}') {
        kept.push_str(&rest[..at]);
        let taken = sequence(&rest[at..]).unwrap_or_else(|| {
            kept.push('\u{1b}');
            1
        });
        rest = &rest[at + taken..];
    }
    kept.push_str(rest);
    kept
}

/// How many bytes the whole terminal sequence that `from` opens with
/// holds, where it opens with one, as [`unsequenced`] reads them.
fn sequence(from: &str) -> Option<usize> {
    let opened = from.strip_prefix('\u{1b}')?;
    if let Some(asked) = opened.strip_prefix('[') {
        let ends = asked.find(|character| !matches!(character, '0'..='?'))?;
        let last = asked[ends..].chars().next()?;
        return matches!(last, '@'..='~').then_some(2 + ends + 1);
    }
    let named = opened.strip_prefix(']')?;
    let ends = named.find(['\u{7}', '\u{1b}', '\n'])?;
    match &named.as_bytes()[ends..] {
        [7, ..] => Some(2 + ends + 1),
        [0x1b, b'\\', ..] => Some(2 + ends + 2),
        _ => None,
    }
}

/// Whether a character is never drawn though it [`breaks`] nothing: a
/// soft hyphen, a selector of how the character before it is drawn,
/// a filler that stands for a Hangul letter that isn't there, the
/// vowel's being one the kit lets by to shape that script and which
/// draws nothing after a letter of another, or the Braille pattern
/// of no dots. The kit blanks or splits on each of the last but the
/// vowel's filler, so naming them here changes nothing [`closed`]
/// answers: it has a line of nothing else say nothing ([`says`]).
fn unseen(character: char) -> bool {
    matches!(
        character,
        '\u{AD}'
            | '\u{115F}'
            | '\u{1160}'
            | '\u{180B}'..='\u{180D}'
            | '\u{180F}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FFA0}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

/// Whether a line of what a run said says something once made plain:
/// one of nothing but blanks, terminal sequences as [`unsequenced`]
/// takes them out, and characters that [`breaks`] or are [`unseen`]
/// says nothing, however long it is and though blanks stand between
/// two never drawn. It is asked of the line as it stands, since one
/// cut to [`SAID_MOST`] holds the marks of its cut.
pub(super) fn says(line: &str) -> bool {
    let drawn = |character: char| !character.is_whitespace() && !unseen(character);
    unsequenced(line)
        .split(breaks)
        .any(|piece| piece.chars().any(drawn))
}

/// That the machine couldn't `what`, and the first line of `why` that
/// [`says`] something, made plain and without its terminal sequences,
/// as [`unsequenced`] takes them out: a line that says nothing, ahead
/// of the cause, would be told as no cause at all. Where no line says
/// a thing, it failed.
pub(super) fn couldnt(what: &str, why: &str) -> String {
    let why = why.lines().find(|line| says(line)).map_or_else(
        || "it failed".to_owned(),
        |line| one_line(unsequenced(line).trim(), " ").trim().to_owned(),
    );
    format!("couldn't {what}: {why}")
}

/// `one` and `other` as a single cause with `joiner` between them, for
/// [`couldnt`] to tell: each is made plain, without its terminal
/// sequences, and where the two pass what [`SAID_MOST`] leaves beside
/// the joiner, each is cut on its own, to half of that and whatever
/// the other leaves of its half, so the whole is within what `couldnt`
/// keeps of a cause and it cuts nothing more. Cut as one part, a long
/// `one` took its own end and the joiner out, and the line read as one
/// cause. The joiner is one of the callers' own, short enough that a
/// half holds a cut part's start, [`CUT`] and its end.
pub(super) fn both(one: &str, joiner: &str, other: &str) -> String {
    let part = |said: &str| plain(&unsequenced(said), " ").trim().to_owned();
    let (one, other) = (part(one), part(other));
    let room = SAID_MOST - joiner.chars().count();
    debug_assert!(
        room / 2 >= SAID_LAST + CUT.len(),
        "a joiner leaves each half room for a cut part: {joiner}"
    );
    let fit = |part: String, most: usize| {
        if part.chars().count() <= most {
            return part;
        }
        cut(part, most - CUT.len())
    };
    let most = room - other.chars().count().min(room / 2);
    let one = fit(one, most);
    let other = fit(other, room - one.chars().count());
    format!("{one}{joiner}{other}")
}

/// `one` with `after` on a line of its own behind it, for [`one_line`]
/// to tell with `gap` where a line broke. Where the two with the gap
/// between them pass [`SAID_MOST`], `one` is made plain and cut on its
/// own to what `after` leaves of it, so `one_line` cuts nothing more:
/// cut as one part, a long `one` lost its end, how a run ended, to
/// `after`, and `after` its opening words, which say who said it. An
/// `after` that leaves no room for a cut part's start, [`CUT`] and
/// its end leaves the two as they are, for `one_line` to cut whole.
pub(super) fn followed(one: &str, gap: &str, after: &str) -> String {
    let plain_one = plain(one, gap);
    let beside = gap.chars().count() + plain(after, gap).chars().count();
    let room = SAID_MOST.saturating_sub(beside);
    if plain_one.chars().count() <= room || room < SAID_LAST + CUT.len() {
        return format!("{one}\n{after}");
    }
    format!("{}\n{after}", cut(plain_one, room - CUT.len()))
}

/// The most names [`named`] tells before it only counts the rest.
pub(super) const NAMED_MOST: usize = 40;

/// `names` as a journal line tells them, units or timers as systemd or
/// a stop's record names them, or stops by their ids: each made plain by [`one_line`], and
/// only the first of them told, as many as [`NAMED_MOST`] and as fit
/// whole in [`NAMES_MOST`] characters with what parts them, so however
/// much of agents' work runs the line stays one journald keeps whole,
/// and a name can't write a line of its own. Every name not told is
/// counted, so those told and the count are all there were, and no
/// name is told in part past what [`one_line`] keeps of it.
#[must_use]
pub fn named(names: &[String]) -> String {
    let mut told: Vec<String> = Vec::new();
    let mut spent = 0;
    for name in names.iter().take(NAMED_MOST) {
        let plain = one_line(name, " ");
        spent += plain.chars().count() + ", ".len();
        if spent > NAMES_MOST {
            break;
        }
        told.push(plain);
    }
    let listed = told.join(", ");
    match names.len() - told.len() {
        0 => listed,
        more => format!("{listed} and {more} more"),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CUT, NAMED_MOST, SAID_MOST, both, couldnt, followed, named, one_line, unsequenced,
    };

    #[test]
    fn a_cause_is_the_first_line_that_says_something_made_plain() {
        assert_eq!(
            couldnt(
                "stop",
                "\u{200b}\u{1b}\n \t\n\u{200b} \u{1b}\n\u{1b}  its node\u{1b}is gone \nlater"
            ),
            "couldn't stop: its node is gone",
            "lines of nothing drawn, of blanks, and of a blank between two never drawn \
             are passed over for the first that says something, told plain and alone"
        );
        let blanks = " ".repeat(500);
        let between = format!("\u{200b}{blanks}\u{200b}\n{blanks}");
        for nothing in [
            "",
            "\n",
            " \u{200b}\n\u{1b}\u{feff} \n",
            "\u{200b} \u{200b}",
            &between,
        ] {
            assert_eq!(
                couldnt("stop", nothing),
                "couldn't stop: it failed",
                "where no line says a thing, that it failed is all there is, though a \
                 line is longer than is kept of one: {nothing:?}"
            );
        }
        assert_eq!(
            couldnt("stop", &format!("{between}\nits node is gone")),
            "couldn't stop: its node is gone",
            "and lines of blanks past what is kept of one are passed over for the cause"
        );
    }

    #[test]
    fn a_whole_terminal_sequence_is_taken_out_of_a_cause_and_alone_says_nothing() {
        // Each: what a run said, and the cause told of it.
        let rows = [
            (
                "\u{1b}[0m\n \u{1b}[0;1;31mFailed to stop a.timer\u{1b}[m: not loaded\u{1b}[?25h",
                "Failed to stop a.timer: not loaded",
                "a line of nothing but a sequence is passed over, and a colour or a \
                 cursor's is taken whole out of the cause",
            ),
            (
                "\u{1b}[0:9<=>?mits\u{1b}[2@ node\u{1b}[3~ is gone",
                "its node is gone",
                "whichever character of those that end one ends it, whatever parameters \
                 it holds",
            ),
            (
                "\u{1b}]0;a title\u{7}\n\u{1b}]8;;file://a\u{1b}\\its node\u{1b}]8;;\u{7} is gone",
                "its node is gone",
                "so is a title's or a link's, ended by a bell or by an escape and a \
                 backslash",
            ),
            (
                "\u{1b}]0;caf\u{e9}s \u{1f600}\u{7}its n\u{153}ud\
                 \u{1b}]8;;\u{e9}\u{1b}\\\u{e9}t\u{e9}",
                "its n\u{153}ud\u{e9}t\u{e9}",
                "whatever wide characters one holds or stands before, none of them cut",
            ),
            (
                "refused\u{1b}[ (exit status: 1)",
                "refused [ (exit status: 1)",
                "a sequence a run left open takes nothing of how it ended, set after it",
            ),
            (
                "gone\u{1b}[0;1;31 (signal: 9 (SIGKILL))",
                "gone [0;1;31 (signal: 9 (SIGKILL))",
                "whatever parameters it had come to",
            ),
            (
                "its\u{1b}[5 q node\u{1b}[/m",
                "its [5 q node [/m",
                "so one that holds a blank or a mark before its end is left as well",
            ),
            (
                "\u{ad}\u{fe0f} \u{e0100}\nits node is gone",
                "its node is gone",
                "a line of characters never drawn that break nothing is passed over too",
            ),
            (
                "\u{115f}\u{1160} \u{3164}\u{ffa0}\u{2800}\nits node is gone",
                "its node is gone",
                "as is one of fillers and a pattern of no dots, each drawn as a blank",
            ),
            (
                "its\u{1b}[31\nlater",
                "its [31",
                "a sequence the line ends before is left, its escape told as a blank",
            ),
            (
                "its\u{1b}[31\u{e9}node\u{1b}[3\u{1b}[1mis gone",
                "its [31\u{e9}node [3is gone",
                "as is one that something other than its end breaks off",
            ),
            (
                "its\u{1b}]0;node\u{1b}is\u{1b}]gone",
                "its ]0;node is ]gone",
                "and a title that an escape alone breaks off, or the line ends before",
            ),
            (
                "\u{1b}(Bits node\u{1b}",
                "(Bits node",
                "an escape that opens neither kind is told as a blank and no more taken",
            ),
        ];
        for (said, cause, why) in rows {
            assert_eq!(
                couldnt("stop", said),
                format!("couldn't stop: {cause}"),
                "{why}"
            );
        }
        for lines in [
            "a\u{1b}]0;b\nc\u{7}d",
            "a\u{1b}]8;;b\r\nc\u{1b}\\d",
            "a\u{1b}]0;b\n\\c\u{7}",
        ] {
            assert_eq!(
                unsequenced(lines),
                lines,
                "and given more than a line, a title or a link left open on one takes \
                 nothing of the next out, whatever ends one there"
            );
        }
    }

    #[test]
    fn what_follows_a_cause_is_kept_whole_and_the_cause_keeps_how_it_ended() {
        let after = "its node, asked first, said it keeps no folder (exit status: 78)";
        let short = "refused here\nfatal: no";
        assert_eq!(
            followed(short, "; ", after),
            format!("{short}\n{after}"),
            "the two as they are where they fit"
        );
        let ended = "(exit status: 255)";
        let long = format!("a{}\n{ended}", "\u{e9}".repeat(SAID_MOST));
        let told = one_line(&followed(&long, "; ", after), "; ");
        let kept = SAID_MOST - "; ".len() - after.len() - CUT.len() - 100;
        assert_eq!(
            (told.as_str(), told.chars().count()),
            (
                format!(
                    "a{} ... {}; {ended}; {after}",
                    "\u{e9}".repeat(kept - 1),
                    "\u{e9}".repeat(100 - "; ".len() - ended.len())
                )
                .as_str(),
                SAID_MOST
            ),
            "a long cause is cut on its own, to what the other leaves: its start and how \
             it ended stay, and what follows is told whole, its opening with it"
        );
        let wide = "x".repeat(SAID_MOST - "; ".len() - 100 - CUT.len() + 1);
        assert_eq!(
            followed(&long, "; ", &wide),
            format!("{long}\n{wide}"),
            "one that leaves a cut cause no room leaves the two as they are"
        );
        let fits = "x".repeat(SAID_MOST - "; ".len() - 100 - CUT.len());
        assert!(
            followed(&long, "; ", &fits).ends_with(&format!(
                " ... {}; {ended}\n{fits}",
                "\u{e9}".repeat(100 - "; ".len() - ended.len())
            )),
            "and one that leaves just that much is told after the cause cut"
        );
    }

    #[test]
    fn each_part_of_a_joined_cause_is_cut_on_its_own_so_what_joins_them_stays() {
        let long = "\u{e9}".repeat(500);
        let (one, other) = (format!("a{long}b"), format!("c{long}d"));
        for (joiner, kept) in [
            (", and ", 92),
            (", and systemd wouldn't show which are left: ", 73),
        ] {
            let part = |ends: [&str; 2]| {
                let [first, last] = ends;
                let start = "\u{e9}".repeat(kept - 1);
                format!("{first}{start} ... {}{last}", "\u{e9}".repeat(99))
            };
            let told = both(&one, joiner, &other);
            assert_eq!(
                (told.as_str(), told.chars().count()),
                (
                    format!("{}{joiner}{}", part(["a", "b"]), part(["c", "d"])).as_str(),
                    SAID_MOST
                ),
                "each long part keeps its start and its end, and with what joins them \
                 they come to the most a cause is told in"
            );
            assert_eq!(
                couldnt("stop", &told),
                format!("couldn't stop: {told}"),
                "so the cause is told whole, and nothing of what joins them is cut"
            );
        }
        assert_eq!(
            both("\u{1b}[31m one\tpart \u{1b}[0m", ", and ", "\u{202e}other "),
            "one part, and other",
            "a short part is told whole and plain, without its sequences or the blanks \
             at its ends"
        );
        assert_eq!(
            both("refused\u{1b}]0;", ", and ", "a\u{7}.timer is masked"),
            "refused ]0;, and a .timer is masked",
            "and each part loses its sequences apart, so a title one leaves open takes \
             nothing of what joins them, whatever the other holds"
        );
    }

    #[test]
    fn a_part_is_lent_what_the_part_beside_it_leaves_of_its_half() {
        const LONGER: &str = ", and systemd wouldn't show which are left: ";
        let wide = |ends: [&str; 2], count: usize| {
            let [first, last] = ends;
            format!("{first}{}{last}", "\u{e9}".repeat(count - 2))
        };
        let cut = |ends: [&str; 2], kept: usize| {
            let [first, last] = ends;
            let start = "\u{e9}".repeat(kept - 1);
            format!("{first}{start} ... {}{last}", "\u{e9}".repeat(99))
        };
        let (ab, cd) = (["a", "b"], ["c", "d"]);
        // Each: how long each part is, then what is told of each, a
        // part told whole as none, else how much of its start is kept.
        // Beside ", and " two parts have 394 characters between them.
        let rows = [
            ((250, 144), (None, None), "two that just fit are told whole"),
            ((7, 387), (None, None), "whichever of them is the long one"),
            (
                (250, 145),
                (Some(144), None),
                "one past what the other leaves is cut to that, the other whole",
            ),
            (
                (10, 500),
                (None, Some(279)),
                "a long second part is lent all a short first leaves",
            ),
            (
                (500, 10),
                (Some(279), None),
                "as a long first is all a short second leaves",
            ),
            (
                (198, 197),
                (Some(92), None),
                "and one a character past its half, beside one that fills its own, is cut",
            ),
            ((197, 198), (None, Some(92)), "whichever of them it is"),
        ];
        // Beside the longer joiner they have 356, so half is 178.
        let longer = [
            (
                (10, 500),
                (None, Some(241)),
                "beside a longer joiner a part is lent what is left of less",
            ),
            (
                (179, 178),
                (Some(73), None),
                "and is cut a character past a half that is less",
            ),
        ];
        let rows = rows.map(|row| (", and ", row));
        let longer = longer.map(|row| (LONGER, row));
        for (joiner, ((first, second), (kept, other), why)) in rows.into_iter().chain(longer) {
            let told = both(&wide(ab, first), joiner, &wide(cd, second));
            let one = kept.map_or_else(|| wide(ab, first), |kept| cut(ab, kept));
            let two = other.map_or_else(|| wide(cd, second), |kept| cut(cd, kept));
            assert_eq!(
                told,
                format!("{one}{joiner}{two}"),
                "{why}: {first}, {second}"
            );
            assert!(
                told.chars().count() <= SAID_MOST,
                "and the whole is never past the most a cause is told in: {first}, {second}"
            );
            assert_eq!(
                couldnt("stop", &told),
                format!("couldn't stop: {told}"),
                "so nothing more is cut of it: {first}, {second}"
            );
        }
    }

    /// Whether journalctl shows a line holding the character of this
    /// code as `[NNB blob data]` in place of its words: systemd's own
    /// rule for a message it prints (`utf8_is_printable_newline` in
    /// its src/basic/utf8.c), which a probe of each arm and of what
    /// stands beside it agreed with on systemd 262.
    fn hides_its_line(code: u32) -> bool {
        let control =
            (code < 0x20 && code != 0x09 && code != 0x0A) || (0x7F..=0x9F).contains(&code);
        control || (0xFDD0..0xFDF0).contains(&code) || code % 0x1_0000 >= 0xFFFE
    }

    #[test]
    fn no_character_that_hides_a_line_from_who_reads_the_journal_is_kept_in_one() {
        let kept: Vec<char> = (0..=0x0010_FFFF)
            .filter(|code| hides_its_line(*code))
            .filter_map(char::from_u32)
            .filter(|one| one_line(&format!("a{one}b"), " ") != "a b")
            .collect();
        assert!(
            kept.is_empty(),
            "journalctl shows a line holding a control character but a tab, or one \
             Unicode sets aside as no character, as blob data, so each breaks what \
             another machine says as a line's end does; these were kept: {kept:?}"
        );
        for beside in [
            '\u{fdcf}',
            '\u{fdf0}',
            '\u{fffc}',
            '\u{fffd}',
            '\u{1fffd}',
            '\u{20000}',
            '\u{10fffd}',
        ] {
            let said = format!("a{beside}b");
            assert_eq!(
                one_line(&said, " "),
                said,
                "what stands beside one set aside is a character, and is told as it comes"
            );
        }
    }

    #[test]
    fn a_word_is_typed_bare_only_where_no_shell_reads_more_into_it() {
        assert_eq!(
            [
                "stop-all-1",
                "a.b_C",
                "",
                "a room",
                "it's",
                "a;b",
                "$HOME",
                "caf\u{e9}"
            ]
            .map(super::typed),
            [
                "stop-all-1",
                "a.b_C",
                "''",
                "'a room'",
                "'it'\\''s'",
                "'a;b'",
                "'$HOME'",
                "'caf\u{e9}'"
            ],
            "letters, digits, dots, dashes and underscores of the plain alphabet stay \
             bare; an empty word, and one holding anything else, is one word in quotes"
        );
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
        // Names of 398 characters come, with what parts them, to the
        // most told in five, and names of 400 pass it in five.
        for (long, fit) in [(398, 5), (400, 4)] {
            let wide: Vec<String> = (0..NAMED_MOST)
                .map(|n| format!("{n:0>2}{}", "\u{e9}".repeat(long - 2)))
                .collect();
            assert_eq!(
                named(&wide),
                format!("{} and {} more", wide[..fit].join(", "), NAMED_MOST - fit),
                "of long names only as many as fit whole are told, none in part, and \
                 every one untold is counted: {long}"
            );
        }
        let long = "\u{e9}".repeat(3_000);
        assert_eq!(
            named(&[long.clone(), "b.scope".to_owned()]),
            format!("{}, b.scope", super::one_line(&long, " ")),
            "and a name longer than all a line tells is cut as any part is, so the \
             first is always named"
        );
    }
}
