//! What a holder says, as the machine's journal takes it: each an
//! entry of its own, or a line on the holder's standard error where
//! the journal won't take it.

use super::{Ended, Journal, StartFailed, SystemJournal, TooOften, said_instead};

impl Journal for SystemJournal {
    fn ended(&self, ended: &Ended) {
        if self.send(&ended.entry()).is_err() {
            // Nothing is left to say it to when even standard error is
            // gone. Said in one write, as the holder's own lines are
            // (holder.rs's logs), so another holder's can't split it.
            crate::lines::tell(said_instead(ended).trim_end_matches('\n'));
        }
    }

    fn too_often(&self, parked: &TooOften) {
        if self.send(&parked.entry()).is_err() {
            // As with an end, standard error is all that's left.
            said!("mycelium: {}", parked.line());
        }
    }

    fn start_failed(&self, failed: &StartFailed) {
        if self.send(&failed.entry()).is_err() {
            // As with an end, standard error is all that's left; the
            // line's words are escaped as the entry's are.
            said!("mycelium: {}", failed.line());
        }
    }
}
