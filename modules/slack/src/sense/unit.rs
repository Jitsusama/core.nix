//! A unit of Slack a cell senses, what it asks to be read, and what is
//! taken from Slack's answer for it: a stamp, a count or an id, each by
//! its own letters and dropped where it isn't of them. What sort of
//! conversation an id names is Slack's alone to say, by the lists it
//! gives of the person's conversations or by its answer when asked of
//! one, and never read from the id's letters: a group's direct message
//! is lettered as a channel is.

use std::collections::BTreeSet;

use sense_reader::unit::Unit;
use serde_json::{Map, Value, json};

use super::SOURCE;

/// The longest id Slack gives, as mycelium takes one.
const LONGEST_ID: usize = 32;

/// The longest stamp mycelium takes.
const LONGEST_STAMP: usize = 30;

/// What one unit asks to be read.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Wanted {
    /// A channel's newest message.
    Channel { channel: String },
    /// A thread's replies, by the stamp of the message that opened it.
    Thread { channel: String, thread: String },
    /// What waits on the person signed in.
    Mentions,
}

impl Wanted {
    /// The conversation Slack would be asked of, by its id: none for
    /// what waits, which is asked of no conversation.
    pub fn conversation(&self) -> Option<&str> {
        match self {
            Self::Channel { channel } | Self::Thread { channel, .. } => Some(channel),
            Self::Mentions => None,
        }
    }

    /// Whether reading it asks Slack anything: all but what waits,
    /// which is counted from what a round already read.
    pub fn asks(&self) -> bool {
        *self != Self::Mentions
    }
}

/// What `unit` asks to be read in `workspace` by the person signed in as
/// `me`, or none where it is of another workspace, of no shape read
/// here or of what waits on anybody else. A unit of a conversation is
/// taken by its shape alone: whether the conversation is one read for a
/// cell is told by its [`Sort`], which its id doesn't say.
pub fn wanted(unit: &Unit, workspace: &str, me: &str) -> Option<Wanted> {
    let mut parts = unit.as_str().split('/');
    if parts.next()? != SOURCE || parts.next()? != workspace {
        return None;
    }
    let (kind, first) = (parts.next()?, parts.next()?);
    let rest: Vec<&str> = parts.collect();
    match (kind, rest.as_slice()) {
        ("channels", []) if is_id(first) => Some(Wanted::Channel {
            channel: first.to_owned(),
        }),
        ("channels", [thread]) if is_id(first) && is_stamp(thread) => Some(Wanted::Thread {
            channel: first.to_owned(),
            thread: (*thread).to_owned(),
        }),
        ("mentions", []) if is_id(first) && first == me => Some(Wanted::Mentions),
        _ => None,
    }
}

/// Whether `word` is an id as Slack gives one and mycelium takes it: 1
/// to 32 capitals and digits.
pub fn is_id(word: &str) -> bool {
    (1..=LONGEST_ID).contains(&word.len())
        && word
            .bytes()
            .all(|each| each.is_ascii_uppercase() || each.is_ascii_digit())
}

/// Whether `word` is a stamp, as Slack numbers a message by when it was
/// said: digits, a dot and digits, no longer than mycelium takes one.
pub fn is_stamp(word: &str) -> bool {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|each| each.is_ascii_digit());
    word.len() <= LONGEST_STAMP
        && word
            .split_once('.')
            .is_some_and(|(seconds, rest)| digits(seconds) && digits(rest))
}

/// What sort of conversation one is, as Slack says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// A channel, public or private, which is read for the cells a
    /// machine opens it to.
    Channel,
    /// A direct message, one person's or a group's, which is read for
    /// no cell whatever a machine opens.
    Direct,
}

/// The person's conversations as Slack lists them in what a round
/// already read (`client.counts`): its channels, and its direct
/// messages, one person's and groups' alike.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    all: BTreeSet<String>,
    direct: BTreeSet<String>,
}

impl Listed {
    /// The lists a round read: `all`, every conversation Slack listed,
    /// and `direct`, those of them it listed as direct messages.
    pub fn new(all: impl IntoIterator<Item = String>, direct: BTreeSet<String>) -> Self {
        Self {
            all: all.into_iter().collect(),
            direct,
        }
    }

    /// What sort `id` is listed as, or none where Slack listed it as
    /// neither. The list of direct messages is read first, so one is a
    /// direct message wherever it is listed as one.
    pub fn sort(&self, id: &str) -> Option<Sort> {
        if self.direct.contains(id) {
            Some(Sort::Direct)
        } else if self.all.contains(id) {
            Some(Sort::Channel)
        } else {
            None
        }
    }
}

/// What sort of conversation Slack's answer to `conversations.info`
/// says one is: a direct message where it says so, a channel only where
/// it says that and says no direct message, and none where it says
/// neither, which is read as no channel.
pub fn sort_of(said: &Value) -> Option<Sort> {
    let channel = said.get("channel")?;
    let says = |key: &str| channel.get(key).and_then(Value::as_bool) == Some(true);
    if says("is_im") || says("is_mpim") {
        Some(Sort::Direct)
    } else if says("is_channel") || says("is_group") {
        Some(Sort::Channel)
    } else {
        None
    }
}

/// What a channel's newest message holds, from Slack's answer to its
/// history, newest first: its stamp, or none where the channel holds
/// nothing or what Slack gave is no stamp.
pub fn newest(said: &Value) -> Option<Map<String, Value>> {
    let latest = said.pointer("/messages/0/ts")?.as_str()?;
    is_stamp(latest).then(|| fields([("latest", json!(latest))]))
}

/// What a thread holds, from Slack's answer to its replies, whose first
/// message is the one that opened it: how many replies, and the stamp
/// of the newest, the opening message's own while it has none. A stamp
/// that names a reply is answered with that reply alone, which says it
/// is of a thread another message opened: that is no thread, and holds
/// nothing, rather than one nobody answered.
pub fn thread(said: &Value) -> Option<Map<String, Value>> {
    let opened = said.pointer("/messages/0")?;
    let stamp = opened.get("ts").and_then(Value::as_str)?;
    if opened
        .get("thread_ts")
        .is_some_and(|of| of.as_str() != Some(stamp))
    {
        return None;
    }
    let replies = opened
        .get("reply_count")
        .map_or(Some(0), Value::as_u64)
        .filter(|&replies| replies < 1_000_000_000)?;
    let latest = opened
        .get("latest_reply")
        .map_or(Some(stamp), Value::as_str)?;
    is_stamp(latest).then(|| fields([("latest", json!(latest)), ("replies", json!(replies))]))
}

/// Fields by their names.
pub(super) fn fields<const N: usize>(named: [(&str, Value); N]) -> Map<String, Value> {
    named
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

#[cfg(test)]
mod tests;
