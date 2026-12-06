//! What waits on the person, as a cell sensing it is told: how many
//! messages wait now, direct ones among them, and of the newest said in
//! a channel since the daemon started, its stamp and its channel's id.
//! Of a direct message only that it is one more waiting is ever told:
//! never its stamp, nor which conversation it is in.

use serde_json::{Map, Value, json};

use super::unit::{Sort, fields, is_id, is_stamp};
use crate::unreads::Said;

/// The rounds what waits on the person is held back while Slack has
/// been read only in part, just after a start, so its newest isn't told
/// message by message as they are loaded.
pub const HELD_ROUNDS: u32 = 6;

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
}

impl Waits {
    /// What waits from `since` on, in milliseconds since the epoch.
    pub fn since(since: u64) -> Self {
        Self {
            since,
            ..Self::default()
        }
    }

    /// What waits on the person in what a round read, `sort` saying
    /// what Slack says each conversation is: how many messages wait
    /// now, and the newest that has waited in a channel, by its stamp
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
    /// one said since the daemon started: reading the newest in Slack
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
        let newest = waiting()
            .filter(|message| {
                message.at >= self.since && sort(&message.channel) == Some(Sort::Channel)
            })
            .max_by_key(|message| message.at);
        if let Some(newest) = newest
            && self
                .newest
                .as_ref()
                .is_none_or(|(at, _, _)| *at < newest.at)
        {
            self.newest = Some((newest.at, newest.ts.clone(), newest.channel.clone()));
        }
        let mut held = fields([("waiting", json!(waiting().count()))]);
        if let Some((_, stamp, channel)) = &self.newest {
            held.insert("latest".to_owned(), json!(stamp));
            held.insert("where".to_owned(), json!(channel));
        }
        Some(held)
    }
}
