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
//! it (`of`, [`sayer`]); an act that names one is kept here only while
//! the to-do told under its key is still that one's, and is told only
//! of that one's to-do, never of the folder's nor of another session's
//! that takes the key. An act that names nobody is on the folder's, as
//! the shell asks of what it lists itself, and goes in the file whatever
//! is told under its key. The loop is woken to tell a word kept here,
//! as a write of the file wakes it.

use std::collections::BTreeMap;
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

/// Joel's word on a to-do a session on another machine said: who said
/// the to-do it was given on, and what settled.json would keep of it.
struct Far {
    of: String,
    field: &'static str,
    said: String,
    at: u64,
}

/// The to-dos as last told, by key, so an act finds what its to-do says;
/// daemon-serve holds every record too, but answers a daemon's own ask
/// while it holds them, so they're kept again here.
pub struct Acts {
    settled: Option<PathBuf>,
    looks: Option<PathBuf>,
    to_dos: Mutex<BTreeMap<String, Value>>,
    /// Joel's word on the to-dos sessions on other machines said, by
    /// key, the last he gave on each. Only he adds one, an act at a time.
    far: Mutex<BTreeMap<String, Far>>,
    wake: Wake,
}

/// Who says a to-do a session on another machine said, from its item's
/// owner: the address its session goes by, then the name the session
/// says of itself. Both are the session's own words as the node hands
/// them on (mycelium's mesh.rs), so this tells apart sessions that say
/// different ones and no more: one that says another's address and name
/// is read as that one, and two that say neither are one.
pub fn sayer(item: &Value) -> String {
    let word = |name: &str| item["owner"][name].as_str().unwrap_or_default();
    format!("{}/{}", word("address"), word("session"))
}

/// Marks each to-do's record whose key is in `afar`, the to-dos
/// sessions on other machines say, with who says it: on the record, and
/// on the ask of each of its acts, so an act says whose to-do it is on.
pub fn marked(records: &mut [Value], afar: &BTreeMap<String, String>) {
    for record in records {
        let key = record["key"]
            .as_str()
            .and_then(|key| key.strip_prefix("to-do:"));
        let Some(of) = key.and_then(|key| afar.get(key)).cloned() else {
            continue;
        };
        for act in record["acts"].as_array_mut().into_iter().flatten() {
            act["ask"]["of"] = json!(of);
        }
        record["of"] = json!(of);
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
            to_dos: Mutex::new(BTreeMap::new()),
            far: Mutex::new(BTreeMap::new()),
            wake,
        })
    }

    /// Joel's word as the to-dos are told it now: `file`'s, settled.json's,
    /// for each key but those of `afar`, the to-dos sessions on other
    /// machines say now with who says each, and for those what he said
    /// here of that very one's to-do.
    pub fn word(&self, file: &Settled, afar: &BTreeMap<String, String>) -> Settled {
        let far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        let mut here = Settled::default();
        for (key, word) in &*far {
            if afar.get(key) == Some(&word.of) {
                here.say(word.field, key, &word.said, word.at);
            }
        }
        file.beside(&here, afar)
    }

    /// Takes the records told, keeping the to-dos of them.
    pub fn told(&self, records: &[Value]) {
        let to_dos = records
            .iter()
            .filter_map(|record| {
                let key = record["key"].as_str()?;
                (DOMAIN.kind_of(key) == Some("to-do")).then(|| (key.to_owned(), record.clone()))
            })
            .collect();
        *self.to_dos.lock().unwrap_or_else(PoisonError::into_inner) = to_dos;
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
        let to_dos = self.to_dos.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(record) = to_dos.get(&format!("to-do:{item}")) else {
            return error(
                &Value::Null,
                "unknown-item",
                &format!("no to-do {item} here"),
            );
        };
        let now = said(&record["item"]);
        let Some(of) = &act.of else {
            // The folder's, by whoever lists it: its key may still be
            // told as a session's elsewhere, the folder's not yet read.
            let Some(path) = &self.settled else {
                return error(&Value::Null, "refused", "nowhere to keep Joel's word");
            };
            return match settle(path, &act.word, item, &now, now_ms()) {
                Ok(()) => json!({"done": true}),
                Err(refused) => error(&Value::Null, refused.code, &refused.message),
            };
        };
        if record["of"].as_str() != Some(of) {
            let changed = format!(
                "{item} is no longer the to-do that was shown, so nothing was kept: press it \
                 again on the row as it reads now"
            );
            return error(&Value::Null, "changed", &changed);
        }
        match field_of(&act.word) {
            Ok(field) => {
                let word = Far {
                    of: of.clone(),
                    field,
                    said: now,
                    at: now_ms(),
                };
                let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
                far.insert(item.clone(), word);
                drop(far);
                (self.wake)();
                json!({"done": true})
            }
            Err(refused) => error(&Value::Null, refused.code, &refused.message),
        }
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

    /// One to-do of Q a session elsewhere says, and one of the folder's.
    fn both() -> Vec<ToDo> {
        in_file(
            r#"{"quest":"Q","items":[
            {"id":"far","title":"Said elsewhere","ready":true,
             "owner":{"address":"SKIFF1","session":"s-skiff"}},
            {"id":"home","title":"The folder's","ready":true}]}"#,
        )
    }

    /// Who says each to-do a session elsewhere says: SKIFF, the first.
    fn afar() -> BTreeMap<String, String> {
        BTreeMap::from([("Q:far".to_owned(), SKIFF.to_owned())])
    }

    /// The acts keeping Joel's word at `path`, told both to-dos, the
    /// first as SKIFF's, and the count of their wakes.
    fn told_both(path: &Path) -> (Arc<Acts>, Arc<AtomicUsize>) {
        let woken = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&woken);
        let wake: Wake = Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        let acts = Acts::new(Some(path.to_owned()), None, wake);
        let mut told: Vec<Value> = both()
            .iter()
            .map(|todo| json!({"key": format!("to-do:{}", todo.key), "item": todo.item}))
            .collect();
        marked(&mut told, &afar());
        acts.told(&told);
        (acts, woken)
    }

    /// What `acts` answers the act `act` on `item`, naming `of` where
    /// one is given: whether it is done, and its refusal's code.
    fn asked(acts: &Arc<Acts>, act: &str, item: &str, of: Option<&str>) -> (Value, Value) {
        let mut ask = json!({"id": 2, "ask": "act", "act": act, "item": item});
        if let Some(of) = of {
            ask["of"] = json!(of);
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
    fn far(acts: &Acts, file: &Settled, afar: &BTreeMap<String, String>) -> Value {
        joels(&both(), &acts.word(file, afar), "to-do:Q:far")
    }

    #[test]
    fn his_word_on_a_to_do_said_elsewhere_is_kept_here_and_in_no_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let (acts, woken) = told_both(&path);
        assert_eq!(sayer(&both()[0].item), SKIFF, "who says it, from its owner");
        let other = BTreeMap::from([("Q:far".to_owned(), "OTHER1/s-other".to_owned())]);
        let none = Settled::default();
        let done = (json!(true), Value::Null);
        let refused = |code: &str| (Value::Null, json!(code));
        assert_eq!(
            far(&acts, &none, &afar()),
            Value::Null,
            "nothing before he says it"
        );
        assert_eq!(
            asked(&acts, "done", "Q:far", Some(SKIFF)),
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
        assert_eq!(
            [
                far(&acts, &none, &other),
                far(&acts, &none, &BTreeMap::new())
            ],
            [Value::Null, Value::Null],
            "and of no other session's to-do of that key, nor of the folder's"
        );
        assert_eq!(
            far(&acts, &none, &afar())["said"],
            "done",
            "and still of that session's, said again after a telling without it"
        );
        assert_eq!(
            asked(&acts, "notNow", "Q:far", Some(SKIFF)),
            done,
            "his put-off on it"
        );
        let put = far(&acts, &none, &afar());
        assert_eq!(
            (&put["said"], &put["current"], woken.load(Ordering::SeqCst)),
            (&json!("not now"), &json!(true), 2),
            "keeps what the to-do says now, so it holds while it says the same: {put}"
        );
        assert_eq!(
            [
                asked(&acts, "done", "Q:far", Some("OTHER1/s-other")),
                asked(&acts, "done", "Q:home", Some(SKIFF)),
                asked(&acts, "done", "Q:far", Some("")),
                asked(&acts, "done", "Q:home", Some("")),
                asked(&acts, "sing", "Q:far", Some(SKIFF)),
                asked(&acts, "sing", "Q:home", None),
            ],
            [
                refused("changed"),
                refused("changed"),
                refused("changed"),
                refused("changed"),
                refused("bad-act"),
                refused("bad-act")
            ],
            "an act on a to-do another says by now, of nobody readable, or on no act, is refused"
        );
        assert!(
            !path.exists() && far(&acts, &none, &afar())["said"] == "not now",
            "and none of these wrote the file or moved his word"
        );
    }

    #[test]
    fn an_act_that_names_nobody_is_on_the_folders_and_goes_in_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let (acts, woken) = told_both(&path);
        let done = (json!(true), Value::Null);
        assert_eq!(
            asked(&acts, "notNow", "Q:far", Some(SKIFF)),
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
    fn a_far_to_dos_record_and_asks_say_who_says_it_and_the_folders_say_nobody() {
        let ask = |item: &str| json!({"ask": "act", "act": "done", "item": item});
        let record = |item: &str| {
            json!({"key": format!("to-do:{item}"),
                "acts": [{"key": "verb:on:waiting:done", "ask": ask(item)}]})
        };
        let mut told = [
            record("Q:far"),
            record("Q:home"),
            json!({"key": "look:Q:far"}),
        ];
        marked(
            &mut told,
            &BTreeMap::from([("Q:far".to_owned(), SKIFF.to_owned())]),
        );
        assert_eq!(
            (&told[0]["of"], &told[0]["acts"][0]["ask"]["of"]),
            (&json!(SKIFF), &json!(SKIFF)),
            "the far to-do's record and its act's ask: {}",
            told[0]
        );
        assert_eq!(
            [&told[1], &told[2]],
            [&record("Q:home"), &json!({"key": "look:Q:far"})],
            "the folder's to-do and a look of that name are left as they were"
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
