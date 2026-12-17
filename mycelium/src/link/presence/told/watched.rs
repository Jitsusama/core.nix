//! The sessions a worker's viewers show, as the end that tells them
//! hears it.
//!
//! A worker reads no status line of another machine's session: the
//! line moves as a session's step does, and nothing on a worker
//! acted on it ([`interest::LAUNCHER`]). A viewer there shows such a
//! session all the same, and drew a bar of its own for it. So a
//! worker's end names the sessions its viewers show now, whole each
//! time ([`Frame::Watched`]), and the end that tells them keeps the
//! status line of each in what the worker reads whole, and reads it
//! for the pace, while it is named.
//!
//! A worker says what it likes, so the frame is bounded
//! ([`WATCHED_MOST`]) and one past the bound is dropped whole, and
//! a name longer than a session's id runs ([`NAME_LONGEST`]) is
//! left out. What it names opens nothing: only a session that goes
//! whole to the worker gains its status line, and one that goes as
//! who it is alone, or as a stub, goes as it did. The names are
//! held as said and matched against this machine's sessions alone;
//! none is written, sent on or said in the log.
//!
//! A machine beside this one is told so too: it reads whole what
//! works with a session of its own, as a worker does, and a viewer
//! there shows such a session over the two machines' own link.
//!
//! An end that is no worker may name them as well. It reads every
//! status line as said, so naming adds none; what it names is what
//! the pace of a session nobody is joined to goes by
//! ([`crate::link::paced`]): one named keeps the pace, and one left
//! unnamed by an end that says its view waits as to a worker.
//!
//! [`Frame::Watched`]: crate::link::Frame::Watched
//! [`interest::LAUNCHER`]: super::interest::LAUNCHER

use std::collections::BTreeSet;
use std::io;

use tokio::io::AsyncWrite;

use crate::link::End;
use crate::link::tally::Counted;
use crate::store::Store;

/// The most sessions this end takes as shown in one frame, which
/// its hello says (`watched_most`). A launcher draws fifty rows of
/// a place and the cell that is open, so this many hold what one
/// viewer shows of one machine; what an end holds of it is that
/// many names a link, and what it sends a worker for a set that
/// stands is a status line a name a pace. A set that moves costs
/// more: each session newly named goes as its own pace allows, so
/// an end that turns its set over is sent a presence a name. An
/// end drops a longer frame whole. One whose hello says no number
/// takes eight, as every end did before any said one, and is named
/// nothing ([`super::shown`]).
pub(in crate::link) const WATCHED_MOST: usize = 64;

/// The longest name of a frame that is held, in bytes; a session's
/// id is 36. A longer one is taken as naming no session and left
/// out, the rest of its frame standing, though it counts toward
/// [`WATCHED_MOST`]: held, it would cost its length twice for the
/// link's life, whatever it named.
const NAME_LONGEST: usize = 128;

/// Whether a link's log was told that the other end named more
/// sessions as shown than a worker says. An end that names too many
/// does so at each change of what its viewers show, so the log says
/// it once a link.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::link) enum PastMost {
    /// Nothing was said of it.
    #[default]
    Unsaid,
    /// The log said it.
    Said,
}

impl<S: Store> End<S> {
    /// Takes `sessions` as those the other end's viewers show, in
    /// place of all it named before, and has what it tells judged
    /// again at once, so each whose naming moved goes as its pace
    /// allows: one named now with its status line, one named no
    /// more without it. A name past [`NAME_LONGEST`] is left out.
    /// A frame naming more than [`WATCHED_MOST`], such names
    /// counted, is dropped whole, what was named before it stands,
    /// and the log says so once a link. The pacing is told first
    /// whether the frame is one taken, so that what this end's
    /// viewers show is known ([`Pacing::says_its_view`]).
    ///
    /// [`Pacing::says_its_view`]: crate::link::paced::Pacing::says_its_view
    pub(in crate::link) async fn hear_watched(
        &mut self,
        sessions: Vec<String>,
        writing: &mut Counted<impl AsyncWrite + Unpin>,
    ) -> io::Result<()> {
        self.pacing.says_its_view(sessions.len() <= WATCHED_MOST);
        if sessions.len() > WATCHED_MOST {
            if std::mem::replace(&mut self.watched_past_most, PastMost::Said) == PastMost::Unsaid {
                said!(
                    "{other} said it shows {} of {here}'s sessions, and this end takes \
                     {WATCHED_MOST} at most, as its hello says: the frame is dropped whole and \
                     what {other} named before stands, so a viewer on {other} draws its own bar \
                     for each session it is told without a footer. It mends itself once \
                     {other}'s viewers show {WATCHED_MOST} of {here}'s sessions or fewer.",
                    sessions.len(),
                    here = self.here,
                    other = self.other
                );
            }
            return Ok(());
        }
        let named: BTreeSet<String> = (sessions.into_iter())
            .filter(|name| name.len() <= NAME_LONGEST)
            .collect();
        let moved = self.cuts.watches(named.clone());
        if moved.is_empty() {
            return Ok(());
        }
        for session in &moved {
            self.pacing.watches(session, named.contains(session));
        }
        // Each is judged again whatever stood: what is read of one
        // whose naming moved is no word of its own presence.
        self.judging.anew = None;
        self.send_presence(writing).await
    }
}
