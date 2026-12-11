//! What a session's row says of its return after a boot.
//!
//! On 10 December 2026 the person's laptop booted, and from a window
//! on another machine he could not tell which of his sessions were
//! coming back: a session the boot ended read `ended` on its row
//! before the node began it, while it was begun, and where it was
//! refused or let go, as one that ended by itself does. What the
//! node would bring back was told only to its own account, by
//! `holds kept`. These hold the node to saying it on the session's
//! own row, from its first judgement, and to each change of it
//! reaching one that watches.

use super::begins_again::{asked, begun, booted, left_by_a_boot};
use super::*;
use crate::carry::ordered;

/// Lays in `dir` the line an earlier boot left of the hold `id`,
/// which held `session`, before any node reads it there.
fn kept_before(dir: &Path, id: &str, session: &str) {
    let folder = dir.join("comes-back");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    let line = json!({"id": id, "boot": "an-earlier-boot", "since": "2026-12-09T05:00:00Z",
                      "folder": dir.join("harbour"), "cwd": dir.join("harbour"),
                      "session": session, "address": "LANE01", "ran": "none"});
    fs::write(folder.join(format!("{id}.json")), line.to_string()).expect("its line");
}

/// Has skiff's store hold `session`, addressed `address`, as one
/// that ended here, by the presence its pi last wrote, as a boot
/// leaves it; and has its node judge its sessions.
fn ended_here(skiff: &Shared<Memory>, session: &str, address: &str) {
    let ended = json!({"session": session, "addresses": [address], "groups": [],
                       "busy": false, "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(session, ended, false);
    skiff.read_sessions();
}

/// The row skiff's node holds of `session`, as one that lists its
/// sessions reads it.
fn row(skiff: &Shared<Memory>, session: &str) -> Value {
    let sessions = skiff.lock().state.sessions();
    let one = sessions.iter().find(|one| easing::id(one) == session);
    let all: Vec<&str> = sessions.iter().map(|one| one.id.as_str()).collect();
    let one = one.unwrap_or_else(|| panic!("its row among {all:?}"));
    serde_json::to_value(one).expect("a row in JSON")
}

/// Waits until the row of `session` says its return stands as
/// `state`, and answers what it says of it.
async fn returning(skiff: &Shared<Memory>, session: &str, state: &str) -> Value {
    tokio::time::timeout(PATIENCE, async {
        loop {
            let says = row(skiff, session)["returning"].clone();
            if says["state"] == json!(state) {
                break says;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("its row says it {state}: {}", row(skiff, session)))
}

/// Whether `why` is a sentence a person reads cold: one line, and
/// neither the hold `id` nor a path in it.
fn reads_cold(why: &Value, id: &str) -> bool {
    let why = why.as_str().unwrap_or_default();
    !why.is_empty() && !why.contains(id) && !why.contains('/') && !why.contains('\n')
}

// A line is on the disk before its node starts. The session's row
// says it waits, the hold the boot ended and why, from the first
// judgement the node makes and before any look: a window never
// reads the session as one that just ended.
#[tokio::test]
async fn a_session_a_boot_ended_says_it_waits_before_its_node_looks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_before(dir.path(), "w1", "s-waits");
    let skiff = booted(dir.path());
    ended_here(&skiff, "s-waits", "LANE01");
    let says = row(&skiff, "s-waits")["returning"].clone();
    assert!(
        says["state"] == "waits" && says["was"] == "w1" && says["hold"].is_null(),
        "it waits, and names the hold the boot ended: {says}"
    );
    assert!(reads_cold(&says["why"], "w1"), "with why: {says}");
    ended_here(&skiff, "s-other", "LANE02");
    assert!(
        row(&skiff, "s-other")["returning"].is_null(),
        "and a session no line is kept of says nothing"
    );
}

// A look that finds the machine short of memory begins none, and the
// row says it waits on that; the node's whole sentence rides beside
// it for a hand.
#[tokio::test]
async fn a_session_that_waits_says_what_the_last_look_found() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let procs = dir.path().join("proc");
    fs::create_dir_all(&procs).expect("the kernel's folder");
    let meminfo = "MemTotal:       1000000 kB\nMemAvailable:   199999 kB\n";
    fs::write(procs.join("meminfo"), meminfo).expect("what the kernel says of memory");
    skiff.processes = Arc::new(Processes::Folder(procs));
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-waits", "LANE01"), &none);
    ended_here(&skiff, "s-waits", "LANE01");
    skiff.settle_carries();
    let says = tokio::time::timeout(PATIENCE, async {
        loop {
            let says = returning(&skiff, "s-waits", "waits").await;
            if says["why"]
                .as_str()
                .is_some_and(|why| why.contains("memory"))
            {
                break says;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its row says it waits on memory");
    assert!(reads_cold(&says["why"], "w1"), "in words read cold: {says}");
    let said = says["said"].as_str().unwrap_or_default();
    assert!(
        said.contains("under a fifth of its memory free"),
        "the node's own sentence beside it: {says}"
    );
}

// A line refused for good says so on its row, with a why read cold
// and the node's own refusal beside it.
#[tokio::test]
async fn a_session_refused_for_good_says_it_failed_and_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "f1", ("s.no.id", "LANE01"), &none);
    ended_here(&skiff, "s.no.id", "LANE01");
    skiff.settle_carries();
    asked(dir.path(), "f1").await;
    let says = returning(&skiff, "s.no.id", "failed").await;
    assert!(
        says["was"] == "f1" && says["hold"].is_null() && reads_cold(&says["why"], "f1"),
        "it failed, with why: {says}"
    );
    let said = says["said"].as_str().unwrap_or_default();
    assert!(
        said.contains("names no session by an id's letters alone"),
        "the node's own refusal beside it: {says}"
    );
}

// A session begun again says it was asked, then the hold that
// resumes it once exactly one here names it; and once its presence
// stands in that hold and a look takes the old line away, its row
// says nothing of a return and is held as any session is.
#[tokio::test]
async fn a_session_begun_again_says_it_was_asked_then_its_hold_then_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-back", "LANE01"), &none);
    ended_here(&skiff, "s-back", "LANE01");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    let says = returning(&skiff, "s-back", "asked").await;
    assert_eq!(says["was"], "a1", "the hold the boot ended: {says}");
    // The stand-in's hold names no session; a real holder's command
    // is the resume the node asked.
    let new = given_after(&given[0], "--id").to_owned();
    let file = dir.path().join("held").join(format!("{new}.json"));
    let mut record: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    record["command"] = json!(["pi", "--session", "s-back"]);
    fs::write(&file, record.to_string()).expect("its record");
    let says = tokio::time::timeout(PATIENCE, async {
        loop {
            skiff.read_sessions();
            let says = returning(&skiff, "s-back", "asked").await;
            if says["hold"] == json!(new) {
                break says;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the hold that resumes it: {}", row(&skiff, "s-back")));
    assert_eq!(says["was"], "a1", "beside the hold the boot ended: {says}");
    // Its pi has read its log and stands in that hold.
    let wake = dir.path().join("held").join(format!("{new}.wake"));
    let here = json!({"session": "s-back", "addresses": ["LANE01"], "groups": [],
                      "busy": false, "state": "listening", "owner": {"pid": record["pid"]},
                      "at": jiff::Timestamp::now().to_string(), "wake": wake});
    skiff.store.start_here("s-back", here, true);
    skiff.read_sessions();
    skiff.tell_idle();
    tokio::time::timeout(PATIENCE, async {
        while !row(&skiff, "s-back")["returning"].is_null() {
            skiff.read_sessions();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("its line gone, nothing returns: {}", row(&skiff, "s-back")));
    assert_eq!(row(&skiff, "s-back")["held"], json!(new), "held as any is");
}

// A line let go says so for as long as its node runs: a session
// carried from here before the boot is begun by nothing, and its
// row says where it went in place of reading as one that ended.
#[tokio::test]
async fn a_session_let_go_says_so_and_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g1", ("s-away", "AWAY01"), &none);
    ended_here(&skiff, "s-away", "AWAY01");
    let carry = json!({"at": jiff::Timestamp::now().to_string(), "by": "person",
                       "session": "s-away", "address": "AWAY01",
                       "quest": "QEST-20261115-HARBOR", "from": "skiff", "to": "tern",
                       "why": "it goes to tern", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    skiff.settle_carries();
    let says = returning(&skiff, "s-away", "let-go").await;
    assert!(
        says["was"] == "g1" && reads_cold(&says["why"], "g1"),
        "it is let go, with why: {says}"
    );
    assert!(
        !dir.path().join("comes-back").join("g1.json").exists(),
        "though its line is taken away"
    );
}

// One that watches the sessions is told each change of a return as
// a change of that session's row, so a join that waits on it ends
// by the node's word and counts no seconds.
#[tokio::test]
async fn a_change_of_a_return_reaches_one_that_watches_as_its_rows_change() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "f1", ("s.no.id", "LANE01"), &none);
    ended_here(&skiff, "s.no.id", "LANE01");
    let (_watch, mut events) = skiff.watch(None, 0);
    skiff.settle_carries();
    let failed = |session: &Session| {
        let row = serde_json::to_value(session).expect("a row in JSON");
        easing::id(session) == "s.no.id" && row["returning"]["state"] == "failed"
    };
    tokio::time::timeout(PATIENCE, async {
        loop {
            match events.recv().await.expect("the watch stands") {
                Event::SessionChanged { session } if failed(&session) => break,
                Event::SessionsChanged { sessions } if sessions.iter().any(&failed) => break,
                _ => {}
            }
        }
    })
    .await
    .expect("the watch is told its return failed");
}

// An end of a link runs apart from the node and reads no row, so it
// had nothing to say beside a presence of its session's return. The
// node answers it by session, as its row says it and no more: its
// own sentence is for a hand on its machine, and stays there. A
// session whose row says nothing of a return, and one it holds no
// row of, are left out.
#[tokio::test]
async fn a_node_asked_of_its_sessions_says_each_ones_return_without_its_own_sentence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    let procs = dir.path().join("proc");
    fs::create_dir_all(&procs).expect("the kernel's folder");
    let meminfo = "MemTotal:       1000000 kB\nMemAvailable:   199999 kB\n";
    fs::write(procs.join("meminfo"), meminfo).expect("what the kernel says of memory");
    skiff.processes = Arc::new(Processes::Folder(procs));
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-waits", "LANE01"), &none);
    ended_here(&skiff, "s-waits", "LANE01");
    ended_here(&skiff, "s-other", "LANE02");
    skiff.settle_carries();
    let mut says = tokio::time::timeout(PATIENCE, async {
        loop {
            let says = returning(&skiff, "s-waits", "waits").await;
            if says["said"].is_string() {
                break says;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its row says the node's own sentence");

    let asks = json!({"Returns": ["s-waits", "s-other", "s-unheard-of"]});
    let asks: Request = serde_json::from_value(asks).expect("an ask this node reads");
    let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
    says.as_object_mut().expect("an object").remove("said");
    assert_eq!(
        told,
        json!({"Ok": {"Returns": {"s-waits": {"returning": says}}}}),
        "its return as its row says it, the node's own sentence left out"
    );

    let many: Vec<String> = (0..=1024).map(|n| format!("s-{n}")).collect();
    let asks: Request =
        serde_json::from_value(json!({"Returns": many})).expect("an ask this node reads");
    let told = skiff
        .answer(asks)
        .expect_err("more than it answers in one ask");
    assert!(told.contains("1024"), "{told}");
}
