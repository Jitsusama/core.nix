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

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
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
/// and the keys of those sessions on other machines say; daemon-serve
/// holds every record too, but answers a daemon's own ask while it holds
/// them, so they're kept again here.
#[derive(Default)]
struct Told {
    to_dos: BTreeMap<String, Value>,
    afar: BTreeSet<String>,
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

/// Who says a to-do a session on another machine said, and which saying
/// of it this is, counted by that session from one (far.rs's `said`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sayer {
    pub of: String,
    pub raised: u64,
}

/// The to-dos sessions on other machines say now, by key: who says
/// each, or none for one that can be told apart from nobody.
pub type Afar = BTreeMap<String, Option<Sayer>>;

/// Who says the to-do `item`, from its owner: the address its session
/// goes by, then the name the session says of itself. Both are the
/// session's own words as the node hands them on (mycelium's mesh.rs),
/// so this tells apart sessions that say different ones and no more: one
/// that says another's address and name is read as that one. None where
/// its session says no address of an address's shape or no name: such a
/// to-do is told apart from nobody's and could be answered to nobody, so
/// it is listed and offers no act.
pub fn sayer(item: &Value) -> Option<Sayer> {
    let word = |name: &str| item["owner"][name].as_str().filter(|word| !word.is_empty());
    let of = format!("{}/{}", word("address")?, word("session")?);
    let raised = item["said"].as_u64().unwrap_or(0);
    Some(Sayer { of, raised })
}

/// Marks each to-do's record whose key is in `afar` with who says it:
/// on the record, and on the ask of each of its acts beside what the
/// to-do says now, so an act says whose to-do it is on and what its row
/// showed. One nobody can be named for loses its acts.
pub fn marked(records: &mut [Value], afar: &Afar) {
    for record in records {
        let key = record["key"]
            .as_str()
            .and_then(|key| key.strip_prefix("to-do:"));
        let Some(sayer) = key.and_then(|key| afar.get(key)) else {
            continue;
        };
        let Some(sayer) = sayer else {
            if let Some(fields) = record.as_object_mut() {
                fields.remove("acts");
            }
            continue;
        };
        let shown = said(&record["item"]);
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
    /// here of that very saying of that very one's to-do.
    pub fn word(&self, file: &Settled, afar: &Afar) -> Settled {
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let mut here = Settled::default();
        for ((key, of), word) in &*far {
            let says = afar.get(key).and_then(Option::as_ref);
            if says.is_some_and(|says| &says.of == of && says.raised == word.raised) {
                here.say(word.field, key, &word.said, word.at);
            }
        }
        file.beside(&here, afar)
    }

    /// Takes the records told, keeping the to-dos of them, and which of
    /// their keys `afar` has sessions on other machines saying.
    pub fn told(&self, records: &[Value], afar: &Afar) {
        let to_dos = records
            .iter()
            .filter_map(|record| {
                let key = record["key"].as_str()?;
                (DOMAIN.kind_of(key) == Some("to-do")).then(|| (key.to_owned(), record.clone()))
            })
            .collect();
        let afar = afar.keys().cloned().collect();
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
                "no to-do {item} is listed here by now, so nothing was kept: its row goes \
                 as the list is read again, and no press is owed on it"
            );
            return error(&Value::Null, "unknown-item", &gone);
        };
        let now = said(&record["item"]);
        let Some(of) = &act.of else {
            return self.filed(act, &now, told.afar.contains(item));
        };
        let shown = act.said.as_deref().unwrap_or_default();
        if of.is_empty() || shown.is_empty() {
            return self.unread(item);
        }
        if record["of"].as_str() != Some(of) || shown != now {
            let changed = format!(
                "{item} is no longer the to-do that was shown, so nothing was kept: press it \
                 again on the row as it reads now"
            );
            return error(&Value::Null, "changed", &changed);
        }
        match field_of(&act.word) {
            Ok(field) => {
                let word = Far {
                    raised: record["item"]["said"].as_u64().unwrap_or(0),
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
                            "an act that names nobody was kept in settled.json for {item}, a \
                             key a session on another machine says now, so it holds for the \
                             folder's to-do of that key and not for that session's; no more \
                             of these are told of until the to-do daemon starts again"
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
    /// row said, in no words: a fault of what sent it, which no press
    /// mends, so the journal is told of it, once a run.
    fn unread(&self, item: &str) -> Value {
        self.journal("unread", || {
            format!(
                "an act on {item} named who says the to-do, or what its row said, in no \
                 words and was refused, which is a fault of what sent it: both are sent as \
                 the to-do's record gives them; no more of these are told of until the \
                 to-do daemon starts again"
            )
        });
        let unread = format!(
            "the act on {item} named who says the to-do, or what its row said, in no words, \
             so nothing was kept: no press mends it, and the to-do daemon's journal says so \
             for whoever keeps what sent it"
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
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::stream::{records, settled};
    use crate::todo::{ToDo, in_file};

    /// Who says the to-do a session elsewhere says in these cases.
    const SKIFF: &str = "SKIFF1/s-skiff";

    /// What wakes nothing.
    fn unwoken() -> Wake {
        Box::new(|| ())
    }

    /// One to-do of Q a session elsewhere says, one of the folder's, and
    /// one said by a session nobody can name.
    fn both() -> Vec<ToDo> {
        in_file(
            r#"{"quest":"Q","items":[
            {"id":"far","title":"Said elsewhere","ready":true,"said":1,
             "owner":{"address":"SKIFF1","session":"s-skiff"}},
            {"id":"home","title":"The folder's","ready":true},
            {"id":"lost","title":"Said by nobody","ready":true,
             "owner":{"address":"","session":"s-lost"}}]}"#,
        )
    }

    /// SKIFF's saying of the far to-do, counted `raised`.
    fn skiff(raised: u64) -> Sayer {
        let of = SKIFF.to_owned();
        Sayer { of, raised }
    }

    /// Who says each to-do a session elsewhere says: the far one by
    /// `says`, and the lost one by nobody.
    fn afar_as(says: Option<Sayer>) -> Afar {
        BTreeMap::from([("Q:far".to_owned(), says), ("Q:lost".to_owned(), None)])
    }

    /// The same, the far one by SKIFF's first saying of it.
    fn afar() -> Afar {
        afar_as(Some(skiff(1)))
    }

    /// A to-do's record as it is told before it is marked, with one act.
    fn told_as(todo: &ToDo) -> Value {
        let ask = json!({"ask": "act", "act": "done", "item": todo.key});
        json!({"key": format!("to-do:{}", todo.key), "item": todo.item,
            "acts": [{"key": "verb:on:waiting:done", "ask": ask}]})
    }

    /// What the far to-do's row says, as its acts' asks carry it.
    fn shown() -> String {
        said(&both()[0].item)
    }

    /// The acts keeping Joel's word at `path`, told the three to-dos as
    /// `afar` marks them, and the count of their wakes.
    fn told_both(path: &Path) -> (Arc<Acts>, Arc<AtomicUsize>) {
        let woken = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&woken);
        let wake: Wake = Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        let acts = Acts::new(Some(path.to_owned()), None, wake);
        let mut told: Vec<Value> = both().iter().map(told_as).collect();
        marked(&mut told, &afar());
        acts.told(&told, &afar());
        (acts, woken)
    }

    /// What `acts` answers the act `act` on `item`, naming who says the
    /// to-do and what its row said where `named` gives them: whether it
    /// is done, and its refusal's code.
    fn asked(
        acts: &Arc<Acts>,
        act: &str,
        item: &str,
        named: Option<(&str, &str)>,
    ) -> (Value, Value) {
        let mut ask = json!({"id": 2, "ask": "act", "act": act, "item": item});
        if let Some((of, said)) = named {
            ask["of"] = json!(of);
            ask["said"] = json!(said);
        }
        let answer = acts.own()(&ask).unwrap_or_default();
        (answer["done"].clone(), answer["error"]["code"].clone())
    }

    /// What `settled` has the to-do `key` of `todos` told of Joel's word.
    fn joels(todos: &[ToDo], settled: &Settled, key: &str) -> Value {
        let records = records(todos, &BTreeMap::new(), &[], settled, None);
        let record = records.iter().find(|record| record["key"] == key);
        record.map_or(Value::Null, |record| record["joel"].clone())
    }

    /// Joel's word on the far to-do as it is told beside `file`'s, where
    /// `afar` says who says each to-do a session elsewhere says.
    fn far(acts: &Acts, file: &Settled, afar: &Afar) -> Value {
        joels(&both(), &acts.word(file, afar), "to-do:Q:far")
    }

    #[test]
    fn his_word_on_a_to_do_said_elsewhere_is_kept_here_and_in_no_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let (acts, woken) = told_both(&path);
        let shown = shown();
        let skiffs = Some((SKIFF, shown.as_str()));
        let none = Settled::default();
        let done = (json!(true), Value::Null);
        assert_eq!(
            far(&acts, &none, &afar()),
            Value::Null,
            "nothing before he says it"
        );
        assert_eq!(
            asked(&acts, "done", "Q:far", skiffs),
            done,
            "his done on it"
        );
        assert_eq!(
            (
                path.exists(),
                woken.load(Ordering::SeqCst),
                &far(&acts, &none, &afar())["said"]
            ),
            (false, 1, &json!("done")),
            "is in no file, wakes the loop to tell it, and is told of that session's to-do"
        );
        let other = Sayer {
            of: "OTHER1/s-other".to_owned(),
            raised: 1,
        };
        assert_eq!(
            [
                far(&acts, &none, &afar_as(Some(other))),
                far(&acts, &none, &afar_as(Some(skiff(2)))),
                far(&acts, &none, &afar_as(None)),
                far(&acts, &none, &BTreeMap::new()),
            ],
            [Value::Null, Value::Null, Value::Null, Value::Null],
            "and of no other session's to-do of that key, of no later saying of that \
             session's, of one nobody is named for, nor of the folder's"
        );
        assert_eq!(
            far(&acts, &none, &afar())["said"],
            "done",
            "and still of that saying of it, said again after a telling without it"
        );
        assert_eq!(
            asked(&acts, "notNow", "Q:far", skiffs),
            done,
            "his put-off on it"
        );
        let put = far(&acts, &none, &afar());
        assert_eq!(
            (
                &put["said"],
                &put["current"],
                woken.load(Ordering::SeqCst),
                path.exists()
            ),
            (&json!("not now"), &json!(true), 2, false),
            "keeps what the to-do says now, so it holds while it says the same: {put}"
        );
    }

    #[test]
    fn an_act_that_names_a_far_to_do_wrongly_is_refused_and_keeps_nothing() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let (acts, woken) = told_both(&path);
        let shown = shown();
        let refused = |code: &str| (Value::Null, json!(code));
        assert_eq!(
            [
                asked(&acts, "done", "Q:far", Some(("OTHER1/s-other", &shown))),
                asked(&acts, "done", "Q:far", Some((SKIFF, r#"["Said before"]"#))),
                asked(&acts, "done", "Q:home", Some((SKIFF, &shown))),
                asked(&acts, "done", "Q:lost", Some(("/s-lost", &shown))),
            ],
            [
                refused("changed"),
                refused("changed"),
                refused("changed"),
                refused("changed")
            ],
            "an act on a to-do another says by now, that says something else by now, that \
             is the folder's, or that nobody is named for"
        );
        let raw = |of: Value, said: Value| {
            let mut ask = json!({"ask": "act", "act": "done", "item": "Q:far", "of": of});
            if !said.is_null() {
                ask["said"] = said;
            }
            let answer = acts.own()(&ask).unwrap_or_default();
            (answer["done"].clone(), answer["error"]["code"].clone())
        };
        assert_eq!(
            [
                asked(&acts, "done", "Q:far", Some(("", &shown))),
                asked(&acts, "done", "Q:far", Some((SKIFF, ""))),
                asked(&acts, "done", "Q:home", Some(("", ""))),
                raw(json!(SKIFF), Value::Null),
                raw(Value::Null, json!(shown)),
                raw(json!(7), json!(shown)),
                raw(json!(SKIFF), json!(["Said elsewhere"])),
            ]
            .map(|answer| answer.1),
            [(); 7].map(|()| json!("bad-ask")),
            "an act that says who says it or what its row said in no words, or not at all"
        );
        assert_eq!(
            [
                asked(&acts, "sing", "Q:far", Some((SKIFF, &shown))),
                asked(&acts, "sing", "Q:home", None),
            ],
            [refused("bad-act"), refused("bad-act")],
            "an act that is neither done nor a put-off"
        );
        assert_eq!(
            (
                path.exists(),
                woken.load(Ordering::SeqCst),
                far(&acts, &Settled::default(), &afar())
            ),
            (false, 0, Value::Null),
            "none of these wrote the file, woke the loop or kept a word"
        );
    }

    #[test]
    fn an_act_that_names_nobody_is_on_the_folders_and_goes_in_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let (acts, woken) = told_both(&path);
        let shown = shown();
        let done = (json!(true), Value::Null);
        assert_eq!(
            asked(&acts, "notNow", "Q:far", Some((SKIFF, &shown))),
            done,
            "his put-off on the far one"
        );
        assert_eq!(
            [
                asked(&acts, "done", "Q:home", None),
                asked(&acts, "done", "Q:far", None)
            ],
            [done.clone(), done],
            "an act that names nobody is taken, whatever its key is told as"
        );
        let kept = fs::read_to_string(&path).unwrap();
        assert_eq!(
            (
                kept.contains("Q:home"),
                kept.contains("Q:far"),
                woken.load(Ordering::SeqCst)
            ),
            (true, true, 1),
            "and goes in the file, whose own watch tells it: {kept}"
        );
        let file = settled(&kept).expect("Joel's word reads");
        assert_eq!(
            [
                &far(&acts, &file, &afar())["said"],
                &far(&acts, &file, &BTreeMap::new())["said"]
            ],
            [&json!("not now"), &json!("done")],
            "the file's done stands for the folder's to-do of that key alone"
        );
    }

    #[test]
    fn the_journal_hears_once_a_run_of_an_act_on_nobodys_and_of_one_unread() {
        let folder = tempfile::tempdir().unwrap();
        let (acts, _) = told_both(&folder.path().join("settled.json"));
        let told = |kind: &str| {
            let journal = acts.journal.lock().unwrap_or_else(PoisonError::into_inner);
            journal.get(kind).cloned().unwrap_or_default()
        };
        asked(&acts, "done", "Q:home", None);
        asked(&acts, "sing", "Q:far", None);
        assert_eq!(
            (told("bare"), told("unread")),
            (String::new(), String::new()),
            "nothing of an act on the folder's own, nor of one that kept nothing"
        );
        asked(&acts, "done", "Q:lost", None);
        asked(&acts, "done", "Q:far", None);
        assert!(
            told("bare").contains("for Q:lost,") && !told("bare").contains("Q:far"),
            "the first act naming nobody kept on a key said elsewhere, and no later one: {}",
            told("bare")
        );
        asked(&acts, "done", "Q:far", Some(("", "")));
        asked(&acts, "done", "Q:home", Some(("", "")));
        assert!(
            told("unread").contains("on Q:far named") && !told("unread").contains("Q:home"),
            "the first act refused for naming nobody readable, and no later one: {}",
            told("unread")
        );
        let nowhere = Acts::new(None, None, unwoken());
        let records: Vec<Value> = both().iter().map(told_as).collect();
        nowhere.told(&records, &afar());
        assert_eq!(
            (
                asked(&nowhere, "done", "Q:far", None),
                nowhere.journal.lock().unwrap().len()
            ),
            ((Value::Null, json!("refused")), 0),
            "with nowhere to keep his word an act that names nobody is refused, and the \
             journal is told of nothing kept"
        );
    }

    #[test]
    fn a_far_to_dos_record_and_asks_say_who_says_it_and_the_folders_say_nobody() {
        let todos = both();
        let look = json!({"key": "look:Q:far"});
        let mut told: Vec<Value> = todos.iter().map(told_as).chain([look.clone()]).collect();
        marked(&mut told, &afar());
        let ask = &told[0]["acts"][0]["ask"];
        assert_eq!(
            (&told[0]["of"], &ask["of"], &ask["said"]),
            (&json!(SKIFF), &json!(SKIFF), &json!(shown())),
            "the far to-do's record, and its act's ask with what the to-do says: {}",
            told[0]
        );
        assert_eq!(
            (told[2].get("of"), told[2].get("acts")),
            (None, None),
            "one nobody can be named for says nobody and offers no act: {}",
            told[2]
        );
        assert_eq!(
            [&told[1], &told[3]],
            [&told_as(&todos[1]), &look],
            "the folder's to-do and a look of that name are left as they were"
        );
        assert_eq!(
            [
                sayer(&todos[0].item),
                sayer(&todos[1].item),
                sayer(&todos[2].item)
            ],
            [Some(skiff(1)), None, None],
            "who says each, from its owner: a session with no address is nobody"
        );
    }

    #[test]
    fn his_word_on_a_key_said_elsewhere_and_the_files_never_stand_for_each_other() {
        let todos = both();
        let file = settled(&json!({"done": {"Q:far": 1, "Q:home": 2}}).to_string())
            .expect("Joel's word reads");
        let mut far = Settled::default();
        far.say("notNow", "Q:far", &said(&todos[0].item), 3);
        far.say("done", "Q:home", "", 4);
        let afar = BTreeMap::from([("Q:far".to_owned(), SKIFF.to_owned())]);
        let told = |far: &Settled| {
            let settled = file.beside(far, &afar);
            ["to-do:Q:far", "to-do:Q:home"].map(|key| joels(&todos, &settled, key))
        };
        assert_eq!(
            told(&far),
            [
                json!({"said": "not now", "at": 3, "current": true}),
                json!({"said": "done", "at": 2})
            ],
            "one said elsewhere by his word on it here, the folder's by the file's"
        );
        assert_eq!(
            told(&Settled::default()),
            [Value::Null, json!({"said": "done", "at": 2})],
            "and with none of his here, the file's done of that key is no word on it"
        );
    }

    #[test]
    fn a_look_settled_is_kept_in_its_file_and_answered_done() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a1.json");
        fs::write(&path, r#"{"v":1,"id":"a1","state":"waiting"}"#).unwrap();
        let acts = Acts::new(None, Some(folder.path().to_owned()), unwoken());
        let own = acts.own();
        let asked = |look: &str| {
            own(
                &json!({"id": 3, "ask": "settle-look", "look": look, "state": "cleared",
                "how": "cleared from For You"}),
            )
        };
        assert_eq!(asked("a1"), Some(json!({"done": true})), "a look there");
        let kept: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            (&kept["state"], &kept["how"], &kept["id"]),
            (
                &json!("cleared"),
                &json!("cleared from For You"),
                &json!("a1")
            ),
            "already in its file when answered: {kept}"
        );
        assert_eq!(
            asked("gone").map(|answer| answer["error"]["code"].clone()),
            Some(json!("unknown-item")),
            "a look not there is refused"
        );
        let nowhere =
            Acts::new(None, None, unwoken()).own()(&json!({"id": 4, "ask": "settle-look",
            "look": "a1", "state": "opened", "how": ""}));
        assert_eq!(
            nowhere.map(|answer| answer["error"]["code"].clone()),
            Some(json!("refused")),
            "with no folder of looks there's nowhere to keep it"
        );
    }
}
