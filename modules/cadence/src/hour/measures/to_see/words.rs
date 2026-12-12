//! What one landing's line says it gave him: where the line says the
//! words `For the person:`, where his words after them end, and whether
//! they say it gave him nothing.
//!
//! What a landing gave him follows the words `For the person:` where a
//! line says them, and not where it quotes them, a closing mark or a
//! bracket straight after: a hand-off that spoke of a note with no «For
//! the person:» was read as giving him the rest of that sentence. A
//! mark that opens a quote as it closes one closes it where a space, a
//! stop or the line's end follows, so a line that sets the words
//! themselves in such marks and goes on to what it gave him reads as
//! not saying. His words run to the line's link, its end or the mesh's
//! signature, and in a hand-off written on one line to its next
//! heading, a sentence that opens in capitals as `KNOWN WRONG FIRST:`,
//! `REVERT:` and `MERGE 1a2b3c4d` do: three of a day's on 12 December
//! ran two and three thousand characters on. A heading in small letters
//! isn't seen, nor one the sentence before doesn't end with a full
//! stop, nor one word in capitals with no colon and no commit after it.
//! Two words of his in capitals stay his, as a pair of names is, and
//! words of his that open a sentence as a heading does, as `OK: it's
//! saved` would, end there.
//!
//! Words that open with none, nothing, no, not, nil, n/a, na or nope,
//! in whatever marks, say it gave him nothing, so a landing with
//! something for him says that first.
//!
//! Words that open `Nothing to try yet`, or `Nothing to try until`
//! something, in one sentence before their first colon, and then go on
//! to more than another nothing, name what an update brings him, as
//! `Nothing to try yet: after the next update and a :restart, :3b opens
//! buffer 3` does. They gave him that: of a day's landings on 12
//! December, 39 were worded so, most of them the portal's and the
//! desktop's, and read as nothing they laid runs of 14 and 11 to the
//! sessions building what he asked for. Such a landing is judged as it
//! lands, by its words alone. Whatever follows the colon counts: seven
//! of those 39 named a log's line or a job's working, which he won't
//! try, and words can't tell those from a key he will. Nothing here
//! reads whether an update carried what was named, or whether what an
//! `until` waits on is an update at all. The hour's merge-to-on line
//! times a merge to core's main to home's switch, and that only. One
//! that says he sees nothing yet, as ten that day did of groundwork,
//! gave him nothing, and so does a plain `Nothing to try:` with what
//! follows it.

use super::{BY_THE_MESH, Gave};

/// The words a landing's line says what it gave him after.
const FOR_HIM: &str = "For the person:";

/// The mark that closes words opened with `open`, where it opens a quote.
fn closes(open: char) -> Option<char> {
    match open {
        '"' | '`' => Some(open),
        '“' => Some('”'),
        _ => None,
    }
}

/// Where a landing's line stops being his words: its link, the mesh's
/// signature or the line's end.
const STOPS: [&str; 4] = [" https://", " http://", BY_THE_MESH, "\n"];

/// How a sentence ends before the next opens.
const SENTENCE_ENDS: &str = ". ";

/// The fewest letters and figures a commit is named by.
const COMMIT_AT_LEAST: usize = 7;

/// `word` without the marks it stands in, as `**REVERT:**` does.
fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| !c.is_ascii_alphanumeric())
}

/// Whether `word` is a commit as a hand-off names one: the letters and
/// figures of a hash, both among them, whatever marks it stands in. A
/// date's figures are none.
fn a_commit(word: &str) -> bool {
    let bare = bare(word);
    bare.len() >= COMMIT_AT_LEAST
        && bare.chars().all(|c| c.is_ascii_hexdigit())
        && bare.chars().any(|c| c.is_ascii_digit())
        && bare.chars().any(|c| c.is_ascii_alphabetic())
}

/// How many capitals `word` is written in where it is in capitals
/// throughout, whatever marks it stands in and with an apostrophe or a
/// hyphen within, as `WHAT'S` and `KNOWN-WRONG:` are; none where it
/// isn't.
fn capitals(word: &str) -> usize {
    let bare = bare(word);
    let throughout = bare
        .chars()
        .all(|c| c.is_ascii_uppercase() || matches!(c, '\'' | '’' | '-'));
    if throughout {
        bare.chars().filter(char::is_ascii_uppercase).count()
    } else {
        0
    }
}

/// The marks a heading's colon may stand inside, as in `**REVERT:**`.
const SET_IN: [char; 3] = ['*', '_', '`'];

/// The fewest words in capitals that open a heading with no colon, as
/// `THE FIVE TERMS` do: two are a pair of names of his, as `USB HID`.
const HEADING_AT_LEAST: usize = 3;

/// Whether `sentence` opens a hand-off's next heading: with words of
/// two capitals or more, whatever marks stand before them, that end in
/// a colon, as `REVERT:` and `KNOWN WRONG FIRST:` do, that a commit
/// follows, as in `MERGE 1a2b3c4d`, or that are three or more. A word
/// or two in capitals that plain words follow are his, as `JSON output`
/// and `USB HID devices` are, and so are a letter and a colon, as in
/// `A: the first`.
fn opens_a_heading(sentence: &str) -> bool {
    let words = sentence
        .split_whitespace()
        .filter(|word| !bare(word).is_empty());
    let mut run = 0;
    let mut last = "";
    let mut after = None;
    for word in words {
        if capitals(word) < 2 {
            after = Some(word);
            break;
        }
        run += 1;
        last = word;
    }
    run > 0
        && (last.trim_end_matches(SET_IN).ends_with(':')
            || run >= HEADING_AT_LEAST
            || after.is_some_and(a_commit))
}

/// Where in `after` a sentence ends and the next opens a heading.
fn heading(after: &str) -> Option<usize> {
    after
        .match_indices(SENTENCE_ENDS)
        .map(|(at, _)| at)
        .find(|at| opens_a_heading(&after[at + SENTENCE_ENDS.len()..]))
}

/// `after` up to where its line stops being his words: a stop, or the
/// heading a hand-off written on one line goes on to.
fn to_the_stop(after: &str) -> &str {
    let end = STOPS
        .iter()
        .filter_map(|stop| after.find(stop))
        .chain(heading(after))
        .min()
        .unwrap_or(after.len());
    &after[..end]
}

/// His words where `after` opens with a quote of them whole, without its
/// marks. A quote the sentence goes on after, in a small letter, is a
/// name his words open with, as a command's in backticks, and no quote
/// of them. One opened and never closed is his words to the line's stop.
fn quoted(after: &str) -> Option<&str> {
    let open = after.chars().next()?;
    let close = closes(open)?;
    let inside = &after[open.len_utf8()..];
    let Some((inside, rest)) = inside.split_once(close) else {
        return Some(to_the_stop(inside));
    };
    let goes_on = !STOPS.iter().any(|stop| rest.starts_with(stop))
        && rest
            .trim_start()
            .chars()
            .next()
            .is_some_and(char::is_lowercase);
    (!goes_on).then_some(inside)
}

/// The marks that only close a quote of words, or a bracket round them.
const CLOSES: [char; 4] = ['»', '”', ')', ']'];

/// The marks that open a quote as they close one, or stand for a
/// letter left out.
const EITHER: [char; 4] = ['"', '`', '\'', '’'];

/// What follows a mark that closed a quote, where the line goes on.
const GOES_ON: [char; 6] = [',', '.', ';', ')', '!', '?'];

/// Whether a line only quotes the words `For the person:` that `after`
/// follows: a mark that closes a quote or a bracket comes straight
/// after them, or one that might open a quote, with a space, a stop or
/// the line's end after it. Such a mark with anything else after it
/// opens what the line gave him, as in `For the person:"A key"`.
fn quotes_the_words(after: &str) -> bool {
    let mut chars = after.chars();
    match chars.next() {
        Some(mark) if CLOSES.contains(&mark) => true,
        Some(mark) if EITHER.contains(&mark) => chars
            .next()
            .is_none_or(|next| next.is_whitespace() || GOES_ON.contains(&next)),
        _ => false,
    }
}

/// What follows the words `For the person:` where `line` says them, the
/// first time it does, and not where it quotes them.
fn after_the_words(line: &str) -> Option<&str> {
    line.match_indices(FOR_HIM)
        .map(|(at, words)| &line[at + words.len()..])
        .find(|after| !quotes_the_words(after))
}

/// What a landing's `line` says it gave him, by the words after
/// `For the person:`: those inside quotes where they're quoted whole,
/// else up to the line's link, its end, the mesh's signature or the
/// hand-off's next heading.
pub(super) fn gave(line: &str) -> Gave {
    let Some(after) = after_the_words(line) else {
        return Gave::Unsaid;
    };
    let after = after.trim_start();
    let told = quoted(after).unwrap_or_else(|| to_the_stop(after));
    let words = told.trim().trim_end_matches('.').trim_end();
    if nothing(words) && !comes_later(words) {
        Gave::Nothing
    } else {
        Gave::Words(words.to_owned())
    }
}

/// Whether `words` say a landing gave him nothing: none at all, or words
/// whose first, whatever marks it stands in, is none, nothing, no, not,
/// nil, n/a, na or nope. A word joined on with a hyphen is another word,
/// as `no-reply` is, and so is one that opens with a figure.
fn nothing(words: &str) -> bool {
    let bare = words.trim_start_matches(|c: char| !c.is_alphanumeric());
    let first: String = bare
        .chars()
        .take_while(|c| c.is_alphanumeric() || matches!(c, '/' | '-'))
        .collect();
    matches!(
        first.to_lowercase().as_str(),
        "" | "none" | "nothing" | "no" | "not" | "nil" | "n/a" | "na" | "nope"
    )
}

/// The words an opening says he has nothing to try in, where what it
/// goes on to name is his once an update carries it.
const NOTHING_TO_TRY: [&str; 3] = ["nothing", "to", "try"];

/// The word after those that says it is only for now.
const FOR_NOW: [&str; 2] = ["yet", "until"];

/// Whether `words` that open as nothing does name what an update brings
/// him: they open `Nothing to try yet`, or `Nothing to try until`
/// something, in one sentence up to their first colon, and what follows
/// it is more than another nothing, as in `Nothing to try yet: after
/// the next update a key opens it`. Whatever else follows counts, by
/// its words alone. One that says he sees nothing yet names groundwork,
/// and gave him nothing.
fn comes_later(words: &str) -> bool {
    words.split_once(": ").is_some_and(|(opening, brings)| {
        let mut said = opening
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty());
        let opens = NOTHING_TO_TRY.iter().all(|word| {
            said.next()
                .is_some_and(|next| next.eq_ignore_ascii_case(word))
        });
        let for_now = said
            .next()
            .is_some_and(|next| FOR_NOW.iter().any(|now| next.eq_ignore_ascii_case(now)));
        opens && for_now && !opening.contains(SENTENCE_ENDS) && !nothing(brings)
    })
}
