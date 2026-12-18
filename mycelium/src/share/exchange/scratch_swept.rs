//! An ended quest's scratch on this machine, taken away: by this
//! node's own hand and then, on a machine whose sessions run as
//! another account than its node, by that account, asked for what
//! the node's hand couldn't empty and for what lies where the node
//! can't see; and that account told which hyphae this machine holds
//! a session of, since it lets no scratch go under one. A scratch
//! that holds the done file of a carry from this machine not settled
//! yet stays until it is.

use std::collections::BTreeSet;
use std::time::Instant;

use super::super::ended::{Removal, take_away_keeping_aside};
use super::super::shed;
use super::{Exchange, SWEEP_AGAIN};
use crate::carry::settle::ended;

impl Exchange {
    /// Says which hyphae this machine itself holds a session of, as
    /// the link read before this act, to the asking this process
    /// does, where it does any ([`shed::here`]): a scratch that
    /// stayed while a session of its hypha was held here is asked of
    /// afresh as that session is read gone ([`Sheds::held_here`]).
    ///
    /// [`Sheds::held_here`]: shed::Sheds::held_here
    pub fn held_here(&self, hyphae: &BTreeSet<String>) {
        if let Some(sheds) = shed::here(&self.places.scratch) {
            sheds.held_here(hyphae);
        }
    }

    /// Takes ended quest `id`'s scratch away on this machine, as
    /// concluding it did where it ended, saying whether it is gone, but
    /// for this machine's own copies moved aside in it before it was
    /// shared, which are kept ([`take_away_keeping_aside`]). One a
    /// process works inside is let be, and tried again a minute on, with
    /// the quest still shared meanwhile; one that can't be removed is left
    /// and said, since trying again won't help. One that a carry from
    /// this machine waits on, for the done file its trees are let go
    /// by, is let be the same way until that carry's settling is
    /// answered ([`ended::holds`]), so the file is there when the
    /// settling reads it. Once this taking has
    /// ended, the scratch gone, absent or stuck, the account this
    /// machine's sessions run as is asked of it, where that is another
    /// than this process's, which keeps the scratches ([`shed::here`],
    /// [`Sheds::ask`]): never before, so this end alone judges that
    /// the scratch goes.
    ///
    /// [`Sheds::ask`]: shed::Sheds::ask
    pub(super) fn swept(&mut self, id: &str) -> bool {
        if self
            .sweep_again
            .get(id)
            .is_some_and(|again| Instant::now() < *again)
        {
            return false;
        }
        if ended::holds(&self.places, id, &self.machine, jiff::Timestamp::now()) {
            let again = Instant::now() + SWEEP_AGAIN;
            self.sweep_again.insert(id.to_owned(), again);
            return false;
        }
        let scratch = self.places.scratch.join(id);
        match take_away_keeping_aside(&scratch, self.users.as_ref()) {
            Removal::Removed => {
                said!("{id} has ended, so its scratch here is taken away");
            }
            Removal::Kept(kept) => {
                let kept: Vec<String> =
                    kept.iter().map(|path| path.display().to_string()).collect();
                said!(
                    "{id} has ended, so its scratch here is taken away, but for this \
                     machine's own copies moved aside before it was shared, kept at {}",
                    kept.join(", ")
                );
            }
            Removal::Absent => {}
            Removal::InUse => {
                self.sweep_again
                    .insert(id.to_owned(), Instant::now() + SWEEP_AGAIN);
                return false;
            }
            Removal::Stuck(error) => {
                said!(
                    "{id} has ended, but its scratch at {} couldn't be taken away: {error}",
                    scratch.display()
                );
            }
        }
        self.sweep_again.remove(id);
        if let Some(sheds) = shed::here(&self.places.scratch) {
            sheds.ask(id, &scratch);
        }
        true
    }
}
