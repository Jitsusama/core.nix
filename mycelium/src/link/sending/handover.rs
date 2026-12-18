//! A machine's handover at one end of a link: where it stands, the
//! end's word that its machine has handed over, said to an end that
//! can release it once it has said all it holds, and what the end
//! does with the other's word of the same, which waits on the files
//! it has still to take.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tokio::io::AsyncWrite;

use crate::handover;
use crate::hold;
use crate::link::sending::share::Doing;
use crate::link::tally::Counted;
use crate::link::{End, Frame, send};
use crate::share::exchange::Exchange;
use crate::store::Store;

/// How many times an end saying it has handed over, for a machine that
/// declares it stays, is heard between each time that is said: about an
/// hour of it, as an end says so at each minute's machine.
const KEPT_SAID_EVERY: u64 = 60;

/// Where a machine's handover stands, at one end of a link.
#[derive(Debug, Default)]
pub(in crate::link) struct Handover {
    /// Whether the other end can release this end's machine, and so is
    /// told when it has handed over.
    releases: bool,
    /// When this end's machine leaves, as it last declared.
    pub(in crate::link) leaves: Option<jiff::Timestamp>,
    /// Whether work, a session or a held program, has run on this end's
    /// machine since the link came.
    pub(in crate::link) ran: bool,
    /// Whether the other end's machine has handed over, with this end
    /// holding all it said.
    pub(in crate::link) done: bool,
    /// When the other end's machine leaves, as it last declared, which
    /// its word that it has handed over is judged by.
    pub(in crate::link) other_leaves: Option<jiff::Timestamp>,
    /// How many times over this link the other end said it has handed
    /// over though its machine declares it stays, so that is said only
    /// every [`KEPT_SAID_EVERY`]th time.
    kept_heard: u64,
    /// Whether this end skipped a share of a kind it doesn't know, which
    /// may have named a file it then never heard of.
    skipped_shares: Arc<AtomicBool>,
}

impl Handover {
    /// A handover not begun, at an end whose other end can release it
    /// where `releases` says, and whose reading marks `skipped_shares`.
    pub(in crate::link) fn new(releases: bool, skipped_shares: Arc<AtomicBool>) -> Self {
        Self {
            releases,
            skipped_shares,
            ..Self::default()
        }
    }
}

impl<S: Store> End<S> {
    /// Tells an end that can release this machine that it has handed over
    /// (`handover::handed_over`), once it has, saying first all it holds
    /// of the quests it shares, and not while it holds something of
    /// them it can't say ([`Exchange::keeps_unsaid`]).
    pub(in crate::link) async fn hand_over(
        &mut self,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        if !self.handover.releases {
            return Ok(());
        }
        // The holds as they stand now, not as a reading of presence kept:
        // a held build writes no presence, so its hold moves no reading,
        // and one kept from before it would let this machine go while it
        // runs. Its sessions are matched to these same holds, so none is
        // counted twice; a hold newer than the reading counts on its own.
        let (store, holder) = (self.store.clone(), self.held.clone());
        let (reading, held) = tokio::task::spawn_blocking(move || {
            let held = holder.as_deref().map(hold::held).unwrap_or_default();
            (store.reading_away(), held)
        })
        .await
        .map_err(io::Error::other)?;
        let held_as: Vec<Option<String>> = self
            .living_in(&reading, &held)
            .into_values()
            .map(|(_, id)| id)
            .collect();
        let running = handover::running(&held_as, &held);
        self.handover.ran |= running > 0;
        let Handover { leaves, ran, .. } = self.handover;
        if !handover::handed_over(leaves, jiff::Timestamp::now(), ran, running) {
            return Ok(());
        }
        // An end this one carries no quest with has been handed nothing,
        // and would let the machine go on its word. A worker shares with
        // the end that made it whatever either declares ([`Homed`]), so
        // this keeps back only the word of a machine whose link is
        // ending to begin again, as one that served its maker as a
        // worker and then came to declare a leaving.
        if self.homed.apart() {
            if self.homed.keeps_back() {
                said!(
                    "{} isn't told this machine has handed over: no hypha is shared with it, \
                     so it has been handed nothing, and would let the machine go",
                    self.other
                );
            }
            return Ok(());
        }
        self.share(&Doing::Looking, Exchange::look, writing).await?;
        // A path this machine may not read, as a file a session made for
        // itself alone, is something it holds and hasn't said, and so is
        // all a failed look would have said: the end told it had handed
        // over would let the machine go with it. The word waits for a
        // later keep, and the exchange says why in this machine's log,
        // which the end that made it reads as its link's own lines
        // (`dial::Program`).
        if self.exchange.as_mut().is_some_and(Exchange::keeps_unsaid) {
            return Ok(());
        }
        // Said only once every share before it has gone: while some still
        // wait on the pace, a later keep says it.
        if !self.outbox.is_empty() {
            return Ok(());
        }
        send(writing, &Frame::HandedOver).await
    }

    /// Takes the other end's word that its machine has handed over, if that
    /// machine last declared it leaves ([`handover::leaving`]) and this end
    /// holds all it said: frames cross in the order they are said, so
    /// every file it holds has been heard of, and asked for if wanted.
    pub(in crate::link) fn heard_handed_over(&mut self) {
        // An older end says it has handed over for a machine kept for
        // good too, and one whose leaving went unheard may say anything,
        // so this end lets go only of a machine it heard declare one.
        let Some(leaves) = handover::leaving(self.handover.other_leaves) else {
            if self.handover.kept_heard.is_multiple_of(KEPT_SAID_EVERY) {
                let declares = self
                    .handover
                    .other_leaves
                    .map_or_else(|| "no leaving".to_owned(), |at| format!("it stays ({at})"));
                said!(
                    "{} says it has handed over, but it declares {declares}, so it isn't let go: \
                     an older node hands over a machine kept for good too, and it stays held \
                     until its maker declares a leaving",
                    self.other
                );
            }
            self.handover.kept_heard += 1;
            return;
        };
        self.handover.kept_heard = 0;
        // Frames cross in the order they are said only to an end that
        // hears them: one that carries no quest with the other let go of
        // all it said it holds, and a worker beside it heard of a
        // carry's handover alone, so its word proves nothing here.
        if self.homed.hands_nothing() {
            if self.homed.unheard_said() {
                said!(
                    "{} says it has handed over, but no hypha is shared with it, so nothing it \
                     holds was heard and it isn't let go",
                    self.other
                );
            }
            return;
        }
        let (lacking, quests) = self
            .exchange
            .as_mut()
            .map_or((0, Vec::new()), Exchange::waiting_on);
        if self.handover.skipped_shares.load(Ordering::Relaxed) {
            said!(
                "{} has handed over, but sent shares of a kind this node can't read, so it can't \
                 tell its files all reached this machine; update this node to read them",
                self.other
            );
        } else if lacking == 0 {
            said!(
                "{} has handed over: it declares it leaves at {leaves}, and no work runs there \
                 now after some ran or its handover began",
                self.other
            );
            self.handover.done = true;
        } else {
            said!(
                "{} has handed over, but {lacking} of its files aren't taken here yet, of {}",
                self.other,
                quests.join(", ")
            );
        }
    }
}
