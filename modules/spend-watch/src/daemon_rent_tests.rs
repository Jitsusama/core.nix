//! A pass takes in the machines' samples and writes their rent with the
//! collection.

use super::{Steps, Told, pass};
use crate::config::Config;
use crate::history::{History, SCHEMA};
use crate::interface::Hub;
use crate::notices::Desk;
use crate::status::Writer;
use serde_json::{Value, json};
use std::os::unix::fs::MetadataExt;

const NOW: f64 = 1_791_988_200.0; // 2026-10-14T14:30:00Z

/// A desktop no notice is given to.
pub(super) struct Quiet;

impl Desk for Quiet {
    fn show(&mut self, _: &str, _: &str, _: bool) -> Result<u32, String> {
        Ok(0)
    }
    fn close(&mut self, _: u32) -> Result<(), String> {
        Ok(())
    }
    fn unlocked(&mut self) -> bool {
        false
    }
}

/// A config of folders under `dir`, with `rent` where it's given.
pub(super) fn config_at(dir: &std::path::Path, rent: Value) -> Config {
    let mut config = json!({
        "sessions": dir.join("sessions"), "runs": dir.join("runs"),
        "registry": dir.join("registry"), "quests": dir.join("quests"),
        "state": dir, "runtime": dir.join("runtime"), "zone": "UTC",
        "notices": {"enable": false, "perWeek": 0, "daily": false}, "weeklyReport": false,
    });
    if !rent.is_null() {
        config["rent"] = rent;
    }
    serde_json::from_value(config).expect("the config reads")
}

/// What the file `name` written under `dir`'s runtime folder holds.
pub(super) fn file_written(dir: &std::path::Path, name: &str) -> Value {
    let text =
        std::fs::read_to_string(dir.join("runtime").join(name)).expect("the file is written");
    serde_json::from_str(&text).expect("the file is JSON")
}

/// What the collection written under `dir` says of rent, none where
/// it holds no such key: a key written as null is some, since no rent
/// at all is what tells an account that rents nothing.
fn rent_written(dir: &std::path::Path) -> Option<Value> {
    file_written(dir, "collection.json").get("rent").cloned()
}

// Two samples a quarter of an hour apart, of one machine running at two
// dollars an hour: the pass that reads them writes fifty cents of rent
// today into the collection, with no mark of unread on it, and a config
// that names no samples writes no rent at all.
#[test]
fn a_pass_writes_the_machines_rent_with_the_collection() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let samples = dir.path().join("samples.jsonl");
    let listed = |at: &str| {
        json!({"at": at, "machines": [
            {"name": "rent-a", "state": "RUNNING", "shape": "big", "disks": []},
        ]})
        .to_string()
    };
    let lines = [
        listed("2026-10-14T14:05:00Z"),
        listed("2026-10-14T14:20:00Z"),
    ];
    std::fs::write(&samples, lines.join("\n") + "\n").expect("the samples are written");
    let passed = |rent: Value| -> Option<Value> {
        let config = config_at(dir.path(), rent);
        let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
        let told = Told {
            writer: &mut writer,
            desk: &mut desk,
            hub: &hub,
        };
        let history = History::memory();
        let mut kept = crate::picture::Kept::default();
        pass(&history, &config, told, &mut kept, NOW, &mut Steps::begun()).expect("the pass ends");
        rent_written(dir.path())
    };
    assert_eq!(
        passed(Value::Null),
        None,
        "a config naming no samples wrote rent, or a key of it that holds nothing"
    );
    let rent = passed(json!({"samples": samples, "shapes": {"big": 2.0}}))
        .expect("a config that rents writes rent");
    assert_eq!(
        (
            &rent["said"]["today"],
            &rent["said"]["rate"],
            &rent["machines"]["rent-a"]["askedBy"],
            rent.get("unread")
        ),
        (
            // A floor: the day's first sample came at five past two.
            &json!("about $0.50+"),
            &json!("about $2.00 an hour"),
            &json!(""),
            None
        ),
        "a pass didn't write the machines' rent with the collection, or marked rent it \
         read as unread: {rent}"
    );
    let made = file_written(dir.path(), "collection.json");
    assert_eq!(
        (made.get("hold"), made.get("rents")),
        (None, None),
        "a pass's own collection said a hold, or whether a hold's config rents"
    );
}

/// A collection on hold without the three strings that name the
/// history's shape, which each build's own number moves.
fn unshaped(mut held: Value) -> Value {
    let shaped = [
        "/findings/0/copy",
        "/quiet/0/copy",
        "/reports/summary/markdown",
    ];
    for at in shaped {
        if let Some(said) = held.pointer_mut(at) {
            *said = Value::Null;
        }
    }
    held
}

// A watch on hold says so by a key, `hold`, and whether its config
// rents by another, `rents`, and the two examples under
// contract/collection hold what its turn writes, whole, for a reader
// of the collection to test against. Told by the wording of the
// hold's row alone, a reworded row left such a reader saying none of
// a day nobody read, with nothing red on either side; and rent left
// out didn't tell a hold that rents nothing from a build that never
// said rent on hold (VQWU3R, 1b41ed71). The strings that name the
// history's shape are set aside from both ([`unshaped`]). The row's
// key `held` is named here too, being what a reader of an older
// build's hold tells it by: held by the examples alone, the key and
// the examples could move together with nothing red (round 000454,
// F8).
#[test]
fn a_turn_on_hold_writes_what_the_contract_s_two_examples_hold() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let written = |rent: Value| {
        let config = config_at(dir.path(), rent);
        super::turn_on_hold(&config, &mut Writer::new(), SCHEMA + 1, NOW).expect("the turn writes");
        unshaped(file_written(dir.path(), "collection.json"))
    };
    let example = |text: &str| unshaped(serde_json::from_str(text).expect("it is JSON"));
    let renting = written(json!({"samples": "/var/lib/samples.jsonl", "shapes": {}}));
    let renting_nothing = written(Value::Null);
    let keys = |held: &Value| {
        let rent = held.get("rent").map(|rent| rent["unread"].clone());
        let row = held["findings"][0]["key"].clone();
        (held["hold"].clone(), row, held["rents"].clone(), rent)
    };
    assert_eq!(
        (keys(&renting), keys(&renting_nothing)),
        (
            (json!(true), json!("held"), json!(true), Some(json!(true))),
            (json!(true), json!("held"), json!(false), None)
        ),
        "a turn on hold didn't say the hold by its key and by its row's, or whether its \
         config rents, or said rent other than unread where it rents and left out where \
         it doesn't"
    );
    assert_eq!(
        (renting, renting_nothing),
        (
            example(include_str!("../contract/collection/hold-renting.json")),
            example(include_str!(
                "../contract/collection/hold-renting-nothing.json"
            ))
        ),
        "a turn on hold wrote other than the contract's examples hold: mend the turn, or \
         the two examples and whoever reads them"
    );
}

// A watch on hold, a newer one keeping the history, says rent unread
// with why where the config rents, and no rent where it doesn't: on
// hold it wrote no rent at all, which a reader took for an account
// renting nothing for as long as the hold lasted. It is held where the
// hold's turn writes the collection, and whole: the mark of unread is
// what tells its zeros from ones counted, and its hours are none. The
// turn writes the hold's own row beside it, with the history's shape,
// and the status of a watch on hold at the turn's clock, as the hold
// wrote them before it had a turn of its own. Each turn's files are
// read before the next turn writes over them, and each turn has a
// shape and a clock of its own, so a row read from the other turn
// doesn't pass for this one's; the shapes are ones past this build's
// own, as a newer watch's are. The row's words are the collection's to
// hold, in its own case: here the copy is held to name the turn's
// shape, and a failure shows the words written.
#[test]
fn a_watch_on_hold_says_rent_unread_where_the_config_rents() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let turn = |rent: Value, shape: i64, now: f64| {
        let config = config_at(dir.path(), rent);
        super::turn_on_hold(&config, &mut Writer::new(), shape, now).expect("the turn writes");
        let (held, status) = (
            file_written(dir.path(), "collection.json"),
            file_written(dir.path(), "status.json"),
        );
        let copy = held["findings"][0]["copy"].as_str().unwrap_or_default();
        let row = (
            held["findings"][0]["name"].clone(),
            copy.contains(&format!("at shape {shape} ")),
            copy.to_owned(),
            status["heartbeat"].clone(),
            status["open"]["value"].clone(),
        );
        (held.get("rent").cloned(), row)
    };
    let samples = dir.path().join("samples.jsonl");
    let renting = turn(json!({"samples": samples, "shapes": {}}), SCHEMA + 1, NOW);
    let renting_nothing = turn(Value::Null, SCHEMA + 2, NOW + 300.0);
    let why = "spend-watch is on hold while a newer one keeps its history, so the machines' \
               rent isn't read.";
    let unread = json!({
        "unread": true, "rate": null, "today": 0.0, "month": 0.0, "hours": [],
        "machines": {}, "loose": 0.0, "seen": "", "from": "",
        "said": {"rate": "", "today": "", "month": ""}, "notes": [why],
    });
    let row = |now: f64| (json!("Watch on hold"), true, json!(now), json!("on hold"));
    let said = |turn: &(Option<Value>, (Value, bool, String, Value, Value))| {
        let (rent, (name, shaped, _, heartbeat, open)) = turn.clone();
        (rent, (name, shaped, heartbeat, open))
    };
    assert_eq!(
        (said(&renting), said(&renting_nothing)),
        ((Some(unread), row(NOW)), (None, row(NOW + 300.0))),
        "a watch on hold wrote no rent where the config rents, rent that isn't marked \
         unread and whole, or rent where the config rents nothing; or a turn didn't \
         write, beside its rent, the hold's own row with the history's shape and the \
         status of a watch on hold at the turn's clock: the rows' words were {:?} and {:?}",
        renting.1.2,
        renting_nothing.1.2
    );
}

// A last sample kept ahead of the clock doesn't make the collection be
// written again each pass: one writer's three passes, the first under
// a clock ten hours fast and the next two five minutes apart under the
// true one, and the last finds the collection's text as it stands, so
// it writes none. Said with each pass's clock, the note differed and
// every idle pass wrote the file again and woke what follows it. The
// file is read by its bytes, as the writer compares them, and by its
// inode, which a write by rename changes whatever it writes: a file
// written again with the same bytes wakes its followers as much. The
// inode is a witness only while the writer renames, so the pass that
// did write, the second, is held to have moved it.
#[test]
fn a_sample_kept_ahead_does_not_write_the_collection_each_pass() {
    let dir = tempfile::tempdir().expect("a folder is made");
    let samples = dir.path().join("samples.jsonl");
    let listed = json!({"at": "2026-10-15T00:30:00Z", "machines": []}).to_string();
    std::fs::write(&samples, listed + "\n").expect("the samples are written");
    let config = config_at(dir.path(), json!({"samples": samples, "shapes": {}}));
    let (mut writer, mut desk, hub) = (Writer::new(), Quiet, Hub::new(0));
    let history = History::memory();
    let mut kept = crate::picture::Kept::default();
    let mut passed = |now: f64| {
        let told = Told {
            writer: &mut writer,
            desk: &mut desk,
            hub: &hub,
        };
        pass(&history, &config, told, &mut kept, now, &mut Steps::begun()).expect("the pass ends");
        let written = dir.path().join("runtime").join("collection.json");
        let text = std::fs::read_to_string(&written).expect("the collection is written");
        let file = std::fs::metadata(&written).expect("the collection is there");
        (text, file.ino())
    };
    let (early, met, idle) = (passed(NOW + 36_000.0), passed(NOW), passed(NOW + 300.0));
    assert!(
        early.0 != met.0 && early.1 != met.1,
        "the pass that met the sample ahead didn't write the collection anew by a rename, \
         so an inode that stays proves no pass idle: inodes {} and {}",
        early.1,
        met.1
    );
    assert!(
        met.0.contains("ahead of the clock"),
        "the pass under the true clock didn't say the sample kept ahead: {}",
        met.0
    );
    assert_eq!(
        met, idle,
        "a sample kept ahead made the collection's bytes differ from one idle pass to the \
         next, or the idle pass wrote the file again"
    );
}
