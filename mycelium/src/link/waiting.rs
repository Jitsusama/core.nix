//! A worker's messages that wait for their sender's presence.
//!
//! Only a session a worker holds a presence for speaks through it, so a
//! message naming a sender with none was let go. But a worker's node can
//! read one of its sessions as ended for a moment, say so, and say the
//! session again at its next reading: a fenced session's harness writes
//! its presence file a moment before the node does, naming a process the
//! node can't see. A message of that session's judged in between was let
//! go for good, 126 of them in 14 minutes on 4 December 2026, and a
//! worker says a message once to a link.
//!
//! So such a message waits here, to be judged again as the worker's
//! presences come and at each look, and is let go only once
//! [`WAITS_FOR`] has passed with none of its sender's. It is taken by
//! the judgement every message is, so waiting gives a worker no word it
//! couldn't say with its presence standing. How many wait is bounded:
//! at most [`MOST`] for one link, the oldest let go for the next,
//! whoever sent it. How large each is is bounded too, at [`LARGEST`],
//! since a frame has no bound of its own: one larger is let go as it
//! was before any waited, and so is one whose body doesn't name its
//! id, which is refused as it is taken anyway, so the body's bound is
//! the id's too ([`Waiting::wait`]).
//!
//! What waits is held with the link while it stands, and the store
//! holds none of it as a message until it is taken, so this end's
//! next link says it has none of it. A worker says again what is
//! within a link's reach, ten minutes before it was last heard, and
//! one said again that waits no more waits afresh, its time begun
//! again, as one let go in those minutes does; one refused in them
//! is refused again. As a link ends, what waits is kept for the worker's
//! next link ([`crate::store::Store::keep_waited`]), which takes it
//! up and judges it by the time it first came; one no link comes
//! for in its own time is let go and said by the one watch its
//! machine has ([`let_go_lapsed`]). It is kept in this
//! node's memory alone, so a node that stops loses it, as before.
//!
//! One let go is told to whoever answers to the name it was signed
//! with, as its time runs out, as the oldest goes for one more and
//! as the watch lets it go ([`told`]): its sayer read it as sent.

mod told;

use std::collections::VecDeque;
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use crate::store::{Store, Waited};

/// How long a message waits for its sender's presence. How long a
/// worker's node takes to say a session again wasn't measured where
/// this waits; a busy one took minutes to say things on 4 December
/// 2026, and a late word costs less than a lost one, so it is minutes
/// rather than seconds, and short enough that what waits is still what
/// its sender meant.
pub(super) const WAITS_FOR: Duration = Duration::from_secs(120);

/// How many of one worker's messages wait at once.
pub(super) const MOST: usize = 64;

/// How large a message's body may be and still wait, in bytes as this
/// node would write it: the largest of some six thousand a worker's
/// store held on 4 December 2026 was 24 KB. With [`MOST`], what waits
/// for one link is 4 MiB at most as written. Each is held as it was
/// read, which takes more than its bytes written, several times more
/// for a body of many small parts.
pub(super) const LARGEST: usize = 64 * 1024;

/// Why a message may not wait.
pub(super) enum Unfit {
    /// Its body names no id, or another than its own.
    Unnamed,
    /// Its body is more than [`LARGEST`] bytes as written.
    TooLarge,
}

impl std::fmt::Display for Unfit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unnamed => f.write_str("isn't the id its body names"),
            Self::TooLarge => write!(f, "is more than the {LARGEST} bytes one that waits may be"),
        }
    }
}

/// Whether `body` is at most [`LARGEST`] bytes as it is written,
/// counted without writing it anywhere, since one too large is the one
/// not to copy, and no further than a write past the bound, since a
/// body of any size may come. One that can't be written is none to
/// keep.
fn fits(body: &Value) -> bool {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0 = self.0.saturating_add(bytes.len());
            if self.0 > LARGEST {
                return Err(std::io::Error::other("more than may wait"));
            }
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    serde_json::to_writer(Count(0), body).is_ok()
}

/// A message waiting: when it came, its id and what it says.
pub(super) type Waits = Waited;

/// The messages of one worker's that wait, oldest first.
#[derive(Default)]
pub(super) struct Waiting {
    held: VecDeque<Waits>,
}

impl Waiting {
    /// Whether none waits.
    pub(super) fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// Whether the message `id` waits.
    pub(super) fn waits(&self, id: &str) -> bool {
        self.held.iter().any(|(_, held, _)| held == id)
    }

    /// Holds the message `id` saying `body`, which came at `came`, where
    /// it may wait: its body names it and is no larger than
    /// [`LARGEST`], which bounds the id with it. Neither is copied until
    /// both are known to fit. Where [`MOST`] wait, the oldest is let go
    /// for it, and returned to be said and told.
    pub(super) fn wait(
        &mut self,
        came: Instant,
        id: &str,
        body: &Value,
    ) -> Result<Option<Waits>, Unfit> {
        if self.waits(id) {
            return Ok(None);
        }
        if body.get("id").and_then(Value::as_str) != Some(id) {
            return Err(Unfit::Unnamed);
        }
        if !fits(body) {
            return Err(Unfit::TooLarge);
        }
        Ok(self.hold(came, id.to_owned(), body.clone()))
    }

    /// Holds the message `id`, which came at `came`, unless it waits
    /// already: one [`Self::let_go`] gave to be judged, held again as it
    /// was, so it is measured once, as it first waits ([`Self::wait`]).
    /// Where [`MOST`] wait, the oldest is let go for it, and returned
    /// to be said and told.
    pub(super) fn hold(&mut self, came: Instant, id: String, body: Value) -> Option<Waits> {
        if self.waits(&id) {
            return None;
        }
        let let_go = if self.held.len() >= MOST {
            self.held.pop_front()
        } else {
            None
        };
        // Kept oldest first, though one judged again is held anew.
        let at = self.held.partition_point(|(held, _, _)| *held <= came);
        self.held.insert(at, (came, id, body));
        let_go
    }

    /// The id of each message that waits, oldest first.
    pub(super) fn ids(&self) -> Vec<String> {
        self.held.iter().map(|(_, id, _)| id.clone()).collect()
    }

    /// The message `id`, which waits no more, to be judged again; none
    /// where it doesn't wait.
    pub(super) fn let_go(&mut self, id: &str) -> Option<Waits> {
        let at = self.held.iter().position(|(_, held, _)| held == id)?;
        self.held.remove(at)
    }

    /// Every message that waits, oldest first, as the link ends: none
    /// waits once they are taken.
    pub(super) fn take(&mut self) -> Vec<Waits> {
        std::mem::take(&mut self.held).into()
    }
}

/// Lets go, and says, what is kept for `machine` that has waited its
/// whole time, [`WAITS_FOR`] from when it came, where no link came
/// to take it up: a worker that never links again would otherwise
/// leave it kept for good. The machine's watch of what its links
/// left looks as each one's time comes ([`super::settle_left`]), and
/// only what has waited its whole time by then goes, so one a later
/// link left again is let go at the same time whichever look finds
/// it; and what a standing link took up is none of this, since
/// taking it left none kept. The sayer of each is told first, under
/// the name of `here`'s node ([`told::tell_lapsed`]), and the log
/// says of how many where any was.
///
/// [`super::settle_left`]: crate::link::presence::heard::left::settle_left
pub(super) fn let_go_lapsed(store: &impl Store, here: &str, machine: &str) {
    let lapsed = store.take_waited(machine, Some(WAITS_FOR));
    if lapsed.is_empty() {
        return;
    }
    let told = told::tell_lapsed(store, here, machine, &lapsed);
    let ids: Vec<String> = lapsed.iter().map(|(_, id, _)| super::id_said(id)).collect();
    said!(
        "{} of {machine}'s messages waited for a presence as its link ended, and no link \
         with it stood as their time came, {} s from when each was said, so they aren't \
         taken: {}",
        ids.len(),
        WAITS_FOR.as_secs(),
        ids.join(", ")
    );
    if told > 0 {
        said!(
            "{here} wrote the sayers of {told} of them, each at the name its line was signed \
             with, that it waited here and went no further, which crosses once a session of \
             {machine}'s says that name"
        );
    }
}

/// Whether a message that came at `came` may wait on at `now`.
pub(super) fn waits_on(came: Instant, now: Instant) -> bool {
    now.saturating_duration_since(came) < WAITS_FOR
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    // A worker says what it likes, as often as it likes, so what waits
    // for it is bounded: the oldest goes for each one past the most.
    // Our round on #795: the bounds of size and id were shown through
    // the link alone, so they are tried here where they are kept, each
    // at its edge. One that may not wait lets none go for it, and one
    // said again as it waits is the one that waits.
    #[test]
    fn only_so_many_wait_and_the_oldest_goes_first() {
        let began = Instant::now();
        let mut waiting = Waiting::default();
        let came = |n: usize| began + Duration::from_millis(u64::try_from(n).unwrap_or(0));
        let mut wait = |n: usize, id: &str, body: &Value| waiting.wait(came(n), id, body);
        for n in 0..MOST {
            let id = format!("m{n}");
            let let_go = wait(n, &id, &json!({"id": id}));
            assert!(matches!(let_go, Ok(None)), "one within the most was let go");
        }
        let unnamed = wait(MOST, "other", &json!({"id": "another"}));
        assert!(matches!(unnamed, Err(Unfit::Unnamed)), "another's id waits");
        let sized = |more: usize| {
            let empty = json!({"id": "large", "text": ""}).to_string().len();
            json!({"id": "large", "text": "x".repeat(LARGEST - empty + more)})
        };
        let large = wait(MOST, "large", &sized(1));
        assert!(matches!(large, Err(Unfit::TooLarge)), "one too large waits");
        let one_more = json!({"id": "one-more"});
        let let_go = wait(MOST, "one-more", &one_more);
        let let_go = let_go.ok().flatten().map(|(_, id, _)| id);
        assert_eq!(let_go.as_deref(), Some("m0"), "the oldest goes for it");
        let again = wait(MOST + 1, "one-more", &one_more);
        assert!(matches!(again, Ok(None)), "one said again let one go");
        // Our round on #822 (F34): said again with words that may not
        // wait, it is still the one that waits, not one refused.
        let again = wait(MOST + 1, "one-more", &json!({"id": "another"}));
        assert!(matches!(again, Ok(None)), "one said again was judged anew");
        let largest = wait(MOST + 2, "large", &sized(0));
        let let_go = largest.ok().flatten().map(|(_, id, _)| id);
        assert_eq!(let_go.as_deref(), Some("m1"), "the largest that may waits");
        let held = waiting.take();
        assert_eq!(held.len(), MOST);
        assert_eq!(held.last().map(|(_, id, _)| id.as_str()), Some("large"));
        assert!(waiting.is_empty(), "what is taken waits no more");
    }

    // A worker may say an id again as it waits: the one that waits
    // keeps its time, its place and its words, so a worker can neither
    // make one wait longer nor change what waits. And one held with an
    // earlier time, as one judged again is, goes before those after it.
    #[test]
    fn one_held_again_keeps_its_time_and_its_place() {
        let began = Instant::now();
        let later = began + Duration::from_secs(1);
        let mut waiting = Waiting::default();
        waiting.hold(later, "second".to_owned(), json!({}));
        waiting.hold(began, "first".to_owned(), json!({"said": "first"}));
        waiting.hold(later, "first".to_owned(), json!({"said": "again"}));
        let held = waiting.take();
        let ids: Vec<&str> = held.iter().map(|(_, id, _)| id.as_str()).collect();
        assert_eq!(ids, ["first", "second"]);
        assert_eq!(held[0].0, began, "it kept the time it first came");
        assert_eq!(held[0].2, json!({"said": "first"}), "and its words");
    }

    #[test]
    fn a_message_waits_only_so_long() {
        let came = Instant::now();
        assert!(waits_on(came, came));
        assert!(waits_on(came, came + WAITS_FOR - Duration::from_millis(1)));
        assert!(!waits_on(came, came + WAITS_FOR));
    }
}
