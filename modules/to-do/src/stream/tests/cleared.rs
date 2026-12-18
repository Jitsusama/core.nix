//! What stream.rs tells of a to-do he cleared: a state of its own that
//! is neither done nor waiting, held to what the to-do asks and to no
//! raising, under a done of his and beside a put-off by which he gave
//! later.

use super::*;

/// When he cleared, in each case.
const AT: u64 = 1_794_000_000_005;

/// What a to-do titled `title` and ready said as he cleared it.
fn was(title: &str) -> String {
    said(&json!({"title": title, "ready": true}))
}

#[test]
fn one_he_cleared_is_neither_done_nor_waiting_and_is_counted_apart() {
    let todos = in_file(
        r#"{"quest":"Q","items":[
        {"id":"a","title":"Cleared","ready":true},
        {"id":"b","title":"Waits","ready":true}]}"#,
    );
    let word = json!({"cleared": {"Q:a": {"said": was("Cleared"), "at": AT, "raised": null}}});
    let settled = settled(&word.to_string()).expect("Joel's word reads");
    let told = records(&todos, &BTreeMap::new(), &[], &settled, None);
    let cleared = told
        .iter()
        .find(|record| record["key"] == "to-do:Q:a")
        .expect("it is still told");
    assert_eq!(
        (&cleared["state"], &cleared["ready"], &cleared["joel"]),
        (
            &json!("cleared"),
            &json!(false),
            &json!({"said": "cleared", "at": AT, "current": true})
        ),
        "a state of its own, nothing to do now, and his word on it"
    );
    assert_eq!(
        summary(&told)["to_dos"],
        json!({"now": 1, "later": 0, "done": 0, "cleared": 1}),
        "counted apart, in none of what waits on him and not as done"
    );
    let none = records(&todos, &BTreeMap::new(), &[], &Settled::default(), None);
    assert_eq!(
        summary(&none)["to_dos"],
        json!({"now": 2, "later": 0, "done": 0}),
        "and no count of the cleared is said while none is"
    );
}

#[test]
fn his_clear_holds_to_what_a_to_do_asks_and_through_any_raising() {
    let before = "2026-10-01T00:00:00.000Z";
    let since = "2026-12-01T00:00:00.000Z";
    let items = json!([
        {"id": "a", "title": "Cleared", "ready": true, "raisedAt": before},
        {"id": "b", "title": "Cleared", "ready": true, "raisedAt": since},
        {"id": "c", "title": "Cleared", "ready": true, "why": "Said otherwise."},
        {"id": "d", "title": "Asks otherwise", "ready": true, "raisedAt": before},
        {"id": "e", "title": "Cleared", "ready": true, "steps": ["One more"]},
    ]);
    let clear = json!({"said": was("Cleared"), "at": AT, "raised": before});
    let word = json!({"cleared": {"Q:a": clear, "Q:b": clear, "Q:c": clear, "Q:d": clear,
        "Q:e": clear}});
    let told = told_with(&items.to_string(), &word);
    let holds = (
        "cleared".to_owned(),
        json!({"said": "cleared", "at": AT, "current": true}),
    );
    let back = |changed: &str| {
        (
            "now".to_owned(),
            json!({"said": "cleared", "at": AT, "current": false, "changed": [changed]}),
        )
    };
    assert_eq!(
        told,
        [
            holds.clone(),
            holds.clone(),
            holds,
            back("title"),
            back("steps")
        ],
        "it stays cleared as it was given, raised anew with the same asking, and \
         reworded in why it waits; one that asks otherwise waits on him again, \
         saying what of its ask changed"
    );
}

#[test]
fn a_done_stands_over_his_clear_and_the_later_of_a_clear_and_a_put_off_is_his_word() {
    let items = json!([
        {"id": "found", "title": "Cleared", "ready": true},
        {"id": "done", "title": "Cleared", "ready": true},
        {"id": "put", "title": "Cleared", "ready": true},
        {"id": "clear", "title": "Cleared", "ready": true},
    ]);
    let asked = was("Cleared");
    let clear = json!({"said": asked, "at": AT, "raised": null});
    let put = |at: u64| json!({"said": asked, "at": at, "raised": null});
    let word = json!({
        "done": {"Q:done": AT - 1},
        "doneOn": {"Q:done": {"said": asked, "at": AT - 1, "raised": null}},
        "notNow": {"Q:put": put(AT + 1), "Q:clear": put(AT - 1)},
        "cleared": {"Q:found": clear, "Q:done": clear, "Q:put": clear, "Q:clear": clear}});
    let todos = in_file(&format!(r#"{{"quest":"Q","items":{items}}}"#));
    let settled = settled(&word.to_string()).expect("Joel's word reads");
    let records = records(&todos, &found("Q:found", State::Done), &[], &settled, None);
    let told = |id: &str| {
        let record = records.iter().find(|told| told["item"]["id"] == id);
        let record = record.expect("each to-do is told");
        (record["state"].clone(), record["joel"]["said"].clone())
    };
    assert_eq!(
        [told("found"), told("done"), told("put"), told("clear")],
        [
            (json!("done"), json!("cleared")),
            (json!("done"), json!("done")),
            (json!("later"), json!("not now")),
            (json!("cleared"), json!("cleared")),
        ],
        "one found done is done whatever he cleared; his done that stands is his \
         word over his clear; a put-off given after the clear is his word, and a \
         clear given after the put-off is"
    );
}

#[test]
fn his_clear_on_one_said_elsewhere_is_told_beside_the_files_as_his_other_words_are() {
    let todos = in_file(
        r#"{"quest":"Q","items":[
        {"id":"far","title":"Said elsewhere","ready":true}]}"#,
    );
    let mut far = Settled::default();
    far.say("cleared", "Q:far", &said(&todos[0].item), AT);
    let afar = BTreeMap::from([("Q:far".to_owned(), "its sayer")]);
    let file = json!({"cleared": {"Q:far": {"said": "[]", "at": 1}}});
    let file = settled(&file.to_string()).expect("Joel's word reads");
    let records = records(
        &todos,
        &BTreeMap::new(),
        &[],
        &file.beside(&far, &afar),
        None,
    );
    assert_eq!(
        (&records[0]["state"], &records[0]["joel"]),
        (
            &json!("cleared"),
            &json!({"said": "cleared", "at": AT, "current": true})
        ),
        "the daemon's own word on it is told, and never the file's for that key"
    );
}
