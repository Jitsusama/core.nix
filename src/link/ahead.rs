//! The lines a worker's link sent ahead of their sayer, to say again.
//!
//! A machine that hears another as a worker takes a line only from a
//! sender that holds a presence through the link, and waits two
//! minutes for one ([`super::waiting`]). A link sends its words ahead
//! of its presences as it opens, and a room back from a start opens
//! its link ahead of every seat: on 8 December 2026 one sent its home
//! the lines thirteen seats had said before the stop, the seats came
//! back over five minutes, and home let 54 lines go at its two. No
//! link said one again, since each was counted as sent.
//!
//! So a link of a machine not known to be lasting remembers each
//! line of its own sessions that went while no session answering to
//! its sender lived there, by that sender, and says it again behind
//! a presence it says of a session that does, once. The far end
//! judges a line said again afresh: one it kept is answered unsaid,
//! and one it let go is taken now its sender holds a presence.
//!
//! What is owed again goes [`A_KEEP`] a keep, as a day's reading
//! back does and never as one burst at the node every room's link
//! ends at (council 000141), and as it went the first time: it is
//! judged by nothing more, held back by nothing, and counted as
//! sent throughout.
//!
//! Nothing is held back by this, so a line whose sayer never comes
//! goes once, as before. What is remembered is the link's own, in
//! memory: a link that ends forgets it, and the next sends again only
//! what is within its reach. It is bounded ([`MOST`], [`LONGEST`]),
//! the link saying once when it is full, and a line is let go a day
//! after it was sent, as far back as a room reads its own for the
//! machine that made it.

use std::collections::{BTreeSet, HashMap, VecDeque};

use crate::store::folders::sent_since;

/// The most lines a link remembers as sent ahead of their sayer,
/// those owed again among them: a busy room's seats say some
/// hundreds in the hour a link holds back, and one past these goes
/// as it did before, once.
pub(super) const MOST: usize = 4096;

/// The longest sender a line is remembered by, in bytes: one longer
/// is no address a session lists.
const LONGEST: usize = 64;

/// The most lines said again between two keeps, as many as a slice
/// of a day's reading back.
pub(super) const A_KEEP: usize = 200;

/// The lines a link sent while no session answering to their sender
/// lived on its machine, by that sender in upper case, as names are
/// matched, each by its id; and those of them owed again, their
/// sender's presence said since.
#[derive(Debug)]
pub(super) struct Ahead {
    /// Each sender's lines.
    of: HashMap<String, BTreeSet<String>>,
    /// How many lines those are.
    lines: usize,
    /// The lines owed again, the oldest of each sender first.
    owed: VecDeque<String>,
    /// How many more may go again before the next keep.
    may: usize,
    /// Whether a line has gone unremembered for want of room.
    full: bool,
}

impl Default for Ahead {
    fn default() -> Self {
        Self {
            of: HashMap::new(),
            lines: 0,
            owed: VecDeque::new(),
            may: A_KEEP,
            full: false,
        }
    }
}

impl Ahead {
    /// Whether there is no room to remember one more line.
    pub(super) fn is_full(&self) -> bool {
        self.lines + self.owed.len() >= MOST
    }

    /// Whether any line is remembered that isn't owed again yet.
    pub(super) fn waits(&self) -> bool {
        !self.of.is_empty()
    }

    /// Notes that a line went unremembered for want of room, and
    /// answers whether it is the first on this link.
    pub(super) fn went_past(&mut self) -> bool {
        !std::mem::replace(&mut self.full, true)
    }

    /// Remembers that the line `id`, signed `from`, went ahead of its
    /// sayer, where there is room and its sender is one to keep.
    pub(super) fn went(&mut self, from: &str, id: &str) {
        if self.is_full() || from.len() > LONGEST {
            return;
        }
        let ids = self.of.entry(from.to_ascii_uppercase()).or_default();
        self.lines += usize::from(ids.insert(id.to_owned()));
    }

    /// Owes again the lines that went ahead of a sender among
    /// `names`, what a session whose presence was just said answers
    /// to: oldest first, as an id sorts, and awaited no more.
    pub(super) fn behind(&mut self, names: &[String]) {
        let mut again = BTreeSet::new();
        for name in names {
            if self.of.is_empty() {
                break;
            }
            if let Some(ids) = self.of.remove(&name.to_ascii_uppercase()) {
                self.lines -= ids.len();
                again.extend(ids);
            }
        }
        self.owed.extend(again);
    }

    /// The next lines to say again, as many as may go before the
    /// next keep, owed no more.
    pub(super) fn next(&mut self) -> Vec<String> {
        let many = self.may.min(self.owed.len());
        self.may -= many;
        self.owed.drain(..many).collect()
    }

    /// How many lines are still owed again.
    pub(super) fn left(&self) -> usize {
        self.owed.len()
    }

    /// Forgets every line, as on a machine since known to be
    /// lasting, whose far ends wait on no presence of its senders.
    pub(super) fn forget(&mut self) {
        self.of.clear();
        self.owed.clear();
        self.lines = 0;
    }

    /// A keep: lets go of each line sent before `since`, in
    /// milliseconds since the epoch, and lets [`A_KEEP`] more go
    /// again.
    pub(super) fn keep(&mut self, since: i64) {
        self.may = A_KEEP;
        self.owed.retain(|id| sent_since(id, since));
        if self.of.is_empty() {
            return;
        }
        self.of.retain(|_, ids| {
            ids.retain(|id| sent_since(id, since));
            !ids.is_empty()
        });
        self.lines = self.of.values().map(BTreeSet::len).sum();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    /// A time, in milliseconds since the epoch.
    const NOW: i64 = 1_796_700_000_000;

    /// A minute, and a minute short of an hour.
    const MINUTE: Duration = Duration::from_secs(60);
    const SHORT_OF_AN_HOUR: Duration = Duration::from_secs(59 * 60);

    /// The id of the line EBB002 said at `at`, its `n`th.
    fn said_at(at: i64, n: usize) -> String {
        format!("{at}-EBB002-1-{n}")
    }

    /// What a session answering to EBB002 answers to.
    fn ebb() -> Vec<String> {
        vec!["ebb002".to_owned(), "EBB002".to_owned()]
    }

    // Council 000143: a line was remembered a day, so one said
    // again behind a seat that started hours later reached a far
    // end as live. It is remembered an hour from when it went.
    #[tokio::test(start_paused = true)]
    async fn a_keep_lets_go_a_line_that_went_an_hour_ago_and_keeps_one_that_went_since() {
        let mut ahead = Ahead::default();
        let (old, young) = (said_at(NOW, 0), said_at(NOW, 1));
        ahead.went("EBB002", &old);
        tokio::time::advance(MINUTE).await;
        ahead.went("EBB002", &young);
        tokio::time::advance(SHORT_OF_AN_HOUR).await;
        ahead.keep(0);
        ahead.behind(&ebb());
        assert_eq!(
            ahead.next(),
            [young],
            "the one that went within the hour is owed again, and the one before it let go"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_keep_lets_go_a_line_owed_again_that_went_an_hour_ago() {
        let mut ahead = Ahead::default();
        let (old, young) = (said_at(NOW, 0), said_at(NOW, 1));
        ahead.went("EBB002", &old);
        tokio::time::advance(MINUTE).await;
        ahead.went("EBB002", &young);
        ahead.behind(&ebb());
        tokio::time::advance(SHORT_OF_AN_HOUR).await;
        ahead.keep(0);
        assert_eq!(
            ahead.next(),
            [young],
            "what is owed ages as what is awaited does"
        );
    }
}
