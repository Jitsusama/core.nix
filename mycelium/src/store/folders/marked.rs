//! The machines a store over folders answers: what the rows of its
//! claims folder say, each with the marks its node laid.
//!
//! The rows are kept between asks ([`super::rows`]) and outlive their
//! machines, so a node that lends machines by the day keeps many more
//! rows of machines that left than of machines that stay, and asks
//! for those that stay many times a second. A mark is laid on what is
//! answered, never on what the rows keep: a mark let go leaves the
//! row as its file says. So a row is judged where it lies kept, by the
//! node's word that its machine left as that word stands, and only a
//! row that is answered is copied and marked.

use std::sync::PoisonError;

use super::{Folders, SAID};
use crate::facts::Machine;
use crate::store::held_left;

impl Folders {
    /// Each machine a row of the claims folder says that `keeps`
    /// keeps, judged by the row and by when this store's node said the
    /// machine left: marked as [`crate::store::Store::machines`]
    /// answers it, in the order of the names.
    pub(super) fn marked(
        &self,
        keeps: impl Fn(&Machine, Option<jiff::Timestamp>) -> bool,
    ) -> Vec<Machine> {
        let mut machines = Vec::new();
        self.write_due();
        // Each row with what is said of it since it was written whole
        // laid over it, and by itself where the two make no record.
        let parse = |name: &str, bytes: &[u8]| {
            let now = self.together.over(name, bytes);
            let now = now.and_then(|now| serde_json::from_slice(&now).ok());
            now.or_else(|| serde_json::from_slice(bytes).ok())
        };
        let numbers = self.together.numbers(SAID);
        let over = |name: &str| numbers.get(name).copied();
        // The node's word is held from the judging to the mark, so a
        // machine reads left by the word its row was judged by.
        let left = self.left.lock().unwrap_or_else(PoisonError::into_inner);
        let at = (self.claims.as_path(), SAID);
        (self.rows).each_laid(at, over, parse, |_, row: &Machine| {
            let at = left.get(&row.name).copied();
            if keeps(row, at) {
                let mut machine = row.clone();
                held_left(&mut machine, at);
                machines.push(machine);
            }
        });
        drop(left);
        #[cfg(test)]
        super::rows::COPIED.set(super::rows::COPIED.get() + machines.len());
        let workers = self.workers.lock().unwrap_or_else(PoisonError::into_inner);
        for machine in &mut machines {
            machine.worker = workers.contains(&machine.name);
        }
        drop(workers);
        machines.sort_by(|a, b| a.name.cmp(&b.name));
        machines
    }
}
