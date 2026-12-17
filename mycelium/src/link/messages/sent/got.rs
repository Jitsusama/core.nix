//! A worker's word of the lines it holds, and the copies the
//! machine that made it holds back for that word.
//!
//! Workers that link each other carry a line between them by their
//! own link, and the machine that made them, which keeps every
//! worker's lines, sent each a copy of what it already held: the
//! copy crossed whole and was kept once. The worker that says a
//! line names the machines it sends it to itself
//! ([`End::path_of`]), and the end that keeps the line notes each
//! as a far end it was sent to (`End::note_path`). This end's own
//! link to a machine so named holds its copy back
//! ([`End::awaits_its_got`]) until that machine says it got the
//! line ([`Frame::Got`]), and sends it where a minute passes with
//! no such word, so a line a worker's link never carried still
//! arrives. A copy is owed, never dropped.
//!
//! [`End::path_of`]: crate::link::End::path_of
//! [`Frame::Got`]: crate::link::Frame::Got

use crate::link::messages::sent::held_back::MOST_WAITING;
use crate::link::tally::Counted;
use crate::link::{End, Frame, Here, send};
use crate::store::Store;
use std::collections::HashMap;
use std::io;
use std::time::Duration;
use tokio::io::AsyncWrite;
use tokio::time::Instant;

/// The most ids a `Got` names: one of more is dropped whole.
pub(in crate::link) const GOT_MOST: usize = 512;

/// The longest id taken of a `Got`, in bytes, as long as a file's
/// name may be.
const GOT_ID_MOST: usize = 255;

/// How long a copy waits for the far end's word that it got the
/// line: the first minute's catch-up that finds it waited this long
/// judges it again and sends it, so one goes between one minute and
/// two late where the worker's own link never carried it.
const AWAITED_FOR: Duration = Duration::from_secs(60);

/// The copies a link holds back for the far end's word that it got
/// each, never more than [`MOST_WAITING`]: one that comes past that
/// is sent at once. Nothing of them is kept past the link: the
/// link after sends what the far end's `Have` leaves out.
#[derive(Debug, Default)]
pub(in crate::link) struct Awaited {
    /// When each began to wait, and whether a catch-up took it up
    /// as one that waited its minute ([`Self::due`]).
    since: HashMap<String, (Instant, bool)>,
    /// Whether the log was told of a `Got` that named too many.
    past_most: bool,
}

impl Awaited {
    /// Whether the copy of `id` waits still: it does from when it is
    /// first asked of until [`AWAITED_FOR`] is over, and is asked of
    /// no more once it doesn't.
    fn waits(&mut self, id: &str) -> bool {
        if let Some((since, _)) = self.since.get(id) {
            let waits = since.elapsed() < AWAITED_FOR;
            if !waits {
                self.since.remove(id);
            }
            return waits;
        }
        if self.since.len() >= MOST_WAITING {
            return false;
        }
        self.since.insert(id.to_owned(), (Instant::now(), false));
        true
    }

    /// The copies that have waited [`AWAITED_FOR`], for a catch-up
    /// to judge again whatever its reach: a line stamped before the
    /// link's reach is read by no catch-up otherwise. One a
    /// catch-up took up before and didn't send, as a line the other
    /// end can use no longer, which is held back as any is, waits
    /// here no more.
    pub(super) fn due(&mut self) -> Vec<String> {
        self.since.retain(|_, (_, taken_up)| !*taken_up);
        let mut due = Vec::new();
        for (id, (since, taken_up)) in &mut self.since {
            if since.elapsed() >= AWAITED_FOR {
                *taken_up = true;
                due.push(id.clone());
            }
        }
        due
    }

    /// Has the copy of `id` wait no more.
    pub(super) fn let_go(&mut self, id: &str) {
        self.since.remove(id);
    }
}

/// Says over `writing` that this machine got the lines `ids`,
/// [`GOT_MOST`] a frame, and nothing where there are none.
pub(super) async fn say_got(
    ids: &[String],
    writing: &mut Counted<impl AsyncWrite + Unpin>,
) -> io::Result<()> {
    for ids in ids.chunks(GOT_MOST) {
        send(writing, &Frame::Got { ids: ids.to_vec() }).await?;
    }
    Ok(())
}

impl<S: Store> End<S> {
    /// Whether this end holds back its copy of the line `id`, which
    /// it would send now, for the other end's word that it got it:
    /// the other end is a worker this machine reached that says it
    /// tells what it got, and a worker that links it named it as
    /// where the line goes, which the store holds as a far end the
    /// line was sent to while this link has sent it nothing. Only
    /// past this link's first catch-up: until then such a note may
    /// be of a link before this one, whose send may never have
    /// arrived, so what the other end's `Have` leaves out goes at
    /// once.
    pub(super) fn awaits_its_got(&mut self, id: &str) -> bool {
        if !(self.worker && self.said.got && self.hearing.caught_up.is_some()) {
            return false;
        }
        let sent_there = |(machine, sent): &(String, bool)| *sent && *machine == self.other;
        let named = self.store.far_has(id);
        named.is_some_and(|ends| ends.iter().any(sent_there)) && self.held_back.awaited.waits(id)
    }

    /// Whether this end says which lines it got by other links: its
    /// machine declares itself a worker, the other end is none to
    /// it and says it takes the word, and this link's first
    /// catch-up is over, since its `Have` named what it held before.
    pub(super) const fn says_got(&self) -> bool {
        self.said.got
            && matches!(self.homed.here, Here::Worker)
            && !self.sends_to_a_worker()
            && self.hearing.caught_up.is_some()
    }

    /// Takes the other end's word that it got the lines `ids`: each
    /// is noted as one it holds, so this link sends it no copy and
    /// holds none back for it. Only a worker this machine reached
    /// is heard, and its word is bounded, since a worker says what
    /// it likes: an id longer than [`GOT_ID_MOST`] bytes is passed
    /// over, and a frame of more than [`GOT_MOST`] is dropped whole,
    /// which the log says once a link. The word proves nothing of
    /// what a line says, and a worker that names a line it lacks
    /// keeps that line from itself and from nobody else. What is
    /// noted is forgotten as all a link notes is
    /// ([`FarHas::forget`]).
    ///
    /// [`FarHas::forget`]: crate::link::messages::sent::far_has::FarHas::forget
    pub(in crate::link) fn hear_got(&mut self, ids: Vec<String>) {
        if !self.worker {
            return;
        }
        if ids.len() > GOT_MOST {
            if !std::mem::replace(&mut self.held_back.awaited.past_most, true) {
                said!(
                    "{other} said it got {} lines in one frame, and a worker names {GOT_MOST} \
                     at most: the frame is dropped whole, so {here} sends {other} its own copy \
                     of each a minute on. A node of this build names no more, so what mends it \
                     is {other}'s node taking such a build.",
                    ids.len(),
                    here = self.here,
                    other = self.other
                );
            }
            return;
        }
        for id in ids {
            if id.len() <= GOT_ID_MOST {
                self.held_back.let_go(&id);
                self.has.insert(id);
            }
        }
    }
}
