//! What rose.rs holds: a to-do's record says why it rose under now and
//! keeps saying so while it stands there, a rising said noticed is
//! spent, the book is kept through a start, one that left and came
//! back as it was keeps its rising, and the journal is told of each
//! to-do of the folder's as it is listed and as it leaves.

use std::fs;

use serde_json::json;

use super::*;

/// A moment, in milliseconds, and when each to-do here was raised.
const THEN: u64 = 1_797_591_600_000;
const NINE: &str = "2026-12-18T09:00:00Z";
const TEN: &str = "2026-12-18T10:00:00Z";

fn unwoken() -> Wake {
    Box::new(|| {})
}

/// The record of the folder's to-do `key`, a quest and an id, as it
/// is told in `state`, raised at nine by the session SKIFF1.
fn row(key: &str, state: &str) -> Value {
    let (quest, id) = key.split_once(':').unwrap_or(("Q", key));
    json!({
        "key": format!("to-do:{key}"), "kind": "to-do", "state": state, "order": 0,
        "ready": state == "now",
        "item": {"id": id, "quest": quest, "title": "Sign in", "why": "it expired",
            "raisedAt": NINE, "owner": {"address": "SKIFF1", "sandbox": "none"},
            "doneWhen": {"by": "person"}},
    })
}

/// `record` saying `value` at `pointer` besides.
fn with(mut record: Value, pointer: &str, value: Value) -> Value {
    let (parent, name) = pointer.rsplit_once('/').unwrap_or(("", pointer));
    let parent = if parent.is_empty() {
        Some(&mut record)
    } else {
        record.pointer_mut(parent)
    };
    if let Some(parent) = parent.and_then(Value::as_object_mut) {
        parent.insert(name.to_owned(), value);
    }
    record
}

/// `record` as one a session on another machine says.
fn far(record: Value) -> Value {
    let record = with(record, "/far", json!(true));
    with(record, "/of", json!("SKIFF1/s-skiff"))
}

/// His done on `record`, standing, and his put-off.
fn done(record: Value) -> Value {
    with(record, "/joel", json!({"said": "done", "at": 5}))
}

fn put_off(record: Value) -> Value {
    let word = json!({"said": "not now", "at": 5, "current": true});
    with(record, "/joel", word)
}

/// `records` as `book` stamps them `seconds` after [`THEN`], and what
/// the journal is told.
fn stamped(book: &Rose, records: &[Value], seconds: u64) -> (Vec<Value>, Vec<String>) {
    let mut records = records.to_vec();
    let lines = book.stamp(&mut records, THEN + seconds * 1000);
    (records, lines)
}

/// What a to-do's record says of why it rose once it was told as each
/// of `tellings` in turn, the first a second after a book began.
fn rose_through(tellings: &[Value]) -> Value {
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[], 0);
    let mut last = Value::Null;
    for (turn, telling) in (1..).zip(tellings) {
        let (told, _) = stamped(&book, std::slice::from_ref(telling), turn);
        last = told[0].get("rose").cloned().unwrap_or(Value::Null);
    }
    last
}

#[test]
fn a_to_do_first_told_under_now_rose_new_and_one_that_stood_before_the_book_bears_none() {
    let book = Rose::keeping(None, unwoken());
    let stood = [row("Q:stood", "now"), row("Q:held", "later")];
    let (told, _) = stamped(&book, &stood, 0);
    assert_eq!(
        (told[0].get("rose"), told[1].get("rose")),
        (None, None),
        "a row that stood as the book began was said to have risen"
    );
    let more = [stood[0].clone(), stood[1].clone(), row("Q:new", "now")];
    let (told, _) = stamped(&book, &more, 1);
    let rose = &told[2]["rose"];
    assert_eq!(
        (
            told[0].get("rose"),
            &rose["why"],
            rose["at"].is_string(),
            rose.get("spent"),
            rose.get("changed"),
            rose.get("from")
        ),
        (None, &json!("new"), true, None, None, None),
        "one first told under now rose new, with a token and nothing else; the row \
         that stood still bears none: {told:?}"
    );
    let ready = [stood[0].clone(), row("Q:held", "now"), more[2].clone()];
    let (told, _) = stamped(&book, &ready, 2);
    assert_eq!(
        (&told[1]["rose"]["why"], &told[2]["rose"]),
        (&json!("new"), rose),
        "one its owner held, ready for the first time, is new to him; and the rising \
         of the row beside it did not move"
    );
}

#[test]
fn a_rising_stays_as_it_was_while_its_row_stands_under_now() {
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[], 0);
    let (first, _) = stamped(&book, &[row("Q:a", "now")], 1);
    let reworded = with(row("Q:a", "now"), "/item/why", json!("it expired again"));
    let retitled = with(reworded, "/item/title", json!("Sign in to the forge"));
    let (later, _) = stamped(&book, &[retitled], 90);
    assert_eq!(
        (&later[0]["rose"], &first[0]["rose"]["why"]),
        (&first[0]["rose"], &json!("new")),
        "a row that stayed under now, whatever else it came to say, rose again"
    );
    let held = stamped(&book, &[row("Q:a", "later")], 91).0;
    let down = stamped(&book, &[done(row("Q:a", "done"))], 92).0;
    assert_eq!(
        (held[0].get("rose"), down[0].get("rose")),
        (None, None),
        "a row that is not under now says it rose"
    );
}

/// Holds each of `cases` to why its to-do rose, and to what of its
/// ask changed: what the case is, the tellings in turn, and those two.
fn each_says(cases: Vec<(&str, Vec<Value>, Value, Value)>) {
    for (which, tellings, why, changed) in cases {
        let rose = rose_through(&tellings);
        assert_eq!(
            (&rose["why"], rose.get("changed").unwrap_or(&Value::Null)),
            (&why, &changed),
            "{which}: {rose}"
        );
    }
}

#[test]
fn a_row_of_the_folders_back_under_now_says_why_it_is() {
    let now = || row("Q:a", "now");
    let anew = |said: &str| json!({"said": said, "at": 5, "anew": true});
    each_says(vec![
        (
            "his done, and its to-do raised anew after",
            vec![done(row("Q:a", "done")), with(now(), "/joel", anew("done"))],
            json!("again"),
            Value::Null,
        ),
        (
            "his put-off, and its to-do raised anew after",
            vec![
                put_off(row("Q:a", "later")),
                with(now(), "/joel", anew("not now")),
            ],
            json!("again"),
            Value::Null,
        ),
        (
            "his done, and its to-do asking otherwise",
            vec![
                done(row("Q:a", "done")),
                with(
                    now(),
                    "/joel",
                    json!({"said": "done", "at": 5, "current": false,
                        "changed": ["title", "done"]}),
                ),
            ],
            json!("changed"),
            json!(["title", "done"]),
        ),
        (
            "one that stood under now, was held by its owner and is ready again",
            vec![now(), row("Q:a", "later"), now()],
            json!("ready"),
            Value::Null,
        ),
        (
            "his put-off taken back",
            vec![put_off(row("Q:a", "later")), now()],
            json!("back"),
            Value::Null,
        ),
    ]);
}

#[test]
fn a_far_row_back_under_now_says_why_it_is() {
    let now = || row("Q:a", "now");
    each_says(vec![
        (
            "a far one's done unsent for so long that it waits on him again",
            vec![
                far(done(row("Q:a", "done"))),
                with(far(now()), "/owed", json!({"since": NINE})),
            ],
            json!("owed"),
            Value::Null,
        ),
        (
            "a far one's done its session turned back",
            vec![
                far(done(row("Q:a", "done"))),
                with(far(now()), "/turnedBack", json!({"at": NINE, "times": 1})),
            ],
            json!("turnedBack"),
            Value::Null,
        ),
        (
            "a far one's done its session took, and the to-do said again",
            vec![far(done(row("Q:a", "done"))), far(now())],
            json!("again"),
            Value::Null,
        ),
        (
            "a far one's done, and the to-do said again asking otherwise",
            vec![
                far(done(row("Q:a", "done"))),
                with(far(now()), "/item/title", json!("Sign in twice")),
            ],
            json!("changed"),
            json!(["title"]),
        ),
        (
            "a far one's put-off the daemon holds no longer, its to-do as it was",
            vec![far(put_off(row("Q:a", "later"))), far(now())],
            json!("back"),
            Value::Null,
        ),
        (
            "a far one's put-off, and the to-do raised at another time since",
            vec![
                far(put_off(row("Q:a", "later"))),
                with(far(now()), "/item/raisedAt", json!(TEN)),
            ],
            json!("again"),
            Value::Null,
        ),
    ]);
}

#[test]
fn a_done_first_turned_back_on_a_row_under_now_is_a_rising_of_its_own() {
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[], 0);
    let owed = with(far(row("Q:a", "now")), "/owed", json!({"since": NINE}));
    stamped(&book, &[far(done(row("Q:a", "done")))], 1);
    let (first, _) = stamped(&book, std::slice::from_ref(&owed), 70);
    let turned = with(owed, "/turnedBack", json!({"at": TEN, "times": 1}));
    let (after, _) = stamped(&book, std::slice::from_ref(&turned), 80);
    let (still, _) = stamped(&book, &[turned], 90);
    assert_eq!(
        (
            &first[0]["rose"]["why"],
            &after[0]["rose"]["why"],
            after[0]["rose"]["at"] == first[0]["rose"]["at"],
            still[0]["rose"] == after[0]["rose"]
        ),
        (&json!("owed"), &json!("turnedBack"), false, true),
        "back for a done unsent, then turned back by its session: that is a rising \
         with a token of its own, once"
    );
}

/// What `book` answers a surface's word that it noticed the rising
/// `at` of `item`: whether it is taken, and its refusal's code.
fn noticed(book: &Rose, item: &str, at: &Value) -> (Value, Value) {
    let at = at.as_str().unwrap_or_default().to_owned();
    let answer = book.noticed(&Noticed {
        item: item.to_owned(),
        at,
    });
    (answer["noticed"].clone(), answer["error"]["code"].clone())
}

#[test]
fn a_rising_said_noticed_is_spent_and_the_next_rising_is_not() {
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[], 0);
    let (told, _) = stamped(&book, &[row("Q:a", "now")], 1);
    let at = told[0]["rose"]["at"].clone();
    assert_eq!(
        [
            noticed(&book, "Q:none", &at),
            noticed(&book, "Q:a", &json!("")),
            noticed(&book, "", &at),
            noticed(&book, "Q:a", &json!("2026-12-18T08:00:00Z")),
        ],
        [
            (Value::Null, json!("unknown-item")),
            (Value::Null, json!("bad-ask")),
            (Value::Null, json!("bad-ask")),
            (Value::Null, json!("changed")),
        ],
        "a rising of no to-do told, one named in no words, and one that is not the \
         record's by now are each refused"
    );
    let (unspent, _) = stamped(&book, &[row("Q:a", "now")], 2);
    assert_eq!(
        unspent[0]["rose"].get("spent"),
        None,
        "a refused word spent the rising"
    );
    assert_eq!(
        [noticed(&book, "Q:a", &at), noticed(&book, "Q:a", &at)],
        [(json!(true), Value::Null), (json!(true), Value::Null)],
        "the rising's own token, said once and again"
    );
    let (spent, _) = stamped(&book, &[row("Q:a", "now")], 3);
    assert_eq!(
        (&spent[0]["rose"]["spent"], &spent[0]["rose"]["at"]),
        (&json!(true), &at),
        "said noticed, the rising is spent and is the same rising"
    );
    stamped(&book, &[put_off(row("Q:a", "later"))], 4);
    let (back, _) = stamped(&book, &[row("Q:a", "now")], 5);
    assert_eq!(
        (
            &back[0]["rose"]["why"],
            back[0]["rose"].get("spent"),
            back[0]["rose"]["at"] == at
        ),
        (&json!("back"), None, false),
        "the next rising is another, and is not spent"
    );
    assert_eq!(
        noticed(&book, "Q:a", &at),
        (Value::Null, json!("changed")),
        "the first rising's token, said of the second"
    );
}

#[test]
fn noticing_a_rising_wakes_the_telling_once() {
    let woken = Arc::new(Mutex::new(0_u32));
    let counted = Arc::clone(&woken);
    let wake: Wake = Box::new(move || {
        *counted.lock().unwrap_or_else(PoisonError::into_inner) += 1;
    });
    let book = Rose::keeping(None, wake);
    stamped(&book, &[], 0);
    let (told, _) = stamped(&book, &[row("Q:a", "now")], 1);
    let at = told[0]["rose"]["at"].clone();
    noticed(&book, "Q:a", &json!("another"));
    noticed(&book, "Q:a", &at);
    noticed(&book, "Q:a", &at);
    assert_eq!(
        *woken.lock().unwrap_or_else(PoisonError::into_inner),
        1,
        "the record reads otherwise once: as the rising is first spent"
    );
}

#[test]
fn a_to_do_told_under_another_key_rose_renamed_from_the_one_it_had() {
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[], 0);
    let (first, _) = stamped(&book, &[row("Q:a", "now"), row("Q:other", "now")], 1);
    let at = first[0]["rose"]["at"].clone();
    noticed(&book, "Q:a", &at);
    let renamed = [row("Q:b", "now"), row("Q:other", "now")];
    let (told, _) = stamped(&book, &renamed, 2);
    let rose = &told[0]["rose"];
    assert_eq!(
        (
            &rose["why"],
            &rose["from"],
            rose["at"] == at,
            &rose["spent"]
        ),
        (&json!("renamed"), &json!("to-do:Q:a"), false, &json!(true)),
        "raised when it was and asking what it did, under another id, it is the same \
         to-do renamed, its notice as spent as it was: {rose}"
    );
    let apart = with(row("Q:c", "now"), "/item/raisedAt", json!(TEN));
    let (told, _) = stamped(&book, &[apart, row("Q:other", "now")], 3);
    assert_eq!(
        (&told[0]["rose"]["why"], told[0]["rose"].get("from")),
        (&json!("new"), None),
        "one raised at another time is no renaming of the one that left"
    );
}

#[test]
fn the_book_is_kept_through_a_start_so_no_row_rises_for_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state/rose.json");
    let book = Rose::keeping(Some(path.clone()), unwoken());
    stamped(&book, &[row("Q:stood", "now")], 0);
    let rows = [row("Q:stood", "now"), row("Q:a", "now"), row("Q:b", "now")];
    let (told, _) = stamped(&book, &rows, 1);
    noticed(&book, "Q:a", &told[1]["rose"]["at"]);
    let (before, _) = stamped(&book, &rows, 2);
    let started = Rose::keeping(Some(path.clone()), unwoken());
    let (after, lines) = stamped(&started, &rows, 3_600);
    assert_eq!(
        (after.clone(), lines),
        (before.clone(), Vec::new()),
        "a start of the daemon moved a rising, or the journal was told of a to-do \
         that was listed before it"
    );
    assert_eq!(
        (
            after[0].get("rose"),
            &after[1]["rose"]["spent"],
            &after[2]["rose"]["why"]
        ),
        (None, &json!(true), &json!("new")),
        "the row from before the book bears none still, the spent one is spent, the \
         third is as it rose"
    );
    let other = with(row("Q:c", "now"), "/item/title", json!("Sign out"));
    let (more, _) = stamped(&started, &[rows[0].clone(), other], 3_601);
    assert_eq!(
        more[1]["rose"]["why"], "new",
        "after a start, with its book read, one first told rises as any does"
    );
    fs::write(&path, "{\"v\": 1, \"toDos\": [").unwrap();
    let unread = Rose::keeping(Some(path), unwoken());
    let (told, lines) = stamped(&unread, &rows, 7_200);
    assert_eq!(
        told.iter()
            .map(|record| record.get("rose"))
            .collect::<Vec<_>>(),
        [None, None, None],
        "a book that can't be read is none: every row stood before it"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("<4>") && line.contains("can't be read")),
        "and the journal is told so: {lines:?}"
    );
}

#[test]
fn a_to_do_that_left_and_came_back_as_it_was_keeps_its_rising() {
    let book = Rose::keeping(None, unwoken());
    stamped(&book, &[], 0);
    let (first, _) = stamped(&book, &[row("Q:a", "now")], 1);
    noticed(&book, "Q:a", &first[0]["rose"]["at"]);
    let (first, _) = stamped(&book, &[row("Q:a", "now")], 2);
    stamped(&book, &[], 3);
    let (back, _) = stamped(&book, &[row("Q:a", "now")], 4);
    assert_eq!(
        back[0]["rose"], first[0]["rose"],
        "told no longer for a moment and then as it was, raised when it was, it rose \
         again"
    );
    stamped(&book, &[], 5);
    let raised = with(row("Q:a", "now"), "/item/raisedAt", json!(TEN));
    let (anew, _) = stamped(&book, std::slice::from_ref(&raised), 6);
    assert_eq!(
        (&anew[0]["rose"]["why"], anew[0]["rose"].get("spent")),
        (&json!("new"), None),
        "raised at another time after it left, it is new to him"
    );
    stamped(
        &book,
        &[done(with(row("Q:a", "done"), "/item/raisedAt", json!(TEN)))],
        7,
    );
    stamped(&book, &[], 8);
    let later = with(
        row("Q:a", "now"),
        "/item/raisedAt",
        json!("2026-12-18T11:00:00Z"),
    );
    let (again, _) = stamped(&book, &[later], 9);
    assert_eq!(
        again[0]["rose"]["why"], "again",
        "done by him, gone, and raised once more asking the same, it is said again"
    );
}

#[test]
fn the_journal_is_told_of_a_to_do_of_the_folders_as_it_is_listed_and_as_it_leaves() {
    let book = Rose::keeping(None, unwoken());
    let nameless = with(
        row("Q:quiet", "later"),
        "/item/owner",
        json!({"sandbox": "none"}),
    );
    let rows = [
        row("QEST-1:sign-in", "now"),
        nameless,
        far(row("Q:far", "now")),
    ];
    let (_, lines) = stamped(&book, &rows, 0);
    assert_eq!(
        lines,
        [
            "<6>the to-do quiet of Q, said by a session that goes by no address on this \
             machine, is listed",
            "<6>the to-do sign-in of QEST-1, said by the session SKIFF1 on this machine, \
             is listed",
        ],
        "each of the folder's is said as it is first told, in the words one said on \
         another machine is, and a far one is left to what keeps those"
    );
    let (_, lines) = stamped(&book, &rows, 1);
    assert_eq!(lines, Vec::<String>::new(), "told again, it is listed once");
    let (_, lines) = stamped(&book, &rows[1..], 2);
    assert_eq!(
        lines,
        [
            "<6>the to-do sign-in of QEST-1 left the list: the session SKIFF1, which said \
          it, has it in this machine's folder of to-dos no longer"
        ],
        "and as it leaves, with whose it was"
    );
    let (_, lines) = stamped(&book, &rows, 3);
    assert_eq!(
        lines.len(),
        1,
        "told again after it left, it is listed again: {lines:?}"
    );
    let (_, lines) = stamped(&book, &[], 4);
    assert_eq!(
        lines.len(),
        2,
        "a far one that leaves is said by what keeps those, never here: {lines:?}"
    );
}

#[test]
fn the_journal_is_told_at_most_so_many_lines_of_them_in_a_run() {
    let book = Rose::keeping(None, unwoken());
    let rows: Vec<Value> = (0..LINES_MOST + 40)
        .map(|at| row(&format!("Q:t{at}"), "later"))
        .collect();
    let (_, lines) = stamped(&book, &rows, 0);
    let (_, more) = stamped(&book, &[], 1);
    assert_eq!(
        (lines.len(), more.len()),
        (LINES_MOST + 1, 0),
        "past the most, one line says that no more are told, and none are"
    );
    assert!(
        lines[LINES_MOST].contains("no more are until the to-do daemon starts again"),
        "the last line says so: {}",
        lines[LINES_MOST]
    );
}
