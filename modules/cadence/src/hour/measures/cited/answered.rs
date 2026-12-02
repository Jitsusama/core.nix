//! Questions to Joel another cell had already answered. On 27 November
//! at 23:51 he said "... meaningless qusitions you should be able to
//! answer. we have a mycelium, use it to figure that out", a minute after
//! 9R6RA6 had said on the mesh, to two other cells, what the
//! orchestrator's question to him about joel4 and fresh4 asked. So each
//! line to him ending in a question counts here when, in the hours before
//! it, a cell other than the writer or cadence itself sent a message,
//! not itself a question, naming what the line names: two of its names,
//! or its one beside a word of what it asks.
//!
//! One name alone is too common to answer anything: on 1 December the
//! hour counted "3. Is IPv6 delivered on request?" answered by a cell's
//! firewall rules, which dropped IPv6 and said nothing of delivery. So a
//! question naming one thing is answered only by a message that also
//! shares one of its words of `WORDY` letters or more, other than the
//! commonest (`PLAIN`), as "landed" in "Has #7485 landed yet?". A
//! name's own letters are no such word, nor is a word joined to another
//! by anything but a space. A question with no such word never counts.
//!
//! A name is a word holding a letter and a digit, as `joel4`, `S5O7Z5` or
//! a commit, or a number after `#`, as `#7485`; a count with its unit
//! after it, as `24h` or `48GB`, names nothing. A question naming nothing
//! can't be matched, and so never counts.

use std::collections::BTreeSet;

use serde_json::Value;

use super::super::{Measure, seconds};
use super::{KEEPER, Said, shown};
use crate::mesh::{Mesh, Message};

/// The key the count of questions already answered takes.
pub const KEY: &str = "questions-answered";

/// How long before a question a cell's message may have been sent and
/// still answer it.
pub const ANSWERED_WITHIN: i64 = 6 * 3600;

/// What the measure counts, as the card says it.
const SAYS: &str = "questions to Joel in the last day that another cell had already answered on \
                    the mesh";

/// How many of a question's names an answer must name, or all of them
/// when it has fewer.
const SHARED: usize = 2;

/// The shortest word holding a letter and a digit that names something.
const SHORTEST: usize = 4;

/// The fewest letters in a word that says what a question asks.
const WORDY: usize = 5;

/// Words of `WORDY` letters or more that say nothing of what a question
/// asks, as any message may hold them: the words that point, join, hedge
/// or frame an ask, as "please", "already" or "think". A day, as
/// "tomorrow", is none of them, since it answers a question asking when.
const PLAIN: &[&str] = &[
    "about",
    "above",
    "actually",
    "after",
    "again",
    "ahead",
    "already",
    "always",
    "another",
    "anyone",
    "anything",
    "around",
    "because",
    "before",
    "being",
    "below",
    "could",
    "doing",
    "during",
    "either",
    "every",
    "everyone",
    "everything",
    "first",
    "going",
    "having",
    "later",
    "maybe",
    "might",
    "never",
    "nothing",
    "other",
    "others",
    "perhaps",
    "please",
    "probably",
    "quite",
    "rather",
    "really",
    "right",
    "shall",
    "should",
    "since",
    "someone",
    "something",
    "sorry",
    "still",
    "thank",
    "thanks",
    "their",
    "there",
    "these",
    "thing",
    "things",
    "think",
    "those",
    "though",
    "through",
    "under",
    "until",
    "where",
    "whether",
    "which",
    "while",
    "without",
    "would",
    "yours",
];

/// The days a message may say, which answer a question only when it asks
/// when: by its own word, or by naming two of them to choose between.
const DAYS: &[&str] = &["today", "tonight", "tomorrow", "yesterday"];

/// The words of a question's `line` that say what it asks: a day among
/// them only when it asks when, or any message naming its name and that
/// day would answer it.
fn asked_of(line: &str) -> BTreeSet<String> {
    let mut asked = words(line);
    let lower = line.to_lowercase();
    let days = DAYS.iter().filter(|day| asked.contains(**day)).count();
    let when = lower
        .split(|c: char| !c.is_alphabetic())
        .any(|word| word == "when");
    if !when && days < 2 {
        asked.retain(|word| !DAYS.contains(&word.as_str()));
    }
    asked
}

/// Each line in `said` ending in a question that one of `heard` answered,
/// by the rule above, with `writer` answering for the count.
#[must_use]
pub fn answered(said: &[Said], heard: &[Message], writer: &str) -> Measure {
    let mut behind = Vec::new();
    for message in said {
        for line in message.text.lines().filter(|line| asks(line)) {
            let named = names(line);
            if named.is_empty() {
                continue;
            }
            let needed = named.len().min(SHARED);
            // A lone name needs a word of what is asked beside it.
            let asked = if named.len() < SHARED {
                Some(asked_of(line))
            } else {
                None
            };
            let since = message.at - ANSWERED_WITHIN;
            // Cadence's own card and questions are no cell's answer.
            let answer = heard.iter().find(|m| {
                !m.from.eq_ignore_ascii_case(writer)
                    && !m.from.eq_ignore_ascii_case(crate::FROM)
                    && m.intent != "question"
                    && sent_at(m).is_some_and(|at| (since..=message.at).contains(&at))
                    && names(&m.text).intersection(&named).count() >= needed
                    && asked
                        .as_ref()
                        .is_none_or(|asked| !words(&m.text).is_disjoint(asked))
            });
            // The answer's sender and id are a peer's words, kept to the
            // card's one line.
            if let Some(m) = answer {
                let id = crate::card::one_line(m.id.rsplit('-').next().unwrap_or(&m.id));
                behind.push(format!(
                    "{}, answered by {} in {id} · {writer}",
                    shown(line),
                    crate::card::one_line(&m.from)
                ));
            }
        }
    }
    super::judged(KEY, SAYS, behind, writer)
}

/// The measure unjudged, saying `why` it can't be read.
#[must_use]
pub fn unread(why: &str) -> Measure {
    Measure {
        says: format!("{SAYS} (unread: {why})"),
        target: None,
        owner: KEEPER.to_owned(),
        ..answered(&[], &[], KEEPER)
    }
}

/// The messages on `mesh` sent at `from` or later, in seconds, that could
/// answer a question in `said`: only those naming a name one of its
/// questions names, so a day of the mesh isn't held at once, and none
/// when it asks nothing that names anything.
#[must_use]
pub fn heard(mesh: &Mesh, said: &[Said], from: i64) -> Vec<Message> {
    let named: BTreeSet<String> = said
        .iter()
        .flat_map(|message| message.text.lines())
        .filter(|line| asks(line))
        .flat_map(names)
        .collect();
    if named.is_empty() {
        return Vec::new();
    }
    mesh.sent_since_kept(from * 1000, |m| {
        m.intent != "question" && names(&m.text).iter().any(|name| named.contains(name))
    })
}

/// Whether `line` ends in a question.
fn asks(line: &str) -> bool {
    super::plain(line)
        .trim_end_matches(['"', ')', '*', '_'])
        .ends_with('?')
}

/// When `m` was sent, in seconds.
fn sent_at(m: &Message) -> Option<i64> {
    seconds(&Value::from(m.at.as_str()))
}

/// The names `text` holds, lower case, by the rule above.
fn names(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let words = text.split(|c: char| !(c.is_alphanumeric() || matches!(c, '#' | '_' | '-')));
    for word in words.map(str::to_lowercase) {
        for (at, part) in word.split('#').enumerate() {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            if at > 0 && !digits.is_empty() {
                found.insert(format!("#{digits}"));
                continue;
            }
            let part = part.trim_matches(['-', '_']);
            if part.len() >= SHORTEST && names_one(part) {
                found.insert(part.to_owned());
            }
        }
    }
    found
}

/// The words of `text` saying what it is about, lower case: those of
/// `WORDY` letters or more, letters alone, other than the `PLAIN` ones.
/// Each is a whole word between spaces, its punctuation trimmed, so a
/// name's own letters and those joined to it, as "fresh" and "local" in
/// `fresh4.local`, are no word, or any message naming it would bring one.
fn words(text: &str) -> BTreeSet<String> {
    text.split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|word| word.chars().all(char::is_alphabetic))
        .filter(|word| word.chars().count() >= WORDY)
        .map(str::to_lowercase)
        .filter(|word| !PLAIN.contains(&word.as_str()))
        .collect()
}

/// Whether `word` holds a letter and a digit and isn't a count with its
/// unit after it.
fn names_one(word: &str) -> bool {
    let letter = word.chars().any(|c| c.is_ascii_alphabetic());
    let digit = word.chars().any(|c| c.is_ascii_digit());
    let unit = word
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .chars()
        .all(|c| c.is_ascii_alphabetic());
    letter && digit && !unit
}

#[cfg(test)]
mod tests;
