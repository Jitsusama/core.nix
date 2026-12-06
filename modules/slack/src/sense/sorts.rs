//! What sort Slack says each conversation is, as it is learnt and kept.
//!
//! A conversation is read for a cell only as a channel, and it is one
//! only on Slack's own word for it: `conversations.info` saying it is a
//! channel and no direct message. The lists `client.counts` gives each
//! round are believed one way only. A conversation among the direct
//! messages is one, and is asked nothing of; one among the channels is
//! as unknown as one listed nowhere, since a list is where Slack files
//! a conversation and not what it says it is.
//!
//! Each conversation is asked of once, and the answer kept while a unit
//! names it or a message waits in it. One Slack won't say the sort of,
//! or can't find, rests [`RESTS_UNSAID`] asking rounds before it is
//! asked again, and that rest is kept whether or not a unit still names
//! it, so a cell saying ids of its own choosing costs the person's
//! sign-in one ask for each and no more. One the asking stopped at two
//! times running rests as a unit Slack wouldn't read does, so a
//! conversation Slack answers badly of doesn't stop every round.

use std::collections::BTreeMap;

use serde_json::Value;

use super::unit::{Listed, Sort, sort_of};
use super::{RESTS_UNREAD, Short, short};
use crate::{Account, Slack};

/// The asking rounds a conversation Slack wouldn't say the sort of is
/// left unasked: two hours of them, since what a conversation is
/// doesn't change, and an id Slack can't find it seldom finds later.
pub const RESTS_UNSAID: u32 = 240;

/// What Slack has said each conversation is, and those it wouldn't say
/// it of.
#[derive(Debug, Default)]
pub struct Sorts {
    /// What sort Slack answered each conversation is.
    learned: BTreeMap<String, Sort>,
    /// Each conversation Slack wouldn't say the sort of, and the asking
    /// rounds it rests yet. It holds no more than were asked of in as
    /// many rounds as the longest rest, each costing an ask to add.
    unsaid: BTreeMap<String, u32>,
    /// The conversation the last asking stopped at, if it stopped.
    stopped_at: Option<String>,
}

impl Sorts {
    /// What sort of conversation `id` is, as far as Slack has said: a
    /// direct message where this round's `listed` holds it as one, and
    /// otherwise what it answered when asked, none where it wasn't.
    pub fn of(&self, id: &str, listed: &Listed) -> Option<Sort> {
        if listed.direct(id) {
            Some(Sort::Direct)
        } else {
            self.learned.get(id).copied()
        }
    }

    /// Whether `id` is left unasked for now, Slack having said no sort
    /// of it or stopped at it.
    pub fn rests(&self, id: &str) -> bool {
        self.unsaid.contains_key(id)
    }

    /// Takes that Slack said `id` is of `sort`: its word alone, which
    /// only [`Sorts::took`] and this module's cases hand it.
    pub(super) fn learn(&mut self, id: &str, sort: Sort) {
        self.learned.insert(id.to_owned(), sort);
    }

    /// Asks Slack what sort of conversation `id` is and keeps what it
    /// answers ([`Sorts::took`]).
    pub fn asked(&mut self, slack: &Slack, account: &Account, id: &str) -> Result<Sort, Short> {
        let said = slack
            .ask(account, "conversations.info", &[("channel", id)])
            .ok();
        self.took(id, said.as_ref())
    }

    /// Keeps what Slack `said` when asked what sort of conversation
    /// `id` is, none where it gave no answer. One it won't say the sort
    /// of rests, and is unread; a stop keeps nothing, but for the
    /// second running at one `id`, which rests it.
    pub(super) fn took(&mut self, id: &str, said: Option<&Value>) -> Result<Sort, Short> {
        let sort = match said.map(short) {
            None | Some(Some(Short::Stop)) => {
                if self.stopped_at.as_deref() == Some(id) {
                    self.stopped_at = None;
                    self.unsaid.insert(id.to_owned(), RESTS_UNREAD);
                } else {
                    self.stopped_at = Some(id.to_owned());
                }
                return Err(Short::Stop);
            }
            Some(Some(_)) => None,
            Some(None) => said.and_then(sort_of),
        };
        self.stopped_at = None;
        let Some(sort) = sort else {
            self.unsaid.insert(id.to_owned(), RESTS_UNSAID);
            return Err(Short::Unread);
        };
        self.learn(id, sort);
        Ok(sort)
    }

    /// Takes that a round asking Slack went by: each rest is one round
    /// shorter, and one that ended is forgotten.
    pub fn turned(&mut self) {
        self.unsaid.retain(|_, rests| {
            *rests = rests.saturating_sub(1);
            *rests > 0
        });
    }

    /// Keeps what was learnt only of the conversations `named` holds,
    /// those a unit names or a message waits in. What rests is kept
    /// whatever names it.
    pub fn keep(&mut self, named: impl Fn(&str) -> bool) {
        self.learned.retain(|id, _| named(id));
    }
}

#[cfg(test)]
mod tests;
