//! What an end that runs apart from its node asks and says of it
//! for the key that a message's sender was proved.
//!
//! A node keeps which lines it proved in its memory alone
//! ([`crate::store::leaves`]), and the end of a link another
//! machine dialled is a process of its own, as SSH starts it, whose
//! store holds none of that memory. Every link has one such end.
//! By its own memory it strikes the key from each line it sends
//! for its node, and its node strikes the key from each line it
//! keeps, which reads a line proved where it was said as one
//! nobody proved on every other machine.
//!
//! So such an end asks its node, over the node's socket, whether
//! it keeps a line as proved before it sends the key
//! ([`End::as_its_node_proved`]), and says to its node that it
//! took a line as proved before it keeps one
//! ([`End::its_node_takes`]). It waits for the answer, as long as
//! an ask of who started a session waits
//! ([`crate::link::started::ANSWERED_WITHIN`]), and a link hears
//! nothing else meanwhile. Where its node refuses the word, can't
//! read it, as a node older than the word can't, or doesn't answer,
//! the line crosses, and is kept, as one nobody proved. A node
//! that took a word and answered nothing is said no other for
//! [`QUIET_FOR`], so a node that is stuck costs a link one wait
//! and not one a line.
//!
//! A yes is kept in this end's own memory, so a line sent again
//! asks nothing. That memory outlives a node that stops, so an end
//! apart may hand on the key of a line its node proved before that
//! node last started.

use std::collections::BTreeSet;
use std::time::Duration;

use serde_json::Value;
use tokio::time::Instant;

use crate::link::started::{Unasked, answered};
use crate::link::{End, Housed};
use crate::store::Store;
use crate::store::leaves::{FROM_PROVED, said_in};
use crate::wire::{self, Request, Response};

/// How long an end says no word of a line's proof to a node that
/// took one and answered nothing.
const QUIET_FOR: Duration = Duration::from_secs(60);

/// What an end apart from its node keeps of how that node answers
/// its words of the lines proved.
#[derive(Debug, Default)]
pub(in crate::link) struct Proofs {
    /// Until when no word is said to a node that answered none.
    quiet_until: Option<Instant>,
    /// Why the node took no word since it last took one, each kind
    /// told once.
    told: BTreeSet<Unasked>,
}

impl Proofs {
    /// Whether a word may be said to the node at `now`: it answered
    /// the last, or [`QUIET_FOR`] has passed since it didn't.
    fn says_at(&self, now: Instant) -> bool {
        self.quiet_until.is_none_or(|until| now >= until)
    }

    /// Keeps at `now` that the node took no word, and `why`, and
    /// says whether that is the first time it took none that way
    /// since it last took one.
    fn untaken(&mut self, why: Unasked, now: Instant) -> bool {
        if why == Unasked::Unanswered {
            self.quiet_until = Some(now + QUIET_FOR);
        }
        self.told.insert(why)
    }

    /// Keeps that the node answered a word.
    fn taken(&mut self) {
        self.quiet_until = None;
        self.told.clear();
    }
}

impl<S: Store> End<S> {
    /// `body`, the message read by the id `id`, as this end sends
    /// it: saying its sender was proved only where this machine's
    /// node keeps that it was
    /// ([`crate::store::leaves::Marks::as_proved`]). An end apart
    /// from its node holds none of what that node proved, so of a
    /// line whose file says the key, and which its own memory
    /// lacks, it asks the node first, and keeps a yes as a link
    /// keeps a line it took so.
    pub(in crate::link) async fn as_its_node_proved(&mut self, id: &str, body: Value) -> Value {
        let apart = self.housed == Housed::ApartFromItsNode;
        if apart && body.get(FROM_PROVED) == Some(&Value::Bool(true)) {
            let words = said_in(&body);
            if !self.store.marks().keeps(id, &words) && self.its_node_keeps(id, &words).await {
                self.store.marks().took(id, &words);
            }
        }
        self.store.marks().as_proved(id, body)
    }

    /// Whether this machine's node, which this end runs apart from,
    /// answers that it keeps the line `id` as proved in `words`.
    async fn its_node_keeps(&mut self, id: &str, words: &str) -> bool {
        let lines = vec![(id.to_owned(), words.to_owned())];
        let ask = Request::Proved(wire::Proved { lines });
        let kept = |answer| match answer {
            Response::Proved(kept) => Some(kept),
            _ => None,
        };
        let kept = self.of_its_node(&ask, kept).await;
        kept.is_some_and(|kept| kept.iter().any(|kept| kept == id))
    }

    /// Whether this machine's node keeps, with this end, that the
    /// message `id` the other end sent in `body` says its sender
    /// was proved: so where this end runs in its node, whose memory
    /// is its own, and where the line says no such key. An end
    /// apart says to its node that it took the line so, before the
    /// line is kept, and only that node's yes has the key kept: a
    /// file that says a key its node holds no word of is read by
    /// that node as a line nobody proved.
    pub(super) async fn its_node_takes(&mut self, id: &str, body: &Value) -> bool {
        if self.housed != Housed::ApartFromItsNode
            || body.get(FROM_PROVED) != Some(&Value::Bool(true))
        {
            return true;
        }
        let lines = vec![(id.to_owned(), said_in(body))];
        let machine = self.other.clone();
        let word = Request::TookProved(wire::TookProved { machine, lines });
        let noted = |answer| matches!(answer, Response::Noted).then_some(());
        self.of_its_node(&word, noted).await.is_some()
    }

    /// What this machine's node answers `word`, of the lines
    /// proved, as `read` takes it from an answer, where this end
    /// runs apart from that node and may say a word to it now
    /// ([`Proofs::says_at`]); none where it doesn't, or the node
    /// took no such word, which the log says once each way until
    /// it takes one.
    async fn of_its_node<T>(
        &mut self,
        word: &Request,
        read: impl FnOnce(Response) -> Option<T>,
    ) -> Option<T> {
        if self.housed != Housed::ApartFromItsNode || !self.proofs.says_at(Instant::now()) {
            return None;
        }
        let node = self.node.clone()?;
        match answered(&node, word, read).await {
            Ok(answer) => {
                self.proofs.taken();
                Some(answer)
            }
            Err(why) => {
                if self.proofs.untaken(why, Instant::now()) {
                    said!(
                        "mycelium: this machine's node took no word of the lines proved that \
                         cross its link with {}: {why}; each crosses, and is kept here, as a \
                         line nobody proved until it takes one",
                        self.other
                    );
                }
                None
            }
        }
    }
}
