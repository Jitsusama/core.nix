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
//! not on it is quoted after the launcher's own, cut and with no mark
//! of its own that reads as a double quote, and one that can't be
//! quoted whole is quoted in no part (`quoted` says which), so the
//! launcher never says it has no words for a word it does have
//! (Y2YBTS's round on the words, 14 December). The word is judged as
//! served, each letter that draws nothing already a blank. Which word
//! the record holds is still the session's own claim, as the author is,
//! and nothing here checks either: the fact's name says recorded. Where
//! the landing stands for several posts the reason is the newest one's
//! alone, all the record keeps.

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

/// The words a post's record gives for its going out, each beside the
/// key of the launcher's phrase for it under Landed's own. A session
/// says the first four today; `word` stands in records from before
/// the harness stopped saying it.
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

/// Whether `letter` is a single mark, two of which side by side read
/// as a double one.
fn single(letter: char) -> bool {
    matches!(letter, '\'' | '`' | '\u{b4}' | '\u{2018}'..='\u{201b}')
}

/// Whether a quoted reason may hold `letter` as it is: one a line of
/// the launcher's keeps, but for the two dots that read as a double
/// mark, the middle dot, at which, with a blank each side, a drawer
/// breaks a fact's value as it does a run of its own items
/// (DrawerFigure.js), and the row of dots, which is the launcher's own
/// mark of a cut.
fn kept(letter: char) -> bool {
    plain(letter) && !matches!(letter, '\u{a8}' | '\u{b7}' | '\u{2026}')
}

/// A reason the launcher has no phrase for, as it may stand inside the
/// launcher's own quotation: on one line, each mark that would close the
/// quotation and each single one made an apostrophe, a run of those one,
/// since two read as a double mark, each run of blanks one and none at
/// its ends, and cut with a mark where it ran on, at no apostrophe. None
/// where it holds a letter that isn't kept or opens or ends on a mark,
/// since what could be shown of it could read as another word, a listed
/// one among them, or where nothing is left of it.
fn quoted(reason: &str) -> Option<String> {
    let mut line = String::new();
    for letter in reason.chars() {
        let said = match letter {
            mark if quotes(mark) || single(mark) => '\'',
            blank if blank.is_whitespace() => ' ',
            whole if kept(whole) => whole,
            _ => return None,
        };
        if said != '\'' || !line.ends_with('\'') {
            line.push(said);
        }
    }
    let whole = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if whole.is_empty() || whole.starts_with('\'') || whole.ends_with('\'') {
        return None;
    }
    if whole.chars().count() <= REASON_MOST {
        return Some(whole);
    }
    let cut: String = whole.chars().take(REASON_MOST - 1).collect();
    Some(format!("{}\u{2026}", cut.trim_end_matches(['\'', ' '])))
}

/// What the drawer says of the reason `posted`'s record gives for its
/// going out, in the launcher's words (`said`, Landed's): the phrase
/// of the word where it is one of REASONS', matched whole against the
/// word as served, which `of` cut, blanked and trimmed; else the
/// launcher's phrase for one it has no words for, with the word quoted
/// in it, or its phrase for one it can't show where the word can't be
/// quoted whole. Nothing where the record gives no word or a blank one,
/// since none was kept and nothing failed to show, and nothing where
/// the launcher lacks the phrase that is true of the word, since the
/// record's word alone is never said as the launcher's.
fn reason(posted: &Value, said: &Said) -> String {
    let word = posted["on"].as_str().filter(|on| !on.trim().is_empty());
    let Some(on) = word else {
        return String::new();
    };
    if let Some((_, phrase)) = REASONS.iter().find(|(word, _)| *word == on) {
        return said.word(phrase).to_owned();
    }
    let Some(shown) = quoted(on) else {
        return said.word("postedUnshown").to_owned();
    };
    let unknown = said.word("postedUnknown");
    if !unknown.contains("{word}") {
        return String::new();
    }
    crate::said::fill(unknown, &[("word", &shown)])
}

/// What a landing's drawer says of the post it served as `posted`,
/// which is `of`'s own answer, each word of it cut and blanked there:
/// its author, the reason its record gives, and how many posts the
/// landing stands for where that is more than one. Each only where it
/// has something to say and the vocabulary names it, and none of a
/// landing that serves no post.
pub(crate) fn facts(posted: &Value, words: &Words) -> Vec<Value> {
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
