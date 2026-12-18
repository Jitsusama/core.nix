//! What waits on the person, as a cell sensing it is told: how many
//! messages wait now, direct ones among them, and of the newest said in
//! a channel since the daemon started, its stamp and its channel's id.
//! Of a direct message only that it is one more waiting is ever told:
//! never its stamp, nor which conversation it is in.
//!
//! The newest is the newest of two readings: the messages held as
//! waiting, which a conversation's history gave, and the mentions of
//! the person a search found (`mentioned.rs`), a thread's replies among
//! them, which no history gives and no read mark counts. So a mention
//! in a thread's reply moves the stamp and the channel's id and leaves
//! the count as it was.
//!
//! A message that waits is the newest told only where it was said since
//! the daemon started, since the count tells of an older one. No count
//! tells of a mention found, so one said in the [`FOUND_BEFORE`] before
//! the start is told too: a switch starts the daemon again many times a
//! day, and a mention said between the last search of the one stopped
//! and the start of the next would else be told to nobody. So a daemon
//! started again may step the stamp back, by less than that long, where
//! the newest it told before was of a message a search doesn't find, as
//! one naming everyone in its channel; one down for longer tells nothing
//! of what was said meanwhile.

use serde_json::{Map, Value, json};

use super::mentioned::Mention;
use super::unit::{Sort, fields, is_id, is_stamp};
use crate::unreads::Said;

/// The rounds what waits on the person is held back while Slack has
/// been read only in part, just after a start, so its newest isn't told
/// message by message as they are loaded.
pub const HELD_ROUNDS: u32 = 6;

/// How long before the daemon started a mention a search found may have
/// been said and still be told, in milliseconds: five minutes, which is
/// longer than a search is from the next and a switch takes to start
/// the daemon again.
pub const FOUND_BEFORE: u64 = 5 * 60 * 1000;

/// What has waited on the person since the daemon started, as far as a
/// cell is told of it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Waits {
    /// When the daemon started, in the messages' milliseconds: a
    /// message said before it is never the newest told.
    since: u64,
    /// The newest message seen waiting in a channel: when it was said,
    /// its stamp and its channel's id. Never an older one than was held
    /// before.
    newest: Option<(u64, String, String)>,
    /// The rounds held back so far for Slack being read only in part.
    held: u32,
    /// Whether a round has been handed on, after which none is held.
    handed: bool,
    /// The mentions of the person the last search found.
    mentioned: Vec<Mention>,
}

impl Waits {
    /// What waits from `since` on, in milliseconds since the epoch.
    pub fn since(since: u64) -> Self {
        Self {
            since,
            ..Self::default()
        }
    }

    /// Takes `found`, the mentions of the person a search found, in
    /// place of what the search before it did.
    pub fn mentioned(&mut self, found: Vec<Mention>) {
        self.mentioned = found;
    }

    /// Whether a mention a search found is in the conversation `id`,
    /// so what Slack says the conversation is is kept while it is held.
    pub fn names(&self, id: &str) -> bool {
        self.mentioned.iter().any(|found| found.channel == id)
    }

    /// Each message that could be the newest told, by when it was said,
    /// its stamp and its conversation's id: each of `said` that waits,
    /// said since the daemon started, and each mention a search found,
    /// said no longer than [`FOUND_BEFORE`] before that. One whose
    /// stamp or conversation isn't of its letters is none.
    fn could_be_told<'held>(
        &'held self,
        said: &'held Said,
    ) -> impl Iterator<Item = (u64, &'held str, &'held str)> {
        let waiting = said.messages.iter().filter(|message| {
            message.done.is_none()
                && is_stamp(&message.ts)
                && is_id(&message.channel)
                && message.at >= self.since
        });
        let waiting = waiting.map(|message| (message.at, &*message.ts, &*message.channel));
        let from = self.since.saturating_sub(FOUND_BEFORE);
        let found = self.mentioned.iter().filter(move |found| found.at >= from);
        let found = found.map(|found| (found.at, &*found.stamp, &*found.channel));
        waiting.chain(found)
    }

    /// The conversation Slack must say the sort of before the newest
    /// message waiting in what a round read, or the newest mention a
    /// search found, can be told, if there is
    /// one: that of the newest message that could be the newest told,
    /// said since the start and after the one held, whose conversation
    /// `sort` says nothing of. A message in a direct conversation, or
    /// in one that `rests` unasked, is passed over for the next newest,
    /// and a channel's ends the search, since it is the one told. So
    /// Slack is asked of one conversation a round at most, and only of
    /// one whose message would be told.
    pub fn unsorted<'held>(
        &'held self,
        said: &'held Said,
        sort: impl Fn(&str) -> Option<Sort>,
        rests: impl Fn(&str) -> bool,
    ) -> Option<&'held str> {
        let held = self.newest.as_ref().map(|(at, _, _)| *at);
        let mut newer: Vec<_> = self
            .could_be_told(said)
            .filter(|(at, _, _)| held.is_none_or(|held| held < *at))
            .collect();
        newer.sort_by_key(|(at, _, _)| std::cmp::Reverse(*at));
        for (_, _, channel) in newer {
            match sort(channel) {
                Some(Sort::Channel) => return None,
                Some(Sort::Direct) => {}
                None if rests(channel) => {}
                None => return Some(channel),
            }
        }
        None
    }

    /// What waits on the person in what a round read, `sort` saying
    /// what Slack says each conversation is: how many messages wait
    /// now, and the newest that has waited in a channel or that a
    /// search found mentioning them in one, by its stamp
    /// and its channel's id. A message whose stamp or conversation
    /// isn't of its letters is passed over, never hiding a sound one
    /// beneath it. None while Slack has been read only in part since
    /// the start, for [`HELD_ROUNDS`] at most.
    ///
    /// A message in a direct conversation, or in one Slack hasn't said
    /// the sort of, is counted in `waiting` and nothing else of it is
    /// told, so no cell learns which conversation it is in or when it
    /// was said.
    ///
    /// `latest` and `where` only move to a newer message, and only to
    /// one said since the daemon started, or found by a search and said
    /// a little before it ([`FOUND_BEFORE`]): reading the newest in Slack
    /// lowers `waiting` and leaves them, so a cell told they moved is
    /// told of something said, not of something read, and a daemon
    /// started again never steps them back to an older message still
    /// waiting, since the node keeps what a line leaves unsaid. A round
    /// that reads none waiting says `waiting` 0, so the wait ending is
    /// told too.
    pub fn fields(
        &mut self,
        said: &Said,
        sort: impl Fn(&str) -> Option<Sort>,
    ) -> Option<Map<String, Value>> {
        if !said.whole && !self.handed && self.held < HELD_ROUNDS {
            self.held += 1;
            return None;
        }
        self.handed = true;
        let waiting = || {
            said.messages.iter().filter(|message| {
                message.done.is_none() && is_stamp(&message.ts) && is_id(&message.channel)
            })
        };
        let newest = self
            .could_be_told(said)
            .filter(|(_, _, channel)| sort(channel) == Some(Sort::Channel))
            .max_by_key(|(at, _, _)| *at)
            .map(|(at, stamp, channel)| (at, stamp.to_owned(), channel.to_owned()));
        if let Some(newest) = newest
            && self.newest.as_ref().is_none_or(|(at, _, _)| *at < newest.0)
        {
            self.newest = Some(newest);
        }
        let mut held = fields([("waiting", json!(waiting().count()))]);
        if let Some((_, stamp, channel)) = &self.newest {
            held.insert("latest".to_owned(), json!(stamp));
            held.insert("where".to_owned(), json!(channel));
        }
        Some(held)
    }
}
