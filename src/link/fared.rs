//! How each line fared on a link whose end runs apart from its node,
//! said to that node.
//!
//! On a machine another dialled, its end of that link runs in a
//! process of its own, as SSH starts it, and its node can read
//! nothing it notes of its far end. So the node took such a link as
//! one it can't see and told nobody of any line that might have left
//! over it: a session there never heard that its line was held back.
//! The end says to its node, over the node's socket, how each line
//! it judged fared ([`Fare`]): sent, there already, or held back.
//! The node takes the link as one of its own for a line on that
//! word alone, and reads nothing from a line the end said nothing
//! of.
//!
//! A word goes in a task of its own, one at a time, so a node slow
//! to answer holds back none of the link's frames: what is judged
//! meanwhile gathers, and goes in the next. A word the node doesn't
//! take is lost, and with it only what it said, of which the node
//! then tells nobody, as before; the next waits [`SAID_AGAIN_AFTER`].
//! An end with nothing to say still says so each [`SAID_EVERY`], so
//! its node knows it stands, and says again then of each line it
//! still holds back, since the node counts a word only that long.
//!
//! While its node takes its word an end keeps no mark that it stands
//! apart ([`Store::mark_apart`]), since the node reads the word in
//! the mark's place. It marks as it begins, whenever a word isn't
//! taken, and as it leaves, when its last may not have been heard;
//! once a word is taken it puts back the mark it found, if the mark
//! is still its own. The log says once each way its node takes no
//! word, and once that it takes them again.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::PathBuf;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::started::{ANSWERED_WITHIN, Unasked};
use crate::store::{self, Store};
use crate::wire::{self, Fare, Reply, Request, Response};

/// How long an end with nothing new to say waits before it says so,
/// and before it says again of a line it still holds back.
const SAID_EVERY: Duration = super::KEEP_EVERY;

/// How long after a word its node didn't take an end waits before
/// its next, so a node that answers nothing is asked no oftener.
const SAID_AGAIN_AFTER: Duration = Duration::from_secs(10);

/// The most lines one word names; the rest go in the next.
const WORD_MOST: usize = 512;

/// The most lines that wait to be said, and the most held back whose
/// last saying is kept. Past them the oldest goes unsaid, which its
/// node tells nobody of.
const WAITING_MOST: usize = 4096;

/// What the node answered a word: that it took it, or why not.
pub(super) type Answer = Result<(), Unasked>;

/// What an end apart from its node has to say to it of how its
/// lines fared with `machine`, and what it last heard back.
#[derive(Debug)]
pub(super) struct Fared {
    /// The node's socket.
    node: PathBuf,
    /// The link's far end.
    machine: String,
    /// How each line not yet said fared, by its id, the oldest
    /// first as their ids open with when they were sent.
    waiting: BTreeMap<String, Fare>,
    /// When each line held back was last put among those waiting.
    held: BTreeMap<String, Instant>,
    /// Whether a word is out, so no second one goes while it is.
    saying: bool,
    /// Whether the node took the last word answered.
    taken: bool,
    /// When the last word went.
    said: Option<Instant>,
    /// When the next may go, after one the node didn't take.
    again: Option<Instant>,
    /// Why the node took no word since it last took one, each kind
    /// told once.
    told: BTreeSet<Unasked>,
    /// The mark this end made that it stands apart, and the one it
    /// found as it made it.
    marked: Option<(i64, Option<i64>)>,
    /// Where each word's answer goes, for the link's loop.
    answers: mpsc::UnboundedSender<Answer>,
}

/// Which of two words of one line says more: one sent is never
/// taken back, and one the far end holds is held back no more.
const fn weight(fare: Fare) -> u8 {
    match fare {
        Fare::Held => 0,
        Fare::There => 1,
        Fare::Sent => 2,
    }
}

impl Fared {
    /// Nothing to say yet to the node on `node` of the link with
    /// `machine`, and where the answers to its words come out.
    pub(super) fn new(node: PathBuf, machine: String) -> (Self, mpsc::UnboundedReceiver<Answer>) {
        let (answers, answered) = mpsc::unbounded_channel();
        let fared = Self {
            node,
            machine,
            waiting: BTreeMap::new(),
            held: BTreeMap::new(),
            saying: false,
            taken: false,
            said: None,
            again: None,
            told: BTreeSet::new(),
            marked: None,
            answers,
        };
        (fared, answered)
    }

    /// Notes how the line `id` fared, to go with the next word,
    /// unless its id says it was sent longer ago than a node notes
    /// of ([`store::NOTED_WITHIN`]) from `wall`, as a catch-up's
    /// are, or it is said as held back within half [`SAID_EVERY`].
    pub(super) fn note(&mut self, id: &str, fare: Fare, wall: i64) {
        let now = Instant::now();
        let near = |sent: i64| sent.abs_diff(wall) <= store::NOTED_WITHIN.unsigned_abs();
        if !store::folders::sent_at(id).is_some_and(near) {
            return;
        }
        if fare == Fare::Held {
            let lately = |said: &Instant| now.duration_since(*said) < SAID_EVERY / 2;
            if self.held.get(id).is_some_and(lately) {
                return;
            }
            if self.held.len() >= WAITING_MOST {
                self.held.pop_first();
            }
            self.held.insert(id.to_owned(), now);
        } else {
            self.held.remove(id);
        }
        match self.waiting.get_mut(id) {
            Some(waits) if weight(*waits) >= weight(fare) => {}
            Some(waits) => *waits = fare,
            None => {
                if self.waiting.len() >= WAITING_MOST {
                    self.waiting.pop_first();
                }
                self.waiting.insert(id.to_owned(), fare);
            }
        }
    }

    /// Says what waits to the node, in a task of its own, unless a
    /// word is out already, one the node didn't take went within
    /// [`SAID_AGAIN_AFTER`], or nothing waits and the last went
    /// within [`SAID_EVERY`]; its answer comes out where
    /// [`Self::new`] said.
    pub(super) fn say(&mut self) {
        let now = Instant::now();
        if self.saying || self.again.is_some_and(|again| now < again) {
            return;
        }
        let lately = |said: Instant| now.duration_since(said) < SAID_EVERY;
        if self.waiting.is_empty() && self.said.is_some_and(lately) {
            return;
        }
        let mut lines = Vec::new();
        while lines.len() < WORD_MOST {
            let Some(line) = self.waiting.pop_first() else {
                break;
            };
            lines.push(line);
        }
        self.saying = true;
        self.said = Some(now);
        let node = self.node.clone();
        let word = wire::Fared {
            machine: self.machine.clone(),
            lines,
        };
        let answers = self.answers.clone();
        tokio::spawn(async move {
            // The link has ended once nothing hears this.
            let _ = answers.send(said(&node, word).await);
        });
    }

    /// Keeps what the node answered a word, at `wall`: one it took
    /// puts back the mark this end found as it marked that it stands
    /// apart, and one it didn't marks that it does, on `store`. The
    /// log says why the node took none, the first time it takes none
    /// that way since it last took one, and that it takes them again.
    pub(super) fn answered(&mut self, answer: Answer, store: &impl Store, wall: i64) {
        self.saying = false;
        self.taken = answer.is_ok();
        let machine = self.machine.clone();
        let marked = match answer {
            Ok(()) => {
                self.again = None;
                if !std::mem::take(&mut self.told).is_empty() {
                    said!(
                        "mycelium: this machine's node takes the word of how lines fare with \
                         {machine} again, so it tells of those the link holds back"
                    );
                }
                self.unmark(store)
            }
            Err(why) => {
                self.again = Some(Instant::now() + SAID_AGAIN_AFTER);
                if self.told.insert(why) {
                    said!(
                        "mycelium: this machine's node took no word of how lines fare with \
                         {machine}: {why}; it tells of none that may have left over this \
                         link until it takes one"
                    );
                }
                self.mark(store, wall)
            }
        };
        if let Err(error) = marked {
            said!(
                "mycelium: couldn't mark how the link with {machine} stands to its node: {error}"
            );
        }
    }

    /// Marks on `store`, at `wall`, that this end stands apart from
    /// its node, unless the node took its last word and it isn't
    /// `leaving`: its last word as it leaves may not be heard.
    pub(super) fn stand_apart(
        &mut self,
        store: &impl Store,
        wall: i64,
        leaving: bool,
    ) -> io::Result<()> {
        if self.taken && !leaving {
            return Ok(());
        }
        self.mark(store, wall)
    }

    /// Marks on `store`, at `wall`, that this end stands apart from
    /// its node, keeping the mark it found for [`Self::unmark`].
    fn mark(&mut self, store: &impl Store, wall: i64) -> io::Result<()> {
        let found = store.apart_until();
        let before = match self.marked {
            Some((mine, before)) if found == Some(mine) => before,
            _ => found,
        };
        store.mark_apart(wall)?;
        self.marked = Some((wall, before));
        Ok(())
    }

    /// Puts back on `store` the mark this end found as it marked
    /// that it stands apart, where the mark is still its own: one
    /// another link made since stands.
    fn unmark(&mut self, store: &impl Store) -> io::Result<()> {
        let Some((mine, before)) = self.marked.take() else {
            return Ok(());
        };
        if store.apart_until() == Some(mine) {
            store.mark_apart(before.unwrap_or(0))?;
        }
        Ok(())
    }
}

/// Says `word` to the node on `node`, and whether it took it, or
/// why not.
async fn said(node: &PathBuf, word: wire::Fared) -> Answer {
    let saying = async {
        let (reading, mut writing) = tokio::net::UnixStream::connect(node)
            .await
            .map_err(|_| Unasked::NoNode)?
            .into_split();
        let mut ask = serde_json::to_vec(&Request::Fared(word)).map_err(|_| Unasked::Failed)?;
        ask.push(b'\n');
        writing.write_all(&ask).await.map_err(|_| Unasked::NoNode)?;
        let line = BufReader::new(reading)
            .lines()
            .next_line()
            .await
            .map_err(|_| Unasked::NoNode)?
            .ok_or(Unasked::NoNode)?;
        match serde_json::from_str::<Reply>(&line) {
            Ok(Ok(Response::Noted)) => Ok(()),
            // What a node says of an ask it can't read.
            Ok(Err(why)) if why.starts_with("not a request") => Err(Unasked::Refused),
            _ => Err(Unasked::Failed),
        }
    };
    tokio::time::timeout(ANSWERED_WITHIN, saying)
        .await
        .unwrap_or(Err(Unasked::Unanswered))
}
