//! What a ledger holds of other machines and of workers, bound to
//! the files this machine holds.
//!
//! A bound leaves the ledger holding what it bound, each part the
//! same one in memory as the ledger's own ([`Bound`]). The next looks
//! only at what moved since: the files this machine holds otherwise
//! than it did, and the stretches of each column that weren't bound
//! then ([`Stretches::apart`]). So a file taken into a hypha of many
//! costs a look at the stretches that hold it, however many keys
//! each machine's column holds.

use super::super::settle::State;
use super::part::{Columns, Part};
use super::stretches::Stretches;
use super::{Entry, Ledger};

/// What a ledger held as it was last bound, of the parts a bound
/// reads and keeps: each the ledger's own part as it stood then, so
/// a stretch that it and the ledger both hold has been bound against
/// the files it was bound with. A ledger never bound holds none, and
/// one read from its file is never bound yet.
#[derive(Debug, Clone, Default)]
pub(super) struct Bound {
    files: Part<Stretches<Entry>>,
    theirs: Columns<State>,
    read: Columns<State>,
    sent: Columns<Vec<String>>,
    weighed: Part<Stretches<u64>>,
    by_workers: Part<Stretches<u64>>,
}

impl PartialEq for Bound {
    /// Two ledgers that hold the same are the same, whenever each was
    /// last bound.
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Bound {}

#[cfg(test)]
thread_local! {
    /// How many keys this thread's bounds have looked at, so a test
    /// can tell a bound of what moved from one of the whole.
    static LOOKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many keys this thread's bounds have looked at.
#[cfg(test)]
pub(in crate::share::ledger) fn looked_here() -> usize {
    LOOKED.with(std::cell::Cell::get)
}

/// Counts one key more looked at.
#[cfg(test)]
fn look() {
    LOOKED.with(|looked| looked.set(looked.get() + 1));
}

/// The keys of the stretches of `here` that `there` doesn't hold too
/// under which `there` holds no file, or one deleted where `here`
/// holds it, or one held where `here` holds it deleted.
fn held_otherwise<'a>(
    here: &'a Stretches<Entry>,
    there: &'a Stretches<Entry>,
) -> impl Iterator<Item = &'a String> {
    let held = |entry: &Entry| entry.hash.is_some();
    let keys = here.apart(there).filter(move |&(key, entry)| {
        #[cfg(test)]
        look();
        there.get(key).map(held) != Some(held(entry))
    });
    keys.map(|(key, _)| key)
}

/// The keys this machine holds otherwise in `is` than in `was`: held
/// or held deleted where they were the other or neither, or neither
/// where they were either. What a bound keeps under a key turns on
/// nothing else of the file, so only these let go what was kept.
fn turned(was: &Part<Stretches<Entry>>, is: &Part<Stretches<Entry>>) -> Vec<String> {
    if was.same(is) {
        return Vec::new();
    }
    let keys = held_otherwise(was, is).chain(held_otherwise(is, was));
    keys.cloned().collect()
}

/// The keys of `is` that `keep` doesn't answer for, among those it
/// may not: the `fresh`, held in no stretch bound before, and the
/// `turned`.
fn going<'a, V: 'a>(
    is: &Stretches<V>,
    fresh: impl Iterator<Item = (&'a String, &'a V)>,
    turned: &[String],
    mut keep: impl FnMut(&String, &V) -> bool,
) -> Vec<String> {
    let mut going = Vec::new();
    for (key, held) in fresh {
        #[cfg(test)]
        look();
        if !keep(key, held) {
            going.push(key.clone());
        }
    }
    for key in turned {
        #[cfg(test)]
        look();
        if is.get(key).is_some_and(|held| !keep(key, held)) {
            going.push(key.clone());
        }
    }
    going
}

/// Keeps in `part` what `keep` answers for, looking only at what may
/// have turned since it was bound as `was`, and answers whether any
/// went: a part that keeps all it holds is copied by nothing.
fn keep_in<V: Clone>(
    part: &mut Part<Stretches<V>>,
    was: &Part<Stretches<V>>,
    turned: &[String],
    keep: impl FnMut(&String, &V) -> bool,
) -> bool {
    let going = if part.same(was) {
        going(part, std::iter::empty(), turned, keep)
    } else {
        going(part, part.apart(was), turned, keep)
    };
    for key in &going {
        part.remove(key);
    }
    !going.is_empty()
}

/// Keeps of each machine's column what `keep` answers for, looking
/// only at what may have turned since the columns were bound as
/// `was`, and answers whether any went: a column that keeps all it
/// holds is copied by nothing.
fn keep_in_each<V: Clone>(
    columns: &mut Columns<V>,
    was: &Columns<V>,
    turned: &[String],
    mut keep: impl FnMut(&String, &V) -> bool,
) -> bool {
    let none = Stretches::new();
    let held: &Columns<V> = columns;
    let mut losing = Vec::new();
    for (machine, column) in held {
        let going = if was.same_column(held, machine) {
            going(column, std::iter::empty(), turned, &mut keep)
        } else {
            let fresh = column.apart(was.get(machine).unwrap_or(&none));
            going(column, fresh, turned, &mut keep)
        };
        if !going.is_empty() {
            losing.push((machine.clone(), going));
        }
    }
    for (machine, going) in &losing {
        if let Some(column) = columns.get_mut(machine) {
            for key in going {
                column.remove(key);
            }
        }
    }
    !losing.is_empty()
}

impl Ledger {
    /// Keeps what the other machines hold, and what the workers given the
    /// quest read and were sent, to the files this one holds, answering
    /// whether any dropped out. Of a file this one holds deleted, another
    /// machine's deletion is kept, so it is known when every machine
    /// holds it deleted; so is the count it was weighed at
    /// ([`Self::weighed`]), which goes only with the file's whole entry.
    /// It looks at what moved since the ledger was last bound
    /// ([`Bound`]), and keeps what a look at the whole would.
    pub fn bound_theirs(&mut self) -> bool {
        let was = &self.bound;
        let files = &self.files;
        let turned = turned(&was.files, files);
        let live = |key: &String| files.get(key).is_some_and(|entry| entry.hash.is_some());
        let as_held = |key: &String, state: &State| {
            let held = files.get(key);
            held.is_some_and(|entry| entry.hash.is_some() == state.hash.is_some())
        };
        let mut dropped = keep_in_each(&mut self.theirs, &was.theirs, &turned, as_held);
        let read = |key: &String, state: &State| state.hash.is_some() && live(key);
        dropped |= keep_in_each(&mut self.read, &was.read, &turned, read);
        dropped |= keep_in_each(&mut self.sent, &was.sent, &turned, |key, _| live(key));
        if self.sent.values().any(Stretches::is_empty) {
            self.sent.retain(|_, sent| !sent.is_empty());
        }
        let held = |key: &String, _: &u64| files.contains_key(key);
        dropped |= keep_in(&mut self.weighed, &was.weighed, &turned, held);
        dropped |= keep_in(&mut self.by_workers, &was.by_workers, &turned, |key, _| {
            live(key)
        });
        self.bound = Bound {
            files: self.files.clone(),
            theirs: self.theirs.clone(),
            read: self.read.clone(),
            sent: self.sent.clone(),
            weighed: self.weighed.clone(),
            by_workers: self.by_workers.clone(),
        };
        dropped
    }
}
