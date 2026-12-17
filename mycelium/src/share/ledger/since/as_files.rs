//! What a line says by a file's key alone: each value a map of
//! the ledger holds for the file that is the file's own, as `files`
//! holds it once the line is laid.
//!
//! A worker given a hypha is kept as holding each file as this
//! machine does: what it read is this machine's own state of the
//! file, the copy its next write is built on is this machine's own
//! hash, and the one copy it was sent is that hash again; and a
//! machine that took a file holds it as this machine does. Said
//! whole, each is the file's hash, and for two of them its version,
//! under the file's key once more: most of what a line holds as a
//! worker takes a hypha. So a line leaves such a value out of its
//! map and names the map by a letter under the machine and the key
//! in a part of its own, and a read makes the value again from
//! `files`, which it lays first.
//!
//! A build from before this part passes it by, as it does any part
//! of a line it knows none of, and so reads every file's own state
//! and nothing of what is held as the files are, until the ledger's
//! next whole.

use std::collections::BTreeMap;

use super::super::super::settle::State;
use super::super::stretches::Stretches;
use super::super::{Entry, Ledger};
use super::Moved;
use super::keys::Deep;

/// By machine and then by a file's key, the maps that hold the file
/// as `files` does, each named by its letter.
pub(super) type AsFiles = BTreeMap<String, BTreeMap<String, String>>;

/// What a worker read of a file: the file's state.
const READ: char = 'r';

/// The copy a worker's next write is built on: the file's hash.
const HELD_BY: char = 'h';

/// The copies a worker was sent: the file's hash, alone.
const SENT: char = 's';

/// What another machine holds of a file: the file's state.
const THEIRS: char = 't';

impl Moved {
    /// This, with each value that is its file's own as `files` holds
    /// the file left out of its map and named in the part that says
    /// so. A machine every one of whose keys is so named is left out
    /// of the map with them, since laying one of them names it there
    /// again; one that moved holding nothing stays.
    pub(super) fn said_short(mut self, files: &Stretches<Entry>) -> Self {
        let state = |key: &str, held: &State| {
            let file = files.get(key);
            file.is_some_and(|file| file.hash == held.hash && file.version == held.version)
        };
        let hash = |key: &str, held: &String| {
            let file = files.get(key);
            file.is_some_and(|file| file.hash.as_ref() == Some(held))
        };
        let alone =
            |key: &str, held: &Vec<String>| matches!(held.as_slice(), [only] if hash(key, only));
        let mut said = AsFiles::new();
        left_out(&mut self.read, READ, &mut said, state);
        left_out(&mut self.held_by, HELD_BY, &mut said, hash);
        left_out(&mut self.sent, SENT, &mut said, alone);
        left_out(&mut self.theirs, THEIRS, &mut said, state);
        self.as_files = said;
        self
    }

    /// Whether `ledger`, once this line's files are laid in it,
    /// holds each file the part names, with a hash where a letter
    /// stands for one, and each letter names a map: a part that
    /// fails this was written by no keep, so its line doesn't read.
    pub(super) fn reads_on(&self, ledger: &Ledger) -> bool {
        self.as_files.values().flatten().all(|(key, maps)| {
            let file = match self.files.get(key) {
                Some(moved) => moved.as_ref(),
                None => ledger.files.get(key),
            };
            let named = |map| match map {
                READ | THEIRS => file.is_some(),
                HELD_BY | SENT => file.is_some_and(|file| file.hash.is_some()),
                _ => false,
            };
            !maps.is_empty() && maps.chars().all(named)
        })
    }
}

/// Takes out of `deep` each value that `own` says is its file's
/// own, naming `map` for it in `said` under its machine and key.
fn left_out<V>(deep: &mut Deep<V>, map: char, said: &mut AsFiles, own: impl Fn(&str, &V) -> bool) {
    deep.retain(|machine, keys| {
        let Some(keys) = keys.as_mut().filter(|keys| !keys.is_empty()) else {
            return true;
        };
        keys.retain(|key, held| {
            let files_own = held.as_ref().is_some_and(|held| own(key, held));
            if files_own {
                let named = said.entry(machine.clone()).or_default();
                named.entry(key.clone()).or_default().push(map);
            }
            !files_own
        });
        !keys.is_empty()
    });
}

/// Makes in `ledger`, whose files the line's own are laid in, each
/// value `as_files` names, from the file it names it for.
pub(super) fn lay(as_files: AsFiles, ledger: &mut Ledger) {
    for (machine, keys) in as_files {
        for (key, maps) in keys {
            // A line is laid only where each file its part names is
            // held ([`Moved::reads_on`]), so none is passed by here.
            let Some(file) = ledger.files.get(&key) else {
                continue;
            };
            let (state, hash) = (file.state(), file.hash.clone());
            for map in maps.chars() {
                let (machine, key) = (machine.clone(), key.clone());
                match (map, &hash) {
                    (READ, _) => {
                        let read = ledger.read.entry(machine).or_default();
                        read.insert(key, state.clone());
                    }
                    (THEIRS, _) => {
                        let theirs = ledger.theirs.entry(machine).or_default();
                        theirs.insert(key, state.clone());
                    }
                    (HELD_BY, Some(hash)) => {
                        let held_by = ledger.held_by.entry(machine).or_default();
                        held_by.insert(key, hash.clone());
                    }
                    (SENT, Some(hash)) => {
                        let sent = ledger.sent.entry(machine).or_default();
                        sent.insert(key, vec![hash.clone()]);
                    }
                    _ => {}
                }
            }
        }
    }
}
