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
//! to-do's key and who says it, marked as the folder's.
//!
//! What is owed is read from the to-dos as they are told, never from
//! the act: each to-do of the folder's told done by his word, whose
//! session gives an address and a name, is owed that done for the
//! saying it says now unless one was owed it already. So a done he
//! gave before the daemon started, or before it told any session, is
//! owed as the to-do is next told, and nothing of it is kept in a file
//! of its own: a start owes each standing done once more. One the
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
//! Where nobody can be told, the daemon following no node or the
//! to-do's session giving no address and name, nothing changes: a new
//! raising brings the row back, and its record's `joel` says `untold`
//! beside `anew`, so a surface can say why a thing he did is asked
//! again. A done that stood there would hide a session saying again
//! what it can't know he did.
//!
//! What it does not do: a session on a harness older than the one
//! that takes a done from its own machine's node turns the done back
//! or says nothing of it. No more are owed at once than the sender's
//! book holds; a done past that is owed at a later telling, and none
//! is let go for room.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::PoisonError;

use serde_json::{Value, json};

use super::{Acts, Afar, Far, Sayer, owe, sayer};
use crate::far::shaped;
use crate::owed::{Done, MOST};
use crate::sends::Sends;
use crate::settle::{Saying, moved, undone};
use crate::todo::ToDo;

/// Who says the folder's to-do `item`, where its session can be told
/// a done: it gives a name and an address of an address's shape.
fn teller(item: &Value) -> Option<Sayer> {
    let says = sayer(item);
    let address = says.of.split('/').next().unwrap_or_default();
    (says.named && shaped(address)).then_some(says)
}

/// The key a to-do's record is told under, without its kind.
fn key_of(record: &Value) -> Option<&str> {
    record["key"].as_str()?.strip_prefix("to-do:")
}

/// `afar`, and beside it who says each of `todos` that no session on
/// another machine says and whose session can be told a done: every
/// to-do a done of his may be owed for, by key.
#[must_use]
pub fn with_folders(afar: &Afar, todos: &[ToDo]) -> Afar {
    let mut all = afar.clone();
    for todo in todos.iter().filter(|todo| !afar.contains_key(&todo.key)) {
        if let Some(says) = teller(&todo.item) {
            all.insert(todo.key.clone(), says);
        }
    }
    all
}

/// The same of the to-dos `records` tell.
fn among(records: &[Value], afar: &Afar) -> Afar {
    let mut all = afar.clone();
    for record in records.iter().filter(|record| record["far"] != true) {
        let key = key_of(record).filter(|key| !afar.contains_key(*key));
        if let Some((key, says)) = key.zip(teller(&record["item"])) {
            all.insert(key.to_owned(), says);
        }
    }
    all
}

/// Who says the to-do `record` tells, as his done on it is kept by: a
/// far one's `of`, and the folder's session where it can be told.
pub(super) fn of(record: &Value) -> Option<String> {
    match record["of"].as_str() {
        Some(of) => Some(of.to_owned()),
        None => teller(&record["item"]).map(|says| says.of),
    }
}

/// What the journal is told of `done` on a to-do of the folder's sent
/// no more before it was known to reach its session.
pub(super) fn unsent(done: &Done) -> String {
    format!(
        "<6>the done given on {:?} is sent to the session {} no more, and no word had \
         come that the session took it: that session says the to-do in this machine's \
         folder no longer, or says it raised anew or asking otherwise. The file of the \
         person's word is as it was, and a done that stands there for what the to-do \
         says is sent anew",
        done.key, done.address
    )
}

/// What the file keeps a done on the to-do `says` says by.
fn saying(says: &Sayer) -> Saying<'_> {
    Saying {
        said: &says.said,
        done: says.known.as_deref(),
        raised: Some(says.since.as_str()).filter(|since| !since.is_empty()),
    }
}

/// Forgets each done on the folder's in `far` that `records` bear no
/// longer as he gave it, for the session that says its to-do now, and
/// has `sends` send it no more: his word is the file's, and a done he
/// took back there must reach no session. The journal is told of one
/// still owed whose to-do is listed no longer; one whose to-do stands
/// ended by his own word, or is owed anew as these are told.
fn forgotten(
    far: &mut BTreeMap<(String, String), Far>,
    sends: Option<&Sends>,
    records: &[Value],
    afar: &Afar,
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
            let says = teller(&record["item"])?;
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
            sends.say(&self::unsent(done));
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
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        forgotten(&mut far, sends.map(|sends| &**sends), records, afar);
        for record in records.iter_mut().filter(|record| record["far"] != true) {
            let Some(key) = key_of(record).filter(|key| !afar.contains_key(*key)) else {
                continue;
            };
            let key = key.to_owned();
            let his = &record["joel"];
            if his["said"] != "done" || his.get("current") == Some(&json!(false)) {
                continue;
            }
            let says = teller(&record["item"]);
            if his["anew"] == true {
                if sends.is_none() || says.is_none() {
                    record["joel"]["untold"] = json!(true);
                }
                continue;
            }
            let (Some(sends), Some(says), Some(at)) = (sends, says, his["at"].as_u64()) else {
                continue;
            };
            let place = (key, says.of.clone());
            let owed = |word: &Far| word.home && word.at == at && word.raised == says.raised;
            if far.get(&place).is_some_and(owed) || sends.owed().len() >= MOST {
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
        among(records, afar)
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
        self.filed_or_told(moved, "rehomed", || {
            format!(
                "the done given on {key:?} couldn't be moved to the raising its to-do says \
                 now in the file his word is kept in, so its row waits on the person again"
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
        self.filed_or_told(undone, "unhomed", || {
            format!(
                "the done given on {:?}, which its session turned back, couldn't be taken \
                 out of the file his word is kept in, so its row stays done",
                done.key
            )
        })
    }

    /// Whether the file took a change, `filed`; one it refused is told
    /// the journal as `line`, the first of its `kind` in a run.
    fn filed_or_told<R>(
        &self,
        filed: Result<bool, R>,
        kind: &'static str,
        line: impl FnOnce() -> String,
    ) -> bool {
        filed.unwrap_or_else(|_| {
            self.journal(kind, line);
            false
        })
    }
}
