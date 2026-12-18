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
//! link that carries, and which hurries one send alone ([`Hurry`]).
//! One owed for [`BACK`] and still not handed over
//! is said back ([`Book::unreached`]): its record is told as waiting
//! again and bears `owed`. The launcher reads that as his done kept,
//! so its row stays away and History says it hasn't reached its
//! session, with no press of his; a done asked on that record all the
//! same sends it at once. At most [`MOST`] are owed: past that the one
//! owed longest is let go, its row back at once.
//!
//! One handed to its session's inbox is owed no longer, and its session
//! hasn't said yet whether it took it: the node's word that it put the
//! steer is no word of the session's. So each send bears a name of its
//! own, and the done awaits its session's word under that name
//! ([`Book::awaits`]) until the session says it took it or turned it
//! back ([`Book::answered`]), with no clock: a session heard and silent
//! is counted (acts/turned.rs), never read as a no. One not handed
//! over, or awaited, ends as its session says that saying of
//! the to-do no longer, or is gone ([`Book::keep`]). One whose session
//! has ended rests ([`Book::rest`]): it is sent nowhere and its row
//! stays away, and it is owed as before once that session runs again.
//! sends.rs does the sending; this only keeps the times.

use std::time::{Duration, Instant};

/// How long after a send the node refused the next waits, and the
/// least time between two sends of one.
pub const FIRST: Duration = Duration::from_secs(5);

/// The longest wait between two sends of one.
pub const SLOWEST: Duration = Duration::from_secs(300);

/// How long a done may be owed before its record says so.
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

/// Whether a session said again may bring one due sooner. It may once
/// (`Free`), and the send it hurried is then awaited (`Taken`). Where
/// that send is refused too, the wait after it runs whole (`Spent`), so
/// a session the node says over and over, as each write of its presence
/// does, is sent to twice in a wait at the most and never every
/// [`FIRST`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hurry {
    Free,
    Taken,
    Spent,
}

/// One owed: since when, how often it was sent and refused, when it was
/// last sent, when it is sent next, whether its session said again
/// may hurry that, and whether it rests, its session having ended.
struct Owed {
    done: Done,
    since: Instant,
    misses: u32,
    sent: Option<Instant>,
    due: Instant,
    hurry: Hurry,
    rests: bool,
}

impl Owed {
    /// Brings it due at `now`, or [`FIRST`] after it was last sent,
    /// where its hurry is free and it doesn't rest. Says whether that
    /// is sooner than it was due.
    fn hurried(&mut self, now: Instant) -> bool {
        let least = self.sent.map_or(now, |sent| (sent + FIRST).max(now));
        if self.rests || self.hurry != Hurry::Free || least >= self.due {
            return false;
        }
        self.due = least;
        self.hurry = Hurry::Taken;
        true
    }
}

/// One whose send its session hasn't answered: the name that send
/// bore, by which the session says how it went.
struct Awaited {
    done: Done,
    id: String,
}

/// What is owed, the longest owed first, and what awaits its session's
/// word, the longest awaited first.
#[derive(Default)]
pub struct Book {
    owed: Vec<Owed>,
    awaited: Vec<Awaited>,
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
        let another = |one: &Done| (&one.key, &one.of) != (&done.key, &done.of);
        self.owed.retain(|one| another(&one.done));
        self.awaited.retain(|one| another(&one.done));
        self.owed.push(Owed {
            done,
            since: now,
            misses: 0,
            sent: None,
            due: now,
            hurry: Hurry::Free,
            rests: false,
        });
        (self.owed.len() > MOST).then(|| self.owed.remove(0).done)
    }

    /// Those to send at `now`, those never sent before those refused, so
    /// one just given isn't held behind every one a machine out of reach
    /// holds up; none that rests.
    pub fn due(&self, now: Instant) -> Vec<Done> {
        let due = |one: &&Owed| !one.rests && one.due <= now;
        let mut due: Vec<&Owed> = self.owed.iter().filter(due).collect();
        due.sort_by_key(|one| one.misses > 0);
        due.into_iter().map(|one| one.done.clone()).collect()
    }

    /// When the next is due, or when the next is said owed, whichever
    /// is sooner: none while nothing waits to be handed over, as while
    /// all that is owed rests.
    pub fn next(&self, now: Instant) -> Option<Instant> {
        let times = self.owed.iter().filter(|one| !one.rests).flat_map(|one| {
            let back = one.since + BACK;
            [Some(one.due), (back > now).then_some(back)]
        });
        times.flatten().min()
    }

    /// Takes how a send of `done` at `now` went: handed to its session's
    /// inbox, which ends it here, or refused, which waits longer each
    /// time. Gives how often it had been refused by then, or none for
    /// one owed no longer.
    pub fn sent(&mut self, done: &Done, now: Instant, handed: bool) -> Option<u32> {
        let place = self.owed.iter().position(|one| &one.done == done)?;
        if handed {
            return Some(self.owed.remove(place).misses);
        }
        let one = &mut self.owed[place];
        one.sent = Some(now);
        one.misses = one.misses.saturating_add(1);
        one.due = now + wait_after(one.misses);
        one.hurry = match one.hurry {
            Hurry::Taken => Hurry::Spent,
            Hurry::Free | Hurry::Spent => Hurry::Free,
        };
        Some(one.misses)
    }

    /// Has `done` await its session's word under `id`, the name its
    /// send bears, from before that send is made, so a word that comes
    /// before the node's own answer finds it. Any awaited before for
    /// that to-do of that sayer's is awaited no longer: the send that
    /// follows is the one his word rides. Past [`MOST`] the longest
    /// awaited is let go unsaid, as one handed over was before any was
    /// awaited.
    pub fn awaits(&mut self, done: Done, id: String) {
        let another = |one: &Awaited| (&one.done.key, &one.done.of) != (&done.key, &done.of);
        self.awaited.retain(another);
        self.awaited.push(Awaited { done, id });
        if self.awaited.len() > MOST {
            self.awaited.remove(0);
        }
    }

    /// Awaits no word under `id`, as where its send wasn't handed over.
    pub fn unawaited(&mut self, id: &str) {
        self.awaited.retain(|one| one.id != id);
    }

    /// Takes that the session going by `address` said how the send
    /// named `id` went, and gives the done that awaited it, which
    /// awaits no longer and is owed no longer either, where that word
    /// came before the node's. None where nothing awaits under that
    /// name for that session: an answer to an ask, or one said twice.
    pub fn answered(&mut self, address: &str, id: &str) -> Option<Done> {
        let its = |one: &Awaited| one.id == id && one.done.address.eq_ignore_ascii_case(address);
        let place = self.awaited.iter().position(its)?;
        let done = self.awaited.remove(place).done;
        self.owed.retain(|one| one.done != done);
        Some(done)
    }

    /// Each done that awaits its session's word, the longest awaited
    /// first, with the name its send bore.
    pub fn awaited(&self) -> Vec<(Done, String)> {
        let awaited = self.awaited.iter();
        awaited
            .map(|one| (one.done.clone(), one.id.clone()))
            .collect()
    }

    /// Takes that the node said the session going by `address` again at
    /// `now`, so its machine is reached: what is owed it is due at once,
    /// or [`FIRST`] after it was last sent, where its hurry is free
    /// ([`Hurry`]). Says whether any came due sooner by it.
    pub fn reached(&mut self, address: &str, now: Instant) -> bool {
        let mut sooner = false;
        for one in &mut self.owed {
            if one.done.address == address {
                sooner |= one.hurried(now);
            }
        }
        sooner
    }

    /// Each done owed, the longest owed first, and whether it rests.
    pub fn owed(&self) -> Vec<(Done, bool)> {
        let owed = self.owed.iter();
        owed.map(|one| (one.done.clone(), one.rests)).collect()
    }

    /// Lays `done` to rest, as one given for a session that has ended:
    /// it is sent nowhere until [`Book::rest`] is told that session
    /// runs.
    pub fn rested(&mut self, done: &Done) {
        for one in self.owed.iter_mut().filter(|one| &one.done == done) {
            one.rests = true;
        }
    }

    /// Takes which sessions have `ended`, as told at `now`. What is owed
    /// one that has rests: it is sent nowhere, its row stays away, and
    /// it keeps how often it was refused and since when it is owed. What
    /// rested for one that runs again is owed as before, hurried as by
    /// its session said again ([`Hurry`]), so a session that reads ended
    /// and running over and over is sent to no oftener than one the node
    /// says over and over. Says whether any began or stopped resting.
    pub fn rest(&mut self, ended: impl Fn(&Done) -> bool, now: Instant) -> bool {
        let mut moved = false;
        for one in &mut self.owed {
            let rests = ended(&one.done);
            if rests == one.rests {
                continue;
            }
            one.rests = rests;
            if !rests {
                one.hurried(now);
            }
            moved = true;
        }
        moved
    }

    /// Keeps only what `told` says is still that saying of that
    /// session's to-do: one its session says no longer, or says anew, is
    /// owed nothing, and one handed over awaits no word of that session
    /// any more. Gives those let go that were still owed, none of which
    /// is known to have been handed over: a send under way as one is
    /// let go may still put it.
    pub fn keep(&mut self, told: impl Fn(&Done) -> bool) -> Vec<Done> {
        let owed = std::mem::take(&mut self.owed);
        let (kept, let_go): (Vec<Owed>, Vec<Owed>) =
            owed.into_iter().partition(|one| told(&one.done));
        self.owed = kept;
        self.awaited.retain(|one| told(&one.done));
        let_go.into_iter().map(|one| one.done).collect()
    }

    /// Those owed for [`BACK`] or longer at `now`, with how long each
    /// has been owed; none that rests.
    pub fn unreached(&self, now: Instant) -> Vec<(Done, Duration)> {
        let late = self.owed.iter().filter(|one| !one.rests).filter_map(|one| {
            let owed = now.saturating_duration_since(one.since);
            (owed >= BACK).then(|| (one.done.clone(), owed))
        });
        late.collect()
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
    fn a_done_awaits_its_sessions_word_under_its_sends_name_until_that_word_or_its_end() {
        let began = Instant::now();
        let name = |nth: u32| format!("answer-7-{nth}");
        let mut book = Book::default();
        book.owe(done("Q:a"), began);
        book.awaits(done("Q:a"), name(1));
        assert_eq!(
            (
                book.answered("OTHER1", &name(1)),
                book.answered("SKIFF1", &name(2))
            ),
            (None, None),
            "another session's word, or one under another name, is no word on it"
        );
        book.sent(&done("Q:a"), began, true);
        assert_eq!(
            (book.owed(), book.awaited()),
            (Vec::new(), vec![(done("Q:a"), name(1))]),
            "handed over, it is owed no longer and awaits its session's word"
        );
        assert_eq!(
            (
                book.answered("skiff1", &name(1)),
                book.awaited(),
                book.answered("SKIFF1", &name(1))
            ),
            (Some(done("Q:a")), Vec::new(), None),
            "that word is taken once, by its session's address however it is cased"
        );
        book.owe(done("Q:b"), began);
        book.awaits(done("Q:b"), name(2));
        assert_eq!(
            (
                book.answered("SKIFF1", &name(2)),
                book.owed(),
                book.sent(&done("Q:b"), began, true)
            ),
            (Some(done("Q:b")), Vec::new(), None),
            "a word that comes before the node's own answer ends what is owed too"
        );
        book.awaits(done("Q:c"), name(3));
        book.unawaited(&name(3));
        assert_eq!(book.awaited(), [], "a send not handed over awaits nothing");
        book.awaits(done("Q:c"), name(4));
        book.awaits(done("Q:d"), name(5));
        book.keep(|done| done.key != "Q:c");
        assert_eq!(
            book.awaited(),
            [(done("Q:d"), name(5))],
            "one whose session says that saying no longer awaits nothing"
        );
        book.owe(done("Q:d"), began);
        assert_eq!(
            book.awaited(),
            [],
            "nor does one he gives anew, until that is sent"
        );
        for nth in 0..=u32::try_from(MOST).unwrap_or(u32::MAX) {
            book.awaits(done(&format!("Q:{nth}")), name(nth));
        }
        let awaited = book.awaited();
        assert_eq!(
            (
                awaited.len(),
                awaited.first().map(|(done, _)| done.key.as_str())
            ),
            (MOST, Some("Q:1")),
            "past the most the longest awaited is let go"
        );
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
    fn a_session_said_over_and_over_hurries_one_send_and_the_wait_after_runs_whole() {
        let began = Instant::now();
        let mut book = Book::default();
        book.owe(done("Q:a"), began);
        book.sent(&done("Q:a"), began, false);
        book.sent(&done("Q:a"), after(began, 5), false);
        assert!(
            book.reached("SKIFF1", after(began, 6)),
            "refused twice and waiting ten seconds, its session said again hurries it"
        );
        book.sent(&done("Q:a"), after(began, 10), false);
        let said_again = (11..29).filter(|at| book.reached("SKIFF1", after(began, *at)));
        assert!(
            said_again.count() == 0 && book.due(after(began, 29)).is_empty(),
            "the hurried send refused too, its session said again hurries nothing: the \
             twenty seconds after it run whole"
        );
        book.sent(&done("Q:a"), after(began, 30), false);
        assert!(
            book.reached("SKIFF1", after(began, 31)) && !book.due(after(began, 35)).is_empty(),
            "and once a wait has run whole, its session said again hurries the next send"
        );
    }

    #[test]
    fn one_never_sent_is_due_before_one_refused_and_one_handed_over_frees_its_place() {
        let began = Instant::now();
        let mut book = Book::default();
        book.owe(done("Q:a"), began);
        book.sent(&done("Q:a"), began, false);
        book.owe(done("Q:b"), after(began, 5));
        assert_eq!(
            book.due(after(began, 5)),
            [done("Q:b"), done("Q:a")],
            "the one just given goes before the one refused, though it was owed later"
        );
        book.sent(&done("Q:a"), after(began, 5), true);
        for at in 0..MOST - 1 {
            let key = format!("Q:{at:02}");
            assert_eq!(book.owe(done(&key), after(began, 6)), None, "{key} fits");
        }
        assert_eq!(
            book.owe(done("Q:one-more"), after(began, 7)),
            Some(done("Q:b")),
            "the most count only those waiting: the one handed over held no place, and \
             the one let go is the longest still waiting"
        );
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
    fn one_whose_session_has_ended_rests_and_is_owed_as_before_once_it_runs_again() {
        let began = Instant::now();
        let mut book = Book::default();
        book.owe(done("Q:a"), began);
        book.sent(&done("Q:a"), began, false);
        book.sent(&done("Q:a"), after(began, 5), false);
        assert!(
            book.rest(|_| true, after(began, 6)) && !book.rest(|_| true, after(began, 7)),
            "its session ended, what is owed it began to rest, and told so again nothing moved"
        );
        assert_eq!(
            (
                book.due(after(began, 400)),
                book.unreached(after(began, 400)),
                book.next(after(began, 7)),
                book.reached("SKIFF1", after(began, 8))
            ),
            (Vec::new(), Vec::new(), None, false),
            "resting, it is sent nowhere, its row stays away, nothing is waited for and \
             its session said again hurries nothing"
        );
        assert!(
            book.rest(|_| false, after(began, 9)),
            "its session runs again: it rests no longer"
        );
        assert_eq!(
            (book.due(after(began, 9)), book.due(after(began, 10))),
            (Vec::new(), vec![done("Q:a")]),
            "owed as before and hurried as by its session said again: never within the \
             first wait of its last send"
        );
        book.sent(&done("Q:a"), after(began, 10), false);
        for at in 11..29 {
            book.rest(|_| true, after(began, at));
            book.rest(|_| false, after(began, at));
        }
        assert_eq!(
            (book.due(after(began, 29)), book.due(after(began, 30))),
            (Vec::new(), vec![done("Q:a")]),
            "ended and running over and over hurries nothing more: the twenty seconds \
             after the hurried send run whole, three refusals counted and none forgotten"
        );
        assert_eq!(
            book.unreached(after(began, 60)),
            [(done("Q:a"), BACK)],
            "and its minute runs from when he gave it, however often it rested"
        );
    }

    #[test]
    fn one_given_for_a_session_that_ended_rests_and_one_handed_over_at_rest_ends() {
        let began = Instant::now();
        let mut book = Book::default();
        book.owe(done("Q:a"), began);
        book.owe(done("Q:b"), began);
        book.rested(&done("Q:b"));
        assert_eq!(
            book.due(began),
            [done("Q:a")],
            "the one laid to rest as it was given isn't sent, and the other is"
        );
        let ended = |one: &Done| one.key == "Q:a";
        assert!(
            book.rest(ended, after(began, 1)),
            "the first's session ended while its send was under way, the second's runs"
        );
        assert_eq!(
            (
                book.due(after(began, 1)),
                book.sent(&done("Q:a"), after(began, 2), true)
            ),
            (vec![done("Q:b")], Some(0)),
            "the second is sent now, never sent before, and the first's send, handed \
             over though it rests by then, ends it"
        );
        assert!(
            !book.rest(|_| false, after(began, 3)) && book.due(after(began, 400)) == [done("Q:b")],
            "so its session running again is sent nothing a second time"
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
