//! A fed run's input as it crosses a link, a piece at a time. The
//! end that runs it says when it takes a piece ([`Frame::FeedTaken`]),
//! first once its node has answered the run as running and again as
//! each piece is written to that node; the asking end says a piece
//! ([`Frame::Feed`]) only against that word. So of an end that says
//! it only as its node takes a piece, one piece at most is on its
//! way, a keep or a steer crosses between any two, and a run the far
//! node refused was sent none of its input; a word said sooner is
//! paid as any other, since nothing here tells which it is. A piece that
//! comes out of turn stops its run, and so does a word that doesn't
//! come: the asking end waits [`SILENT_AFTER`] for each, on a link
//! that stands, and then stops the run and says why as its end.
//!
//! [`SILENT_AFTER`]: crate::link::SILENT_AFTER
//! [`Frame::Feed`]: crate::link::Frame::Feed
//! [`Frame::FeedTaken`]: crate::link::Frame::FeedTaken

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use tokio::sync::mpsc;

use crate::link::asks::running::Runs;
use crate::link::runs::RunSaid;
use crate::link::{End, SILENT_AFTER};
use crate::run::fed::{Feed, Pieces};
use crate::store::Store;
use crate::wire::Ran;

impl Runs {
    /// The other end takes one more piece of the input of the run
    /// asked of it as `ask`. One said again while its asker's piece
    /// is still awaited lets no piece more go, one read after that
    /// piece went lets the next go, and one for a run that ended or
    /// was let go lets none.
    pub(in crate::link) fn feed_taken(&self, ask: u64) {
        if let Some(turn) = self.feeding.get(&ask) {
            let _ = turn.try_send(());
        }
    }

    /// This end said it takes one more piece of the input of the
    /// fed run asked of this machine as `ask`, where that still
    /// runs.
    pub(in crate::link) fn takes_a_feed(&mut self, ask: u64) {
        if let Some(fed) = (self.here.get_mut(&ask)).and_then(|running| running.fed.as_mut()) {
            fed.took();
        }
    }
}

impl<S: Store> End<S> {
    /// Feeds the run asked of the other machine as `ask` its
    /// `pieces` as that end takes them ([`feeding`]), until they
    /// end, the run does or it is let go. Where that end's word
    /// doesn't come in time the link's loop is told, and stops the
    /// run ([`Self::unfed`]).
    pub(in crate::link) fn feeds(&mut self, ask: u64, pieces: Pieces) {
        let (turn, turns) = mpsc::channel(1);
        self.runs.feeding.insert(ask, turn);
        let (saying, waited) = (self.runs.saying.clone(), self.runs.saying.clone());
        // The link outlives what it carries, or nobody needs this.
        let says = move |feed| saying.send(RunSaid::Feed(ask, feed)).is_ok();
        tokio::spawn(async move {
            if let Ended::Unasked { sent } = feeding(pieces, turns, says).await {
                let _ = waited.send(RunSaid::Unfed(ask, sent));
            }
        });
    }

    /// Stops the run asked of the other machine as `ask`, whose
    /// input that end said no word that it takes for
    /// [`SILENT_AFTER`], `sent` saying whether a piece of it went:
    /// its asker hears why as the run's end. Answers whether the
    /// run still stood, so the other end is told to let it go; one
    /// that ended or was let go meanwhile has nothing to stop.
    pub(in crate::link) fn unfed(&mut self, ask: u64, sent: bool) -> bool {
        let stood = self.runs.asked.contains_key(&ask);
        if stood {
            let why = crate::run::fed::untaken(&self.other, sent);
            self.runs.ran(ask, Ran::Failed(why));
        }
        stood
    }

    /// Takes `piece`, a piece of the input of the run the other end
    /// asked of this machine as `ask`, for this machine's node,
    /// without waiting on it. One for a run that isn't fed, or
    /// that ended or was let go, is dropped; one out of turn stops
    /// its run, which says why as its end.
    pub(in crate::link) fn fed_here(&mut self, ask: u64, piece: Feed) {
        let taking = (self.runs.here.get_mut(&ask)).and_then(|running| running.fed.as_mut());
        let Some(Err(why)) = taking.map(|taking| taking.hear(piece)) else {
            return;
        };
        // Dropping it stops it.
        self.runs.here.remove(&ask);
        // The link outlives this call, so its loop is there to send it.
        let _ = self.runs.saying.send(RunSaid::Ran(ask, Ran::Failed(why)));
    }
}

/// How the feeding of a run's input ended.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::link) enum Ended {
    /// Its input ended, its run ended or was let go, or nobody hears
    /// what it says.
    Out,
    /// The end that takes it said no word that it takes a piece for
    /// [`SILENT_AFTER`]; `sent` says whether a piece went before.
    Unasked {
        /// Whether a piece of the input was said before the wait.
        sent: bool,
    },
}

/// Says each of `pieces`, and then their end, through `says` as the
/// input of a run asked of another machine, one each time `turns`
/// says the end that takes it takes one, the first too, until
/// `says` answers that nobody hears. A word of `turns` that comes
/// while this waits on its asker's piece lets no piece more go. One
/// that comes after that piece was said lets the next go, whether
/// or not the other end had taken the piece: a word names no piece,
/// so one said twice then reads as the next turn. Once `turns` ends,
/// its run having ended or been let go or its link dropped, this
/// ends too, though its asker says no piece more, and so lets go
/// where the input came. Input that stops short of its end says
/// nothing more: its asker has let the run go, which stops it there
/// unfed an end. A link this machine dialled and the node's end of
/// one the other machine dialled feed a run alike by it.
///
/// Each wait for a word of `turns`, the first from when this begins
/// and each after from when a piece was said, ends in
/// [`SILENT_AFTER`]: a link whose end is gone says so itself within
/// that time, so one that stands and says no word for as long holds
/// a run that nothing else would end. The wait for its asker's
/// piece has no clock, since input comes as its asker has it.
pub(in crate::link) async fn feeding(
    mut pieces: Pieces,
    mut turns: mpsc::Receiver<()>,
    says: impl Fn(Feed) -> bool + Send,
) -> Ended {
    let mut sent = false;
    loop {
        match tokio::time::timeout(SILENT_AFTER, turns.recv()).await {
            Ok(Some(())) => {}
            Ok(None) => return Ended::Out,
            Err(_) => return Ended::Unasked { sent },
        }
        let piece = loop {
            tokio::select! {
                biased;
                // A word said again buys nothing; none left ends it.
                turn = turns.recv() => if turn.is_none() {
                    return Ended::Out;
                },
                piece = pieces.recv() => break piece,
            }
        };
        let Some(piece) = piece else {
            return Ended::Out;
        };
        let feed = piece.map_or(Feed::End, |bytes| Feed::Piece(STANDARD.encode(bytes)));
        let ends = feed == Feed::End;
        if !says(feed) || ends {
            return Ended::Out;
        }
        sent = true;
    }
}
