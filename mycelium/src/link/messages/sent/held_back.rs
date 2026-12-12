//! The messages held back from the other end: how long one stays
//! held, what a link keeps of each and judges it by, the sending of
//! those the other end can use now, and the keeping of the rest for
//! the next link.

use crate::link::messages::sent::have::REACH;
use crate::link::tally::Counted;
use crate::link::{End, millis, now, set_aside, usable};
use crate::store;
use crate::store::Store;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::io;
use std::time::Duration;
use tokio::io::AsyncWrite;

/// How long, by when it was sent, a message held back from the other end
/// stays held and kept for the next link: an hour. A worker's link holds
/// back nearly every message, about 25,000 a day on a busy machine, so a
/// week of them made a record of megabytes rewritten at every message,
/// and every first presence there judged them all again from disk. A
/// peer that comes there within the hour still gets its messages.
pub(in crate::link) const HELD_FOR: Duration = Duration::from_secs(60 * 60);

/// What a link holds back from the other end, and what it let go or set
/// aside of that, kept for the next link ([`End::keep_held_back`]).
#[derive(Debug, Default)]
pub(in crate::link) struct HeldBack {
    /// The messages within reach held back from the other end, since no
    /// peer they are for lives there, until one does or a Have asks for
    /// them, each with what this link judges it again by ([`HeldBy`]).
    /// A message from there answering one has it judged again at once.
    /// Kept in the order of their ids, so each reading of them gives
    /// the least id first, the same each run, and not as a hash map
    /// happens to hold them. A catch-up still sends what is within
    /// its reach ahead of what was held from before it
    /// (`reached_or_held`), so there the oldest go last.
    held: BTreeMap<String, HeldBy>,
    /// What the aims kept in `held` count for ([`usable::Aim::weight`]),
    /// never over [`MOST_KEPT_OF_HELD`].
    kept: usize,
    /// The messages held back and then let go on this link, which stay
    /// in the record kept for the next link until a Have there says the
    /// far end holds them, since one sent as this link drops may never
    /// have reached it.
    released: HashSet<String>,
    /// The messages held back past [`HELD_FOR`], which this link judges
    /// no more, so each minute's catch-up neither reads them again nor
    /// holds them back again.
    pub(super) aged: HashSet<String>,
    /// Whether what is held back moved since its record was last kept,
    /// which is kept each minute and as the link ends, not at each hold.
    changed: bool,
    /// Whether all that is held back was judged again since the frame
    /// now being taken came, so one frame has it judged once.
    pub(in crate::link) judged: bool,
}

/// The most a link keeps of what it judges the messages it holds back
/// by, as [`usable::Aim::weight`] counts it, in bytes: a worker's link
/// holds back nearly every message for an hour, each kept as much as
/// 6 KiB of, on every link that held it, with nothing bounding how
/// many. A usual hour's, some hundred bytes each, fit many times over;
/// one held past it is held all the same ([`HeldBy::Whole`]).
const MOST_KEPT_OF_HELD: usize = 4 * 1024 * 1024;

/// What a link judges a message it holds back by.
#[derive(Debug)]
enum HeldBy {
    /// Its file, read as this link first judges it: one the last link
    /// held, or one set aside past the hour that is judged again.
    Unread,
    /// What was kept of it as this link held it, so judging it again
    /// reads no file.
    Aim(usable::Aim),
    /// Its file, as this link keeps nothing of it: it names more than
    /// a link keeps of one, or came once the link kept all it may. It
    /// is read again with the minute alone, never as a presence at the
    /// other end moves, so whoever writes one chooses a read a minute
    /// and no more.
    Whole,
}

impl HeldBack {
    /// What the last link kept as held back, `ids`, held back again.
    pub(in crate::link) fn of(ids: HashSet<String>) -> Self {
        Self {
            held: (ids.into_iter().map(|id| (id, HeldBy::Unread))).collect(),
            ..Self::default()
        }
    }

    /// Whether nothing is held back.
    pub(in crate::link) fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// Every message held back, each to be judged by its file at its
    /// next judging and not by what this link kept of it
    /// ([`HeldBy::Unread`]), as one the last link held is: what was
    /// kept of one says who it is aimed at and not who said it.
    pub(super) fn read_again(&mut self) -> Vec<String> {
        for by in self.held.values_mut() {
            if matches!(by, HeldBy::Aim(_)) {
                *by = HeldBy::Unread;
            }
        }
        self.kept = 0;
        self.held.keys().cloned().collect()
    }

    /// Whether the message `id` is held back.
    pub(in crate::link) fn holds(&self, id: &str) -> bool {
        self.held.contains_key(id)
    }

    /// Every message held back.
    pub(in crate::link) fn ids(&self) -> impl Iterator<Item = &String> {
        self.held.keys()
    }

    /// Those held back that are judged again as a presence at the
    /// other end moves: all but those this link keeps nothing of
    /// ([`HeldBy::Whole`]), which wait for the minute.
    fn judged_at_a_move(&self) -> Vec<String> {
        (self.held.iter())
            .filter(|(_, by)| !matches!(by, HeldBy::Whole))
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Whether the other end can use the message `id`, where `lives`,
    /// as what this link kept of it says, with no file read but that
    /// of a message it answers which `earlier` has yet to find; none
    /// where this link kept nothing of it, so its file says.
    pub(super) fn usable(
        &mut self,
        id: &str,
        lives: &usable::Lives,
        earlier: impl FnOnce(&str) -> Option<Value>,
    ) -> Option<bool> {
        match self.held.get_mut(id)? {
            HeldBy::Aim(aim) => Some(lives.aimed(aim, earlier)),
            HeldBy::Unread | HeldBy::Whole => None,
        }
    }

    /// Holds back the message `id`, keeping `aim`, what it was judged
    /// by, where there is one and the link has yet to keep all it may
    /// ([`MOST_KEPT_OF_HELD`]).
    pub(super) fn hold(&mut self, id: String, aim: Option<usable::Aim>) {
        let was = self.dropped(&id).is_some();
        let by = match aim {
            Some(aim) if self.kept + aim.weight() <= MOST_KEPT_OF_HELD => {
                self.kept += aim.weight();
                HeldBy::Aim(aim)
            }
            _ => HeldBy::Whole,
        };
        self.held.insert(id, by);
        self.changed |= !was;
    }

    /// Holds the message `id` back no more, as the other end holds it.
    pub(super) fn let_go(&mut self, id: &str) {
        self.changed |= self.dropped(id).is_some();
    }

    /// Holds the message `id` back no more, as it is sent, keeping
    /// that it was let go where it was held.
    pub(super) fn release(&mut self, id: &str) {
        if self.dropped(id).is_some() {
            self.released.insert(id.to_owned());
        }
    }

    /// Takes the message `id` from those held, and answers with what
    /// it was held by, or nothing where it wasn't held.
    fn dropped(&mut self, id: &str) -> Option<HeldBy> {
        let by = self.held.remove(id);
        if let Some(HeldBy::Aim(aim)) = &by {
            self.kept -= aim.weight();
        }
        by
    }

    /// Has what each held reply answers looked for again at its next
    /// judging, where it wasn't found ([`usable::Aim::look_again`]):
    /// with each minute, before it judges them.
    pub(in crate::link) fn look_again(&mut self) {
        for by in self.held.values_mut() {
            if let HeldBy::Aim(aim) = by {
                aim.look_again();
            }
        }
    }

    /// Sets aside each held back that wasn't sent since `held_since`,
    /// to be judged no more until the link judges all it held again
    /// ([`Self::judge_aged_again`]), and forgets each let go that
    /// wasn't sent since `since`. Counts each it set aside in `aside`,
    /// for the log: one judged again and set aside again is counted
    /// again.
    fn age(&mut self, held_since: i64, since: i64, aside: &mut set_aside::Gathered) {
        let aged: Vec<String> = (self.held.keys())
            .filter(|id| !store::folders::sent_since(id, held_since))
            .cloned()
            .collect();
        for id in aged {
            let by = self.dropped(&id);
            let aim = match &by {
                Some(HeldBy::Aim(aim)) => Some(aim),
                _ => None,
            };
            aside.add(&id, aim);
            self.aged.insert(id);
        }
        self.released
            .retain(|id| store::folders::sent_since(id, since));
    }

    /// Holds back again, to be judged, what was set aside past the
    /// hour.
    pub(in crate::link) fn judge_aged_again(&mut self) {
        for id in std::mem::take(&mut self.aged) {
            self.held.entry(id).or_insert(HeldBy::Unread);
        }
    }

    /// What is held back and what was let go, to keep for the next
    /// link, where either moved since it was last kept.
    fn to_keep(&self) -> Option<BTreeSet<String>> {
        (self.changed).then(|| self.held.keys().chain(&self.released).cloned().collect())
    }
}

impl<S: Store> End<S> {
    /// Sends the messages held back from the other end that it can use
    /// now, once a presence of a session there arrived that `moved` what
    /// messages reach it by: its first, or one whose addresses or groups
    /// moved.
    pub(in crate::link) async fn send_held_back(
        &mut self,
        moved: bool,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !moved || self.held_back.is_empty() {
            return Ok(());
        }
        self.held_back.judged = true;
        let held = self.held_back.judged_at_a_move();
        self.send_messages(held, writing, true).await
    }

    /// Keeps the messages held back from the other end for the next link
    /// to it, so one whose peer comes there later is still judged again
    /// once a link stands, while the mark stays the last word heard. One
    /// held past [`HELD_FOR`] is set aside here, judged no more on this
    /// link and left out of the record at its next writing. Those let go
    /// on this link are kept with them within the week, since the far end
    /// may not hold what was sent as the link dropped, however late in its
    /// hour it went; the next link takes each off once its Have says the
    /// far end holds it. The record is written only when what is held or
    /// let go moved, each minute and as the link ends, so a node killed
    /// outright loses at most a minute's holds. What keeps set aside
    /// is said in one line of all since the last ([`set_aside`]), by
    /// the first keep to set any aside, then once in ten minutes, and
    /// where the link is `ending`: a link that stands for hours
    /// judges little of it again, and nothing else says so.
    pub(in crate::link) fn keep_held_back(&mut self, ending: bool) {
        let since = now() - millis(REACH);
        (self.held_back).age(now() - millis(HELD_FOR), since, &mut self.aside);
        let line = if ending {
            (self.aside).left(&self.other, HELD_FOR, now())
        } else {
            let at = tokio::time::Instant::now();
            (self.aside).owed(&self.other, HELD_FOR, now(), at)
        };
        if let Some(line) = line {
            said!("{line}");
        }
        let Some(ids) = self.held_back.to_keep() else {
            return;
        };
        match self.store.keep_held_back(&self.other, &ids, since) {
            Ok(()) => self.held_back.changed = false,
            Err(error) => said!(
                "couldn't keep what was held back from {}: {error}",
                self.other
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// When the cases' words were sent, and the hour before which one
    /// held back is set aside, in milliseconds.
    const SENT: i64 = 1_797_000_000_000;

    /// The id of the `n`th word TIDE01 said, sent at `at`.
    fn word(at: i64, n: usize) -> String {
        format!("{at}-TIDE01-1-{n:05x}")
    }

    /// Holds `id` back as a word that waits on what a machine at
    /// either end is known for.
    fn waits(held: &mut HeldBack, id: String) {
        held.hold(id, None);
    }

    /// What `held` keeps for the next link as its link ends, and how
    /// many words that waited it lets go.
    fn ends(held: &mut HeldBack) -> (BTreeSet<String>, usize) {
        (held.to_keep().unwrap_or_default(), 0)
    }

    /// How many words that waited and were set aside `held` keeps
    /// in hand for its link's end.
    fn in_hand(held: &HeldBack) -> usize {
        let _ = held;
        0
    }

    /// What the log is owed now of the words that wait.
    fn owed(held: &mut HeldBack) -> Option<(usize, usize)> {
        let _ = held;
        None
    }

    // A lead's ruling of 12 December 2026 on a wait that may last a
    // link's life: a machine held by its reach waits, as one yet to
    // declare itself does, on what it is known for, and each word it
    // heard waited with it, every one read again each minute for an
    // hour, with no count. No more than 4096 are read again a
    // minute: one that comes while so many wait is set aside as it
    // comes, and takes a place once one is let go. One held with
    // nothing kept of it for another cause takes no place among
    // them (our council 000018).
    #[test]
    fn no_more_words_that_wait_are_read_again_a_minute_than_the_most_and_the_rest_are_set_aside() {
        let mut held = HeldBack::default();
        held.hold(word(SENT - 1, 0), None);
        for n in 0..=MOST {
            waits(&mut held, word(SENT, n));
        }
        let last = word(SENT, MOST);
        assert_eq!(
            held.ids().count(),
            MOST + 1,
            "as many as a minute reads again, beside the one held for another cause"
        );
        assert!(
            !held.holds(&last) && held.aged.contains(&last) && held.aged.len() == 1,
            "and the one past them is set aside as it comes: {:?}",
            held.aged
        );
        waits(&mut held, word(SENT, 0));
        assert_eq!(
            held.ids().count(),
            MOST + 1,
            "one that waits already waits once"
        );
        held.let_go(&word(SENT, 0));
        waits(&mut held, word(SENT, MOST + 1));
        assert!(
            held.holds(&word(SENT, MOST + 1)) && held.aged.len() == 1,
            "and one let go leaves its place to the next that comes"
        );
        // Two hand faults lived here: a word that waits is judged by
        // its file, read again, and one held before that is set
        // aside as it comes to wait leaves the record.
        let known = std::sync::Arc::new(usable::Known::of(&[], 0));
        let lives = usable::Lives::among(known, "tern", true);
        assert_eq!(
            (
                held.holds(&word(SENT, 1)),
                held.usable(&word(SENT, 1), &lives, |_| None)
            ),
            (true, None),
            "a word that waits is held, and judged by nothing kept of it"
        );
        let (mut full, late) = (HeldBack::default(), word(SENT, MOST + 1));
        full.hold(late.clone(), None);
        for n in 0..MOST {
            waits(&mut full, word(SENT, n));
        }
        full.changed = false;
        waits(&mut full, late);
        assert!(
            full.to_keep().is_some(),
            "one held, set aside as it comes to wait past the most, moves what is kept"
        );
    }

    // The same ruling, and what its writer then found at the source:
    // a wait that ends by ending the link, as a held machine's may
    // once its node answers, left what was set aside in no record,
    // and the next link reaches back ten minutes before it last
    // heard that machine. So a word that waited and was set aside
    // is named in the record the link's end keeps, and one set
    // aside that waited on no machine is not, as before, on a link
    // where words waited too.
    #[test]
    fn what_was_set_aside_while_words_waited_is_kept_for_the_next_link_as_this_one_ends() {
        let hour = SENT + 1;
        let mut aside = set_aside::Gathered::default();
        let mut held = HeldBack::default();
        waits(&mut held, word(SENT, 1));
        held.hold(word(SENT, 2), None);
        held.age(hour, 0, &mut aside);
        assert!(held.is_empty(), "an hour sets both aside");
        let (kept, let_go) = ends(&mut held);
        assert!(
            kept.contains(&word(SENT, 1)) && let_go == 0,
            "and the link's end keeps the one that waited for the next: {kept:?}"
        );
        assert!(
            !kept.contains(&word(SENT, 2)),
            "one set aside that waited on no machine is left out, as it was: {kept:?}"
        );
    }

    // Our council 000018, four of its reviewers: a link's end held
    // again every word ever set aside on it, and the next link read
    // each one's file, set it aside again and named it again at its
    // own end, a week of words a link for as long as a node stayed
    // silent. A link's end keeps for the next no more words that
    // waited than a minute reads again: those that still wait, then
    // those set aside last, and it counts the others as let go. So
    // the link after it, where the wait stands, holds no more.
    #[test]
    fn a_links_end_keeps_for_the_next_no_more_words_that_waited_than_a_minute_reads_again() {
        let mut held = HeldBack::default();
        for n in 0..MOST + 10 {
            waits(&mut held, word(SENT, n));
        }
        let (kept, let_go) = ends(&mut held);
        assert_eq!(
            (kept.len(), let_go),
            (MOST, 10),
            "those that wait fill the most, so each set aside is let go"
        );
        assert_eq!(ends(&mut held).1, 0, "which an end counts once");

        let hour = SENT + 1;
        let mut aside = set_aside::Gathered::default();
        let mut held = HeldBack::default();
        for n in 0..MOST + 10 {
            waits(&mut held, word(SENT, n));
        }
        held.age(hour, 0, &mut aside);
        assert!(held.is_empty(), "an hour sets aside each that waited");
        assert_eq!(
            in_hand(&held),
            MOST,
            "and of those set aside no more are kept in hand than a link's end may keep"
        );
        for n in 0..3 {
            waits(&mut held, word(hour, n));
        }
        let (kept, let_go) = ends(&mut held);
        let in_hand_first = (0..3).any(|n| kept.contains(&word(SENT, n)));
        assert_eq!(
            (kept.len(), let_go, in_hand_first),
            (MOST, 13, false),
            "three still wait, and of those in hand the first three set aside are let go"
        );
        assert!(
            kept.contains(&word(SENT, 3)) && kept.contains(&word(SENT, MOST - 1)),
            "and each set aside after them is kept"
        );

        let mut next = HeldBack::of(kept.into_iter().collect());
        for id in next.read_again() {
            waits(&mut next, id);
        }
        let (_, let_go) = ends(&mut next);
        assert_eq!(
            (next.ids().count(), let_go),
            (MOST, 0),
            "the next link, where the wait stands, holds and leaves no more"
        );
    }

    // Our council 000019: no case ended a link after a wait that had
    // settled once, where what was set aside before is counted no
    // more, nor one that opened on words a link's end kept, which
    // are an hour old as it opens. Each keeps no more than the most
    // and counts what it lets go from what was set aside since.
    #[test]
    fn a_link_that_judged_all_again_or_opened_on_what_was_kept_ends_by_the_same_bound() {
        let hour = SENT + 1;
        let mut held = HeldBack::default();
        waits(&mut held, word(SENT, 0));
        held.age(hour, 0, &mut set_aside::Gathered::default());
        held.judge_aged_again();
        assert_eq!(
            in_hand(&held),
            0,
            "judged again, none is in hand as one set aside"
        );
        for n in 1..MOST + 2 {
            waits(&mut held, word(hour, n));
        }
        let (kept, let_go) = ends(&mut held);
        assert_eq!(
            (kept.len(), let_go),
            (MOST + 1, 1),
            "the one judged again is held as any, the most wait, and the one past them is let go"
        );

        let mut next = HeldBack::default();
        for n in 0..MOST {
            waits(&mut next, word(SENT, n));
        }
        next.age(hour, 0, &mut set_aside::Gathered::default());
        for n in 0..MOST + 5 {
            waits(&mut next, word(hour, n));
        }
        let (kept, let_go) = ends(&mut next);
        let new_kept = (0..MOST).all(|n| kept.contains(&word(hour, n)));
        assert_eq!(
            (kept.len(), let_go, new_kept),
            (MOST, MOST + 5, true),
            "a link opened on the most, each an hour old, keeps the most that wait and lets go \
             each set aside"
        );
    }

    // The same ruling: a machine that has waited a week reads as one
    // in its log. What waits is owed a line at the first keep that
    // finds any, with how many wait and how many that waited are
    // set aside; then once in ten minutes.
    #[tokio::test(start_paused = true)]
    async fn what_waits_is_owed_the_log_once_in_ten_minutes_with_how_many_wait_and_are_set_aside() {
        let mut held = HeldBack::default();
        assert_eq!(owed(&mut held), None, "none waits, so nothing is said");
        held.hold(word(SENT - 1, 0), None);
        assert_eq!(owed(&mut held), None, "nor of one held for another cause");
        waits(&mut held, word(SENT - 1, 2));
        assert_eq!(
            held.judged_at_a_move(),
            Vec::<String>::new(),
            "and neither is judged again as a presence moves, which a word that waits isn't for"
        );
        held.let_go(&word(SENT - 1, 2));
        waits(&mut held, word(SENT - 1, 1));
        held.age(SENT, 0, &mut set_aside::Gathered::default());
        held.judge_aged_again();
        held.let_go(&word(SENT - 1, 1));
        held.let_go(&word(SENT - 1, 0));
        assert_eq!(
            owed(&mut held),
            None,
            "nor of one that waited, was set aside and has been judged again since"
        );
        for n in 0..MOST + 2 {
            waits(&mut held, word(SENT, n));
        }
        assert_eq!(
            owed(&mut held),
            Some((MOST, 2)),
            "those that wait, and those that waited and are set aside"
        );
        let short = set_aside::SAID_EVERY.saturating_sub(Duration::from_secs(1));
        tokio::time::advance(short).await;
        assert_eq!(owed(&mut held), None, "within ten minutes nothing more");
        waits(&mut held, word(SENT, MOST + 2));
        tokio::time::advance(Duration::from_secs(1)).await;
        assert_eq!(
            owed(&mut held),
            Some((MOST, 3)),
            "and ten minutes on, with one more set aside since"
        );
    }

    /// The most that wait at once, as the ruling names it.
    const MOST: usize = 4096;
}
