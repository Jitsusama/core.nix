//! Whether this boot's first look at the sessions the boot before
//! it ended is over, as this machine's own record says it.
//!
//! A shell that brings its person's sessions back begins the ones
//! its node won't. A session its node keeps no line of says
//! nothing of a return, so on 11 December 2026 such a shell could
//! not tell one its node would never begin from one the node had
//! not read yet. These hold the node to saying on its machine's
//! own record when its first look of this boot is over: not
//! before, once every row says its return, and at once where a
//! node started again in the same boot finds it kept.

use super::begins_again::{asked, begun, booted, left_by_a_boot};
use super::*;

/// What skiff's own record, as the daemon interface holds it, says
/// of this boot's first look.
fn over(skiff: &Shared<Memory>) -> Value {
    let key = format!("machine:{}", skiff.machine);
    if !skiff.machine_records().contains_key(&key) {
        // Measured once, as a node is by its first minute.
        skiff.keep_measured(&skiff.measure());
    }
    let machines = skiff.machine_records();
    let own = machines.get(&key);
    let own = own.unwrap_or_else(|| panic!("its own record among {:?}", machines.keys()));
    own["first_look_over"].clone()
}

/// Waits until skiff's own record says its first look is over.
async fn is_over(skiff: &Shared<Memory>) {
    tokio::time::timeout(PATIENCE, async {
        while over(skiff) != json!(true) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("its record says its first look is over");
}

/// What the row skiff holds of `session` says of its return.
fn returns(skiff: &Shared<Memory>, session: &str) -> Value {
    let sessions = skiff.lock().state.sessions();
    let one = sessions.iter().find(|one| easing::id(one) == session);
    let one = serde_json::to_value(one.expect("its row")).expect("a row in JSON");
    one["returning"].clone()
}

// The mark that a boot's first look is over lies beside the lines
// of the node's holds, under a name no hold's line has. A build
// from before the mark reads that folder too, as where the
// person's machine goes back to one: it reads the mark as no line,
// tells of it nothing, and begins the one session a line is kept
// of.
#[tokio::test]
async fn a_mark_beside_the_kept_lines_is_read_as_no_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "m1", ("s-one", "LANE01"), &none);
    let kept = dir.path().join("comes-back");
    fs::write(kept.join("first-look"), "an-earlier-boot\n").expect("a mark");
    fs::write(kept.join(".first-look.new"), "half").expect("a mark half written");
    let asks: Request = serde_json::from_value(json!("HoldsKept")).expect("an ask");
    let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
    let told = told["Ok"]["HoldsKept"].as_array().expect("a list").clone();
    assert_eq!(told.len(), 1, "one line is told, and no mark: {told:?}");
    assert_eq!(told[0]["session"], "s-one", "{told:?}");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "m1").await;
    assert_eq!(given_after(&given[0], "--session"), "s-one", "{given:?}");
    assert!(
        kept.join("first-look").exists(),
        "and the mark is left there"
    );
}

// The record says the first look is not over before the node has
// looked, and while its look still waits on the session it began;
// and that it is over once the look ends, with the row of that
// session saying its return and the watches of the machines told.
#[tokio::test]
async fn the_machine_says_its_first_look_is_over_once_it_ends_and_not_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "f1", ("s-one", "LANE01"), &none);
    assert_eq!(over(&skiff), json!(false), "not over before any look");
    skiff.settle_carries();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(over(&skiff), json!(false), "nor while the look waits");
    let told = skiff.said.machines.subscribe();
    let (_given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "f1").await;
    is_over(&skiff).await;
    assert_eq!(
        returns(&skiff, "s-one")["state"],
        "asked",
        "its row says it"
    );
    assert!(
        told.has_changed().expect("the node stands"),
        "and the watches of the machines are told"
    );
}

// A node started to begin none looks at nothing: it says its first
// look is over once each row says its session's return, so a shell
// reads from the rows which sessions are its own to begin.
#[tokio::test]
async fn a_node_that_begins_none_says_its_first_look_over_once_its_rows_say_each_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "n1", ("s-one", "LANE01"), &none);
    assert_eq!(over(&skiff), json!(false), "not over before any look");
    skiff.settle_carries();
    is_over(&skiff).await;
    assert_eq!(
        returns(&skiff, "s-one")["state"],
        "waits",
        "its row says it"
    );
}

// A node started again in the same boot says it without waiting its
// own first look out: the node before it kept this boot's id beside
// the lines. The one started again says it while its own look still
// waits on a session it began.
#[tokio::test]
async fn a_node_started_again_in_the_same_boot_says_it_before_its_own_look_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let none = json!({"ran": "none"});
    {
        let first = booted(dir.path());
        left_by_a_boot(&first, dir.path(), "a1", ("s-one", "LANE01"), &none);
        assert_eq!(over(&first), json!(false), "not over before any look");
        first.settle_carries();
        let (_given, _let_go) = begun(dir.path(), 1).await;
        asked(dir.path(), "a1").await;
        is_over(&first).await;
    }
    let kept = fs::read_to_string(dir.path().join("comes-back").join("first-look"));
    let boot = store::folders::boot_id().expect("this boot's id");
    assert_eq!(
        kept.expect("the mark is kept").trim(),
        boot,
        "this boot's id"
    );

    let again = booted(dir.path());
    left_by_a_boot(&again, dir.path(), "a2", ("s-two", "LANE02"), &none);
    assert_eq!(over(&again), json!(false), "not before its rows say it");
    again.settle_carries();
    is_over(&again).await;
    let (_given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "a2").await;
}

// A mark an earlier boot left says nothing of this one: the node
// says its first look is over only once its own ends.
#[tokio::test]
async fn a_mark_an_earlier_boot_left_ends_no_first_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "e1", ("s-one", "LANE01"), &none);
    let kept = dir.path().join("comes-back").join("first-look");
    fs::write(&kept, "an-earlier-boot\n").expect("a mark");
    skiff.settle_carries();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(over(&skiff), json!(false), "not while its own look waits");
    let (_given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "e1").await;
    is_over(&skiff).await;
    let boot = store::folders::boot_id().expect("this boot's id");
    let kept = fs::read_to_string(kept).expect("the mark");
    assert_eq!(kept.trim(), boot, "and the mark names this boot now");
}

// The mark is written under another name and renamed. Where it
// can't be written, as where that name is taken by a folder, the
// node says so once in its log and its first look is over all the
// same: only a node started again in this boot waits its own out.
#[tokio::test]
async fn a_mark_that_cant_be_kept_is_said_and_the_first_look_is_over_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "u1", ("s-one", "LANE01"), &none);
    let kept = dir.path().join("comes-back");
    fs::create_dir(kept.join(".first-look.new")).expect("a folder where the mark is written");
    skiff.settle_carries();
    is_over(&skiff).await;
    let said = crate::lines::said();
    let told = |line: &&String| line.contains("is over can't be kept in");
    assert_eq!(
        said.iter().filter(told).count(),
        1,
        "the log says once that it can't be kept: {said:?}"
    );
    assert!(!kept.join("first-look").exists(), "and no mark is kept");
}

// A mark half written, as where a node was stopped between its
// write and its rename, is no mark: a node started again in the
// same boot waits its own first look out, and then writes the mark
// over what was left.
#[tokio::test]
async fn a_mark_half_written_ends_no_first_look_and_is_written_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "h1", ("s-one", "LANE01"), &none);
    let boot = store::folders::boot_id().expect("this boot's id");
    let kept = dir.path().join("comes-back");
    fs::write(kept.join(".first-look.new"), format!("{boot}\n")).expect("half a mark");
    assert_eq!(over(&skiff), json!(false), "not over by half a mark");
    skiff.settle_carries();
    is_over(&skiff).await;
    let mark = fs::read_to_string(kept.join("first-look")).expect("the mark is kept");
    assert_eq!(mark.trim(), boot, "this boot's id");
    assert!(
        !kept.join(".first-look.new").exists(),
        "and nothing is left under the name it was written by"
    );
}

// The word waits on a judgement of the sessions, so the rows say
// each return before it turns. A node that never judged its
// sessions holds no row at all: where it is started to begin none,
// its first look's minute asks that judgement, and once the record
// says the look is over the row of a session a line is kept of is
// there and says it waits. A node that said the word without that
// judgement would say it over rows that say nothing.
#[tokio::test]
async fn the_first_look_is_over_only_once_the_rows_were_judged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("comes-back");
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    let line = json!({"id": "j1", "boot": "an-earlier-boot", "since": "2026-12-09T05:00:00Z",
                      "folder": dir.path().join("harbour"), "cwd": dir.path().join("harbour"),
                      "session": "s-one", "address": "LANE01", "ran": "none"});
    fs::write(folder.join("j1.json"), line.to_string()).expect("its line");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    assert!(
        skiff.lock().state.sessions().is_empty(),
        "no session is judged before its node first looks"
    );
    skiff.settle_carries();
    is_over(&skiff).await;
    assert_eq!(
        returns(&skiff, "s-one")["state"],
        "waits",
        "its row is there and says it by the time the look is over"
    );
}
