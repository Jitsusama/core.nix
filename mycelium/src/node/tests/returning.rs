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

use super::begins_again::{asked, begun, booted, judged, left_by_a_boot};
use super::*;
use crate::carry::ordered;

/// Lays in `dir` the line an earlier boot left of the hold `id`,
/// which held `session`, before any node reads it there.
pub(super) fn kept_before(dir: &Path, id: &str, session: &str) {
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
pub(super) fn ended_here(skiff: &Shared<Memory>, session: &str, address: &str) {
    let ended = json!({"session": session, "addresses": [address], "groups": [],
                       "busy": false, "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_here(session, ended, false);
    skiff.read_sessions();
}

/// The row skiff's node holds of `session`, as one that lists its
/// sessions reads it.
pub(super) fn row(skiff: &Shared<Memory>, session: &str) -> Value {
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
            judged(&skiff).await;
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
    judged(&skiff).await;
    skiff.tell_idle();
    tokio::time::timeout(PATIENCE, async {
        while !row(&skiff, "s-back")["returning"].is_null() {
            judged(&skiff).await;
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
    for stays in ["said", "begins", "cause", "ran"] {
        says.as_object_mut().expect("an object").remove(stays);
    }
    assert_eq!(
        told,
        json!({"Ok": {"Returns": {"s-waits": {"returning": says}}}}),
        "its return as its row says it, without the node's own sentence or who begins it"
    );

    let many: Vec<String> = (0..=1024).map(|n| format!("s-{n}")).collect();
    let asks: Request =
        serde_json::from_value(json!({"Returns": many})).expect("an ask this node reads");
    let told = skiff
        .answer(asks)
        .expect_err("more than it answers in one ask");
    assert!(told.contains("1024"), "{told}");
}

// A refusal that says only what is wrong leaves its reader to find
// what works (the person, 11 December 2026: «we need this entire
// system to be way less fragile»). More sessions than one ask names
// were refused by the two counts alone. The refusal ends by the ask
// that works, as it is sent.
#[tokio::test]
async fn more_sessions_than_one_ask_names_are_refused_by_the_ask_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let many: Vec<String> = (0..=1024).map(|n| format!("s-{n}")).collect();
    let asks: Request =
        serde_json::from_value(json!({"Returns": many})).expect("an ask this node reads");
    let told = skiff
        .answer(asks)
        .expect_err("more than it answers in one ask");
    assert!(
        told.starts_with("1025 sessions were asked of, and one ask names 1024 at most: "),
        "it says both counts, as before: {told}"
    );
    assert!(
        told.ends_with(r#"each as `{"Returns": ["SESSION"]}`"#),
        "and ends by the ask that works: {told}"
    );
}

// A row that says a return failed said why and not who brings the
// session back, where the row beside it of a session two lines keep
// ends by that. Its why ends the same way: a hand begins it.
#[tokio::test]
async fn a_session_refused_for_good_says_in_its_why_that_a_hand_begins_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "f1", ("s.no.id", "LANE01"), &none);
    ended_here(&skiff, "s.no.id", "LANE01");
    skiff.settle_carries();
    asked(dir.path(), "f1").await;
    let says = returning(&skiff, "s.no.id", "failed").await;
    let why = says["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("it isn't asked again until this machine restarts"),
        "its why says it isn't asked again, as before: {says}"
    );
    assert!(
        why.ends_with(": a hand begins it"),
        "its why ends by who brings it back: {says}"
    );
    assert!(reads_cold(&says["why"], "f1"), "and reads cold: {says}");
}

// On 11 December 2026 a shell that brings its person's sessions back
// could not tell, of a session a boot ended, whether its node would
// begin it: it waited 75 seconds on a node that gave no answer,
// began the session by a holder of its own, and the node, awake,
// began it a second time. So the row says who begins it. One its
// node asks by itself at a look says `node`, from the first
// judgement.
#[tokio::test]
async fn a_session_its_node_begins_by_itself_says_so_on_its_row() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_before(dir.path(), "w1", "s-waits");
    let skiff = booted(dir.path());
    ended_here(&skiff, "s-waits", "LANE01");
    let says = row(&skiff, "s-waits")["returning"].clone();
    assert!(
        says["state"] == "waits" && says["begins"] == "node" && says["cause"].is_null(),
        "its node begins it, and no cause is said: {says}"
    );
}

// One refused for good is begun by no look, so its row says a hand
// begins it, and that the refusal is the cause.
#[tokio::test]
async fn a_session_refused_for_good_says_a_hand_begins_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "f1", ("s.no.id", "LANE01"), &none);
    ended_here(&skiff, "s.no.id", "LANE01");
    skiff.settle_carries();
    asked(dir.path(), "f1").await;
    let says = returning(&skiff, "s.no.id", "failed").await;
    assert!(
        says["begins"] == "hand" && says["cause"] == "refused",
        "a hand begins it, since it was refused for good: {says}"
    );
}

// A node started to begin none says of each session that a hand
// begins it, with that word as the cause. Once a hold here resumes
// one, as where a shell began it, its row names that hold while it
// still waits, so a reader joins it and begins nothing.
#[tokio::test]
async fn a_node_that_begins_none_says_a_hand_begins_each_and_the_hold_that_resumes_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-waits", "LANE01"), &none);
    ended_here(&skiff, "s-waits", "LANE01");
    let says = row(&skiff, "s-waits")["returning"].clone();
    assert!(
        says["state"] == "waits" && says["begins"] == "hand" && says["cause"] == "begins-none",
        "a hand begins it, since its node begins none: {says}"
    );
    assert!(says["hold"].is_null(), "and no hold resumes it yet: {says}");
    let resumes = json!({"command": ["pi", "--session", "s-waits"]});
    comes_back::holds(dir.path(), "h2", &resumes);
    skiff.read_sessions();
    let says = row(&skiff, "s-waits")["returning"].clone();
    assert!(
        says["state"] == "waits" && says["hold"] == "h2" && says["was"] == "w1",
        "it names the hold that resumes it now: {says}"
    );
}

// A session that ran in a fence is begun in that fence or not at
// all. Where this machine's own launcher runs no command in it, no
// look of its node begins the session and no wait mends it, so its
// row says a hand begins it and that the fence is the cause, before
// any ask; one that ran in no fence is still its node's to begin.
// The word follows what the machine declares at each judgement:
// once it declares that fence's launcher again, its node begins the
// session.
#[tokio::test]
async fn a_fenced_session_where_no_launcher_runs_its_fence_says_a_hand_begins_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    kept_before(dir.path(), "w2", "s-plain");
    let skiff = booted(dir.path());
    let declared = fs::read(&skiff.declared).expect("what this machine declares");
    fs::remove_file(&skiff.declared).expect("it declares nothing now");
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-fenced", "LANE02"), &json!({}));
    let says = row(&skiff, "s-fenced")["returning"].clone();
    assert!(
        says["state"] == "waits" && says["begins"] == "hand" && says["cause"] == "fence",
        "a hand begins it, since nothing here runs its fence: {says}"
    );
    let says = row(&skiff, "s-plain")["returning"].clone();
    assert!(
        says["begins"] == "node" && says["cause"].is_null(),
        "one that ran in no fence is its node's to begin: {says}"
    );
    fs::write(&skiff.declared, declared).expect("it declares its launchers again");
    skiff.read_sessions();
    let says = row(&skiff, "s-fenced")["returning"].clone();
    assert!(
        says["begins"] == "node" && says["cause"].is_null(),
        "its node begins it once its fence runs here: {says}"
    );
}

// `holds kept` says the same of each session a boot ended, for a
// shell that asks it and a hand that reads it: who begins it, the
// cause where that is a hand, and the hold that resumes one that
// still waits.
#[tokio::test]
async fn each_hold_a_boot_ended_is_told_with_who_begins_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    fs::remove_file(&skiff.declared).expect("it declares nothing now");
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "k1", ("s-plain", "LANE01"), &none);
    left_by_a_boot(&skiff, dir.path(), "k2", ("s-fenced", "LANE02"), &json!({}));
    let resumes = json!({"command": ["pi", "--session", "s-plain"]});
    comes_back::holds(dir.path(), "h3", &resumes);
    let asks: Request = serde_json::from_value(json!("HoldsKept")).expect("an ask");
    let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
    let told = told["Ok"]["HoldsKept"].as_array().expect("a list").clone();
    let of = |session: &str| {
        let one = told.iter().find(|one| one["session"] == session);
        one.unwrap_or_else(|| panic!("{session} among {told:?}"))
            .clone()
    };
    let plain = of("s-plain");
    assert!(
        plain["state"] == "waits" && plain["begins"] == "node" && plain["cause"].is_null(),
        "its node begins the one that ran in no fence: {plain}"
    );
    assert_eq!(plain["hold"], "h3", "and the hold that resumes it: {plain}");
    let fenced = of("s-fenced");
    assert!(
        fenced["begins"] == "hand" && fenced["cause"] == "fence" && fenced["hold"].is_null(),
        "a hand begins the fenced one, since nothing here runs its fence: {fenced}"
    );
}

// A later build may say a word of who begins a session, or why,
// that this one can't read. It costs a reader that word and not
// the return: the row still says how the return stands.
#[test]
fn a_word_of_who_begins_a_session_that_cant_be_read_is_read_as_none() {
    let said = json!({"state": "waits", "was": "w1", "begins": "later", "cause": 7});
    let read: record::Returning =
        serde_json::from_value(said).expect("a return is read all the same");
    assert_eq!(
        serde_json::to_value(read).expect("a return in JSON"),
        json!({"state": "waits", "was": "w1"}),
        "each word it can't read is none, and the rest stands"
    );
}

// Where more than one cause holds, the fence is said first: a wait
// mends neither, but only the fence says that no hand may begin
// the session outside it. So a fenced session on a node started to
// begin none, where nothing runs its fence, says the fence.
#[tokio::test]
async fn a_fenced_session_on_a_node_that_begins_none_says_the_fence_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    fs::remove_file(&skiff.declared).expect("it declares nothing now");
    left_by_a_boot(&skiff, dir.path(), "w1", ("s-fenced", "LANE01"), &json!({}));
    let says = row(&skiff, "s-fenced")["returning"].clone();
    assert!(
        says["state"] == "waits" && says["begins"] == "hand" && says["cause"] == "fence",
        "the fence is its cause, though its node begins none: {says}"
    );
}

/// Lays in `dir`, before any node reads it there, the line an
/// earlier boot left of the hold `id`, which held `session`, saying
/// of the fence it ran in what `ran` says, or nothing where that is
/// null.
pub(super) fn kept_ran(dir: &Path, id: &str, session: &str, ran: &Value) {
    kept_before(dir, id, session);
    let file = dir.join("comes-back").join(format!("{id}.json"));
    let mut line: Value =
        serde_json::from_slice(&fs::read(&file).expect("its line")).expect("a line in JSON");
    let fields = line.as_object_mut().expect("an object");
    if ran.is_null() {
        fields.remove("ran");
    } else {
        fields.insert("ran".to_owned(), ran.clone());
    }
    fs::write(file, line.to_string()).expect("its line");
}

// A hand that begins a session its node won't must begin it in no
// looser fence than it ran in, and on 11 December 2026 a row said
// that fence only where it was the cause: on a node started to
// begin none every row read alike, fenced or not. So a row that
// says who begins its session says the fence it ran in beside it,
// as its line keeps it, and strict where the line says none, as
// the node itself would begin it.
#[tokio::test]
async fn a_row_that_says_who_begins_its_session_says_the_fence_it_ran_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lines = [
        ("r1", "s-plain", json!("none")),
        ("r2", "s-fenced", json!("fence")),
        ("r3", "s-strict", json!("strict")),
        ("r4", "s-unsaid", Value::Null),
    ];
    for (id, session, ran) in &lines {
        kept_ran(dir.path(), id, session, ran);
    }
    let mut skiff = booted(dir.path());
    skiff.after_boot = AfterBoot::BeginsNone;
    skiff.read_sessions();
    for (session, ran) in [
        ("s-plain", "none"),
        ("s-fenced", "fence"),
        ("s-strict", "strict"),
        ("s-unsaid", "strict"),
    ] {
        let says = row(&skiff, session)["returning"].clone();
        assert_eq!(says["ran"], ran, "the fence {session} ran in: {says}");
        assert_eq!(says["begins"], "hand", "beside who begins it: {says}");
    }
}

// One let go is begun by nothing, so its row says no fence, as it
// says no word of who begins it.
#[tokio::test]
async fn a_session_let_go_says_no_fence_it_ran_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g1", ("s-away", "AWAY01"), &none);
    ended_here(&skiff, "s-away", "AWAY01");
    let says = row(&skiff, "s-away")["returning"].clone();
    assert_eq!(
        says["ran"], "none",
        "while it waits it says its fence: {says}"
    );
    let carry = json!({"at": jiff::Timestamp::now().to_string(), "by": "person",
                       "session": "s-away", "address": "AWAY01",
                       "quest": "QEST-20261115-HARBOR", "from": "skiff", "to": "tern",
                       "why": "it goes to tern", "fence": "none"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    skiff.settle_carries();
    let says = returning(&skiff, "s-away", "let-go").await;
    assert!(
        says["ran"].is_null() && says["begins"].is_null(),
        "one let go says neither: {says}"
    );
}

// `holds kept` says the fence beside who begins each, as the row
// does, for a hand that reads it.
#[tokio::test]
async fn each_hold_a_boot_ended_is_told_with_the_fence_it_ran_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "k1", ("s-plain", "LANE01"), &none);
    left_by_a_boot(&skiff, dir.path(), "k2", ("s-unsaid", "LANE02"), &json!({}));
    let asks: Request = serde_json::from_value(json!("HoldsKept")).expect("an ask");
    let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
    let told = told["Ok"]["HoldsKept"].as_array().expect("a list").clone();
    let of = |session: &str| {
        let one = told.iter().find(|one| one["session"] == session);
        one.unwrap_or_else(|| panic!("{session} among {told:?}"))
            .clone()
    };
    let plain = of("s-plain");
    assert_eq!(
        plain["ran"], "none",
        "the one that ran in no fence: {plain}"
    );
    let unsaid = of("s-unsaid");
    assert_eq!(
        unsaid["ran"], "strict",
        "one whose line says none is told as strictly fenced: {unsaid}"
    );
}

/// What `holds kept` tells of the line of the hold `was`.
fn told_of(skiff: &Shared<Memory>, was: &str) -> Value {
    let asks: Request = serde_json::from_value(json!("HoldsKept")).expect("an ask");
    let told = serde_json::to_value(skiff.answer(asks)).expect("an answer in JSON");
    let told = told["Ok"]["HoldsKept"].as_array().expect("a list").clone();
    let one = told.iter().find(|one| one["was"] == was);
    one.unwrap_or_else(|| panic!("{was} among {told:?}"))
        .clone()
}

// Two lines that each keep one session are that session and one
// that took its name, and no look of their node begins either while
// both stand. Its row said its node begins it all the same, so a
// shell that leaves such a session to its node waited on one
// nothing would bring back. The row says a hand begins it and that
// the two lines are the cause, from the first judgement and before
// any look; `holds kept` says the same of each line. A hold a hand
// begins it in is named on the row, and the look that finds that
// hold lets both lines go.
#[tokio::test]
async fn a_session_two_lines_keep_says_a_hand_begins_it_until_a_hold_resumes_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    // Both lines lie there before the node first reads them, as a
    // boot leaves them.
    kept_before(dir.path(), "g2", "s-twin");
    let none = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "g1", ("s-twin", "LANE01"), &none);
    ended_here(&skiff, "s-twin", "LANE01");
    let says = row(&skiff, "s-twin")["returning"].clone();
    assert_eq!(says["state"], "waits", "it waits, before any look: {says}");
    assert_eq!(says["begins"], "hand", "a hand begins it: {says}");
    assert_eq!(says["cause"], "kept-twice", "two lines keep it: {says}");
    assert_eq!(says["ran"], "none", "with the fence it ran in: {says}");
    let why = says["why"].as_str().unwrap_or_default();
    assert!(
        why.ends_with(": a hand begins it"),
        "its why ends by who brings it back: {says}"
    );
    assert!(reads_cold(&says["why"], "g1"), "and names no hold: {says}");
    for was in ["g1", "g2"] {
        let told = told_of(&skiff, was);
        assert_eq!(told["state"], "waits", "the line of {was} waits: {told}");
        assert_eq!(told["begins"], "hand", "a hand's to begin: {told}");
        assert_eq!(told["cause"], "kept-twice", "since two keep it: {told}");
    }
    let resumes = json!({"command": ["pi", "--session", "s-twin"]});
    comes_back::holds(dir.path(), "h3", &resumes);
    skiff.read_sessions();
    let says = row(&skiff, "s-twin")["returning"].clone();
    assert_eq!(says["hold"], "h3", "the hold a hand began it in: {says}");
    assert_eq!(says["state"], "waits", "named while it still waits: {says}");
    assert_eq!(says["begins"], "hand", "and still a hand's: {says}");
    skiff.settle_carries();
    let says = returning(&skiff, "s-twin", "let-go").await;
    assert_eq!(
        says["begins"],
        Value::Null,
        "let go, nobody begins it: {says}"
    );
    assert_eq!(says["cause"], Value::Null, "so no cause is said: {says}");
    for was in ["g1", "g2"] {
        let line = dir.path().join("comes-back").join(format!("{was}.json"));
        tokio::time::timeout(PATIENCE, async {
            while line.exists() {
                judged(&skiff).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("the line of {was} is taken away"));
    }
}

// Two lines that keep one session may say two fences, and nothing
// tells which hold it stood in, so a hand that begins it by its row
// must begin it in no looser fence than either says. Its row said
// the fence of whichever line was read last, and with the row now
// a hand's to act on that could begin a strictly fenced session in
// none. The row says the strictest, whichever way round the lines
// lie, and `holds kept` still tells each line's own. A fence that
// is neither the loosest nor the strictest is weighed between
// them, and a line that says none counts as strict.
#[tokio::test]
async fn a_session_two_lines_keep_says_the_strictest_fence_either_ran_in() {
    let pairs = [
        (json!("none"), json!("strict"), "strict"),
        (json!("strict"), json!("none"), "strict"),
        (json!("none"), json!("fence"), "fence"),
        (json!("fence"), json!("none"), "fence"),
        (json!("fence"), json!("strict"), "strict"),
        (json!("strict"), json!("fence"), "strict"),
        (Value::Null, json!("none"), "strict"),
        (json!("none"), Value::Null, "strict"),
    ];
    for (first, second, strictest) in &pairs {
        let dir = tempfile::tempdir().expect("a temporary folder");
        kept_ran(dir.path(), "g1", "s-twin", first);
        kept_ran(dir.path(), "g2", "s-twin", second);
        let skiff = booted(dir.path());
        ended_here(&skiff, "s-twin", "LANE01");
        let says = row(&skiff, "s-twin")["returning"].clone();
        assert_eq!(
            says["ran"], *strictest,
            "one line says {first} and the other {second}: {says}"
        );
        for (was, ran) in [("g1", first), ("g2", second)] {
            let told = told_of(&skiff, was);
            let own = if ran.is_null() { &json!("strict") } else { ran };
            assert_eq!(
                told["ran"], *own,
                "the line of {was} is told as its own: {told}"
            );
        }
    }
}

// Where one of two lines took the other over, that tells which is
// the session's: the look lets the older go and begins the session
// by the newer, so its row says its node begins it, as before.
#[tokio::test]
async fn a_session_whose_newer_line_took_the_older_over_is_still_its_nodes_to_begin() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    // Both lines lie there before the node first reads them, as a
    // boot leaves them.
    kept_before(dir.path(), "o1", "s-one");
    let newer = json!({"since": "2026-12-09T06:00:00Z", "ran": "none", "took": "o1"});
    left_by_a_boot(&skiff, dir.path(), "n1", ("s-one", "LANE01"), &newer);
    let says = row(&skiff, "s-one")["returning"].clone();
    assert_eq!(says["state"], "waits", "it waits: {says}");
    assert_eq!(says["begins"], "node", "its node begins it: {says}");
    assert_eq!(says["cause"], Value::Null, "by the newer line: {says}");
    for was in ["o1", "n1"] {
        let told = told_of(&skiff, was);
        assert_eq!(told["begins"], "node", "the line of {was} says so: {told}");
        assert_eq!(told["cause"], Value::Null, "with no cause: {told}");
    }
}
