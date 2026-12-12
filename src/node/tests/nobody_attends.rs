//! The tests of a start that says nobody attends its session: the
//! book keeps the word whoever said it, the node says it itself of
//! what is started from a hold it keeps so, a gate or a lend apart,
//! and no road by which a node itself starts a session anew or moves
//! one drops it.
//!
//! The lead's ruling of 11 December 2026: a session started to work
//! with nobody watching must put nothing to the person, and neither
//! may anything it starts, a lane of its own least of all. A session
//! reads the word where it reads who started its hold, so the word
//! has to reach the book's line of every hold such a session ends up
//! in: by a relay, a sprout, a fork, a carry, a return after a failed
//! carry and a beginning again after a boot.

use super::super::worker::tests::worker_within;
use super::begins_again::booked_last;
use super::far::{skiff_asking_tern, tern_keeping_what_it_is_asked};
use super::makers::{Keeps, MAKER, a_room, declaring_none, relayed_as};
use super::*;

/// The hold the starts below are asked from, or carried out of.
const HELD: &str = "5e551011";

/// The quest the sessions these tests carry are in.
const QUEST: &str = "QEST-20261107-HARBOR";

/// A commit as a gate names one, and an id as a lend does.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// Keeps `line` in `node`'s book as a start that went ahead on skiff,
/// held there as [`HELD`].
fn booked_here(node: &Shared<Memory>, line: &Value) {
    let kept: starts::Kept =
        serde_json::from_value(line.clone()).expect("a start as the book keeps it");
    let admitted = node.starts.admit(kept).expect("it may start");
    let landed = Ok(("skiff".to_owned(), HELD.to_owned()));
    node.starts.keep(admitted, landed, 0);
}

/// A start the person asked just now, as the book keeps one, saying
/// that nobody attends it where `unattended`.
fn asked_just_now(unattended: bool) -> Value {
    let at = jiff::Timestamp::now().as_millisecond();
    let mut line = json!({"at": at, "by": "Person", "started_by": null});
    if unattended {
        line["unattended"] = json!(true);
    }
    line
}

/// Skiff's node, linked to tern, asked by this process as one that
/// runs below the program of a hold there, as the stand-in for the
/// kernel's word says; and what tern's node is relayed, each start
/// as its line said it, in the order they came.
async fn asked_from_a_hold(dir: &Path) -> (Shared<Memory>, Arc<Mutex<Vec<Value>>>) {
    let mut skiff = skiff_asking_tern(dir, &Memory::default(), &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir);
    let within = dir.join("asker");
    fs::create_dir(&within).expect("a folder for the asker's hold");
    let below = worker_within(&within, Some(P4242));
    (skiff.held, skiff.processes) = (below.held, Arc::new(below.processes));
    let pid = std::process::id().cast_signed();
    skiff.client = Some(pid);
    skiff.client_started = start_taken(pid, &skiff.processes, "client");
    (skiff, relayed)
}

// A gate or a lend that a room's session asks of the machine that
// made its room begins no session and asks nobody, and that
// machine's node may be from before the word, which would be asked
// no start that says it. So a start whose command is exactly a
// gate's or a lend's is relayed saying nothing of who attends it,
// though it is asked from a hold the book keeps as one nobody
// attends.
#[tokio::test]
async fn a_gate_or_a_lend_asked_from_a_hold_nobody_attends_is_relayed_saying_nothing_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, relayed) = asked_from_a_hold(dir.path()).await;
    booked_here(&skiff, &asked_just_now(true));
    for act in ["answer", "lend"] {
        let asked = Start {
            work: work(vec![Need::Machine("tern".to_owned())]),
            command: ["nix-offload", act, QUEST, COMMIT]
                .map(str::to_owned)
                .to_vec(),
            ..start_of_skiff()
        };
        let by = (
            By::Agent(crate::declared::Kind::None),
            Some("s-asker".to_owned()),
        );
        // What tern answers it is nothing this case holds: only
        // what it was asked.
        drop(skiff.counted(by, asked, 0, Whither::Placed, None).await);
    }
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let [gate, lend] = relayed.as_slice() else {
        panic!("tern was asked a gate and a lend and heard another count: {relayed:?}");
    };
    assert_eq!(
        gate.get("unattended"),
        None,
        "a gate asked from a hold nobody attends says who attends it: {gate}"
    );
    assert_eq!(
        lend.get("unattended"),
        None,
        "a lend asked from a hold nobody attends says who attends it: {lend}"
    );
}

// A start that says nothing of who attends it is booked with no
// such word, so every line an older node wrote reads as it always
// did.
#[tokio::test]
async fn a_relayed_start_saying_nothing_of_who_attends_it_is_booked_with_no_such_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    let began = relayed_as(
        &link,
        dir.path(),
        (MAKER, true, true),
        declaring_none(&fenced),
    )
    .await;
    assert!(began.is_ok(), "its maker's relay begins: {began:?}");
    let booked = booked_last(dir.path());
    assert_eq!(
        booked.get("unattended"),
        None,
        "it keeps no word of who attends it: {booked}"
    );
}

/// The newest line the book of starts in `dir` keeps of a start that
/// went ahead held as `held`.
fn booked_as(dir: &Path, held: &str) -> Value {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("a book");
    let lines = book.lines().map(serde_json::from_str::<Value>);
    let mut kept = lines.filter_map(Result::ok);
    let newest = kept.rfind(|line| line["held"] == json!(held));
    newest.unwrap_or_else(|| panic!("the book keeps a start held as {held}: {book}"))
}

/// The line skiff's book keeps of a sprout asked from the hold
/// [`HELD`], whose own start the book keeps as `line`: asked as a
/// worker socket's sprout is, by the node, vouching for that hold,
/// and held for real until it answers that no session of it showed.
async fn sprouted_from_a_hold_booked_as(line: &Value) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    booked_here(&skiff, line);
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: Some(HELD.to_owned()),
    }));
    let sprouting = skiff.sprouted_within(sprout_on_skiff(dir.path()), Duration::from_millis(20));
    tokio::pin!(sprouting);
    let given = holder_given(dir.path(), &mut sprouting).await;
    let held = given_after(&given, "--id").to_owned();
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&dir.path().join("held"), &held);
    let_go.0.extend([holder, program]);
    let sprouted = tokio::time::timeout(PATIENCE, sprouting).await;
    assert!(
        sprouted.is_ok(),
        "the sprout answers once its patience is spent: {sprouted:?}"
    );
    booked_as(dir.path(), &held)
}

// A sprout from a hold the book says nothing of is booked with no
// such word: the node says it only of a hold it keeps so.
#[tokio::test]
async fn a_sprout_asked_from_a_hold_somebody_attends_is_booked_with_no_such_word() {
    let booked = sprouted_from_a_hold_booked_as(&asked_just_now(false)).await;
    assert_eq!(
        booked.get("unattended"),
        None,
        "the lane keeps no word of who attends it: {booked}"
    );
}

// What an older node makes of the word, which the lead weighs: it
// reads a line that holds it, a start's or the book's, as it reads
// any word it doesn't know, and writes the line again without it.
// So every line this build writes for a start somebody attends is
// one an older build could have written, and a line without the
// word reads here as attended.
#[test]
fn a_line_without_the_word_reads_as_attended_and_is_written_again_without_it() {
    let kept = json!({"at": 1, "by": "Person", "started_by": null});
    let read: starts::Kept = serde_json::from_value(kept).expect("a line an older node wrote");
    let again = serde_json::to_value(&read).expect("a line");
    assert_eq!(again.get("unattended"), None, "the book's: {again}");
    let start = serde_json::to_value(start_of_skiff()).expect("a start is JSON");
    assert_eq!(start.get("unattended"), None, "a start's: {start}");
}
