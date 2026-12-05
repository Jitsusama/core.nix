//! What a node takes up again of a file that rested: only a count a
//! node reaches, and no time of saying later than now.

use super::*;

const DAY: i64 = 24 * 60 * 60 * 1000;

/// A tray taking up `rested` again, planted where one rests, why it
/// wasn't taken, where it wasn't, and the folder, which goes as it is
/// dropped.
fn taken_up(rested: &Value) -> (tempfile::TempDir, Tray, Option<String>) {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    fs::write(folder.join("sensed.json"), rested.to_string()).expect("written");
    let (tray, why) = Tray::at(Some(&folder));
    (dir, tray, why)
}

/// Change `number` of tern as it rests, said at `said`.
fn rested(number: u32, said: i64) -> Value {
    let mut rested = line(number, json!({"draft": "no"}));
    rested["said"] = json!(said);
    rested
}

/// Each unit resting in `dir` once `tray` is put to rest, and when it
/// rests as said.
fn resting(dir: &tempfile::TempDir, tray: &Tray) -> Vec<(String, i64)> {
    tray.rest().expect("it rests");
    let rested = fs::read(dir.path().join("receptors/sensed.json")).expect("read");
    let rested: Value = serde_json::from_slice(&rested).expect("an object");
    let units = rested["units"].as_array().expect("a list").iter();
    units
        .map(|unit| {
            let name = unit["unit"].as_str().expect("a unit");
            (name.to_owned(), unit["said"].as_i64().expect("a time"))
        })
        .collect()
}

/// The units the first record of `cell`, kept by `session`, is told.
fn told(tray: &Tray, session: &str, cell: &str) -> Vec<Value> {
    let told = tray.of(session, cell, 0, Proof::Alone)[0]["told"].clone();
    let told = told.as_array().expect("a list").iter();
    told.map(|told| told["unit"].clone()).collect()
}

#[test]
fn a_count_past_what_a_node_reaches_is_said_and_never_counted_on_from() {
    // Half the most a count read as a number holds whole.
    let most = 1_u64 << 52;
    let units = [rested(12, 1_000)];
    let (_dir, tray, why) = taken_up(&json!({"seq": u64::MAX, "units": units}));
    let why = why.expect("it says why");
    assert!(why.contains("counts past what a node reaches"), "{why}");
    assert_eq!(tray.seq(), 0, "and it counts from none");
    tray.stand(&one(&[TERN]), 1_000);
    let none: [Value; 0] = [];
    assert_eq!(told(&tray, "aaaaaa", "AAAAAA"), none, "with none it held");
    let (_dir, tray, why) = taken_up(&json!({"seq": most + 1, "units": []}));
    assert!(why.is_some(), "one past the most is past it");
    assert_eq!(tray.seq(), 0);
    let (_dir, tray, why) = taken_up(&json!({"seq": most, "units": []}));
    assert_eq!((why, tray.seq()), (None, most), "the most itself rests");
    tray.stand(&one(&[TERN]), 1_000);
    let next = read(&tray, most)[0]["seq"].clone();
    assert_eq!(next, json!(most + 1), "and is counted on from");
    let read = next.as_f64().expect("a number");
    assert_eq!(
        read.to_string(),
        (most + 1).to_string(),
        "to a count a number still holds whole"
    );
}

#[test]
fn a_change_rested_as_said_after_now_stands_a_day_from_now_and_no_longer() {
    let now = 2 * DAY;
    let (dir, tray, why) = taken_up(&json!({"seq": 1, "units": [
        rested(12, i64::MAX),
        rested(13, now + DAY),
        rested(14, now),
        rested(15, now - DAY),
    ]}));
    assert_eq!(why, None, "the file is a tray's, whatever its times say");
    tray.stand(&one(&[TERN]), now);
    let kept = [12, 13, 14].map(|number| format!("{TERN}/{number}"));
    assert_eq!(
        told(&tray, "aaaaaa", "AAAAAA"),
        kept,
        "one said after now is kept, as a clock set back leaves a real one; one a day old goes"
    );
    assert_eq!(
        resting(&dir, &tray),
        kept.clone().map(|unit| (unit, now)),
        "and each rests as said now, never as it was planted"
    );
    let aaaaaa = ("aaaaaa", cell("AAAAAA", &[TERN]));
    let bbbbbb = ("bbbbbb", cell("BBBBBB", &[TERN]));
    let cccccc = ("cccccc", cell("CCCCCC", &[TERN]));
    tray.stand(&cells(&[aaaaaa.clone(), bbbbbb.clone()]), now + DAY - 1);
    assert_eq!(
        told(&tray, "bbbbbb", "BBBBBB"),
        kept,
        "it stands the day a receptor's saying it now would give it"
    );
    tray.stand(&cells(&[aaaaaa, bbbbbb, cccccc]), now + DAY);
    let none: [Value; 0] = [];
    assert_eq!(told(&tray, "cccccc", "CCCCCC"), none, "and no longer");
}

#[test]
fn a_receptors_saying_holds_a_rested_time_to_now_as_a_gathering_does() {
    let now = 2 * DAY;
    let (dir, tray, _) = taken_up(&json!({"seq": 1, "units": [rested(12, i64::MAX)]}));
    tray.found("changes", &[], now).expect("lines of changes");
    assert_eq!(
        resting(&dir, &tray),
        [(format!("{TERN}/12"), now)],
        "it rests as said now"
    );
    tray.found("changes", &[], now + DAY)
        .expect("lines of changes");
    assert!(resting(&dir, &tray).is_empty(), "and goes a day on");
}
