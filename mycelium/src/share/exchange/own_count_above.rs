//! A file the other end, a machine as this one is, holds under a
//! count of this machine's own above the one this machine holds.
//! Only this machine counts its own changes, so it has lost count of
//! the file: its ledger went back, or began anew over files still
//! on its disk. The other's copy reads as the newer and would be
//! taken whole over what this machine wrote since; a file of entries
//! that are only ever added is joined with it instead, here, on the
//! end that lost count, whichever end settles files written apart.

use std::io;
use std::str::from_utf8;

use super::super::settle::{entries_joined, said_above};
use super::{Exchange, Made, Quest, Settled, Shared, State, Whole};

impl Exchange {
    /// What `shared`, file `key` of quest `id`, settles as where it
    /// `settled` as taken whole and the other end's `theirs` names
    /// this machine's own count of it above the one this machine's
    /// `ours` holds, of a file of entries ([`said_above`]): the two
    /// joined, by the entries of this machine's copy and of `body`,
    /// the other's ([`entries_joined`]). The file is then held at a
    /// version newer than both, so the other end takes it, and the
    /// log says so.
    ///
    /// None, so the file settles as it did, where it is no such
    /// file, where either copy is no text, the two can't be joined
    /// with nothing lost or the other's holds every entry of this
    /// machine's, and on a link to a worker or from one: a
    /// worker's ledger begins anew as it is given a quest again, and
    /// takes the quest whole then.
    pub(super) fn joined_by_entry(
        &self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        settled: &Settled,
        (ours, theirs): (&State, &State),
        body: Option<&[u8]>,
    ) -> io::Result<Option<Whole>> {
        let nodes = !self.worker && !self.sibling() && self.made == Made::Neither;
        let above = || said_above(shared, &self.machine, ours, theirs);
        if !(nodes && *settled == Settled::Take && above()) {
            return Ok(None);
        }
        let (Some(sent), Some(held)) = (body, quest.read(shared)?) else {
            return Ok(None);
        };
        let (Ok(sent), Ok(held)) = (from_utf8(sent), from_utf8(&held)) else {
            return Ok(None);
        };
        let joined = entries_joined(shared, held, sent).filter(|joined| joined != sent);
        if joined.is_some() {
            said!(
                "{} of {} from {} names this machine's own count of it above the one held \
                 here, so this machine lost count of it: the entries of both copies are \
                 joined and held as newer than both",
                crate::declared::controls_escaped(key),
                crate::declared::controls_escaped(id),
                self.other
            );
        }
        Ok(joined.map(Whole::Merged))
    }
}
