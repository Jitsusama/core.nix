//! Cases for a record in place, a key's file name, the ledger, and
//! lines added to and read from a log.

use super::*;

#[test]
fn a_record_in_place_is_read_as_it_stands_and_one_that_cant_be_read_says_why() {
    let folder = std::env::temp_dir().join(format!("pineapple-in-place-{}", std::process::id()));
    fs::create_dir_all(folder.join("barred.json")).expect("a folder in a record's place");
    fs::write(folder.join("whole.json"), r#"{"id": "whole"}"#).expect("one whole");
    fs::write(folder.join("torn.json"), r#"{"id": "to"#).expect("one torn");
    fs::write(folder.join("cut.json"), b"{\"words\": \"caf\xc3").expect("one cut");
    fs::write(folder.join("shut.json"), b"{\"words\": \"caf\xc3\"}").expect("one shut");
    let no_object = [("list", "[]"), ("null", "null"), ("number", "7")];
    for (name, kept) in no_object {
        fs::write(folder.join(format!("{name}.json")), kept).expect("JSON that is no object");
    }
    let read = |name: &str| in_place(&folder, name);
    for (name, kept) in no_object {
        assert!(
            matches!(read(name), Ok(None)),
            "JSON that is no object, {kept}, is no record, so none reads in its \
             place: {:?}",
            read(name)
        );
    }
    assert!(
        matches!(read("whole"), Ok(Some(record)) if record["id"] == "whole")
            && matches!(read("torn"), Ok(None))
            && matches!(read("cut"), Ok(None))
            && matches!(read("shut"), Ok(None))
            && matches!(read("absent"), Ok(None))
            && read("barred").is_err(),
        "a record reads as it stands, a torn one, one cut short inside a character, \
         one whole but for bytes that are no text, as nothing that lists the stops \
         reads it, and none at all read as none, and one the machine can't read \
         says why, not that none is there: {:?} {:?} {:?} {:?} {:?} {:?}",
        read("whole"),
        read("torn"),
        read("cut"),
        read("shut"),
        read("absent"),
        read("barred")
    );
    fs::remove_dir_all(&folder).expect("the case's folder goes");
}

#[test]
fn a_stops_unconfirmed_copies_are_its_writers_alone_and_say_its_resume_once_each_has_one() {
    let folder = std::env::temp_dir().join(format!("pineapple-copies-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("the case's folder");
    let keep = |name: &str, by: &str, resumed: Value| {
        let record = json!({ "said_by": by, "resumed": resumed });
        fs::write(
            folder.join(format!("{}.json", file_name(name))),
            record.to_string(),
        )
        .expect("a record is kept");
    };
    let (writer, joel) = ("U1 (unconfirmed)", json!({ "at": 7, "by": "joel" }));
    keep("slack:C1:1.2", "U1", Value::Null);
    keep("slack:C1:1.2:unconfirmed:aa", writer, json!({ "at": 3 }));
    keep("slack:C1:1.2:unconfirmed:bb", writer, joel.clone());
    keep(
        "slack:C1:1.2:unconfirmed:cc",
        "U2 (unconfirmed)",
        Value::Null,
    );
    keep("slack:C1:1.25:unconfirmed:dd", writer, Value::Null);
    fs::write(folder.join("slack-C1-1.2-unconfirmed-ee.json"), "{\"said").expect("one torn");
    let copies = copies(&folder, "slack:C1:1.2", writer).expect("the folder is listed");
    let names: Vec<&str> = copies.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["slack-C1-1.2-unconfirmed-aa", "slack-C1-1.2-unconfirmed-bb"],
        "its writer's copies, whatever their words: not the stop itself, another writer's \
         typed copy, another stop's copy or what is no record"
    );
    assert_eq!(
        resumed_in(&copies),
        Some(&joel),
        "each resumed, the stop was, as the last says"
    );
    keep("slack:C1:1.2:unconfirmed:bb", writer, Value::Null);
    let copies = super::copies(&folder, "slack:C1:1.2", writer).expect("the folder is listed");
    assert_eq!(resumed_in(&copies), None, "one still standing, so does it");
    assert_eq!(resumed_in(&[]), None, "no copy says nothing of it");
    let none = super::copies(&folder.join("absent"), "slack:C1:1.2", writer);
    assert!(
        matches!(&none, Ok(none) if none.is_empty()),
        "no folder holds no copy: {none:?}"
    );
    fs::create_dir_all(folder.join("slack-C1-1.2-unconfirmed-ff.json")).expect("one barred");
    let barred = super::copies(&folder, "slack:C1:1.2", writer);
    assert!(
        barred.is_err(),
        "a copy that can't be read may stand, so the rest say nothing of the stop: \
         {barred:?}"
    );
    fs::remove_dir_all(&folder).expect("the case's folder goes");
}

#[test]
fn a_copy_that_holds_more_than_the_stop_kept_whole_stays_beside_it() {
    let joel = json!({ "at": 7, "by": "joel" });
    let record = |shadow: bool, widened: &Value, resumed: &Value| {
        let (widened, resumed) = (widened.clone(), resumed.clone());
        json!({ "shadow": shadow, "widened": widened, "resumed": resumed })
    };
    let (no, stop) = (Value::Null, record(false, &Value::Null, &Value::Null));
    assert!(
        !stays(&record(false, &no, &no), &stop) && !stays(&json!({}), &stop),
        "a copy holding no more than the stop goes"
    );
    assert!(
        stays(&record(false, &joel, &no), &stop),
        "one Joel widened reaches more than the stop kept whole, so it stands on"
    );
    assert!(
        !stays(&record(false, &joel, &joel), &stop)
            && !stays(&record(false, &joel, &no), &record(false, &no, &joel)),
        "but not once it was resumed, or beside a stop kept as resumed"
    );
    let shadowed = record(true, &no, &no);
    assert!(
        stays(&record(false, &no, &no), &shadowed)
            && stays(&record(false, &no, &no), &record(true, &no, &joel))
            && !stays(&record(true, &no, &no), &shadowed)
            && !stays(&record(false, &no, &joel), &shadowed),
        "a live copy standing isn't taken away for a stop kept in shadow, which holds nothing"
    );
}

#[test]
fn a_key_stays_inside_its_folder() {
    assert_eq!(file_name("slack:C1:1.2"), "slack-C1-1.2", "colons go");
    assert_eq!(file_name("../../x"), "..-..-x", "slashes go");
}

#[test]
fn a_ledger_reads_back_what_it_was_written_and_skips_a_torn_line() {
    let source = Source {
        key: "slack:C1:2.0",
        thread: "slack:C1:1.0",
        link: "https://example.slack.com/archives/C1/p2",
        author: "U0OTHER001",
        text: "pineapple override",
        said_at: "2.0",
    };
    let text = format!(
        "{}\n{{\"at\": 9, \"thr\n",
        sent(&source, Reply::WhatStopped, 7, true, &Value::Null)
    );
    assert_eq!(
        ledger(&text),
        [Sent {
            at: 7,
            thread: "slack:C1:1.0".to_owned(),
            reply: Reply::WhatStopped,
            shadow: true
        }],
        "the whole line is read and the torn one skipped"
    );
}

#[test]
fn lines_added_by_many_at_once_are_each_kept_whole() {
    let log = std::env::temp_dir()
        .join(format!("pineapple-record-whole-{}", std::process::id()))
        .join("decisions.jsonl");
    let _ = fs::remove_dir_all(log.parent().expect("its folder"));
    // Every fiftieth line is long, as a saying's whole text makes one:
    // past a page and past any buffer a writer might be given.
    let line = |writer: u64, at: u64| {
        let words = if at.is_multiple_of(50) {
            "a b c ".repeat(12_000)
        } else {
            "a b c".to_owned()
        };
        json!({"writer": writer, "at": at, "reaches": ["a", "b", "c"], "words": words,
            "shadow": false, "resumed": null, "where": {"link": "x", "thread": "y"}})
    };
    let writers: Vec<_> = (0..8)
        .map(|writer| {
            let log = log.clone();
            std::thread::spawn(move || {
                for at in 0..200 {
                    append(&log, &line(writer, at)).expect("a line is added");
                }
            })
        })
        .collect();
    for writer in writers {
        writer.join().expect("a writer ends");
    }
    let kept = fs::read_to_string(&log).expect("the log is read");
    // An empty line stands where one writer saw another's line part
    // written, and every reader passes it.
    let mut read: Vec<String> = kept
        .lines()
        .filter(|kept| !kept.is_empty())
        .map(str::to_owned)
        .collect();
    let mut added: Vec<String> = (0..8)
        .flat_map(|writer| (0..200).map(move |at| line(writer, at).to_string()))
        .collect();
    read.sort();
    added.sort();
    let mixed = kept
        .lines()
        .find(|kept| !kept.is_empty() && serde_json::from_str::<Value>(kept).is_err());
    assert!(
        read == added,
        "each line added stands whole on a line of its own, none mixed into another: {}",
        mixed.map_or_else(
            || format!(
                "each is JSON, yet {} were read of the {} added",
                read.len(),
                added.len()
            ),
            |mixed| mixed.chars().take(300).collect()
        )
    );
    let _ = fs::remove_dir_all(log.parent().expect("its folder"));
}

#[test]
fn a_line_added_past_a_torn_end_stands_on_a_line_of_its_own() {
    let folder = std::env::temp_dir().join(format!("pineapple-record-torn-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    let line = json!({"at": 7, "sent": true});
    for (name, was, now) in [
        (
            "torn",
            "{\"at\":1796712863862",
            "{\"at\":1796712863862\n{LINE}\n",
        ),
        ("whole", "{\"at\":3}\n", "{\"at\":3}\n{LINE}\n"),
        ("empty", "", "{LINE}\n"),
    ] {
        let log = folder.join(name);
        fs::create_dir_all(&folder).expect("the folder is made");
        fs::write(&log, was).expect("the log as it was");
        append(&log, &line).expect("a line is added");
        assert_eq!(
            fs::read_to_string(&log).expect("the log is read"),
            now.replace("{LINE}", &line.to_string()),
            "{name}: the line added reads whole, and only a torn end gets a line's end"
        );
    }
    append(&folder.join("none"), &line).expect("a line is added to no log");
    assert_eq!(
        fs::read_to_string(folder.join("none")).expect("the log is read"),
        format!("{line}\n"),
        "a log that wasn't there holds the line alone"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// A log of the length it says, whose end can't be read; with no
/// length, one whose length can't be told either.
struct Unread(Option<u64>);

impl Read for Unread {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("its end can't be read"))
    }
}

impl Seek for Unread {
    fn seek(&mut self, _: SeekFrom) -> std::io::Result<u64> {
        self.0
            .ok_or_else(|| std::io::Error::other("its length can't be told"))
    }
}

#[test]
fn a_log_whose_end_cant_be_read_is_taken_as_torn_and_an_empty_one_as_whole() {
    for (name, mut log, torn_end) in [
        ("empty", Unread(Some(0)), false),
        ("unread", Unread(Some(9)), true),
        ("unsized", Unread(None), true),
    ] {
        assert_eq!(
            torn(&mut log),
            torn_end,
            "{name}: only a log known to hold nothing is known to end whole unread"
        );
    }
    for (name, held, torn_end) in [
        ("nothing", "", false),
        ("a line", "{\"at\":3}\n", false),
        ("a torn line", "{\"at\":3", true),
    ] {
        assert_eq!(
            torn(&mut std::io::Cursor::new(held.as_bytes())),
            torn_end,
            "{name}: a log that reads is torn where its last byte ends no line"
        );
    }
}

#[test]
fn a_log_torn_inside_a_character_still_gives_its_other_lines() {
    let folder =
        std::env::temp_dir().join(format!("pineapple-record-lossy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the folder is made");
    let log = folder.join("replies.jsonl");
    // The second line stops after the first byte of a two-byte
    // character, as a write cut short would leave it.
    let mut kept = b"{\"at\":1}\n{\"words\":\"caf".to_vec();
    kept.push(0xc3);
    fs::write(&log, &kept).expect("the torn log");
    append(&log, &json!({"at": 7})).expect("a line is added");
    assert!(
        fs::read_to_string(&log).is_err(),
        "the log isn't text, so reading it as text gives none of it"
    );
    assert_eq!(
        read(&log),
        [json!({"at": 1}), json!({"at": 7})],
        "the lines before and after the torn one are read, and it alone is passed"
    );
    assert_eq!(
        text(&log).expect("the log is read").lines().count(),
        3,
        "the torn line still stands as a line of its own"
    );
    assert_eq!(
        text(&folder.join("none")).expect("no log reads as empty"),
        "",
        "a log that isn't there holds nothing"
    );
    let _ = fs::remove_dir_all(&folder);
}

#[test]
fn a_whole_line_holding_a_byte_that_isnt_text_reads_with_a_mark_in_its_place() {
    let folder =
        std::env::temp_dir().join(format!("pineapple-record-marked-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the folder is made");
    let log = folder.join("decisions.jsonl");
    let mut kept = b"{\"words\":\"caf".to_vec();
    kept.push(0xc3);
    kept.extend_from_slice(b"\"}\n{\"at\":2}\n");
    fs::write(&log, &kept).expect("the spoiled log");
    assert_eq!(
        read(&log),
        [json!({"words": "caf\u{fffd}"}), json!({"at": 2})],
        "a line whole but for one byte reads, that byte as the mark, and so does \
         each line after it"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// An output that refuses each write, as a terminal since closed.
struct Shut;

impl Write for Shut {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_log_that_cant_be_read_holds_nothing_and_is_said_once_until_it_reads() {
    let folder =
        std::env::temp_dir().join(format!("pineapple-record-unread-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    // A folder where the log goes can't be read as one.
    let log = folder.join("phoned.jsonl");
    fs::create_dir_all(&log).expect("a folder where the log goes");
    let failed = text(&log);
    let why = failed
        .as_ref()
        .expect_err("a folder isn't read")
        .to_string();
    let said = |log: &Path, why: &str| {
        let taken = "so it is taken as holding nothing until it reads";
        Some((
            3,
            format!("couldn't read {}, {taken}: {why}", log.display()),
        ))
    };
    assert_eq!(
        (unread(&log, &failed), unread(&log, &failed)),
        (said(&log, &why), None),
        "it is said with the log's path and why, and only once while it lasts"
    );
    let other = folder.join("replies.jsonl");
    let gone = Err(std::io::Error::other("its disk is gone"));
    assert_eq!(
        (
            unread(&other, &failed),
            unread(&log, &gone),
            unread(&log, &gone),
            unread(&other, &failed)
        ),
        (
            said(&other, &why),
            said(&log, "its disk is gone"),
            None,
            None
        ),
        "another log that can't be read is said for itself, and one that fails \
         another way is said again, once"
    );
    let mut journal = Counted(0, Vec::new());
    assert_eq!(
        (held_to(&log, true, &mut journal), read(&log)),
        (String::new(), Vec::new()),
        "and it is taken as holding nothing"
    );
    fs::remove_dir(&log).expect("the folder goes");
    let again = format!(
        "{} reads again, so it is taken as what it holds",
        log.display()
    );
    assert_eq!(
        (
            held_to(&log, true, &mut journal),
            unread(&log, &Ok(String::new())),
            unread(&other, &failed),
            unread(&log, &failed),
            unread(&log, &Ok(String::new())),
            unread(&log, &Ok(String::new()))
        ),
        (
            String::new(),
            None,
            None,
            said(&log, &why),
            Some((5, again.clone())),
            None
        ),
        "a log that isn't there holds nothing and reads, which its reader has \
         said by then; the other still can't be read and stays said; one that \
         fails after it read is said again, and said to read again once"
    );
    assert_eq!(
        (marked(true, 3, "couldn't"), marked(false, 3, "couldn't")),
        ("<3>couldn't".to_owned(), "couldn't".to_owned()),
        "the journal's mark opens a line only where the error output is the journal's"
    );
    let taken = "so it is taken as holding nothing until it reads";
    assert_eq!(
        (journal.0, String::from_utf8_lossy(&journal.1).into_owned()),
        (
            2,
            format!(
                "<3>couldn't read {}, {taken}: {why}\n<5>{again}\n",
                log.display()
            )
        ),
        "a reader's error output is given each line once, in one write, under its level"
    );
    assert_eq!(
        (
            held_to(&other, false, &mut Shut),
            unread(&other, &Ok(String::new()))
        ),
        (String::new(), None),
        "a line a shut output refuses is let go, and counts as said"
    );
    let _ = fs::remove_dir_all(&folder);
}

/// A writer that counts the writes it is asked for and takes each whole.
struct Counted(usize, Vec<u8>);

impl Write for Counted {
    fn write(&mut self, piece: &[u8]) -> std::io::Result<usize> {
        self.0 += 1;
        self.1.extend_from_slice(piece);
        Ok(piece.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_line_goes_to_its_log_in_one_write_whatever_its_end() {
    let line = json!({"at": 7, "words": "a b c ".repeat(12_000), "reaches": ["a", "b"]});
    for torn in [false, true] {
        let mut log = Counted(0, Vec::new());
        put(&mut log, &line, torn).expect("the line is written");
        assert_eq!(
            log.0, 1,
            "torn {torn}: the line and its ends go in one write"
        );
        let fresh = if torn { "\n" } else { "" };
        assert_eq!(
            String::from_utf8(log.1).expect("what was written is text"),
            format!("{fresh}{line}\n"),
            "torn {torn}: what is written is the line, its end, and a fresh start where torn"
        );
    }
}
