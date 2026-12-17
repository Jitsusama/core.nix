//! What a worker beside this one said it holds before this machine
//! took it from that worker, kept for the mark made after.
//!
//! A worker says what it holds of a quest once, as it changes, and
//! the mark by which this machine takes it is made by another road:
//! on the word of the machine that made this one, or by the arrival
//! of a session that worker carries here on its own word
//! ([`super::on_its_word`]). That worker's link may look between
//! its gift and the mark, and what it says then is of a quest this
//! machine takes nothing of yet. Let go, it never crossed on that
//! link: the handover of a carry, and the record that crosses with
//! a session carried on a worker's own word
//! ([`super::own_word_record`]), so the session landed with its
//! handover and none of its quest.
//!
//! So both are kept on the link, in memory alone: only of a quest
//! that worker's shares name, and [`MOST_FILES`] of each kind in
//! all at most, since the names are that worker's to choose and
//! this machine's memory isn't. Nothing kept is asked for, written
//! or said to anyone until the mark stands, and then only what
//! would be taken had it been said after: of a record, a file that
//! crosses between two workers, no file whose name says it holds a
//! secret, and the README as a first copy. What is kept of a quest
//! goes as that worker's shares are heard to name it no more, so
//! it parks nothing here by naming a quest this machine never
//! comes to take from it.

use std::collections::BTreeMap;

use super::beside_record::record_beside;
use super::{Beside, Exchange, MOST_FILES, README, Say, State};

/// What an end keeps of each quest: the files a worker beside it
/// said it holds, each as it last said it.
type Kept = BTreeMap<String, BTreeMap<String, State>>;

/// Lays `files` of quest `id` among `kept`, each over what was kept
/// of the same file, and no new file once `kept` holds
/// [`MOST_FILES`] in all its quests.
fn keep_within(kept: &mut Kept, id: String, files: BTreeMap<String, State>) {
    let mut in_all: usize = kept.values().map(BTreeMap::len).sum();
    let of = kept.entry(id).or_default();
    for (file, state) in files {
        let full = u64::try_from(in_all).map_or(true, |len| len >= MOST_FILES);
        if full && !of.contains_key(&file) {
            continue;
        }
        if of.insert(file, state).is_none() {
            in_all += 1;
        }
    }
}

impl Beside {
    /// Whether the shares the other end last said name quest `id`.
    fn names(&self, id: &str) -> bool {
        let named = |quest: &String| quest.as_str() == id;
        let shares = self.shares.as_ref();
        shares.is_some_and(|(quests, _)| quests.iter().any(named))
    }
}

impl Exchange {
    /// Keeps `files`, what the other end, a worker beside this one,
    /// says it holds of the handover of quest `id`, which isn't marked
    /// as taken from it for a carry, for a mark made after
    /// ([`Self::hear_marked_since`]): only of a quest its shares name,
    /// and [`MOST_FILES`] at most of all the quests it names, since
    /// the names are its own to choose and this end's memory isn't.
    pub(super) fn keep_of_sibling(&mut self, id: String, files: BTreeMap<String, State>) {
        if let Some(beside) = self.beside.as_mut().filter(|beside| beside.names(&id)) {
            keep_within(&mut beside.holds, id, files);
        }
    }

    /// Keeps `said`, what the other end, a worker beside this one,
    /// says it holds of the record of quest `id`, which this end
    /// neither takes from it nor says to it, for a mark made after
    /// ([`Self::hear_record_kept`]): only of a quest its shares name,
    /// [`MOST_FILES`] at most of all the quests it names, and only a
    /// file that crosses between two workers ([`record_beside`]) or
    /// the README, which the mark may bring as a first copy. A file
    /// it says it holds no longer is kept no longer, and nothing of
    /// a quest its shares, heard again, name no more
    /// ([`Self::heard_of_sibling`]).
    pub(super) fn keep_record(&mut self, id: &str, said: BTreeMap<String, State>) {
        let Some(beside) = self.beside.as_mut().filter(|beside| beside.names(id)) else {
            return;
        };
        let crosses = |key: &String| key == README || record_beside(key);
        let (stand, gone): (BTreeMap<_, _>, BTreeMap<_, _>) = said
            .into_iter()
            .filter(|(key, _)| crosses(key))
            .partition(|(_, state)| state.hash.is_some());
        if let Some(kept) = beside.record.get_mut(id) {
            kept.retain(|key, _| !gone.contains_key(key));
        }
        if !stand.is_empty() {
            keep_within(&mut beside.record, id.to_owned(), stand);
        }
        beside.record.retain(|_, files| !files.is_empty());
    }

    /// What this end hears of quest `id`'s record, which it takes
    /// from the worker beside it, as that worker says `said` of it:
    /// what was kept of the quest ([`Self::keep_record`]), which is
    /// kept no more, under `said`, so the state said now stands over
    /// a kept one of the same file; and of those each that stands
    /// and crosses as the marks stand now, the README only as a
    /// first copy ([`Self::asks_readme_on_its_word`]).
    pub(super) fn record_taken(
        &mut self,
        id: &str,
        said: BTreeMap<String, State>,
    ) -> BTreeMap<String, State> {
        let kept = |beside: &mut Beside| beside.record.remove(id);
        let kept = self.beside.as_deref_mut().and_then(kept);
        let mut files = kept.unwrap_or_default();
        files.extend(said);
        let crosses = |key: &str| record_beside(key) || self.asks_readme_on_its_word(id, key);
        files.retain(|key, state| state.hash.is_some() && crosses(key));
        files
    }

    /// Hears, at a look, what was kept of the record of each quest
    /// the other end, a worker beside this one, said before this end
    /// took it from that worker ([`Self::keep_record`]), where this
    /// end takes it now ([`Self::takes_record_beside`]), returning
    /// what this end asks for of those: that end says nothing twice,
    /// and the mark may be made after it spoke. Where the hearing
    /// fails, the quest is refused as one whose Holds can't be heard
    /// is, holding what was kept of it for the try the wait brings
    /// ([`Self::refuse_holding`]), and the rest are heard all the
    /// same.
    pub(super) fn hear_record_kept(&mut self) -> Vec<Say> {
        let kept = |beside: &Beside| -> Vec<String> { beside.record.keys().cloned().collect() };
        let kept = self.beside.as_deref().map(kept).unwrap_or_default();
        let mut says = Vec::new();
        for quest in kept {
            if !self.takes_record_beside(&quest) {
                continue;
            }
            let files = self.record_taken(&quest, BTreeMap::new());
            if files.is_empty() {
                continue;
            }
            let holds = Say::Holds {
                quest: quest.clone(),
                files: files.clone(),
            };
            match self.answer(holds) {
                Ok(asked) => says.extend(asked),
                Err(error) => self.refuse_holding(&quest, &error, files),
            }
        }
        says
    }
}
