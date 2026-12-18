//! His done on a to-do of this machine's folder, told to the session
//! that said it, and standing through a raising until a session took
//! it (DM2UB0, 2026-12-18: the two together, never the second without
//! the first).
//!
//! His done on the folder's is kept in settled.json (settle.rs), which
//! no harness reads: the session that said the to-do never heard it,
//! went on waiting, and where it then raised the to-do again the row
//! came back to him for a thing he had done. So a done that stands on
//! a to-do of the folder's is owed the session that says it, by the
//! road a far one's takes: the node is asked to steer that session by
//! its address with his answer to the saying it says now (sends.rs),
//! sent again while refused, resting while that session has ended,
//! and passed to the session that has the to-do's hypha loaded
//! (acts/passed.rs). It is kept among his dones on far to-dos, by the
//! to-do's key and who says it, marked as the folder's, and who says
//! a to-do of the folder's is marked so too: a done is borne on,
//! inherited, passed on and kept only for a to-do of its own kind, so
//! where a key changes hands between the folder and a session
//! elsewhere neither's done reaches the other's session.
//!
//! A session takes a done only on a to-do of the hypha it has loaded
//! (the harness's `answerToDo`), and the folder keeps a to-do under
//! the session that raised it whatever that session has loaded since.
//! So only a session the node says has the to-do's hypha loaded
//! (far/holds.rs) is told, or one that has ended, whose done rests
//! for the session that has: sent to one that runs with another hypha
//! loaded, his done would be turned back and leave the file, undone
//! by nothing he did. While its session runs without the hypha the
//! done stays in the file, its row done, and is owed as that session
//! is next said to have the hypha loaded; the journal is told of the
//! first such in a run.
//!
//! What is owed is read from the to-dos as they are told, never from
//! the act: each to-do of the folder's told done by his word, whose
//! session can be told so, is owed that done for the
//! saying it says now unless one was owed it already. So a done he
//! gave before the daemon started, or before it told any session, is
//! owed as the to-do is next told, and nothing of it is kept in a file
//! of its own: a start owes each standing done once more, and so does
//! a telling that follows one the to-do was missing from. A session
//! that took a done lists its to-do no longer, so one owed so is one
//! no session took; a harness given a done on a to-do it holds no
//! longer tells its session in words and turns nothing back. One the
//! to-dos told bear no longer, taken back, given anew or its to-do
//! gone or another session's, is forgotten there and sent no more.
//!
//! While no session is known to have taken it, the to-do said again
//! asking the same stays done (acts/borne.rs): the file is moved to
//! the raising said now before his word is read, so the row never
//! shows, and the done is sent for that saying. One its session took
//! waits again once raised anew, as before, and so does one that asks
//! otherwise. One its session turns back is his word no longer: it
//! leaves the file, and the row stands again saying why
//! (acts/turned.rs).
//!
//! Where nobody can be told, the daemon following no node, the
//! to-do's session giving no address and name or running without the
//! to-do's hypha loaded as the node says it, nothing changes: a new
//! raising brings the row back, and its record's `joel` says `untold`
//! beside `anew`, so a surface can say why a thing he did is asked
//! again. A done that stood there would hide a session saying again
//! what it can't know he did.
//!
//! What it does not do: a session on a harness from before its
//! presence named the to-dos it holds is told nothing, as one that
//! could not be told. No more are owed at once than the sender's
//! book holds, and of the folder's no more than half of it rest for
//! sessions that have ended, so those leave room for a session that
//! runs; a done past either is owed at a later telling, the journal
//! told of the first in a run, and raised again before then its row
//! is back as it was before any of this. A done on a far to-do given
//! or borne on while the book is full lets the folder's longest owed
//! go, never a far one while a folder's is owed: the file keeps the
//! folder's, which is owed again once fewer wait.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::PoisonError;

use serde_json::{Value, json};

use super::passed::hypha_of;
use super::{Acts, Afar, Far, Holds, Sayer, owe, sayer};
use crate::far::shaped;
use crate::owed::{Done, MOST};
use crate::sends::{self, Sends};
use crate::settle::{Refused, Saying, moved, undone};
use crate::todo::ToDo;

/// Who says the folder's to-do `item`, where it gives a name and an
/// address of an address's shape: who a done on it is kept by.
fn named(item: &Value) -> Option<Sayer> {
    let says = Sayer {
        home: true,
        ..sayer(item)
    };
    let address = item["owner"]["address"].as_str().unwrap_or_default();
    (says.named && shaped(address)).then_some(says)
}

/// Who says the folder's to-do `item`, kept under `key`, where its
/// session can be told a done: it is [`named`], and `holds` says it
/// has the to-do's hypha loaded, or it has ended, so the done rests
/// for the session that has.
fn teller(item: &Value, key: &str, holds: &Holds) -> Option<Sayer> {
    let says = named(item)?;
    let address = item["owner"]["address"].as_str();
    let held = holds.get(hypha_of(key)).map(String::as_str) == address;
    (says.gone || held).then_some(says)
}

/// Whether the session that has the hypha of one of the folder's
/// `todos` loaded is another in `now` than it was in `before`: his
/// done on that to-do is owed by it, or owed no longer, though no
/// to-do reads otherwise, so the to-dos are told again.
pub fn reheld(before: &Holds, now: &Holds, todos: &[ToDo]) -> bool {
    let mut hyphae = todos.iter().map(|todo| hypha_of(&todo.key));
    hyphae.any(|hypha| before.get(hypha) != now.get(hypha))
}

/// Whether the session `done` was sent to has its to-do's hypha
/// loaded still, as `holds` says it.
pub(super) fn held_still(holds: &Holds, done: &Done) -> bool {
    holds.get(hypha_of(&done.key)) == Some(&done.address)
}

/// What the journal is told of `done` on a to-do of the folder's
/// turned back by a session that has its hypha loaded no longer.
pub(super) fn lost(done: &Done) -> String {
    format!(
        "<4>the done given on {:?} was turned back by the session {}, which has the hypha \
         {:?} loaded no longer as the node says it, so it takes no done on that to-do. The \
         file of the person's word keeps the done, so the to-do stays done for the person, \
         and the done is owed again once a session it can be told to has that hypha loaded",
        done.key,
        done.address,
        hypha_of(&done.key)
    )
}

/// The key a to-do's record is told under, without its kind.
fn key_of(record: &Value) -> Option<&str> {
    record["key"].as_str()?.strip_prefix("to-do:")
}

/// `afar`, and beside it who says each of `todos` that no session on
/// another machine says and whose session can be told a done: every
/// to-do a done of his may be owed for, by key.
fn with_folders(afar: &Afar, todos: &[ToDo], holds: &Holds) -> Afar {
    let mut all = afar.clone();
    for todo in todos.iter().filter(|todo| !afar.contains_key(&todo.key)) {
        if let Some(says) = teller(&todo.item, &todo.key, holds) {
            all.insert(todo.key.clone(), says);
        }
    }
    all
}

/// The same of the to-dos `records` tell.
fn among(records: &[Value], afar: &Afar, holds: &Holds) -> Afar {
    let mut all = afar.clone();
    for record in records.iter().filter(|record| record["far"] != true) {
        let Some(key) = key_of(record).filter(|key| !afar.contains_key(*key)) else {
            continue;
        };
        if let Some(says) = teller(&record["item"], key, holds) {
            all.insert(key.to_owned(), says);
        }
    }
    all
}

/// Who says the to-do `record` tells, as his done on it is kept by: a
/// far one's `of`, and the folder's session where it is [`named`].
pub(super) fn of(record: &Value) -> Option<String> {
    match record["of"].as_str() {
        Some(of) => Some(of.to_owned()),
        None => named(&record["item"]).map(|says| says.of),
    }
}

/// The key the to-do `record` tells is kept under, and who says it
/// ([`of`]): where a done of his on it would be kept.
pub(super) fn place(record: &Value) -> Option<(&str, String)> {
    key_of(record).zip(of(record))
}

/// What the journal is told of `done` sent no more before it was known
/// to reach its session: on a to-do of the folder's where `home`, and
/// else on a far one (sends.rs).
pub(super) fn unsent(home: bool, done: &Done) -> String {
    if !home {
        return sends::unsent(done);
    }
    format!(
        "<6>the done given on {:?} is sent to the session {} no more, and no word had \
         come that the session took it: that session says the to-do in this machine's \
         folder no longer, or says it raised anew or asking otherwise. The file of the \
         person's word is as it was, and a done that stands there for what the to-do \
         says is sent anew",
        done.key, done.address
    )
}

/// Lets the folder's done owed longest go from `sends`' book where it
/// is full, before a done on a far to-do is owed: the file keeps the
/// folder's, which is owed again once fewer wait, where a far one let
/// go is his word no longer. The journal is told.
pub(super) fn room(far: &mut BTreeMap<(String, String), Far>, sends: &Sends) {
    let owed = sends.owed();
    if owed.len() < MOST {
        return;
    }
    let folders = |(done, _): &(Done, bool)| {
        let word = far.get(&(done.key.clone(), done.of.clone()));
        word.is_some_and(|word| word.home)
    };
    let Some((done, _)) = owed.into_iter().find(folders) else {
        return;
    };
    sends.keep(|one| one != &done);
    far.remove(&(done.key.clone(), done.of.clone()));
    sends.say(&format!(
        "<4>{MOST} dones wait to reach their sessions, so the done given on {:?}, a to-do \
         the session {} says in this machine's folder, is sent no more for now: a done \
         given on a to-do said on another machine is sent in its place. The file of the \
         person's word keeps it, so the to-do stays done for the person, and the done is \
         owed that session again once fewer wait",
        done.key, done.address
    ));
}

/// What the file keeps a done on the to-do `says` says by.
fn saying(says: &Sayer) -> Saying<'_> {
    Saying {
        said: &says.said,
        done: says.known.as_deref(),
        raised: Some(says.since.as_str()).filter(|since| !since.is_empty()),
    }
}

/// What the journal is told, once a run, of his done on the folder's
/// to-do `key` that `says` says, not owed yet as the book is full, or
/// as half of it rests for the folder's sessions that have ended.
fn full(key: &str, says: &Sayer, resting: usize) -> String {
    let address = says.of.split('/').next().unwrap_or_default();
    let why = if resting >= MOST / 2 && says.gone {
        format!(
            "kept for the session that next has its hypha loaded yet, the session {address} \
             having ended: {resting} dones on this machine's to-dos rest for sessions that \
             have ended already"
        )
    } else {
        format!(
            "sent to the session {address} yet: {MOST} dones wait to reach their sessions \
             already"
        )
    };
    format!(
        "the done given on {key:?} is not {why}. The file of the person's word keeps it, so \
         the to-do stays done for the person, and the done is owed once fewer wait; raised \
         again before then, the to-do waits on the person again"
    )
}

/// What the journal is told, once a run, of his done on the folder's
/// to-do `key`, whose session `says` runs without its hypha loaded.
fn away(key: &str, says: &Sayer) -> String {
    format!(
        "the done given on {key:?} is not sent to the session {}, which says that to-do in \
         this machine's folder: the node says no session of that address with the hypha \
         {:?} loaded, and a session takes a done only on a to-do of the hypha it has \
         loaded. The file of the person's word keeps it, so the to-do stays done for the \
         person, and the done is owed that session once the node says it has that hypha \
         loaded; raised again before then, the to-do waits on the person again",
        says.of.split('/').next().unwrap_or_default(),
        hypha_of(key)
    )
}

/// How many of `owed` rest that are dones on the folder's, as `far`
/// keeps them.
fn rests_here(far: &BTreeMap<(String, String), Far>, owed: &[(Done, bool)]) -> usize {
    let folders = |(done, rests): &&(Done, bool)| {
        let word = far.get(&(done.key.clone(), done.of.clone()));
        *rests && word.is_some_and(|word| word.home)
    };
    owed.iter().filter(folders).count()
}

/// Forgets each done on the folder's in `far` that `records` bear no
/// longer as he gave it, for the session that says its to-do now, and
/// has `sends` send it no more: his word is the file's, and a done he
/// took back there must reach no session. So does one whose session
/// `holds` says has its hypha loaded no longer. The journal is told
/// of one still owed whose to-do is listed no longer; one whose to-do
/// stands ended by his own word, or is owed anew as these are told.
fn forgotten(
    far: &mut BTreeMap<(String, String), Far>,
    sends: Option<&Sends>,
    records: &[Value],
    (afar, holds): (&Afar, &Holds),
) {
    let folders = records.iter().filter(|record| record["far"] != true);
    let listed = folders.filter_map(|record| {
        let key = key_of(record).filter(|key| !afar.contains_key(*key))?;
        Some((key, record))
    });
    let listed: BTreeMap<&str, &Value> = listed.collect();
    let borne: BTreeSet<(String, String, u64)> = listed
        .iter()
        .filter(|(_, record)| record["joel"]["said"] == "done")
        .filter_map(|(key, record)| {
            let says = teller(&record["item"], key, holds)?;
            Some(((*key).to_owned(), says.of, record["joel"]["at"].as_u64()?))
        })
        .collect();
    let mut gone = BTreeSet::new();
    far.retain(|(key, of), word| {
        let stays = !word.home || borne.contains(&(key.clone(), of.clone(), word.at));
        if !stays {
            gone.insert((key.clone(), of.clone()));
        }
        stays
    });
    if let Some(sends) = sends.filter(|_| !gone.is_empty()) {
        let unsent = sends.keep(|done| !gone.contains(&(done.key.clone(), done.of.clone())));
        for done in unsent
            .iter()
            .filter(|done| !listed.contains_key(done.key.as_str()))
        {
            sends.say(&self::unsent(true, done));
        }
    }
}

impl Acts {
    /// Owes the session of each to-do of the folder's among `records`
    /// that is told done by his word that done, for the saying it says
    /// now, where none is owed it already and the sender's book has
    /// room; and says `untold` on one back for a raising whose session
    /// nobody could tell. `afar` is the to-dos sessions elsewhere say;
    /// given back is `afar` with who says each of the folder's whose
    /// session can be told, the to-dos a done may be owed for.
    pub(super) fn homing(&self, records: &mut [Value], afar: &Afar) -> Afar {
        let sends = self.sends.get();
        // Read and let go before his word is held, which is held
        // first wherever the two are held together.
        let holds = self
            .holds
            .lock()
            .map_or_else(|held| held.into_inner().clone(), |held| held.clone());
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        forgotten(
            &mut far,
            sends.map(|sends| &**sends),
            records,
            (afar, &holds),
        );
        for record in records.iter_mut().filter(|record| record["far"] != true) {
            let Some(key) = key_of(record).filter(|key| !afar.contains_key(*key)) else {
                continue;
            };
            let key = key.to_owned();
            let his = &record["joel"];
            if his["said"] != "done" || his.get("current") == Some(&json!(false)) {
                continue;
            }
            let says = teller(&record["item"], &key, &holds);
            if his["anew"] == true {
                if sends.is_none() || says.is_none() {
                    record["joel"]["untold"] = json!(true);
                }
                continue;
            }
            // Told of a session that runs without the hypha only once
            // the node has said which sessions have one loaded: until
            // then nothing is known of any.
            let unheld = named(&record["item"]).filter(|_| says.is_none() && !holds.is_empty());
            if let Some(unheld) = unheld.filter(|_| sends.is_some()) {
                self.journal("away", || away(&key, &unheld));
            }
            let (Some(sends), Some(says), Some(at)) = (sends, says, his["at"].as_u64()) else {
                continue;
            };
            let place = (key, says.of.clone());
            let owed = |word: &&mut Far| word.home && word.at == at && word.raised == says.raised;
            if let Some(word) = far.get_mut(&place).filter(owed) {
                // Worded otherwise under the same count, the to-do is
                // done by the file still, so the done owed for that
                // count stands, for the words said now.
                word.said.clone_from(&says.said);
                continue;
            }
            // A session that has ended takes nothing, and its done
            // rests until a session has its hypha: of the folder's,
            // those get half the book, so they leave room for a done
            // owed a session that runs.
            let owed = sends.owed();
            let resting = rests_here(&far, &owed);
            if owed.len() >= MOST || (says.gone && resting >= MOST / 2) {
                self.journal("full", || full(&place.0, &says, resting));
                continue;
            }
            let word = Far {
                raised: says.raised,
                field: "done",
                said: says.said.clone(),
                at,
                known: says.known.clone(),
                since: Some(says.since.clone()),
                borne: false,
                home: true,
            };
            let done = word.done(&place.0, &says.of);
            far.insert(place, word);
            owe(&mut far, sends, done, says.gone);
        }
        among(records, afar, &holds)
    }

    /// What a telling does of his dones before his word is read: with
    /// `afar`, the to-dos sessions elsewhere say, the folder's `todos`
    /// and `holds`, which session has each hypha loaded, each done
    /// that rests is inherited, each no session took is borne on, and
    /// each given for a session that ended is passed on. Gives the
    /// to-dos a done may be owed for, and whether the file of his word
    /// was written, so it is read again before it is told.
    pub fn carry(&self, afar: &Afar, todos: &[ToDo], holds: &Holds) -> (Afar, bool) {
        let all = with_folders(afar, todos, holds);
        let filed = self.inherit(&all) | self.bear(&all);
        self.pass_on(&all, holds);
        (all, filed)
    }

    /// Moves his done on the folder's to-do `key`, given at `at`, to
    /// the raising `says` says now, in the file; says whether the
    /// file holds it so. Where it can't, the journal is told, once a
    /// run, and the done is left to end as it did.
    pub(super) fn rehomed(&self, key: &str, says: &Sayer, at: u64) -> bool {
        let moved = match self.settled.as_deref() {
            Some(path) => moved(path, key, saying(says), at),
            None => Ok(false),
        };
        self.filed_or_told(moved, "rehomed", |why| {
            format!(
                "the done given on {key:?} couldn't be moved to the raising its to-do says \
                 now in the file the person's word is kept in ({why}), so its row waits on \
                 the person again"
            )
        })
    }

    /// Drops his done `done` on a to-do of the folder's from the file,
    /// as its session turned it back; says whether the file held it
    /// and holds it no longer.
    pub(super) fn unhomed(&self, done: &Done) -> bool {
        let undone = match self.settled.as_deref() {
            Some(path) => undone(path, &done.key, done.at),
            None => Ok(false),
        };
        self.filed_or_told(undone, "unhomed", |why| {
            format!(
                "the done given on {:?}, which its session turned back, couldn't be taken \
                 out of the file the person's word is kept in ({why}), so its row stays \
                 done and nothing sends that done again",
                done.key
            )
        })
    }

    /// Whether the file took a change, `filed`; one it refused is told
    /// the journal as `line`, the first of its `kind` in a run.
    fn filed_or_told(
        &self,
        filed: Result<bool, Refused>,
        kind: &'static str,
        line: impl FnOnce(&str) -> String,
    ) -> bool {
        filed.unwrap_or_else(|refused| {
            self.journal(kind, || line(&refused.message));
            false
        })
    }
}
