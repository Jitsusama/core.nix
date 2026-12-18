//! The bytes a held session's own log holds, said beside what its
//! hold's scope uses. A list said what a session costs its machine
//! in processor and memory and nothing of its disk, and what grows
//! on a session's disk without end is its log. A node knows a
//! session's log by its id and where its presence says it began, in
//! the folder pi keeps the logs of the account its sessions run as:
//! these hold it to saying that one file's bytes, read with the
//! scope, and none where it can't tell which file that is.

use std::os::unix::fs::symlink;

use super::*;

/// What pi names the log of the session `id`.
fn named(id: &str) -> String {
    format!("2026-12-07T19-00-00-000Z_{id}.jsonl")
}

/// What lays a case's logs in the folder of the logs it is given.
type Lays<'a> = &'a dyn Fn(&Path);

/// Writes at `log` a log of `bytes` bytes, its folder made.
fn logged(log: &Path, bytes: usize) {
    fs::create_dir_all(log.parent().expect("a log lies in a folder")).expect("its folder");
    fs::write(log, vec![b'{'; bytes]).expect("the log is written");
}

/// Skiff's node as [`one_in_its_scope`] has it, its one session
/// saying it began in `cwd` where that is some folder.
fn one_begun_in(dir: &Path, cwd: Option<&str>) -> (Shared<Memory>, Process) {
    let (store, holds) = (Memory::default(), holder());
    held_by(dir, "ab12", (holds.pid(), 7001), SINCE, &["pi"]);
    runs_in(dir, holds.pid(), &scope("ab12"));
    counted(dir, "ab12");
    let mut said = says("s-1", "OAR001", 7001);
    if let Some(cwd) = cwd {
        said["cwd"] = json!(cwd);
    }
    store.start_here("s-1", said, true);
    (skiff_over(dir, &store), holds)
}

// Pi names a session's log for its id, in a folder of the one it
// keeps its sessions in that is named for where the session began,
// or in that one itself. A list says the bytes that one file holds,
// and of no other session's log and no hidden copy a fork made.
#[tokio::test]
async fn a_list_says_the_bytes_a_held_sessions_own_log_holds() {
    let cases = [
        (Some("/home/skiff/src"), "--home-skiff-src--/"),
        (Some("/home/skiff/src"), ""),
        (None, ""),
    ];
    for (cwd, within) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, _holds) = one_begun_in(dir.path(), cwd);
        let logs = dir.path().join("logs");
        skiff.logs.clone_from(&logs);
        logged(&logs.join(within).join(named("s-1")), 70_001);
        logged(&logs.join(within).join(named("s-2")), 9);
        logged(&logs.join(within).join(".fork-n_s-1.jsonl"), 5);

        let said = uses(&skiff, "s-1");
        assert_eq!(
            said["log_bytes"],
            json!(70_001),
            "the bytes of its own log, begun in {cwd:?} and kept in {within:?}: {said}"
        );
        assert_eq!(
            said["memory_bytes"],
            json!(770_293_760_u64),
            "beside what its scope uses"
        );
    }
}

// Where the node finds no log of a session, or several that go by
// its id, or what is named so is a link another account laid, it
// says none: null, which is not nought, and each count beside it.
// It looks in the folder named for where the session began and in
// the folder of the logs, and enters no other: a log that lies in a
// folder named for somewhere else is no log it finds.
#[tokio::test]
async fn a_session_whose_one_log_the_node_cant_tell_says_null_and_never_nought() {
    let none = |_: &Path| {};
    let several = |logs: &Path| {
        let begun = logs.join("--home-skiff-src--");
        logged(&begun.join(named("s-1")), 11);
        logged(&begun.join("2026-12-08T07-00-00-000Z_s-1.jsonl"), 12);
    };
    let in_both = |logs: &Path| {
        logged(&logs.join("--home-skiff-src--").join(named("s-1")), 11);
        logged(&logs.join(named("s-1")), 12);
    };
    let linked = |logs: &Path| {
        logged(&logs.join("elsewhere"), 13);
        symlink(logs.join("elsewhere"), logs.join(named("s-1"))).expect("a link");
    };
    let elsewhere = |logs: &Path| {
        logged(&logs.join("--home-skiff--").join(named("s-1")), 14);
        logged(
            &logs.join("--home-skiff-src--/deeper").join(named("s-1")),
            15,
        );
    };
    let cases: [(&str, Lays<'_>); 5] = [
        ("no log", &none),
        ("two logs in one folder", &several),
        ("a log in each folder it looks in", &in_both),
        ("a link", &linked),
        ("a log in a folder it began in none of", &elsewhere),
    ];
    for (what, lay) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, _holds) = one_begun_in(dir.path(), Some("/home/skiff/src"));
        let logs = dir.path().join("logs");
        fs::create_dir_all(&logs).expect("the logs' folder");
        skiff.logs.clone_from(&logs);
        lay(&logs);

        let said = uses(&skiff, "s-1");
        assert_eq!(
            said.get("log_bytes"),
            Some(&Value::Null),
            "{what} says null: {said}"
        );
        assert_eq!(said["processes"], json!(3), "{what}: its counts are said");
    }
}

// A worker machine's node runs as one account and its sessions as
// another, whose pi keeps their logs under that account's home: the
// node's own account holds none of them. A session's log is sought
// where the account its launchers run sessions as keeps it, and a
// folder it says it began in under `~/` is one under that home.
#[tokio::test]
async fn a_log_is_sought_in_the_home_of_the_account_the_sessions_run_as() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _holds) = one_begun_in(dir.path(), Some("~/src"));
    let theirs = dir.path().join("home-of-sessions");
    skiff.logs = dir.path().join("the-nodes-own-logs");
    skiff.launches_home = Some(theirs.clone());
    logged(&skiff.logs.join(named("s-1")), 7);
    let kept = theirs.join(".pi/agent/sessions");
    let begun = crate::fork::folder_of(&kept, &theirs.join("src"));
    logged(&begun.join(named("s-1")), 4_321);

    let said = uses(&skiff, "s-1");
    assert_eq!(
        said["log_bytes"],
        json!(4_321),
        "the log that account's pi keeps, not one under the node's own: {said}"
    );
}

// A log grows with each turn. Its bytes are read with the scope, so
// a list inside a reading says them again and one made later says
// what the log holds then.
#[tokio::test]
async fn a_log_that_grew_is_said_by_a_later_reading() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _holds) = one_in_its_scope(dir.path());
    let logs = dir.path().join("logs");
    skiff.logs.clone_from(&logs);
    let log = logs.join(named("s-1"));
    logged(&log, 100);
    let first = uses(&skiff, "s-1");
    assert_eq!(first["log_bytes"], json!(100), "as it was: {first}");

    logged(&log, 250);
    let grown = tokio::time::timeout(PATIENCE, async {
        loop {
            let now = uses(&skiff, "s-1");
            if now["log_bytes"] == json!(250) {
                break now;
            }
            assert_eq!(now, first, "the reading kept until a later one");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });
    let grown = grown
        .await
        .expect("a reading that aged reads the log again");
    assert!(read_at(&grown) > read_at(&first), "and says when: {grown}");
}

// A client writes a session it read as its list said it. What a
// record says its log holds is kept as said, and a record from a
// node from before the key says null of it.
#[test]
fn a_record_keeps_what_its_list_said_its_log_holds() {
    let record = |uses: &Value| {
        json!({"id": "019a0000-0000-7000-8000-000000000000", "address": "REEF01",
               "machine": "kestrel", "groups": [], "state": "busy", "held": "ab12",
               "uses": uses, "at": "2026-11-15T15:50:00Z"})
    };
    let said = |uses: &Value| {
        let read: Session = serde_json::from_value(record(uses)).expect("a record reads");
        let said = serde_json::to_value(&read).expect("a record is said");
        said.get("uses").cloned()
    };
    let mut whole = all_counted(&json!("2026-12-16T21:00:00Z"), SINCE);
    whole["log_bytes"] = json!(70_001);
    assert_eq!(said(&whole), Some(whole.clone()), "as said");

    let mut older = whole.clone();
    older
        .as_object_mut()
        .expect("an object")
        .remove("log_bytes");
    let mut none = whole;
    none["log_bytes"] = Value::Null;
    assert_eq!(said(&older), Some(none), "an absent key reads as null");
}
