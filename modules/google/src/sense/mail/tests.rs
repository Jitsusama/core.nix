//! What cells sense of the mail, held to each thing a unit says.

use serde_json::{Value, json};

use super::*;

/// A minute, in milliseconds.
const MINUTE: i64 = 60_000;

/// Noon on Wed 16 Dec 2026, in milliseconds, and as a field says it.
const NOON: i64 = 1_797_422_400_000;
const NOON_SAID: &str = "2026-12-16T12:00:00Z";

/// A piece `id` of the conversation `thread` that came `minutes` after
/// noon from someone else, a writer's own, and wants Joel.
fn letter(id: &str, thread: &str, minutes: i64) -> Letter {
    Letter {
        id: id.to_owned(),
        thread: Some(thread.to_owned()),
        at: NOON + minutes * MINUTE,
        sent: false,
        waiting: true,
        rest: false,
        sort: Sort::Direct,
    }
}

/// The same, of `sort`, unread in the inbox and not marked important:
/// one of the rest, which doesn't want him.
fn unmarked(id: &str, thread: &str, minutes: i64, sort: Sort) -> Letter {
    Letter {
        waiting: false,
        rest: true,
        ..sorted(id, thread, minutes, sort)
    }
}

/// The same, of `sort`.
fn sorted(id: &str, thread: &str, minutes: i64, sort: Sort) -> Letter {
    Letter {
        sort,
        ..letter(id, thread, minutes)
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

/// The lines of the units named, of the mail called `work`, the rest
/// of the unread inbox held.
fn read(letters: &[Letter], tails: &[&str]) -> Vec<Value> {
    let units: Vec<String> = tails.iter().map(|tail| format!("mail/{tail}")).collect();
    lines(letters, &units, "work", true)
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
    let waiting = Letter::read(&record("mail", &json!({})), &[]).expect("mail that wants him");
    assert_eq!(waiting, letter("m1", "19B2C3D4E5F60718", 0));
    assert!(!format!("{waiting:?}").contains("planted"), "{waiting:?}");

    let done = json!({"done": {"how": "read", "at": NOON}});
    let read = Letter::read(&record("mail", &done), &[]).expect("mail he read");
    assert!(!read.waiting, "mail done still wants him");

    let sent = Letter::read(&record("lately", &json!({"sent": true})), &[]).expect("mail he sent");
    assert_eq!(sent, quiet("m1", "19B2C3D4E5F60718", 0, true));

    let rest = Letter::read(&record("rest", &json!({"sort": "list"})), &[]).expect("the rest");
    assert_eq!(rest, unmarked("m1", "19B2C3D4E5F60718", 0, Sort::List));

    for kind in ["meeting", "held", "file", "account", "call"] {
        assert_eq!(Letter::read(&record(kind, &json!({})), &[]), None, "{kind}");
    }
    let timeless = json!({"kind": "mail", "mail": {"id": "m1", "page": "x/t"}});
    assert_eq!(Letter::read(&timeless, &[]), None);
}

#[test]
fn a_record_says_its_sort_but_a_meetings_notes_are_told_by_who_sent_them() {
    let sort = |more: Value, summaries: &[&str]| {
        let summaries: Vec<String> = summaries.iter().map(|&each| each.to_owned()).collect();
        let read = Letter::read(&record("mail", &more), &summaries).expect("mail");
        assert!(!format!("{read:?}").contains("planted"), "{read:?}");
        read.sort
    };
    assert_eq!(
        sort(json!({}), &[]),
        Sort::Direct,
        "a record that says none"
    );
    assert_eq!(sort(json!({"sort": "list"}), &[]), Sort::List);
    assert_eq!(sort(json!({"sort": "notice"}), &[]), Sort::Notice);
    assert_eq!(sort(json!({"sort": "planted"}), &[]), Sort::Direct);
    // The address the record gives is the sender's, compared whatever
    // its letters' case and kept nowhere.
    let notes = ["notes@elsewhere.example", "Sender@Planted.example"];
    assert_eq!(sort(json!({"sort": "notice"}), &notes), Sort::Summary);
    assert_eq!(sort(json!({"sort": "list"}), &notes[..1]), Sort::List);
    assert_eq!(
        sort(json!({"sort": "notice", "address": ""}), &[""]),
        Sort::Summary,
        "an address named is matched as it is written"
    );
}

#[test]
fn a_part_of_the_inbox_says_only_the_mail_of_its_sort() {
    let letters = [
        letter("a", "T1", 0),
        sorted("b", "T2", 5, Sort::Notice),
        sorted("c", "T3", 6, Sort::Notice),
        sorted("d", "T4", 2, Sort::Summary),
        Letter {
            waiting: false,
            ..sorted("e", "T5", 9, Sort::List)
        },
    ];
    let said = read(
        &letters,
        &[
            "work/sorted/direct",
            "work/sorted/notice",
            "work/sorted/summary",
            "work/sorted/list",
            "work/inbox",
            "work/sorted/notice",
        ],
    );
    assert_eq!(
        said,
        [
            json!({"unit": "mail/work/sorted/direct", "fields": {
                "waiting": 1, "latest": NOON_SAID, "thread": "T1",
            }}),
            json!({"unit": "mail/work/sorted/notice", "fields": {
                "waiting": 2, "latest": "2026-12-16T12:06:00Z", "thread": "T3",
            }}),
            json!({"unit": "mail/work/sorted/summary", "fields": {
                "waiting": 1, "latest": "2026-12-16T12:02:00Z", "thread": "T4",
            }}),
            json!({"unit": "mail/work/sorted/list", "fields": {"waiting": 0}}),
            json!({"unit": "mail/work/inbox", "fields": {
                "waiting": 4, "latest": "2026-12-16T12:06:00Z", "thread": "T3",
            }}),
        ],
        "each part once, the whole still every piece that wants him"
    );
    assert_eq!(
        wanted("mail/work/sorted/summary", "work"),
        Some(Wanted::Part(Sort::Summary))
    );
}

/// The node tells a sense every unit beneath its own, so a sort said
/// beneath the inbox would be told to each cell that keeps the whole
/// inbox and wake it for mail it never asked of.
#[test]
fn no_sort_is_said_beneath_the_inbox_so_its_holder_is_told_of_none() {
    let letters = [letter("a", "T1", 0), unmarked("b", "T2", 5, Sort::Direct)];
    let said = read(&letters, &["work/inbox", "work/sorted"]);
    let units: Vec<&str> = said
        .iter()
        .filter_map(|line| line["unit"].as_str())
        .collect();
    assert_eq!(
        units,
        [
            "mail/work/inbox",
            "mail/work/sorted/direct",
            "mail/work/sorted/list",
            "mail/work/sorted/notice",
            "mail/work/sorted/summary",
        ],
        "the sorts named from above are each said by its own unit"
    );
    let beneath: Vec<&&str> = units
        .iter()
        .filter(|unit| unit.starts_with("mail/work/inbox/"))
        .collect();
    assert_eq!(
        beneath,
        Vec::<&&str>::new(),
        "a unit lies beneath the inbox"
    );
    for sort in Sort::ALL {
        let old = format!("mail/work/inbox/{}", sort.word());
        assert_eq!(wanted(&old, "work"), None, "{old} is still read");
    }
    assert_eq!(said[0]["fields"]["waiting"], 1, "the inbox counts the rest");
    assert_eq!(said[1]["fields"]["waiting"], 2, "direct counts no rest");
}

#[test]
fn a_part_reaches_the_unread_mail_gmail_didnt_mark_and_nothing_else_does() {
    let letters = [
        letter("a", "T1", 0),
        unmarked("b", "T2", 5, Sort::Summary),
        unmarked("c", "T1", 7, Sort::Direct),
        unmarked("d", "T4", 8, Sort::List),
        // One of the rest he has since read is held as both, and is
        // the rest's no longer.
        unmarked("e", "T5", 9, Sort::List),
        quiet("e", "T5", 9, false),
    ];
    let units = [
        "work/sorted/summary",
        "work/sorted/direct",
        "work/sorted/list",
        "work/inbox",
        "work/threads/T1",
    ];
    assert_eq!(
        read(&letters, &units),
        [
            json!({"unit": "mail/work/sorted/summary", "fields": {
                "waiting": 1, "latest": "2026-12-16T12:05:00Z", "thread": "T2",
            }}),
            json!({"unit": "mail/work/sorted/direct", "fields": {
                "waiting": 2, "latest": "2026-12-16T12:07:00Z", "thread": "T1",
            }}),
            json!({"unit": "mail/work/sorted/list", "fields": {
                "waiting": 1, "latest": "2026-12-16T12:08:00Z", "thread": "T4",
            }}),
            json!({"unit": "mail/work/inbox", "fields": {
                "waiting": 1, "latest": NOON_SAID, "thread": "T1",
            }}),
            json!({"unit": "mail/work/threads/T1", "fields": {
                "messages": 1, "latest": NOON_SAID, "from": "other", "state": "waiting",
            }}),
        ],
        "the whole inbox and a conversation tell none of the rest"
    );
}

#[test]
fn a_part_is_left_unsaid_while_the_rest_isnt_held() {
    let letters = [letter("a", "T1", 0)];
    let units: Vec<String> = ["mail/work/sorted/direct", "mail/work/inbox"]
        .iter()
        .map(|&unit| unit.to_owned())
        .collect();
    assert!(wants_rest(&units, "work"), "a part wants the rest");
    assert!(!wants_rest(&units[1..], "work"), "the whole inbox wants it");
    assert!(!wants_rest(&units, "home"), "another word's part wants it");
    let said = lines(&letters, &units, "work", false);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["unit"], "mail/work/inbox");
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
    let unnamed = Letter::read(&record("mail", &odd), &[]).expect("mail of an odd conversation");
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
        "work/inbox/planted",
        "work/inbox/direct",
        "work/sorted/planted",
        "work/sorted/direct/more",
        "work/threads",
        "work/threads/t1",
        "work/threads/T1/more",
        "work/sent",
    ];
    assert_eq!(read(&letters, &unread), Vec::<Value>::new());
    assert_eq!(
        lines(&letters, &["calendar/work/events".to_owned()], "work", true),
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
