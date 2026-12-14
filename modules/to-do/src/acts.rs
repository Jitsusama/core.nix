//! Joel's word, the two asks the to-do daemon answers itself: on a to-do,
//! kept in settled.json (settle.rs), and on a look, kept in its own file
//! (looked.rs). The daemon's watches on them then tell every watch as they
//! tell any write, in no set order with the act's answer, since the write
//! is heard on the daemon's own thread. Everything else asked is answered
//! by daemon-serve from the records the daemon's loop hands it.
//!
//! His word on a to-do a session on another machine said (far.rs) is
//! kept here in memory alone, and goes when that to-do does. Such a
//! session can name any key, a quest of this machine's among them, and
//! settled.json is read by key, by the shell and by the agents: written
//! there, his done on its words would stand for the folder's to-do that
//! later takes the key, which would land done by a word he never gave
//! it. The loop is woken to tell it, as a write of the file wakes it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use daemon_serve::asks::error;
use daemon_serve::serve::Own;
use serde_json::{Value, json};

use crate::interface::{DOMAIN, LookSettled, act_of, look_settled_of};
use crate::looked::settle_look;
use crate::settle::{field_of, settle};
use crate::stream::{Settled, said};

/// What wakes the daemon's loop to tell the shell again.
pub type Wake = Box<dyn Fn() + Send + Sync>;

/// The to-dos as last told, by key, so an act finds what its to-do says;
/// daemon-serve holds every record too, but answers a daemon's own ask
/// while it holds them, so they're kept again here.
pub struct Acts {
    settled: Option<PathBuf>,
    looks: Option<PathBuf>,
    /// The to-dos as last told, and the keys of those that sessions on
    /// other machines said, taken together: an act is on the to-do Joel
    /// was told, whoever says its key since.
    told: Mutex<(BTreeMap<String, Value>, BTreeSet<String>)>,
    /// Joel's word on the to-dos sessions on other machines said.
    far: Mutex<Settled>,
    wake: Wake,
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
            told: Mutex::new((BTreeMap::new(), BTreeSet::new())),
            far: Mutex::new(Settled::default()),
            wake,
        })
    }

    /// Joel's word as the to-dos are told it now: `file`'s, settled.json's,
    /// for each key but those of `afar`, the to-dos sessions on other
    /// machines say now, and what he said here of those, forgetting his
    /// word on one no longer said.
    pub fn word(&self, file: &Settled, afar: &BTreeSet<String>) -> Settled {
        let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
        far.only(afar);
        file.beside(&far, afar)
    }

    /// Takes the records told, keeping the to-dos of them, and `afar`,
    /// the keys of those that sessions on other machines said.
    pub fn told(&self, records: &[Value], afar: &BTreeSet<String>) {
        let to_dos = records
            .iter()
            .filter_map(|record| {
                let key = record["key"].as_str()?;
                (DOMAIN.kind_of(key) == Some("to-do")).then(|| (key.to_owned(), record.clone()))
            })
            .collect();
        *self.told.lock().unwrap_or_else(PoisonError::into_inner) = (to_dos, afar.clone());
    }

    /// What answers the daemon's own asks for daemon-serve: an act on a
    /// to-do or a look settled, and no other.
    pub fn own(self: &Arc<Self>) -> Own {
        let acts = Arc::clone(self);
        Box::new(move |said| {
            act_of(said)
                .map(|act| acts.acted(&act.act, &act.item))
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
    fn acted(&self, act: &str, item: &str) -> Value {
        let told = self.told.lock().unwrap_or_else(PoisonError::into_inner);
        let (to_dos, afar) = &*told;
        let Some(record) = to_dos.get(&format!("to-do:{item}")) else {
            return error(
                &Value::Null,
                "unknown-item",
                &format!("no to-do {item} here"),
            );
        };
        if afar.contains(item) {
            return match field_of(act) {
                Ok(field) => {
                    let mut far = self.far.lock().unwrap_or_else(PoisonError::into_inner);
                    far.say(field, item, &said(&record["item"]), now_ms());
                    drop(far);
                    (self.wake)();
                    json!({"done": true})
                }
                Err(refused) => error(&Value::Null, refused.code, &refused.message),
            };
        }
        let Some(path) = &self.settled else {
            return error(&Value::Null, "refused", "nowhere to keep Joel's word");
        };
        match settle(path, act, item, &said(&record["item"]), now_ms()) {
            Ok(()) => json!({"done": true}),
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
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::stream::{records, settled};
    use crate::todo::in_file;

    /// What wakes nothing.
    fn unwoken() -> Wake {
        Box::new(|| ())
    }

    #[test]
    fn his_word_on_a_to_do_said_elsewhere_is_kept_here_and_in_no_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("settled.json");
        let woken = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&woken);
        let wake: Wake = Box::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        let acts = Acts::new(Some(path.clone()), None, wake);
        let to_do = |item: &str| json!({"key": format!("to-do:{item}"), "item": {"title": item}});
        let afar = BTreeSet::from(["Q:far".to_owned()]);
        acts.told(&[to_do("Q:far"), to_do("Q:home")], &afar);
        let file = Settled::default();
        let holds =
            |afar: &BTreeSet<String>| format!("{:?}", acts.word(&file, afar)).contains("Q:far");
        assert!(!holds(&afar), "nothing is said of it before he says it");
        let own = acts.own();
        let act = |act: &str, item: &str| {
            let answer = own(&json!({"id": 2, "ask": "act", "act": act, "item": item}));
            answer.map(|answer| (answer["done"].clone(), answer["error"]["code"].clone()))
        };
        let done = Some((json!(true), Value::Null));
        assert_eq!(act("done", "Q:far"), done, "his done on one said elsewhere");
        assert_eq!(
            (path.exists(), woken.load(Ordering::SeqCst), holds(&afar)),
            (false, 1, true),
            "is in no file, wakes the loop to tell it, and is told while that to-do is said"
        );
        assert_eq!(act("done", "Q:home"), done, "his done on the folder's");
        let kept = fs::read_to_string(&path).unwrap();
        assert_eq!(
            (
                kept.contains("Q:home"),
                kept.contains("Q:far"),
                woken.load(Ordering::SeqCst)
            ),
            (true, false, 1),
            "goes in the file alone, whose own watch tells it: {kept}"
        );
        assert_eq!(
            ["Q:far", "Q:home"].map(|item| act("sing", item)),
            [
                Some((Value::Null, json!("bad-act"))),
                Some((Value::Null, json!("bad-act")))
            ],
            "what is no act is refused of either"
        );
        assert!(
            !holds(&BTreeSet::new()) && !holds(&afar),
            "his word goes as that to-do does, and isn't back when the key is said again"
        );
        // The key is the folder's by now, and he acts on the far to-do he
        // was last told: a done on that one's words.
        assert_eq!(act("done", "Q:far"), done, "his done on what he was told");
        let kept = fs::read_to_string(&path).unwrap();
        assert!(
            !kept.contains("Q:far") && !holds(&BTreeSet::new()),
            "is no done on the folder's to-do that took its key since: {kept}"
        );
    }

    #[test]
    fn his_word_on_a_key_said_elsewhere_and_the_files_never_stand_for_each_other() {
        let todos = in_file(
            r#"{"quest":"Q","items":[
            {"id":"far","title":"Said elsewhere","ready":true},
            {"id":"home","title":"The folder's","ready":true}]}"#,
        );
        let file = settled(&json!({"done": {"Q:far": 1, "Q:home": 2}}).to_string())
            .expect("Joel's word reads");
        let mut far = Settled::default();
        far.say("notNow", "Q:far", &said(&todos[0].item), 3);
        far.say("done", "Q:home", "", 4);
        let afar = BTreeSet::from(["Q:far".to_owned()]);
        let joels = |far: &Settled| {
            let records = records(
                &todos,
                &BTreeMap::new(),
                &[],
                &file.beside(far, &afar),
                None,
            );
            ["to-do:Q:far", "to-do:Q:home"].map(|key| {
                let record = records.iter().find(|record| record["key"] == key);
                record.map(|record| record["joel"].clone())
            })
        };
        assert_eq!(
            joels(&far),
            [
                Some(json!({"said": "not now", "at": 3, "current": true})),
                Some(json!({"said": "done", "at": 2}))
            ],
            "one said elsewhere by his word on it here, the folder's by the file's"
        );
        far.only(&BTreeSet::new());
        assert_eq!(
            joels(&far),
            [Some(Value::Null), Some(json!({"said": "done", "at": 2}))],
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
