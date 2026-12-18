//! The lines a worker's link sent ahead of their sayer, to say again.
//!
//! A machine that hears another as a worker takes a line only from a
//! sender that holds a presence through the link, and waits two
//! minutes for one ([`super::waiting`]). A link says a line as the
//! store's watch tells of it, which may be ahead of the keep that
//! says its sayer's presence, and a machine back from a start opens
//! its link ahead of every session: one sent its home the lines
//! thirteen sessions had said before the stop, the sessions came
//! back over five minutes, and home let 54 lines go at its two. No
//! link said one again, since each was counted as sent.
//!
//! So a link of a machine not known to be lasting remembers each
//! line of its own sessions that went while it stood by the
//! presence of no session answering to its sender, having said
//! none or said it ended, by that sender, whether or not one lived
//! there, and says it again behind a presence it says of a session
//! that does, once. The far end judges a line said again afresh:
//! one it kept is answered unsaid, and one it let go is taken now
//! its sender holds a presence. A line said under a name that,
//! of its machine's living sessions as its store last read them,
//! only ones the link leaves the other end untold of answer to,
//! past the most a worker tells another, is not remembered: no
//! presence of one is said while it is left so, and the line would
//! take a place here for an hour. That is so of a worker heard
//! as one. A line said while the other end has yet to say its
//! machine, or is held by its reach, is remembered whoever
//! answers to its name: that end's next word says which of them
//! it is told.
//!
//! What is owed again goes [`A_KEEP`] a keep, as a day's reading
//! back does and never as one burst at the node every room's link
//! ends at (council 000141), and as it went the first time: it is
//! judged by nothing more, held back by nothing, and counted as
//! sent throughout.
//!
//! Nothing is held back by this, so a line whose sayer never comes
//! goes once, as before. What is remembered is the link's own, in
//! memory: a link that ends forgets it, saying how many, and the
//! next sends again only what is within its reach. It is bounded
//! ([`MOST`], [`LONGEST`]), the link saying once when it is full.
//!
//! A line is let go an hour after it went ahead, as long as one
//! is held back for a session that might yet use it, awaited or
//! owed. A far end takes a line said again as it comes: what it
//! files as old talk it measures from its link's reach, so on a
//! link that stood for hours a line remembered a day reached a
//! reader as live, behind a seat that started hours on (council
//! 000143). The hour runs from when the link sent the line and
//! not from the time its id says: a room back from a stop of
//! hours sends what its seats said before it, and each is owed
//! again as its sayer comes back (council 000144). One sent over
//! a day back by its id is let go as before.

use std::collections::{BTreeMap, HashMap, VecDeque};

use tokio::time::Instant;

use crate::store::folders::sent_since;

/// The most lines a link remembers as sent ahead of their sayer,
/// those owed again among them: a busy machine's sessions say some hundreds
/// in the hour a link holds back, and one past these goes as it did before,
/// once.
pub(super) const MOST: usize = 4096;

/// The longest sender a line is remembered by, in bytes: one longer
/// is no address a session lists.
const LONGEST: usize = 64;

/// The most lines said again between two keeps, as many as a slice
/// of a day's reading back.
pub(super) const A_KEEP: usize = 200;

/// The lines a link sent while it stood by the presence of no
/// session answering to their sender, by that sender in upper case,
/// as names are matched, each by its id and with when it went; and
/// those of them owed again, their sender's presence said since.
#[derive(Debug)]
pub(super) struct Ahead {
    /// Each sender's lines, and when each went.
    of: HashMap<String, BTreeMap<String, Instant>>,
    /// How many lines those are.
    lines: usize,
    /// The lines owed again, the oldest of each sender first, and
    /// when each went.
    owed: VecDeque<(String, Instant)>,
    /// The lines [`Self::next`] last gave and that are not settled
    /// yet, by when each went: one of them put back keeps its
    /// hour, and one a link ends before saying is forgotten.
    gave: HashMap<String, Instant>,
    /// How many more may go again before the next keep.
    may: usize,
    /// Whether a line has gone unremembered for want of room.
    full: bool,
    /// Whether lines owed again have waited on this machine's node
    /// to say what it is.
    held: bool,
}

impl Default for Ahead {
    fn default() -> Self {
        Self {
            of: HashMap::new(),
            lines: 0,
            owed: VecDeque::new(),
            gave: HashMap::new(),
            may: A_KEEP,
            full: false,
            held: false,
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

    /// Notes that lines owed again wait on this machine's node to
    /// say what it is, and answers how many where they are the
    /// first on this link to.
    pub(super) fn held_first(&mut self) -> Option<usize> {
        (!self.owed.is_empty() && !std::mem::replace(&mut self.held, true))
            .then_some(self.owed.len())
    }

    /// How many lines a link that ends now forgets, and how many of
    /// them are owed again, where it remembers any. Those
    /// [`Self::next`] last gave that are not yet settled are owed
    /// still: a link that ends on a write forgets the rest of what
    /// it was saying.
    pub(super) fn forgotten(&self) -> Option<(usize, usize)> {
        let owed = self.owed.len() + self.gave.len();
        (self.lines + owed > 0).then_some((self.lines + owed, owed))
    }

    /// Remembers that the line `id`, signed `from`, went ahead of its
    /// sayer just now, where there is room and its sender is one to
    /// keep. One remembered already keeps when it first went.
    pub(super) fn went(&mut self, from: &str, id: &str) {
        self.went_at(from, id, Instant::now());
    }

    /// Remembers anew the line `id`, signed `from`, which
    /// [`Self::next`] just gave and which went not, its sayer
    /// having ended before it could: it waits for the next
    /// presence that answers to its sender, its hour running from
    /// when it first went, and another may go in its place before
    /// the next keep.
    pub(super) fn put_back(&mut self, from: &str, id: &str) {
        if let Some(at) = self.gave.remove(id) {
            self.may += 1;
            self.went_at(from, id, at);
        }
    }

    /// Notes that the line `id`, which [`Self::next`] just gave,
    /// went again, or isn't one to say again: this link owes it no
    /// more.
    pub(super) fn settled(&mut self, id: &str) {
        self.gave.remove(id);
    }

    fn went_at(&mut self, from: &str, id: &str, at: Instant) {
        if self.is_full() || from.len() > LONGEST {
            return;
        }
        let ids = self.of.entry(from.to_ascii_uppercase()).or_default();
        if !ids.contains_key(id) {
            ids.insert(id.to_owned(), at);
            self.lines += 1;
        }
    }

    /// Owes again the lines that went ahead of a sender among
    /// `names`, what a session whose presence was just said answers
    /// to: oldest first, as an id sorts, and awaited no more.
    pub(super) fn behind(&mut self, names: &[String]) {
        let mut again = BTreeMap::new();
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
        let given: Vec<(String, Instant)> = self.owed.drain(..many).collect();
        self.gave = given.iter().cloned().collect();
        given.into_iter().map(|(id, _)| id).collect()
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
        self.gave.clear();
        self.lines = 0;
    }

    /// A keep: lets go of each line that went over an hour ago, as
    /// long as a line is held back ([`super::HELD_FOR`]), or that
    /// its id says was sent before `since`, in milliseconds since
    /// the epoch, and lets [`A_KEEP`] more go again.
    pub(super) fn keep(&mut self, since: i64) {
        self.may = A_KEEP;
        self.gave.clear();
        let now = Instant::now();
        let stands = |id: &String, at: &Instant| {
            now.duration_since(*at) < super::HELD_FOR && sent_since(id, since)
        };
        self.owed.retain(|(id, at)| stands(id, at));
        if self.of.is_empty() {
            return;
        }
        self.of.retain(|_, ids| {
            ids.retain(|id, at| stands(id, at));
            !ids.is_empty()
        });
        self.lines = self.of.values().map(BTreeMap::len).sum();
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

    // Council 000144: the hour runs from when the line went, not
    // from the time its id says. A room back from a stop of hours
    // sends what its seats said before it, and each is owed again
    // as its seat comes back.
    #[tokio::test(start_paused = true)]
    async fn a_line_its_id_says_is_hours_old_is_kept_the_hour_after_it_went() {
        let mut ahead = Ahead::default();
        let old = said_at(NOW - 5 * 60 * 60 * 1_000, 0);
        ahead.went("EBB002", &old);
        tokio::time::advance(SHORT_OF_AN_HOUR).await;
        ahead.keep(0);
        ahead.behind(&ebb());
        assert_eq!(
            ahead.next(),
            [old],
            "a line sent hours before it went ahead is kept its hour"
        );
    }

    /// Remembers `many` lines EBB002 said from [`NOW`] on, and
    /// answers their ids, the oldest first.
    fn went(ahead: &mut Ahead, many: usize) -> Vec<String> {
        (0..many)
            .map(|n| {
                let id = said_at(NOW + i64::try_from(n).expect("a small number"), n);
                ahead.went("EBB002", &id);
                id
            })
            .collect()
    }

    // Council 000143: the bound is a keep's, not a pass's, whatever
    // says a presence between two keeps.
    #[test]
    fn no_more_go_again_between_two_keeps_than_a_keeps_worth() {
        let mut ahead = Ahead::default();
        let ids = went(&mut ahead, A_KEEP + 1);
        ahead.behind(&ebb());
        assert_eq!(
            ahead.next(),
            ids[..A_KEEP],
            "a keep's worth, the oldest first"
        );
        assert!(
            ahead.next().is_empty() && ahead.left() == 1,
            "no more until a keep, and one is left"
        );
        ahead.keep(NOW);
        assert_eq!(
            ahead.next(),
            ids[A_KEEP..],
            "the one left goes after a keep"
        );
    }

    #[test]
    fn what_is_owed_again_counts_toward_the_most_remembered() {
        let mut ahead = Ahead::default();
        went(&mut ahead, MOST);
        ahead.behind(&ebb());
        assert!(
            ahead.is_full() && !ahead.waits(),
            "all are owed, and it is full"
        );
        ahead.went("G0NE01", &said_at(NOW, MOST));
        assert!(!ahead.waits(), "one more is remembered past the most");
        assert_eq!(ahead.next().len(), A_KEEP, "a keep's worth goes");
        ahead.went("G0NE01", &said_at(NOW, MOST));
        assert!(ahead.waits(), "and there is room for one more");
    }

    #[test]
    fn a_sender_longer_than_the_longest_is_remembered_by_no_line() {
        let mut ahead = Ahead::default();
        ahead.went(&"X".repeat(LONGEST + 1), &said_at(NOW, 0));
        assert!(!ahead.waits(), "a sender past the longest was kept");
        ahead.went(&"X".repeat(LONGEST), &said_at(NOW, 1));
        assert!(ahead.waits(), "one as long as the longest is kept");
    }

    #[test]
    fn forgetting_leaves_none_awaited_and_none_owed() {
        let mut ahead = Ahead::default();
        went(&mut ahead, 2);
        ahead.behind(&ebb());
        ahead.went("G0NE01", &said_at(NOW, 2));
        ahead.forget();
        assert!(
            !ahead.waits() && ahead.left() == 0 && ahead.next().is_empty() && !ahead.is_full(),
            "a line stood past the forgetting"
        );
    }

    #[test]
    fn what_is_owed_goes_oldest_first_whichever_name_brought_it() {
        let mut ahead = Ahead::default();
        let (first, second) = (said_at(NOW, 0), said_at(NOW + 1, 1));
        ahead.went("ebb0x2", &second);
        ahead.went("EBB002", &first);
        ahead.behind(&["EBB0X2".to_owned(), "ebb002".to_owned()]);
        assert_eq!(
            ahead.next(),
            [first, second],
            "by the time each was sent, and by a name in either case"
        );
    }

    // Council 000146: the lines a keep's worth gave were in no
    // count while they were being said, so a link that died on a
    // write forgot them and said fewer.
    #[test]
    fn the_lines_just_given_that_went_not_are_among_those_a_link_forgets() {
        let mut ahead = Ahead::default();
        let ids = went(&mut ahead, 3);
        ahead.behind(&ebb());
        assert_eq!(ahead.next(), ids, "the three are given to be said");
        assert_eq!(
            ahead.forgotten(),
            Some((3, 3)),
            "each given and not yet said is forgotten by a link that ends now, and was owed"
        );
    }

    // Council 000146, three readers: nothing held what `put_back`
    // is for. A line put back keeps the hour it first went by, so
    // a sayer that ends and returns restarts no line's hour: with
    // a time taken anew at each putting back, one could reach the
    // far end as live long after it first went.
    #[tokio::test(start_paused = true)]
    async fn a_line_put_back_keeps_the_hour_it_first_went_by() {
        let mut ahead = Ahead::default();
        let old = said_at(NOW, 0);
        ahead.went("EBB002", &old);
        ahead.behind(&ebb());
        tokio::time::advance(SHORT_OF_AN_HOUR).await;
        assert_eq!(
            ahead.next(),
            std::slice::from_ref(&old),
            "it is given to be said"
        );
        ahead.put_back("EBB002", &old);
        assert!(ahead.waits(), "put back, it waits for its sayer");
        tokio::time::advance(MINUTE).await;
        ahead.keep(0);
        ahead.behind(&ebb());
        assert!(
            ahead.next().is_empty(),
            "a line put back a minute short of its hour went again after it"
        );
    }

    // And it gives its place in the keep's worth to another, so
    // an ended sayer's lines hold up no living sayer's until the
    // next keep.
    #[test]
    fn a_line_put_back_gives_its_place_in_the_keeps_worth_to_another() {
        let mut ahead = Ahead::default();
        let ids = went(&mut ahead, A_KEEP + 1);
        ahead.behind(&ebb());
        assert_eq!(ahead.next(), ids[..A_KEEP], "a keep's worth is given");
        ahead.put_back("EBB002", &ids[0]);
        assert_eq!(
            ahead.next(),
            ids[A_KEEP..],
            "the one past the keep's worth goes in the place given back"
        );
        assert!(ahead.next().is_empty(), "and no more than that one");
    }

    // One the last giving didn't give is put back by none, and
    // gives no place.
    #[test]
    fn a_line_the_last_giving_gave_not_is_put_back_by_none() {
        let mut ahead = Ahead::default();
        ahead.put_back("EBB002", &said_at(NOW, 0));
        assert!(!ahead.waits(), "a line never given is remembered");
        let ids = went(&mut ahead, A_KEEP + 1);
        ahead.behind(&ebb());
        assert_eq!(
            ahead.next(),
            ids[..A_KEEP],
            "a line never given gave a place in the keep's worth"
        );
    }

    // The day by a line's id stands beside the hour by when it
    // went: a keep lets go of one its id says was sent before the
    // time it keeps by, though it went just now.
    #[test]
    fn a_keep_lets_go_a_line_its_id_says_was_sent_before_the_time_it_keeps_by() {
        let mut ahead = Ahead::default();
        let day = 24 * 60 * 60 * 1_000;
        let (old, young) = (said_at(NOW - 2 * day, 0), said_at(NOW, 1));
        ahead.went("EBB002", &old);
        ahead.went("EBB002", &young);
        ahead.keep(NOW - day);
        ahead.behind(&ebb());
        assert_eq!(
            ahead.next(),
            [young],
            "a line sent two days ago is kept past a keep that keeps by a day"
        );
    }
}
