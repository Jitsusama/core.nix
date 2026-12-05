//! What the tray keeps of a source its machine's table says: a line
//! held to the table's kinds, one outside them refused whole and said
//! once with a count, and what rested taken up again only under a
//! table that would still take it. A node whose table says no source
//! keeps `changes` alone, as one built before sources were said did.

use super::*;

const ROOM: &str = "threads/harbour/rooms/C0123ABCD";
const THREAD: &str = "threads/harbour/rooms/C0123ABCD/1796497200.000200";

/// What a node built before a table said sources answers a saying of
/// any source but `changes` with, word for word.
const BEFORE: &str = "this node keeps what a receptor finds of changes alone";

/// The fields the source `threads` has, as a table says them.
fn threads() -> Value {
    json!({"latest": "stamp", "replies": "count", "failed": "count"})
}

/// A table opening tern and the harbour's threads, saying `threads`
/// with `fields` where any are given, read as a node reads it.
fn table(fields: Option<Value>) -> Open {
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("senses.json");
    let mut text = json!({"open": [TERN, "threads/harbour"]});
    if let Some(fields) = fields {
        text["sources"] = json!({"threads": {
            "units": [[["harbour"], ["rooms"], "id"], [["harbour"], ["rooms"], "id", "stamp"]],
            "fields": fields,
        }});
    }
    fs::write(&file, text.to_string()).expect("written");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    open
}

/// A tray that rests nowhere, whose node read `open`.
fn tray_of(open: &Open) -> Tray {
    let tray = tray();
    tray.opened(open);
    tray
}

/// A reader's line of `unit` holding `fields`.
fn said(unit: &str, fields: Value) -> Value {
    let line = [
        ("unit".to_owned(), unit.into()),
        ("fields".to_owned(), fields),
    ];
    Value::Object(line.into_iter().collect())
}

/// What `tray` takes of `lines` of threads at second `at`.
fn found_threads(tray: &Tray, lines: &[Value], at: i64) -> Found {
    tray.found("threads", lines, at * 1000)
        .expect("lines of a source the table says")
}

#[test]
fn a_sense_of_a_said_source_is_told_what_its_reader_found() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[ROOM]), 1_000);
    let reply = said(
        THREAD,
        json!({"latest": "1796497260.000300", "replies": 2, "failed": 3}),
    );
    let first = found_threads(&tray, std::slice::from_ref(&reply), 61);
    assert_eq!(
        (first.moved, first.same, first.unwanted, first.refused),
        (1, 0, 0, 0),
        "a line of a unit beneath a sense is kept"
    );
    let told = read(&tray, 1);
    assert_eq!(told[0]["state"], "taken", "the sense stands");
    assert_eq!(
        told[0]["told"],
        json!([{
            "unit": THREAD, "seq": 2, "at": "1970-01-01T00:01:01Z",
            "changed": ["failed", "latest", "replies"],
            "fields": {"failed": "3", "latest": "1796497260.000300", "replies": "2"},
        }]),
        "a unit first read is told whole, each field one value, whatever it is named"
    );
    let again = found_threads(&tray, &[reply], 121);
    assert_eq!((again.moved, again.same), (0, 1), "said again, none moved");
    assert_eq!(read(&tray, 2), [json!(null); 0], "and nothing is told");
    let moved = found_threads(&tray, &[said(THREAD, json!({"replies": "3"}))], 181);
    assert_eq!(moved.moved, 1, "a field that moved is a change");
    assert_eq!(
        read(&tray, 2)[0]["told"],
        json!([{
            "unit": THREAD, "seq": 3, "at": "1970-01-01T00:03:01Z", "changed": ["replies"],
            "fields": {"failed": "3", "latest": "1796497260.000300", "replies": "3"},
        }]),
        "told with what moved, a field left out standing as it was"
    );
    let other = said("threads/harbour/rooms/C9", json!({"replies": 1}));
    assert_eq!(
        found_threads(&tray, &[other], 241).unwanted,
        1,
        "a unit no sense is of is dropped"
    );
    let changes = found(&tray, &[line(12, json!({"review": "asked"}))], 301);
    assert_eq!(
        changes.unwanted, 1,
        "and a change is still read as the node's own source is"
    );
}

#[test]
fn lines_outside_their_source_are_refused_whole_and_said_once_with_a_count() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[ROOM]), 1_000);
    let mut lines: Vec<Value> = (0..100)
        .map(|at| {
            let fields = json!({"latest": "1.2", "text": format!("words a person wrote {at}")});
            said(THREAD, fields)
        })
        .collect();
    lines.push(said(THREAD, json!({"latest": "1796497260.000300"})));
    lines.push(said(ROOM, json!({"replies": "a-secret-nobody-says-back"})));
    lines.push(said(ROOM, json!({"replies": "another"})));
    let found = found_threads(&tray, &lines, 61);
    assert_eq!(
        (found.moved, found.refused),
        (1, 102),
        "each line with one thing outside its source is refused, and the rest taken"
    );
    assert_eq!(
        found.why,
        [
            "threads has no field text",
            "the field replies of threads holds a count",
        ],
        "why is said once a reason, naming the source and the field and no value, however \
         many lines it refused"
    );
    assert_eq!(
        read(&tray, 1)[0]["told"][0]["fields"],
        json!({"latest": "1796497260.000300"}),
        "and nothing of a refused line is kept, the field it held soundly among it"
    );
}

#[test]
fn a_node_whose_table_says_no_source_keeps_changes_alone_as_one_built_before_did() {
    let unread = tray();
    let unsaid = tray_of(&table(None));
    for (tray, what) in [(&unread, "no table read"), (&unsaid, "a table saying none")] {
        tray.stand(&one(&[ROOM, TERN]), 1_000);
        let reply = said(THREAD, json!({"replies": 2}));
        assert_eq!(
            tray.found("threads", &[reply], 2_000),
            Err(BEFORE.to_owned()),
            "{what}: a saying of another source is refused whole, in the words it was"
        );
        let records = read(tray, 0);
        assert_eq!(
            (&records[0]["state"], &records[0]["told"]),
            (&json!("taken"), &json!([])),
            "{what}: a sense of it stands as it did, told nothing"
        );
        let moved = found(tray, &[line(12, json!({"review": "asked"}))], 3);
        assert_eq!(moved.moved, 1, "{what}: and a change is kept as it was");
    }
    let said_one = tray_of(&table(Some(threads())));
    assert_eq!(
        said_one.found("vault", &[], 1_000),
        Err(
            "this node keeps what a receptor finds of changes and of each source its table \
             of senses says"
                .to_owned()
        ),
        "a node whose table says a source refuses any it doesn't say"
    );
}

#[test]
fn what_rested_of_a_said_source_is_taken_up_again_only_under_a_table_that_still_takes_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    let reply = said(THREAD, json!({"latest": "1796497260.000300", "replies": 2}));
    let (tray, _) = Tray::at(Some(&folder));
    tray.opened(&table(Some(threads())));
    tray.stand(&one(&[ROOM, TERN]), 1_000);
    found_threads(&tray, std::slice::from_ref(&reply), 2);
    found(&tray, &[line(12, json!({"draft": "no"}))], 3);
    tray.rest().expect("it rests");

    // Each tray below reads the file as the first left it.
    let taken_up = |open: &Open| {
        let (tray, why) = Tray::at(Some(&folder));
        assert_eq!(why, None, "what rested is read");
        tray.opened(open);
        tray.stand(&one(&[ROOM, TERN]), 4_000);
        let told = |at: usize| tray.of("aaaaaa", "AAAAAA", 0, Proof::Alone)[at]["told"].clone();
        (told(0), told(1), tray)
    };
    let (thread, change, again) = taken_up(&table(Some(threads())));
    assert_eq!(
        (&thread[0]["unit"], &thread[0]["fields"]),
        (
            &json!(THREAD),
            &json!({"latest": "1796497260.000300", "replies": "2"})
        ),
        "under the same table a sense is told at once how the unit stood"
    );
    assert_eq!(change[0]["unit"], json!(format!("{TERN}/12")));
    assert_eq!(
        found_threads(&again, &[reply], 5).same,
        1,
        "and the same line said again is no change"
    );
    let (thread, change, _) = taken_up(&table(None));
    assert_eq!(
        thread,
        json!([]),
        "under a table that no longer says the source it is let go"
    );
    assert_eq!(
        change[0]["unit"],
        json!(format!("{TERN}/12")),
        "a change stays"
    );
    let (thread, _, _) = taken_up(&table(Some(json!({"latest": "stamp"}))));
    assert_eq!(
        thread,
        json!([]),
        "as it is under one whose source has no such field any longer"
    );
    let (thread, _, _) = taken_up(&table(Some(json!({"latest": "stamp", "replies": "hex"}))));
    assert_eq!(
        thread,
        json!([]),
        "or holds the field as another kind than it rested as"
    );
}
