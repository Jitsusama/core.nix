//! What a wait on a cell's tray answers a reader proved only by the
//! name its process gives, as it ends: what it may be shown, and how
//! many of its own it is kept from.

use std::path::Path;
use std::time::Duration;

use super::*;
use crate::wire::Response;

/// A repository the table of [`table`] opens to the unfenced alone.
const SKIFF: &str = "changes/git.example/jsama/skiff";

/// The person's table under `dir`, read as a node reads it: tern open
/// to every cell, skiff to the unfenced alone.
fn table(dir: &Path) -> Open {
    let file = dir.join("senses.json");
    let table = json!({"open": [TERN], "unfenced": [SKIFF]}).to_string();
    fs::write(&file, table).expect("written");
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700)).expect("its folder shut");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("it shut");
    let declarers = [0, 65534, rustix::process::getuid().as_raw()];
    let (open, why) = Open::read(Some(&file), &declarers);
    assert_eq!(why, None, "the table is taken");
    open
}

/// AAAAAA, kept by `aaaaaa`, sensing a change of tern and one of skiff.
fn of_tern_and_skiff() -> BTreeMap<String, Cell> {
    one(&[TERN, &format!("{SKIFF}/3")])
}

/// Each line's `want`, a line that is no record's as null.
fn wants(lines: &[Value]) -> Vec<Value> {
    lines.iter().map(|line| line["want"].clone()).collect()
}

// KP0L6A's term of 10 December 2026: the read a wait makes as it ends
// is the whole cure for a wake lost on the way, so a case holds it.
// The node reading its table opens records to a reader proved by name
// and wakes no wait, so a wait begun before then is woken by nothing.
#[tokio::test(start_paused = true)]
async fn a_wait_woken_by_nothing_reads_once_more_as_it_ends() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let tray = &shared.sensing.tray;
    tray.stand(&of_tern_and_skiff(), 1_000);
    let reader = Reader::Session("aaaaaa".to_owned(), Proof::Named);
    let wait = shared.waited(&reader, "AAAAAA", 0, 30);
    tokio::pin!(wait);
    let begun = tokio::time::timeout(Duration::from_secs(1), &mut wait).await;
    assert!(
        begun.is_err(),
        "with the table unread it may be shown nothing"
    );

    tray.opened(&table(dir.path()));
    let woken = tokio::time::timeout(Duration::from_secs(28), &mut wait).await;
    assert!(woken.is_err(), "and the table's read wakes no wait");
    let ended = wait.await;

    let Ok(Response::Sensed(lines)) = ended else {
        panic!("a wait answers what it read: {ended:?}");
    };
    assert_eq!(
        wants(&lines),
        [json!("sense@1"), Value::Null],
        "as it ends it is shown the record the table opened, though nothing woke it, \
         then the line of what is held back: {lines:?}"
    );
    assert_eq!(lines[1]["held_back"], json!(1), "{lines:?}");
}

// A row of 10 December 2026: the wait of an hour that read as silence
// was one whose every new record was held back. Such a wait ends on
// none of them, so no older reader asks again at once, and says at its
// end what it was kept from, and nothing else.
#[tokio::test(start_paused = true)]
async fn a_wait_kept_from_each_record_that_moved_ends_with_that_line_alone() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = node(dir.path());
    let tray = &shared.sensing.tray;
    tray.opened(&table(dir.path()));
    tray.stand(&of_tern_and_skiff(), 1_000);
    let reader = Reader::Session("aaaaaa".to_owned(), Proof::Named);
    let shown = tray.read(&reader, "AAAAAA", 0);
    let after = shown[0]["seq"].as_u64().expect("a count");
    let wait = shared.waited(&reader, "AAAAAA", after, 30);
    tokio::pin!(wait);

    let early = tokio::time::timeout(Duration::from_secs(29), &mut wait).await;
    assert!(early.is_err(), "a record held back from it ends no wait");
    let ended = wait.await;

    let Ok(Response::Sensed(lines)) = ended else {
        panic!("a wait answers what it read: {ended:?}");
    };
    assert_eq!(wants(&lines), [Value::Null], "{lines:?}");
    let said = &lines[0];
    assert_eq!(said["held_back"], json!(1), "how many: {said}");
    assert_eq!(
        said.get("seq"),
        None,
        "with no count to ask on past: {said}"
    );
    assert!(
        said["why"]
            .as_str()
            .is_some_and(|why| why.contains("only by the name")),
        "and why: {said}"
    );
}
