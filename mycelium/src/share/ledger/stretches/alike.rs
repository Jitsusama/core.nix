//! What the maps of one ledger hold alike, held once.
//!
//! A ledger's whole says a file's key under the file, and again under
//! each machine and each worker that holds the file; and for nearly
//! every one of those it says what the file's own entry says: the
//! file's state as a machine holds it and as a worker read it, its
//! hash as the copy a worker's next write is built on, and that hash
//! alone as the copies a worker was sent. It says each deletion it
//! has forgotten at one of a few versions. Read, each of these is a
//! key and a value of its own, and a home's ledgers held some 449,000
//! keys so where they hold a third as many files and deletions.
//!
//! A ledger read holds them once ([`Ledger::held_alike`]): each key a
//! file has is the file's own in every map by machine, what such a
//! map holds under it is one in memory for every machine that holds
//! what the file's entry says, and the deletions forgotten at one
//! version hold one. A worker's later word is held beside what the
//! other workers hold of the same file ([`Stretches::alike_at`]).
//! Nothing a map answers changes by it: what one of them holds is
//! copied for it alone as it is changed.

use std::collections::VecDeque;
use std::sync::Arc;

use super::super::super::settle::State;
use super::super::{Entry, Ledger};
use super::{Key, Stretches, own};

/// How many different values a map's keys are looked for among, the
/// last found first, as each is held once ([`Stretches::held_once`]).
const LOOKED_AMONG: usize = 16;

/// A key and what it holds, as a map holds the two in memory.
pub(in crate::share::ledger) struct Alike<V>(Key, Arc<V>);

impl<V> Stretches<V> {
    /// Holds each key that `files` holds too as the one `files`
    /// holds, and under it, where `its_own` says what is held is
    /// what the file's entry says, the one that `once` keeps for the
    /// file, by the file's place among `files`: the first held so
    /// is kept there, for each map walked with the same `once` after
    /// it. Both maps are walked once, in their keys' order, and what
    /// a file's entry says is never made, only compared with.
    fn held_as<F>(
        &mut self,
        files: &Stretches<F>,
        once: &mut [Option<Arc<V>>],
        its_own: impl Fn(&F, &V) -> bool,
    ) {
        let files = files.0.iter().flat_map(|stretch| stretch.iter());
        let mut files = files.enumerate().peekable();
        for stretch in &mut self.0 {
            let stretch = own(stretch);
            let held = std::mem::take(stretch);
            let alike = held.into_iter().map(|(key, held)| {
                while files.next_if(|(_, (named, _))| **named < key).is_some() {}
                let file = files.peek().filter(|(_, (named, _))| **named == key);
                let Some((nth, (named, file))) = file else {
                    return (key, held);
                };
                let kept = once.get_mut(*nth).filter(|_| its_own(file, &held));
                let held = match kept {
                    Some(kept) => Arc::clone(kept.get_or_insert(held)),
                    None => held,
                };
                (Key::clone(named), held)
            });
            *stretch = alike.collect();
        }
    }

    /// Holds once each value that keys of this map hold alike, looked
    /// for among the last few different ones a key held: a map of
    /// deletions forgotten holds thousands of keys at a handful of
    /// versions, most of them the version of the key before.
    fn held_once(&mut self)
    where
        V: PartialEq,
    {
        let mut kept: VecDeque<Arc<V>> = VecDeque::with_capacity(LOOKED_AMONG);
        for stretch in &mut self.0 {
            for held in own(stretch).values_mut() {
                if let Some(at) = kept.iter().position(|kept| **kept == **held) {
                    kept.swap(0, at);
                } else {
                    kept.truncate(LOOKED_AMONG - 1);
                    kept.push_front(Arc::clone(held));
                }
                if let Some(first) = kept.front() {
                    held.clone_from(first);
                }
            }
        }
    }

    /// `key` and `held` as this map holds the two in memory, where it
    /// holds `held` under `key`.
    pub(in crate::share::ledger) fn alike_at(&self, key: &str, held: &V) -> Option<Alike<V>>
    where
        V: PartialEq,
    {
        let (key, kept) = self.0.get(self.place(key))?.get_key_value(key)?;
        (**kept == *held).then(|| Alike(key.clone(), Arc::clone(kept)))
    }

    /// Holds what `alike` holds under its key, the two one in memory
    /// with the map they were found in, and answers what the key
    /// held.
    pub(in crate::share::ledger) fn hold(&mut self, alike: Alike<V>) -> Option<V>
    where
        V: Clone,
    {
        let Alike(key, held) = alike;
        self.put(key, held).map(Arc::unwrap_or_clone)
    }
}

impl Ledger {
    /// This ledger, just read, holding once what its whole says more
    /// than once: each key of a map by machine that a file has too as
    /// the file's own; under it what the file's entry says, where the
    /// machine holds that, one in memory for every machine that does;
    /// and each deletion forgotten at a version another was forgotten
    /// at, that version once. The bytes a worker wrote of a file are
    /// its own, under the file's key. What is the file's own is told
    /// as a line tells it ([`super::super::since`]).
    #[must_use]
    pub(in crate::share::ledger) fn held_alike(mut self) -> Self {
        let files: &Stretches<Entry> = &self.files;
        let state =
            |file: &Entry, held: &State| file.hash == held.hash && file.version == held.version;
        let hash = |file: &Entry, held: &String| file.hash.as_ref() == Some(held);
        let alone = |file: &Entry, held: &Vec<String>| {
            let [only] = held.as_slice() else {
                return false;
            };
            hash(file, only)
        };
        if self.theirs.len() + self.read.len() > 0 {
            let mut once = vec![None; files.len()];
            for column in self.theirs.columns_mut().chain(self.read.columns_mut()) {
                column.held_as(files, &mut once, state);
            }
        }
        if self.held_by.len() + self.cut_by.len() > 0 {
            let mut once = vec![None; files.len()];
            for column in self.held_by.columns_mut().chain(self.cut_by.columns_mut()) {
                column.held_as(files, &mut once, hash);
            }
        }
        if !self.sent.is_empty() {
            let mut once = vec![None; files.len()];
            for column in self.sent.columns_mut() {
                column.held_as(files, &mut once, alone);
            }
        }
        for column in self.written.columns_mut() {
            column.held_as(files, &mut [], |_, _| false);
        }
        self.forgotten.held_once();
        self
    }
}
