//! What this end hears of the other end's node being away, and of
//! its answering again: nothing it acts on. An end is owed
//! [`Frame::Away`] and [`Frame::Back`] only where its hello says
//! `away`, and this end's says it reads neither. One that comes
//! all the same is let go, the sessions it names standing as they
//! stood, and the log says so once a link. Over a link with the
//! machine that keeps copies neither comes this far: it is let go
//! ahead of this as every kind that doesn't cross there is, by that
//! link's own line (`lets_go_of_copies`).

use crate::link::tally::kind;
use crate::link::{End, Frame};
use crate::store::Store;

/// Whether a link's log was told that the other end sent word of
/// its node away or back, which this end's hello said it doesn't
/// read. An end at fault so says it as often as its node goes and
/// comes, so the log says it once a link.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::link) enum Unowed {
    /// Nothing was said of it.
    #[default]
    Unsaid,
    /// The log said it.
    Said,
}

impl<S: Store> End<S> {
    /// Lets go `frame`, the other end's word that its node is away
    /// or answers again, which this end's hello said it doesn't
    /// read, and says so in the log once a link, by what the kind
    /// it heard first says.
    pub(in crate::link) fn hear_unowed(&mut self, frame: &Frame) {
        if std::mem::replace(&mut self.unowed, Unowed::Said) == Unowed::Said {
            return;
        }
        let says = match frame {
            Frame::Back { .. } => "answers it again",
            _ => "answers it no more",
        };
        said!(
            "{other} sent a frame {kind}, which says its node {says}, and {here}'s hello \
             said it reads no such frame: this one is let go, as is each Away or Back \
             after it, and no session of {other}'s is held out of reach for it. What \
             mends it is {other}'s end taking a build that sends neither to an end whose \
             hello says no `away`, which is for whoever keeps {other} to bring about.",
            kind = kind(frame),
            here = self.here,
            other = self.other
        );
    }
}
