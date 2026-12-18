//! Which messages a node keeps in memory and which it lets go: the
//! rule, its three bounds, and what a node reads of its store by it.
//!
//! A node's ties say the talk of the last day, folded of the messages
//! it holds, and the fold it keeps hears each message that comes only
//! while none the node let go since was sent within the day. So a
//! node holds the day whole, however many messages it is. A count
//! alone, fifty thousand whatever the day holds, is sized for a week
//! of a few thousand: of a day of seventy thousand it reaches back
//! fifteen hours, every message taken lets go one of the day and has
//! the whole day folded again, 35 times a minute, and the ties said
//! of the last day are made of fifteen hours.

use super::State;

/// How many messages a node keeps whatever their age, the newest: what
/// a quiet week leaves it of the days before the last.
pub const KEPT_MESSAGES: usize = 50_000;

/// How long a message is kept however many came since, in
/// milliseconds: the day a tie of talk lives, and a minute more, since
/// whoever folds the day read their clock before the newest message
/// came, and a message let go must be past the day by that clock too.
pub const KEPT_FOR: i64 = (24 * 60 + 1) * 60 * 1000;

/// The most messages a node keeps, the fail-safe a flood meets: a day
/// of more is held to these, the oldest let go, and its ties say less
/// than the day until fewer come.
pub const KEPT_AT_MOST: usize = 250_000;

const _: () = assert!(
    KEPT_FOR > crate::node::tie::LIVES_FOR,
    "a message is kept for longer than a tie of talk lives"
);

impl State {
    /// Lets go of the oldest messages held that a node doesn't keep,
    /// as its clock says `now`: past [`KEPT_MESSAGES`] of them, each
    /// sent more than [`KEPT_FOR`] before the newest it holds, and
    /// past [`KEPT_AT_MOST`], each whenever it was sent. The day is
    /// counted back from `now` where the newest says a later time: a
    /// message may say any, and one dated a week ahead would
    /// otherwise have every message of the real day let go. The log
    /// is told once as the node comes to its most, and not again
    /// until it has held fewer and come to it again, since at its
    /// most each message that comes lets go one of the day.
    pub(super) fn let_go(&mut self, now: jiff::Timestamp) {
        if self.messages.len() <= KEPT_MESSAGES {
            self.at_most = false;
            return;
        }
        let from = self.kept_from(now);
        let mut most = false;
        while self.messages.len() > KEPT_MESSAGES {
            let past = (self.messages.front()).is_some_and(|oldest| *oldest.at < *from);
            let over = self.messages.len() > KEPT_AT_MOST;
            if !past && !over {
                break;
            }
            most |= !past;
            if let Some(gone) = self.messages.pop_front() {
                self.message_ids.remove(gone.id.as_str());
            }
        }
        if most && !self.at_most {
            said!(
                "holds {KEPT_AT_MOST} messages, its most, and lets go of ones sent within \
                 the day: the ties of talk say less than the day until fewer come"
            );
        }
        self.at_most = most || (self.at_most && self.messages.len() >= KEPT_AT_MOST);
    }

    /// The time, in the one form a message's is held in, that the
    /// oldest message kept for its age was sent at or after, as the
    /// node's clock says `now`. Nothing is sent before a time that
    /// can't be said, so none is let go for its age then.
    fn kept_from(&self, now: jiff::Timestamp) -> String {
        let newest = (self.messages.back()).and_then(|newest| newest.at.parse().ok());
        let newest = newest.map_or(now, |newest: jiff::Timestamp| newest.min(now));
        let from = newest.as_millisecond().saturating_sub(KEPT_FOR);
        let from = jiff::Timestamp::from_millisecond(from);
        from.map_or_else(|_| String::new(), |from| format!("{from:.3}"))
    }
}

/// The ids among `ids`, a store's messages in the order they were
/// sent, that a node reads as its clock says `now`, in milliseconds
/// since the epoch: those it would keep of them, by when each id says
/// it was sent. An older one would be let go as soon as it was read.
pub(crate) fn newest(mut ids: Vec<String>, now: i64) -> Vec<String> {
    let sent = |id: &String| crate::store::folders::sent_at(id);
    let last = ids.last().and_then(sent).map_or(now, |last| last.min(now));
    let of_the_day = |at: &Option<i64>| at.is_some_and(|at| last - at < KEPT_FOR);
    let day = ids.iter().rev().map(sent).take_while(of_the_day).count();
    let kept = day.clamp(KEPT_MESSAGES, KEPT_AT_MOST);
    ids.split_off(ids.len().saturating_sub(kept))
}
