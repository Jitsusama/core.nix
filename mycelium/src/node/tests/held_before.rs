//! The holds a session stood in before the one it stands in now,
//! as its row says them.
//!
//! On 10 December 2026 the person's laptop booted, and the buffers
//! he kept open on another machine could not be opened again: each
//! named the hold its session stood in before the boot, and once
//! the session stood in a new hold nothing said which. These hold
//! the node to keeping what each old hold held, beside the lines,
//! before it takes a line away, and to saying those holds on the
//! session's row for as long as it stands in one here: after the
//! node's own begin, after a hand's, and from a node made anew.

use super::begins_again::{asked, begun, booted, judged, left_by_a_boot, line};
use super::*;

// And a starter's end asked by a hold its lane stood in before.
mod ended_by;

/// Has skiff's store hold `session` as one that ended here just
/// now, by the presence its pi last wrote.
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
    one.map_or(Value::Null, |one| {
        serde_json::to_value(one).expect("a row in JSON")
    })
}

/// Has `session` stand on skiff in the hold `id` that lies in
/// `dir`, as its pi does once it has read its log: the hold's
/// record names the resume a real holder was asked, which the
/// stand-in's doesn't, and the session's presence names the hold.
/// The node judges it then as it judges for itself, one judgement
/// at a time, since a look's own may still run.
async fn stands_in(skiff: &Shared<Memory>, dir: &Path, (session, address): (&str, &str), id: &str) {
    let file = dir.join("held").join(format!("{id}.json"));
    let mut record: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    record["command"] = json!(["pi", "--session", session]);
    fs::write(&file, record.to_string()).expect("its record");
    let wake = dir.join("held").join(format!("{id}.wake"));
    let here = json!({"session": session, "addresses": [address], "groups": [],
                      "busy": false, "state": "listening", "owner": {"pid": record["pid"]},
                      "at": jiff::Timestamp::now().to_string(), "wake": wake});
    skiff.store.start_here(session, here, true);
    judged(skiff).await;
}

/// Waits until the row of `session` says it stood before in the
/// holds `ids`, and answers the row.
async fn stood_in(skiff: &Shared<Memory>, session: &str, ids: &[&str]) -> Value {
    tokio::time::timeout(PATIENCE, async {
        loop {
            judged(skiff).await;
            let says = row(skiff, session);
            if says["held_before"] == json!(ids) {
                break says;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("its row says {ids:?}: {}", row(skiff, session)))
}

/// What `dir` keeps of the hold `id` as one a session stood in.
fn back(dir: &Path, id: &str) -> PathBuf {
    dir.join("comes-back").join(format!("{id}.back"))
}

/// Lays in `dir` that the hold `id` held `session`, as a node kept
/// it `hours` ago, the file written eleven minutes ago where `old`.
fn kept_back(dir: &Path, id: &str, session: &str, hours: i64, old: bool) {
    let when = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(hours);
    let said = json!({"session": session, "when": when.to_string()});
    fs::write(back(dir, id), said.to_string()).expect("what a node kept");
    if old {
        aged(&back(dir, id));
    }
}

/// Has `file` read as written eleven minutes ago.
fn aged(file: &Path) {
    let ago = std::time::SystemTime::now() - Duration::from_secs(11 * 60);
    let open = fs::File::options().write(true).open(file);
    open.and_then(|open| open.set_modified(ago))
        .expect("a file aged");
}

// The node begins a session again, it stands in its new hold, and
// the minute's look takes the old line away. What the old hold
// held is kept beside the lines by then, and the row says it. A
// node made anew over the same folders says it too, from its first
// judgement, and its first look, which has judged no session yet,
// takes nothing away.
#[tokio::test]
async fn a_session_come_back_says_the_hold_a_boot_ended_it_in_as_a_node_made_anew_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-back", "BACK01"), &none);
    ended_here(&skiff, "s-back", "BACK01");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    // The look keeps that it asked once its holder has answered.
    // A look that took the line away before then would have the
    // ask, kept after it, lay the line and its row's word again.
    asked(dir.path(), "a1").await;
    let new = given_after(&given[0], "--id").to_owned();
    stands_in(&skiff, dir.path(), ("s-back", "BACK01"), &new).await;
    tokio::time::timeout(PATIENCE, async {
        while line(dir.path(), "a1").is_some() {
            judged(&skiff).await;
            skiff.tell_idle();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the minute's look takes the old line away");
    assert!(
        back(dir.path(), "a1").exists(),
        "what the old hold held is kept beside the lines"
    );
    let says = stood_in(&skiff, "s-back", &["a1"]).await;
    assert_eq!(
        says["held"],
        json!(new),
        "beside the hold it stands in: {says}"
    );
    assert!(
        says["returning"].is_null(),
        "its return said no more: {says}"
    );

    let anew = booted(dir.path());
    anew.keep_holds(&[], jiff::Timestamp::now());
    assert!(
        back(dir.path(), "a1").exists(),
        "a look that has judged no session takes nothing away"
    );
    stands_in(&anew, dir.path(), ("s-back", "BACK01"), &new).await;
    let says = stood_in(&anew, "s-back", &["a1"]).await;
    assert_eq!(says["held"], json!(new), "from a node made anew: {says}");
}

// A hand, or a person's shell, begins the session before the
// node's look judges its line: the look then lets the line go, as
// a hold here resumes the session already. That road keeps what
// the old hold held too, before the line goes, and the row says it
// once the session stands in the hold.
#[tokio::test]
async fn a_session_a_hand_began_before_the_look_says_the_hold_a_boot_ended_it_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-hand", "HAND01"), &none);
    ended_here(&skiff, "s-hand", "HAND01");
    let (holder, program) = holds_for_real(&dir.path().join("held"), "h7");
    let _let_go = LetGo(vec![holder, program]);
    let file = dir.path().join("held").join("h7.json");
    let mut record: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    record["command"] = json!(["pi", "--session", "s-hand"]);
    fs::write(&file, record.to_string()).expect("its record");
    skiff.settle_carries();
    tokio::time::timeout(PATIENCE, async {
        while line(dir.path(), "w1").is_some() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the look lets the old line go");
    assert!(
        back(dir.path(), "w1").exists(),
        "what the old hold held is kept as its line is let go"
    );
    stands_in(&skiff, dir.path(), ("s-hand", "HAND01"), "h7").await;
    let says = stood_in(&skiff, "s-hand", &["w1"]).await;
    assert_eq!(
        says["held"],
        json!("h7"),
        "beside the hold it stands in: {says}"
    );
}

// A row says at most eight holds, the newest first. What is kept
// of a ninth, of a hold whose session has neither a line nor a
// hold here, and of one that reads as nothing, is taken away by the
// look once it was written ten minutes ago, and one written since
// is left. When the session's hold and its line are gone, so is
// what was kept of every hold it stood in.
#[tokio::test]
async fn the_holds_a_session_stood_in_are_eight_at_most_and_go_once_it_has_none_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "q1", ("s-other", "OTHR01"), &none);
    let (holder, program) = holds_for_real(&dir.path().join("held"), "m7");
    let let_go = LetGo(vec![holder, program]);
    ended_here(&skiff, "s-many", "MANY01");
    stands_in(&skiff, dir.path(), ("s-many", "MANY01"), "m7").await;
    let olds = ["o1", "o2", "o3", "o4", "o5", "o6", "o7", "o8", "o9"];
    for (hours, id) in (1..).zip(olds) {
        kept_back(dir.path(), id, "s-many", hours, true);
    }
    kept_back(dir.path(), "x1", "s-gone", 1, true);
    kept_back(dir.path(), "y1", "s-gone", 1, false);
    fs::write(back(dir.path(), "z1"), "no such thing").expect("a file that reads as nothing");
    aged(&back(dir.path(), "z1"));

    skiff.read_sessions();
    skiff.tell_idle();
    for gone in ["o9", "x1", "z1"] {
        assert!(!back(dir.path(), gone).exists(), "{gone} is taken away");
    }
    for stays in ["o1", "o8", "y1"] {
        assert!(back(dir.path(), stays).exists(), "{stays} is left");
    }
    let says = stood_in(&skiff, "s-many", &olds[..8]).await;
    assert_eq!(
        says["held"],
        json!("m7"),
        "the eight newest, newest first: {says}"
    );

    drop(let_go);
    for ending in ["json", "sock"] {
        let _ = fs::remove_file(dir.path().join("held").join(format!("m7.{ending}")));
    }
    let _ = fs::remove_file(dir.path().join("comes-back").join("m7.json"));
    skiff.read_sessions();
    skiff.tell_idle();
    for gone in ["o1", "o8"] {
        assert!(
            !back(dir.path(), gone).exists(),
            "{gone} goes once its session has neither a line nor a hold here"
        );
    }
}

/// Has what `dir` keeps of the hold `id`, or its line, be one that
/// another account could have written: its group and every other
/// may write it.
fn open_to_all(file: &Path) {
    fs::set_permissions(file, fs::Permissions::from_mode(0o666)).expect("its bits");
}

// What is kept of a hold is the node's own word of the session that
// stood in it. A file laid ahead of the node for a hold that still
// lives, naming another session, would decide where that hold's id
// leads after a boot: the node's word is laid over it, the log says
// so once, and the row of the session that did stand in it says the
// hold.
#[tokio::test]
async fn a_word_laid_ahead_for_a_hold_is_overlaid_by_the_nodes_own_and_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-hand", "HAND01"), &none);
    ended_here(&skiff, "s-hand", "HAND01");
    kept_back(dir.path(), "w1", "s-other", 1, false);
    let (holder, program) = holds_for_real(&dir.path().join("held"), "h7");
    let _let_go = LetGo(vec![holder, program]);
    let before = crate::lines::said().len();
    stands_in(&skiff, dir.path(), ("s-hand", "HAND01"), "h7").await;
    tokio::time::timeout(PATIENCE, async {
        while line(dir.path(), "w1").is_some() {
            skiff.read_sessions();
            skiff.tell_idle();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the minute's look takes the old line away");
    let kept: Value = serde_json::from_slice(&fs::read(back(dir.path(), "w1")).expect("kept"))
        .expect("what is kept of the hold");
    assert_eq!(
        kept["session"], "s-hand",
        "the node's own word stands over what was laid ahead: {kept}"
    );
    stood_in(&skiff, "s-hand", &["w1"]).await;
    skiff.tell_idle();
    let said = crate::lines::said()[before..].join("\n");
    let over = "what was kept of the hold w1 named s-other as the session that stood in it";
    assert_eq!(said.matches(over).count(), 1, "said once: {said}");
}

// What is kept of a hold is believed only where no account but the
// node's could have written it: one its group or any other may
// write says nothing on a row, and is believed again once it is
// the node's alone.
#[tokio::test]
async fn what_is_kept_of_a_hold_is_believed_only_where_it_is_the_nodes_alone_to_write() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "q1", ("s-other", "OTHR01"), &none);
    let (holder, program) = holds_for_real(&dir.path().join("held"), "m7");
    let _let_go = LetGo(vec![holder, program]);
    ended_here(&skiff, "s-here", "HERE01");
    stands_in(&skiff, dir.path(), ("s-here", "HERE01"), "m7").await;
    kept_back(dir.path(), "o1", "s-here", 1, false);
    open_to_all(&back(dir.path(), "o1"));
    skiff.tell_idle();
    skiff.read_sessions();
    let says = row(&skiff, "s-here");
    assert!(
        says["held"] == "m7" && says["held_before"].is_null(),
        "a word another account could have written is not believed: {says}"
    );
    fs::set_permissions(back(dir.path(), "o1"), fs::Permissions::from_mode(0o600))
        .expect("its bits");
    skiff.tell_idle();
    stood_in(&skiff, "s-here", &["o1"]).await;
}

// A line another account could have written says nothing the node
// keeps as its own: when the look lets it go, nothing is kept of
// its hold, and the log says once why.
#[tokio::test]
async fn a_line_another_account_could_have_written_has_nothing_kept_of_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-hand", "HAND01"), &none);
    ended_here(&skiff, "s-hand", "HAND01");
    open_to_all(&dir.path().join("comes-back").join("w1.json"));
    let (holder, program) = holds_for_real(&dir.path().join("held"), "h7");
    let _let_go = LetGo(vec![holder, program]);
    let file = dir.path().join("held").join("h7.json");
    let mut record: Value =
        serde_json::from_slice(&fs::read(&file).expect("its record")).expect("a record");
    record["command"] = json!(["pi", "--session", "s-hand"]);
    fs::write(&file, record.to_string()).expect("its record");
    let before = crate::lines::said().len();
    skiff.settle_carries();
    tokio::time::timeout(PATIENCE, async {
        while line(dir.path(), "w1").is_some() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the look lets the old line go");
    assert!(
        !back(dir.path(), "w1").exists(),
        "nothing is kept of a hold whose line was not the node's alone to write"
    );
    let said = crate::lines::said()[before..].join("\n");
    let unkept = "the line kept of the hold w1 isn't this node's account's alone to write";
    assert_eq!(said.matches(unkept).count(), 1, "said once: {said}");
}

// A session on another machine stands in no hold here and this node
// keeps no line of it, so the judgement laid nothing over what its
// row said of the holds it stood in and of its return, whatever its
// link had carried. A window at home that kept an agents' machine's old
// hold found no row to be led on by.
#[tokio::test]
async fn a_session_on_another_machine_says_what_its_link_carried_of_its_holds_and_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let returning = json!({"state": "asked", "was": "57fceab9", "hold": "70a191a8"});
    let says = |session: &str, address: &str| {
        json!({"session": session, "addresses": [address], "groups": [],
               "at": jiff::Timestamp::now().to_string(), "heldAs": "70a191a8",
               "heldBeforeAs": ["57fceab9"], "returningAs": returning})
    };
    skiff
        .store
        .start_elsewhere("s-far", "tern", says("s-far", "FAR001"));
    for judged in ["first", "again, as it stood"] {
        skiff.read_sessions();
        let row = row(&skiff, "s-far");
        assert_eq!(
            (&row["held_before"], &row["returning"]),
            (&json!(["57fceab9"]), &returning),
            "judged {judged}: {row}"
        );
    }

    // The same words in the presence of one of skiff's own are no
    // machine's word of it: its node says both itself, from its lines.
    skiff
        .store
        .start_here("s-own", says("s-own", "OWN001"), true);
    skiff.read_sessions();
    let row = row(&skiff, "s-own");
    assert_eq!(
        (row.get("held_before"), row.get("returning")),
        (None, None),
        "{row}"
    );
}

// And of the holds a session stood in before: an end of a link asks
// its node by session, and is answered what the session's row says.
#[tokio::test]
async fn a_node_asked_of_a_session_come_back_says_the_holds_it_stood_in_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "a1", ("s-back", "BACK01"), &none);
    ended_here(&skiff, "s-back", "BACK01");
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    // As above: the ask is kept before any look takes the line.
    asked(dir.path(), "a1").await;
    let new = given_after(&given[0], "--id").to_owned();
    stands_in(&skiff, dir.path(), ("s-back", "BACK01"), &new).await;
    tokio::time::timeout(PATIENCE, async {
        while line(dir.path(), "a1").is_some() {
            judged(&skiff).await;
            skiff.tell_idle();
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the minute's look takes the old line away");
    let says = stood_in(&skiff, "s-back", &["a1"]).await;
    assert!(says["returning"].is_null(), "its return said no more");

    let asks = json!({"Returns": ["s-back"]});
    let asks: Request = serde_json::from_value(asks).expect("an ask this node reads");
    let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
    assert_eq!(
        told,
        json!({"Ok": {"Returns": {"s-back": {"held_before": ["a1"]}}}}),
        "as its row says them"
    );
}
