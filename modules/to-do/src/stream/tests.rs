//! What stream.rs holds of itself: an item said as the shell writes it,
//! the list each to-do stands in and its place there, what his word
//! holds to and when one he answered waits again, each look held whole
//! and counted, and what is named when a file can't be read.

use super::*;
use crate::todo::in_file;

mod cleared;

fn found(key: &str, state: State) -> BTreeMap<String, Verdict> {
    [(
        key.to_owned(),
        Verdict {
            state,
            at: 1_794_200_400,
            how: json!({"done": {"check": "true"}}),
        },
    )]
    .into()
}

fn summary(records: &[Value]) -> &Value {
    records
        .iter()
        .find(|r| r["key"] == SUMMARY)
        .expect("the count is always held")
}

#[test]
fn what_an_item_says_is_written_as_the_shell_writes_it() {
    let item = json!({"title": "Sign in", "why": "Only you can", "minutes": 2,
        "ready": true, "steps": ["Open it", "Type"], "owner": {"address": "ABC123"}});
    assert_eq!(
        said(&item),
        r#"["Sign in","Only you can",null,null,true,2,null,["Open it","Type"],null,null]"#,
        "the fields Waiting.js's said names, in its order, nulls for the rest"
    );
}

#[test]
fn a_to_do_is_now_later_or_done_as_for_you_lists_it() {
    let todos = in_file(
        r#"{"quest":"Q","items":[
        {"id":"a","title":"Ready","ready":true},
        {"id":"b","title":"Not yet","ready":false,"readyWhen":{"signal":"boot"}},
        {"id":"c","title":"Found ready","ready":false},
        {"id":"d","title":"Found done","ready":true},
        {"id":"e","title":"Older file","when":" Now "}]}"#,
    );
    let mut verdicts = found("Q:c", State::Ready);
    verdicts.extend(found("Q:d", State::Done));
    let records = records(&todos, &verdicts, &[], &Settled::default(), None);
    let states: Vec<&str> = records[..5]
        .iter()
        .map(|r| r["state"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        states,
        ["now", "later", "now", "done", "now"],
        "each to-do in the list For You puts it in"
    );
    assert_eq!(records[0]["key"], "to-do:Q:a", "a to-do's key");
    assert_eq!(records[0]["item"]["title"], "Ready", "the item whole");
    assert_eq!(records[3]["ready"], false, "a done to-do isn't ready");
    assert_eq!(
        records[2]["verdict"],
        json!({"state": "ready", "at": "2026-11-09T05:00:00Z",
            "how": {"done": {"check": "true"}}}),
        "what the daemon found, as verdicts.json says it"
    );
    assert_eq!(
        summary(&records)["to_dos"],
        json!({"now": 3, "later": 1, "done": 1}),
        "the to-dos counted by state"
    );
}

#[test]
fn joels_word_puts_one_off_until_it_says_something_new() {
    let todos = in_file(
        r#"{"quest":"Q","items":[
        {"id":"a","title":"Put off","ready":true},
        {"id":"b","title":"Said again","ready":true},
        {"id":"c","title":"Done by Joel","ready":true}]}"#,
    );
    let before = said(&json!({"title": "Said before", "ready": true}));
    let now = said(&todos[0].item);
    let settled = settled(
        &json!({"done": {"Q:c": 1_794_000_000_000_u64},
            "notNow": {"Q:a": {"said": now, "at": 1_794_000_000_001_u64},
                "Q:b": {"said": before, "at": 1_794_000_000_002_u64}}})
        .to_string(),
    )
    .expect("Joel's word reads");
    let records = records(&todos, &BTreeMap::new(), &[], &settled, None);
    let states: Vec<&str> = records[..3]
        .iter()
        .map(|r| r["state"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        states,
        ["later", "now", "done"],
        "put off while it says the same, back once it says more, done by his word"
    );
    assert_eq!(
        records[0]["joel"],
        json!({"said": "not now", "at": 1_794_000_000_001_u64, "current": true}),
        "his word, and that it holds"
    );
    assert_eq!(
        records[1]["joel"]["current"], false,
        "a word on what it said before"
    );
    assert_eq!(
        records[2]["joel"],
        json!({"said": "done", "at": 1_794_000_000_000_u64}),
        "done, and when"
    );
}

/// The to-dos of Q in `items`, told with his word `word`
/// (settled.json's text): each one's state and his word on it.
fn told_with(items: &str, word: &Value) -> Vec<(String, Value)> {
    let todos = in_file(&format!(r#"{{"quest":"Q","items":{items}}}"#));
    let settled = settled(&word.to_string()).expect("Joel's word reads");
    let records = records(&todos, &BTreeMap::new(), &[], &settled, None);
    let listed: Vec<Value> = serde_json::from_str(items).expect("the items read");
    let each = listed.iter().map(|item| {
        let told = records.iter().find(|told| told["item"]["id"] == item["id"]);
        let told = told.expect("each to-do is told");
        let state = told["state"].as_str().unwrap_or_default();
        (state.to_owned(), told["joel"].clone())
    });
    each.collect()
}

#[test]
fn his_put_off_holds_to_what_a_to_do_asks_and_to_nothing_else_it_says() {
    let at = 1_794_000_000_001_u64;
    let was = json!({"title": "Send it", "why": "Only you can.", "minutes": 3,
        "ready": true, "steps": ["Read it", "Send it"], "at": "2026-11-10T09:00:00Z"});
    let put = |done: Option<&str>| {
        let mut word = json!({"said": said(&was), "at": at});
        if let Some(done) = done {
            word["done"] = json!(done);
        }
        word
    };
    // Each to-do is the one he put off with one thing said
    // otherwise, under a word that names how it was known done.
    let said_otherwise = |name: &str, value: Value| {
        let mut item = was.clone();
        item["id"] = json!(name);
        item["doneWhen"] = json!({"by": "person"});
        item[name] = value;
        item
    };
    let reworded = [
        said_otherwise("why", json!("Nobody else may.")),
        said_otherwise("detail", json!("More of it.")),
        said_otherwise("when", json!("tonight")),
        said_otherwise("minutes", json!(9)),
        said_otherwise("window", json!("A Window")),
        said_otherwise("ready", json!(false)),
    ];
    let word: Map<String, Value> = reworded
        .iter()
        .map(|item| {
            (
                format!("Q:{}", item["id"].as_str().unwrap()),
                put(Some("person")),
            )
        })
        .collect();
    let told = told_with(&json!(reworded).to_string(), &json!({"notNow": word}));
    let holding = json!({"said": "not now", "at": at, "current": true});
    for (item, (state, joel)) in reworded.iter().zip(&told) {
        assert_eq!(
            (state.as_str(), joel),
            ("later", &holding),
            "one whose {} alone is said otherwise stays put off, his word holding",
            item["id"]
        );
    }
    let asking = [
        (
            said_otherwise("title", json!("Send the other")),
            json!(["title"]),
        ),
        (
            said_otherwise("steps", json!(["Send it"])),
            json!(["steps"]),
        ),
        (
            said_otherwise("at", json!("2026-11-11T09:00:00Z")),
            json!(["at"]),
        ),
        (
            said_otherwise("deadline", json!("2026-11-12T09:00:00Z")),
            json!(["deadline"]),
        ),
        (
            said_otherwise("doneWhen", json!({"check": "true"})),
            json!(["done"]),
        ),
    ];
    let word: Map<String, Value> = asking
        .iter()
        .map(|(item, _)| {
            (
                format!("Q:{}", item["id"].as_str().unwrap()),
                put(Some("person")),
            )
        })
        .collect();
    let items: Vec<&Value> = asking.iter().map(|(item, _)| item).collect();
    let told = told_with(&json!(items).to_string(), &json!({"notNow": word}));
    for ((item, changed), (state, joel)) in asking.iter().zip(&told) {
        assert_eq!(
            (state.as_str(), joel),
            (
                "now",
                &json!({"said": "not now", "at": at, "current": false, "changed": changed})
            ),
            "one whose {} is said otherwise asks something else, and is back saying what",
            item["id"]
        );
    }
}

#[test]
fn a_put_off_kept_before_it_named_how_one_is_known_done_holds_as_it_held() {
    let at = 1_794_000_000_001_u64;
    let was = json!({"title": "Send it", "why": "Only you can.", "ready": true});
    let items = json!([
        {"id": "a", "title": "Send it", "why": "Nobody else may.", "ready": true,
            "doneWhen": {"check": "true"}},
        {"id": "b", "title": "Send it", "why": "Only you can.", "ready": true},
        {"id": "c", "title": "Send it", "why": "Only you can.", "ready": true},
    ]);
    let word = json!({"notNow": {
        "Q:a": {"said": said(&was), "at": at},
        "Q:b": {"said": said(&was), "done": "person", "at": at},
        "Q:c": {"said": "not what a to-do says", "at": at}}});
    let told = told_with(&items.to_string(), &word);
    let states: Vec<&str> = told.iter().map(|(state, _)| state.as_str()).collect();
    assert_eq!(
        states,
        ["later", "later", "now"],
        "a word that names no way it was known done, or whose to-do names none, holds \
         by the rest; one that can't be read holds nothing"
    );
    assert_eq!(
        told[2].1,
        json!({"said": "not now", "at": at, "current": false, "changed": []}),
        "and its to-do is back saying no more than that"
    );
}

#[test]
fn one_of_the_folders_raised_anew_after_his_done_waits_again() {
    let done = 1_794_000_000_000_u64;
    let items = json!([
        {"id": "a", "title": "Before", "ready": true, "raisedAt": "2026-10-01T00:00:00.000Z"},
        {"id": "b", "title": "After", "ready": true, "raisedAt": "2026-12-01T00:00:00.000Z"},
        {"id": "c", "title": "Unsaid", "ready": true},
        {"id": "d", "title": "Put off since", "ready": true,
            "raisedAt": "2026-12-01T00:00:00.000Z"},
        {"id": "e", "title": "Put off before", "ready": true,
            "raisedAt": "2026-12-01T00:00:00.000Z"},
    ]);
    let put = |title: &str, at: u64| json!({"said": said(&json!({"title": title, "ready": true})), "at": at});
    let word = json!({
        "done": {"Q:a": done, "Q:b": done, "Q:c": done, "Q:d": done, "Q:e": done},
        "notNow": {"Q:d": put("Put off since", done + 1),
            "Q:e": put("Put off before", done - 1)}});
    let told = told_with(&items.to_string(), &word);
    let anew = json!({"said": "done", "at": done, "anew": true});
    assert_eq!(
        told,
        [
            ("done".to_owned(), json!({"said": "done", "at": done})),
            ("now".to_owned(), anew.clone()),
            ("done".to_owned(), json!({"said": "done", "at": done})),
            (
                "later".to_owned(),
                json!({"said": "not now", "at": done + 1, "current": true})
            ),
            ("now".to_owned(), anew),
        ],
        "his done stands until its to-do is raised after it, which waits again saying \
         so; put off since, it is put off, and a put-off from before his done is his \
         word no longer"
    );
}

#[test]
fn his_done_on_one_of_the_folders_holds_to_what_it_asked_and_its_raising() {
    let done = 1_794_000_000_000_u64;
    let raised = "2026-10-01T00:00:00.000Z";
    let was = |title: &str| said(&json!({"title": title, "ready": true, "why": "Then."}));
    let on = |title: &str, at: u64| json!({"at": at, "said": was(title), "raised": raised});
    let mut unsaid = on("Never says when", done);
    unsaid["raised"] = Value::Null;
    let kept = [
        ("Q:a", on("Same ask", done)),
        ("Q:b", on("Asked less", done)),
        ("Q:c", on("Raised again", done)),
        ("Q:d", on("Asked otherwise before", done - 1)),
        ("Q:e", json!({"at": done, "said": "{", "raised": raised})),
        ("Q:f", unsaid),
    ];
    let said_done: Value = kept.iter().map(|(key, _)| (*key, done)).collect();
    let kept: Value = kept.into_iter().collect();
    let items = json!([
        {"id": "a", "title": "Same ask", "ready": true, "why": "Now.", "raisedAt": raised},
        {"id": "b", "title": "Asks more", "ready": true, "raisedAt": raised},
        {"id": "c", "title": "Raised again", "ready": true,
            "raisedAt": "2026-12-01T00:00:00.000Z"},
        {"id": "d", "title": "Kept for an older done", "ready": true, "raisedAt": raised},
        {"id": "e", "title": "Kept unread", "ready": true, "raisedAt": raised},
        {"id": "f", "title": "Never says when", "ready": true},
    ]);
    let word = json!({"done": said_done, "doneOn": kept});
    let told = told_with(&items.to_string(), &word);
    let stands = ("done".to_owned(), json!({"said": "done", "at": done}));
    assert_eq!(
        told,
        [
            stands.clone(),
            (
                "now".to_owned(),
                json!({"said": "done", "at": done, "current": false, "changed": ["title"]})
            ),
            (
                "now".to_owned(),
                json!({"said": "done", "at": done, "anew": true})
            ),
            stands.clone(),
            stands.clone(),
            stands,
        ],
        "his done stands while its to-do asks the same under the raising it was given \
         on, in whatever words it says the rest; it waits again, saying what changed, \
         once it asks otherwise, and saying it was raised anew once it is; what was \
         kept for an older done of his, or can't be read, leaves his done standing"
    );
}

#[test]
fn his_put_off_on_a_done_that_came_back_by_its_ask_is_his_word() {
    let done = 1_794_000_000_000_u64;
    let raised = "2026-10-01T00:00:00.000Z";
    let was = |title: &str| said(&json!({"title": title, "ready": true}));
    let on = |title: &str, at: u64| json!({"at": at, "said": was(title), "raised": raised});
    let items = json!([
        {"id": "a", "title": "Asks more", "ready": true, "raisedAt": raised},
        {"id": "b", "title": "Asks more", "ready": true, "raisedAt": raised},
        {"id": "c", "title": "Asks yet more", "ready": true, "raisedAt": raised},
    ]);
    let asked_less = on("Asked less", done);
    let word = json!({
        "done": {"Q:a": done, "Q:b": done, "Q:c": done},
        "doneOn": {"Q:a": asked_less, "Q:b": asked_less, "Q:c": asked_less},
        "notNow": {
            "Q:a": on("Asks more", done + 1),
            "Q:b": on("Asks more", done - 1),
            "Q:c": on("Asks more", done + 1),
        },
    });
    let told = told_with(&items.to_string(), &word);
    assert_eq!(
        told,
        [
            (
                "later".to_owned(),
                json!({"said": "not now", "at": done + 1, "current": true})
            ),
            (
                "now".to_owned(),
                json!({"said": "done", "at": done, "current": false, "changed": ["title"]})
            ),
            (
                "now".to_owned(),
                json!({"said": "not now", "at": done + 1, "current": false,
                    "changed": ["title"]})
            ),
        ],
        "a put-off he gives on a done that came back by its ask is the later word and \
         holds while the to-do asks what it asked then; one from before that done is \
         his word no longer; and one that asks otherwise again waits under the put-off"
    );
}

#[test]
fn his_put_off_on_one_of_the_folders_raised_anew_waits_again() {
    let at = 1_794_000_000_001_u64;
    let before = "2026-10-01T00:00:00.000Z";
    let since = "2026-12-01T00:00:00.000Z";
    let was = said(&json!({"title": "Put off", "ready": true}));
    let items = json!([
        {"id": "a", "title": "Put off", "ready": true, "raisedAt": since},
        {"id": "b", "title": "Put off", "ready": true, "raisedAt": before},
        {"id": "c", "title": "Put off", "ready": true, "raisedAt": since},
        {"id": "d", "title": "Put off", "ready": true, "raisedAt": since},
    ]);
    let word = json!({"notNow": {
        "Q:a": {"said": was, "at": at, "raised": before},
        "Q:b": {"said": was, "at": at, "raised": before},
        "Q:c": {"said": was, "at": at},
        "Q:d": {"said": was, "at": at, "raised": null},
    }});
    let told = told_with(&items.to_string(), &word);
    let anew = (
        "now".to_owned(),
        json!({"said": "not now", "at": at, "anew": true}),
    );
    let holds = (
        "later".to_owned(),
        json!({"said": "not now", "at": at, "current": true}),
    );
    assert_eq!(
        told,
        [anew.clone(), holds.clone(), holds, anew],
        "his put-off stands under the raising it was given on; raised anew, its to-do \
         waits again saying so, as does one that said no raising then and says one \
         now; a put-off kept before its raising was kept holds as it held"
    );
}

#[test]
fn his_done_on_one_said_elsewhere_stands_whenever_its_machine_says_it_was_raised() {
    let todos = in_file(
        r#"{"quest":"Q","items":[
        {"id":"far","title":"Said elsewhere","ready":true,
         "raisedAt":"2026-12-01T00:00:00.000Z"}]}"#,
    );
    let mut far = Settled::default();
    far.say("done", "Q:far", &said(&todos[0].item), 1_794_000_000_000);
    let afar = BTreeMap::from([("Q:far".to_owned(), "its sayer")]);
    let word = Settled::default().beside(&far, &afar);
    let records = records(&todos, &BTreeMap::new(), &[], &word, None);
    assert_eq!(
        (&records[0]["state"], &records[0]["joel"]),
        (
            &json!("done"),
            &json!({"said": "done", "at": 1_794_000_000_000_u64})
        ),
        "another machine's clock, which says when it was raised, never brings back one \
         he said done here: only the saying it was given on tells that (acts.rs)"
    );
}

#[test]
fn each_look_is_held_whole_and_counted_by_its_state() {
    let looks = [
        json!({"id": "a1", "kind": "pr", "title": "Fix", "state": "waiting"}),
        json!({"id": "b2", "kind": "page", "title": "Site", "state": "opened"}),
        json!({"id": "c3", "kind": "file", "title": "Notes", "state": "waiting"}),
    ];
    let records = records(&[], &BTreeMap::new(), &looks, &Settled::default(), None);
    assert_eq!(
        records[0],
        json!({"key": "look:a1", "kind": "look", "look": looks[0]}),
        "a look's file whole, under its own key"
    );
    assert_eq!(
        summary(&records)["looks"],
        json!({"waiting": 2, "opened": 1}),
        "looks counted by state"
    );
}

#[test]
fn each_list_is_in_the_order_joel_does_them_and_an_untitled_one_is_left_out() {
    let todos = in_file(
        r#"{"quest":"Q","items":[
        {"id":"slow","title":"Slow","ready":true,"minutes":30},
        {"id":"later","title":"Later","ready":true,"at":"2026-11-10T15:00:00Z"},
        {"id":"soon","title":"Soon","ready":true,"at":"2026-11-10T09:00:00Z"},
        {"id":"quick","title":"Quick","ready":true,"minutes":2},
        {"id":"untitled","ready":true},
        {"id":"waits","title":"Waits","ready":false,"minutes":1}]}"#,
    );
    let records = records(&todos, &BTreeMap::new(), &[], &Settled::default(), None);
    let listed: Vec<(&str, &str, u64)> = records
        .iter()
        .filter(|r| r["kind"] == "to-do")
        .map(|r| {
            (
                r["item"]["id"].as_str().unwrap_or_default(),
                r["state"].as_str().unwrap_or_default(),
                r["order"].as_u64().unwrap_or(u64::MAX),
            )
        })
        .collect();
    assert_eq!(
        listed,
        [
            ("soon", "now", 0),
            ("later", "now", 1),
            ("waits", "later", 0),
            ("quick", "now", 2),
            ("slow", "now", 3),
        ],
        "for a time first, soonest first, then the quickest, each list counted apart"
    );
}

#[test]
fn a_number_is_said_as_javascript_says_it() {
    assert_eq!(
        said(&json!({"title": "T", "minutes": 5.0})),
        said(&json!({"title": "T", "minutes": 5})),
        "5.0 is written 5, as JSON.stringify writes it"
    );
    assert!(
        said(&json!({"title": "T", "minutes": 2.5})).contains("2.5"),
        "a fraction is kept"
    );
}

#[test]
fn joels_word_unread_keeps_the_last_he_said() {
    let dir = tempfile::tempdir().expect("a folder");
    let path = dir.path().join("settled.json");
    let mut beside = Beside::default();
    fs::write(&path, r#"{"done":{"Q:a":1},"notNow":{}}"#).expect("written");
    beside.read(None, Some(&path));
    assert_eq!(
        beside.settled_standing,
        json!({"state": "answering"}),
        "his word read"
    );
    fs::write(&path, r#"{"done":"#).expect("written");
    beside.read(None, Some(&path));
    assert_eq!(
        beside.settled_standing["state"], "failing",
        "a word that can't be read fails"
    );
    assert!(
        beside.settled.done.contains_key("Q:a"),
        "and the last he said is kept"
    );
    fs::remove_file(&path).expect("removed");
    beside.read(None, Some(&path));
    assert_eq!(
        (
            beside.settled_standing["state"].clone(),
            beside.settled.done.len()
        ),
        (json!("absent"), 0),
        "his word gone is none"
    );
}

#[test]
fn a_look_that_cant_be_read_is_named() {
    let dir = tempfile::tempdir().expect("a folder");
    fs::write(
        dir.path().join("a1.json"),
        r#"{"id":"a1","state":"waiting"}"#,
    )
    .expect("written");
    fs::write(dir.path().join("b2.json"), r#"{"id":"#).expect("written");
    fs::write(dir.path().join("c3.json"), r#"{"state":"waiting"}"#).expect("written");
    let (looks, unread) = looks_in(dir.path());
    assert_eq!(looks.len(), 1, "only a look with an id is held: {looks:?}");
    assert_eq!(
        left_out(&unread),
        [
            ("b2.json", "it isn't written as a look is"),
            ("c3.json", "it holds no id")
        ],
        "each other is named, with why"
    );
}

/// Those left out, each by its file's name and why, in name order.
fn left_out<'a>(unread: &'a [(String, &'static str)]) -> Vec<(&'a str, &'static str)> {
    let mut named: Vec<(&str, &'static str)> = unread
        .iter()
        .map(|(path, why)| (path.rsplit('/').next().unwrap_or(""), *why))
        .collect();
    named.sort_unstable();
    named
}

#[test]
fn a_look_is_read_only_from_the_file_named_for_its_id() {
    let dir = tempfile::tempdir().expect("a folder");
    let look = |id: &str, title: &str| json!({"id": id, "title": title}).to_string();
    for (name, text) in [
        ("a1.json", look("a1", "Its Own")),
        ("a2.json", look("a1", "A Copy Under Another Name")),
        ("A1.json", look("a1", "A Copy in Another Case")),
        ("a1.json.json", look("a1", "A Copy Named Past It")),
        (".h1.json", look(".h1", "A Hidden One")),
        (
            "want:SKIFF1:approve.json",
            look("want:SKIFF1:approve", "One in the Shell's Own Names"),
        ),
    ] {
        fs::write(dir.path().join(name), text).expect("written");
    }
    let (looks, unread) = looks_in(dir.path());
    let titles: Vec<&Value> = looks.iter().map(|look| &look["title"]).collect();
    assert_eq!(titles, ["Its Own"], "only its own file is its look");
    let other = "it isn't the file named for the id it holds";
    assert_eq!(
        left_out(&unread),
        [
            (".h1.json", other),
            ("A1.json", other),
            ("a1.json.json", other),
            ("a2.json", other),
            ("want:SKIFF1:approve.json", other)
        ],
        "each other is named"
    );
    assert_eq!(
        (own_file("", Some(".json")), own_file("a1", None)),
        (false, false),
        "nor is one with no id, or a name that isn't words"
    );
}

#[test]
fn only_a_plain_file_of_a_looks_size_is_read() {
    use std::os::unix::ffi::OsStrExt;

    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("looks");
    fs::create_dir(&folder).expect("made");
    // One as large as a look may be is read, padded to the byte.
    let sized = |id: &str, length: u64| {
        let bare = json!({"id": id, "pad": ""}).to_string().len();
        let pad = usize::try_from(length).expect("a length") - bare;
        json!({"id": id, "pad": "x".repeat(pad)}).to_string()
    };
    fs::write(folder.join("a1.json"), sized("a1", LARGEST_LOOK)).expect("written");
    fs::write(folder.join("b1.json"), sized("b1", LARGEST_LOOK + 1)).expect("written");
    // A link to a look kept elsewhere, and a pipe nobody writes.
    let elsewhere = dir.path().join("c1.json");
    fs::write(&elsewhere, r#"{"id":"c1"}"#).expect("written");
    std::os::unix::fs::symlink(&elsewhere, folder.join("c1.json")).expect("linked");
    let pipe =
        std::ffi::CString::new(folder.join("d1.json").as_os_str().as_bytes()).expect("a path");
    // SAFETY: pipe is a C string that outlives the call, which keeps
    // nothing of it.
    let made = unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) };
    assert_eq!(made, 0, "a pipe is made");
    let (looks, unread) = looks_in(&folder);
    let ids: Vec<&Value> = looks.iter().map(|look| &look["id"]).collect();
    assert_eq!(ids, ["a1"], "only the plain file within the size");
    assert_eq!(
        left_out(&unread),
        [
            ("b1.json", "it is larger than a look may be"),
            ("c1.json", "it can't be opened as a plain file"),
            ("d1.json", "it is no plain file")
        ],
        "each other is named, with why"
    );
}

#[test]
fn two_sayings_of_a_to_do_ask_apart_only_by_what_it_asks_of_him() {
    let first = json!({"title": "Sign in", "why": "Only you can.", "minutes": 2,
        "ready": false, "steps": ["Open it"], "at": "2026-12-19T09:00:00Z"});
    let mut reworded = first.clone();
    reworded["why"] = json!("Nobody else may.");
    reworded["minutes"] = json!(5);
    reworded["ready"] = json!(true);
    let mut otherwise = first.clone();
    otherwise["title"] = json!("Sign in again");
    otherwise["steps"] = json!(["Open it", "Type"]);
    otherwise["at"] = Value::Null;
    otherwise["deadline"] = json!("2026-12-20T09:00:00Z");
    let (first, reworded, otherwise) = (said(&first), said(&reworded), said(&otherwise));
    let person = Some("person");
    assert_eq!(
        [
            asks_apart((&first, person), (&reworded, person)),
            asks_apart((&first, None), (&reworded, Some("check"))),
            asks_apart((&first, person), (&first, None)),
        ],
        [(); 3].map(|()| Some(Vec::new())),
        "why it waits, how long it takes and whether it is ready are not of its ask, \
         and a saying that names no way it is known done counts as unchanged"
    );
    assert_eq!(
        asks_apart((&first, person), (&otherwise, Some("check"))),
        Some(vec!["title", "steps", "at", "deadline", "done"]),
        "each thing it asks that reads otherwise is named, in the order his word's \
         `changed` names them"
    );
    assert_eq!(
        [
            asks_apart(("not what a to-do says", person), (&first, person)),
            asks_apart((&first, person), ("{", person)),
        ],
        [None, None],
        "a saying that can't be read asks nothing that can be told the same"
    );
}

#[test]
fn nothing_waiting_still_counts_none() {
    let records = records(&[], &BTreeMap::new(), &[], &Settled::default(), None);
    assert_eq!(
        records,
        [json!({"key": SUMMARY, "kind": "waiting",
            "to_dos": {"now": 0, "later": 0, "done": 0}, "looks": {"waiting": 0}})],
        "the count, at none, is the only record"
    );
}
