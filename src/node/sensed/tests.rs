//! What the tray keeps of what receptors found, what it tells each
//! sense and when, who may say what was found, and how it rests.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use serde_json::json;

use super::*;
use crate::link::membership::{Membership as _, Realm};
use crate::sense::{Refused, Wanted};
use crate::store::memory::Memory;

mod rest;
mod sources;
mod ties;

const TERN: &str = "changes/git.example/jsama/tern";

/// A cell at `address` sensing each of `said`, by ids of their place.
fn cell(address: &str, said: &[&str]) -> Cell {
    let taken = said.iter().enumerate().map(|(at, said)| Wanted {
        id: format!("sense@{}", at + 1),
        sense: Sense::parse(said).expect("a sense"),
    });
    Cell {
        address: address.to_owned(),
        taken: taken.collect(),
        refused: Vec::new(),
    }
}

/// `each` cell, by the session it is kept by.
fn cells(each: &[(&str, Cell)]) -> BTreeMap<String, Cell> {
    let kept = each.iter().cloned();
    kept.map(|(session, cell)| (session.to_owned(), cell))
        .collect()
}

/// One cell, AAAAAA kept by `aaaaaa`, sensing each of `said`.
fn one(said: &[&str]) -> BTreeMap<String, Cell> {
    cells(&[("aaaaaa", cell("AAAAAA", said))])
}

/// A reader's line: change `number` of tern holding `fields`.
fn line(number: u32, fields: Value) -> Value {
    let mut line = json!({"unit": format!("{TERN}/{number}")});
    line["fields"] = fields;
    line
}

/// A tray that rests nowhere.
fn tray() -> Tray {
    Tray::at(None).0
}

/// What AAAAAA's records say after the count `after`.
fn read(tray: &Tray, after: u64) -> Vec<Value> {
    tray.of("aaaaaa", "AAAAAA", after, Proof::Alone)
}

/// What `tray` takes of `lines` of changes at second `at`.
fn found(tray: &Tray, lines: &[Value], at: i64) -> Found {
    tray.found("changes", lines, at * 1000)
        .expect("lines of changes")
}

#[test]
fn a_sense_is_told_what_moves_of_what_it_is_of() {
    let tray = tray();
    let early = found(&tray, &[line(12, json!({"review": "asked"}))], 1);
    assert_eq!(
        (early.moved, early.unwanted),
        (0, 1),
        "a unit no cell senses is dropped"
    );
    let change = format!("{TERN}/12");
    tray.stand(&one(&[&change]), 2_000);
    assert_eq!(
        read(&tray, 0),
        [json!({
            "cell": "AAAAAA", "want": "sense@1", "said": change, "state": "taken",
            "why": null, "seq": 1, "told": [],
        })],
        "a sense taken stands at once, told nothing of a change never read"
    );
    let first = found(
        &tray,
        &[line(12, json!({"review": "asked", "threads": 2}))],
        61,
    );
    assert_eq!((first.moved, first.same, first.unwanted), (1, 0, 0));
    let told = read(&tray, 1);
    assert_eq!(told[0]["seq"], 2, "the record moved");
    assert_eq!(
        told[0]["told"],
        json!([{
            "unit": change, "seq": 2, "at": "1970-01-01T00:01:01Z",
            "changed": ["review", "threads"],
            "fields": {"review": "asked", "threads": "2"},
        }]),
        "a change first read is told whole, each field as a value"
    );
    let again = found(
        &tray,
        &[line(12, json!({"review": "asked", "threads": 2}))],
        121,
    );
    assert_eq!(
        (again.moved, again.same),
        (0, 1),
        "said again, nothing moved"
    );
    assert_eq!(read(&tray, 2), [json!(null); 0], "and nothing is told");
    found(&tray, &[line(12, json!({"review": "approved"}))], 181);
    assert_eq!(
        read(&tray, 2)[0]["told"],
        json!([{
            "unit": change, "seq": 3, "at": "1970-01-01T00:03:01Z", "changed": ["review"],
            "fields": {"review": "approved", "threads": "2"},
        }]),
        "what moved is named, beside all the change holds now"
    );
}

#[test]
fn a_sense_newly_taken_is_told_how_things_stand_with_nothing_changed() {
    let tray = tray();
    let first = format!("{TERN}/12");
    tray.stand(&one(&[&first]), 1_000);
    found(
        &tray,
        &[
            line(12, json!({"checks": "failing", "failing": 1})),
            line(13, json!({"checks": "passing", "failing": 0})),
        ],
        2,
    );
    let above = format!("{TERN} on=review checks=failing");
    let both = cells(&[
        ("aaaaaa", cell("AAAAAA", &[&first])),
        ("bbbbbb", cell("BBBBBB", &[&above])),
    ]);
    tray.stand(&both, 3_000);
    let stood = tray.of("bbbbbb", "BBBBBB", 0, Proof::Alone);
    assert_eq!(stood.len(), 1);
    assert_eq!(
        stood[0]["told"],
        json!([{
            "unit": first, "seq": 3, "at": "1970-01-01T00:00:03Z", "changed": [],
            "fields": {"checks": "failing", "failing": "1"},
        }]),
        "each change beneath it that its terms take, whatever `on` asks, and no other"
    );
    assert_eq!(stood[0]["seq"], 3, "numbered after what came before it");
    assert_eq!(
        read(&tray, 2),
        [json!(null); 0],
        "and no other cell's record moves"
    );
}

#[test]
fn a_cell_is_told_only_what_its_sense_takes_and_may_be_shown() {
    let tray = tray();
    let change = format!("{TERN}/12");
    let senses = [
        format!("{change} on=checks"),
        format!("{TERN} review=approved"),
        format!("{change} on=failed"),
        change.clone(),
    ];
    let senses: Vec<&str> = senses.iter().map(|sense| &sense[..]).collect();
    tray.stand(&one(&senses), 1_000);
    let said = json!({
        "checks": "failing", "failing": 1, "failed": ["lint (linux)"], "review": "asked",
    });
    found(&tray, &[line(12, said)], 2);
    let told = |after| -> BTreeMap<String, Value> {
        let records = read(&tray, after).into_iter();
        records
            .map(|record| (record["want"].as_str().expect("an id").to_owned(), record))
            .collect()
    };
    let first = told(4);
    assert_eq!(
        first.keys().collect::<Vec<_>>(),
        ["sense@1", "sense@3", "sense@4"],
        "not the sense whose term the change doesn't meet"
    );
    assert_eq!(
        first["sense@1"]["told"][0]["fields"],
        json!({"checks": "failing", "failing": "1", "review": "asked"}),
        "a sense that names no failed check is shown the count and no name"
    );
    assert_eq!(
        first["sense@1"]["told"][0]["changed"],
        json!(["checks", "failing", "review"]),
        "nor told the names changed"
    );
    assert_eq!(
        first["sense@3"]["told"][0]["fields"]["failed"],
        json!(["lint_(linux)"]),
        "one that asks for them is shown them, as values"
    );
    let seq = tray.seq();
    found(&tray, &[line(12, json!({"review": "approved"}))], 62);
    let second = told(seq);
    assert_eq!(
        second.keys().collect::<Vec<_>>(),
        ["sense@2", "sense@4"],
        "what moved is told to the senses that take it: not one asking of other fields"
    );
    let seq = tray.seq();
    found(
        &tray,
        &[line(12, json!({"checks": "failing", "failed": ["build"]}))],
        122,
    );
    assert_eq!(
        told(seq).keys().collect::<Vec<_>>(),
        ["sense@3"],
        "a change of the names alone is told only to a sense that is shown them"
    );
}

#[test]
fn a_line_that_is_none_of_its_sources_is_refused_and_the_rest_are_taken() {
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    let lines = [
        line(12, json!({"title": "Fix the build"})),
        line(13, json!({"draft": "no"})),
        line(14, json!({"title": "Another"})),
        json!("no line"),
    ];
    let taken = found(&tray, &lines, 2);
    assert_eq!(
        (taken.moved, taken.refused),
        (1, 3),
        "each judged by itself"
    );
    assert_eq!(
        taken.why,
        ["changes has no field title", "a line is an object"],
        "each reason once, and nothing a line held"
    );
    assert_eq!(read(&tray, 1)[0]["told"][0]["unit"], format!("{TERN}/13"));
    let other = tray.found("refs", &[], 3_000).expect_err("another source");
    assert!(other.contains("of changes alone"), "{other}");
    let many = vec![line(13, json!({"draft": "no"})); changes::MOST_AT_ONCE + 1];
    let flood = tray.found("changes", &many, 3_000).expect_err("too many");
    assert!(flood.contains("at most 1024 lines"), "{flood}");
}

#[test]
fn a_record_goes_with_its_sense_and_what_its_changes_hold_stays() {
    let tray = tray();
    let change = format!("{TERN}/12");
    tray.stand(&one(&[&change, TERN]), 1_000);
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    assert_eq!(read(&tray, 0).len(), 2, "a record a sense");
    tray.stand(&one(&[&change]), 3_000);
    let left = read(&tray, 0);
    assert_eq!(left.len(), 1, "a sense no longer said has no record");
    assert_eq!(left[0]["told"][0]["fields"], json!({"draft": "no"}));
    let seq = tray.seq();
    // Said anew under its id as another sense, it is told afresh.
    let narrowed = format!("{change} draft=yes");
    tray.stand(&one(&[&narrowed]), 4_000);
    let anew = read(&tray, seq);
    assert_eq!(
        (&anew[0]["said"], &anew[0]["told"]),
        (&json!(narrowed), &json!([])),
        "another sense under the same id starts again, by its own terms"
    );
    tray.stand(&BTreeMap::new(), 5_000);
    assert_eq!(read(&tray, 0), [json!(null); 0]);
    let unheld = found(&tray, &[line(12, json!({"draft": "no"}))], 6);
    assert_eq!(
        unheld.unwanted, 1,
        "and nothing is taken for a sense that went"
    );
    tray.stand(&one(&[&change]), 7_000);
    let told = &read(&tray, 0)[0]["told"];
    assert_eq!(
        (&told[0]["fields"], &told[0]["changed"]),
        (&json!({"draft": "no"}), &json!([])),
        "what the change held is still known, so the sense said again is told how it stands"
    );
}

#[test]
fn what_a_change_holds_outlasts_its_senses_and_goes_a_day_after_it_was_last_said() {
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    let said = || line(12, json!({"draft": "no"}));
    found(&tray, &[said()], 1);
    // Gatherings stop, and with them every sense, and then start again.
    tray.stand(&BTreeMap::new(), 2_000);
    tray.stand(&one(&[TERN]), 3_000);
    let told = &read(&tray, 0)[0]["told"];
    assert_eq!(
        (&told[0]["unit"], &told[0]["changed"]),
        (&json!(format!("{TERN}/12")), &json!([])),
        "its sense is told how it stands, and not as a change"
    );
    let known = found(&tray, &[said()], 4);
    assert_eq!(
        (known.same, known.moved),
        (1, 0),
        "so its receptor's next line is no change to any cell"
    );
    // No receptor says anything more, so a gathering lets it go.
    let both = || {
        cells(&[
            ("aaaaaa", cell("AAAAAA", &[TERN])),
            ("bbbbbb", cell("BBBBBB", &[TERN])),
        ])
    };
    let told = |tray: &Tray| tray.of("bbbbbb", "BBBBBB", 0, Proof::Alone)[0]["told"].clone();
    let day = 24 * 60 * 60;
    tray.stand(&both(), (day + 3) * 1000);
    assert_eq!(
        told(&tray).as_array().map(Vec::len),
        Some(1),
        "within a day of its last saying it stands"
    );
    tray.stand(&one(&[TERN]), (day + 4) * 1000);
    tray.stand(&both(), (day + 5) * 1000);
    assert_eq!(
        told(&tray),
        json!([]),
        "a day after, a gathering lets it go though no receptor says a word"
    );
}

#[test]
fn a_change_that_ended_stays_ended_until_a_line_says_it_goes_on() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    let (tray, _) = Tray::at(Some(&folder));
    let change = format!("{TERN}/12");
    let state = |tray: &Tray| read(tray, 0)[0]["state"].clone();
    tray.stand(&one(&[&change]), 1_000);
    found(&tray, &[line(12, json!({"state": "merged"}))], 2);
    assert_eq!(state(&tray), "ended");
    // Another reader's line of it, which says no state.
    let partial = found(&tray, &[line(12, json!({"comments": 3}))], 3);
    assert_eq!(partial.moved, 1);
    assert_eq!(
        state(&tray),
        "ended",
        "a line that says no state opens nothing again"
    );
    let again = found(&tray, &[line(12, json!({"comments": 3}))], 4);
    assert_eq!((again.same, again.moved), (1, 0), "nor is it a change");
    tray.rest().expect("it rests");
    let (tray, why) = Tray::at(Some(&folder));
    assert_eq!(why, None);
    tray.stand(&one(&[&change]), 5_000);
    let stood = read(&tray, 0);
    assert_eq!(
        (&stood[0]["state"], &stood[0]["told"][0]["fields"]["state"]),
        (&json!("ended"), &json!("merged")),
        "and it is taken up again as it ended"
    );
    found(&tray, &[line(12, json!({"state": "open"}))], 6);
    assert_eq!(state(&tray), "taken", "a state that goes on opens it again");
    // Its reader says it is over, as where it can no longer be read.
    let mut over = line(12, json!({}));
    over["ends"] = json!(true);
    found(&tray, &[over], 7);
    assert_eq!(state(&tray), "ended");
    tray.rest().expect("it rests");
    let (tray, why) = Tray::at(Some(&folder));
    assert_eq!(why, None);
    tray.stand(&one(&[&change]), 8_000);
    assert_eq!(
        state(&tray),
        "ended",
        "one that ended by its reader's word rests so, whatever state it last held"
    );
}

#[test]
fn a_cell_that_read_past_its_nodes_count_reads_from_none() {
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    let seq = tray.seq();
    assert_eq!(read(&tray, seq), [json!(null); 0], "nothing moved since");
    assert_eq!(
        read(&tray, seq + 1).len(),
        1,
        "a count past the node's own was read of a node that has begun again since, so \
         everything is new to its cell"
    );
}

#[test]
fn a_node_that_holds_all_it_may_lets_go_what_no_sense_is_of_before_it_refuses() {
    const SKIFF: &str = "changes/git.example/jsama/skiff";
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    // The most changes a node holds, by its number: what a receptor
    // may say of a full node is its protocol, not a name here.
    let most: u32 = 4096;
    let lines: Vec<Value> = (1..=most)
        .map(|number| line(number, json!({"draft": "no"})))
        .collect();
    for lines in lines.chunks(changes::MOST_AT_ONCE) {
        found(&tray, lines, 1);
    }
    let over = found(&tray, &[line(most + 1, json!({"draft": "no"}))], 2);
    assert_eq!(
        (over.moved, over.refused),
        (0, 1),
        "one more than a node holds is refused while a sense is of each"
    );
    tray.stand(&one(&[SKIFF]), 3_000);
    let other = json!({"unit": format!("{SKIFF}/1"), "fields": {"draft": "no"}});
    let taken = found(&tray, &[other], 4);
    assert_eq!(
        (taken.moved, taken.refused),
        (1, 0),
        "those no sense is of any longer make room for one a sense is of"
    );
}

#[test]
fn what_rests_is_never_read_or_written_through_a_link_or_a_pipe() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).expect("left open");
    let elsewhere = dir.path().join("elsewhere");
    fs::write(&elsewhere, "kept").expect("written");
    symlink(&elsewhere, folder.join("sensed.json.new")).expect("a link is planted");
    let (tray, why) = Tray::at(Some(&folder));
    assert_eq!(why, None);
    tray.stand(&one(&[TERN]), 1_000);
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    tray.rest().expect("it rests");
    let file = folder.join("sensed.json");
    assert!(
        fs::symlink_metadata(&file).is_ok_and(|rested| rested.is_file()),
        "it rests as a file of its own"
    );
    assert_eq!(
        fs::read_to_string(&elsewhere).expect("read"),
        "kept",
        "what a link at the name it is written under points at is left as it was"
    );
    let mode = fs::metadata(&folder).expect("there").permissions().mode();
    assert_eq!(mode & 0o777, 0o700, "a folder found open is shut");
    // A link where it rests is not followed, whatever it points at.
    let planted = json!({"seq": 9, "units": []}).to_string();
    fs::write(&elsewhere, planted).expect("written");
    fs::remove_file(&file).expect("removed");
    symlink(&elsewhere, &file).expect("a link is planted");
    let (linked, why) = Tray::at(Some(&folder));
    let why = why.expect("it says why");
    assert!(why.contains("no file of its own"), "{why}");
    assert_eq!(linked.seq(), 0, "and nothing is taken through it");
    // A pipe there holds no node as it starts.
    fs::remove_file(&file).expect("removed");
    let piped = std::process::Command::new("mkfifo").arg(&file).status();
    assert!(
        piped.is_ok_and(|piped| piped.success()),
        "mkfifo made a pipe"
    );
    let (_, why) = Tray::at(Some(&folder));
    let why = why.expect("it says why");
    assert!(why.contains("no file of its own"), "{why}");
}

#[test]
fn records_are_numbered_by_one_count_and_read_only_by_their_own_cell() {
    let tray = tray();
    let both = cells(&[
        ("aaaaaa", cell("AAAAAA", &[TERN])),
        ("bbbbbb", cell("BBBBBB", &[TERN])),
    ]);
    tray.stand(&both, 1_000);
    found(&tray, &[line(12, json!({"draft": "no"}))], 2);
    let seqs = |session: &str, cell: &str| -> Vec<u64> {
        let records = tray.of(session, cell, 0, Proof::Alone);
        records
            .iter()
            .filter_map(|record| record["seq"].as_u64())
            .collect()
    };
    assert_eq!(seqs("aaaaaa", "AAAAAA"), [3], "one count across every cell");
    assert_eq!(seqs("bbbbbb", "BBBBBB"), [4]);
    assert_eq!(tray.seq(), 4);
    assert_eq!(
        tray.of("bbbbbb", "BBBBBB", 4, Proof::Alone),
        [json!(null); 0],
        "none after it"
    );
    assert_eq!(
        seqs("aaaaaa", "BBBBBB"),
        [0; 0],
        "a session reads no cell it doesn't keep"
    );
    assert_eq!(seqs("cccccc", "AAAAAA"), [0; 0], "nor does another session");
    let mut refused = cell("AAAAAA", &[]);
    refused.refused.push(Refused {
        id: "sense@9".to_owned(),
        why: "it isn't open here".to_owned(),
        named: None,
    });
    tray.stand(&cells(&[("aaaaaa", refused)]), 3_000);
    let said = read(&tray, 4);
    assert_eq!(
        (&said[0]["state"], &said[0]["why"], &said[0]["seq"]),
        (&json!("refused"), &json!("it isn't open here"), &json!(5)),
        "a sense refused says why, numbered as any other"
    );
}

#[test]
fn a_change_that_ends_ends_the_sense_of_it_and_no_sense_above_it() {
    let tray = tray();
    let change = format!("{TERN}/12");
    tray.stand(&one(&[&change, TERN]), 1_000);
    found(&tray, &[line(12, json!({"state": "open"}))], 2);
    let merged = json!({"unit": change, "fields": {"state": "merged"}, "ends": true});
    found(&tray, std::slice::from_ref(&merged), 62);
    let states: Vec<Value> = read(&tray, 0)
        .iter()
        .map(|record| record["state"].clone())
        .collect();
    assert_eq!(states, ["ended", "taken"], "the sense of that very change");
    let seq = tray.seq();
    let again = found(&tray, &[merged], 122);
    assert_eq!(
        again.same, 1,
        "a change that ended and is read again holds the same"
    );
    assert_eq!(tray.seq(), seq, "so nothing is told twice");
    // A sense said once the change is over is told so at once.
    let late = cells(&[
        ("aaaaaa", cell("AAAAAA", &[&change, TERN])),
        ("bbbbbb", cell("BBBBBB", &[&change])),
    ]);
    tray.stand(&late, 123_000);
    assert_eq!(
        tray.of("bbbbbb", "BBBBBB", 0, Proof::Alone)[0]["state"],
        "ended"
    );
}

#[test]
fn a_record_tells_of_the_fifty_units_told_last() {
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    for number in 1..=51 {
        found(&tray, &[line(number, json!({"draft": "no"}))], 2);
    }
    let told = read(&tray, 0)[0]["told"]
        .as_array()
        .expect("a list")
        .clone();
    assert_eq!(told.len(), 50, "the most a record tells of");
    let first = format!("{TERN}/1");
    assert!(
        told.iter().all(|told| told["unit"] != first[..]),
        "the one told longest ago went"
    );
}

#[test]
fn what_a_change_holds_goes_once_no_receptor_says_it_for_a_day() {
    let tray = tray();
    tray.stand(&one(&[TERN]), 1_000);
    let quiet = || line(13, json!({"draft": "no"}));
    found(&tray, &[line(12, json!({"draft": "no"})), quiet()], 1);
    let day = 24 * 60 * 60;
    found(&tray, &[quiet()], day);
    let both = || {
        cells(&[
            ("aaaaaa", cell("AAAAAA", &[TERN])),
            ("bbbbbb", cell("BBBBBB", &[TERN])),
        ])
    };
    tray.stand(&both(), day * 1000);
    let units = |tray: &Tray| -> Vec<Value> {
        let told = tray.of("bbbbbb", "BBBBBB", 0, Proof::Alone)[0]["told"].clone();
        let told = told.as_array().expect("a list").iter();
        told.map(|told| told["unit"].clone()).collect()
    };
    assert_eq!(
        units(&tray),
        [format!("{TERN}/12"), format!("{TERN}/13")],
        "within the day, a change stands though its receptor went quiet of it"
    );
    found(&tray, &[quiet()], day + 1);
    tray.stand(&one(&[TERN]), (day + 2) * 1000);
    tray.stand(&both(), (day + 3) * 1000);
    assert_eq!(
        units(&tray),
        [format!("{TERN}/13")],
        "a day after it was last said it is let go, and one said since is kept"
    );
    let anew = found(&tray, &[line(12, json!({"draft": "no"}))], day + 4);
    assert_eq!(anew.moved, 1, "said again, it is read as new");
}

#[test]
fn what_changes_hold_rests_for_the_nodes_account_alone_and_is_taken_up_again() {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    let (tray, why) = Tray::at(Some(&folder));
    assert_eq!(why, None, "nothing rested there, which is no failure");
    let change = format!("{TERN}/12");
    tray.stand(&one(&[&format!("{change} on=failed")]), 1_000);
    let said = json!({"checks": "failing", "failing": 1, "failed": ["lint"]});
    found(&tray, &[line(12, said.clone())], 2);
    assert!(tray.unrested(), "what moved is yet to rest");
    tray.rest().expect("it rests");
    assert!(!tray.unrested());
    let file = folder.join("sensed.json");
    let mode = |path: &Path| {
        fs::metadata(path)
            .expect("it is there")
            .permissions()
            .mode()
            & 0o777
    };
    assert_eq!(
        (mode(&file), mode(&folder)),
        (0o600, 0o700),
        "for this account alone"
    );
    let rested = fs::read_to_string(&file).expect("read");
    assert!(
        !rested.contains("AAAAAA") && !rested.contains("on=failed"),
        "no cell and no sense rests there: {rested}"
    );
    // A node that starts again counts on, and takes what it knew as known.
    let (again, why) = Tray::at(Some(&folder));
    assert_eq!((why, again.seq()), (None, 2));
    again.stand(&one(&[&change]), 61_000);
    let stood = read(&again, 2);
    assert_eq!(
        (&stood[0]["seq"], &stood[0]["told"][0]["changed"]),
        (&json!(3), &json!([])),
        "its senses are told how things stand, numbered on from where it was"
    );
    let known = found(&again, &[line(12, said)], 62);
    assert_eq!((known.same, known.moved), (1, 0), "not as a change");
    // What rests is read as a receptor's lines are: nothing else is
    // taken from it, and a file that is no tray's is said and left.
    let planted = json!({"seq": 9, "units": [
        {"unit": change, "fields": {"title": "Fix the build"}},
        {"unit": format!("{TERN}/13"), "fields": {"draft": "yes"}},
    ]});
    fs::write(&file, planted.to_string()).expect("written");
    let (planted, why) = Tray::at(Some(&folder));
    assert_eq!((why, planted.seq()), (None, 9));
    planted.stand(&one(&[TERN]), 1_000);
    let told = &read(&planted, 0)[0]["told"];
    assert_eq!(told.as_array().map(Vec::len), Some(1), "{told}");
    assert_eq!(told[0]["fields"], json!({"draft": "yes"}));
    fs::write(&file, "[1, 2").expect("written");
    let (empty, why) = Tray::at(Some(&folder));
    let why = why.expect("it says why");
    assert!(why.contains("isn't what a node rests there"), "{why}");
    assert_eq!(empty.seq(), 0, "and starts with nothing");
}

#[test]
fn a_session_told_only_by_what_it_names_reads_what_every_cell_may() {
    const SKIFF: &str = "changes/git.example/jsama/skiff";
    const OSPREY: &str = "changes/git.example/jsama/osprey";
    let dir = tempfile::tempdir().expect("a folder");
    let file = dir.path().join("senses.json");
    let table = json!({"open": [TERN], "fenced": [OSPREY], "unfenced": [SKIFF]}).to_string();
    fs::write(&file, table).expect("written");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    let tray = tray();
    let mut sensing = cell(
        "AAAAAA",
        &[TERN, &format!("{SKIFF}/3"), &format!("{OSPREY}/4")],
    );
    sensing.refused.push(Refused {
        id: "sense@9".to_owned(),
        why: "a unit is a source and its parts".to_owned(),
        named: None,
    });
    tray.stand(&cells(&[("aaaaaa", sensing)]), 1_000);
    let wants = |proof: Proof| -> Vec<Value> {
        let records = tray.of("aaaaaa", "AAAAAA", 0, proof);
        records
            .iter()
            .map(|record| record["want"].clone())
            .collect()
    };
    assert_eq!(
        wants(Proof::Alone),
        ["sense@1", "sense@2", "sense@3", "sense@9"],
        "the session proved to ask reads each of its senses"
    );
    assert_eq!(
        wants(Proof::Named),
        ["sense@9"],
        "one only named reads no sense taken, until the node has read its table"
    );
    tray.opened(&open);
    assert_eq!(
        wants(Proof::Named),
        ["sense@1", "sense@9"],
        "then those of a unit open to every cell, which any session it named might sense, \
         and none of one open only to some fences"
    );
    tray.opened(&Open::shut());
    assert_eq!(
        wants(Proof::Named).len(),
        2,
        "by the table the node read first, whatever is given after"
    );
}

/// A node on skiff that keeps its receptors under `dir`, told who its
/// clients are by a stand-in for /proc there.
fn node(dir: &Path) -> Shared<Memory> {
    let mut given = crate::node::tests::bare(dir.join("steer"), None);
    given.processes = crate::node::Processes::Folder(dir.join("proc"));
    given.receptors = Some(dir.join("receptors"));
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = tokio::sync::mpsc::unbounded_channel();
    let node = (membership.hello(), dir.join("node"));
    Shared::of(Memory::default(), node, given, to_dial).0
}

/// Tells the stand-in for /proc under `dir` that this process is one
/// named `name` started by the machine itself.
fn runs_as(dir: &Path, name: &str) {
    let client = dir.join("proc").join(std::process::id().to_string());
    fs::create_dir_all(&client).expect("its folder");
    fs::write(client.join("status"), format!("Name:\t{name}\nPPid:\t1\n")).expect("its status");
    let unit = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/reader.service\n";
    fs::write(client.join("cgroup"), unit).expect("its group");
}

#[tokio::test]
async fn what_a_receptor_found_is_taken_from_the_persons_own_login_and_no_cell() {
    let dir = tempfile::tempdir().expect("a folder");
    let mut shared = node(dir.path());
    shared.client = i32::try_from(std::process::id()).ok();
    shared.sensing.tray.stand(&one(&[TERN]), 1_000);
    let lines = || vec![line(12, json!({"draft": "no"}))];
    runs_as(dir.path(), "reader");
    let taken = shared.found("changes".to_owned(), lines()).await;
    assert!(
        matches!(
            taken,
            Ok(Response::Found {
                moved: 1,
                refused: 0,
                ..
            })
        ),
        "a service of the person's own login is believed: {taken:?}"
    );
    assert_eq!(
        read(&shared.sensing.tray, 1)[0]["told"][0]["fields"],
        json!({"draft": "no"})
    );
    assert!(
        dir.path().join("receptors").join("sensed.json").exists(),
        "and what it found is put to rest"
    );
    // A cell's word of what a change holds would be told to other
    // cells as the source's, so none is taken.
    runs_as(dir.path(), "pi");
    let seq = shared.sensing.tray.seq();
    let moved = vec![line(12, json!({"draft": "yes"}))];
    let refused = shared
        .found("changes".to_owned(), moved.clone())
        .await
        .expect_err("an agent's");
    assert!(refused.contains("an agent's"), "{refused}");
    shared.client = None;
    let unnamed = shared.found("changes".to_owned(), moved).await;
    assert!(
        unnamed.is_err(),
        "nor from a process the kernel doesn't name"
    );
    assert_eq!(shared.sensing.tray.seq(), seq, "and nothing moved");
}
