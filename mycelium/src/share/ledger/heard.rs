//! What another machine says it holds of a quest's files, as the
//! quest's ledger enters it.
//!
//! A machine taking a quest is told of each file as it crosses, so
//! by the last of them its column holds every file of the quest:
//! what a word changes is told without a copy of the column, and a
//! word that changes nothing copies none.

use std::collections::BTreeMap;

use super::super::settle::State;
use super::Ledger;
use super::stretches::Stretches;

impl Ledger {
    /// Enters what `machine` said it holds of `files`, answering whether
    /// that changed what the ledger holds of it. A file it holds deleted,
    /// as this machine and every other sharing the quest do, is forgotten
    /// ([`Self::deleted_everywhere`]).
    pub fn heard(&mut self, machine: &str, files: BTreeMap<String, State>) -> bool {
        let deleted: Vec<String> = files
            .iter()
            .filter(|(_, state)| state.hash.is_none())
            .map(|(key, _)| key.clone())
            .collect();
        let held = self.theirs.get(machine);
        let named = held.is_some();
        let before = held.map_or(0, Stretches::len);
        let known = |key: &String| held.is_some_and(|held| held.contains_key(key));
        let said =
            |(key, state): &(String, State)| held.and_then(|held| held.get(key)) != Some(state);
        let news: BTreeMap<String, State> = files.into_iter().filter(said).collect();
        // What the bound keeps of the news ([`Self::bound_theirs`]):
        // a file this machine holds as the other does, there or
        // deleted. Only that changes what the ledger holds.
        let kept = news.iter().filter(|(key, state)| {
            let ours = self.files.get(*key);
            ours.is_some_and(|ours| ours.hash.is_some() == state.hash.is_some())
        });
        let (entered, come) = kept.fold((false, 0), |(_, come), (key, _)| {
            (true, come + usize::from(!known(key)))
        });
        if !named || !news.is_empty() {
            let theirs = self.theirs.entry(machine.to_owned()).or_default();
            theirs.extend(news);
        }
        self.bound_theirs();
        let forgot = self.forget_deleted(&deleted);
        // A file it held that the bound let go is one fewer than it
        // held with those that came.
        let lost = self.theirs.get(machine).map_or(0, Stretches::len) < before + come;
        forgot || !named || entered || lost
    }
}
