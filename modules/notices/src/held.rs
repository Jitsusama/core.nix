//! Every notice held, newest first, and what becomes of each: arriving,
//! said again in place, resting off the screen, leaving it, and read.
//! These are the shell's Notices.qml's ways, so the history reads as it
//! did once the daemon holds it.
//!
//! One leaves the screen in one of three ways: put away; withdrawn by its
//! program, as a chat app does once the message is read there; or by
//! itself when its time is up. Only one that left by itself was missed,
//! and one its program withdrew was read there. Apart from that, each is
//! unread until it's acted on or marked read.

use std::collections::BTreeSet;

use crate::notice::{Kind, Notice};

/// How far past what Joel would scroll the history keeps: every unread,
/// and the newest of the rest up to this many in all (VKCF3Z, 2026-11-09).
pub const KEEP: usize = 1000;

/// Why a notice closed, by the code the specification's
/// `NotificationClosed` says it with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// Its time was up.
    Expired = 1,
    /// Joel put it away, or did what it offered.
    Dismissed = 2,
    /// Its program withdrew it, `CloseNotification`.
    Withdrawn = 3,
    /// A newer one from the same conversation took its place, which the
    /// specification's reasons don't name, so its sender hears 4.
    Folded = 4,
}

impl Closed {
    /// How the history says it left.
    pub(crate) fn said(self) -> &'static str {
        match self {
            Closed::Expired => "expired",
            Closed::Dismissed => "dismissed",
            Closed::Withdrawn => "withdrawn",
            Closed::Folded => "folded",
        }
    }
}

/// The notices held, newest first, and the id the next one gets.
#[derive(Debug)]
pub struct Holding {
    notices: Vec<Notice>,
    next: u32,
}

impl Default for Holding {
    fn default() -> Self {
        Holding {
            notices: Vec::new(),
            next: 1,
        }
    }
}

impl Holding {
    /// Those kept, newest first, and the id the next one gets, which is
    /// past every id kept so none is given twice.
    pub fn new(notices: Vec<Notice>, next: u32) -> Holding {
        let past = notices.iter().map(|notice| notice.id).max().unwrap_or(0);
        Holding {
            notices,
            next: next.max(past.saturating_add(1)).max(1),
        }
    }

    /// Judges again, by `how`, each one still open, as the daemon does as
    /// it starts with the levels it's given now: one whose level then
    /// shows no card rests, so a card from before the machine was set to
    /// draw none is on no screen after.
    pub fn kept_to(&mut self, how: impl Fn(&mut Notice)) {
        for notice in self.notices.iter_mut().filter(|notice| notice.live) {
            how(notice);
            notice.resting = notice.resting || cardless(notice);
        }
    }

    /// Every notice held, newest first.
    pub fn notices(&self) -> &[Notice] {
        &self.notices
    }

    /// The id the next notice gets.
    pub fn next(&self) -> u32 {
        self.next
    }

    /// An id never given before.
    pub fn new_id(&mut self) -> u32 {
        let id = self.next;
        self.next = self.next.checked_add(1).unwrap_or(1);
        id
    }

    pub fn get(&self, id: u32) -> Option<&Notice> {
        self.notices.iter().find(|notice| notice.id == id)
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut Notice> {
        self.notices.iter_mut().find(|notice| notice.id == id)
    }

    /// Whether a notice is still open.
    pub fn is_live(&self, id: u32) -> bool {
        self.get(id).is_some_and(|notice| notice.live)
    }

    /// Takes a notice as it arrives, already judged. One whose id is open
    /// already is said again in place: its words, actions and hints are
    /// the new ones, and its place, its judging and whether it's read stay,
    /// as the specification's `replaces_id` means, but for its kind, which
    /// is what its new words say it is, and whether it knocks when next
    /// raised, which the caller says, as it was for any but a meeting's
    /// (daemon.rs's `notify`); one held and kept isn't
    /// made to pass by it. One held back and
    /// transient is closed at once and never kept, as its sender asked it
    /// pass, and that's answered so its sender is told. Every other is kept
    /// open, the newest, resting from the start where it's held back; the
    /// caller trims what's kept after (`trim`), to take away the pictures
    /// of those that went.
    pub fn arrive(&mut self, notice: Notice) -> Option<Closed> {
        if let Some(open) = self.get_mut(notice.id).filter(|open| open.live) {
            open.app = notice.app;
            open.icon = notice.icon;
            open.entry = notice.entry;
            open.summary = notice.summary;
            open.body = notice.body;
            open.actions = notice.actions;
            open.reply = notice.reply;
            open.urgency = notice.urgency;
            open.category = notice.category;
            open.hints = notice.hints;
            open.notice_kind = notice.notice_kind;
            open.chimes = notice.chimes;
            open.expire = notice.expire;
            // One held from the screen and kept stays kept: said again to
            // pass, it would drop from every list while still open, and a
            // critical one kept after all (judged.rs) would lose its row
            // at its sender's first update.
            open.transient = notice.transient && (open.transient || !open.held);
            open.resident = notice.resident;
            open.picture = notice.picture;
            return None;
        }
        if notice.transient && notice.held {
            return Some(Closed::Dismissed);
        }
        let mut notice = notice;
        notice.live = true;
        notice.resting = notice.held;
        self.notices.retain(|kept| kept.id != notice.id);
        self.notices.insert(0, notice);
        None
    }

    /// One left the screen and closed, if it was open: one that went by
    /// itself stays missed, and one its program withdrew was read there. A
    /// transient one, never kept, goes. Answers whether it was open, so
    /// its sender is told only of one that was. One Joel dismissed, which
    /// its program withdraws later, as away mode's ask once he answers it,
    /// is done with as withdrawn then, as `mark` makes one, so it's no
    /// longer his to read (42P0R4, 19 November). One that went by itself
    /// stays missed, since he never saw it, and a program clearing its
    /// notices as it quits withdraws those too.
    pub fn close(&mut self, id: u32, why: Closed, now: i64) -> bool {
        let Some(notice) = self.get_mut(id) else {
            return false;
        };
        if !notice.live {
            if why == Closed::Withdrawn
                && !notice.read
                && notice.left.as_deref() == Some(Closed::Dismissed.said())
            {
                notice.read = true;
                notice.read_at = Some(now);
                notice.read_how = None;
                notice.withdrawn = true;
            }
            return false;
        }
        notice.live = false;
        notice.resting = false;
        notice.left = Some(why.said().to_owned());
        notice.left_at = Some(now);
        if why != Closed::Expired {
            notice.missed = false;
        }
        if why == Closed::Withdrawn {
            notice.read = true;
            notice.read_how = None;
        }
        // The newer one from its conversation stands for it, so it's no
        // longer one to read on its own, and History says why.
        if why == Closed::Folded && !notice.read {
            notice.read = true;
            notice.read_how = Some("folded".to_owned());
            notice.read_at = Some(now);
        }
        let transient = notice.transient;
        if transient {
            self.notices.retain(|notice| notice.id != id);
        }
        true
    }

    /// One whose time on the screen is up rests off it, still open.
    pub fn rest(&mut self, id: u32) -> bool {
        self.change(
            id,
            |notice| notice.live && !notice.resting,
            |notice| {
                notice.resting = true;
            },
        )
    }

    /// One resting comes back to the screen, unless its level shows no
    /// card: that one rests as long as it's open.
    pub fn wake(&mut self, id: u32) -> bool {
        self.change(
            id,
            |notice| notice.resting && !cardless(notice),
            |notice| notice.resting = false,
        )
    }

    /// One said again in place that tells something new comes back to the
    /// screen unread, the same card rather than another; one whose level
    /// shows no card is unread again where it rests.
    pub fn raise(&mut self, id: u32, now: i64) -> bool {
        self.change(
            id,
            |notice| notice.live,
            |notice| {
                notice.read = false;
                notice.read_how = None;
                notice.resting = cardless(notice);
                notice.raised_at = Some(now);
            },
        )
    }

    /// One judged again, by `how`, as it turns out to be for Joel, as a
    /// busy channel's notice its sender's daemon said was a reply in a
    /// thread he follows; raised, so the shell hears it told anew. Only
    /// one still open and unread is. One judged held stays off the
    /// screen, as one that arrives held does: its card would else come
    /// up once notices are let through, as no other from that time does.
    pub fn judged_again(&mut self, id: u32, now: i64, how: impl FnOnce(&mut Notice)) -> bool {
        self.change(
            id,
            |notice| notice.live && !notice.read,
            |notice| {
                how(notice);
                notice.resting = notice.held || cardless(notice);
                notice.raised_at = Some(now);
            },
        )
    }

    /// Has one stand for a notice for Joel that came `at`, whose place it
    /// took before that one was known to be his: only one still open and
    /// unread does, and none that stands for a newer already. Answers
    /// whether it changed.
    pub fn stand_for(&mut self, id: u32, at: i64) -> bool {
        self.change(
            id,
            |notice| {
                let newer = notice.stands_for.is_some_and(|stood| stood >= at);
                notice.live && !notice.read && !newer
            },
            |notice| notice.stands_for = Some(at),
        )
    }

    /// Marks one's conversation as having knocked `at`, as the shell
    /// said a knock sounded for it: only one still open and unread is.
    /// Answers whether it changed.
    pub fn knocked(&mut self, id: u32, at: i64) -> bool {
        self.change(
            id,
            |notice| notice.live && !notice.read,
            |notice| notice.knocked_at = Some(at),
        )
    }

    /// Has one be no lighter a kind than `kind`, that of one whose place
    /// it took or of what it turned out to be, while it's unread, open
    /// or not: what it is doesn't wait on its card. Answers whether it
    /// changed.
    pub fn weigh(&mut self, id: u32, kind: Option<Kind>) -> bool {
        self.change(
            id,
            |notice| !notice.read && notice.notice_kind < kind,
            |notice| notice.notice_kind = kind,
        )
    }

    /// Marks those of `ids` read, or unread again. Read, one's no longer
    /// missed, and `how` says where it was read where that wasn't here, as
    /// `readInSlack`, or `withdrawn` where what it said stopped standing,
    /// so History never says Joel read what he never saw; one already read
    /// keeps how it was. Answers whether any changed.
    pub fn mark(&mut self, ids: &[u32], read: bool, how: Option<&str>, now: i64) -> bool {
        let mut changed = false;
        for notice in self
            .notices
            .iter_mut()
            .filter(|notice| ids.contains(&notice.id))
        {
            let was = notice.clone();
            if read && notice.read {
                notice.missed = false;
            } else if read {
                notice.read = true;
                notice.missed = false;
                notice.read_at = Some(now);
                // Its conversation's knock is answered: marked unread
                // again, it holds the next message silent no more.
                notice.knocked_at = None;
                notice.withdrawn = how == Some("withdrawn");
                notice.read_how = how.filter(|how| *how != "withdrawn").map(str::to_owned);
            } else {
                notice.read = false;
                notice.read_at = None;
                notice.read_how = None;
                notice.withdrawn = false;
            }
            changed |= *notice != was;
        }
        changed
    }

    /// Every notice of a to-do that no longer stands is read, so one that
    /// came and went unseen isn't missed once its item is done or gone:
    /// `standing` holds the items Joel can still do.
    pub fn settle(&mut self, standing: &BTreeSet<String>) -> bool {
        let mut changed = false;
        for notice in &mut self.notices {
            let waits = notice.hint("x-waiting").to_owned();
            if !waits.is_empty() && !standing.contains(&waits) && (notice.missed || !notice.read) {
                notice.read = true;
                notice.missed = false;
                notice.read_how = None;
                changed = true;
            }
        }
        changed
    }

    /// Everything held has been seen, though not all of it read.
    pub fn seen(&mut self) -> bool {
        let mut changed = false;
        for notice in self.notices.iter_mut().filter(|notice| notice.missed) {
            notice.missed = false;
            changed = true;
        }
        changed
    }

    /// Those kept on disk: all but the transient, which pass unkept.
    pub fn kept(&self) -> impl Iterator<Item = &Notice> {
        self.notices.iter().filter(|notice| !notice.transient)
    }

    fn change(
        &mut self,
        id: u32,
        when: impl Fn(&Notice) -> bool,
        how: impl FnOnce(&mut Notice),
    ) -> bool {
        match self.get_mut(id).filter(|notice| when(notice)) {
            Some(notice) => {
                how(notice);
                true
            }
            None => false,
        }
    }

    /// Past [`KEEP`], the oldest go first, never one awaiting Joel or still
    /// open, so what he hasn't seen outlasts what he has. Answers the
    /// pictures of those that went, for the caller to take away.
    pub fn trim(&mut self) -> Vec<String> {
        let mut over = self.notices.len().saturating_sub(KEEP);
        let mut gone = BTreeSet::new();
        for (at, notice) in self.notices.iter().enumerate().rev() {
            if over == 0 {
                break;
            }
            if !notice.awaits() && !notice.live {
                gone.insert(at);
                over -= 1;
            }
        }
        let mut pictures = Vec::new();
        let mut at = 0;
        self.notices.retain(|notice| {
            let going = gone.contains(&at);
            at += 1;
            if going && !notice.picture.is_empty() {
                pictures.push(notice.picture.clone());
            }
            !going
        });
        pictures
    }
}

/// Whether a notice's level shows no card (judged.rs's levels under a
/// card), as every notice's does on a machine that draws none: it rests
/// from the start and nothing brings it to the screen.
fn cardless(notice: &Notice) -> bool {
    matches!(notice.level.as_str(), "history" | "count")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notice::Action;

    fn notice(id: u32, summary: &str) -> Notice {
        Notice {
            id,
            summary: summary.into(),
            missed: true,
            ..Notice::default()
        }
    }

    fn held(holding: &Holding) -> Vec<u32> {
        holding.notices().iter().map(|notice| notice.id).collect()
    }

    #[test]
    fn each_arrives_open_and_newest_first() {
        let mut holding = Holding::default();
        assert_eq!(holding.arrive(notice(1, "first")), None);
        assert_eq!(holding.arrive(notice(2, "second")), None);
        assert_eq!(held(&holding), [2, 1]);
        assert_eq!((holding.is_live(1), holding.is_live(2)), (true, true));
        assert_eq!(holding.get(1).map(|one| one.resting), Some(false));
    }

    #[test]
    fn one_held_back_rests_from_the_start() {
        let mut holding = Holding::default();
        holding.arrive(Notice {
            held: true,
            ..notice(1, "quiet")
        });
        assert_eq!(holding.get(1).map(|one| one.resting), Some(true));
    }

    #[test]
    fn one_held_back_and_transient_closes_at_once_unkept() {
        let mut holding = Holding::default();
        let closed = holding.arrive(Notice {
            held: true,
            transient: true,
            ..notice(1, "passing")
        });
        assert_eq!(closed, Some(Closed::Dismissed));
        assert_eq!(
            holding.notices().len(),
            0,
            "a held passing notice isn't kept"
        );
    }

    #[test]
    fn one_held_and_kept_stays_kept_when_said_again_to_pass() {
        let mut holding = Holding::default();
        holding.arrive(Notice {
            held: true,
            ..notice(1, "disk failing")
        });
        holding.arrive(notice(2, "shown"));
        for id in [1, 2] {
            holding.arrive(Notice {
                transient: true,
                ..notice(id, "said again")
            });
        }
        assert_eq!(
            [1, 2].map(|id| holding.get(id).expect("held").transient),
            [false, true],
            "only the one held from the screen stays kept"
        );
    }

    #[test]
    fn one_said_again_in_place_keeps_its_place_and_whether_its_read() {
        let mut holding = Holding::default();
        holding.arrive(notice(1, "Tokens at 80%"));
        holding.arrive(notice(2, "other"));
        holding.mark(&[1], true, None, 50);
        let came = holding.get(1).expect("held").at;
        holding.arrive(Notice {
            actions: vec![Action {
                id: "default".into(),
                text: "Open".into(),
            }],
            missed: false,
            at: came + 60,
            raised_at: Some(came + 60),
            ..notice(1, "Tokens at 90%")
        });
        assert_eq!(held(&holding), [2, 1]);
        let said = holding.get(1).expect("held");
        assert_eq!(said.summary, "Tokens at 90%");
        assert_eq!(said.actions.len(), 1);
        assert!(said.read, "one said again stays read");
        // The launcher keeps a row he cleared out by when its notice came
        // and was last raised (ForYouGone.js's noticeNamed): one said
        // again in place is the same notice by both, and one raised isn't.
        assert_eq!(
            (said.at, said.raised_at),
            (came, None),
            "one said again keeps when it came and was last raised"
        );
        holding.raise(1, came + 90);
        let raised = holding.get(1).expect("held");
        assert_eq!(
            (raised.at, raised.raised_at),
            (came, Some(came + 90)),
            "one raised says when, and came when it did"
        );
    }

    #[test]
    fn one_that_went_by_itself_stays_missed_and_one_put_away_doesnt() {
        let mut holding = Holding::default();
        holding.arrive(notice(1, "expired"));
        holding.arrive(notice(2, "put away"));
        assert_eq!(
            (
                holding.close(1, Closed::Expired, 10),
                holding.close(2, Closed::Dismissed, 10)
            ),
            (true, true),
            "both were open"
        );
        let (expired, away) = (holding.get(1).expect("held"), holding.get(2).expect("held"));
        assert_eq!((expired.missed, expired.live), (true, false));
        assert_eq!(expired.left.as_deref(), Some("expired"));
        assert_eq!(expired.left_at, Some(10));
        assert_eq!((away.missed, away.read), (false, false));
    }

    #[test]
    fn one_withdrawn_by_its_program_was_read_there() {
        let mut holding = Holding::default();
        holding.arrive(notice(1, "read in chat"));
        assert!(holding.close(1, Closed::Withdrawn, 10), "it was open");
        let withdrawn = holding.get(1).expect("held");
        assert_eq!((withdrawn.read, withdrawn.missed), (true, false));
        assert!(
            !holding.close(1, Closed::Withdrawn, 20),
            "one closed isn't again"
        );
    }

    #[test]
    fn one_dismissed_then_withdrawn_by_its_program_is_done_with_as_withdrawn() {
        let mut holding = Holding::default();
        holding.arrive(notice(1, "away asks"));
        holding.arrive(notice(2, "gone by"));
        holding.arrive(notice(3, "read in chat"));
        assert!(holding.close(1, Closed::Dismissed, 10), "it was open");
        assert!(holding.close(2, Closed::Expired, 10), "it was open");
        assert!(holding.close(3, Closed::Dismissed, 10), "it was open");
        holding.mark(&[3], true, Some("readInSlack"), 15);
        for id in [1, 2, 3] {
            assert!(
                !holding.close(id, Closed::Withdrawn, 20),
                "{id}, closed already, isn't closed again"
            );
        }
        let said = |id| {
            let one = holding.get(id).expect("held");
            (
                one.read,
                one.missed,
                one.done_how().to_owned(),
                one.done_at(),
            )
        };
        assert_eq!(
            said(1),
            (true, false, "withdrawn".to_owned(), 20),
            "dismissed, then withdrawn: done with as withdrawn, then"
        );
        assert_eq!(
            said(2),
            (false, true, "earlier".to_owned(), 10),
            "gone by, then withdrawn: still missed, since Joel never saw it"
        );
        assert_eq!(
            said(3),
            (true, false, "readInSlack".to_owned(), 15),
            "read elsewhere, then withdrawn: read as it was"
        );
    }

    #[test]
    fn a_transient_one_goes_as_it_closes() {
        let mut holding = Holding::default();
        holding.arrive(Notice {
            transient: true,
            ..notice(1, "passing")
        });
        assert_eq!(holding.kept().count(), 0);
        assert!(holding.close(1, Closed::Expired, 10), "it was open");
        assert_eq!(
            holding.notices().len(),
            0,
            "a passing notice goes as it closes"
        );
    }

    #[test]
    fn one_rests_wakes_and_is_raised_unread() {
        let mut holding = Holding::default();
        holding.arrive(notice(1, "resting"));
        assert!(holding.rest(1), "one open rests");
        assert!(!holding.rest(1), "one resting doesn't rest again");
        assert!(holding.wake(1), "one resting wakes");
        holding.mark(&[1], true, Some("readInSlack"), 5);
        holding.rest(1);
        assert!(holding.raise(1, 9), "one open is raised");
        let raised = holding.get(1).expect("held");
        assert_eq!((raised.read, raised.resting), (false, false));
        assert_eq!(raised.read_how, None);
        assert_eq!(raised.raised_at, Some(9));
    }

    #[test]
    fn one_whose_level_shows_no_card_rests_through_a_wake_and_a_raise() {
        let mut holding = Holding::default();
        holding.arrive(Notice {
            held: true,
            level: "count".into(),
            ..notice(1, "counted")
        });
        assert!(!holding.wake(1), "one that shows no card woke");
        holding.mark(&[1], true, None, 5);
        assert!(holding.raise(1, 9), "one open is raised");
        let raised = holding.get(1).expect("held");
        assert_eq!((raised.read, raised.resting), (false, true));
        assert!(
            holding.judged_again(1, 11, |_| ()),
            "one unread is judged again"
        );
        let same = holding.get(1).expect("held");
        assert!(same.resting, "one judged to no card came to the screen");
        // A card's level while notices are held shows none either.
        let again = |notice: &mut Notice| notice.level = "card".into();
        assert!(
            holding.judged_again(1, 12, again),
            "one unread is judged again"
        );
        let kept = holding.get(1).expect("held");
        assert!(kept.resting, "one judged held came to the screen");
        let shown = |notice: &mut Notice| notice.held = false;
        assert!(
            holding.judged_again(1, 13, shown),
            "one unread is judged again"
        );
        let judged = holding.get(1).expect("held");
        assert!(!judged.resting, "one judged to a card stayed resting");
    }

    #[test]
    fn one_open_as_the_daemon_starts_rests_where_its_level_now_shows_no_card() {
        let mut holding = Holding::default();
        for (id, level) in [(1, "urgent"), (2, "card")] {
            holding.arrive(Notice {
                level: level.into(),
                ..notice(id, "shown")
            });
        }
        holding.close(2, Closed::Dismissed, 3);
        holding.kept_to(|notice| notice.level = "count".into());
        let (open, gone) = (holding.get(1).expect("held"), holding.get(2).expect("held"));
        assert!(open.resting, "one open stayed on the screen");
        assert_eq!(gone.level, "card", "one gone was judged again");
    }

    #[test]
    fn marked_read_it_says_how_and_when_and_unread_forgets_both() {
        let mut holding = Holding::default();
        holding.arrive(notice(1, "in slack"));
        holding.arrive(notice(2, "gone stale"));
        assert_eq!(
            (
                holding.mark(&[1], true, Some("readInSlack"), 7),
                holding.mark(&[2], true, Some("withdrawn"), 8)
            ),
            (true, true),
            "both were unread"
        );
        let (slack, stale) = (holding.get(1).expect("held"), holding.get(2).expect("held"));
        assert_eq!(slack.read_how.as_deref(), Some("readInSlack"));
        assert_eq!(slack.read_at, Some(7));
        assert_eq!((stale.withdrawn, stale.read_how.as_deref()), (true, None));
        assert!(
            !holding.mark(&[1], true, Some("other"), 9),
            "one read keeps how it was"
        );
        assert!(
            holding.mark(&[1], false, None, 9),
            "one read is marked unread"
        );
        let unread = holding.get(1).expect("held");
        assert_eq!(
            (unread.read, unread.read_at, unread.read_how.as_deref()),
            (false, None, None)
        );
    }

    #[test]
    fn seen_clears_whats_missed_and_settling_reads_what_no_longer_stands() {
        let mut holding = Holding::default();
        let mut waiting = notice(1, "a to-do");
        waiting.hints.insert("x-waiting".into(), "todo:1".into());
        let mut standing = notice(2, "another");
        standing.hints.insert("x-waiting".into(), "todo:2".into());
        holding.arrive(waiting);
        holding.arrive(standing);
        holding.arrive(notice(3, "plain"));
        let still = BTreeSet::from(["todo:2".to_owned()]);
        assert!(holding.settle(&still), "one no longer stands");
        let read = |id| holding.get(id).map(|one| one.read);
        assert_eq!((read(1), read(2)), (Some(true), Some(false)));
        assert!(holding.seen(), "some were missed");
        assert!(
            holding.notices().iter().all(|notice| !notice.missed),
            "none is missed once seen"
        );
        assert!(!holding.seen(), "nothing left to see");
    }

    #[test]
    fn past_what_it_keeps_the_oldest_read_go_never_one_unread_or_open() {
        let mut kept: Vec<Notice> = (1..=u32::try_from(KEEP).expect("small") + 2)
            .rev()
            .map(|id| Notice {
                read: true,
                picture: format!("file:///pictures/{id}.png"),
                ..notice(id, "read")
            })
            .collect();
        // The oldest is unread, and the next oldest still open.
        let oldest = kept.len() - 1;
        kept[oldest].read = false;
        kept[oldest - 1].live = true;
        let mut holding = Holding::new(kept, 1);
        let pictures = holding.trim();
        assert_eq!(holding.notices().len(), KEEP);
        let ids = held(&holding);
        assert!(
            ids.contains(&1) && ids.contains(&2),
            "the unread and the open stay"
        );
        assert!(!ids.contains(&3) && !ids.contains(&4), "the oldest read go");
        assert_eq!(
            pictures,
            ["file:///pictures/4.png", "file:///pictures/3.png"]
        );
    }

    #[test]
    fn ids_are_never_given_twice_even_past_those_kept() {
        let mut holding = Holding::new(vec![notice(41, "kept")], 7);
        assert_eq!(holding.new_id(), 42);
        assert_eq!(holding.new_id(), 43);
        assert_eq!(holding.next(), 44);
    }
}
