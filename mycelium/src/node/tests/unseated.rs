//! The row of a session a boot ended where no presence of it is
//! here.
//!
//! On 11 December 2026 a room was booted with its node told to begin
//! none. A session the boot ended had its line kept and waiting, and
//! no row at all among the node's sessions: a row was made of a
//! presence and of nothing else, and on a room the node writes each
//! presence itself and takes it away as the session's connection
//! closes, so no end leaves one behind. Its return was said nowhere
//! a window or a join could read it. These hold the node to making
//! that row of the kept line itself, to its giving way to the
//! presence once the session is back, and to its going with its
//! line.

use super::begins_again::{begun, booted, judged, left_by_a_boot};
use super::carried::carried;
use super::lost_asked::{gone_from_tern, handed_nothing, terns_end};
use super::told_lost::{booked, looks_in, runs_here, told_lost};
use super::*;

/// Lays in `dir` the line an earlier boot left of the hold `id`,
/// which held `session`, addressed `address`, before any node reads
/// it there, and no presence of that session.
fn kept_before(dir: &Path, id: &str, (session, address): (&str, &str)) {
    let folder = dir.join("comes-back");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    let line = json!({"id": id, "boot": "an-earlier-boot", "since": "2026-12-09T05:00:00Z",
                      "folder": dir.join("harbour"), "cwd": dir.join("harbour"),
                      "session": session, "address": address, "ran": "none",
                      "quest": "QEST-20261115-HARBOR"});
    fs::write(folder.join(format!("{id}.json")), line.to_string()).expect("its line");
}

/// Each row skiff's node holds of `session`, as one that lists its
/// sessions reads them.
fn rows(skiff: &Shared<Memory>, session: &str) -> Vec<Value> {
    let sessions = skiff.lock().state.sessions();
    let its = sessions.iter().filter(|one| easing::id(one) == session);
    its.map(|one| serde_json::to_value(one).expect("a row in JSON"))
        .collect()
}

/// The row skiff's node holds of `session`, where it holds one.
fn row(skiff: &Shared<Memory>, session: &str) -> Value {
    rows(skiff, session).pop().unwrap_or(Value::Null)
}

/// Waits until the row of `session` says its return stands as
/// `state`, and answers the row.
async fn returns(skiff: &Shared<Memory>, session: &str, state: &str) -> Value {
    tokio::time::timeout(PATIENCE, async {
        loop {
            let says = row(skiff, session);
            if says["returning"]["state"] == json!(state) {
                break says;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("its row says it {state}: {}", row(skiff, session)))
}

// A line is on the disk before its node starts and no presence of
// its session is. The node's first judgement makes the session's
// row of the line: ended, on this machine, by the address and the
// quest the line kept, held by nothing, with no presence behind
// it, and saying it waits. A judgement that finds it as it was
// tells one that watches nothing.
#[tokio::test]
async fn a_session_a_boot_ended_with_no_presence_here_has_a_row_that_says_it_waits() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_before(dir.path(), "w1", ("s-waits", "WAIT01"));
    let skiff = booted(dir.path());
    skiff.read_sessions();
    let made = row(&skiff, "s-waits");
    assert!(
        !made.is_null(),
        "it has a row though no presence of it is here"
    );
    assert_eq!(
        (&made["id"], &made["address"], &made["machine"]),
        (&json!("s-waits"), &json!("WAIT01"), &json!(skiff.machine)),
        "the line's session, by its address, on this machine: {made}"
    );
    assert!(
        made["state"] == "ended" && made["held"].is_null() && made["title"].is_null(),
        "ended, held by nothing, and untitled: {made}"
    );
    assert_eq!(
        (&made["quest"], &made["presence"]),
        (&json!("QEST-20261115-HARBOR"), &json!({"kept": "w1"})),
        "on the quest the line kept, its presence the line's hold alone: {made}"
    );
    let says = &made["returning"];
    assert!(
        says["state"] == "waits" && says["was"] == "w1" && says["why"].is_string(),
        "and it waits, with the hold the boot ended and why: {made}"
    );
    let (_watch, mut events) = skiff.watch(None, 0);
    while events.try_recv().is_ok() {}
    skiff.read_sessions();
    assert!(
        events.try_recv().is_err(),
        "a judgement that finds it as it was tells nothing"
    );
}

// The node begins the session and its row, still made of the line,
// says it was asked. Once its pi has read its log and its presence
// stands in the new hold, the row is the presence's: one row, held,
// with a presence behind it. The judgement that reads that presence
// is the node's own, waited for, since the look's may still run.
#[tokio::test]
async fn a_row_made_of_a_line_gives_way_to_its_sessions_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-back", "BACK01"), &none);
    assert!(
        !row(&skiff, "s-back").is_null(),
        "it has a row though its presence says no time it was written"
    );
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    let asked = returns(&skiff, "s-back", "asked").await;
    assert!(
        asked["held"].is_null() && asked["presence"] == json!({"kept": "a1"}),
        "asked, and still made of its line: {asked}"
    );
    let new = given_after(&given[0], "--id").to_owned();
    let file = dir.path().join("held").join(format!("{new}.json"));
    let mut record: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    record["command"] = json!(["pi", "--session", "s-back"]);
    fs::write(&file, record.to_string()).expect("its record");
    let wake = dir.path().join("held").join(format!("{new}.wake"));
    let here = json!({"session": "s-back", "addresses": ["BACK01"], "groups": [],
                      "busy": false, "state": "listening", "owner": {"pid": record["pid"]},
                      "at": jiff::Timestamp::now().to_string(), "wake": wake});
    skiff.store.start_here("s-back", here, true);
    judged(&skiff).await;
    let its = rows(&skiff, "s-back");
    assert_eq!(its.len(), 1, "one row of it: {its:?}");
    assert!(
        its[0]["held"] == json!(new) && its[0]["presence"]["session"] == "s-back",
        "its presence's row, held in the new hold: {its:?}"
    );
}

// A row made of a line goes once the line does: nothing is kept of
// the session, and nothing says it comes back.
#[tokio::test]
async fn a_row_made_of_a_line_goes_with_its_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_before(dir.path(), "g1", ("s-gone", "GONE01"));
    let skiff = booted(dir.path());
    skiff.read_sessions();
    assert!(
        !row(&skiff, "s-gone").is_null(),
        "it has a row while its line is kept"
    );
    fs::remove_file(dir.path().join("comes-back").join("g1.json")).expect("its line gone");
    tokio::time::timeout(PATIENCE, async {
        while !row(&skiff, "s-gone").is_null() {
            skiff.tell_idle();
            skiff.read_sessions();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("its row goes with its line: {}", row(&skiff, "s-gone")));
}

// A reading of the lost-lane look against that row (11 December
// 2026): the row was made with an empty presence, and an empty
// presence is how that look knows a record under this machine's
// name that names this machine, which is no session standing and
// keeps every other machine's word of its id out. So the row of a
// session waiting to be begun again read as such a record: a going
// of the same id from another machine was asked of that machine's
// node and marked as shut out, and known anew when the row went.
// The row says the hold whose line made it, and is read as a
// session of this machine's, as a presence a boot left is: its
// machine's node is asked nothing, and nobody is told.
#[tokio::test]
async fn a_row_made_of_a_line_is_a_session_of_its_machine_to_a_look_for_lost_lanes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "k1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    gone_from_tern(&store, ("s-waits", "WAIT01"), "k1");
    kept_before(dir.path(), "w1", ("s-waits", "WAIT01"));
    let first = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(48);
    let kept = json!({"first": first.to_string()});
    fs::write(
        dir.path().join("lost-asked-work.jsonl"),
        format!("{kept}\n"),
    )
    .expect("kept");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir.path(), store.clone(), None, processes);
    skiff.held = dir.path().join("held");
    skiff.carries = dir.path().join("carries.jsonl");
    let (mut lines, _writing) = carried(&skiff, &terns_end()).await;
    looks_in(&skiff, 0);

    let made = row(&skiff, "s-waits");
    assert_eq!(
        made["returning"]["state"],
        json!("waits"),
        "its row is made of the line and says it waits: {made}"
    );
    assert!(
        handed_nothing(&mut lines).await,
        "tern's node is asked nothing of a session this node keeps a line to begin again"
    );
    assert_eq!(
        made["presence"],
        json!({"kept": "w1"}),
        "the row says the hold whose line made it, and no session's word: {made}"
    );
    looks_in(&skiff, 12);
    let told = told_lost(&store);
    assert!(told.is_empty(), "and nobody is told it is lost: {told:?}");
    let shut = "keeps any other machine's word of it out";
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|line| line.contains(shut)),
        "nor does the log say a presence keeps words of it out: {said:?}"
    );
}
