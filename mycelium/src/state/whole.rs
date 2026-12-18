//! The newest messages a node holds whole, and what a reader that
//! wants a message's words is handed of each it asks for.
//!
//! Only a reader of words wants one whole: the latest a socket is
//! asked for, a watch's first state, a get of a message by its key.
//! Most ask for the newest, so the newest are held whole and handed
//! from memory. An older one is handed as the node holds it, without its
//! words ([`Wordless`]), for whoever asked to read them of its file
//! in the store once the node is let go, since no file is read while
//! it is locked.

use std::collections::HashMap;
use std::sync::Arc;

use super::wordless::ById;
use super::{KEPT_MESSAGES, State, Wordless, sent_first};
use crate::group::{Group, Pattern};
use crate::record::Message;

/// How many of the newest messages a node holds whole: over an hour
/// of a day of seventy-five thousand, and some 10 MiB of them where
/// a message's file is 2.5 KB.
pub const WHOLE: usize = 4_096;

const _: () = assert!(
    WHOLE < KEPT_MESSAGES,
    "a node lets go of no message it holds whole for its count"
);

/// A message found for a reader that wants its words.
#[derive(Debug, Clone)]
pub struct Found {
    /// What the node holds of it.
    pub sent: Arc<Wordless>,
    /// The message whole, where it is among the newest, which the
    /// node holds so.
    pub whole: Option<Arc<Message>>,
}

impl State {
    /// Holds `message`, one the node doesn't hold yet, its time said
    /// in one form: in its place by when it was sent, however late
    /// it arrives, and whole where that place is among the newest.
    /// Those the node keeps no longer are let go ([`super::kept`]).
    pub(super) fn keep(&mut self, message: Message) {
        let now = jiff::Timestamp::now();
        let sent = Arc::new(Wordless::of(&message));
        let at = self
            .messages
            .partition_point(|held| sent_first(held, &sent));
        let newer = self.messages.len() - at;
        self.messages.insert(at, Arc::clone(&sent));
        self.message_ids.insert(ById(sent));
        self.came += 1;
        self.unanswered.add(&message, now.as_millisecond());
        // The whole ones are the newest held, in the same order, so
        // one sent before them all is among them only while they are
        // fewer than a node holds.
        if let Some(place) = self.whole.len().checked_sub(newer) {
            self.whole.insert(place, Arc::new(message));
            if self.whole.len() > WHOLE {
                self.whole.pop_front();
            }
        }
        self.let_go(now);
    }

    /// The message `back` places before the newest held, whole, where
    /// the node holds it so.
    fn whole_at(&self, back: usize) -> Option<Arc<Message>> {
        let at = self.whole.len().checked_sub(back + 1)?;
        self.whole.get(at).cloned()
    }

    /// The message held under `id`, or none where none is: whole
    /// where it is among the newest. What the node holds of it is
    /// found by its id, and its place among those held by when it
    /// was sent, as they are ordered, so one far back costs no pass
    /// over them.
    #[must_use]
    pub fn found(&self, id: &str) -> Option<Found> {
        let sent = Arc::clone(&self.message_ids.get(id)?.0);
        let held = &self.messages;
        let at = held.partition_point(|held| sent_first(held, &sent));
        let back = self.messages.len().checked_sub(at + 1);
        let whole = back.and_then(|back| self.whole_at(back));
        let whole = whole.filter(|whole| whole.id == id);
        Some(Found { sent, whole })
    }

    /// The latest `limit` messages to the groups `groups` hears, oldest
    /// first.
    #[must_use]
    pub fn recent(&self, groups: &Pattern, limit: usize) -> Vec<Found> {
        self.recent_where(groups, limit, |_| Some(true))
    }

    /// The latest `limit` messages to the groups `groups` hears that
    /// `keeps` keeps, oldest first: one it doesn't keep is passed over
    /// before any is counted, so as many as were asked for are found
    /// where the node holds them. One `keeps` can't judge without its
    /// words, of which it says nothing, is handed with the rest and
    /// not counted, for its asker to judge once it has read them and
    /// then take the latest of what it kept.
    pub fn recent_where(
        &self,
        groups: &Pattern,
        limit: usize,
        keeps: impl Fn(&Wordless) -> Option<bool>,
    ) -> Vec<Found> {
        let mut found = Vec::new();
        let mut counted = 0;
        for (back, sent) in self.messages.iter().rev().enumerate() {
            if counted == limit {
                break;
            }
            if !sent.groups.iter().any(|group| groups.matches(group)) {
                continue;
            }
            let kept = keeps(sent);
            if kept == Some(false) {
                continue;
            }
            counted += usize::from(kept == Some(true));
            let whole = self.whole_at(back);
            found.push(Found {
                sent: Arc::clone(sent),
                whole,
            });
        }
        found.reverse();
        found
    }

    /// The latest `each` messages of every group, oldest first: what each
    /// conversation was saying lately, however quiet the others are. A
    /// message to several groups is among them while it is among the
    /// latest of any. What the node holds of each is the one held,
    /// shared and not copied, so one handed out twice is known for the
    /// same without being read.
    #[must_use]
    pub fn latest_by_group(&self, each: usize) -> Vec<Found> {
        let mut counted: HashMap<&Group, usize> = HashMap::new();
        let mut found = Vec::new();
        for (back, sent) in self.messages.iter().rev().enumerate() {
            let mut latest = false;
            for group in &sent.groups {
                let count = counted.entry(group).or_default();
                latest |= *count < each;
                *count += 1;
            }
            if latest {
                let whole = self.whole_at(back);
                found.push(Found {
                    sent: Arc::clone(sent),
                    whole,
                });
            }
        }
        found.reverse();
        found
    }
}
