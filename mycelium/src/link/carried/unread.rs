//! What the node's log says of a line its link wrote that the node
//! reads as none of the lines a link writes, which `../carried.rs`
//! keeps apart from itself for its length. Such a line answers
//! nothing, and until 15 December 2026 it was told to no log: an
//! answer holding a record this build can't read failed whole, and
//! whoever asked waited its time out with nothing to say why. An
//! answer crosses as the other machine gave it, so the line is that
//! machine's to shape, and the log says its length and its keys and
//! never a value but the number of an ask of this node's own that
//! waits: [`KEYS_NAMED`] keys at most, each by its first
//! [`KEY_SHOWN`] characters, and after each the one key it holds
//! alone, [`UNDER`] deep, so an answer shows what kind it was. A
//! key is that machine's to write too, and one holding a backtick
//! would end the line's quoting, so the words after it would read
//! as this node's own: a key is named only where it is a plain
//! name ([`plain`]), as each key a build writes is, and any other
//! is told by its length alone. A
//! link whose other end is of another build may write one with
//! each answer, so a link says it of its first, of its tenth and of
//! each ten times as many, each time with how many there were.

use std::collections::HashMap;

use serde_json::Value;

/// How many of a line's keys the log names; the rest are counted.
const KEYS_NAMED: usize = 8;

/// How many characters of a key the log shows.
const KEY_SHOWN: usize = 32;

/// How many keys deep the log follows a key that holds one key
/// alone: an answer's `reply` holds `Ok` or `Err`, and an `Ok` the
/// kind of what was answered.
const UNDER: usize = 2;

/// How many lines one link wrote that its node read as none.
#[derive(Debug, Default)]
pub(super) struct Unread(u64);

impl Unread {
    /// Counts `line`, which the link reaching `machine` wrote and
    /// this build reads as none, and tells the log of it where it is
    /// the link's first, its tenth or ten times as many again: its
    /// length, what it is by its keys ([`shape`]), the ask it would
    /// answer where this build reads it as JSON that holds a `reply`
    /// and one of `unanswered` waits under its number, and how many
    /// there were. A piece said of an ask crosses while the ask
    /// waits, so a line with no `reply` is no answer lost and names
    /// none; a line read as no JSON has no number to read, and names
    /// none either. A line not told is not read again.
    pub(super) fn heard<A>(&mut self, line: &str, unanswered: &HashMap<u64, A>, machine: &str) {
        self.0 = self.0.saturating_add(1);
        let many = self.0;
        if many != 10_u64.pow(many.ilog10()) {
            return;
        }
        let read = serde_json::from_str::<Value>(line).ok();
        let answer = read.as_ref().filter(|read| read.get("reply").is_some());
        let ask = answer.and_then(|read| read.get("ask")?.as_u64());
        let waits = match ask.filter(|ask| unanswered.contains_key(ask)) {
            Some(ask) => format!(", and the ask {ask} it would answer hears no answer by it"),
            None => String::new(),
        };
        let count = match many {
            1 => "the first such line of this link, and the next is said when there are ten"
                .to_owned(),
            many => format!(
                "{many} such lines of this link so far, and the next is said when there are {}",
                many.saturating_mul(10)
            ),
        };
        said!(
            "a line the link reaching {machine} wrote is none this build reads, so it is let \
             go: {} bytes, {}{waits}; {count}",
            line.len(),
            shape(read.as_ref())
        );
    }
}

/// What `read` is, a line as JSON or none where this build reads it
/// as no JSON, which one nested deeper than its reader follows is
/// too: that it is none, or no object, or its keys, the first
/// [`KEYS_NAMED`] named ([`named`]) and the rest counted.
fn shape(read: Option<&Value>) -> String {
    let Some(read) = read else {
        return "no JSON this build reads".to_owned();
    };
    let Value::Object(keys) = read else {
        return "JSON that is no object".to_owned();
    };
    if keys.is_empty() {
        return "an object with no key".to_owned();
    }
    let names: Vec<String> = (keys.iter().take(KEYS_NAMED))
        .map(|(key, under)| named(key, under))
        .collect();
    let more = match keys.len().saturating_sub(KEYS_NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!("keyed {}{more}", names.join(", "))
}

/// Whether `key` is a name as each build writes a key: ASCII
/// letters, figures, `_` and `-`, and one of them at the least.
fn plain(key: &str) -> bool {
    let letter = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
    !key.is_empty() && key.bytes().all(letter)
}

/// `key` as the log names it, with a dot and the one key `under`
/// holds alone after it, [`UNDER`] deep and for as long as each is
/// a plain name: each by its first [`KEY_SHOWN`] characters, and
/// where that cut any, how long the whole was. A key that is no
/// plain name is told by its length alone.
fn named(key: &str, mut under: &Value) -> String {
    if !plain(key) {
        let long = key.chars().count();
        let characters = if long == 1 { "character" } else { "characters" };
        return format!("a key of {long} {characters}");
    }
    let mut whole = vec![key];
    for _ in 0..UNDER {
        let Value::Object(keys) = under else { break };
        let (Some((key, deeper)), 1) = (keys.iter().next(), keys.len()) else {
            break;
        };
        if !plain(key) {
            break;
        }
        whole.push(key.as_str());
        under = deeper;
    }
    let shown: Vec<String> = (whole.iter())
        .map(|key| key.chars().take(KEY_SHOWN).collect())
        .collect();
    let (shown, whole) = (shown.join("."), whole.join("."));
    if shown == whole {
        return format!("`{shown}`");
    }
    let long = whole.chars().count();
    format!("`{shown}` (cut from {long} characters)")
}
