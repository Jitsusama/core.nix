//! A finding of the day's closes by its owner's reply on the mesh, with
//! no hand on the machine that found it: a reply to the day's line, `re`
//! its id, is taken as `cadence owe --done` takes the same words, the
//! key it names, or the line's only key, and then the change or why it's
//! expected. On 17 December three cells on cloud machines had their
//! answers and nobody at home to lay them: each cost a question to a
//! session there, and the line they answered said it closed only by a
//! command on the machine that found it, which a fenced cell can't run.
//! The two-days-back rule is as it was: a fix said closes a finding at
//! once only where its figure is back already. The replies are read as
//! the hour reads those to its questions (`Mesh::asked_and_answered`,
//! `Entry::answered_by`); what a reply says is read here, since the
//! hour's lines are numbered and the day's are named by their keys.

use std::collections::BTreeSet;

use super::{Entry, fixed};
use crate::DAY;
use crate::mesh::{Message, stamped_at};

/// How the day's line to an owner opens (`super::tell`).
pub const OPENS: &str = "cadence day, ";

/// How far back the day reads its own lines and their replies, in
/// seconds: an owner may answer days after it was told.
const HEARD_FOR: i64 = 14 * DAY;

/// How much of a reply a finding keeps as what fixed it, in characters.
const SAID_AT_MOST: usize = 600;

/// What the day's read took of the replies to its lines.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// The key of each finding a reply said the fix of.
    pub taken: Vec<String>,
    /// Each reply of the day just ended that closed nothing, and why, as
    /// the day's note says it.
    pub left: Vec<String>,
}

/// Whether `message` is a line the day told an owner its findings in.
#[must_use]
pub fn is_line(message: &Message) -> bool {
    message.intent == "finding" && message.text.starts_with(OPENS)
}

/// Whether `entry` is one a reply may say the fix of: open, and found by
/// the day, not a must its owner filed.
fn awaits(entry: &Entry) -> bool {
    entry.open && entry.kind.is_none()
}

/// Whether the ledger holds a finding a reply may say the fix of, so
/// the mesh is read only then.
#[must_use]
pub fn any_await(ledger: &[Entry]) -> bool {
    ledger.iter().any(awaits)
}

/// Who may say the fix of a finding `ledger` holds open: its owner, each
/// it was put to, and each one of the day's `lines` went to.
#[must_use]
pub fn senders(ledger: &[Entry], lines: &[Message]) -> BTreeSet<String> {
    let mut senders: BTreeSet<String> = ledger
        .iter()
        .filter(|e| awaits(e))
        .flat_map(|e| e.owner.iter().chain(&e.put_to).cloned())
        .collect();
    senders.extend(lines.iter().flat_map(Message::went_to));
    senders
}

/// From when the day's read at `now`, in seconds, reads the mesh for
/// its lines and their replies, in milliseconds.
#[must_use]
pub const fn heard_from(now: i64) -> i64 {
    (now - HEARD_FOR) * 1000
}

/// Takes each of `replies` to one of the day's `lines` as its sender's
/// word of what fixed a finding the line held, at the read run at `now`,
/// in seconds, the oldest first, so the latest word stands. A reply to a
/// line of one finding is that finding's word whole, unless it opens
/// with the key; one to a line of several says each key and then its
/// word, up to the next key. A word counts only from the finding's
/// owner, whoever it was put to or whoever the line went to, and only
/// where it was sent after the day last found the finding, since one
/// found again forgets a fix said before. A reply read on an earlier
/// day isn't taken over a fix said since, and one stamped after `now`
/// waits for the read that reaches it. A reply sent in the day just
/// ended that closes nothing is said why: another's, one naming a key
/// its line didn't hold, or one naming none of several.
pub fn hear(ledger: &mut [Entry], lines: &[Message], replies: &[Message], now: i64) -> Heard {
    let mut heard = Heard::default();
    let mut replies: Vec<&Message> = replies.iter().collect();
    replies.sort_by_key(|reply| stamped_at(&reply.id));
    for reply in replies {
        let line = reply
            .re
            .as_deref()
            .and_then(|re| lines.iter().find(|line| line.id == re));
        let Some(line) = line else {
            continue;
        };
        let at = stamped_at(&reply.id).unwrap_or_default() / 1000;
        if at > now {
            continue;
        }
        let new = at > now - DAY;
        let held = held_by(line, ledger);
        if held.is_empty() {
            continue;
        }
        // Each is a stranger's text, so none of it reaches the note as a
        // control character.
        let from = reply.from.replace(char::is_control, "?");
        let short = reply.id.rsplit('-').next().unwrap_or_default();
        let short = short.replace(char::is_control, "?");
        let mut leave = |why: String| {
            if new {
                heard
                    .left
                    .push(format!("{from}'s reply {short} to the day's line {why}"));
            }
        };
        let said = words(&reply.text, &reply.from);
        let open: Vec<&str> = ledger
            .iter()
            .filter(|e| awaits(e))
            .map(|e| e.key.as_str())
            .collect();
        let (answers, strangers) = answers(&said, &held, &open);
        for key in strangers {
            leave(format!(
                "names {key}, which that line didn't hold, so it closes nothing of it"
            ));
        }
        if answers.is_empty() && held.len() > 1 {
            leave(format!(
                "names none of the {} keys that line held, so it closes nothing",
                held.len()
            ));
        }
        for (key, says) in answers {
            let Some(entry) = ledger
                .iter()
                .rev()
                .find(|e| awaits(e) && e.key == key && at > e.last_to)
            else {
                continue;
            };
            if !entry.answered_by(&reply.from, line) {
                leave(format!(
                    "answers {key}, whose owner it isn't, so it closes nothing"
                ));
                continue;
            }
            if says.is_empty() {
                leave(format!(
                    "names {key} and nothing that fixed it, so it closes nothing"
                ));
                continue;
            }
            if entry.fixed.is_some() && !new {
                continue;
            }
            if fixed(ledger, &key, &says).is_some() {
                heard.taken.push(key);
            }
        }
    }
    heard
}

/// The keys of `ledger`'s findings the day's `line` told its owner of,
/// each named where one of its items opens.
fn held_by(line: &Message, ledger: &[Entry]) -> Vec<String> {
    let mut held: Vec<String> = ledger
        .iter()
        .filter(|e| e.kind.is_none())
        .map(|e| &e.key)
        .filter(|key| line.text.contains(&format!("\n- {key}: ")))
        .cloned()
        .collect();
    held.sort();
    held.dedup();
    held
}

/// What `reply` says, sent by `from`: past the mesh's note of the
/// machine it was said on and its sender's address, each where it opens
/// with it, its whitespace runs made one space.
fn words(reply: &str, from: &str) -> String {
    let reply = reply.trim_start();
    let reply = reply
        .strip_prefix("[said on ")
        .and_then(|rest| rest.split_once("] "))
        .map_or(reply, |(_, rest)| rest);
    let reply = reply
        .strip_prefix(from)
        .and_then(|rest| rest.strip_prefix(':'))
        .unwrap_or(reply);
    reply.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether `c` may be part of a finding's key, so a key is read only
/// where it stands whole.
const fn of_a_key(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':' | '@' | '*' | '/')
}

/// Where `key` stands whole in `said`, each place it opens at: a key is
/// never read inside a longer one, and the stop or colon that ends a
/// sentence after it is no part of it.
fn stands(said: &str, key: &str) -> Vec<usize> {
    said.match_indices(key)
        .filter(|(at, _)| {
            let before = said[..*at].chars().next_back();
            let mut after = said[at + key.len()..].chars();
            let ends = match after.next() {
                Some('.' | ':') => !after.next().is_some_and(of_a_key),
                Some(c) => !of_a_key(c),
                None => true,
            };
            !before.is_some_and(of_a_key) && ends
        })
        .map(|(at, _)| at)
        .collect()
}

/// The marks a key is quoted in, as an owner often writes one as code.
const QUOTES: [char; 3] = ['`', '\'', '"'];

/// The word `text` says for a key, the text after it: rid of what
/// joined it to its key, as a colon or the key's closing quote, and of
/// what opens the next key after it, as a list's mark or an opening
/// quote, and at most `SAID_AT_MOST` of it.
fn kept(text: &str) -> String {
    let joins = |c: char| c.is_whitespace() || matches!(c, ':' | ',' | '-' | '*');
    let mut text = text.trim();
    loop {
        let mut cut = text.trim_matches(joins);
        // A quote is the key's own only where no word follows it at the
        // start, or comes right before it at the end.
        if let Some(rest) = cut.strip_prefix(QUOTES)
            && !rest.starts_with(char::is_alphanumeric)
        {
            cut = rest;
        }
        if let Some(rest) = cut.strip_suffix(QUOTES)
            && (rest.is_empty() || rest.ends_with(joins))
        {
            cut = rest;
        }
        if cut.len() == text.len() {
            break;
        }
        text = cut;
    }
    text.chars().take(SAID_AT_MOST).collect()
}

/// What `said` answers of the keys its line `held`, each with the word
/// said for it, and the keys among `open` it names that the line didn't
/// hold. A line of one key is answered by all of `said`, past the key
/// where it opens with it, unless it names only keys the line didn't
/// hold. A line of several is answered key by key: each key's word runs
/// from where the key first stands to the next other key.
fn answers(said: &str, held: &[String], open: &[&str]) -> (Vec<(String, String)>, Vec<String>) {
    let mut named: Vec<(usize, &str, bool)> = Vec::new();
    for key in held {
        named.extend(
            stands(said, key)
                .into_iter()
                .map(|at| (at, key.as_str(), true)),
        );
    }
    let mut strangers = Vec::new();
    for key in open.iter().filter(|key| !held.iter().any(|h| h == *key)) {
        let at = stands(said, key);
        if !at.is_empty() {
            strangers.push((*key).to_owned());
        }
        named.extend(at.into_iter().map(|at| (at, *key, false)));
    }
    strangers.sort();
    strangers.dedup();
    named.sort_unstable();
    if let [only] = held {
        let names_it = named.iter().any(|(_, _, ours)| *ours);
        if !names_it && !strangers.is_empty() {
            return (Vec::new(), strangers);
        }
        let bare = said.trim_start_matches(QUOTES);
        let opened = stands(bare, only).contains(&0).then(|| &bare[only.len()..]);
        return (
            vec![(only.clone(), kept(opened.unwrap_or(said)))],
            strangers,
        );
    }
    let mut answers: Vec<(String, String)> = Vec::new();
    for (nth, (at, key, ours)) in named.iter().enumerate() {
        if !ours || answers.iter().any(|(k, _)| k == key) {
            continue;
        }
        let until = named[nth + 1..]
            .iter()
            .find(|(_, next, _)| next != key)
            .map_or(said.len(), |(next, _, _)| *next);
        answers.push(((*key).to_owned(), kept(&said[at + key.len()..until])));
    }
    (answers, strangers)
}

#[cfg(test)]
mod tests;
