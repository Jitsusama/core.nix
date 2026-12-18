//! The mentions of the person that a search of Slack finds, a reply in
//! a thread among them. What waits on them is held from each
//! conversation's history from its read mark on (`messages.rs`), and a
//! history gives no reply of a thread, so a mention in one moved
//! nothing a cell senses. One search every [`SEARCHED_EVERY`] rounds,
//! `search.messages` for the person's own id as a mention's markup
//! holds it, newest first, finds each wherever it was said and whether
//! or not it was read, and the newest in a channel is told as the
//! newest that waits is (`waits.rs`): by its stamp and its channel's
//! id, and never by a word of it.
//!
//! A match Slack flags as in a direct message, one person's or a
//! group's, is dropped as it is read, and so is one the person said
//! themselves. Any other is told only once Slack says its conversation
//! is a channel, asked as for a message that waits (`sorts.rs`).
//!
//! A search Slack refuses the sign-in rests as a unit it won't read
//! does, and is counted with those, so thread mentions going untold
//! shows in the journal; one it stops at rests as long and ends the
//! round, as a stop at any unit does.
//!
//! Both asks made of Slack for what waits on the person, beyond the
//! units a round reads, are made here: the search, and what the
//! conversation of the newest that could be told is.

use std::io::Write;

use sense_reader::unit::Unit;
use serde_json::Value;

use super::unit::{Listed, is_id, is_stamp};
use super::{RESTS_UNREAD, Sense, Short, short};
use crate::unreads::Said;
use crate::{Account, Slack};

/// The rounds from one search for the person's mentions to the next:
/// one a minute, which is as often as a machine asking this one over a
/// link is told of a source.
pub const SEARCHED_EVERY: u32 = 2;

/// How many matches a search is asked for, newest first: only the
/// newest in a channel is told, and those above it are the few in
/// direct messages or said by the person themselves.
const MOST_FOUND: &str = "20";

/// One mention of the person a search found: when it was said, in
/// milliseconds, its stamp and its conversation's id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    pub at: u64,
    pub stamp: String,
    pub channel: String,
}

/// The mentions of the person `me` in Slack's answer to a search for
/// them, each by its stamp and its conversation's id, read by their
/// own letters and dropped where they aren't of them. One in a
/// conversation Slack flags as a direct message, one person's or a
/// group's, is none, nor is one `me` said.
pub fn mentions(said: &Value, me: &str) -> Vec<Mention> {
    let matches = said.pointer("/messages/matches").and_then(Value::as_array);
    matches
        .into_iter()
        .flatten()
        .filter_map(|one| {
            let channel = one.get("channel")?;
            let flagged = |key: &str| channel.get(key).and_then(Value::as_bool) == Some(true);
            let stamp = one.get("ts")?.as_str().filter(|stamp| is_stamp(stamp))?;
            let id = channel.get("id")?.as_str().filter(|id| is_id(id))?;
            let mine = one.get("user").and_then(Value::as_str) == Some(me);
            let direct = flagged("is_im") || flagged("is_mpim");
            let at = crate::millis(stamp)?;
            (!mine && !direct).then(|| Mention {
                at,
                stamp: stamp.to_owned(),
                channel: id.to_owned(),
            })
        })
        .collect()
}

impl Sense {
    /// The conversation Slack is to be asked the sort of so the newest
    /// message waiting on the person, or the newest mention of them a
    /// search found, can be told ([`super::Waits::unsorted`]).
    pub(super) fn unsorted(&self, said: &Said, listed: &Listed) -> Option<String> {
        let sorts = &self.sorts;
        let unsorted = self
            .waits
            .unsorted(said, |id| sorts.of(id, listed), |id| sorts.rests(id));
        unsorted.map(str::to_owned)
    }

    /// Asks Slack what sort the conversation `id` is, for what waits on
    /// the person, and answers whether the round goes on: a stop rests
    /// the asking and is held against `id`, as a unit's is.
    pub(super) fn sorted(
        &mut self,
        slack: &Slack,
        account: &Account,
        id: &str,
        notes: &mut dyn Write,
    ) -> bool {
        if self.sorts.asked(slack, account, id) == Err(Short::Stop) {
            self.sorts.stopped(id, None, false);
            self.stops(notes);
            return false;
        }
        self.answers(notes);
        true
    }

    /// Whether the person's mentions are searched for in a round that
    /// asks Slack now: every [`SEARCHED_EVERY`]th, and none while the
    /// search for `unit`, what waits on them, rests, Slack having
    /// refused it or stopped at it.
    pub(super) fn searches(&self, unit: &Unit) -> bool {
        self.search_in == 0 && self.refused.get(unit).is_none_or(|rests| *rests == 0)
    }

    /// Searches Slack for mentions of the person signed in, where a
    /// search is due, for `unit`, what waits on them, and keeps what it
    /// found for what waits to tell. Answers whether the round goes on:
    /// a search Slack refuses rests, and one it stops at rests and ends
    /// the round.
    pub(super) fn searched(
        &mut self,
        slack: &Slack,
        account: &Account,
        unit: &Unit,
        notes: &mut dyn Write,
    ) -> bool {
        if !self.searches(unit) {
            self.search_in = self.search_in.saturating_sub(1);
            return true;
        }
        self.search_in = SEARCHED_EVERY - 1;
        let asked = slack.ask(
            account,
            "search.messages",
            &[
                ("query", &format!("<@{}>", account.user)),
                ("count", MOST_FOUND),
                ("sort", "timestamp"),
                ("sort_dir", "desc"),
            ],
        );
        let short = asked.as_ref().map_or(Some(Short::Stop), short);
        match (asked, short) {
            (Ok(said), None) => {
                self.refused.remove(unit);
                self.waits.mentioned(mentions(&said, &account.user));
                self.answers(notes);
                true
            }
            (_, Some(Short::Stop)) => {
                self.refused.insert(unit.clone(), RESTS_UNREAD);
                self.stops(notes);
                false
            }
            _ => {
                self.refused.insert(unit.clone(), RESTS_UNREAD);
                self.answers(notes);
                true
            }
        }
    }
}
