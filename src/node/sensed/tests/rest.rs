//! What a node takes up again of a file that rested: only a count a
//! node reaches, and only what a receptor could have said by now.

use super::*;

/// A tray taking up `rested` again, planted where one rests, and why
/// it wasn't taken, where it wasn't.
fn taken_up(rested: &Value) -> (Tray, Option<String>) {
    let dir = tempfile::tempdir().expect("a folder");
    let folder = dir.path().join("receptors");
    fs::create_dir(&folder).expect("made");
    fs::write(folder.join("sensed.json"), rested.to_string()).expect("written");
    Tray::at(Some(&folder))
}

#[test]
fn a_count_past_what_a_node_reaches_is_said_and_never_counted_on_from() {
    // The largest a count of records read as a number holds whole.
    let most = 1_u64 << 53;
    let (tray, why) = taken_up(&json!({"seq": u64::MAX, "units": []}));
    let why = why.expect("it says why");
    assert!(why.contains("isn't what a node rests there"), "{why}");
    assert_eq!(tray.seq(), 0, "and it counts from none");
    let (tray, why) = taken_up(&json!({"seq": most + 1, "units": []}));
    assert!(why.is_some(), "one past the most is past it");
    assert_eq!(tray.seq(), 0);
    let (tray, why) = taken_up(&json!({"seq": most, "units": []}));
    assert_eq!((why, tray.seq()), (None, most), "the most itself rests");
    tray.stand(&one(&[TERN]), 1_000);
    assert_eq!(
        read(&tray, most)[0]["seq"],
        json!(most + 1),
        "and is counted on from"
    );
}

#[test]
fn a_change_said_over_a_day_after_now_goes_as_one_said_long_ago_does() {
    let day = 24 * 60 * 60 * 1000_i64;
    let now = 5_000_i64;
    let rested = |number: u32, said: i64| {
        let mut rested = line(number, json!({"draft": "no"}));
        rested["said"] = json!(said);
        rested
    };
    let (tray, why) = taken_up(&json!({"seq": 1, "units": [
        rested(12, i64::MAX),
        rested(13, now),
        rested(14, now + day - 1),
        rested(15, now + day),
    ]}));
    assert_eq!(why, None, "the file is a tray's, whatever its times say");
    tray.stand(&one(&[TERN]), now);
    let told = read(&tray, 0)[0]["told"].clone();
    let units: Vec<Value> = told
        .as_array()
        .expect("a list")
        .iter()
        .map(|told| told["unit"].clone())
        .collect();
    assert_eq!(
        units,
        [format!("{TERN}/13"), format!("{TERN}/14")],
        "no receptor says a change a day ahead of now, so one that rested so is let go"
    );
}
