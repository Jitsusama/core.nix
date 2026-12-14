//! Joel's word, the two asks the to-do daemon answers itself: on a to-do,
//! kept in settled.json (settle.rs), and on a look, kept in its own file
//! (looked.rs). The daemon's watches on them then tell every watch as they
//! tell any write, in no set order with the act's answer, since the write
//! is heard on the daemon's own thread. Everything else asked is answered
//! by daemon-serve from the records the daemon's loop hands it.
//!
//! His word on a to-do a session on another machine said (far.rs) is
//! kept here in memory alone, with who said that to-do. Such a session
//! can name any key, a quest of this machine's among them, and
//! settled.json is read by key, by the shell and by the agents: written
//! there, his done on its words would stand for the folder's to-do that
//! later takes the key, which would land done by a word he never gave
//! it. So a far to-do's record and each of its acts' asks say who says
//! it (`of`, [`sayer`]) and what it says (`said`); an act that names
//! one is kept here only while the to-do told under its key is still
//! that one's and still says what its row said, and is told only of
//! that saying of that one's to-do: never of the folder's, of another
//! session's that takes the key, nor of one the same session raises
//! anew. An act that names nobody is on the folder's, as
//! the shell asks of what it lists itself, and goes in the file whatever
//! is told under its key. The loop is woken to tell a word kept here,
//! as a write of the file wakes it.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use daemon_serve::asks::error;
use daemon_serve::serve::Own;
use serde_json::{Value, json};

use crate::interface::{Act, DOMAIN, LookSettled, act_of, look_settled_of};
use crate::looked::settle_look;
use crate::settle::{field_of, settle};
use crate::stream::{Settled, said};

/// What wakes the daemon's loop to tell the shell again.
pub type Wake = Box<dyn Fn() + Send + Sync>;

/// Joel's word on a to-do a session on another machine said: which
/// saying of the to-do it was given on, and what settled.json would
/// keep of it.
struct Far {
    raised: u64,
    field: &'static str,
    said: String,
    at: u64,
}

/// The to-dos as last told, by key, so an act finds what its to-do says,
/// and who says each of those sessions on other machines say; daemon-serve
/// holds every record too, but answers a daemon's own ask while it holds
/// them, so they're kept again here.
#[derive(Default)]
struct Told {
    to_dos: BTreeMap<String, Value>,
    afar: Afar,
}

/// What answers Joel's word: where it is kept, and what it is given on.
pub struct Acts {
    settled: Option<PathBuf>,
    looks: Option<PathBuf>,
    told: Mutex<Told>,
    /// Joel's word on the to-dos sessions on other machines said, by
    /// key and by who says the to-do, the last he gave on each. Only he
    /// adds one, an act at a time.
    far: Mutex<BTreeMap<(String, String), Far>>,
    /// What the journal was told this run, by kind, each kind once: of
    /// an act that names nobody kept on a key a session elsewhere says
    /// (`bare`), and of one refused for naming its to-do's sayer or its
    /// row's words in none (`unread`).
    journal: Mutex<BTreeMap<&'static str, String>>,
    wake: Wake,
}

/// Who says a to-do a session on another machine said; which saying of
/// it this is, the count that session gives (far.rs's `said`), 0 where
/// it gives none; whether that session is `named`: it gives both an
/// address and a name, so his done on its to-do has somewhere to be
/// told; and what the to-do says (stream.rs's `said`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sayer {
    pub of: String,
    pub raised: u64,
    pub named: bool,
    pub said: String,
}

impl Sayer {
    /// What the to-do's row shows, as its acts' asks carry it back: the
    /// count of this saying, then what the to-do says. A surface sends
    /// it as it was given and reads nothing in it.
    pub fn shown(&self) -> String {
        format!("{} {}", self.raised, self.said)
    }
}

/// The to-dos sessions on other machines say now, by key, with who says
/// each.
pub type Afar = BTreeMap<String, Sayer>;

/// Who says the to-do `item`, from its owner: the address its session
/// goes by, then the name the session says of itself. Both are the
/// session's own words as the node hands them on (mycelium's mesh.rs),
/// so this tells apart sessions that say different ones and no more: one
/// that says another's address and name is read as that one. A session
/// that says no address of an address's shape (far.rs hands one on
/// empty), or no name, isn't `named`: that half is empty, a done on its
/// to-do could be told to nobody, and two that say neither are one.
pub fn sayer(item: &Value) -> Sayer {
    let word = |name: &str| item["owner"][name].as_str().unwrap_or_default();
    let (address, session) = (word("address"), word("session"));
    Sayer {
        of: format!("{address}/{session}"),
        raised: item["said"].as_u64().unwrap_or(0),
        named: !address.is_empty() && !session.is_empty(),
        said: said(item),
    }
}

/// Marks each to-do's record whose key is in `afar` as one a session on
/// another machine says (`far`), which a reader can't tell from what
/// else it bears, and with who says it: on the record, and on the ask
/// of each of its acts beside what its row shows ([`Sayer::shown`]), so
/// an act says whose to-do it is on and which saying of it, in what
/// words, its row showed. One whose session
/// isn't named keeps only its put-off, which is his view alone: a done
/// on it could be told to nobody.
pub fn marked(records: &mut [Value], afar: &Afar) {
    for record in records {
        let key = record["key"]
            .as_str()
            .and_then(|key| key.strip_prefix("to-do:"));
        let Some(sayer) = key.and_then(|key| afar.get(key)) else {
            continue;
        };
        record["far"] = json!(true);
        let shown = sayer.shown();
        if let Some(acts) = record["acts"].as_array_mut().filter(|_| !sayer.named) {
            acts.retain(|act| act["ask"]["act"] == "notNow");
        }
        for act in record["acts"].as_array_mut().into_iter().flatten() {
            act["ask"]["of"] = json!(sayer.of);
            act["ask"]["said"] = json!(shown);
        }
        record["of"] = json!(sayer.of);
    }
}

impl Acts {
    /// What answers acts, keeping Joel's word on a to-do in `settled` and
    /// on a look in its file in `looks`, or refusing each where there's
    /// nowhere to keep it, and calling `wake` as his word on a to-do a
    /// session elsewhere said is kept, which no file's watch tells.
    pub fn new(settled: Option<PathBuf>, looks: Option<PathBuf>, wake: Wake) -> Arc<Self> {
        Arc::new(Acts {
            settled,
            looks,
            told: Mutex::default(),
            far: Mutex::new(BTreeMap::new()),
            journal: Mutex::default(),
            wake,
        })
    }

    /// Joel's word as the to-dos are told it now: `file`'s, settled.json's,
    /// for each key but those of `afar`, the to-dos sessions on other
    /// machines say now with who says each, and for those what he said
    /// here of that very saying of that very one's to-do: a done only
    /// while the to-do still says the words it was given on, and a
    /// put-off as the file's is told, current while it says the same.
    pub fn word(&self, file: &Settled, afar: &Afar) -> Settled {
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let mut here = Settled::default();
        for ((key, of), word) in &*far {
            let says = afar.get(key);
            let same = |says: &&Sayer| &says.of == of && says.raised == word.raised;
            let read = |says: &Sayer| word.field != "done" || says.said == word.said;
            if says.filter(same).is_some_and(read) {
                here.say(word.field, key, &word.said, word.at);
            }
        }
        file.beside(&here, afar)
    }

    /// Takes the records told, keeping the to-dos of them, and `afar`,
    /// which of their keys sessions on other machines say, with who.
    pub fn told(&self, records: &[Value], afar: &Afar) {
        let to_dos = records
            .iter()
            .filter_map(|record| {
                let key = record["key"].as_str()?;
                (DOMAIN.kind_of(key) == Some("to-do")).then(|| (key.to_owned(), record.clone()))
            })
            .collect();
        let afar = afar.clone();
        *self.told.lock().unwrap_or_else(PoisonError::into_inner) = Told { to_dos, afar };
    }

    /// What answers the daemon's own asks for daemon-serve: an act on a
    /// to-do or a look settled, and no other.
    pub fn own(self: &Arc<Self>) -> Own {
        let acts = Arc::clone(self);
        Box::new(move |said| {
            act_of(said)
                .map(|act| acts.acted(&act))
                .or_else(|| look_settled_of(said).map(|settled| acts.looked(&settled)))
        })
    }

    /// What a look settled is answered with, once its file is renamed into
    /// place, so no watch hears the look as it was after Joel is told done.
    fn looked(&self, settled: &LookSettled) -> Value {
        let Some(folder) = &self.looks else {
            return error(&Value::Null, "refused", "no looks folder here");
        };
        let at = i64::try_from(now_ms()).unwrap_or(i64::MAX);
        match settle_look(folder, &settled.look, &settled.state, &settled.how, at) {
            Ok(()) => json!({"done": true}),
            Err(refused) => error(&Value::Null, refused.code, &refused.message),
        }
    }

    /// What an act on a to-do is answered with, once Joel's word is kept:
    /// done, or why not. Its id is daemon-serve's to give.
    fn acted(&self, act: &Act) -> Value {
        let item = &act.item;
        let told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(record) = told.to_dos.get(&format!("to-do:{item}")) else {
            let gone = format!(
                "no to-do {item} is told here now, so nothing was kept: where its row \
                 still stands once the list is read again, press it there"
            );
            return error(&Value::Null, "unknown-item", &gone);
        };
        let now = said(&record["item"]);
        let Some(of) = &act.of else {
            // What its row said is named only with who says the to-do:
            // one without the other is no act on the folder's.
            if act.said.is_some() {
                return self.unread(item);
            }
            return self.filed(act, &now, told.afar.contains_key(item));
        };
        let shown = act.said.as_deref().unwrap_or_default();
        if of.is_empty() || shown.is_empty() {
            return self.unread(item);
        }
        let says = told.afar.get(item).filter(|says| &says.of == of);
        let Some(says) = says.filter(|says| says.shown() == shown) else {
            let changed = format!(
                "{item} is no longer the to-do that was shown, so nothing was kept: its row \
                 as it reads now shows what can be done with it"
            );
            return error(&Value::Null, "changed", &changed);
        };
        match field_of(&act.word) {
            Ok("done") if !says.named => {
                let nobody = format!(
                    "no done is taken on {item}, whose session gives no address and name a \
                     done could be told to, so nothing was kept: ask with the act notNow"
                );
                error(&Value::Null, "bad-act", &nobody)
            }
            Ok(field) => {
                let word = Far {
                    raised: says.raised,
                    field,
                    said: now,
                    at: now_ms(),
                };
                let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
                far.insert((item.clone(), of.clone()), word);
                drop(far);
                (self.wake)();
                json!({"done": true})
            }
            Err(refused) => error(&Value::Null, refused.code, &refused.message),
        }
    }

    /// What an act that names nobody is answered with: it is on the
    /// folder's to-do, by whoever lists it, and goes in the file. Its key
    /// may still be told as a session's elsewhere (`afar`), the folder's
    /// not yet read, which the journal is told of, once a run.
    fn filed(&self, act: &Act, now: &str, afar: bool) -> Value {
        let item = &act.item;
        let Some(path) = &self.settled else {
            return error(&Value::Null, "refused", "nowhere to keep Joel's word");
        };
        match settle(path, &act.word, item, now, now_ms()) {
            Ok(()) => {
                if afar {
                    self.journal("bare", || {
                        format!(
                            "an act that names nobody was kept in settled.json for {item:?}, \
                             a key a session on another machine says now, so it holds for \
                             the folder's to-do of that key and not for that session's; no \
                             more of these are told of until the to-do daemon starts again"
                        )
                    });
                }
                json!({"done": true})
            }
            Err(refused) => error(&Value::Null, refused.code, &refused.message),
        }
    }

    /// Tells the journal the first line of `kind` this run, and no later
    /// one of that kind.
    fn journal(&self, kind: &'static str, line: impl FnOnce() -> String) {
        let mut told = self.journal.lock().unwrap_or_else(PoisonError::into_inner);
        if let Entry::Vacant(first) = told.entry(kind) {
            eprintln!("<4>{}", first.insert(line()));
        }
    }

    /// The refusal of an act that names who says its to-do, or what its
    /// row said, in no words, or one of the two and not the other: a
    /// fault of what sent it, which no press mends. The journal is told
    /// of the first in a run.
    fn unread(&self, item: &str) -> Value {
        self.journal("unread", || {
            format!(
                "an act on {item:?} named who says the to-do, or what its row said, in no \
                 words and was refused, which is a fault of what sent it: both are sent as \
                 the to-do's record gives them; no more of these are told of until the \
                 to-do daemon starts again"
            )
        });
        let unread = format!(
            "the act on {item} named who says the to-do, or what its row said, in no words, \
             so nothing was kept: no press mends it, and what sent it must send both as \
             the to-do's record gives them"
        );
        error(&Value::Null, "bad-ask", &unread)
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

#[cfg(test)]
mod tests;
