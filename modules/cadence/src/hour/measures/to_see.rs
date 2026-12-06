//! Which landings gave Joel something to see, and how many in a row gave
//! him nothing, by the session whose they were. On 6 December he asked for
//! a mix of plumbing and things he can see and work with, so no session
//! lands a third change in a row that shows him nothing. The hour counts
//! the longest such run, and `cadence landed` lists each for him.
//!
//! A landing is read from a note on the mesh that a session answers for.
//! The mesh says one for a session as it merges, `WHO landed REPO#N, …`,
//! signed and sent as that session: it counts where it opens the note and
//! names its sender, so a quote of one lands nothing. A note a session
//! writes itself counts where it opens with such a line, as a train's
//! note of its riders or a room's line sent on for it, and lands each
//! change it then names. A line said in passing lands nothing. It only
//! says whose a landed change was, or what it gave him, and only from the
//! session it names or from whoever landed that change, as a session
//! merging for others says `WRITER landed REPO#N` in its landing note.
//! So talk of a landing, a sketch of one or a quote counts for nothing.
//! A session set on it can still open a note with a landing that never
//! was: nothing here looks the change up in its repository.
//!
//! A machine passing on a line said on another opens it with where it
//! was said, in brackets, which is no part of the line (`own_words`): of
//! 118 landing lines on 6 December, 114 opened so.
//!
//! What a landing gave him follows the words `For the person:`, and the
//! first of its lines to say those words settles it. Words that open
//! with none, nothing, no or n/a, in whatever marks, say it gave him
//! nothing, so a landing with something for him says that first.
//!
//! Notes are folded in the order they were sent, by the stamp each
//! message's id opens with, whatever order the folder lists them in. They
//! are read a day further back than a landing counts, so a change landed
//! before the day and spoken of within it is known as landed already,
//! and isn't landed again as the day's newest.

use std::collections::BTreeMap;

use super::{Class, Measure, count, unread};
use crate::hour::owing::address;
use crate::mesh::{Mesh, stamped_at};

/// The measure's key.
pub const KEY: &str = "landings-nothing-to-see";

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
/// milliseconds, whose it was, and what it gave him to see, if anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub at: i64,
    pub by: String,
    pub change: String,
    pub gave: Option<String>,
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

/// One landing as a line says it.
struct Said<'a> {
    by: &'a str,
    change: &'a str,
    /// What the line says it gave him: nothing said, said to be nothing,
    /// or the words.
    gave: Option<Option<String>>,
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

/// What a landing's `line` says it gave him, by the words after
/// `For the person:`: those inside quotes where they're quoted, else up
/// to the line's link, its end or the mesh's signature. None where the
/// line has no such words, and nothing within where they say none.
fn gave(line: &str) -> Option<Option<String>> {
    let after = line.split_once(FOR_HIM)?.1.trim_start();
    let quoted = after.chars().next().and_then(|open| {
        let inside = &after[open.len_utf8()..];
        inside.split_once(closes(open)?).map(|(inside, _)| inside)
    });
    let told = quoted.unwrap_or_else(|| {
        let end = [" https://", " http://", BY_THE_MESH, "\n"]
            .iter()
            .filter_map(|stop| after.find(stop))
            .min()
            .unwrap_or(after.len());
        &after[..end]
    });
    // A quote opened and never closed is still his words, without it.
    let words = told
        .trim()
        .trim_start_matches(['"', '`', '“'])
        .trim_end_matches('.')
        .trim_end();
    Some((!nothing(words)).then(|| words.to_owned()))
}

/// Whether `words` say a landing gave him nothing: none at all, or words
/// that open with none, nothing, no or n/a, whatever marks they stand in.
fn nothing(words: &str) -> bool {
    let bare = words.trim_start_matches(|c: char| !c.is_alphanumeric());
    let first: String = bare
        .chars()
        .take_while(|c| c.is_alphabetic() || *c == '/')
        .collect();
    matches!(
        first.to_lowercase().as_str(),
        "" | "none" | "nothing" | "no" | "n/a"
    )
}

/// What the lines of one landed change say between them.
struct Lines {
    /// When the note that landed it was sent.
    at: i64,
    /// Who merged it, by the mesh's note.
    merged: Option<String>,
    /// Whose a session's own line says it was.
    whose: Option<String>,
    gave: Option<Option<String>>,
    /// Who landed it: the senders of the notes that did, who may say in
    /// passing whose it was and what it gave him.
    landed_by: Vec<String>,
}

impl Lines {
    fn landed(at: i64) -> Self {
        Lines {
            at,
            merged: None,
            whose: None,
            gave: None,
            landed_by: Vec::new(),
        }
    }
}

/// The changes landed at `since_ms` or later, each once, oldest first,
/// from the mesh's `notes` in whatever order they come. A change landed
/// when the first note to land it was sent. It is the session's that a
/// session's own line first names, else the one the mesh says merged it.
/// It gave him what the first of its lines to say so says.
#[must_use]
pub fn landings<'a>(notes: impl IntoIterator<Item = Note<'a>>, since_ms: i64) -> Vec<Landing> {
    let mut notes: Vec<Note<'a>> = notes.into_iter().collect();
    notes.sort_by(|a, b| (a.at, a.from, a.text).cmp(&(b.at, b.from, b.text)));
    let mut read: BTreeMap<String, Lines> = BTreeMap::new();
    for note in notes {
        let text = own_words(note.text).trim_start();
        let signed = text.contains(BY_THE_MESH);
        let each = said(text);
        let announces = each.first().is_some_and(|one| one.opens);
        for one in each {
            let own = one.by == note.from;
            let lands = if signed { one.opens && own } else { announces };
            let kept = if lands {
                let kept = read
                    .entry(one.change.to_owned())
                    .or_insert_with(|| Lines::landed(note.at));
                kept.landed_by.push(note.from.to_owned());
                kept
            } else {
                // Said in passing: it lands nothing, and speaks of a
                // landed change only from the session it names or from
                // whoever landed it.
                let spoken = read.get_mut(one.change).filter(|kept| {
                    !signed && (own || kept.landed_by.iter().any(|by| by == note.from))
                });
                let Some(kept) = spoken else { continue };
                kept
            };
            if signed {
                kept.merged.get_or_insert_with(|| one.by.to_owned());
            } else {
                kept.whose.get_or_insert_with(|| one.by.to_owned());
            }
            if kept.gave.is_none() {
                kept.gave = one.gave;
            }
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
                gave: lines.gave.flatten(),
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

/// What one session landed since the last that gave him something to
/// see, newest first.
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

    /// The run as the card names it: its length, whose it is, and its
    /// changes.
    fn line(&self) -> String {
        format!(
            "{} in a row by {}: {}",
            self.changes.len(),
            self.by,
            self.named()
        )
    }
}

/// Each session's run of one or more, the longest first, from `landings`
/// in the order they landed, whatever repository each landed in: his rule
/// is a session's, not a repository's. A session whose newest landing gave
/// him something has no run.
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
                .take_while(|landing| landing.gave.is_none())
                .map(|landing| landing.change.clone())
                .collect(),
        })
        .filter(|run| !run.changes.is_empty())
        .collect();
    // Sorting is stable, so runs of one length stay by session.
    runs.sort_by_key(|run| std::cmp::Reverse(run.changes.len()));
    runs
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

/// The measure as the hour reads it from the mesh at `now`, unjudged and
/// saying why where the mesh couldn't be read, so an hour that read
/// nothing closes no ask as back in.
#[must_use]
pub fn measure(mesh: &Mesh, now: i64, owner: &str) -> Measure {
    match read(mesh, now) {
        Ok(landed) => in_a_row(&landed, owner),
        Err(why) => unread(in_a_row(&[], owner), &why),
    }
}

#[cfg(test)]
pub(crate) mod tests;
