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

use serde_json::{Value, json};
use terminal_kit::layout::blanked;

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
