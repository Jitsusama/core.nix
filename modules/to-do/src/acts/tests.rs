//! What acts.rs holds of itself: his word on a to-do a session on another
//! machine said kept by its sayer and its saying and in no file, an act
//! held to the row it was given on, the refusals and their order, what
//! the journal hears, and a look settled.

use super::*;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::stream::{records, settled};
use crate::todo::{ToDo, in_file};

mod back;
mod borne;
mod clear;
mod drawn;
mod held;
mod home;
mod owed;
mod owner;
mod passed;
mod said;
mod turned;

/// Who says the to-do a session elsewhere says in these cases.
const SKIFF: &str = "SKIFF1/s-skiff";

/// Another session, that may say a to-do of the same key.
const OTHER: &str = "OTHER1/s-other";

/// Who says the one whose session gives no address.
const LOST: &str = "/s-lost";

/// What wakes nothing.
fn unwoken() -> Wake {
    Box::new(|| ())
}

/// One to-do of Q a session elsewhere says, one of the folder's, and
/// one said by a session that gives no address.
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

/// The saying counted `raised` of the far to-do as `of` says it.
fn saying(of: &str, raised: u64) -> Sayer {
    let said = said(&both()[0].item);
    let of = of.to_owned();
    Sayer {
        of,
        raised,
        named: true,
        gone: false,
        said,
        known: None,
        since: String::new(),
        home: false,
    }
}

/// Who says each to-do a session elsewhere says: the far one by
/// `says`, and the lost one by a session that gives no address.
fn afar_as(says: Sayer) -> Afar {
    let lost = sayer(&both()[2].item);
    BTreeMap::from([("Q:far".to_owned(), says), ("Q:lost".to_owned(), lost)])
}

/// The same, the far one by SKIFF's first saying of it.
fn afar() -> Afar {
    afar_as(saying(SKIFF, 1))
}

/// The same once the session that says the far one has ended.
fn ended() -> Afar {
    afar_as(Sayer {
        gone: true,
        ..saying(SKIFF, 1)
    })
}

/// A to-do's record as it is told before it is marked, with its two
/// acts.
fn told_as(todo: &ToDo) -> Value {
    let act = |act: &str| {
        json!({"key": format!("verb:on:waiting:{act}"),
            "ask": {"ask": "act", "act": act, "item": todo.key}})
    };
    json!({"key": format!("to-do:{}", todo.key), "item": todo.item,
        "acts": [act("done"), act("notNow")]})
}

/// What the far to-do's row shows, as its acts' asks carry it.
fn shown() -> String {
    saying(SKIFF, 1).shown()
}

/// Tells `acts` the three to-dos as `afar` marks them.
fn tell(acts: &Acts, afar: &Afar) {
    let mut told: Vec<Value> = both().iter().map(told_as).collect();
    acts.tell(&mut told, afar);
}

/// The acts keeping Joel's word at `path`, told the three to-dos,
/// the far one as SKIFF's, and the count of their wakes.
fn told_both(path: &Path) -> (Arc<Acts>, Arc<AtomicUsize>) {
    let woken = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&woken);
    let wake: Wake = Box::new(move || {
        counted.fetch_add(1, Ordering::SeqCst);
    });
    let acts = Acts::new(Some(path.to_owned()), None, wake);
    tell(&acts, &afar());
    (acts, woken)
}

/// What `acts` answers `ask`: whether it is done, and its refusal's
/// code.
fn answered(acts: &Arc<Acts>, ask: &Value) -> (Value, Value) {
    let answer = acts.own()(ask).unwrap_or_default();
    (answer["done"].clone(), answer["error"]["code"].clone())
}

/// What `acts` answers the act `act` on `item`, naming who says the
/// to-do and what its row showed where `named` gives them.
fn asked(acts: &Arc<Acts>, act: &str, item: &str, named: Option<(&str, &str)>) -> (Value, Value) {
    let mut ask = json!({"id": 2, "ask": "act", "act": act, "item": item});
    if let Some((of, said)) = named {
        ask["of"] = json!(of);
        ask["said"] = json!(said);
    }
    answered(acts, &ask)
}

/// Asks `act` of the far to-do SKIFF says, whose row shows `shown`, in
/// each way it is refused, and fails where one is answered otherwise:
/// the taking back of a put-off and of a clear are refused alike.
fn refused_each_way(acts: &Arc<Acts>, act: &str, shown: &str) {
    let stale = saying(SKIFF, 2).shown();
    assert_eq!(
        [
            asked(acts, act, "Q:far", Some((OTHER, shown))),
            asked(acts, act, "Q:far", Some((SKIFF, stale.as_str()))),
            asked(acts, act, "Q:far", Some(("", shown))),
            asked(acts, act, "Q:far", Some((SKIFF, ""))),
            asked(acts, act, "Q:gone", Some((SKIFF, shown))),
        ]
        .map(|(_, code)| code),
        ["changed", "changed", "bad-ask", "bad-ask", "unknown-item"].map(Value::from),
        "{act} is refused for another session's to-do of that key, for a row that \
         shows another saying, for naming its sayer or its row in no words, and \
         for a to-do not told"
    );
}

/// Why `acts` refuses the act `act` on `item`, named as [`asked`]
/// names it, in the refusal's own words; empty where it is taken.
fn why(acts: &Arc<Acts>, act: &str, item: &str, named: Option<(&str, &str)>) -> String {
    let mut ask = json!({"ask": "act", "act": act, "item": item});
    if let Some((of, said)) = named {
        (ask["of"], ask["said"]) = (json!(of), json!(said));
    }
    let answer = acts.own()(&ask).unwrap_or_default();
    let words = answer["error"]["message"].as_str();
    words.unwrap_or_default().to_owned()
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

/// What `path` holds, read as it is written.
fn kept(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// His word in the file at `path`, as the to-dos are told it.
fn filed(path: &Path) -> Settled {
    settled(&fs::read_to_string(path).unwrap()).expect("Joel's word reads")
}

/// The three to-dos' records as `acts` tells them, with his word in
/// `file`, by key.
fn told_with(acts: &Acts, file: &Settled) -> BTreeMap<String, Value> {
    told_of(acts, &both(), file, &afar())
}

/// The records of `todos` as `acts` tells them, with his word in
/// `file` and `afar` saying which of them sessions elsewhere say, by
/// key.
fn told_of(acts: &Acts, todos: &[ToDo], file: &Settled, afar: &Afar) -> BTreeMap<String, Value> {
    let word = acts.word(file, afar);
    let mut told = records(todos, &BTreeMap::new(), &[], &word, None);
    acts.tell(&mut told, afar);
    let keyed = |record: Value| {
        (
            record["key"].as_str().unwrap_or_default().to_owned(),
            record,
        )
    };
    told.into_iter().map(keyed).collect()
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
    let reworded = Sayer {
        said: r#"["Said otherwise"]"#.to_owned(),
        ..saying(SKIFF, 1)
    };
    let mut unaddressed = both()[0].item.clone();
    unaddressed["owner"]["address"] = json!("");
    let unaddressed = sayer(&unaddressed);
    assert_eq!(
        [
            far(&acts, &none, &afar_as(saying(OTHER, 1))),
            far(&acts, &none, &afar_as(saying(SKIFF, 2))),
            far(&acts, &none, &afar_as(unaddressed)),
            far(&acts, &none, &afar_as(reworded)),
            far(&acts, &none, &BTreeMap::new()),
        ],
        [(); 5].map(|()| Value::Null),
        "and of no other session's to-do of that key, of no later saying of that \
         session's, of one whose session gives no address, of one that says other \
         words by now, nor of the folder's"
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
    let mut otherwise = both();
    otherwise[0].item["title"] = json!("Said otherwise");
    let says = afar_as(sayer(&otherwise[0].item));
    let put = [
        far(&acts, &none, &afar()),
        joels(&otherwise, &acts.word(&none, &says), "to-do:Q:far"),
    ];
    assert_eq!(
        put.each_ref().map(|put| (&put["said"], &put["current"])),
        [
            (&json!("not now"), &json!(true)),
            (&json!("not now"), &json!(false))
        ],
        "is told as the file's is: current while the to-do says the same, and not once \
         it says other words: {put:?}"
    );
    let lost = sayer(&both()[2].item).shown();
    assert_eq!(
        asked(&acts, "notNow", "Q:lost", Some((LOST, &lost))),
        done,
        "his put-off on one whose session gives no address"
    );
    assert_eq!(
        (
            &joels(&both(), &acts.word(&none, &afar()), "to-do:Q:lost")["said"],
            woken.load(Ordering::SeqCst),
            path.exists()
        ),
        (&json!("not now"), 3, false),
        "is kept as any other, in no file"
    );
}

#[test]
fn his_word_on_one_sessions_to_do_outlasts_an_act_on_anothers_of_its_key() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = told_both(&folder.path().join("settled.json"));
    let none = Settled::default();
    let done = (json!(true), Value::Null);
    let others = afar_as(saying(OTHER, 1));
    assert_eq!(
        asked(&acts, "done", "Q:far", Some((SKIFF, &shown()))),
        done,
        "his done on the one SKIFF says"
    );
    tell(&acts, &others);
    assert_eq!(
        asked(&acts, "notNow", "Q:far", Some((OTHER, &shown()))),
        done,
        "his put-off on the one another session says under that key by now"
    );
    assert_eq!(
        [
            &far(&acts, &none, &others)["said"],
            &far(&acts, &none, &afar())["said"]
        ],
        [&json!("not now"), &json!("done")],
        "each is told of its own session's, and the second dropped nothing of the first"
    );
}

#[test]
fn an_act_that_names_a_far_to_do_wrongly_is_refused_and_keeps_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let (acts, woken) = told_both(&path);
    let shown = shown();
    let home = format!("0 {}", said(&both()[1].item));
    let lost = sayer(&both()[2].item).shown();
    let code = |answer: (Value, Value)| answer.1;
    assert_eq!(
        [
            asked(&acts, "done", "Q:far", Some((OTHER, &shown))),
            asked(
                &acts,
                "done",
                "Q:far",
                Some((SKIFF, r#"1 ["Said before"]"#))
            ),
            asked(
                &acts,
                "done",
                "Q:far",
                Some((SKIFF, &shown.replacen('1', "2", 1)))
            ),
            asked(&acts, "done", "Q:home", Some((SKIFF, &home))),
            asked(&acts, "done", "Q:lost", Some((SKIFF, &lost))),
        ]
        .map(code),
        [(); 5].map(|()| json!("changed")),
        "an act on a to-do another says by now, that says something else by now, that \
         is another saying by now, that is the folder's, or that another session says"
    );
    let raw = |of: Value, said: Value| {
        let mut ask = json!({"ask": "act", "act": "done", "item": "Q:far"});
        for (name, value) in [("of", of), ("said", said)] {
            if value != "absent" {
                ask[name] = value;
            }
        }
        answered(&acts, &ask).1
    };
    assert_eq!(
        [
            code(asked(&acts, "done", "Q:far", Some(("", &shown)))),
            code(asked(&acts, "done", "Q:far", Some((SKIFF, "")))),
            code(asked(&acts, "done", "Q:home", Some(("", "")))),
            raw(json!(SKIFF), json!("absent")),
            raw(json!("absent"), json!(shown)),
            raw(Value::Null, json!(shown)),
            raw(json!(7), json!(shown)),
            raw(json!(SKIFF), json!(["Said elsewhere"])),
            answered(
                &acts,
                &json!({"ask": "act", "act": "done", "item": "Q:home", "said": home})
            )
            .1,
        ],
        [(); 9].map(|()| json!("bad-ask")),
        "an act that says who says it or what its row showed in no words, or one of \
         the two and not the other"
    );
    assert_eq!(
        [
            asked(&acts, "sing", "Q:far", Some((SKIFF, &shown))),
            asked(&acts, "sing", "Q:home", None),
            asked(&acts, "done", "Q:lost", Some((LOST, &lost))),
        ]
        .map(code),
        [(); 3].map(|()| json!("bad-act")),
        "an act that is neither done nor a put-off, or a done nobody could be told"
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
fn the_refusals_are_weighed_in_the_order_the_page_says_them() {
    let folder = tempfile::tempdir().unwrap();
    let (acts, _) = told_both(&folder.path().join("settled.json"));
    let nowhere = Acts::new(None, None, unwoken());
    tell(&nowhere, &afar());
    let shown = shown();
    let code = |answer: (Value, Value)| answer.1;
    assert_eq!(
        [
            code(asked(&acts, "sing", "Q:gone", Some(("", "")))),
            code(asked(&acts, "sing", "Q:far", Some(("", &shown)))),
            code(asked(&acts, "sing", "Q:far", Some((OTHER, &shown)))),
            code(asked(&nowhere, "sing", "Q:home", None)),
            code(asked(&acts, "sing", "Q:far", Some((SKIFF, &shown)))),
        ],
        ["unknown-item", "bad-ask", "changed", "refused", "bad-act"].map(|word| json!(word)),
        "an act wrong in two ways is refused by the earlier: no such to-do, then \
         unreadable, then changed, then nowhere to keep it, then no such act"
    );
    let said_alone = json!({"ask": "act", "act": "sing", "item": "Q:home", "said": shown});
    assert_eq!(
        answered(&nowhere, &said_alone).1,
        json!("bad-ask"),
        "and what its row said, named without who says it, is unreadable before there \
         is nowhere to keep it"
    );
    fs::write(folder.path().join("settled.json"), "[]").unwrap();
    assert_eq!(
        [
            code(asked(&acts, "sing", "Q:home", None)),
            code(asked(&acts, "done", "Q:home", None)),
        ],
        [json!("bad-act"), json!("refused")],
        "and no such act before a file that holds no object"
    );
}

#[test]
fn an_act_that_names_nobody_is_on_the_folders_and_goes_in_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let (acts, woken) = told_both(&path);
    let done = (json!(true), Value::Null);
    assert_eq!(
        asked(&acts, "notNow", "Q:far", Some((SKIFF, &shown()))),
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
fn a_put_off_on_the_folders_is_kept_with_how_its_to_do_is_known_done() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let todos = in_file(
        r#"{"quest":"Q","items":[
        {"id":"his","title":"His to say","ready":true,"doneWhen":{"by":"person"}},
        {"id":"checked","title":"Checked","ready":true,"doneWhen":{"check":"test -e /x"}},
        {"id":"heard","title":"Heard","ready":true,"doneWhen":{"signal":"boot"}},
        {"id":"unsaid","title":"Unsaid","ready":true}]}"#,
    );
    let acts = Acts::new(Some(path.clone()), None, unwoken());
    let mut told: Vec<Value> = todos.iter().map(told_as).collect();
    acts.tell(&mut told, &BTreeMap::new());
    for todo in &todos {
        assert_eq!(
            asked(&acts, "notNow", &todo.key, None),
            (json!(true), Value::Null),
            "his put-off on {} is taken",
            todo.key
        );
    }
    let kept: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let known = |key: &str| kept["notNow"][key].get("done").cloned();
    assert_eq!(
        [
            known("Q:his"),
            known("Q:checked"),
            known("Q:heard"),
            known("Q:unsaid")
        ],
        [
            Some(json!("person")),
            Some(json!("check")),
            Some(json!("signal:boot")),
            None
        ],
        "how each is known done is kept in one word beside what it said, never a check's \
         command, and nothing for one that doesn't say, as Waiting.js's settle keeps it"
    );
    assert_eq!(
        kept["notNow"]["Q:his"]["said"],
        json!(said(&todos[0].item)),
        "with what it said, whole, as before"
    );
}

#[test]
fn a_done_on_the_folders_is_kept_with_what_its_to_do_asked_and_its_raising() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settled.json");
    let raised = "2026-12-01T00:00:00.000Z";
    let todos = in_file(&format!(
        r#"{{"quest":"Q","items":[
        {{"id":"his","title":"His to say","ready":true,"doneWhen":{{"by":"person"}},
         "raisedAt":"{raised}"}},
        {{"id":"unsaid","title":"Unsaid","ready":true}}]}}"#
    ));
    let acts = Acts::new(Some(path.clone()), None, unwoken());
    let mut told: Vec<Value> = todos.iter().map(told_as).collect();
    acts.tell(&mut told, &BTreeMap::new());
    assert_eq!(
        [
            asked(&acts, "done", "Q:his", None),
            asked(&acts, "notNow", "Q:unsaid", None)
        ],
        [(); 2].map(|()| (json!(true), Value::Null)),
        "his done on one and his put-off on the other are taken"
    );
    let kept: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        [
            &kept["doneOn"]["Q:his"],
            &kept["notNow"]["Q:unsaid"]["raised"]
        ],
        [
            &json!({"at": kept["done"]["Q:his"], "said": said(&todos[0].item),
                "done": "person", "raised": raised}),
            &Value::Null
        ],
        "what it asked as he said done is kept beside when, with the raising it was \
         given on, and a put-off on one that says no raising keeps that it said none"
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
        told("bare").contains(r#"for "Q:lost","#) && !told("bare").contains("Q:far"),
        "the first act naming nobody kept on a key said elsewhere, and no later one: {}",
        told("bare")
    );
    asked(&acts, "done", "Q:far", Some(("", "")));
    asked(&acts, "done", "Q:home", Some(("", "")));
    assert!(
        told("unread").contains(r#"on "Q:far" named"#) && !told("unread").contains("Q:home"),
        "the first act refused for naming nobody readable, and no later one: {}",
        told("unread")
    );
    let nowhere = Acts::new(None, None, unwoken());
    tell(&nowhere, &afar());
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
    let asks = [0, 1].map(|at| &told[0]["acts"][at]["ask"]);
    assert_eq!(
        (&told[0]["of"], &told[0]["far"], asks.map(|ask| &ask["of"])),
        (&json!(SKIFF), &json!(true), [&json!(SKIFF); 2]),
        "the far to-do's record and each of its acts' asks say who says it: {}",
        told[0]
    );
    assert_eq!(
        asks.map(|ask| &ask["said"]),
        [&json!(shown()); 2],
        "and what its row shows: the saying's count, then what the to-do says"
    );
    let lost = sayer(&todos[2].item).shown();
    let put_off = json!({"key": "verb:on:waiting:notNow", "ask": {"ask": "act",
        "act": "notNow", "item": "Q:lost", "of": LOST, "said": lost}});
    assert_eq!(
        (&told[2]["of"], &told[2]["acts"], &told[2]["far"]),
        (&json!(LOST), &json!([put_off]), &json!(true)),
        "one whose session gives no address is far and offers its put-off alone: {}",
        told[2]
    );
    assert_eq!(
        [&told[1], &told[3]],
        [&told_as(&todos[1]), &look],
        "the folder's to-do and a look of that name are left as they were"
    );
    let nameless = json!({"owner": {"address": "SKIFF1"}, "said": 3});
    let who = |item: &Value| {
        let says = sayer(item);
        (says.of, says.raised, says.named)
    };
    assert_eq!(
        [
            who(&todos[0].item),
            who(&todos[2].item),
            who(&nameless),
            who(&todos[1].item)
        ],
        [
            (SKIFF.to_owned(), 1, true),
            (LOST.to_owned(), 0, false),
            ("SKIFF1/".to_owned(), 3, false),
            ("/".to_owned(), 0, false)
        ],
        "who says each, from its owner, by the count it gives or none: one that \
         gives no address, or no name, isn't named"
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
    let afar = afar();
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
