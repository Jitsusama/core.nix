//! The cases of a log read on from where it was read to: what an hour
//! is told is what the log read from the day's start says, whatever was
//! kept, and what is kept stops before anything the next hour must judge.

use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{KEPT, Kept};
use crate::DAY;

const NOW: i64 = 1_795_100_000;

/// One assistant entry of a session log, saying `text` at `at`, with its
/// line's end.
fn entry(at: i64, text: &str) -> String {
    let at = jiff::Timestamp::from_second(at)
        .expect("a time in range")
        .to_string();
    let entry = json!({"type": "message", "timestamp": at, "message": {"role": "assistant",
        "content": [{"type": "text", "text": text}]}});
    format!("{entry}\n")
}

/// A folder of cadence's own holding a session log of `lines`.
fn logged(lines: &[String]) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().expect("a scratch folder");
    let log = root.path().join("2026-11-25T10-00-00-000Z_s1.jsonl");
    fs::write(&log, lines.concat()).expect("the log is written");
    (root, log)
}

/// Adds `text` to the end of `log`.
fn add(log: &Path, text: &str) {
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(log)
        .expect("the log opens");
    file.write_all(text.as_bytes())
        .expect("the log is added to");
}

/// What `log` said in the day to `now`, read as an hour reads it: with
/// what `folder` keeps, which is then kept anew.
fn hour(folder: &Path, log: &Path, now: i64) -> io::Result<Vec<String>> {
    let mut kept = Kept::load(folder);
    let said = kept.said_in(log, now - DAY, now)?;
    kept.save(folder);
    Ok(said.into_iter().map(|said| said.text).collect())
}

/// What `folder` keeps of `log`.
fn kept_of(folder: &Path, log: &Path) -> Value {
    let text = fs::read_to_string(folder.join(KEPT)).expect("nothing was kept of the logs");
    let kept: Value = serde_json::from_str(&text).expect("what was kept isn't JSON");
    kept[log.to_string_lossy().as_ref()].clone()
}

/// How long `log` is, in bytes.
fn length(log: &Path) -> u64 {
    fs::metadata(log).expect("the log is there").len()
}

#[test]
fn a_log_never_read_is_read_from_the_day_s_start_and_kept_to_its_last_whole_line() {
    let whole = entry(NOW - 120, "First.");
    let (root, log) = logged(std::slice::from_ref(&whole));
    add(&log, entry(NOW - 60, "Second.").trim_end());
    let said = hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(said, ["First.", "Second."]);
    let kept = kept_of(root.path(), &log);
    assert_eq!(
        kept["read_to"].as_u64(),
        u64::try_from(whole.len()).ok(),
        "a line with no end yet was kept as read, or the whole one before it wasn't"
    );
    add(&log, "\n");
    let said = hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(
        said,
        ["First.", "Second."],
        "a line given its end was told twice or not at all"
    );
    assert_eq!(
        kept_of(root.path(), &log)["read_to"].as_u64(),
        Some(length(&log))
    );
}

#[test]
fn a_log_read_before_is_read_on_from_where_it_was_read_to() {
    let (root, log) = logged(&[entry(NOW - 120, "First."), entry(NOW - 60, "Second.")]);
    hour(root.path(), &log, NOW).expect("the log reads");
    // Only what was kept still says "First.", so a read from the day's
    // start is told apart from one that reads on.
    let rewritten = fs::read_to_string(&log)
        .expect("the log reads")
        .replace("First.", "Other.");
    fs::write(&log, rewritten).expect("the log is written");
    add(&log, &entry(NOW + 30, "Third."));
    let said = hour(root.path(), &log, NOW + 60).expect("the log reads");
    assert_eq!(
        said,
        ["First.", "Second.", "Third."],
        "what the hour before read was read again, or what came since wasn't"
    );
    assert_eq!(
        kept_of(root.path(), &log)["read_to"].as_u64(),
        Some(length(&log))
    );
}

#[test]
fn a_log_shorter_than_was_read_or_another_in_its_place_is_read_from_the_day_s_start() {
    let (root, log) = logged(&[entry(NOW - 120, "First."), entry(NOW - 60, "Second.")]);
    hour(root.path(), &log, NOW).expect("the log reads");
    fs::write(&log, entry(NOW - 30, "Anew.")).expect("the log is written");
    let said = hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(
        said,
        ["Anew."],
        "a log cut short was read on from past its end"
    );
    let other = [
        entry(NOW - 50, "Another log, and longer than the one read."),
        entry(NOW - 40, "Its second."),
    ];
    fs::write(&log, other.concat()).expect("the log is written");
    let said = hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(
        said,
        ["Another log, and longer than the one read.", "Its second."],
        "another log by the same name was read on as the one read before"
    );
    assert_eq!(
        kept_of(root.path(), &log)["read_to"].as_u64(),
        Some(length(&log)),
        "a log read from the day's start again wasn't kept anew"
    );
}

#[test]
fn a_torn_line_is_never_read_past() {
    let whole = entry(NOW - 120, "First.");
    let (root, log) = logged(&[whole.clone(), "{\"assistant\": torn\n".to_owned()]);
    let said = hour(root.path(), &log, NOW).expect("a torn last line leaves the log read");
    assert_eq!(said, ["First."]);
    assert_eq!(
        kept_of(root.path(), &log)["read_to"].as_u64(),
        u64::try_from(whole.len()).ok(),
        "the log was kept as read past its torn line"
    );
    add(&log, &entry(NOW + 30, "Later."));
    assert!(
        hour(root.path(), &log, NOW + 60).is_err(),
        "a torn line amid the day was read past, as a read from the day's start never does"
    );
    add(&log, &entry(NOW + DAY + 100, "Newest."));
    let said = hour(root.path(), &log, NOW + DAY + 200).expect("a torn line a day old is passed");
    assert_eq!(said, ["Newest."]);
    assert_eq!(
        kept_of(root.path(), &log)["read_to"].as_u64(),
        Some(length(&log)),
        "a log read whole once its torn line was a day old wasn't kept to its end"
    );
}

#[test]
fn what_was_said_after_an_hour_s_end_is_told_in_the_hour_it_falls_in() {
    let (root, log) = logged(&[entry(NOW - 60, "In time."), entry(NOW + 500, "Ahead.")]);
    let said = hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(
        said,
        ["In time."],
        "a line said after the hour was told in it"
    );
    let said = hour(root.path(), &log, NOW + 3600).expect("the log reads");
    assert_eq!(
        said,
        ["In time.", "Ahead."],
        "a line read ahead of its hour was lost to the hour it fell in"
    );
}

#[test]
fn what_was_said_over_a_day_ago_and_a_log_read_no_more_are_let_go() {
    let (root, log) = logged(&[
        entry(NOW - 120, "Old."),
        entry(NOW - 60, "Older than a day soon."),
    ]);
    let gone = root.path().join("2026-11-25T11-00-00-000Z_s2.jsonl");
    fs::write(&gone, entry(NOW - 30, "Its session's last.")).expect("the log is written");
    let mut kept = Kept::load(root.path());
    for log in [&log, &gone] {
        kept.said_in(log, NOW - DAY, NOW).expect("the log reads");
    }
    kept.save(root.path());
    assert_eq!(
        kept_of(root.path(), &gone)["said"][0]["text"],
        "Its session's last."
    );
    add(&log, &entry(NOW + DAY, "New."));
    let said = hour(root.path(), &log, NOW + DAY + 10).expect("the log reads");
    assert_eq!(said, ["New."], "a line said over a day ago was told");
    let said = kept_of(root.path(), &log)["said"].clone();
    assert_eq!(
        said.as_array().map(Vec::len),
        Some(1),
        "a line said over a day ago was kept: {said}"
    );
    assert_eq!(
        kept_of(root.path(), &gone),
        Value::Null,
        "a log the writer's sessions hold no more was kept"
    );
}

#[test]
fn a_log_asked_from_before_what_was_kept_of_it_is_read_from_there() {
    let (root, log) = logged(&[entry(NOW - DAY - 1800, "Early."), entry(NOW - 60, "Late.")]);
    let said = hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(said, ["Late."]);
    // A clock put back asks from before the day that was kept.
    let said = hour(root.path(), &log, NOW - 3600).expect("the log reads");
    assert_eq!(
        said,
        ["Early."],
        "what was kept from a later time was told as the whole of an earlier day"
    );
}

/// What is kept is the writer's words to Joel, which only the account
/// that holds the logs is to read, whatever stood there before.
#[test]
fn what_is_kept_is_for_its_owner_alone_to_read() {
    use std::os::unix::fs::PermissionsExt as _;
    let (root, log) = logged(&[entry(NOW - 60, "Said.")]);
    let kept = root.path().join(KEPT);
    let mode = || {
        let mode = fs::metadata(&kept).expect("nothing was kept of the logs");
        mode.permissions().mode() & 0o777
    };
    hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(
        mode(),
        0o600,
        "what was kept is open to more than its owner"
    );
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o644)).expect("the file is opened up");
    add(&log, &entry(NOW - 30, "More."));
    hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(
        mode(),
        0o600,
        "a kept file that stood open to others was written over as open"
    );
}

#[test]
fn a_kept_file_that_isnt_what_was_kept_leaves_each_log_read_from_the_day_s_start() {
    let (root, log) = logged(&[entry(NOW - 60, "Said.")]);
    fs::write(root.path().join(KEPT), "{\"torn").expect("the kept file is written");
    let said = hour(root.path(), &log, NOW).expect("the log reads");
    assert_eq!(said, ["Said."]);
    assert_eq!(
        kept_of(root.path(), &log)["read_to"].as_u64(),
        Some(length(&log)),
        "a torn kept file wasn't written over with what was read"
    );
}
