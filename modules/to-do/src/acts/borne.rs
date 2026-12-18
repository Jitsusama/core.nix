//! His done on a far to-do as it moves to another saying of that
//! to-do than the one he pressed: handed to the session that says that
//! saying as its own once the first has ended ([`Acts::inherit`]), and
//! borne on to a saying he never pressed, since a done of his is not
//! undone by a raising alone (DM2UB0, 2026-12-18).
//!
//! His done is given on one saying of a to-do, and its session counts
//! each time it says the to-do anew. Until this, a later count brought
//! the row back whatever had become of his done: a session that never
//! heard it, as one whose machine was out of reach, had only to say its
//! to-do again for his answer to be dropped and the row to wait on him
//! a second time.
//!
//! So while no session is known to have taken his done (it is still
//! owed, rests, or was handed over and awaits its session's word: the
//! node's word that it put the done is not the session's), a to-do said
//! again asking the same of him stays done: his done is his word on
//! the saying said now, and is sent anew for it. One handed over is
//! borne on only while the to-do says it waits since when it did as he
//! answered: a to-do that leaves its session's list and is raised
//! again says another time, and its session may have taken his done
//! in between, its word of that still on its way, so that one waits
//! on him rather than have a new ask answered by a done he gave the
//! one before. That holds where the
//! session that said it says it under another count, and where another
//! session says the to-do next, which is then sent it by its own
//! address, unless a word of his already stands on that session's
//! to-do or that session gives no address and name to be told by.
//! What a to-do asks is its title, its steps, the time it is for, its
//! deadline and how it is known done (stream.rs's `asks_apart`): one
//! that asks otherwise is an ask he never answered, and waits on him.
//!
//! One his done was taken by, or handed to before a send bore a name,
//! is left as it is: said again after that, it is a new ask, and its
//! row waits on him. A done borne on never brings its row back,
//! however long it is owed: he pressed nothing for that saying, so
//! nothing of it comes back to him for being untold. Its record says
//! it is `owed` once it is a minute unsent, as any done's does
//! (acts.rs's `owing`), so a done that reached no session is never
//! read as plain done.
//!
//! What it does not do: a done its session turned back stands turned
//! back, also where it was turned back for having crossed the saying
//! said now on its way, and that word was heard before the saying.

use std::collections::BTreeSet;
use std::sync::PoisonError;

use super::{Acts, Afar, Far, Sayer, home, owe, steady};
use crate::owed::{Done, MOST};
use crate::sends;
use crate::stream::asks_apart;

/// What the journal is told as `done`, which no session is known to
/// have taken, is owed `to`, for the saying of its to-do said now.
fn stands(done: &Done, to: &Done) -> String {
    let key = &done.key;
    let was = done.of.split('/').next().unwrap_or_default();
    let end = "for the saying it says now, and the to-do stays done for the person";
    if done.of == to.of {
        return format!(
            "<6>the done given on {key:?} stands though the session {was} says that to-do \
             again: no word that the session took the done had come, so the done is sent \
             to it again {end}"
        );
    }
    format!(
        "<6>the done given on {key:?} for the session {was} stands though the session {} \
         says that to-do now: no word that a session took the done had come, so the done \
         is sent to the session {} {end}",
        to.address, to.address
    )
}

impl Acts {
    /// Hands each done that rests for a session that has ended to the
    /// session that says that saying of its to-do as its own in `afar`:
    /// the same key, the same count and the same words, by a session
    /// with a name and an address that hasn't ended. His answer was to
    /// those words, and the session they were first said by takes
    /// nothing any more. No other done changes hands so: one handed
    /// over, or owed a session that runs, is that session's alone, and
    /// a done on the folder's goes only to a session that says the
    /// folder's, a far one's only to one that says it elsewhere. One
    /// on the folder's is moved to the heir's raising in the file
    /// first (acts/home.rs), and left where the file can't hold it so;
    /// says whether the file was written.
    pub fn inherit(&self, afar: &Afar) -> bool {
        let mut filed = false;
        let Some(sends) = self.sends.get() else {
            return filed;
        };
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        for (done, _) in sends.owed().into_iter().filter(|(_, rests)| *rests) {
            let says = |says: &&Sayer| {
                says.of != done.of && says.named && !says.gone && says.raised == done.raised
            };
            let Some(heir) = afar.get(&done.key).filter(says) else {
                continue;
            };
            let at = (done.key.clone(), done.of.clone());
            let same = |word: &&Far| {
                let words = steady(&word.said) == steady(&heir.said);
                word.field == "done" && word.home == heir.home && words
            };
            let Some(word) = far.get(&at).filter(same) else {
                continue;
            };
            if word.home && !self.rehomed(&done.key, heir, word.at) {
                continue;
            }
            filed |= word.home;
            let Some(word) = far.remove(&at) else {
                continue;
            };
            sends.keep(|one| one != &done);
            let owed = word.done(&done.key, &heir.of);
            sends.say(&sends::inherited(&done, &owed.address));
            far.insert((done.key.clone(), heir.of.clone()), word);
            owe(&mut far, sends, owed, false);
        }
        filed
    }

    /// Bears each done no session is known to have taken on to the
    /// saying of its to-do that `afar` says now, where that is another
    /// than the one he answered and asks the same of him: it is his
    /// word on that saying, owed the session that says it, and the
    /// journal is told. One whose to-do is told no longer, asks
    /// otherwise or is said by a session that could be told nothing is
    /// left to end as it did (acts.rs's `told`), and so is one handed
    /// over whose to-do says another time it waits since, or none.
    /// One on a to-do of the folder's is moved to that raising in the
    /// file first (acts/home.rs), and left where the file can't hold
    /// it so; says whether the file was written, so his word is read
    /// again before it is told.
    pub fn bear(&self, afar: &Afar) -> bool {
        let mut filed = false;
        let Some(sends) = self.sends.get() else {
            return filed;
        };
        let named = |done: Done| (done.key, done.of);
        let owed = sends.owed().into_iter().map(|(done, _)| named(done));
        let owed: BTreeSet<(String, String)> = owed.collect();
        let awaited = sends.awaited().into_iter().map(|(done, _)| named(done));
        let untaken: BTreeSet<(String, String)> = owed.iter().cloned().chain(awaited).collect();
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        for at in untaken {
            let (key, of) = &at;
            let Some(says) = afar.get(key) else {
                continue;
            };
            let Some(word) = far.get(&at).filter(|word| word.field == "done") else {
                continue;
            };
            // A done is for a to-do of its own kind alone: where a key
            // changes hands between the folder and a session elsewhere,
            // neither's done stands for the other's to-do.
            if word.home != says.home {
                continue;
            }
            let own = &says.of == of;
            let next = (key.clone(), says.of.clone());
            // The folder's row goes by when its to-do was raised, which
            // a session that numbers no saying moves under one count.
            let anew = word.home && word.since.as_ref() != Some(&says.since);
            if own && says.raised == word.raised && !anew {
                continue;
            }
            if !own && (!says.named || far.contains_key(&next)) {
                continue;
            }
            let stood = !says.since.is_empty() && word.since.as_ref() == Some(&says.since);
            if !owed.contains(&at) && !stood {
                continue;
            }
            let apart = asks_apart(
                (&word.said, word.known.as_deref()),
                (&says.said, says.known.as_deref()),
            );
            if !apart.is_some_and(|changed| changed.is_empty()) {
                continue;
            }
            if word.home && !self.rehomed(key, says, word.at) {
                continue;
            }
            filed |= word.home;
            let Some(mut word) = far.remove(&at) else {
                continue;
            };
            let was = word.done(key, of);
            word.raised = says.raised;
            word.said.clone_from(&says.said);
            word.known.clone_from(&says.known);
            word.since = Some(says.since.clone());
            word.borne = true;
            let now = word.done(key, &says.of);
            sends.keep(|done| (&done.key, &done.of) != (key, of));
            // The book full, the folder's done the file keeps is owed
            // as fewer wait (acts/home.rs), and a far one takes the
            // place of a folder's before one of its own kind.
            if word.home && sends.owed().len() >= MOST {
                continue;
            }
            home::room(&mut far, sends);
            sends.say(&stands(&was, &now));
            far.insert(next, word);
            owe(&mut far, sends, now, says.gone);
        }
        filed
    }
}
