//! Spans Joel's search left out whose row in For You couldn't be written,
//! held in the judged file across a restart (src/progress.rs): the
//! journal says why the row can't be written on a held stretch's first try
//! after the reader starts, and again only when why changes, and a
//! stretch read back more than a week after it ends, older than For You
//! keeps a row, goes to the journal alone, as does one it can't read.
//! Each case waits a round past what it counts, so stopping the reader
//! can't cut short a round it counts.

use std::path::Path;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use pineapple::github::stamp;
use serde_json::{Value, json};

use super::{LOGIN, MARK, github_reader, journal, read_lately, searches};
use crate::{PATIENCE, answering};

/// GitHub's answer where nothing changed and the search finds nothing.
fn quiet(line: &str, _: u64) -> Value {
    if line.contains(" /user ") {
        return json!({"login": LOGIN});
    }
    if line.contains(" /search/issues?") {
        return json!({"items": [], "total_count": 0});
    }
    json!([])
}

/// Waits until the stand-in has been asked to search `count` times.
fn until_searched(asked: &Mutex<Vec<String>>, count: usize) {
    let began = test_pace::Timed::start();
    while searches(asked).len() < count {
        assert!(
            began.within(PATIENCE),
            "it never searched {count} times: {}",
            began.said(PATIENCE)
        );
        thread::sleep(Duration::from_millis(50));
    }
}

/// Keeps in `home`'s judged file, read `last`, the spans `untold` its
/// search holds.
fn holding(home: &Path, last: u64, untold: &Value) {
    let own = json!({"from": last, "floor": 0, "untold": untold});
    let kept = json!({"since": last, "keys": [], "own": own});
    std::fs::write(home.join("state/pineapple").join(MARK), kept.to_string()).expect("the mark");
}

/// The rows file the reader writes in shadow in `home`, made to hold
/// `text` in one rename, so the reader never reads it half written.
fn rows_hold(home: &Path, text: &str) {
    let rows = home.join("state/pineapple/missed-github.json");
    let next = rows.with_extension("next");
    std::fs::write(&next, text).expect("the rows file written");
    std::fs::rename(&next, &rows).expect("the rows file in place");
}

/// How many lines of `journal` say Joel's row couldn't be written, as
/// `error` ends them.
fn unwritten(journal: &str, error: &str) -> usize {
    journal
        .lines()
        .filter(|line| line.starts_with("<3>couldn't write Joel's row in "))
        .filter(|line| line.ends_with(error))
        .count()
}

#[test]
fn github_a_held_stretch_says_why_its_row_cant_be_written_once_a_start_and_once_a_why() {
    let (origin, asked) = answering(quiet);
    let (home, last) = read_lately();
    let held = json!({"login": LOGIN, "from": last - 7200, "to": last - 3600, "rounds": 3});
    holding(&home, last, &json!([held]));
    rows_hold(&home, "not json");
    let mut reading = github_reader(&home, &origin, &[]);
    until_searched(&asked, 3);
    let first = journal(&home);

    rows_hold(&home, r#"{"items": 1}"#);
    let swapped = searches(&asked).len();
    until_searched(&asked, swapped + 3);
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");
    let said = journal(&home);
    std::fs::remove_dir_all(&home).expect("the case's home goes");

    let unreadable = "it holds no rows it can read: expected ident at line 1 column 2";
    assert_eq!(
        unwritten(&first, unreadable),
        1,
        "a stretch held from before the restart says why its row can't be written in the \
         first round, and not again while why stays the same: {first}"
    );
    assert_eq!(
        unwritten(&said, ": it holds no rows"),
        1,
        "and says it again, once, when why changes: {said}"
    );
    assert_eq!(
        unwritten(&said, unreadable),
        1,
        "what it said before isn't said again: {said}"
    );
}

#[test]
fn github_a_held_stretch_read_back_after_a_week_goes_to_the_journal_alone() {
    let (origin, asked) = answering(quiet);
    let (home, last) = read_lately();
    let week = 7 * 24 * 60 * 60;
    let (from, to) = (last - week - 7200, last - week - 3600);
    let held = json!({"login": LOGIN, "from": from, "to": to, "rounds": 2});
    let unreadable = json!({"login": LOGIN, "from": "yesterday"});
    holding(&home, last, &json!([held, unreadable]));
    let mut reading = github_reader(&home, &origin, &[]);
    until_searched(&asked, 3);
    reading.kill().expect("the reader stops");
    reading.wait().expect("the reader is gone");
    let rows = std::fs::read_to_string(home.join("state/pineapple/missed-github.json"))
        .unwrap_or_default();
    let said = journal(&home);
    let kept = std::fs::read_to_string(home.join("state/pineapple").join(MARK)).expect("the mark");
    std::fs::remove_dir_all(&home).expect("the case's home goes");

    let named = format!("pineapple-github-missed-own-{}-{}", from * 1000, to * 1000);
    assert!(
        !rows.contains(&named) && !said.contains("<5>wrote Joel's row in "),
        "a stretch older than For You keeps a row isn't written, as the next write would \
         drop it: {rows}"
    );
    let gone = format!(
        "<3>{LOGIN}'s search for what Joel said left out threads changed from {} to {}, more \
         than a week ago, so For You wouldn't keep his row and only the journal says so: \
         search there for a stop",
        stamp(from),
        stamp(to)
    );
    assert!(
        said.contains(&gone),
        "the journal says so, loudly, naming the span: {said}"
    );
    assert!(!kept.contains("untold"), "and it's held no longer: {kept}");
    let dropped: Vec<&str> = said
        .lines()
        .filter(|line| line.starts_with("<4>") && line.contains(r#""yesterday""#))
        .collect();
    assert_eq!(
        dropped.len(),
        1,
        "a held span it can't read is named once as it's let go: {said}"
    );
}
