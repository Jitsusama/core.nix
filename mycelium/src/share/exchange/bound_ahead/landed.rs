//! Whether a session's ahead file landed on the worker it is bound
//! to, read on the machine the session leaves.
//!
//! The machine a session lands on takes a part of a pass only where
//! it holds the pass's ahead file, and the machine the session
//! leaves was told nothing of that: a worker says back what landed
//! of the other's folder only for a hypha taken for a carry. So the
//! hands that send a pass sent blind, met a refusal, waited and
//! sent again.
//!
//! The worker an ahead file is bound to says back one word of it,
//! on the link it came by and to no other machine: that it holds
//! the file, as it was said, and only of a file it took, one it
//! asked for under that hash and holds in its ledger under it
//! ([`Exchange::says_landed`]). The machine the session leaves
//! hears that only of a session its own node binds to that worker
//! under the same hash ([`Exchange::hears_landed`]): any other word
//! of an ahead file in its own folder, of a hypha it gave that
//! worker nothing of, is heard as nothing.
//!
//! What it hears it keeps with the binding, in the node's memory,
//! and in no column of the hypha's ledger. A column kept for a
//! worker tells a wait for the hypha to reach it, and the count of
//! what a carry has left to send it, that the worker spoke of the
//! hypha, and a pass is sent ahead of that very carry: a word of
//! one file of the pass would have both read a worker given nothing
//! as one that holds the hypha short. What is kept is read against
//! the mark as the mark stands ([`Places::ahead_landed`]), so a
//! file written and bound again reads as not landed until it
//! crosses again, and each bind forgets it, since a worker that let
//! the hypha go with a dropped pass says nothing of that: the bind
//! has the file said again, and a worker that holds it answers
//! again.
//!
//! Each end keeps what it bound, what it asked for and what it
//! heard in memory, so a word is said for a file taken on the link
//! that took it: where that link or either node began again since,
//! the file reads as not landed until it is bound again.

use std::collections::BTreeMap;
use std::io;

use super::{
    Bound, Exchange, Places, Say, State, bindings, bound_to, handover_of, is_quest, session_name,
    session_of, sibling_name,
};

impl Bound {
    /// Keeps that the worker said it holds the ahead file of
    /// `session`, of hypha `id`, under `hash`, where that session
    /// is bound: one entry a session bound, so no other machine's
    /// word grows them.
    fn heard(&mut self, id: &str, session: &str, hash: String) {
        if self.holds(id, session) {
            let sessions = self.landed.entry(id.to_owned()).or_default();
            sessions.insert(session.to_owned(), hash);
        }
    }

    /// Forgets what the worker said it holds of the ahead file of
    /// `session`, of hypha `id`.
    pub(super) fn unheard(&mut self, id: &str, session: &str) {
        if let Some(sessions) = self.landed.get_mut(id) {
            sessions.remove(session);
        }
        self.landed.retain(|_, sessions| !sessions.is_empty());
    }
}

impl Places {
    /// Whether the ahead file of `session`, of hypha `id`, landed on
    /// the worker `to` that this machine, `machine`, bound it to
    /// ([`Self::bind_ahead`]): since this node last bound it, that
    /// worker said it holds the file under the hash the mark beside
    /// it holds as it stands. Not where no mark names that worker,
    /// or the names can't be a hypha's, a session's and a machine's.
    /// The word is kept in this node's memory and moves no ledger,
    /// so one that waits for a file to land asks again.
    #[must_use]
    pub fn ahead_landed(&self, machine: &str, id: &str, session: &str, to: &str) -> bool {
        if !is_quest(id) || !session_name(session) || !sibling_name(to) {
            return false;
        }
        let handover = self.own_handover(machine, id);
        let Some(hash) = bound_to(&handover, session, to) else {
            return false;
        };
        let all = bindings();
        let bound = all.get(&self.state).and_then(|each| each.get(to));
        let said = bound.and_then(|bound| bound.landed.get(id)?.get(session));
        said == Some(&hash)
    }
}

impl Exchange {
    /// Answers `say` as [`Self::answer`] does and, where the other
    /// end is a worker beside this one, says back each session's
    /// ahead file, in that end's own folder of the handover, that
    /// `say` names and this end took ([`Self::says_landed`]): one
    /// word a hypha, of those files alone, each as that end said
    /// it, and none that the answer says this end holds as it is,
    /// as the answer to a file just taken does. On any other link
    /// nothing is added.
    ///
    /// # Errors
    ///
    /// As [`Self::answer`].
    pub(in crate::share::exchange) fn answered_beside(&mut self, say: Say) -> io::Result<Vec<Say>> {
        if !self.sibling() {
            return self.answer(say);
        }
        let theirs = handover_of(&self.other);
        let ahead = |key: &str| session_of(key, &theirs).is_some();
        let named: Vec<(String, String, State)> = match &say {
            Say::File {
                quest,
                file,
                state,
                body: Some(_),
                ..
            } if ahead(file) => vec![(quest.clone(), file.clone(), state.clone())],
            Say::Holds { quest, files } => {
                let named = files.iter().filter(|(key, _)| ahead(key));
                named
                    .map(|(key, state)| (quest.clone(), key.clone(), state.clone()))
                    .collect()
            }
            _ => Vec::new(),
        };
        let mut says = self.answer(say)?;
        let said = |id: &str, key: &str| {
            says.iter().any(|say| {
                matches!(say, Say::Holds { quest, files } if quest == id && files.contains_key(key))
            })
        };
        let mut landed: BTreeMap<String, BTreeMap<String, State>> = BTreeMap::new();
        for (id, key, state) in named {
            if !said(&id, &key) && self.says_landed(&id, &key, &state) {
                landed.entry(id).or_default().insert(key, state);
            }
        }
        let landed = landed.into_iter();
        says.extend(landed.map(|(quest, files)| Say::Holds { quest, files }));
        Ok(says)
    }

    /// Whether file `key` of hypha `id` is a session's ahead file,
    /// in the own folder of the handover of the other end, a worker
    /// beside this one, that this end took as `state` and says so
    /// to that end: one it asked for under that hash
    /// ([`super::Heard::asked`]) and holds in its ledger under it,
    /// of a hypha whose handover isn't marked as taken for a carry,
    /// which says what landed by the carry's road.
    pub(super) fn says_landed(&self, id: &str, key: &str, state: &State) -> bool {
        let theirs = handover_of(&self.other);
        let heard = self.beside.as_deref().map(|beside| &beside.ahead);
        let asked = session_of(key, &theirs)
            .is_some_and(|session| heard.is_some_and(|all| all.asked(id, session, Some(state))));
        asked && !self.takes_carry(id) && self.took(id, key, state)
    }

    /// Whether this machine's ledger of hypha `id` holds file `key`
    /// under the hash `state` holds: taken whole and written, as a
    /// file only said or asked for isn't.
    fn took(&self, id: &str, key: &str, state: &State) -> bool {
        let Some(hash) = state.hash.as_ref() else {
            return false;
        };
        let ledger = self.places.ledgers().look(id);
        ledger.is_ok_and(|ledger| {
            let held = ledger.files.get(key);
            held.and_then(|entry| entry.hash.as_ref()) == Some(hash)
        })
    }

    /// What of `say` is left to hear once the words in it that an
    /// ahead file landed are heard: of what the other end, a worker
    /// beside this one, says it holds of a hypha, each session's
    /// ahead file in this machine's own folder of the handover is
    /// taken out, and kept with what this node bound to that end
    /// ([`Bound::heard`]) where this node binds that session to it
    /// under the hash said ([`Self::binds`]): any other is heard as
    /// nothing, and none moves the hypha's ledger. None is left of
    /// a word that named such files alone. A hypha this machine
    /// gave that end, as a carry's share gives it, is heard whole
    /// by the carry's road, and any other word is left as it was
    /// said.
    pub(super) fn hears_landed(&self, say: Say) -> Option<Say> {
        let ours = handover_of(&self.machine);
        match say {
            Say::Holds { quest, mut files }
                if files.keys().any(|key| session_of(key, &ours).is_some())
                    && !self.places.given(&self.other, &quest) =>
            {
                files.retain(|key, state| {
                    let Some(session) = session_of(key, &ours) else {
                        return true;
                    };
                    let said = state.hash.clone();
                    if let Some(hash) = said.filter(|_| self.binds(&quest, session) == state.hash) {
                        self.of_bound(|bound| bound.heard(&quest, session, hash));
                    }
                    false
                });
                (!files.is_empty()).then_some(Say::Holds { quest, files })
            }
            say => Some(say),
        }
    }
}

/// Lets go all that the node at `places` bound, as a node begun
/// again holds none of it: memory alone keeps it.
#[cfg(test)]
pub(in crate::share::exchange) fn begun_again(places: &Places) {
    bindings().remove(&places.state);
}
