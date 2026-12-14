//! What acts.rs holds of itself: his word on a to-do a session on another
//! machine said kept by its sayer and its saying and in no file, an act
//! held to the row it was given on, the refusals, what the journal
//! hears, and a look settled.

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
fn asked(acts: &Arc<Acts>, act: &str, item: &str, named: Option<(&str, &str)>) -> (Value, Value) {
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
    let nowhere = Acts::new(None, None, unwoken()).own()(&json!({"id": 4, "ask": "settle-look",
        "look": "a1", "state": "opened", "how": ""}));
    assert_eq!(
        nowhere.map(|answer| answer["error"]["code"].clone()),
        Some(json!("refused")),
        "with no folder of looks there's nowhere to keep it"
    );
}
