//! What the tray keeps of a source its machine's table says: a line
//! held to the table's kinds, one holding what a field may not refused
//! whole and said once with a count, a field the table names none for
//! left out ([`left_out`]), and what rested taken up again only under a
//! table that would still take it. A node whose table says no source
//! keeps `changes` alone, as one built before sources were said did.

use super::*;

mod left_out;

const CHANNEL: &str = "threads/harbour/channels/C0123ABCD";
const THREAD: &str = "threads/harbour/channels/C0123ABCD/1796497200.000200";

/// What a node built before a table said sources answers a saying of
/// any source but `changes` with, word for word, and what a node now
/// says first.
const BEFORE: &str = "this node keeps what a receptor finds of changes alone";

/// Who a refusal of a source the table doesn't say ends by naming.
const SAID_BY: &str = "no ask of a cell says one; a source is said in this node's table of \
                       senses, a file it is started with, and that isn't the person's to do \
                       by hand: tell your orchestrator, as a finding, naming the source asked";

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
            "units": [
                [["harbour"], ["channels"], "id"],
                [["harbour"], ["channels"], "id", "stamp"]
            ],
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
    tray.stand(&one(&[CHANNEL]), 1_000);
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
    let other = said("threads/harbour/channels/C9", json!({"replies": 1}));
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
fn lines_holding_what_a_field_may_not_are_refused_whole_and_said_once_with_a_count() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL]), 1_000);
    let mut lines: Vec<Value> = (0..100)
        .map(|at| {
            let fields = json!({"latest": "1.2", "failed": format!("words a person wrote {at}")});
            said(THREAD, fields)
        })
        .collect();
    lines.push(said(THREAD, json!({"replies": 3})));
    lines.push(said(
        CHANNEL,
        json!({"replies": "a-secret-nobody-says-back"}),
    ));
    lines.push(said(CHANNEL, json!({"replies": "another"})));
    let found = found_threads(&tray, &lines, 61);
    assert_eq!(
        (found.moved, found.refused),
        (1, 102),
        "each line with one thing outside its source is refused, and the rest taken"
    );
    assert_eq!(
        found.why,
        [
            "the field failed of threads holds a count",
            "the field replies of threads holds a count",
        ],
        "why is said once a reason, naming the source and the field and no value, however \
         many lines it refused"
    );
    assert_eq!(
        read(&tray, 1)[0]["told"][0]["fields"],
        json!({"replies": "3"}),
        "and nothing of a refused line is kept, the field it held soundly among it"
    );
}

#[test]
fn a_reader_is_told_eight_reasons_at_most_however_many_ways_its_lines_are_wrong() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL]), 1_000);
    let lines: Vec<Value> = (b'a'..=b'l')
        .map(|field| said(THREAD, json!({char::from(field).to_string(): 1})))
        .collect();
    let found = found_threads(&tray, &lines, 61);
    assert_eq!(
        (found.moved, found.refused, found.why.len()),
        (0, 12, 8),
        "twelve lines each wrong its own way are counted, and told the first eight reasons"
    );
    assert_eq!(
        (&found.why[0][..], &found.why[7][..]),
        ("threads has no field a", "threads has no field h"),
        "in the order they were met"
    );
}

#[test]
fn the_sources_a_table_says_hold_half_the_tray_at_most_so_changes_keep_their_room() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL, TERN]), 1_000);
    let thread = |at: usize| {
        said(
            &format!("{CHANNEL}/1796497200.{at:06}"),
            json!({"replies": 1}),
        )
    };
    let lines: Vec<Value> = (0..2049).map(thread).collect();
    let first = found_threads(&tray, &lines[..1024], 61);
    let second = found_threads(&tray, &lines[1024..2048], 62);
    assert_eq!(
        (first.moved, second.moved, first.refused + second.refused),
        (1024, 1024, 0),
        "2,048 units of a said source are kept"
    );
    let third = found_threads(&tray, &lines[2048..], 63);
    assert_eq!(
        (third.moved, third.refused, &third.why[..]),
        (
            0,
            1,
            &[
                "2048 units of the sources its table says are held, the most a node holds of \
               them"
                    .to_owned()
            ][..]
        ),
        "one more is refused, saying what is full"
    );
    assert_eq!(
        found_threads(&tray, &lines[..1], 64).same,
        1,
        "one held already is still heard"
    );
    let change = found(&tray, &[line(12, json!({"review": "asked"}))], 65);
    assert_eq!(
        (change.moved, change.refused),
        (1, 0),
        "and a change still has its room"
    );
}

#[test]
fn a_unit_of_a_said_source_never_ends_whatever_its_file_says() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    let (tray, _) = Tray::at(Some(&folder));
    tray.opened(&table(Some(threads())));
    tray.stand(&one(&[THREAD]), 1_000);
    found_threads(&tray, &[said(THREAD, json!({"replies": 2}))], 2);
    tray.rest().expect("it rests");
    let file = folder.join("sensed.json");
    let text = fs::read_to_string(&file).expect("what rested");
    let mut rested: Value = serde_json::from_str(&text).expect("an object");
    assert_eq!(rested["units"][0]["unit"], THREAD, "the thread rests");
    rested["units"][0]["ends"] = json!(true);
    fs::write(&file, rested.to_string()).expect("planted");

    let (again, why) = Tray::at(Some(&folder));
    assert_eq!(why, None, "the planted file is read");
    again.opened(&table(Some(threads())));
    again.stand(&one(&[THREAD]), 3_000);
    assert_eq!(
        read(&again, 0)[0]["state"],
        "taken",
        "a sense of the very unit stands, though its file says it ended"
    );
    found_threads(&again, &[said(THREAD, json!({"replies": 3}))], 4);
    let record = &read(&again, 0)[0];
    assert_eq!(
        (&record["state"], &record["told"][0]["fields"]),
        (&json!("taken"), &json!({"replies": "3"})),
        "and its next line is told, the sense standing still"
    );
}

#[test]
fn a_node_whose_table_says_no_source_keeps_changes_alone_as_one_built_before_did() {
    let unread = tray();
    let unsaid = tray_of(&table(None));
    let yet = format!(
        "this node has yet to read its table of senses, and until then {BEFORE}: say it \
         again once the table is read, and if the table doesn't say its source, {SAID_BY}"
    );
    for (tray, what, why) in [
        (&unread, "no table read", yet),
        (
            &unsaid,
            "a table saying none",
            format!("{BEFORE}: {SAID_BY}"),
        ),
    ] {
        tray.stand(&one(&[CHANNEL, TERN]), 1_000);
        let reply = said(THREAD, json!({"replies": 2}));
        assert_eq!(
            tray.found("threads", &[reply], 2_000),
            Err(why),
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
        Err(format!(
            "this node keeps what a receptor finds of changes and of each source its table \
             of senses says: {SAID_BY}"
        )),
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
    tray.stand(&one(&[CHANNEL, TERN]), 1_000);
    found_threads(&tray, std::slice::from_ref(&reply), 2);
    found(&tray, &[line(12, json!({"draft": "no"}))], 3);
    tray.rest().expect("it rests");

    // Each tray below reads the file as the first left it.
    let taken_up = |open: &Open| {
        let (tray, why) = Tray::at(Some(&folder));
        assert_eq!(why, None, "what rested is read");
        tray.opened(open);
        tray.stand(&one(&[CHANNEL, TERN]), 4_000);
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
        found_threads(&again, std::slice::from_ref(&reply), 5).same,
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

    // Before its table is read a node tells nothing of another
    // source, and loses nothing of it by resting meanwhile.
    let (unread, _) = Tray::at(Some(&folder));
    unread.stand(&one(&[CHANNEL, TERN]), 4_000);
    let told = read(&unread, 0);
    assert_eq!(
        (&told[0]["told"], &told[1]["told"][0]["unit"]),
        (&json!([]), &json!(format!("{TERN}/12"))),
        "a node that hasn't read its table tells a change and nothing of another source"
    );
    found(&unread, &[line(12, json!({"draft": "yes"}))], 5);
    unread.rest().expect("it rests");
    let (thread, _, judged) = taken_up(&table(Some(threads())));
    assert_eq!(
        thread,
        json!([]),
        "a sense is told nothing that rested unread"
    );
    let known = found_threads(&judged, &[reply], 5);
    assert_eq!(
        (known.same, &read(&judged, 0)[0]["told"][0]["unit"]),
        (1, &json!(THREAD)),
        "and what it couldn't yet judge still rests, for the table to judge"
    );

    // What a table lets go leaves the file, and is new when next said.
    let (_, _, let_go) = taken_up(&table(None));
    let_go.rest().expect("it rests");
    let (thread, _, back) = taken_up(&table(Some(threads())));
    assert_eq!(
        thread,
        json!([]),
        "what was let go has left the file, so a table saying it again finds none"
    );
    found_threads(&back, &[said(THREAD, json!({"replies": 2}))], 6);
    assert_eq!(
        read(&back, 0)[0]["told"][0]["changed"],
        json!(["replies"]),
        "and its next line is told as new"
    );
}

/// The count each unit resting in `folder` moved at, by the unit,
/// once `tray` is put to rest.
fn moved_at(folder: &Path, tray: &Tray) -> Value {
    tray.rest().expect("it rests");
    let rested = fs::read(folder.join("sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    rested["moved"].clone()
}

#[test]
fn a_unit_of_a_said_source_keeps_the_count_it_moved_at_while_it_rests_unjudged() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    let change = format!("{TERN}/12");
    let (tray, _) = Tray::at(Some(&folder));
    tray.opened(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL, TERN]), 1_000);
    found_threads(&tray, &[said(THREAD, json!({"replies": 2}))], 2);
    found(&tray, &[line(12, json!({"draft": "no"}))], 3);
    assert_eq!(
        moved_at(&folder, &tray),
        json!({(THREAD): 3, (change.as_str()): 4}),
        "a said source's unit takes the count as a change does"
    );

    // A node that has yet to read its table holds the thread apart,
    // for the table to judge, and counts on past it.
    let (unread, why) = Tray::at(Some(&folder));
    assert_eq!(why, None, "what rested is read");
    unread.stand(&one(&[TERN]), 4_000);
    found(&unread, &[line(12, json!({"draft": "yes"}))], 5);
    assert_eq!(
        moved_at(&folder, &unread),
        json!({(THREAD): 3, (change.as_str()): 6}),
        "held apart, it rests on at the count it moved at, which no change takes"
    );

    // Planted with no count of the thread's, as a file from before
    // units were counted has none.
    let file = folder.join("sensed.json");
    let text = fs::read_to_string(&file).expect("what rested");
    let mut rested: Value = serde_json::from_str(&text).expect("an object");
    let counts = rested["moved"].as_object_mut().expect("the counts");
    assert!(counts.remove(THREAD).is_some(), "the thread's count goes");
    fs::write(&file, rested.to_string()).expect("planted");
    let (planted, why) = Tray::at(Some(&folder));
    assert_eq!(why, None, "the planted file is read");
    assert_eq!(
        moved_at(&folder, &planted),
        json!({(THREAD): 7, (change.as_str()): 6}),
        "and one held apart with no count of its own takes the node's next"
    );
}

#[test]
fn a_sense_that_may_hold_a_unit_yet_to_be_judged_is_newly_taken() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    let reply = said(THREAD, json!({"latest": "1796497260.000300", "replies": 2}));
    let (tray, _) = Tray::at(Some(&folder));
    tray.opened(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL, TERN]), 1_000);
    found_threads(&tray, std::slice::from_ref(&reply), 2);
    tray.rest().expect("it rests");
    let count = tray.seq();

    // A node that has yet to read its table holds the thread apart,
    // unjudged, so nothing says what the machine's record was told of still
    // stands.
    let (unread, why) = Tray::at(Some(&folder));
    assert_eq!(why, None, "what rested is read");
    unread.stand(&one(&[CHANNEL, TERN]), 4_000);
    let told = read(&unread, 0);
    assert_eq!(told[0]["told"], json!([]), "the room's, told nothing");
    assert!(
        told[0]["seq"].as_u64() > Some(count),
        "its sense is taken newly, at a count past any its cell read: {told:?}"
    );
}

/// What `cell`, a session and the address it keeps, is told the
/// thread's `replies` hold, where its record moved after the count
/// `after`.
fn replies_told(tray: &Tray, (session, address): (&str, &str), after: u64) -> Option<Value> {
    let moved = tray.of(session, address, after, Proof::Alone);
    let told = moved.first()?;
    Some(told["told"][0]["fields"]["replies"].clone())
}

// A count that moves at every reading, as a sum spent or a queue's
// length does, is a line at every reading to a sense on it, though
// what its cell wants is the one line of the crossing.
#[test]
fn a_sense_with_into_is_told_as_a_count_comes_into_its_range_and_not_as_it_moves_there() {
    let tray = tray_of(&table(Some(threads())));
    let crossing = format!("{THREAD} into=replies replies=3..");
    let each = format!("{THREAD} on=replies replies=3..");
    let (once, moving) = (("aaaaaa", "AAAAAA"), ("bbbbbb", "BBBBBB"));
    let two = [
        (once.0, cell(once.1, &[&crossing])),
        (moving.0, cell(moving.1, &[&each])),
    ];
    tray.stand(&cells(&two), 1_000);
    let mut at = 1;
    let mut says = |fields: Value| {
        at += 60;
        let before = tray.seq();
        found_threads(&tray, &[said(THREAD, fields)], at);
        let told = |cell| replies_told(&tray, cell, before);
        (told(once), told(moving))
    };
    let told = |replies: &str| Some(json!(replies));
    assert_eq!(
        says(json!({"replies": 2})),
        (None, None),
        "a reading outside the range is no word to either"
    );
    assert_eq!(
        says(json!({"replies": 3})),
        (told("3"), told("3")),
        "each is told as the count reaches the range"
    );
    assert_eq!(
        says(json!({"replies": 5})),
        (None, told("5")),
        "a move within the range is told to the sense on it, and not to the one with into"
    );
    assert_eq!(
        says(json!({"replies": 5, "latest": "1796497260.000300"})),
        (None, None),
        "nor is a move of another field while the count stands within it"
    );
    assert_eq!(
        says(json!({"replies": 1})),
        (None, None),
        "a count that leaves the range is no word to either"
    );
    assert_eq!(
        says(json!({"replies": 4})),
        (told("4"), told("4")),
        "and one that comes into it again is told again"
    );
    let late = ("cccccc", "CCCCCC");
    let three = [
        two[0].clone(),
        two[1].clone(),
        (late.0, cell(late.1, &[&crossing])),
    ];
    tray.stand(&cells(&three), 362_000);
    assert_eq!(
        replies_told(&tray, late, 0),
        told("4"),
        "a sense newly taken is told how a count within its range stands"
    );
}
