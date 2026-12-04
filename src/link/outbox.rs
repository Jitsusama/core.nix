//! What a link has still to say of the quests it shares, each going as
//! the node's pace lets it.
//!
//! A link paces a file's bytes ([`share_pace`]), and the wait can be
//! long: an allowance spent leaves the next piece owing seconds, and the
//! pace may first run a call program to learn whether the person is at
//! the machine. A link that waited where it sent held all its other work
//! behind that wait, its messages and its answers to what the other end
//! asked among them. So what must wait is kept here instead, and the
//! link's loop takes the next from [`Outbox::next`] as one more thing it
//! waits on beside the rest.
//!
//! Shares keep the order they were said in: one that carries no file
//! still waits behind a file said before it, as it did when the link
//! waited where it sent. An end given no pace keeps nothing here, and
//! sends each share as it is said.
//!
//! A part of a file said again while its first saying still waits, as
//! when the other end tires of waiting and asks again, takes that
//! saying's place rather than a new one behind it, so what waits never
//! grows past the parts the other end has asked for.

use std::collections::VecDeque;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::link::share_pace::{self, Pace};
use crate::share::exchange::Say;

/// The shares one end of a link has still to send, the first said first.
pub(super) struct Outbox {
    /// The pace files' bytes go at; none keeps nothing waiting.
    pace: Option<Arc<Pace>>,
    waiting: VecDeque<Say>,
    first: First,
}

/// Where the first of those waiting stands with the pace.
enum First {
    /// Not asked of it yet.
    Unasked,
    /// The pace is being asked how long it waits, away from the link's
    /// own work, since the pace may run the call program.
    Asking(JoinHandle<Duration>),
    /// It goes at this time.
    Goes(Instant),
}

impl Outbox {
    /// An outbox whose files' bytes go at `pace`, with nothing waiting.
    pub(super) const fn new(pace: Option<Arc<Pace>>) -> Self {
        Self {
            pace,
            waiting: VecDeque::new(),
            first: First::Unasked,
        }
    }

    /// Whether `say` is kept here rather than sent at once: it carries a
    /// file's bytes the pace counts, or others wait that were said before
    /// it.
    pub(super) fn keeps(&self, say: &Say) -> bool {
        !self.waiting.is_empty() || self.paces(say)
    }

    /// Whether nothing waits here.
    pub(super) fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// Keeps `say` to go after all that waits, or, where it is a part of
    /// a file already waiting, in that part's place.
    pub(super) fn keep(&mut self, say: Say) {
        let place = part(&say).and_then(|said| {
            self.waiting
                .iter()
                .position(|waiting| part(waiting) == Some(said))
        });
        match place {
            Some(place) => self.waiting[place] = say,
            None => self.waiting.push_back(say),
        }
    }

    /// The next share to send, once the pace lets it go; while none
    /// waits, it never comes. It can be let go of and asked again, as a
    /// loop waiting on other things does: what it learned of the first is
    /// kept, and nothing is taken until it is given.
    ///
    /// # Errors
    ///
    /// When the pace failed as it was asked.
    pub(super) async fn next(&mut self) -> io::Result<Say> {
        loop {
            let Some(first) = self.waiting.front() else {
                return std::future::pending().await;
            };
            match &mut self.first {
                First::Unasked => {
                    let bytes = share_pace::carried(first);
                    let Some(pace) = self.pace.clone().filter(|_| bytes > 0) else {
                        break;
                    };
                    let asking = tokio::task::spawn_blocking(move || pace.owed(bytes));
                    self.first = First::Asking(asking);
                }
                First::Asking(asking) => {
                    let owed = asking.await;
                    // A handle that answered is never asked again.
                    self.first = First::Unasked;
                    let owed = owed.map_err(io::Error::other)?;
                    self.first = First::Goes(Instant::now() + owed);
                }
                First::Goes(at) => {
                    tokio::time::sleep_until(*at).await;
                    break;
                }
            }
        }
        self.first = First::Unasked;
        self.waiting
            .pop_front()
            .ok_or_else(|| io::Error::other("a share waiting to go went missing"))
    }

    /// Whether `say` carries a file's bytes that a pace counts.
    fn paces(&self, say: &Say) -> bool {
        self.pace.is_some() && share_pace::carried(say) > 0
    }
}

/// The part of a file `say` carries, as its quest, its file and where in
/// the file it begins, none being the file whole; nothing for a share
/// that carries no file.
fn part(say: &Say) -> Option<(&str, &str, Option<u64>)> {
    match say {
        Say::Piece {
            quest, file, at, ..
        } => Some((quest, file, Some(*at))),
        Say::File { quest, file, .. } => Some((quest, file, None)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future as _;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use super::*;
    use crate::link::share_pace::{Presence, Rates};
    use crate::share::settle::State;

    /// A person always at the machine.
    struct There;

    impl Presence for There {
        fn here(&mut self) -> bool {
            true
        }
    }

    /// A pace so fast nothing these tests send waits on it.
    fn swift() -> Arc<Pace> {
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        Arc::new(Pace::new(rates, Box::new(There)))
    }

    /// A piece of `file` from `at`, carrying `body`.
    fn piece(file: &str, at: u64, body: &str) -> Say {
        Say::Piece {
            quest: "QEST-20261204-HARBOR".to_owned(),
            file: file.to_owned(),
            state: State::default(),
            at,
            len: 9,
            body: body.to_owned(),
            mode: None,
        }
    }

    /// An ask for `file` whole.
    fn want(file: &str) -> Say {
        Say::Want {
            quest: "QEST-20261204-HARBOR".to_owned(),
            file: file.to_owned(),
            at: Some(0),
        }
    }

    #[test]
    fn only_a_files_bytes_under_a_pace_and_what_follows_them_are_kept() {
        let mut paced = Outbox::new(Some(swift()));
        assert!(!paced.keeps(&want("a")), "an ask goes at once");
        assert!(paced.keeps(&piece("a", 0, "abcd")), "a piece waits");
        paced.keep(piece("a", 0, "abcd"));
        assert!(paced.keeps(&want("a")), "an ask follows what waits");

        let unpaced = Outbox::new(None);
        assert!(!unpaced.keeps(&piece("a", 0, "abcd")));
        assert!(unpaced.is_empty());
    }

    #[tokio::test]
    async fn what_waits_goes_in_the_order_it_was_said() {
        let mut outbox = Outbox::new(Some(swift()));
        let said = [piece("a", 0, "abcd"), want("b"), piece("a", 4, "efgh")];
        for say in said.clone() {
            outbox.keep(say);
        }
        let mut sent = Vec::new();
        while !outbox.is_empty() {
            sent.push(outbox.next().await.expect("the pace answers"));
        }
        assert_eq!(sent, said);
    }

    #[tokio::test]
    async fn a_part_said_again_takes_its_first_sayings_place() {
        let mut outbox = Outbox::new(Some(swift()));
        outbox.keep(piece("a", 0, "old"));
        outbox.keep(piece("a", 4, "efgh"));
        outbox.keep(want("b"));
        outbox.keep(piece("a", 0, "new"));
        outbox.keep(want("b"));
        let mut sent = Vec::new();
        while !outbox.is_empty() {
            sent.push(outbox.next().await.expect("the pace answers"));
        }
        assert_eq!(
            sent,
            [
                piece("a", 0, "new"),
                piece("a", 4, "efgh"),
                want("b"),
                want("b")
            ],
            "the part goes once, as it was last said, and an ask is never folded"
        );
    }

    /// A person asked after who never answers until the test ends, saying
    /// first that they were asked.
    struct NeverAnswers {
        asked: std::sync::mpsc::Sender<()>,
        ended: std::sync::mpsc::Receiver<()>,
    }

    impl Presence for NeverAnswers {
        fn here(&mut self) -> bool {
            let _ = self.asked.send(());
            // Held until the test lets go of its end.
            let _ = self.ended.recv();
            true
        }
    }

    /// How long a test waits on what should come at once before it fails
    /// rather than hang.
    const GUARD: Duration = Duration::from_secs(30);

    // Round judge-20261204T173654299-000004: the link whose own ask after
    // the person never came back kept every share of its waiting for
    // good, while its messages and its machine's facts went on, so it
    // looked well and nothing said it wasn't.
    #[tokio::test(start_paused = true)]
    async fn a_share_whose_own_ask_after_the_person_never_returns_still_goes() {
        let (asked, asking) = std::sync::mpsc::channel();
        let (_test, ended) = std::sync::mpsc::channel();
        let rates = Rates {
            here: u64::MAX,
            away: None,
        };
        let person = NeverAnswers { asked, ended };
        let mut outbox = Outbox::new(Some(Arc::new(Pace::new(rates, Box::new(person)))));
        outbox.keep(piece("a", 0, "abcd"));
        {
            let mut next = pin!(outbox.next());
            let mut context = Context::from_waker(Waker::noop());
            assert!(matches!(next.as_mut().poll(&mut context), Poll::Pending));
            asking
                .recv_timeout(GUARD)
                .expect("the pace asks after the person");
            assert!(
                matches!(next.as_mut().poll(&mut context), Poll::Pending),
                "the share waits while the person is asked after"
            );
        }
        // Past the time an ask may be out, by the link's clock, which
        // this test moves by hand. The guard is against a hang, and is
        // kept by a thread since that clock stands still.
        tokio::time::advance(share_pace::ANSWER_HOLDS_FOR + Duration::from_secs(2)).await;
        let (late, guard) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(GUARD);
            let _ = late.send(());
        });
        let sent = tokio::select! {
            sent = outbox.next() => sent.ok(),
            _ = guard => None,
        };
        assert_eq!(
            sent,
            Some(piece("a", 0, "abcd")),
            "the share goes once its ask has been out too long"
        );
    }

    #[test]
    fn nothing_comes_while_nothing_waits() {
        let mut outbox = Outbox::new(Some(swift()));
        let mut next = pin!(outbox.next());
        let mut context = Context::from_waker(Waker::noop());
        assert!(matches!(next.as_mut().poll(&mut context), Poll::Pending));
    }
}
