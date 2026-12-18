//! The word that leaves a worker holding a hypha just given it,
//! written as it is heard: what a link awaits of the hyphae it
//! said anew to its worker.
//!
//! What a worker says it holds is kept as read at once and written
//! a quarter of a second on ([`Held::keep_soon`]), since it comes
//! once a file. A share that waits for a worker to hold a hypha is
//! a process of its own and reads the ledger's file: with a gift's
//! last word held back as every word is, a gift whose words had
//! all crossed in a few hundredths of a second was answered a
//! quarter of a second on, or two.
//!
//! So a link to a worker served by this machine's marks keeps, of
//! each hypha a look says to it anew once a whole look of the link
//! has stood, the files that look said and the copy it said of
//! each, less those the worker holds so already: the hypha a gift
//! just brought it, and the README of each above that one. A word
//! of the worker's takes out each file it holds as the copy said,
//! and the word that takes out a hypha's last is written now
//! ([`Held::keep`]), with all that was held back of that ledger
//! before it: one write a gift, in the place of the one that came
//! due. Nothing is awaited at a link's first looks, which say
//! every hypha anew and none of them just given, nor of a hypha
//! said again for a file that changed, nor of a file the worker
//! wrote: so a word at rest costs one look in a map that holds
//! nothing, and is written as it comes due.
//!
//! No more than [`MOST`] files are awaited a link. A hypha of more
//! is awaited not at all, and one that doesn't fit beside those
//! awaited has them let go, each whole: a worker that never says
//! it holds every copy of one gift would else leave the gifts
//! after it nothing to be awaited in. A hypha let go, and one
//! whose worker never says it holds every copy said, is written
//! as it comes due. A hypha stopped on the link is let go with it.
//!
//! [`Held::keep_soon`]: super::super::ledger::Held::keep_soon
//! [`Held::keep`]: super::super::ledger::Held::keep

use std::collections::BTreeMap;
use std::io;

use super::super::ledger::{Ledger, Looked};
use super::super::settle::State;
use super::Exchange;

/// The most files a link awaits at once.
const MOST: usize = 1024;

/// What a link awaits of the hyphae it said anew to its worker.
#[derive(Default)]
pub(super) struct Awaited {
    /// Of each hypha some file is awaited of, the hash of the copy
    /// said of each file the worker has yet to say it holds so.
    hyphae: BTreeMap<String, BTreeMap<String, String>>,
    /// How many files are awaited in all.
    files: usize,
}

impl Awaited {
    /// Awaits `files` of hypha `id`, each by the hash of the copy
    /// said, in the place of what was awaited of it: nothing where
    /// they are more than [`MOST`], and with every other hypha let
    /// go where they are more than that beside the rest.
    fn says(&mut self, id: &str, files: BTreeMap<String, String>) {
        self.forget(id);
        if files.is_empty() || files.len() > MOST {
            return;
        }
        if self.files.saturating_add(files.len()) > MOST {
            self.hyphae.clear();
            self.files = 0;
        }
        self.files = self.files.saturating_add(files.len());
        self.hyphae.insert(id.to_owned(), files);
    }

    /// Lets go what is awaited of hypha `id`.
    pub(super) fn forget(&mut self, id: &str) {
        if let Some(files) = self.hyphae.remove(id) {
            self.files = self.files.saturating_sub(files.len());
        }
    }

    /// Takes out each of `files`, which the worker says it holds of
    /// hypha `id`, that it holds as the copy said, and answers
    /// whether that took out the last awaited of the hypha, which
    /// is then let go: never of a hypha nothing is awaited of.
    fn holds(&mut self, id: &str, files: &BTreeMap<String, State>) -> bool {
        let Some(awaited) = self.hyphae.get_mut(id) else {
            return false;
        };
        let before = awaited.len();
        for (key, state) in files {
            let said = awaited.get(key);
            if said.is_some() && said == state.hash.as_ref() {
                awaited.remove(key);
            }
        }
        let (left, took) = (awaited.len(), before - awaited.len());
        self.files = self.files.saturating_sub(took);
        if left == 0 {
            self.hyphae.remove(id);
        }
        left == 0
    }
}

impl Exchange {
    /// Awaits what a look says anew of hypha `id`, in `files`,
    /// where the other end is a worker served by this machine's
    /// marks and a whole look of this link has stood: each file
    /// said with a copy, less those `ledger` says the worker holds
    /// as that copy.
    pub(super) fn awaits(&mut self, id: &str, ledger: &Ledger, files: &BTreeMap<String, State>) {
        if !self.lent() || !self.rest.stands() {
            return;
        }
        let held = ledger.read.get(&self.other);
        let lacked = files.iter().filter_map(|(key, state)| {
            let said = state.hash.as_ref()?;
            let there = held.and_then(|held| held.get(key));
            let holds = there.is_some_and(|there| there.hash.as_ref() == Some(said));
            (!holds).then(|| (key.clone(), said.clone()))
        });
        let lacked = lacked.collect();
        self.rest.awaited.says(id, lacked);
    }

    /// Enters in the ledger `looked`, held, what this end's worker
    /// said it holds of hypha `id`, in `files`, where that changes
    /// it ([`Ledger::read_by`]). A worker says so once a file as it
    /// takes a hypha, so what it holds is written soon and not at
    /// each word; the word that leaves nothing awaited of a hypha
    /// said to it anew is written now, with all held back before
    /// it.
    ///
    /// # Errors
    ///
    /// When the ledger can't be kept.
    pub(super) fn keeps_read(
        &mut self,
        id: &str,
        looked: Looked,
        files: BTreeMap<String, State>,
    ) -> io::Result<()> {
        let last = self.rest.awaited.holds(id, &files);
        if !looked.ledger.would_read_by(&self.other, &files) {
            return Ok(());
        }
        let mut held = looked.to_change();
        let again = held.ledger.read_again(&self.other, &files);
        if !held.ledger.read_by(&self.other, files) {
            return Ok(());
        }
        // One that can't be written now is held back as any word
        // is, so a disk that takes no write fails no worker's word:
        // its write is tried again, and said, as one come due is.
        if last && held.keep().is_ok() {
            return Ok(());
        }
        held.keep_soon(again)
    }
}
