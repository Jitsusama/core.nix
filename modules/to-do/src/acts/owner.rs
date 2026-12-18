//! A to-do's owner told that he cleared it, not done: his clear takes
//! a to-do off his list and settles nothing, so the session that
//! raised it is told, or it would rest on a row he will never answer.
//! tells.rs sends the word; this says which word is owed whom.
//!
//! What is owed is read from the to-dos as they are told, never from
//! the act: each to-do told cleared whose session gives an address and
//! a name has an owner here, with the saying of it that owner was last
//! told of. One not yet told is owed the word `cleared`; so is one the
//! session says anew asking the same, which stays cleared (stream.rs)
//! and whose owner is told again, the journal one line of it. One he
//! cleared that is told otherwise, his clear taken back or its to-do
//! asking something else, has its owner owed `uncleared` where that
//! owner was told of the clear, and nothing where it wasn't. That
//! word is his too, and is owed as the clear is until it is handed
//! over; cleared again meanwhile, the clear alone is owed. One told
//! done is dropped and nobody told: a done is told by its own road.
//! So is one whose key another session says now: the session that
//! said the to-do he cleared says it no longer.
//!
//! The word goes to the address the session goes by, the folder's
//! to-dos' too, through the node. Where that session has ended it is
//! owed the session that has the to-do's hypha loaded (passed.rs), and
//! while none has, it is sent nowhere and stays owed. A to-do whose
//! session names itself in no words has no owner to tell, and where
//! the daemon follows no node nobody is told and none is kept as owed.
//!
//! What is owed is kept beside his clears on far to-dos (clear.rs), so
//! one not yet told is owed again after a start, and one told is not
//! told twice. It is never let go for being untold, and one of a
//! to-do still told is never let go at all. Past as many as clears
//! are kept, those of to-dos told no longer go, the longest kept
//! first: one that owes nothing before any that is owed, and a word
//! let go before it was handed over is his word undelivered, so the
//! journal is told of each by name. Once an hour the journal is told
//! how many clears are owed still, how many taken back, and how many
//! of either were let go for room that hour.

use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError};

use serde_json::{Value, json};

use super::{Acts, Afar, Sayer, clear, now_ms, passed, sayer};
use crate::owed::Done;
use crate::tells::Tells;

/// What a cleared to-do's owner is owed of his clear: which to-do, who
/// says it, the saying of it the owner was last owed the word for,
/// when that word came to be owed, whether the word is that he took
/// the clear back, and whether it was handed over. One taken back
/// and handed over is kept no longer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Owner {
    key: String,
    of: String,
    saying: String,
    at: u64,
    back: bool,
    told: bool,
}

impl Owner {
    /// One as the file holds it; none where it names no to-do or
    /// nobody who says it.
    pub(super) fn read(kept: &Value) -> Option<Self> {
        let text = |name: &str| kept[name].as_str().map(str::to_owned);
        Some(Owner {
            key: text("key")?,
            of: text("of")?,
            saying: text("saying").unwrap_or_default(),
            at: kept["at"].as_u64()?,
            back: kept["back"] == true,
            told: kept["told"] == true,
        })
    }

    pub(super) fn written(&self) -> Value {
        json!({"key": self.key, "of": self.of, "saying": self.saying, "at": self.at,
            "back": self.back, "told": self.told})
    }

    fn is_of(&self, item: &str, of: &str) -> bool {
        (self.key.as_str(), self.of.as_str()) == (item, of)
    }

    /// What the journal is told of this one let go for room before
    /// its word was handed over.
    fn undelivered(&self) -> String {
        let word = if self.back {
            "taking back of his clear"
        } else {
            "clear"
        };
        let session = self.of.split('/').next().unwrap_or_default();
        format!(
            "<4>todo: his {word} on {:?} was let go for room before its owner, the \
             session {session}, was told",
            self.key
        )
    }
}

/// Brings `owners` to [`clear::MOST`] where they are more, and gives
/// those let go whose word was not handed over. Only one whose to-do
/// is told no longer is let go, `still` saying which are told still:
/// the longest kept first, and one that owes nothing before any that
/// is owed.
fn room(owners: &mut Vec<Owner>, still: impl Fn(&Owner) -> bool) -> Vec<Owner> {
    let mut over = owners.len().saturating_sub(clear::MOST);
    let mut undelivered = Vec::new();
    for owed in [false, true] {
        let mut place = 0;
        while over > 0 && place < owners.len() {
            let one = &owners[place];
            if still(one) || one.told == owed {
                place += 1;
                continue;
            }
            let one = owners.remove(place);
            over -= 1;
            if owed {
                undelivered.push(one);
            }
        }
    }
    undelivered
}

/// Who says the to-do `item` as `record` tells it, and which saying of
/// it this is, in words that read otherwise once it is said anew: the
/// count a session elsewhere gives, and when the folder's was raised.
/// None where its session names itself in no words.
fn told_of(record: &Value, item: &str, afar: &Afar) -> Option<(Sayer, String)> {
    if record["far"] == true {
        let says = afar.get(item).filter(|says| says.named)?;
        return Some((says.clone(), says.raised.to_string()));
    }
    let says = Some(sayer(&record["item"])).filter(|says| says.named)?;
    let raised = record["item"]["raisedAt"].as_str().unwrap_or_default();
    Some((says, raised.to_owned()))
}

/// One telling's weighing of what owners are owed: what tells them,
/// which session has each hypha loaded, what is owed already, the
/// owners as they come to stand, and the moment.
struct Round<'a> {
    tells: &'a Tells,
    holds: BTreeMap<String, String>,
    owed: Vec<(Done, bool)>,
    owners: Vec<Owner>,
    now: u64,
}

impl Round<'_> {
    /// The address a word on the to-do `item` of `says` goes to: the
    /// session's own, or, once it has ended, that of the session with
    /// the to-do's hypha loaded, where one has.
    fn address(&self, item: &str, says: &Sayer) -> Option<String> {
        if says.gone {
            return self.holds.get(passed::hypha_of(item)).cloned();
        }
        says.of.split('/').next().map(str::to_owned)
    }

    /// A word on the to-do `item` of `says`, which came to be owed at
    /// `at`, for the session going by `address`.
    fn word(item: &str, says: &Sayer, address: String, at: u64) -> Done {
        Done {
            key: item.to_owned(),
            of: says.of.clone(),
            address,
            raised: says.raised,
            at,
        }
    }

    /// Owes the owner of the to-do `item` of `says` the word that came
    /// to be owed at `at`, his clear taken back where `back`, unless
    /// it is owed already; sent nowhere, and owed still, while no
    /// session is there to take it.
    fn owe(&self, item: &str, says: &Sayer, at: u64, back: bool) {
        let Some(address) = self.address(item, says) else {
            self.tells.drop_on(item, &says.of);
            return;
        };
        let word = Self::word(item, says, address, at);
        if !self.owed.contains(&(word.clone(), back)) {
            self.tells.owe(word, back);
        }
    }

    /// Takes that the to-do `item` of `says` is told with his clear on
    /// it no longer. Where its owner was told of the clear and the
    /// to-do `waits` on him again, that owner is owed the word that
    /// the clear is taken back, until it is handed over. Where it
    /// wasn't told, or the to-do is done, nothing more is owed.
    fn uncleared(&mut self, item: &str, says: &Sayer, waits: bool) {
        let Some(place) = self.owners.iter().position(|one| one.is_of(item, &says.of)) else {
            return;
        };
        let one = &mut self.owners[place];
        if !waits || !(one.told || one.back) {
            self.owners.remove(place);
            self.tells.drop_on(item, &says.of);
            return;
        }
        if !one.back {
            // A moment past the clear's, so that word handed over is
            // never read as this one's.
            (one.back, one.at, one.told) = (true, self.now.max(one.at + 1), false);
        }
        let at = one.at;
        self.owe(item, says, at, true);
    }

    /// Takes that the to-do `item` of `says` is told cleared, in the
    /// saying `saying`: its owner is owed the word where it wasn't
    /// told of that saying, the journal told where the same is said
    /// anew, and nothing is sent while no session is there to take it.
    fn cleared(&mut self, item: &str, says: &Sayer, saying: String) {
        let place = self.owners.iter().position(|one| one.is_of(item, &says.of));
        let place = place.unwrap_or_else(|| {
            self.owners.push(Owner {
                key: item.to_owned(),
                of: says.of.clone(),
                saying: saying.clone(),
                at: self.now,
                back: false,
                told: false,
            });
            self.owners.len() - 1
        });
        let one = &mut self.owners[place];
        if one.back {
            // Cleared again before its taking back was told: his last
            // word is the clear, which its owner is told anew.
            (one.back, one.at, one.told) = (false, self.now.max(one.at + 1), false);
            one.saying.clone_from(&saying);
        }
        if one.saying != saying {
            let anew = format!("<6>todo: {item:?} was said anew, the same, and stays cleared");
            self.tells.say(&anew);
            // A moment past the last, so a word handed over for the
            // saying before is never read as this one's.
            (one.saying, one.at, one.told) = (saying, self.now.max(one.at + 1), false);
        }
        if one.told {
            return;
        }
        let at = one.at;
        self.owe(item, says, at, false);
    }
}

impl Acts {
    /// Has the owner of a to-do he cleared told so by `tells` from now
    /// on; the first given stays.
    pub fn telling(&self, tells: Arc<Tells>) {
        let _ = self.tells.set(tells);
    }

    /// Weighs what the owners of the to-dos he cleared are owed, as
    /// `records` tell the to-dos now and `afar` says who says those of
    /// other machines: each clear handed over since the last telling is
    /// kept as told, each taking back handed over is kept no longer,
    /// and each to-do's owner is owed what its record says of his
    /// clear. Nothing where no owner is told.
    pub(super) fn owners(&self, records: &[Value], afar: &Afar) {
        let Some(tells) = self.tells.get() else {
            return;
        };
        let holds = self.holds.lock().unwrap_or_else(PoisonError::into_inner);
        let holds = holds.clone();
        let mut cleared = self.cleared.lock().unwrap_or_else(PoisonError::into_inner);
        let mut owners = cleared.owners().to_vec();
        for (word, back) in tells.handed() {
            let its = |one: &Owner| {
                one.is_of(&word.key, &word.of) && (one.at, one.back) == (word.at, back)
            };
            if back {
                owners.retain(|one| !its(one));
            } else if let Some(one) = owners.iter_mut().find(|one| its(one)) {
                one.told = true;
            }
        }
        let mut round = Round {
            tells,
            holds,
            owed: tells.owed(),
            owners,
            now: now_ms(),
        };
        let mut said: Vec<(&str, Option<String>)> = Vec::new();
        for record in records {
            let key = record["key"].as_str();
            let Some(item) = key.and_then(|key| key.strip_prefix("to-do:")) else {
                continue;
            };
            let Some((says, saying)) = told_of(record, item, afar) else {
                said.push((item, None));
                continue;
            };
            match record["state"].as_str() {
                Some("cleared") => round.cleared(item, &says, saying),
                state => round.uncleared(item, &says, state != Some("done")),
            }
            said.push((item, Some(says.of)));
        }
        let mut owners = round.owners;
        // One whose key is told now, and not as that session's, is of
        // a to-do that session says no longer.
        owners.retain(|one| {
            let mut its = said.iter().filter(|(item, _)| *item == one.key);
            let stays = its.clone().next().is_none()
                || its.any(|(_, of)| of.as_deref() == Some(one.of.as_str()));
            if !stays {
                tells.drop_on(&one.key, &one.of);
            }
            stays
        });
        let undelivered = room(&mut owners, |one| {
            said.iter().any(|(item, _)| *item == one.key)
        });
        for one in &undelivered {
            tells.say(&one.undelivered());
        }
        cleared.let_go(undelivered.len());
        if let Err(unwritten) = cleared.own(owners) {
            eprintln!(
                "<4>todo: what the owners of the to-dos he cleared are owed could not be \
                 written, so one told may be told once more after a start, and one owed \
                 since may not be: {unwritten}"
            );
        }
    }

    /// What the journal is told of how many clears are still owed
    /// their owner, how many taken back, and how many of either were
    /// let go for room since it was last told; nothing where no owner
    /// is told.
    pub fn owed_owners(&self) -> Vec<String> {
        if self.tells.get().is_none() {
            return Vec::new();
        }
        let mut cleared = self.cleared.lock().unwrap_or_else(PoisonError::into_inner);
        let owed = |back: bool| {
            let untold = |one: &&Owner| !one.told && one.back == back;
            cleared.owners().iter().filter(untold).count()
        };
        let (clears, backs) = (owed(false), owed(true));
        let let_go = cleared.let_go_since();
        let level = if let_go == 0 { 6 } else { 4 };
        vec![
            format!("<6>todo: clears owed their owner: {clears}"),
            format!("<6>todo: clears taken back owed their owner: {backs}"),
            format!("<{level}>todo: clears owed their owner let go for room: {let_go}"),
        ]
    }
}
