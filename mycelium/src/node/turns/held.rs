//! A turn's end as the hold that asked it ends.
//!
//! The turns are looked at as a holder asks one or waits on one,
//! and by nothing else. Where no holder did, a turn its hold had
//! ended under stood for as long as that lasted, and whoever
//! answers by the turns took its session for one coming back: it
//! read as parked asked by its id, and as no end to the record of
//! every end, with nothing left to bring it back.
//!
//! The holder that asks a turn resumes the turn's session, and its
//! record says so in its command. The node judges its sessions over
//! a fresh listing of what is held each time that changes
//! ([`crate::node::judged_apart`]), a hold's end among the changes.
//! So each such judgement marks the turns whose session a listed
//! hold resumes, and a running turn so marked that no listed hold
//! resumes any more is over: the hold it was seen in has ended, or
//! runs another session. No clock is read for it, and nothing is
//! listed that the judgement had not listed already.
//!
//! A turn no judgement has seen in a hold is left as it was, to end
//! at a look: its holder may not have written its record yet. So is
//! every turn where what is held can't be read, since each hold
//! would read as gone. A turn that waits is marked and never ended
//! here: its holder holds the connection it asked on, and leaves
//! the queue as that closes.

use super::Turns;
use crate::hold::{self, turn::resumes};
use crate::node::Shared;
use crate::store::Store;

impl Turns {
    /// Takes in `held`, the holds that live here as a judgement
    /// listed them: marks each turn whose session one of them
    /// resumes, and ends each running turn marked before that none
    /// of them resumes now.
    fn judged(&mut self, held: &[hold::Held]) {
        let resumed = |session: &str| held.iter().any(|one| resumes(&one.command, session));
        for waiting in &mut self.waiting {
            waiting.held |= resumed(&waiting.session);
        }
        self.running.retain_mut(|running| {
            let lives = resumed(&running.session);
            let over = running.held && !lives;
            running.held |= lives;
            !over
        });
    }
}

impl<S: Store> Shared<S> {
    /// Has the turns take in `held`, what a judgement of this
    /// machine's sessions listed as held here ([`Turns::judged`]),
    /// unless what is held can't be read, when a listing holds none
    /// whatever lives.
    pub(in crate::node) fn turns_judged(&self, held: &[hold::Held]) {
        if hold::can_be_read(&self.held) {
            self.lock().turns.judged(held);
        }
    }
}
