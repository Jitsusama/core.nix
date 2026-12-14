//! A post a session made on a change in Joel's name, as its landing says
//! it.
//!
//! A session he is behind may post on anyone's change with no word of
//! his typed for that post: a review that comments or asks for changes,
//! a remark, a reply. It says a landing with one field more, `posted`:
//! the kind of post, the change (its page, else its label), its author,
//! the verdict where the post was a review, what of his it went on, and
//! how many posts on that change the landing stands for. Landed lists
//! it as any landing, so he can read afterwards what was said in his
//! name. To Try never holds it, since it asks him nothing, and nothing
//! here takes it back: a review that says yes to a merge is said as an
//! approval instead, which carries that ask (approval.rs).
//!
//! All a session posted on one change is one landing, which it says anew
//! at each post under the same `ref`, so Landed keeps the one said last
//! (landed.rs).
//!
//! The words are the session's own and so a stranger's: each is cut and
//! then blanked of what draws nothing, and the change is opened only
//! where it is a page.
//!
//! Its drawer says three facts of it ([`facts`]): its author, the
//! reason its record gives for its going out, and how many posts it
//! stands for. The reason is one bare word of the record's, and the
//! launcher says it in its own words, picked from a closed list: a word
//! not on it is quoted after the launcher's own, cut and with no quote
//! mark of its own, so nothing a session wrote reads as the launcher's
//! voice (Y2YBTS's round on the words, 14 December).

use serde_json::{Value, json};
use terminal_kit::layout::blanked;

use crate::row::Words;
use crate::said::Said;

/// The most characters kept of a change's page or label.
const CHANGE_MOST: usize = 300;

/// The most kept of an author's name.
const NAME_MOST: usize = 80;

/// The most kept of a kind, a verdict and what a post went on, each one
/// word of its writer's.
const WORD_MOST: usize = 64;

/// A word of a landing's `posted`: text alone, cut to `most` characters
/// and then blanked.
fn worded(value: &Value, most: usize) -> String {
    let cut: String = value.as_str().unwrap_or("").chars().take(most).collect();
    blanked(&cut).trim().to_owned()
}

/// The facts a post's drawer may draw, by the names the launcher's
/// words give them under `agents:`, in the order they are drawn.
pub(crate) const FACTS: [&str; 3] = ["approval-author", "posted-on", "posted-count"];

/// The words a post's record may give for its going out, each beside the
/// key of the launcher's phrase for it under Landed's own.
const REASONS: [(&str, &str); 5] = [
    ("own", "postedOwn"),
    ("list", "postedList"),
    ("line", "postedLine"),
    ("start", "postedStart"),
    ("word", "postedWord"),
];

/// The most shown of a reason the launcher has no phrase for, the mark
/// of a cut among them.
const REASON_MOST: usize = 24;

/// Whether `letter` opens or closes a quotation to the eye.
fn quotes(letter: char) -> bool {
    matches!(letter, '"' | '\u{ab}' | '\u{bb}' | '\u{201c}'..='\u{201f}')
}

/// Whether a line of the launcher's may hold `letter` as it is, by the
/// list its own lines keep to (Landed.js's plain): a printable ASCII
/// character, a Latin letter or mark past it, or a dash, a curled quote
/// or a row of dots. A list of what may pass, so nothing unseen passes
/// for want of a name in a list of what to keep out.
fn plain(letter: char) -> bool {
    matches!(
        letter,
        ' '..='~' | '\u{a1}'..='\u{ac}' | '\u{ae}'..='\u{24f}' | '\u{2010}'..='\u{2027}'
    )
}

/// A reason the launcher has no phrase for, as it may stand inside the
/// launcher's own quotation: on one line, each mark that would close the
/// quotation made a single one, every letter that isn't plain a blank,
/// each run of blanks one and none at its ends, and cut with a mark
/// where it ran on.
fn quoted(reason: &str) -> String {
    let line: String = reason
        .chars()
        .map(|letter| match letter {
            mark if quotes(mark) => '\'',
            kept if plain(kept) => kept,
            _ => ' ',
        })
        .collect();
    let whole = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if whole.chars().count() <= REASON_MOST {
        return whole;
    }
    let cut: String = whole.chars().take(REASON_MOST - 1).collect();
    format!("{}\u{2026}", cut.trim_end())
}

/// What the drawer says of the reason `posted`'s record gives for its
/// going out, in the launcher's words (`said`, Landed's): the phrase
/// of the word where it is one of the five a record may hold, matched
/// whole; else the launcher's phrase for one it has no words for, with
/// the word quoted in it, or its phrase for one it can't show where
/// there is no word to quote. Nothing where the launcher lacks the
/// phrase, since the record's word alone is never said as the launcher's.
fn reason(posted: &Value, said: &Said) -> String {
    let on = posted["on"].as_str().unwrap_or("");
    if let Some((_, phrase)) = REASONS.iter().find(|(word, _)| *word == on) {
        return said.word(phrase).to_owned();
    }
    let shown = quoted(on);
    let unknown = said.word("postedUnknown");
    if shown.is_empty() || !unknown.contains("{word}") {
        return said.word("postedUnshown").to_owned();
    }
    crate::said::fill(unknown, &[("word", &shown)])
}

/// What a landing's drawer says of the post it served as `posted`: its
/// author, the reason its record gives, and how many posts the landing
/// stands for where that is more than one. Each only where it has
/// something to say and the vocabulary names it, and none of a landing
/// that serves no post.
pub fn facts(posted: &Value, words: &Words) -> Vec<Value> {
    if !posted.is_object() {
        return Vec::new();
    }
    let many = posted["posts"].as_u64().filter(|posts| *posts > 1);
    // In FACTS' order.
    let values = [
        posted["author"].as_str().map(str::to_owned),
        Some(reason(posted, &words.landed)),
        many.map(|posts| posts.to_string()),
    ];
    let named = FACTS.into_iter().zip(values).filter_map(|(id, value)| {
        let label = words.names.word(id);
        let value = value.filter(|value| !value.is_empty() && !label.is_empty())?;
        Some(json!({"label": label, "value": value}))
    });
    named.collect()
}

/// The post `one` says, a landing as its session said it, as Landed
/// serves it: its kind and the change, and its author, the verdict, what
/// it went on and how many posts it stands for where it says them. None
/// where the landing says no post, or one that names no kind or no
/// change.
pub fn of(one: &Value) -> Option<Value> {
    let said = &one["posted"];
    let kind = worded(&said["kind"], WORD_MOST);
    let change = worded(&said["change"], CHANGE_MOST);
    if !said.is_object() || kind.is_empty() || change.is_empty() {
        return None;
    }
    let mut posted = json!({"kind": kind, "change": change});
    for (field, most) in [
        ("author", NAME_MOST),
        ("verdict", WORD_MOST),
        ("on", WORD_MOST),
    ] {
        let words = worded(&said[field], most);
        if !words.is_empty() {
            posted[field] = json!(words);
        }
    }
    if let Some(posts) = said["posts"].as_u64() {
        posted["posts"] = json!(posts.min(u64::from(u32::MAX)));
    }
    Some(posted)
}

/// The page of the change `posted` was made on, where it names one a
/// browser opens.
pub fn page(posted: &Value) -> Option<&str> {
    let change = posted["change"].as_str()?;
    change.starts_with("https://").then_some(change)
}

#[cfg(test)]
mod tests;
