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

use super::super::worker::tests::{presence, worker_within};
use super::begins_again::looks_and_begins_none;
use super::begins_again::{asked, begun, booked_last, booted, judged, left_by_a_boot, line};
use super::carries_itself::{listed, skiff_worker_machine};
use super::carry_failed::carried_on;
use super::far::{skiff_asking_tern, tern_keeping_what_it_is_asked};
use super::makers::{BESIDE, Keeps, MAKER, a_machine, declaring_none, relayed_as};
use super::*;
use crate::carry::ordered;

/// The hold the starts below are asked from, or carried out of.
const HELD: &str = "5e551011";

/// The quest the sessions these tests carry are in.
const QUEST: &str = "QEST-20261107-HARBOR";

/// A commit as a gate names one, and an id as a lend does.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

// Kept apart as cases of their own: the places where one word of
// the code went, by hand, with no case below failing.
mod kept;

// The person's carry asked at a machine where a person works.
pub(super) mod desk;

// The second word a start may say, on the same roads.
pub(super) mod rehearsal;

/// `start` as an asker or a relaying node sends it, saying nobody
/// attends its session: written and read as a line is.
fn saying_nobody_attends(start: &Start) -> Start {
    let mut said = serde_json::to_value(start).expect("a start is JSON");
    said["unattended"] = json!(true);
    serde_json::from_value(said).expect("a start reads, whatever it says of who attends it")
}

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

// A gate or a lend that an agents' machine's session asks of the machine
// that made its machine begins no session and asks nobody, and that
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

// A start crosses as many nodes as lie between its asker and the
// machine it runs on, and the word only makes it stricter. So an agents'
// machine keeps it of any relay, proved or not, its maker's or a machine
// beside's: nobody gains by saying it falsely.
#[tokio::test]
async fn a_start_saying_nobody_attends_it_is_booked_so_whichever_relay_says_it() {
    for marked in [
        (MAKER, true, true),
        (BESIDE, true, false),
        (MAKER, false, true),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
        let said = saying_nobody_attends(&declaring_none(&fenced));
        let began = relayed_as(&link, dir.path(), marked, said).await;
        assert!(began.is_ok(), "{marked:?}'s relay begins: {began:?}");
        let booked = booked_last(dir.path());
        assert_eq!(
            booked["unattended"],
            json!(true),
            "{marked:?}'s relay is booked as one nobody attends: {booked}"
        );
    }
}

// A start that says nothing of who attends it is booked with no
// such word, so every line an older node wrote reads as it always
// did.
#[tokio::test]
async fn a_relayed_start_saying_nothing_of_who_attends_it_is_booked_with_no_such_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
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

/// The line skiff's book keeps of the sprout `asked` makes of its
/// folder, asked from the hold [`HELD`], whose own start the book
/// keeps as `line`: asked as a worker socket's sprout is, by the
/// node, vouching for that hold, and held for real until it answers
/// that no session of it showed.
async fn sprouted_from_a_hold_booked_as(line: &Value, asked: fn(&Path) -> Sprout) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = forking_skiff(dir.path(), &[], By::Person);
    booked_here(&skiff, line);
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: Some(HELD.to_owned()),
    }));
    let sprouting = skiff.sprouted_within(asked(dir.path()), Duration::from_millis(20));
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

// The term that makes the ruling hold: an unattended session's first
// sprout said nothing of who attends it, so its lane was started as
// one somebody attends and could put a question to the person. The
// node says the word itself of every start asked from a hold its
// book keeps so, whatever the ask said or left out.
#[tokio::test]
async fn a_sprout_asked_from_a_hold_nobody_attends_is_booked_so_though_it_says_nothing() {
    let booked = sprouted_from_a_hold_booked_as(&asked_just_now(true), sprout_on_skiff).await;
    assert_eq!(
        booked["unattended"],
        json!(true),
        "the lane is booked as one nobody attends: {booked}"
    );
}

// A sprout from a hold the book says nothing of is booked with no
// such word: the node says it only of a hold it keeps so.
#[tokio::test]
async fn a_sprout_asked_from_a_hold_somebody_attends_is_booked_with_no_such_word() {
    let booked = sprouted_from_a_hold_booked_as(&asked_just_now(false), sprout_on_skiff).await;
    assert_eq!(
        booked.get("unattended"),
        None,
        "the lane keeps no word of who attends it: {booked}"
    );
}

/// The sprout [`sprout_on_skiff`] makes of `dir`, saying nobody
/// attends its session: written and read as a line is.
fn a_sprout_saying_nobody_attends(dir: &Path) -> Sprout {
    let mut said = serde_json::to_value(sprout_on_skiff(dir)).expect("a sprout is JSON");
    said["unattended"] = json!(true);
    serde_json::from_value(said).expect("a sprout reads, whatever it says of who attends it")
}

// The lead's ruling of 12 December 2026: a cell that starts a lane
// to work with nobody watching says so as it asks, though somebody
// attends its own session. The sprout's word is its start's, so the
// lane is booked as one nobody attends.
#[tokio::test]
async fn a_sprout_that_says_nobody_attends_it_is_booked_so_from_a_hold_somebody_attends() {
    let booked =
        sprouted_from_a_hold_booked_as(&asked_just_now(false), a_sprout_saying_nobody_attends)
            .await;
    assert_eq!(
        booked["unattended"],
        json!(true),
        "the lane is booked as one nobody attends: {booked}"
    );
}

// The same term, of a start a session asks at the node's own
// socket: the node finds the hold its asker runs in by the process
// at the other end, as it finds the hold a sprout is asked from,
// and relays the start saying the word where its book keeps that
// hold so; once a newer start of that hold says nothing, it says
// nothing.
#[tokio::test]
async fn a_start_asked_from_a_hold_nobody_attends_is_relayed_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, relayed) = asked_from_a_hold(dir.path()).await;
    for unattended in [true, false] {
        booked_here(&skiff, &asked_just_now(unattended));
        let asked = Start {
            work: work(vec![Need::Machine("tern".to_owned())]),
            command: vec!["pi".to_owned()],
            ..start_of_skiff()
        };
        let by = (
            By::Agent(crate::declared::Kind::None),
            Some("s-asker".to_owned()),
        );
        let began = skiff.counted(by, asked, 0, Whither::Placed, None).await;
        assert!(
            began.is_ok(),
            "tern's node answers it as started: {began:?}"
        );
    }
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let [kept_so, after] = relayed.as_slice() else {
        panic!("tern was asked two starts and heard another count: {relayed:?}");
    };
    assert_eq!(
        kept_so.get("unattended"),
        Some(&json!(true)),
        "the start asked while the book keeps its asker's hold so doesn't say so: {kept_so}"
    );
    assert_eq!(
        after.get("unattended"),
        None,
        "the start asked once the book keeps that hold so no longer still says so: {after}"
    );
}

// A fork is a new session with its source's words, started here by
// whoever asks it. Where the source runs in a hold nobody attends,
// so does the fork, the person's own ask of it too: what it would
// put to the person is what its source would have.
#[tokio::test]
async fn a_fork_of_a_session_in_a_hold_nobody_attends_is_booked_so() {
    for (unattended, kept) in [(true, Some(json!(true))), (false, None)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        logged(dir.path(), "s-here");
        let skiff = forking_skiff(dir.path(), &[("s-here", "HERE01", "skiff")], By::Person);
        booked_here(&skiff, &asked_just_now(unattended));
        let source = Session {
            held: Some(HELD.to_owned()),
            ..listed(&skiff, "s-here")
        };
        skiff.lock().state.set_sessions(vec![source]);
        let brief = Duration::from_millis(20);
        let (_, held, _let_go) = forked_held(&skiff, dir.path(), fork_of("s-here"), brief).await;
        let booked = booked_as(dir.path(), &held);
        assert_eq!(
            booked.get("unattended"),
            kept.as_ref(),
            "the fork of a session in a hold booked {unattended}: {booked}"
        );
    }
}

// A carry ends the hold its session ran in, and the book may keep
// that hold's line no longer by the time the session lands. So the
// carry's own line keeps the word, as this node's book says it of
// the hold the session leaves, and as no caller's word: one handed
// in makes no session unattended, and takes the word from none.
#[tokio::test]
async fn a_carrys_line_keeps_that_nobody_attends_its_session_as_the_book_says_it() {
    let said = json!({"act": ordered::ACT, "to": "tern", "why": "to spread load"});
    for (unattended, handed, kept) in [
        (true, json!({"itself": true}), Some(json!(true))),
        (
            true,
            json!({"itself": true, "unattended": false}),
            Some(json!(true)),
        ),
        (false, json!({"itself": true, "unattended": true}), None),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let machine = skiff_worker_machine(dir.path(), &store);
        booked_here(&machine, &asked_just_now(unattended));
        store.start_here("01b2", presence("01b2", "7WRKR1"), true);
        machine.read_sessions();
        let target = Session {
            held: Some(HELD.to_owned()),
            ..listed(&machine, "01b2")
        };
        let by = ("7WRKR1", ForWhom::AHold(None, crate::declared::Kind::Fence));
        let judged = machine.carry_judged_from_here(&target, "7WRKR1", &said, by, handed.clone());
        let line = judged.await.expect("the carry is judged").2;
        assert_eq!(
            line.get("unattended"),
            kept.as_ref(),
            "of a hold booked {unattended}, handed {handed}: {line}"
        );
    }
}

// The start a carry asks where its session lands is made anew, of
// the session's id and its quest alone. The node that asks it reads
// the word off the carry's line it kept, and says it on the start
// it relays; and a start that says the word itself is relayed
// saying it, whoever asked.
#[tokio::test]
async fn an_arrival_sent_afar_says_nobody_attends_it_where_its_carrys_line_does() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    let now = jiff::SignedDuration::ZERO;
    let why = "to spread load";
    let mut ferrys = carry_line(QUEST, "s-ferry", "tern", ("WCJQSG", why), now);
    ferrys["unattended"] = json!(true);
    let kelps = carry_line(QUEST, "s-kelp", "tern", ("person", ""), now);
    fs::write(&skiff.carries, format!("{ferrys}\n{kelps}\n")).expect("its carries are kept");
    let agents = || {
        let by = By::Agent(crate::declared::Kind::None);
        (by, Some("s-asker".to_owned()))
    };
    let arrival = |session: &str| {
        let one = crate::carry::Done {
            session: session.to_owned(),
            started_before: None,
        };
        Start {
            once: None,
            ..crate::carry::arriving(QUEST, "skiff", "tern", &one, None)
        }
    };
    let ferry = ordered_start(QUEST, "s-ferry", ("skiff", "tern"), why);
    for (by, start) in [
        (agents(), ferry),
        ((By::Person, None), arrival("s-kelp")),
        (
            (By::Person, None),
            saying_nobody_attends(&arrival("s-kelp")),
        ),
    ] {
        let began = skiff.counted(by, start, 0, Whither::Placed, None).await;
        assert!(
            began.is_ok(),
            "tern's node answers it as started: {began:?}"
        );
    }
    let relayed = relayed.lock().expect("no test panicked holding it").clone();
    let said: Vec<Option<&Value>> = relayed.iter().map(|one| one.get("unattended")).collect();
    assert_eq!(
        said,
        [Some(&json!(true)), None, Some(&json!(true))],
        "the arrival of a carry whose line says so says it, one whose line says nothing \
         says nothing, and one that says it itself is relayed saying it: {relayed:?}"
    );
}

// A carry that fails before any start leaves its session closed,
// and the node brings it back by a start of its own making. That
// start says the word where the carry's line does, so the session
// is no more attended for having tried to leave.
#[tokio::test]
async fn a_session_brought_back_after_its_carry_failed_is_started_as_its_carrys_line_says() {
    for (said, started) in [(Some(json!(true)), Some(json!(true))), (None, None)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _session, _began) = carried_on(dir.path(), "WCJQSG");
        let at = jiff::Timestamp::now().to_string();
        let mut newest = json!({"at": at, "by": "WCJQSG", "session": "s-harbour",
                                "address": "HARBOR", "quest": QUEST, "from": "skiff",
                                "to": "tern", "why": "skiff is short of memory",
                                "fence": "none"});
        if let Some(said) = &said {
            newest["unattended"] = said.clone();
        }
        ordered::keep(&skiff.carries, &newest).expect("the carry is kept");
        let back = serde_json::to_value(skiff.back_start("s-harbour")).expect("a start is JSON");
        assert_eq!(
            back.get("unattended"),
            started.as_ref(),
            "of a carry whose line says {said:?}: {back}"
        );
    }
}

// A boot ends every hold, and a session it ended is begun again in
// a hold of its own by the line the node kept of the old one. That
// line keeps the word, the start that begins the session again is
// booked saying it, and the line of the hold it runs in again keeps
// it in turn.
#[tokio::test]
async fn a_session_begun_again_after_a_boot_is_started_as_its_line_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let kept = json!({"ran": "none", "unattended": true});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &kept);
    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;
    asked(dir.path(), "o1").await;
    let held = given_after(&given[0], "--id");
    let booked = booked_last(dir.path());
    assert_eq!(
        booked["unattended"],
        json!(true),
        "its start is booked as one nobody attends: {booked}"
    );

    let none = json!({});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-one", "LANE01"), held, &none);
    judged(&skiff).await;
    skiff.tell_idle();
    let again = line(dir.path(), held).expect("the hold it runs in again has a line");
    assert_eq!(
        again["unattended"],
        json!(true),
        "which keeps the word: {again}"
    );
}

// The line of a hold keeps the word as the node's book says it of
// that hold's start, and never as its session's presence does: a
// session that could say itself attended would put to the person
// what it was started not to.
#[tokio::test]
async fn a_hold_the_book_keeps_as_unattended_has_a_line_that_says_so() {
    for (unattended, says, kept) in [
        (true, json!({"unattended": false}), Some(json!(true))),
        (false, json!({"unattended": true}), None),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = booted(dir.path());
        comes_back::holds(dir.path(), HELD, &json!({}));
        booked_here(&skiff, &asked_just_now(unattended));
        comes_back::stands_in(&skiff.store, dir.path(), ("s-p1", "LANE01"), HELD, &says);
        skiff.read_sessions();
        skiff.tell_idle();
        let line = line(dir.path(), HELD).expect("its line is kept");
        assert_eq!(
            line.get("unattended"),
            kept.as_ref(),
            "of a hold booked {unattended} whose session says {says}: {line}"
        );
    }
}

// A line laid as a hold here resumes a session keeps the word the
// old line said, so a second boot before that session stands there
// still begins it as one nobody attends.
#[tokio::test]
async fn a_line_laid_as_a_hold_resumes_keeps_that_nobody_attends_its_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let kept = json!({"ran": "none", "unattended": true});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &kept);
    let resumes = json!({"command": ["pi", "--session", "s-one"]});
    comes_back::holds(dir.path(), "n1", &resumes);
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "no start is asked beside the hold that resumes it"
    );
    let line = line(dir.path(), "n1").expect("the hold that resumes it has a line");
    assert_eq!(
        line["unattended"],
        json!(true),
        "with the old line's word: {line}"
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

// The lead's ruling of 12 December 2026: a word of another shape
// fails the start whole, since a start read without it begins a
// session somebody attends, the worse error for the person; and the
// refusal names the word and the two values it takes.
#[test]
fn a_start_whose_word_is_neither_true_nor_false_is_no_start_and_is_told_what_it_takes() {
    for (said, kind) in [
        (json!("yes"), "a string"),
        (json!(1), "a number"),
        (json!(null), "null"),
        (json!([true]), "a list"),
        (json!({"so": true}), "an object"),
    ] {
        let mut start = serde_json::to_value(start_of_skiff()).expect("a start is JSON");
        start["unattended"] = said;
        let read = serde_json::from_value::<Start>(start.clone()).map_err(|why| why.to_string());
        let refused = format!(
            "a start's unattended is true or false and this one says {kind}: say true where \
             nobody attends its session, or leave the word out"
        );
        assert_eq!(read, Err(refused), "a start that says {start}");
    }
}

// A sprout is written as it was said: with the word where its asker
// said nobody attends its session, and with no such key where
// nothing was said, so a node from before the word, which refuses a
// sprout holding any key it doesn't know, reads every sprout that
// says nothing as it always did.
#[test]
fn a_sprout_is_read_and_written_again_as_it_was_said_of_who_attends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for said_so in [true, false] {
        let mut said = serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout is JSON");
        assert_eq!(
            said.get("unattended"),
            None,
            "one that says nothing: {said}"
        );
        if said_so {
            said["unattended"] = json!(true);
        }
        let again = serde_json::from_value::<Sprout>(said.clone())
            .map(|read| serde_json::to_value(read).expect("a sprout is JSON"))
            .map_err(|why| why.to_string());
        assert_eq!(again, Ok(said), "a sprout saying so: {said_so}");
    }
}

// As a start's word, by the same ruling: a sprout whose word is of
// another shape is no sprout at all, since one read without it would
// begin a session somebody attends, and the refusal names the word
// and the two values it takes.
#[test]
fn a_sprout_whose_word_is_neither_true_nor_false_is_no_sprout_and_is_told_what_it_takes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for (said, kind) in [
        (json!("yes"), "a string"),
        (json!(1), "a number"),
        (json!(null), "null"),
        (json!([true]), "a list"),
        (json!({"so": true}), "an object"),
    ] {
        let mut sprout =
            serde_json::to_value(sprout_on_skiff(dir.path())).expect("a sprout is JSON");
        sprout["unattended"] = said;
        let read = serde_json::from_value::<Sprout>(sprout.clone())
            .map(|_| ())
            .map_err(|why| why.to_string());
        let refused = format!(
            "a start's unattended is true or false and this one says {kind}: say true where \
             nobody attends its session, or leave the word out"
        );
        assert_eq!(read, Err(refused), "a sprout that says {sprout}");
    }
}
