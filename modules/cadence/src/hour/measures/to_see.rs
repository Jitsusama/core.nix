//! Which landings gave Joel something to see, and how many in a row gave
//! him nothing, by the session whose they were. On 6 December he asked for
//! a mix of plumbing and things he can see and work with, so no session
//! lands a third change in a row that shows him nothing. The hour counts
//! the longest such run, and `cadence landed` lists each for him.
//!
//! A landing is read from a note on the mesh that a session answers for.
//! The mesh says one for a session as it merges, `WHO landed REPO#N, …`,
//! signed and sent as that session: it counts where it opens the note,
//! carries the mesh's signature and names its sender, so a quote of one
//! lands nothing. A note a session writes itself lands a change not
//! landed yet, where the note opens with such a line and the change's
//! own line says what it gave him, `WHO landed REPO#N. For the person:
//! …`, as a train's note of its riders does, or a session's that merges
//! where the mesh says nothing; it lands each change it then names so.
//! Any other line is said in passing and lands nothing. It only says
//! whose a landed change was, or what it gave him, and only from a
//! session that landed that change, as one merging for others says
//! `WRITER landed REPO#N` in its landing note. So talk of a landing, a
//! sketch of one, a quote, a recap or a session naming itself counts for
//! nothing. A session set on it can still open a note with a landing
//! that never was, and a note so worded about a change landed before
//! the notes read here lands it again: nothing here looks the change up
//! in its repository.
//!
//! A landing none of whose lines says what it gave him is unsaid, as the
//! mesh's note is for a merge whose merger gave it no such words. It is
//! listed, and neither lengthens a run nor ends one, since it tells
//! nothing of what he can see; whoever landed it can still say. One
//! session merges core for every other, and most of its notes say
//! nothing: on 12 December, read as landings that gave him nothing,
//! they laid 52 in a row to it, of some 75 it merged in the day.
//! Passed over, a session that never says is held to no rule, so the
//! hour counts the day's unsaid landings beside the rule, never judged,
//! and names the sessions with the most, and `cadence landed` lists
//! each session's.
//!
//! Whose a change was that one session merged for another is known only
//! where the merger says. Nothing read here names who opened a pull
//! request: each is opened by Joel's account from a branch named for
//! him, no commit names a session, and the harness keeps who proposed
//! what on the machine it was proposed on. Taking the first session to
//! name a change to its merger's own address, as a writer asks a gate,
//! was tried on two days of the mesh: of 14 landings it moved, 8 went
//! to a steward, a reviewer or a watcher that had written to the
//! change's own writer about it, and writers who name a change
//! `core #N` weren't found at all. So a landing its merger says
//! something of, and names no writer for, still counts as the merger's.
//!
//! A machine passing on a line said on another opens it with where it
//! was said, in brackets, which is no part of the line (`own_words`): of
//! 118 landing lines on 6 December, 114 opened so.
//!
//! A change is one change by the name its repository is counted under
//! and its number, a short name read as the full one the causes know it
//! by. The mesh names core's `core.nix#N`, and a session's own hand-off
//! of the same merge names it `core#N`: on 12 December eight of a day's
//! changes were each landed twice so, once unsaid by the mesh's note and
//! once said by the session's. A repository with no short name there is
//! only itself.
//!
//! What a landing gave him follows the words `For the person:` where a
//! line says them, and not where it quotes them, a closing mark straight
//! after: a hand-off that spoke of a note with no «For the person:» was
//! read as giving him the rest of that sentence. A mark that opens a
//! quote as it closes one closes it where no letter or figure follows,
//! so a line that sets the words themselves in such marks and goes on
//! to what it gave him reads as not saying. His words run to the line's
//! link, its end or the mesh's signature, and in a hand-off written on
//! one line to its next heading, a sentence that opens in capitals as
//! `KNOWN WRONG FIRST:`, `REVERT:` and `MERGE 1a2b3c4d` do: three of
//! that day's ran two and three thousand characters on. A heading in
//! small letters isn't seen, nor one the sentence before doesn't end
//! with a full stop; and words of his that open a sentence as a heading
//! does, as `OK: it's saved` would, end there.
//!
//! The first of a landing's lines to say something settles what it gave
//! him. Words that open with none, nothing, no, not, nil, n/a, na or
//! nope, in whatever marks, say it gave him nothing, so a landing with
//! something for him says that first. One read as nothing by how it was
//! worded is said again by whoever landed it, and those words are taken.
//!
//! Words that open so, say in one sentence before their first colon
//! that he has nothing to try yet, or until something, and then go on
//! to more than another nothing, name what an update brings him, as
//! `Nothing to try yet: after the next update and a :restart, :3b opens
//! buffer 3` does. They gave him that: of a day's landings on 12
//! December, 39 were worded so, most of them the portal's and the
//! desktop's, and read as nothing they laid runs of 14 and 11 to the
//! sessions building what he asked for. Such a landing is judged as it
//! lands, by its words alone: nothing here reads whether an update
//! carried what it named, or whether what its `until` waits on is an
//! update at all. The hour's merge-to-on line times a merge to core's
//! main to home's switch, and that only. One that says he sees nothing
//! yet, as ten that day did of groundwork, gave him nothing, and so
//! does a plain `Nothing to try:` with what follows it.
//!
//! Notes are folded in the order they were sent, by the stamp each
//! message's id opens with, whatever order the folder lists them in. They
//! are read a day further back than a landing counts, so a change landed
//! before the day and spoken of within it is known as landed already,
//! and isn't landed again as the day's newest.

use std::collections::BTreeMap;

use super::causes::repo_named;
use super::{Class, Measure, count, unread};
use crate::hour::owing::address;
use crate::mesh::{Mesh, stamped_at};

/// The measure's key.
pub const KEY: &str = "landings-nothing-to-see";

/// The key of the count of landings that didn't say what they gave him.
pub const UNSAID: &str = "landings-unsaid";

/// What sets a run's length and session apart from its changes, on its
/// line. No session's address holds it.
const ITS_CHANGES: &str = ": ";

/// The most landings in a row that may give him nothing, by his rule.
pub const IN_A_ROW: usize = 2;

/// How far back a landing counts, in seconds: a day.
pub const SINCE: i64 = 86_400;

/// How far back notes are read, in seconds: a day further than a landing
/// counts. The mesh holds tens of thousands of messages a day and every
/// one is opened, so no further.
const READ: i64 = 2 * SINCE;

/// How far past now, in seconds, a message's stamp may stand and still be
/// read, as a room's clock a little ahead of this machine's.
const AHEAD: i64 = 300;

/// How many changes a run names before counting the rest.
const CHANGES_NAMED: usize = 3;

/// How many sessions the count of landings that didn't say names before
/// summing the rest.
const SESSIONS_NAMED: usize = 3;

/// How a line passed on from another machine opens.
const SAID_ON: &str = "[said on ";

/// The words a landing's line says what it gave him after.
const FOR_HIM: &str = "For the person:";

/// How the mesh signs the note it says for a session.
const BY_THE_MESH: &str = "Said by the mesh";

/// One message of the mesh as a landing is read from it: when it was
/// sent, by its id's stamp in milliseconds, who sent it, and its words.
#[derive(Debug, Clone, Copy)]
pub struct Note<'a> {
    pub at: i64,
    pub from: &'a str,
    pub text: &'a str,
}

/// One change landed: when the note that landed it was sent, in
/// milliseconds, whose it was, and what its lines say it gave him to see.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub at: i64,
    pub by: String,
    pub change: String,
    pub gave: Gave,
}

/// A note's own words, without where another machine says it was said.
#[must_use]
pub fn own_words(note: &str) -> &str {
    note.strip_prefix(SAID_ON)
        .and_then(|rest| rest.split_once("] "))
        .map_or(note, |(_, said)| said)
}

/// Whether `change` is a change as a landing line names it, a repository
/// and a number such as `core.nix#5540`, and nothing a sender could slip
/// onto the card besides.
pub(super) fn a_change(change: &str) -> bool {
    change.split_once('#').is_some_and(|(repo, number)| {
        !repo.is_empty()
            && repo
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
    })
}

/// What a landing's line says it gave him.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gave {
    /// The line doesn't say.
    Unsaid,
    /// It says it gave him nothing.
    Nothing,
    /// The words it says it gave him.
    Words(String),
}

impl Gave {
    /// Whether the line says what it gave him, nothing or something.
    #[must_use]
    pub fn said(&self) -> bool {
        !matches!(self, Gave::Unsaid)
    }

    /// Hears what a `later` line says. The first to say something
    /// settles it; one that said nothing gives way to words, so a gift
    /// worded from what is gone, read as nothing, can be said again.
    fn hear(&mut self, later: Gave) {
        let gives_way = matches!(
            (&*self, &later),
            (Gave::Unsaid, _) | (Gave::Nothing, Gave::Words(_))
        );
        if gives_way {
            *self = later;
        }
    }

    /// The words, where it gave him something.
    #[must_use]
    pub fn words(&self) -> Option<&str> {
        match self {
            Gave::Words(words) => Some(words),
            Gave::Unsaid | Gave::Nothing => None,
        }
    }
}

/// One landing as a line says it.
struct Said<'a> {
    by: &'a str,
    change: &'a str,
    gave: Gave,
    /// Whether the line opens its note.
    opens: bool,
}

/// Each landing `text` says: wherever an address is followed by `landed`
/// and a change, from that address up to the next such address, so a
/// train's note says each of its riders by their own words.
fn said(text: &str) -> Vec<Said<'_>> {
    let opens: Vec<(usize, &str, &str)> = text
        .match_indices(" landed ")
        .filter_map(|(at, word)| {
            let by = text[..at].rsplit(char::is_whitespace).next()?;
            let change = text[at + word.len()..]
                .split_whitespace()
                .next()?
                .trim_end_matches([',', '.']);
            (address(by) && a_change(change)).then_some((at - by.len(), by, change))
        })
        .collect();
    opens
        .iter()
        .enumerate()
        .map(|(nth, &(from, by, change))| {
            let end = opens.get(nth + 1).map_or(text.len(), |next| next.0);
            Said {
                by,
                change,
                gave: gave(&text[from..end]),
                opens: from == 0,
            }
        })
        .collect()
}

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

/// Whether `sentence` opens a hand-off's next heading: with a word of
/// two capitals or more and a colon, as `REVERT:` does, or with one
/// that another such follows, as in `KNOWN WRONG FIRST:`, or a commit,
/// as in `MERGE 1a2b3c4d`. A word in capitals that plain words follow
/// is his, as `JSON output` is, and so are a letter and a colon, as in
/// `A: the first`, and a letter after a word, as in `USB C`.
fn opens_a_heading(sentence: &str) -> bool {
    let mut words = sentence.split_whitespace();
    let Some(first) = words.next() else {
        return false;
    };
    if capitals(first) < 2 {
        return false;
    }
    let named = first.trim_end_matches(SET_IN).ends_with(':');
    named
        || words
            .next()
            .is_some_and(|next| capitals(next) > 1 || a_commit(next))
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

/// The marks that only close a quote.
const CLOSES: [char; 3] = ['»', '”', '’'];

/// The marks that open a quote as they close one.
const EITHER: [char; 3] = ['"', '`', '\''];

/// Whether a line only quotes the words `For the person:` that `after`
/// follows: a mark that closes a quote comes straight after them, or
/// one that might open one with no letter or figure after it. A mark a
/// letter follows opens what the line gave him, as in `For the
/// person:"A key"`.
fn quotes_the_words(after: &str) -> bool {
    let mut chars = after.chars();
    match chars.next() {
        Some(mark) if CLOSES.contains(&mark) => true,
        Some(mark) if EITHER.contains(&mark) => !chars.next().is_some_and(char::is_alphanumeric),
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
fn gave(line: &str) -> Gave {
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

/// What an opening says he has nothing of for now, where what it names
/// is his once an update carries it.
const TO_TRY: &str = "try";

/// The words of an opening that say it is only for now.
const FOR_NOW: [&str; 2] = ["yet", "until"];

/// Whether `words` that open as nothing does name what an update brings
/// him: their opening, one sentence up to its first colon, says he has
/// nothing to try yet, or until something, and what follows it is more
/// than another nothing, as in `Nothing to try yet: after the next
/// update a key opens it`. One that says he sees nothing yet names
/// groundwork, and gave him nothing.
fn comes_later(words: &str) -> bool {
    words.split_once(": ").is_some_and(|(opening, brings)| {
        let says = |word: &str| {
            opening
                .split(|c: char| !c.is_alphanumeric())
                .any(|said| said.eq_ignore_ascii_case(word))
        };
        !opening.contains(SENTENCE_ENDS)
            && says(TO_TRY)
            && FOR_NOW.iter().any(|now| says(now))
            && !nothing(brings)
    })
}

/// What the lines of one landed change say between them.
struct Lines {
    /// When the note that landed it was sent.
    at: i64,
    /// Who merged it, by the mesh's note.
    merged: Option<String>,
    /// Whose a line of a session that landed it says it was.
    whose: Option<String>,
    gave: Gave,
    /// Who landed it: the senders of the notes that did, who alone may
    /// say in passing whose it was and what it gave him.
    landed_by: Vec<String>,
}

impl Lines {
    fn landed(at: i64) -> Self {
        Lines {
            at,
            merged: None,
            whose: None,
            gave: Gave::Unsaid,
            landed_by: Vec::new(),
        }
    }
}

/// A change by the name its repository is counted under, by which
/// `core#7` and `core.nix#7` are one change; as it was said where its
/// repository's name is none a host would take.
fn the_same(change: &str) -> String {
    change
        .split_once('#')
        .and_then(|(repo, number)| Some(format!("{}#{number}", repo_named(repo)?)))
        .unwrap_or_else(|| change.to_owned())
}

/// The changes landed at `since_ms` or later, each once, oldest first,
/// from the mesh's `notes` in whatever order they come. A change landed
/// when the first note to land it was sent. It is the session's that the
/// first line heard of it in a session's own words names, else the one
/// the mesh says merged it. It gave him what the first of its lines to
/// say something says, and where none does that is kept as unsaid.
#[must_use]
pub fn landings<'a>(notes: impl IntoIterator<Item = Note<'a>>, since_ms: i64) -> Vec<Landing> {
    let mut notes: Vec<Note<'a>> = notes.into_iter().collect();
    notes.sort_by(|a, b| (a.at, a.from, a.text).cmp(&(b.at, b.from, b.text)));
    let mut read: BTreeMap<String, Lines> = BTreeMap::new();
    for note in notes {
        let text = own_words(note.text).trim_start();
        let each = said(text);
        let announces = each.first().is_some_and(|one| one.opens);
        // The mesh's note opens with its landing and carries its
        // signature: a session's own words round a quote of one are its
        // own.
        let signed = announces && text.contains(BY_THE_MESH);
        for one in each {
            let change = the_same(one.change);
            let lands = if signed {
                one.opens && one.by == note.from
            } else {
                // A session's own note lands what isn't landed yet, by a
                // line that says what it gave him: a recap says neither.
                announces && !read.contains_key(&change) && one.gave.said()
            };
            let kept = if lands {
                let kept = read.entry(change).or_insert_with(|| Lines::landed(note.at));
                kept.landed_by.push(note.from.to_owned());
                kept
            } else {
                // Said in passing: it lands nothing, and speaks of a
                // landed change only in a session's own words, and only
                // from one that landed it.
                let spoken = read
                    .get_mut(&change)
                    .filter(|kept| !signed && kept.landed_by.iter().any(|by| by == note.from));
                let Some(kept) = spoken else { continue };
                kept
            };
            if signed {
                kept.merged.get_or_insert_with(|| one.by.to_owned());
            } else {
                kept.whose.get_or_insert_with(|| one.by.to_owned());
            }
            kept.gave.hear(one.gave);
        }
    }
    let mut landings: Vec<Landing> = read
        .into_iter()
        .filter(|(_, lines)| lines.at >= since_ms)
        .filter_map(|(change, lines)| {
            Some(Landing {
                at: lines.at,
                by: lines.whose.or(lines.merged)?,
                change,
                gave: lines.gave,
            })
        })
        .collect();
    landings.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.change.cmp(&b.change)));
    landings
}

/// The changes landed in the `SINCE` before `now`, in seconds, from the
/// mesh's messages of then and of the day before, each let go as it's
/// read unless it speaks of a landing.
///
/// # Errors
///
/// When the mesh's messages can't be listed or one can't be read, said
/// why, so a mesh unread is never a day with no landings.
pub fn read(mesh: &Mesh, now: i64) -> Result<Vec<Landing>, String> {
    let speaks = |m: &crate::mesh::Message| m.text.contains(" landed ");
    let (sent, _) = mesh.sent_as_named((now - READ) * 1000, (now + AHEAD) * 1000, speaks)?;
    let notes = sent.iter().filter_map(|m| {
        Some(Note {
            at: stamped_at(&m.id)?,
            from: &m.from,
            text: &m.text,
        })
    });
    Ok(landings(notes, (now - SINCE) * 1000))
}

/// Some of what one session landed, newest first: its run since the last
/// that gave him something to see, or those that didn't say what they
/// gave him.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub by: String,
    pub changes: Vec<String>,
}

impl Run {
    /// Its first few changes, newest first, the rest counted.
    #[must_use]
    pub fn named(&self) -> String {
        let named: Vec<&str> = self
            .changes
            .iter()
            .take(CHANGES_NAMED)
            .map(String::as_str)
            .collect();
        match self.changes.len().saturating_sub(CHANGES_NAMED) {
            0 => named.join(", "),
            rest => format!("{} and {rest} more", named.join(", ")),
        }
    }

    /// The run's length and whose it is, without its changes.
    fn whose(&self) -> String {
        format!("{} in a row by {}", self.changes.len(), self.by)
    }

    /// The run as the card names it: its length, whose it is, and its
    /// changes.
    fn line(&self) -> String {
        format!("{}{ITS_CHANGES}{}", self.whose(), self.named())
    }
}

/// Each session's run of one or more, the longest first, from `landings`
/// in the order they landed, whatever repository each landed in: his rule
/// is a session's, not a repository's. A landing no line says anything
/// of is passed over, neither a part of a run nor the end of one, so a
/// session whose newest landing to say gave him something has no run.
#[must_use]
pub fn runs(landings: &[Landing]) -> Vec<Run> {
    let mut streams: BTreeMap<&str, Vec<&Landing>> = BTreeMap::new();
    for landing in landings {
        streams
            .entry(landing.by.as_str())
            .or_default()
            .push(landing);
    }
    let mut runs: Vec<Run> = streams
        .into_iter()
        .map(|(by, landed)| Run {
            by: by.to_owned(),
            changes: landed
                .iter()
                .rev()
                .filter(|landing| landing.gave.said())
                .take_while(|landing| landing.gave.words().is_none())
                .map(|landing| landing.change.clone())
                .collect(),
        })
        .filter(|run| !run.changes.is_empty())
        .collect();
    // Sorting is stable, so runs of one length stay by session.
    runs.sort_by_key(|run| std::cmp::Reverse(run.changes.len()));
    runs
}

/// Each session's landings that didn't say what they gave him, newest
/// first, the session with the most first. His rule passes each over, so
/// these are what it can't see.
#[must_use]
pub fn unsaid_by(landings: &[Landing]) -> Vec<Run> {
    let mut by: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for landing in landings.iter().rev().filter(|one| !one.gave.said()) {
        by.entry(landing.by.as_str())
            .or_default()
            .push(landing.change.clone());
    }
    let mut unsaid: Vec<Run> = by
        .into_iter()
        .map(|(by, changes)| Run {
            by: by.to_owned(),
            changes,
        })
        .collect();
    // Sorting is stable, so sessions with as many stay by session.
    unsaid.sort_by_key(|run| std::cmp::Reverse(run.changes.len()));
    unsaid
}

/// The runs past his rule behind the measure `m`, where it is this one:
/// each as its length and its session, `3 in a row by WHO`, without its
/// changes, the longest first, for the lines of the card that name the
/// drag. A measure holds what is behind it only as the lines the card
/// shows, so each is read back from its run's line, as [`Run::line`]
/// wrote it.
#[must_use]
pub fn runs_past(m: &Measure) -> Vec<String> {
    if m.key != KEY {
        return Vec::new();
    }
    m.behind
        .iter()
        .map(|run| {
            run.split_once(ITS_CHANGES)
                .map_or(run.as_str(), |(whose, _)| whose)
        })
        .map(str::to_owned)
        .collect()
}

/// The longest run of landings that gave him nothing, held to his rule,
/// with each run past it named.
#[must_use]
pub fn in_a_row(landings: &[Landing], owner: &str) -> Measure {
    let runs = runs(landings);
    let longest = runs.first().map_or(0, |run| run.changes.len());
    Measure {
        key: KEY.to_owned(),
        class: Class::Ship,
        says: "landings in a row that gave Joel nothing to see, the most by one session in \
               the last day"
            .to_owned(),
        now: count(longest),
        target: Some(count(IN_A_ROW)),
        owner: owner.to_owned(),
        behind: runs
            .iter()
            .filter(|run| run.changes.len() > IN_A_ROW)
            .map(Run::line)
            .collect(),
    }
}

/// How many of the day's landings didn't say what they gave him, never
/// judged. His rule passes these over, so a session none of whose
/// landings say is in no run: this is where the hour shows it. Behind
/// the count are the sessions that landed the most, each with its own,
/// and the rest summed in one line, all of which the card shows;
/// `cadence landed` lists every one. A landing is its merger's here as
/// in a run, so a change merged for its writer counts to the merger.
#[must_use]
pub fn didnt_say(landings: &[Landing], owner: &str) -> Measure {
    let unsaid = unsaid_by(landings);
    let landed = |runs: &[Run]| runs.iter().map(|run| run.changes.len()).sum::<usize>();
    let (named, rest) = unsaid.split_at(unsaid.len().min(SESSIONS_NAMED));
    let mut behind: Vec<String> = named
        .iter()
        .map(|run| format!("{} by {}", run.changes.len(), run.by))
        .collect();
    match rest.len() {
        0 => {}
        1 => behind.push(format!("{} by 1 other", landed(rest))),
        others => behind.push(format!("{} by {others} others", landed(rest))),
    }
    Measure {
        now: count(landed(&unsaid)),
        behind,
        ..Measure::unjudged(
            UNSAID,
            Class::Ship,
            "landings in the last day that didn't say what they gave Joel, which his rule \
             passes over"
                .to_owned(),
            owner,
        )
    }
}

/// Whether `m` is the count of landings that didn't say, gone unread,
/// which the card says in words alone: never judged, a count read ends
/// in "unjudged" too, and a nought beside it would read as none passed
/// over.
#[must_use]
pub fn unread_alone(m: &Measure) -> bool {
    m.key == UNSAID && m.says.contains(" (unread: ")
}

/// The two measures as the hour reads them from the mesh at `now`: his
/// rule, and the landings it passed over. Each is unjudged and says why
/// where the mesh couldn't be read, so an hour that read nothing closes
/// no ask as back in.
#[must_use]
pub fn measures(mesh: &Mesh, now: i64, owner: &str) -> [Measure; 2] {
    match read(mesh, now) {
        Ok(landed) => [in_a_row(&landed, owner), didnt_say(&landed, owner)],
        Err(why) => [
            unread(in_a_row(&[], owner), &why),
            unread(didnt_say(&[], owner), &why),
        ],
    }
}

#[cfg(test)]
pub(crate) mod tests;
