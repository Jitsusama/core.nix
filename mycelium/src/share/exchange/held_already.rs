//! What a worker says to the machine that made it of a copy it
//! holds already as that machine sends or names it, or as its turn
//! comes to be asked of that machine: a text the worker beside it
//! brought first. That machine keeps a worker as holding a file
//! only by the worker's own word of it, and no look says a file
//! whose state the other end has said, nor one a worker beside
//! brought that it hasn't heard that machine name since
//! ([`Exchange::relayed`]), so each such copy is answered here: one
//! sent whole with what this end holds of it, one named again while
//! this link still waited to ask for it by the next look, and one
//! held by its turn in place of the ask, which is never made, so no
//! body of it is sent.
//!
//! Each word answers one of that machine's, a body or a naming of
//! a file this link waited on, and that machine answers a copy held
//! as its own with nothing, so a link says no more of these than
//! the bodies sent on it and the asks it waited to make. A link
//! that begins waits on no ask and is sent no body of a file it
//! holds, so it says none.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::Arc;

use super::{Exchange, Ledger, Made, Pieces, Places, Say, State, holds_of, next_asked};

/// What a link keeps of the files it hasn't asked for yet, each by
/// its name ([`Pieces::name_of`]).
#[derive(Debug, Default)]
pub(super) struct Left {
    /// The hash an earlier link left each staged under. One the
    /// other end still says under that hash is asked on from where
    /// it stopped ([`Exchange::ask_more`]).
    staged: BTreeMap<String, String>,
    /// The hash the machine that made this one named each under as
    /// it was queued ([`Exchange::named_as`]), until its turn comes
    /// ([`Turns::next_of`]). This machine's ledger keeps that machine's
    /// word of no file this end lacks, so nothing else says, once a
    /// worker beside this one has brought the file, whether it is
    /// the text that machine holds. At most one is kept for each
    /// file that machine named on this link that this end lacked
    /// then, and none on a link to any other end.
    named: BTreeMap<String, String>,
}

impl From<BTreeMap<String, String>> for Left {
    fn from(staged: BTreeMap<String, String>) -> Self {
        let named = BTreeMap::new();
        Self { staged, named }
    }
}

impl Left {
    /// The hash an earlier link left the file named `name` staged
    /// under.
    pub(super) fn get(&self, name: &str) -> Option<&String> {
        self.staged.get(name)
    }

    /// Forgets what an earlier link left staged of the file named
    /// `name`, answering the hash it was staged under.
    pub(super) fn remove(&mut self, name: &str) -> Option<String> {
        self.staged.remove(name)
    }

    /// The turns of quest `id`'s files as one call of
    /// [`Exchange::ask_more`] gives them out, read off these and
    /// the quest's ledger among `places`.
    pub(super) fn turns<'a>(&'a mut self, places: &'a Places, id: &'a str) -> Turns<'a> {
        Turns {
            left: self,
            places,
            id,
            ledger: None,
            held: BTreeMap::new(),
        }
    }
}

/// The turns of one quest's queued files to be asked of the other
/// end: each in its order ([`next_asked`]), less those this end
/// holds by then under the hash the machine that made it named
/// them under. Such a file takes no turn and is never asked, so no
/// body of it is sent; it is said held with the asks instead
/// ([`Self::said_after`]), as one whose body came is
/// ([`Exchange::says_held`]).
pub(super) struct Turns<'a> {
    left: &'a mut Left,
    places: &'a Places,
    id: &'a str,
    /// The quest's ledger, looked at once, as the first file whose
    /// hash was kept comes to its turn: none is looked at for a
    /// queue no such file waits in.
    ledger: Option<io::Result<Arc<Ledger>>>,
    /// What this end holds of each file passed over.
    held: BTreeMap<String, State>,
}

impl Turns<'_> {
    /// Takes the next of `queued` to ask for, the handover's first
    /// where `handover` says so, with the hash an earlier link left
    /// it staged under. Each before it that this end holds under
    /// the hash it was named under is taken from `queued` too and
    /// kept to be said held. One held under another hash is asked
    /// for: it is the text this end would else never get. So is
    /// one no hash was kept of, as a lapsed ask queued again, and
    /// every one where the ledger can't be looked at.
    pub(super) fn next_of(
        &mut self,
        queued: &mut BTreeSet<String>,
        handover: bool,
    ) -> Option<(String, Option<String>)> {
        loop {
            let key = next_asked(queued, handover)?;
            let name = Pieces::name_of(self.id, &key);
            let staged = self.left.staged.remove(&name);
            let named = self.left.named.remove(&name);
            let Some(state) = named.and_then(|named| self.held_under(&key, &named)) else {
                return Some((key, staged));
            };
            self.held.insert(key, state);
        }
    }

    /// What this end holds of file `key` where its ledger holds it
    /// under the hash `named`.
    fn held_under(&mut self, key: &str, named: &str) -> Option<State> {
        let look = || self.places.ledgers().look(self.id);
        let ledger = self.ledger.get_or_insert_with(look).as_ref().ok()?;
        let state = ledger.state_of(key);
        (state.hash.as_deref() == Some(named)).then_some(state)
    }

    /// `wants`, the asks these turns gave out, and after them this
    /// end's word that it holds each file passed over, in as many
    /// `Holds` as a look would say them in.
    pub(super) fn said_after(self, mut wants: Vec<Say>) -> Vec<Say> {
        if !self.held.is_empty() {
            wants.extend(holds_of(self.id, self.held));
        }
        wants
    }
}

impl Exchange {
    /// Keeps the hash `theirs` names a file under as it is queued,
    /// by the file's name `name`, where the other end made this
    /// machine: read at the file's turn ([`Turns::next_of`]).
    pub(super) fn named_as(&mut self, name: String, theirs: &State) {
        if self.made == Made::ByTheOther
            && let Some(hash) = &theirs.hash
        {
            self.left.named.insert(name, hash.clone());
        }
    }

    /// What this end says it holds of file `key` of quest `id` once
    /// a whole copy of it came as `theirs` and `ledger` holds what
    /// that left: the file, where the copy was `entered`; and, to
    /// the machine that made this one, the file held already under
    /// the hash sent ([`held_as`]), which a worker beside this one
    /// brought before the body asked of that machine came. Unsaid,
    /// a wait there for the quest to reach this machine reads the
    /// file as lacking for as long as the link stands.
    pub(super) fn says_held(
        &self,
        (id, key): (&str, &str),
        ledger: &Ledger,
        entered: bool,
        theirs: &State,
    ) -> Option<Say> {
        let state = ledger.state_of(key);
        let already = self.made == Made::ByTheOther && held_as(&state, theirs);
        (entered || already).then(|| Say::Holds {
            quest: id.to_owned(),
            files: BTreeMap::from([(key.to_owned(), state)]),
        })
    }

    /// Asks for each of `files` the other end holds of quest `id`
    /// that this end should take, as [`Self::held`] does, and keeps
    /// for the next look to say each this link waited to ask for
    /// ([`Self::waited_for`]) that this end holds by now under the
    /// hash named ([`held_as`]): hearing it named lets the wait go
    /// and asks nothing, so no body of it comes to be answered
    /// ([`Self::says_held`]). A ledger that can't be looked at
    /// keeps none, and each is said as it next changes.
    pub(super) fn held_waited(
        &mut self,
        id: &str,
        files: &BTreeMap<String, State>,
    ) -> io::Result<Vec<Say>> {
        let waited = self.waited_for(id, files);
        let wants = self.held(id, files.clone())?;
        if waited.is_empty() {
            return Ok(wants);
        }
        let Ok(ledger) = self.places.ledgers().look(id) else {
            return Ok(wants);
        };
        let held = |key: &String| {
            let named = files.get(key);
            named.is_some_and(|theirs| held_as(&ledger.state_of(key), theirs))
        };
        for key in waited.into_iter().filter(held) {
            self.unsay(id, &key);
        }
        Ok(wants)
    }

    /// Those of `files`, which the machine that made this one names
    /// of quest `id`, that this link waits to ask it for, or asked
    /// and was never answered. An ask on its way is none of them:
    /// its body comes. No other end's naming is read so.
    fn waited_for(&self, id: &str, files: &BTreeMap<String, State>) -> Vec<String> {
        if self.made != Made::ByTheOther {
            return Vec::new();
        }
        let asked = self.unanswered.iter();
        let lapsed: BTreeSet<&String> = asked
            .filter_map(|(quest, key)| (quest == id).then_some(key))
            .collect();
        let queued = self.to_want.get(id);
        let waits = |key: &&String| {
            lapsed.contains(*key) || queued.is_some_and(|queued| queued.contains(*key))
        };
        files.keys().filter(waits).cloned().collect()
    }
}

/// Whether `ours` is a file that is there under the hash `theirs`
/// names: a deletion names none, and is held as nothing.
fn held_as(ours: &State, theirs: &State) -> bool {
    let named = theirs.hash.as_ref();
    named.is_some_and(|named| ours.hash.as_ref() == Some(named))
}
