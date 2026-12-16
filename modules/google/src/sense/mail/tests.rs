//! What cells sense of the mail, held to each thing a unit says.

use serde_json::{Value, json};

use super::*;

/// A minute, in milliseconds.
const MINUTE: i64 = 60_000;

/// Noon on Wed 16 Dec 2026, in milliseconds, and as a field says it.
const NOON: i64 = 1_797_422_400_000;
const NOON_SAID: &str = "2026-12-16T12:00:00Z";

/// A piece `id` of the conversation `thread` that came `minutes` after
/// noon from someone else, and wants Joel.
fn letter(id: &str, thread: &str, minutes: i64) -> Letter {
    Letter {
        id: id.to_owned(),
        thread: Some(thread.to_owned()),
        at: NOON + minutes * MINUTE,
        sent: false,
        waiting: true,
    }
}

/// The same, read or sent, so it wants him no more.
fn quiet(id: &str, thread: &str, minutes: i64, sent: bool) -> Letter {
    Letter {
        sent,
        waiting: false,
        ..letter(id, thread, minutes)
    }
}

/// The lines of the units named, of the mail called `work`.
fn read(letters: &[Letter], tails: &[&str]) -> Vec<Value> {
    let units: Vec<String> = tails.iter().map(|tail| format!("mail/{tail}")).collect();
    lines(letters, &units, "work")
}

/// A record of `kind` as the daemon tells one, planted with words no
/// reading may hold.
fn record(kind: &str, more: &Value) -> Value {
    let mut told = json!({
        "id": "m1", "from": "planted sender", "address": "sender@planted.example",
        "to": "planted reader", "cc": "", "others": ["other@planted.example"],
        "subject": "planted subject", "at": NOON,
        "page": "https://mail.google.com/mail/u/0/#inbox/19b2c3d4e5f60718",
        "body": "planted words", "attachments": [{"name": "planted.pdf"}],
    });
    for (name, value) in more.as_object().into_iter().flatten() {
        told[name] = value.clone();
    }
    json!({"key": format!("{kind}:m1"), "kind": kind, kind: told})
}

#[test]
fn a_record_is_read_for_its_ids_its_time_and_how_it_stands_alone() {
    let waiting = Letter::read(&record("mail", &json!({}))).expect("mail that wants him");
    assert_eq!(waiting, letter("m1", "19B2C3D4E5F60718", 0));
    assert!(!format!("{waiting:?}").contains("planted"), "{waiting:?}");

    let done = json!({"done": {"how": "read", "at": NOON}});
    let read = Letter::read(&record("mail", &done)).expect("mail he read");
    assert!(!read.waiting, "mail done still wants him");

    let sent = Letter::read(&record("lately", &json!({"sent": true}))).expect("mail he sent");
    assert_eq!(sent, quiet("m1", "19B2C3D4E5F60718", 0, true));

    for kind in ["meeting", "held", "file", "account", "call"] {
        assert_eq!(Letter::read(&record(kind, &json!({}))), None, "{kind}");
    }
    let timeless = json!({"kind": "mail", "mail": {"id": "m1", "page": "x/t"}});
    assert_eq!(Letter::read(&timeless), None);
}

#[test]
fn a_conversation_is_named_as_a_unit_holds_it_or_not_at_all() {
    assert_eq!(
        thread("19b2c3d4e5f60718").as_deref(),
        Some("19B2C3D4E5F60718")
    );
    assert_eq!(thread(&"a".repeat(32)), Some("A".repeat(32)));
    for id in [
        "",
        "19B2c3",
        "19b2-c3",
        "19b2/c3",
        "19b2 c3",
        &"a".repeat(33),
    ] {
        assert_eq!(thread(id), None, "{id:?}");
    }
    let odd = json!({"page": "https://mail.google.com/mail/u/0/#inbox/Odd_One"});
    let unnamed = Letter::read(&record("mail", &odd)).expect("mail of an odd conversation");
    assert_eq!(unnamed.thread, None);
    // It is still counted among what wants him.
    let said = read(&[unnamed], &["work/inbox"]);
    assert_eq!(
        said[0]["fields"],
        json!({"waiting": 1, "latest": NOON_SAID})
    );
}

#[test]
fn the_inbox_says_how_many_want_him_and_the_newest_of_them() {
    let letters = [
        letter("a", "T1", 0),
        letter("b", "T2", 5),
        quiet("c", "T3", 9, false),
        quiet("d", "T2", 7, true),
    ];
    let said = read(&letters, &["work", "work/inbox", "work"]);
    assert_eq!(
        said,
        [json!({"unit": "mail/work/inbox", "fields": {
            "waiting": 2, "latest": "2026-12-16T12:05:00Z", "thread": "T2",
        }})]
    );

    let none = read(&letters[2..], &["work/inbox"]);
    assert_eq!(none[0]["fields"], json!({"waiting": 0}));
    assert_eq!(
        read(&[], &["work/inbox"])[0]["fields"],
        json!({"waiting": 0})
    );
}

#[test]
fn a_piece_in_two_of_the_daemons_lists_is_counted_once() {
    // Mail that wanted him and was read within the day is held as both.
    let letters = [letter("a", "T1", 0), quiet("a", "T1", 0, false)];
    let said = read(&letters, &["work/inbox", "work/threads/T1"]);
    assert_eq!(said[0]["fields"]["waiting"], 1);
    assert_eq!(said[1]["fields"]["messages"], 1);
    assert_eq!(said[1]["fields"]["state"], "waiting");
    // Whichever list comes first.
    let turned = [quiet("a", "T1", 0, false), letter("a", "T1", 0)];
    assert_eq!(
        read(&turned, &["work/threads/T1"])[0]["fields"]["state"],
        "waiting"
    );
}

#[test]
fn a_conversation_says_its_pieces_its_newest_and_how_it_stands() {
    let letters = [
        quiet("a", "T1", 0, false),
        quiet("b", "T1", 3, true),
        letter("c", "T2", 4),
        quiet("d", "T2", 1, true),
    ];
    let said = read(
        &letters,
        &["work/threads/T1", "work/threads/T2", "work/threads/T9"],
    );
    assert_eq!(
        said,
        [
            json!({"unit": "mail/work/threads/T1", "fields": {
                "messages": 2, "latest": "2026-12-16T12:03:00Z", "from": "him", "state": "quiet",
            }}),
            json!({"unit": "mail/work/threads/T2", "fields": {
                "messages": 2, "latest": "2026-12-16T12:04:00Z", "from": "other",
                "state": "waiting",
            }}),
            json!({"unit": "mail/work/threads/T9", "fields": {"state": "none"}}),
        ]
    );
}

#[test]
fn a_unit_of_another_word_or_shape_is_left_unsaid() {
    let letters = [letter("a", "T1", 0)];
    let unread = [
        "home/inbox",
        "works/inbox",
        "work/inbox/T1",
        "work/threads",
        "work/threads/t1",
        "work/threads/T1/more",
        "work/sent",
    ];
    assert_eq!(read(&letters, &unread), Vec::<Value>::new());
    assert_eq!(
        lines(&letters, &["calendar/work/events".to_owned()], "work"),
        Vec::<Value>::new()
    );
    assert_eq!(wanted("mail/work", "work"), Some(Wanted::Inbox));
    assert_eq!(
        wanted("mail/work/threads/T1", "work"),
        Some(Wanted::Thread("T1".to_owned()))
    );
}

#[test]
fn a_time_no_field_holds_is_left_out_and_the_rest_said() {
    let far = Letter {
        at: i64::MAX,
        ..letter("a", "T1", 0)
    };
    let said = read(&[far], &["work/inbox", "work/threads/T1"]);
    assert_eq!(said[0]["fields"], json!({"waiting": 1, "thread": "T1"}));
    assert_eq!(
        said[1]["fields"],
        json!({"messages": 1, "from": "other", "state": "waiting"})
    );
}
