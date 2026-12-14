//! Joel's done on a to-do a session on another machine said, on its way
//! to that session: what is owed it, and when each is sent again.
//!
//! His done is kept here the moment he gives it (acts.rs) and its row
//! goes. The session that said the to-do learns of it only by a steer
//! the node puts in its inbox, through the link to its machine, and the
//! node keeps none it couldn't put: a machine out of reach for a minute
//! is the common case. So a done not yet handed over is owed, and sent
//! again without him: after [`FIRST`], then twice as long each time up
//! to [`SLOWEST`], and at once, though never twice within [`FIRST`],
//! when the node says that session again, which it does only over a
//! link that carries. One owed for [`BACK`] and still not handed over
//! is said back ([`Book::unreached`]), so its row returns saying so,
//! with the one press that sends it again. At most [`MOST`] are owed:
//! past that the one owed longest is let go, its row back at once.
//!
//! One handed to its session's inbox is sent no more: its session takes
//! it as it next reads its inbox, and says the to-do no longer, which is
//! what ends it here ([`Book::keep`]). So does a session that is gone.
//! sends.rs does the sending; this only keeps the times.

use std::time::{Duration, Instant};

/// How long after a send the node refused the next waits, and the
/// least time between two sends of one.
pub const FIRST: Duration = Duration::from_secs(5);

/// The longest wait between two sends of one.
pub const SLOWEST: Duration = Duration::from_secs(300);

/// How long a done may be owed before its row comes back.
pub const BACK: Duration = Duration::from_secs(60);

/// The most owed at once.
pub const MOST: usize = 64;

/// A done of his to hand to a session: the to-do's key, who says it
/// (acts.rs's `Sayer`), the address that session goes by, which saying
/// of the to-do it was given on, and when he gave it, in milliseconds
/// of the epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub key: String,
    pub of: String,
    pub address: String,
    pub raised: u64,
    pub at: u64,
}

/// One owed: since when, how often it was sent and refused, when it was
/// last sent, when it is sent next, and whether its session's inbox has
/// it.
struct Owed {
    done: Done,
    since: Instant,
    misses: u32,
    sent: Option<Instant>,
    due: Instant,
    handed: bool,
}

/// What is owed, the longest owed first.
#[derive(Default)]
pub struct Book {
    owed: Vec<Owed>,
}

/// How long the send after `misses` refusals waits.
fn wait_after(misses: u32) -> Duration {
    let doubled = FIRST.saturating_mul(1 << misses.saturating_sub(1).min(16));
    doubled.min(SLOWEST)
}

impl Book {
    /// Owes `done` from `now`, due at once, in place of any owed for
    /// that to-do of that sayer's, as when he presses its row again.
    /// Gives back the one let go to keep to [`MOST`], the longest owed.
    pub fn owe(&mut self, done: Done, now: Instant) -> Option<Done> {
        self.owed
            .retain(|one| (&one.done.key, &one.done.of) != (&done.key, &done.of));
        self.owed.push(Owed {
            done,
            since: now,
            misses: 0,
            sent: None,
            due: now,
            handed: false,
        });
        (self.owed.len() > MOST).then(|| self.owed.remove(0).done)
    }

    /// Those to send at `now`: not handed over, and due.
    pub fn due(&self, now: Instant) -> Vec<Done> {
        let due = self.owed.iter().filter(|one| !one.handed && one.due <= now);
        due.map(|one| one.done.clone()).collect()
    }

    /// When the next is due, or when the next row comes back, whichever
    /// is sooner: none while nothing waits to be handed over.
    pub fn next(&self, now: Instant) -> Option<Instant> {
        let waiting = self.owed.iter().filter(|one| !one.handed);
        let times = waiting.flat_map(|one| {
            let back = one.since + BACK;
            [Some(one.due), (back > now).then_some(back)]
        });
        times.flatten().min()
    }

    /// Takes how a send of `done` at `now` went: handed to its session's
    /// inbox, or refused, which waits longer each time. Gives how often
    /// it has been refused by now, or none for one owed no longer.
    pub fn sent(&mut self, done: &Done, now: Instant, handed: bool) -> Option<u32> {
        let one = self.owed.iter_mut().find(|one| &one.done == done)?;
        one.sent = Some(now);
        one.handed = handed;
        if !handed {
            one.misses = one.misses.saturating_add(1);
            one.due = now + wait_after(one.misses);
        }
        Some(one.misses)
    }

    /// Takes that the node said the session going by `address` again at
    /// `now`, so its machine is reached: what is owed it is due at once,
    /// or [`FIRST`] after it was last sent. Says whether any came due
    /// sooner by it.
    pub fn reached(&mut self, address: &str, now: Instant) -> bool {
        let mut sooner = false;
        for one in &mut self.owed {
            // One handed over is never due sooner: it was due when it
            // was sent.
            if one.done.address != address {
                continue;
            }
            let least = one.sent.map_or(now, |sent| (sent + FIRST).max(now));
            if least < one.due {
                one.due = least;
                sooner = true;
            }
        }
        sooner
    }

    /// Keeps only what `told` says is still that saying of that
    /// session's to-do: one its session says no longer, or says anew, is
    /// owed nothing.
    pub fn keep(&mut self, told: impl Fn(&Done) -> bool) {
        self.owed.retain(|one| told(&one.done));
    }

    /// Those owed for [`BACK`] or longer at `now` and still not handed
    /// over, with how long each has been owed.
    pub fn unreached(&self, now: Instant) -> Vec<(Done, Duration)> {
        let late = self.owed.iter().filter(|one| !one.handed);
        late.filter_map(|one| {
            let owed = now.saturating_duration_since(one.since);
            (owed >= BACK).then(|| (one.done.clone(), owed))
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A done on the to-do `key` of the session SKIFF1's first saying.
    fn done(key: &str) -> Done {
        Done {
            key: key.to_owned(),
            of: "SKIFF1/s-skiff".to_owned(),
            address: "SKIFF1".to_owned(),
            raised: 1,
            at: 0,
        }
    }

    /// `seconds` after `from`.
    fn after(from: Instant, seconds: u64) -> Instant {
        from + Duration::from_secs(seconds)
    }

    #[test]
    fn a_done_refused_is_sent_again_twice_as_late_each_time_up_to_the_slowest() {
        let began = Instant::now();
        let mut book = Book::default();
        assert_eq!(book.owe(done("Q:a"), began), None, "the first lets none go");
        assert_eq!(book.due(began), [done("Q:a")], "due the moment it is owed");
        let mut now = began;
        let mut waits = Vec::new();
        for _ in 0..9 {
            book.sent(&done("Q:a"), now, false);
            assert!(
                book.due(now).is_empty(),
                "not due the moment it was refused"
            );
            let next = book.next(now).expect("one waits");
            let back = began + BACK;
            let due = if next == back && now < back {
                // The row's return falls first once: the send's own time
                // is the next after it.
                book.next(back).expect("one still waits")
            } else {
                next
            };
            waits.push(due.duration_since(now).as_secs());
            now = due;
            assert_eq!(book.due(now), [done("Q:a")], "due once its wait is over");
        }
        assert_eq!(
            waits,
            [5, 10, 20, 40, 80, 160, 300, 300, 300],
            "each wait twice the last, and none past the slowest"
        );
    }

    #[test]
    fn a_session_said_again_brings_its_owed_due_but_never_twice_within_the_first_wait() {
        let began = Instant::now();
        let mut book = Book::default();
        book.owe(done("Q:a"), began);
        book.sent(&done("Q:a"), began, false);
        book.sent(&done("Q:a"), after(began, 5), false);
        assert!(
            book.due(after(began, 14)).is_empty(),
            "refused twice, it waits ten seconds"
        );
        assert!(
            !book.reached("OTHER1", after(began, 6)) && book.due(after(began, 14)).is_empty(),
            "another session said again brings nothing of this one's due"
        );
        assert!(
            book.reached("SKIFF1", after(began, 6)),
            "its own session said again brings it due sooner"
        );
        assert_eq!(
            (book.due(after(began, 9)), book.due(after(began, 10))),
            (Vec::new(), vec![done("Q:a")]),
            "though no sooner than the first wait after it was last sent"
        );
        assert!(
            !book.reached("SKIFF1", after(began, 7)),
            "and said again once more, it comes due no sooner still"
        );
        book.sent(&done("Q:a"), after(began, 10), true);
        assert!(
            !book.reached("SKIFF1", after(began, 30)) && book.due(after(began, 400)).is_empty(),
            "one handed to its session's inbox is sent no more"
        );
        assert_eq!(book.next(after(began, 30)), None, "and nothing waits");
    }

    #[test]
    fn one_owed_a_minute_and_not_handed_over_is_said_back_and_a_press_owes_it_anew() {
        let began = Instant::now();
        let mut book = Book::default();
        book.owe(done("Q:a"), began);
        book.owe(done("Q:b"), began);
        book.sent(&done("Q:a"), began, false);
        book.sent(&done("Q:b"), began, true);
        assert!(
            book.unreached(after(began, 59)).is_empty(),
            "none under a minute owed"
        );
        assert_eq!(
            book.unreached(after(began, 60)),
            [(done("Q:a"), BACK)],
            "the one not handed over, a minute on, and never the one that was"
        );
        assert_eq!(
            book.owe(done("Q:a"), after(began, 90)),
            None,
            "his press on its row owes it anew, in its own place"
        );
        assert_eq!(
            (
                book.due(after(began, 90)),
                book.unreached(after(began, 149))
            ),
            (vec![done("Q:a")], Vec::new()),
            "due at once, and not said back again until a minute from the press"
        );
        let anew = Done {
            raised: 2,
            ..done("Q:a")
        };
        book.keep(|one| one != &done("Q:a"));
        assert_eq!(
            (book.due(after(began, 400)), book.owe(anew.clone(), began)),
            (Vec::new(), None),
            "one its session says no longer is owed nothing"
        );
        assert_eq!(
            book.due(began),
            [anew],
            "and a later saying is owed by itself"
        );
    }

    #[test]
    fn past_the_most_owed_the_longest_owed_is_let_go() {
        let began = Instant::now();
        let mut book = Book::default();
        for at in 0..MOST {
            let key = format!("Q:{at:02}");
            assert_eq!(book.owe(done(&key), began), None, "{key} fits");
        }
        assert_eq!(
            book.owe(done("Q:one-more"), began),
            Some(done("Q:00")),
            "one more lets the longest owed go"
        );
        assert_eq!(
            (book.due(began).len(), book.owe(done("Q:01"), began)),
            (MOST, None),
            "and one owed anew takes its own place, letting none go"
        );
    }
}
