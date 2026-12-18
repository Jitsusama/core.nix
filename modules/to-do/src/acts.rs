//! Joel's word, the two asks the to-do daemon answers itself: on a to-do,
//! kept in settled.json (settle.rs), and on a look, kept in its own file
//! (looked.rs). A put-off of his on a to-do, and his clear on one
//! (acts/clear.rs), are taken back by acts of their own
//! (acts/back.rs). The daemon's watches on them then tell every watch as they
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
//! it. So a far to-do's record says that it is one (`far`) and who
//! says it (`of`, [`sayer`]), and each of its acts' asks says that and
//! what its row shows (`said`: the count of that saying, then its
//! words); an act that names them is kept here only while the to-do told
//! under its key is still that one's and still shows what its row did,
//! and is told only of that saying of that one's to-do: never of the
//! folder's, of another session's that takes the key, nor of one the
//! same session raises anew, but for a done no session is known to
//! have taken, which is borne on to a saying that asks the same
//! (acts/borne.rs). A done holds while the saying's words
//! stay, whether or not the to-do has turned ready since; where its
//! session gives no address and name, only a put-off is taken. An act
//! that names nobody is on the folder's, as the shell asks of what it
//! lists itself, and goes in the file whatever is told under its key;
//! his done there is owed that to-do's session too, and kept here
//! for it, marked as the folder's (acts/home.rs).
//! The loop is woken to tell a word kept here, as a write of the file
//! wakes it.
//!
//! A done kept here is owed the session that said the to-do, and is
//! handed to it through the node (sends.rs, owed.rs). One still not
//! handed over a minute on is told as his word no longer: its to-do
//! waits again, its record saying the done is `owed`, and a done there
//! sends it anew. One handed over awaits its session's word, and one
//! that session turns back waits again too, saying why (acts/turned.rs).
//!
//! The launcher says here, too, each row of such a to-do it drew
//! (`drawn`), by the same names its acts bear, and only on that word is
//! the to-do's session told that it is laid at the person's side
//! (laid.rs): never as the to-do is read or told, which draws nothing.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use daemon_serve::asks::error;
use daemon_serve::serve::Own;
use serde_json::{Value, json};

use crate::interface::{Act, DOMAIN, Drawn, LookSettled, act_of, drawn_of, look_settled_of};
use crate::laid::Lays;
use crate::looked::{iso, settle_look};
use crate::owed::Done;
use crate::sends::{self, Sends};
use crate::settle::{CLEARED, Saying, field_of, settle};
use crate::stream::{SAID, Settled, done_word, said};
use crate::tells::Tells;

/// What wakes the daemon's loop to tell the shell again.
pub type Wake = Box<dyn Fn() + Send + Sync>;

/// Joel's word on a to-do a session on another machine said: which
/// saying of the to-do it was given on, and what settled.json would
/// keep of it; how that to-do was `known` done then, where it said;
/// `since` when its session said it waited, where he gave this word
/// in this run of the daemon; whether it is a done `borne` on to
/// a saying he never pressed (acts/borne.rs); and whether it is his
/// done on a to-do of this machine's folder (`home`, acts/home.rs).
struct Far {
    raised: u64,
    field: &'static str,
    said: String,
    at: u64,
    known: Option<String>,
    since: Option<String>,
    borne: bool,
    home: bool,
}

impl Far {
    /// His done on the to-do `key` that `of` says, as it is owed.
    fn done(&self, key: &str, of: &str) -> Done {
        Done {
            key: key.to_owned(),
            of: of.to_owned(),
            address: of.split('/').next().unwrap_or_default().to_owned(),
            raised: self.raised,
            at: self.at,
        }
    }
}

/// His done on a to-do a session on another machine said, as it is kept
/// beside that to-do on this machine's disk (far/kept.rs), so it holds
/// through the daemon starting again: which saying it was given on, in
/// what words, when, whether it is still `owed` its session and
/// `rests`, that session having ended, the `id` its send bore
/// where it was handed over and awaits its session's word, how its
/// to-do was `known` done, and whether it was `borne` on to that
/// saying (acts/borne.rs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    pub key: String,
    pub of: String,
    pub raised: u64,
    pub said: String,
    pub at: u64,
    pub owed: bool,
    pub rests: bool,
    pub id: Option<String>,
    pub known: Option<String>,
    pub borne: bool,
}

/// Owes `done` its session through `sends`, resting where that session
/// has `ended`; where that lets one go to keep to the most, the journal
/// is told and his word on it forgotten.
fn owe(far: &mut BTreeMap<(String, String), Far>, sends: &Sends, done: Done, ended: bool) {
    if let Some(let_go) = sends.owe(done, ended) {
        sends.say(&sends::let_go(&let_go));
        far.remove(&(let_go.key, let_go.of));
    }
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
    /// His clears on those to-dos, kept in a file of their own
    /// (acts/clear.rs); held after `far` where both are.
    cleared: Mutex<clear::Book>,
    /// What the journal was told this run, by kind, each kind once: of
    /// an act that names nobody kept on a key a session elsewhere says
    /// (`bare`), and of one refused for naming its to-do's sayer or its
    /// row's words in none (`unread`).
    journal: Mutex<BTreeMap<&'static str, String>>,
    /// What hands his done on a far to-do to its session, where the
    /// daemon follows a node.
    sends: OnceLock<Arc<Sends>>,
    /// What tells a far to-do's session that the launcher drew its
    /// row, where the daemon follows a node.
    lays: OnceLock<Arc<Lays>>,
    /// What tells a to-do's owner that he cleared it (acts/owner.rs).
    tells: OnceLock<Arc<Tells>>,
    /// Which session has each hypha loaded, as last given
    /// (acts/passed.rs): a done isn't laid to rest while one does.
    holds: Mutex<Holds>,
    /// Each to-do whose session turned his done back and that waits on
    /// him again for it (acts/turned.rs).
    turned: Mutex<Vec<Turned>>,
    wake: Wake,
}

/// Who says a to-do a session on another machine said; which saying of
/// it this is, the count that session gives (far.rs's `said`), 0 where
/// it gives none; whether that session is `named`: it gives both an
/// address and a name, so his done on its to-do has somewhere to be
/// told; whether it is `gone`, ended as the node says it, so nothing
/// reaches it; what the to-do says (stream.rs's `said`); how it is
/// `known` done, where it says (stream.rs's `done_word`); and `since`
/// when it waits, as its session says it (`raisedAt`), empty where
/// it says none; and whether it says a to-do of this machine's folder
/// (`home`, acts/home.rs), which only his done on the folder's is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sayer {
    pub of: String,
    pub raised: u64,
    pub named: bool,
    pub gone: bool,
    pub said: String,
    pub known: Option<String>,
    pub since: String,
    pub home: bool,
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
        gone: word("state") == "ended",
        said: said(item),
        known: done_word(item),
        since: item["raisedAt"].as_str().unwrap_or_default().to_owned(),
        home: false,
    }
}

/// A saying's words (stream.rs's `said`) without whether the to-do is
/// ready, which its session's harness turns under one saying: his done
/// holds through that.
fn steady(said: &str) -> String {
    let Ok(mut words) = serde_json::from_str::<Vec<Value>>(said) else {
        return said.to_owned();
    };
    let ready = SAID.iter().position(|name| *name == "ready");
    if let Some(ready) = ready.filter(|ready| *ready < words.len()) {
        words.remove(ready);
    }
    Value::Array(words).to_string()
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
        // One served without the launcher's words has no acts, and
        // gains none here.
        if let Some(acts) = record.get_mut("acts").and_then(Value::as_array_mut) {
            if !sayer.named {
                acts.retain(|act| act["ask"]["act"] == "notNow");
            }
            for act in acts {
                act["ask"]["of"] = json!(sayer.of);
                act["ask"]["said"] = json!(shown);
            }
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
            cleared: Mutex::default(),
            journal: Mutex::default(),
            sends: OnceLock::new(),
            lays: OnceLock::new(),
            tells: OnceLock::new(),
            holds: Mutex::default(),
            turned: Mutex::default(),
            wake,
        })
    }

    /// Has the session of a far to-do whose row the launcher says it
    /// drew told so by `lays` from now on; the first given stays.
    pub fn laying(&self, lays: Arc<Lays>) {
        let _ = self.lays.set(lays);
    }

    /// Has a done kept on a far to-do handed to its session by `sends`
    /// from now on; the first given stays.
    pub fn sending(&self, sends: Arc<Sends>) {
        let _ = self.sends.set(sends);
    }

    /// Takes that the node said the session going by `address` again,
    /// so a done owed it is sent sooner, and a word that its to-do is
    /// laid.
    pub fn reached(&self, address: &str) {
        if let Some(sends) = self.sends.get() {
            sends.reached(address);
        }
        if let Some(lays) = self.lays.get() {
            lays.reached(address);
        }
        if let Some(tells) = self.tells.get() {
            tells.reached(address);
        }
    }

    /// Each done of his on a to-do a session elsewhere said, as it
    /// stands now, for far/kept.rs to keep beside its to-do.
    pub fn answered(&self) -> Vec<Answered> {
        let owed = self.sends.get().map(|sends| sends.owed());
        let owed = owed.unwrap_or_default();
        let awaited = self.sends.get().map(|sends| sends.awaited());
        let awaited = awaited.unwrap_or_default();
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let dones = far.iter().filter(|(_, word)| word.field == "done");
        // The folder's is kept in the file of his word, never here.
        let answered = dones
            .filter(|(_, word)| !word.home)
            .map(|((key, of), word)| {
                let its = |(done, _): &&(Done, bool)| (&done.key, &done.of) == (key, of);
                let rests = owed.iter().find(its).map(|(_, rests)| *rests);
                let awaits = |(done, _): &&(Done, String)| (&done.key, &done.of) == (key, of);
                let id = awaited.iter().find(awaits).map(|(_, id)| id.clone());
                Answered {
                    key: key.clone(),
                    of: of.clone(),
                    raised: word.raised,
                    said: word.said.clone(),
                    at: word.at,
                    owed: rests.is_some(),
                    rests: rests.unwrap_or(false),
                    id,
                    known: word.known.clone(),
                    borne: word.borne,
                }
            });
        answered.collect()
    }

    /// Takes his dones kept from before the daemon started: each is his
    /// word again, and one that was still owed its session is owed it
    /// again, resting until the to-dos are next told, which says whose
    /// session has ended and whose is sent to; one that was handed over
    /// awaits its session's word again.
    pub fn restore(&self, answered: &[Answered]) {
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        for one in answered {
            let word = Far {
                raised: one.raised,
                field: "done",
                said: one.said.clone(),
                at: one.at,
                known: one.known.clone(),
                since: None,
                borne: one.borne,
                home: false,
            };
            let done = word.done(&one.key, &one.of);
            far.insert((one.key.clone(), one.of.clone()), word);
            let Some(sends) = self.sends.get() else {
                continue;
            };
            match &one.id {
                _ if one.owed => owe(&mut far, sends, done, true),
                Some(id) => sends.awaits(done, id.clone()),
                None => {}
            }
        }
    }

    /// Which dones are owed their sessions for so long that their rows
    /// are back (sends.rs), by key and by who says the to-do.
    fn late(&self) -> Vec<(String, String)> {
        let late = self.sends.get().map(|sends| sends.late());
        late.unwrap_or_default()
    }

    /// Makes `records` ready to tell and takes them as told: each to-do
    /// of `afar` marked as one said elsewhere ([`marked`]), each giving
    /// the ask that clears it or takes his word on it back, his done on
    /// one of the folder's owed its session (acts/home.rs), one whose
    /// done is owed and late, rests or awaits its session's word saying
    /// so, and all of them kept for the acts to come.
    pub fn tell(&self, records: &mut [Value], afar: &Afar) {
        marked(records, afar);
        back::offered(records, afar);
        self.owners(records, afar);
        let all = self.homing(records, afar);
        self.owing(records, &all);
        self.rested(records, afar);
        self.awaited(records, afar);
        self.turning(records);
        self.told(records, afar, &all);
    }

    /// Marks each record whose done is owed its session and late with
    /// `owed`: since when he gave it, and on which machine that session
    /// runs where the node says one. The launcher reads that as his
    /// done kept: its row stays away and History says it hasn't reached
    /// its session (WaitingAfar.js), so only the saying his done stands
    /// on, in the words it stands on, is marked. A done asked on that
    /// record all the same sends it anew. One whose session has ended
    /// is owed the session that has its hypha loaded (acts/passed.rs)
    /// and is marked while one has, with no machine, the ended
    /// session's not being where it goes; while none has, it rests and
    /// says that. One borne on to a saying he never pressed
    /// (acts/borne.rs) stands on that saying and is marked as any is:
    /// a done that reached no session is never read as plain done.
    fn owing(&self, records: &mut [Value], afar: &Afar) {
        let late = self.late();
        if late.is_empty() {
            return;
        }
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let holds = self.holds.lock().unwrap_or_else(PoisonError::into_inner);
        for record in records {
            let key = record["key"]
                .as_str()
                .and_then(|key| key.strip_prefix("to-do:"));
            let (Some(key), Some(of)) = (key, home::of(record)) else {
                continue;
            };
            let passed = |says: &&Sayer| !says.gone || !passed::unheld(&holds, key);
            let Some(says) = afar.get(key).filter(|says| says.of == of).filter(passed) else {
                continue;
            };
            let at = (key.to_owned(), of);
            let word = far.get(&at).filter(|word| word.field == "done");
            let answered = word.filter(|word| {
                says.raised == word.raised && steady(&says.said) == steady(&word.said)
            });
            let Some(word) = answered.filter(|_| late.contains(&at)) else {
                continue;
            };
            let mut owed = json!({"since": iso(i64::try_from(word.at).unwrap_or(0))});
            let machine = record["item"]["owner"]["machine"].as_str();
            if let Some(machine) = machine.filter(|_| !says.gone) {
                owed["machine"] = json!(machine);
            }
            record["owed"] = owed;
        }
    }

    /// Joel's word as the to-dos are told it now: `file`'s, settled.json's,
    /// for each key but those of `afar`, the to-dos sessions on other
    /// machines say now with who says each, and for those what he said
    /// here of that very saying of that very one's to-do: a done only
    /// while the to-do still says the words it was given on, ready or
    /// not, and not while it is owed its session and late, unless that
    /// session has ended, whose to-do stays done however long his done
    /// is owed the session that has its hypha loaded, or the done was
    /// borne on to that saying (acts/borne.rs); and a put-off as
    /// the file's is told, current while it says the same. His clear on
    /// one is told beside them, of whichever saying of that one's.
    pub fn word(&self, file: &Settled, afar: &Afar) -> Settled {
        let late = self.late();
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let mut here = Settled::default();
        for (at, word) in &*far {
            let (key, of) = at;
            let done = word.field == "done";
            let says = afar.get(key);
            let same = |says: &&Sayer| &says.of == of && says.raised == word.raised;
            let read = |says: &Sayer| !done || steady(&says.said) == steady(&word.said);
            let back = |says: &Sayer| done && late.contains(at) && !says.gone && !word.borne;
            if (says.filter(same)).is_some_and(|says| read(says) && !back(says)) {
                here.say(word.field, key, &word.said, word.at);
            }
        }
        let cleared = self.cleared.lock().unwrap_or_else(PoisonError::into_inner);
        cleared.say(&mut here, afar);
        file.beside(&here, afar)
    }

    /// Takes the records told, keeping the to-dos of them, and `afar`,
    /// which of their keys sessions on other machines say, with who;
    /// `all` says the folder's too, whose sessions a done is owed.
    fn told(&self, records: &[Value], afar: &Afar, all: &Afar) {
        let to_dos = records
            .iter()
            .filter_map(|record| {
                let key = record["key"].as_str()?;
                (DOMAIN.kind_of(key) == Some("to-do")).then(|| (key.to_owned(), record.clone()))
            })
            .collect();
        // A done is owed only while its session still says that saying
        // of the to-do in the words he answered: one it says no longer
        // has taken it or is gone, and one worded otherwise under the
        // same count was never what he pressed done on.
        if let Some(sends) = self.sends.get() {
            // His word is held before the sender's book is read, as an
            // act holds the two, so no act of his lands between what is
            // let go here and what is forgotten of it.
            let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
            let says = |done: &Done| all.get(&done.key).filter(|says| says.of == done.of);
            let unsent = sends.keep(|done| {
                let word = far.get(&(done.key.clone(), done.of.clone()));
                says(done).zip(word).is_some_and(|(says, word)| {
                    let same = steady(&says.said) == steady(&word.said);
                    says.home == word.home && says.raised == done.raised && same
                })
            });
            // One that ends without reaching its session is his word no
            // longer: were it kept, a to-do left out of one telling and
            // said again after would be told done with nothing sent and
            // no row to come back.
            for done in unsent {
                let word = far.remove(&(done.key.clone(), done.of.clone()));
                sends.say(&home::unsent(word.is_some_and(|word| word.home), &done));
            }
            // A session that has ended takes nothing: what is owed it
            // rests, sent nowhere and still his word, as a done given
            // once it had ended does, and is sent as before once that
            // session runs again under the saying he answered. One whose
            // hypha another session has loaded is owed that session
            // (acts/passed.rs) and doesn't rest.
            let holds = self.holds.lock().unwrap_or_else(PoisonError::into_inner);
            sends.rest(|done| {
                says(done).is_some_and(|says| says.gone) && passed::holder(&holds, done).is_none()
            });
            drop(holds);
            drop(far);
        }
        // A word that a to-do is laid is owed only while its session
        // still says the saying the launcher drew, and rests while that
        // session has ended.
        if let Some(lays) = self.lays.get() {
            let says = |laid: &Done| {
                let says = afar.get(&laid.key);
                says.filter(|says| says.of == laid.of && says.raised == laid.raised)
            };
            lays.keep(|laid| says(laid).is_some());
            lays.rest(|laid| says(laid).is_some_and(|says| says.gone));
        }
        let afar = afar.clone();
        *self.told.lock().unwrap_or_else(PoisonError::into_inner) = Told { to_dos, afar };
    }

    /// What answers the daemon's own asks for daemon-serve: an act on a
    /// to-do, a look settled or a row drawn, and no other.
    pub fn own(self: &Arc<Self>) -> Own {
        let acts = Arc::clone(self);
        Box::new(move |said| {
            act_of(said)
                .map(|act| acts.acted(&act))
                .or_else(|| look_settled_of(said).map(|settled| acts.looked(&settled)))
                .or_else(|| drawn_of(said).map(|drawn| acts.drawn(&drawn)))
        })
    }

    /// What the launcher's word that it drew a far to-do's row is
    /// answered with: taken, where the to-do told under that key is
    /// still the one named and still shows what the row did, or why
    /// not. Its session is then owed the word that the to-do is laid
    /// at the person's side (laid.rs), once for that saying, where it
    /// gives an address and a name to be told by and a count of the
    /// saying, which a harness takes no such word without.
    fn drawn(&self, drawn: &Drawn) -> Value {
        let item = &drawn.item;
        let told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        if !told.to_dos.contains_key(&format!("to-do:{item}")) {
            let gone = format!(
                "no to-do {item} is told here now, so its session is told nothing: say its \
                 row drawn again where it still stands once the list is read again"
            );
            return error(&Value::Null, "unknown-item", &gone);
        }
        if drawn.of.is_empty() || drawn.said.is_empty() {
            let unread = format!(
                "the word that {item} is drawn named who says the to-do, or what its row \
                 shows, in no words, so its session is told nothing: send both as the \
                 to-do's record gives them in its acts' asks"
            );
            return error(&Value::Null, "bad-ask", &unread);
        }
        let says = told.afar.get(item).filter(|says| says.of == drawn.of);
        let Some(says) = says.filter(|says| says.shown() == drawn.said) else {
            let changed = format!(
                "{item} is no longer the to-do that was drawn, so its session is told \
                 nothing: say its row drawn as it reads now"
            );
            return error(&Value::Null, "changed", &changed);
        };
        if let Some(lays) = self.lays.get().filter(|_| says.named && says.raised > 0) {
            let laid = Done {
                key: item.clone(),
                of: says.of.clone(),
                address: says.of.split('/').next().unwrap_or_default().to_owned(),
                raised: says.raised,
                at: 0,
            };
            lays.drawn(laid, says.gone);
        }
        json!({"drawn": true})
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
        let told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(taken) = back::taken_by(&act.word) {
            return self.back(taken, act, &told);
        }
        let answer = self.given(act, &told);
        clear::heard(act, &answer);
        answer
    }

    /// What his word `act` gives on a to-do is answered with, among
    /// the to-dos as last `told`.
    fn given(&self, act: &Act, told: &Told) -> Value {
        let item = &act.item;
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
            let done = done_word(&record["item"]);
            let done = done.as_deref();
            let raised = record["item"].get("raisedAt").and_then(Value::as_str);
            let now = Saying {
                said: &now,
                done,
                raised,
            };
            return self.filed(act, now, told.afar.contains_key(item));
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
            Ok(CLEARED) => self.clear_afar(item, says, now),
            Ok(field) => self.kept(item, says, field, now),
            Err(refused) => error(&Value::Null, refused.code, &refused.message),
        }
    }

    /// Keeps his word `field` on the to-do `item` of `says`, which says
    /// `said` now, and answers done. A done is owed its session too
    /// (sends.rs), resting while that session is gone, which nothing
    /// reaches; a put-off is his view alone, and ends a done owed before it. One
    /// let go to keep to the most owed is his word no longer, so its
    /// to-do waits again.
    fn kept(&self, item: &str, says: &Sayer, field: &'static str, said: String) -> Value {
        let at = now_ms();
        let word = Far {
            raised: says.raised,
            field,
            said,
            at,
            known: says.known.clone(),
            since: Some(says.since.clone()),
            borne: false,
            home: false,
        };
        let owed = (field == "done").then(|| word.done(item, &says.of));
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        far.insert((item.to_owned(), says.of.clone()), word);
        if let Some(sends) = self.sends.get() {
            sends.keep(|done| (done.key.as_str(), &done.of) != (item, &says.of));
            if let Some(done) = owed {
                home::room(&mut far, sends);
                owe(&mut far, sends, done, says.gone);
            }
        }
        drop(far);
        (self.wake)();
        json!({"done": true})
    }

    /// What an act that names nobody is answered with: it is on the
    /// folder's to-do, by whoever lists it, and goes in the file. Its key
    /// may still be told as a session's elsewhere (`afar`), the folder's
    /// not yet read, which the journal is told of, once a run.
    fn filed(&self, act: &Act, now: Saying, afar: bool) -> Value {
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
                 words, or named one of the two and not the other, and was refused, which \
                 is a fault of what sent it: both are sent as the to-do's record gives \
                 them, and neither where it gives none; no more of these are told of \
                 until the to-do daemon starts again"
            )
        });
        let unread = format!(
            "the act on {item} named who says the to-do, or what its row said, in no words, \
             or named one of the two and not the other, so nothing was kept: no press \
             mends it, and what sent it must send both as the to-do's record gives them, \
             and neither where it gives none"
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

mod back;
mod borne;
mod clear;
mod home;
mod owner;
mod passed;
mod turned;
pub use passed::Holds;
pub use turned::{Turned, receipts};

#[cfg(test)]
mod tests;
