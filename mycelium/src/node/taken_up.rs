//! The hyphae this node took up from the workers that began them,
//! said to whoever asks at its socket
//! ([`crate::wire::Request::TakenUp`]).
//!
//! A hypha a worker's session made arrives on the machine that takes
//! it up as it stands, its README saying it is worked on, and stays
//! so once the worker and its sessions are gone: nothing in the
//! hypha says it was left behind, and by the owner's ruling nothing
//! writes that into it. What tells it is what
//! this node alone holds: the mark that a worker began it, when its
//! ledger here last moved, and whether any session it knows names
//! it still. This says those and judges nothing by them; the reader
//! that lists hyphae draws the line. Nothing here shares, stops or
//! moves a hypha.
//!
//! It is read from the disk each time it is asked: each worker's
//! folder of marks listed, and each mark and two files a hypha
//! looked at, none opened ([`Places::taken_up`]). A mark is kept
//! for good, so what an answer costs grows with them, and it is
//! made apart from the node's thread ([`super::read_apart`]).

use std::collections::BTreeMap;
use std::time::SystemTime;

use super::Shared;
use crate::record::{Session, State};
use crate::share::exchange::{Places, TookUp};
use crate::store::Store;
use crate::wire::{Taken, TakenUp};

/// `at` as a time in whole seconds, as an answer says one; the
/// first of 1970 where it is a time no answer can say.
fn said(at: SystemTime) -> String {
    let at = jiff::Timestamp::try_from(at).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    jiff::Timestamp::from_second(at.as_second())
        .unwrap_or(at)
        .to_string()
}

/// The address of each of `sessions` that hasn't ended or is
/// parked, by the hypha it names as the one it works on, in order:
/// one out of reach is among them, as a worker at rest holds its
/// sessions still.
fn naming<'a>(sessions: impl Iterator<Item = &'a Session>) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut naming: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for one in sessions {
        let stands = one.state != State::Ended || crate::carry::parked(one, None);
        if let Some(hypha) = one.quest.as_deref().filter(|_| stands) {
            naming.entry(hypha).or_default().push(&one.address);
        }
    }
    for named in naming.values_mut() {
        named.sort_unstable();
    }
    naming
}

impl<S: Store> Shared<S> {
    /// The hyphae this node took up from the workers that began
    /// them, as its marks, its ledgers and the sessions it holds
    /// stand now; none where it shares none. The marks are read
    /// before the sessions, with nothing held between, so an answer
    /// made as a hypha is taken up may hold two moments.
    pub(super) fn taken_up(&self) -> TakenUp {
        let taken = self.shares.as_deref().map(Places::taken_up);
        let quests = {
            let inner = self.lock();
            let naming = naming(inner.state.each_session());
            let told = |(id, took): (String, TookUp)| {
                let named_by = naming.get(id.as_str()).into_iter().flatten();
                let taken = Taken {
                    began_on: took.began_on,
                    taken_up: said(took.taken_up),
                    last_write: took.last_write.map(said),
                    named_by: named_by.map(|&one| one.to_owned()).collect(),
                };
                (id, taken)
            };
            taken.unwrap_or_default().into_iter().map(told).collect()
        };
        TakenUp {
            made: said(SystemTime::now()),
            quests,
        }
    }
}
