//! Every session a node saw end for good, kept whatever its quest and
//! past the node's own life: one that ended here, unparked or parked
//! with nothing left to wake it, and on an agents' machine the one a hold
//! that is over ran; never one that stands here again, nor one that left
//! for another machine.
//!
//! Long because each way the record could say more than its node
//! knows has its case here, and they share what stands a session, a
//! hold and a look.

use super::told_lost::{ended_here, started};
use super::*;

/// A quest a session here works on.
const QUEST: &str = "QEST-20261115-HARBOR";

/// The ends skiff's node keeps, as the daemon interface lists the
/// kind, by the session each names.
pub(super) fn ends(skiff: &Shared<Memory>) -> BTreeMap<String, Value> {
    use crate::daemon::Holds as _;
    skiff
        .records("end")
        .unwrap_or_default()
        .into_values()
        .filter_map(|record| {
            let said = record.value();
            Some((said.get("session")?.as_str()?.to_owned(), said))
        })
        .collect()
}

/// The sessions those ends name.
pub(super) fn ended(skiff: &Shared<Memory>) -> Vec<String> {
    ends(skiff).into_keys().collect()
}

/// Stands the session `id` in `store` as one of skiff's, its process
/// living or gone, last heard `minutes` ago and saying `more` besides.
pub(super) fn session(store: &Memory, id: &str, lives: bool, minutes: i64, more: &Value) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let mut says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": at.to_string(), "owner": {"pid": 4242}});
    for (key, value) in more.as_object().into_iter().flatten() {
        says[key] = value.clone();
    }
    store.start_here(id, says, lives);
}

/// Has the record of ends kept in `dir` begin `days` ago, as a node
/// that first kept ends then left it: nothing is noted of a session
/// that last said anything before its record began.
pub(super) fn began(dir: &Path, days: i64) {
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days);
    let line = json!({"began": began.to_string()});
    fs::write(dir.join("ends-work.jsonl"), format!("{line}\n")).expect("its beginning");
}

/// Has `skiff` read its sessions and look at them as it does each
/// minute.
pub(super) fn looks(skiff: &Shared<Memory>) {
    skiff.read_sessions();
    skiff.tell_idle();
}

// On 8 December 2026 nothing said when the session a tree was cut
// for was gone: the record of ends tells one only while its quest
// goes on and names an orchestrator, and forgets it in a day.
#[tokio::test]
async fn a_session_that_ended_here_is_kept_whatever_its_quest_and_past_the_nodes_life() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", true, 0, &json!({}));
    let first = started(dir.path(), &store);
    let kept = ends(&first);
    assert_eq!(
        kept.keys().collect::<Vec<_>>(),
        ["0e51"],
        "the one that ended, of no quest, and not the one that runs: {kept:?}"
    );
    assert_eq!(kept["0e51"]["why"], "ended", "its process went: {kept:?}");
    let since = kept["0e51"]["since"].clone();
    assert!(since.is_string(), "it says since when: {kept:?}");
    // It counts once it has stood as long as an end settles, from
    // when it was first seen.
    let now = jiff::Timestamp::now();
    let settled = |at| {
        let ends = first.ends.ended(at, ended::SETTLED_AFTER, &|_, _| true);
        ends.len()
    };
    assert_eq!(settled(now), 0, "it hasn't settled as it is first seen");
    let later = now + jiff::SignedDuration::from_mins(11);
    assert_eq!(settled(later), 1, "and has ten minutes on");
    // Asked of by its id, it is kept as ended just when it is told.
    let kept_of = |at| {
        let still = |_: &str, _: &str| true;
        first.ends.kept_of("0e51", at, ended::SETTLED_AFTER, &still)
    };
    assert_eq!(kept_of(now), None, "nor is it ended to one who asks of it");
    assert!(
        matches!(kept_of(later), Some(ended::every::Stood::Ended(..))),
        "and is ten minutes on"
    );
    let stood = |_: &str, _: &str| false;
    let asked = first
        .ends
        .kept_of("0e51", later, ended::SETTLED_AFTER, &stood);
    assert_eq!(asked, None, "unless it stands otherwise as it is asked");
    drop(first);

    // A node started again, whose store holds the session no more,
    // keeps it as it was first seen.
    let again = started(dir.path(), &Memory::default());
    let kept = ends(&again);
    assert_eq!(
        kept.get("0e51").map(|end| end["since"].clone()),
        Some(since),
        "it is kept past the node that saw it, since when that node saw it: {kept:?}"
    );
}

// A session running again, or parked where its holder can wake it,
// did not end for good; one parked with no marker of its park has
// nothing left to wake it.
#[tokio::test]
async fn a_session_that_stands_here_again_is_an_end_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e53", false, 0, &json!({"state": "parked"}));
    session(&store, "0e54", false, 0, &json!({"state": "parked"}));
    let parked = dir.path().join("parked");
    fs::create_dir_all(&parked).expect("the park markers' folder");
    fs::write(parked.join("0e53.json"), "{}").expect("a park's marker");
    let mut skiff = started(dir.path(), &store);
    skiff.parked = parked;
    looks(&skiff);
    let kept = ends(&skiff);
    assert_eq!(
        kept.keys().collect::<Vec<_>>(),
        ["0e51", "0e54"],
        "the one that ended and the one nothing wakes, not the one parked to wake: {kept:?}"
    );
    assert_eq!(
        kept["0e54"]["why"], "parked-unwakeable",
        "a park with no marker has nothing left to wake it: {kept:?}"
    );

    session(&store, "0e51", true, 0, &json!({}));
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e54"], "one that runs again ended no more");
    session(&store, "0e51", false, 0, &json!({}));
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e54"],
        "and ends afresh when it ends again"
    );
}

// A session that left for another machine did not end, however it
// stands here: a carry ordered for it that it didn't refuse, or the
// done file it wrote as it left with the mark that it started there.
// What the node saw of that is kept, so a handover cleared away
// later makes no end of it; one that says something here long after
// came back, and ended here.
#[tokio::test]
async fn a_session_that_left_for_another_machine_is_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let quest = json!({"quest": QUEST});
    // One that ended plainly, and one for each way of leaving.
    session(&store, "0e51", false, 5, &quest);
    session(&store, "0e61", false, 5, &quest);
    session(&store, "0e62", false, 5, &quest);
    session(&store, "0e63", false, 5, &quest);
    // One whose start elsewhere was marked half an hour before it
    // last said anything here: it came back since.
    session(&store, "0e65", false, 0, &quest);
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    let ordered = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(10);
    for carried in ["0e61", "0e62"] {
        let carry = json!({"at": ordered.to_string(), "by": "person", "session": carried,
                           "address": carried.to_ascii_uppercase(), "quest": QUEST,
                           "from": "skiff", "to": "kestrel"});
        ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    }
    let refusal = json!({"session": "0e62", "why": "it holds a lease",
                         "at": jiff::Timestamp::now().to_string()});
    fs::write(handover.join("0e62.refused.json"), refusal.to_string()).expect("a refusal");
    for started in ["0e63", "0e65"] {
        let done = json!({"session": started});
        fs::write(
            handover.join(format!("{started}.done.json")),
            done.to_string(),
        )
        .expect("done");
        let mark = handover.join(format!("{started}.started"));
        fs::write(&mark, format!("{started}\nkestrel\nabc\n")).expect("a mark");
    }
    let long_ago = std::time::SystemTime::now() - Duration::from_secs(30 * 60);
    for left in ["0e65.done.json", "0e65.started"] {
        let file = fs::File::options()
            .write(true)
            .open(handover.join(left))
            .expect("it opens");
        file.set_modified(long_ago).expect("its time is set");
    }
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e62", "0e65"],
        "the one that ended, the one that refused its carry and the one back since; not \
         the one a carry was ordered for nor the one marked started elsewhere"
    );
    // Where it went is kept only of the one whose start was marked.
    let went = |session: &str| {
        let kept = fs::read_to_string(dir.path().join("ends-work.jsonl")).expect("the file");
        let line = kept
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|line| line["session"] == session)
            .unwrap_or_else(|| panic!("{session} is kept as having left: {kept}"));
        assert!(line["until"].is_string(), "it left: {line}");
        assert_eq!(
            line["left"], line["until"],
            "said as the build before this one reads it, too: {line}"
        );
        assert!(line.get("why").is_none(), "and didn't end: {line}");
        line["to"].clone()
    };
    assert_eq!(went("0e63"), "kestrel", "the mark names where it started");
    assert_eq!(went("0e61"), Value::Null, "a carry ordered says not where");

    // The handover is cleared away, as a quest concluded clears it.
    fs::remove_dir_all(&scratch).expect("the scratch goes");
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e62", "0e65"],
        "what the node saw of a session leaving is kept, so none is an end for that"
    );
}

// An agents' machine's node lets a session's presence go as its hold ends,
// so no presence there says a session ended: what its holder kept of the
// end names the hold, and the node the session it last saw run in
// it. One that stands on another machine by that machine's own word
// went on.
#[tokio::test]
async fn a_hold_that_is_over_names_the_session_it_ran_as_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let start = |id: &str, hold: &str| {
        let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": held.join(format!("{hold}.wake"))});
        store.start_here(id, says, true);
    };
    for (id, hold) in [("0e71", "5e551071"), ("0e72", "5e551072")] {
        let (holder, program) = holds_for_real(&held, hold);
        let_go.0.extend([holder, program]);
        start(id, hold);
    }
    let skiff = started(dir.path(), &store);
    assert!(ended(&skiff).is_empty(), "neither ended while it runs");

    // Each hold ends as asked, and the node lets its presence go; the
    // second session stands on kestrel after, as one carried there does.
    for (id, hold) in [("0e71", "5e551071"), ("0e72", "5e551072")] {
        fs::remove_file(held.join(format!("{hold}.json"))).expect("its record goes");
        ended_here(dir.path(), hold, 0, &json!({"code": 0, "asked": true}));
        store.remove_own_presence(id).expect("its presence goes");
    }
    let later = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(5);
    let there = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                       "busy": false, "state": "listening", "at": later.to_string()});
    store.start_elsewhere("0e72", "kestrel", there);
    looks(&skiff);
    let kept = ends(&skiff);
    assert_eq!(
        kept.keys().collect::<Vec<_>>(),
        ["0e71"],
        "the seat whose hold is over ended, and not the one that went on: {kept:?}"
    );
    assert_eq!(kept["0e71"]["why"], "ended", "its hold is over: {kept:?}");
}

/// Stands `id` as a session running here, its presence saying
/// `more` beside.
pub(super) fn runs_here(store: &Memory, id: &str, more: &Value) {
    let mut says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()}});
    for (key, value) in more.as_object().into_iter().flatten() {
        says[key] = value.clone();
    }
    store.start_here(id, says, true);
}

/// A hold in skiff's folder of holds, as `hold`, with `own` running
/// in it as its own session and the hosted session `joined` in it
/// by a window's join, which runs on in its host whatever becomes of
/// the other; with what lets the hold go.
fn joined_hold(dir: &Path, store: &Memory, hold: &str, (own, joined): (&str, &str)) -> LetGo {
    let folder = dir.join("held");
    let (holder, program) = holds_for_real(&folder, hold);
    let joins = folder.join(format!("{hold}.json"));
    let mut record: Value =
        serde_json::from_slice(&fs::read(&joins).expect("its record")).expect("a hold");
    record["command"] = json!(["node", "join.ts", "--session", joined]);
    fs::write(&joins, record.to_string()).expect("it runs the join");
    runs_here(
        store,
        own,
        &json!({"wake": folder.join(format!("{hold}.wake"))}),
    );
    let hosted = json!({"hosted": {"host": "h1", "conversation": "c1"}});
    runs_here(store, joined, &hosted);
    LetGo(vec![holder, program])
}

/// A look skiff takes `minutes` ago, by its own clock, as it takes
/// one each minute.
fn looked(skiff: &Shared<Memory>, minutes: i64) {
    skiff.read_sessions();
    let sessions = skiff.lock().state.sessions();
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    skiff.tell_lost(&sessions, at);
    skiff.note_ends(&sessions, at);
}

/// Orders `session` carried from skiff to kestrel `minutes` ago.
fn carried_away(skiff: &Shared<Memory>, session: &str, minutes: i64) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let carry = json!({"at": at.to_string(), "by": "person", "session": session,
                       "address": session.to_ascii_uppercase(), "quest": QUEST,
                       "from": "skiff", "to": "kestrel"});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
}

/// Ends `hold` here now, as its holder keeps an end it was asked for.
fn hold_ends(dir: &Path, hold: &str) {
    let record = dir.join("held").join(format!("{hold}.json"));
    fs::remove_file(record).expect("its record goes");
    ended_here(dir, hold, 0, &json!({"code": 0, "asked": true}));
}

/// The line skiff's file of ends keeps of `session`, if any.
fn kept_line(dir: &Path, session: &str) -> Option<Value> {
    let kept = fs::read_to_string(dir.join("ends-work.jsonl")).expect("the file");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["session"] == session)
}

// A cell's reading for what purges trees, 8 December 2026: where
// sessions run as the node's own account a hold's end was taken as
// when the session last seen running in it last said anything. A
// hold may outlive the session it ran, as one a hosted session
// stays joined to does: a session carried away two hours before
// that hold ended was noted ended, unless another machine's word of
// it reached this node at that look, and what purges trees reads
// the record. The node saw when it last ran there, before its
// carry's hour was out, so it left.
#[tokio::test]
async fn a_holds_end_is_no_word_of_a_session_that_left_it_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let _let_go = joined_hold(dir.path(), &store, "5e551074", ("0e74", "0e75"));
    looked(&skiff, 180);

    // It is carried away two hours ago, and its hold stands on with
    // the join in it.
    carried_away(&skiff, "0e74", 120);
    store
        .remove_own_presence("0e74")
        .expect("its presence goes");
    looked(&skiff, 30);
    assert!(ended(&skiff).is_empty(), "none ended while its hold stands");

    hold_ends(dir.path(), "5e551074");
    looks(&skiff);
    let kept = ends(&skiff);
    assert!(
        !kept.contains_key("0e74"),
        "one last seen in its hold before its carry's hour was out left by it, \
         whenever that hold ended: {kept:?}"
    );
    let line = kept_line(dir.path(), "0e74").expect("the one carried away is kept");
    assert!(
        line["why"].is_null() && line["left"].is_string(),
        "as having left when its carry was ordered, and as no end: {line}"
    );
}

// The same hold, of one that ran on here past its carry's hour: the
// node saw it there after that, so it came back or never left, and
// the hold's end is its end, as before, by the rules of a machine
// whose sessions are the node's own.
#[tokio::test]
async fn a_holds_end_ends_a_session_seen_in_it_past_its_carrys_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let _let_go = joined_hold(dir.path(), &store, "5e551076", ("0e76", "0e78"));
    looked(&skiff, 180);
    carried_away(&skiff, "0e76", 120);
    looked(&skiff, 30);
    assert!(ended(&skiff).is_empty(), "none ended while its hold stands");

    store
        .remove_own_presence("0e76")
        .expect("its presence goes");
    hold_ends(dir.path(), "5e551076");
    looks(&skiff);
    let kept = ends(&skiff);
    assert_eq!(
        kept.keys().collect::<Vec<_>>(),
        ["0e76"],
        "one seen running in its hold an hour and more after its carry was ordered \
         ended with that hold: {kept:?}"
    );
    let line = kept_line(dir.path(), "0e76").expect("its end is kept");
    assert_eq!(
        line["by"][0], "own",
        "by the rules of its own account: {line}"
    );
}

// Our round on the mend's third head
// (council-20261209T003944643-000034, F12 and F18): a session that
// came back from its carry and ran here in no hold, as one a person
// resumed in a terminal, was seen running here past its carry's
// hour all the same. The hold it once ran in still names it while a
// join keeps that hold, so that hold's end is its end, as before
// the mend, and it is not kept as having left by the time it was
// last seen in the hold.
#[tokio::test]
async fn a_holds_end_ends_a_session_seen_running_outside_it_past_its_carrys_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let _let_go = joined_hold(dir.path(), &store, "5e55107a", ("0e7a", "0e7b"));
    looked(&skiff, 180);
    carried_away(&skiff, "0e7a", 120);
    store
        .remove_own_presence("0e7a")
        .expect("its presence goes");
    looked(&skiff, 100);

    // It is back half an hour ago, in no hold, and then gone again.
    runs_here(&store, "0e7a", &json!({}));
    looked(&skiff, 30);
    assert!(ended(&skiff).is_empty(), "none ended while it runs");
    store
        .remove_own_presence("0e7a")
        .expect("its presence goes");
    hold_ends(dir.path(), "5e55107a");
    looks(&skiff);

    let kept = ends(&skiff);
    assert_eq!(
        kept.keys().collect::<Vec<_>>(),
        ["0e7a"],
        "one seen running here, outside its hold, an hour and more after its carry was \
         ordered ended with that hold: {kept:?}"
    );
}

// The security seat's row on the mend (9 December 2026), and a
// cell's reading for what purges trees: a carry may be slow, so a
// session is seen running here past its carry's hour and then
// leaves. The look after it left reads the done file it wrote; what
// says so is cleared away with its quest's scratch; and the hold it
// ran in, kept by a join, ends hours on. Only the look that judged
// the end read its leaving, and found none, so one that left alive
// was noted ended and its tree could be freed. Each look keeps what
// it saw of the leaving, so it left.
#[tokio::test]
async fn a_leaving_a_look_saw_outlives_what_said_it_until_the_hold_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let _let_go = joined_hold(dir.path(), &store, "5e55107c", ("0e7c", "0e7d"));
    looked(&skiff, 180);
    carried_away(&skiff, "0e7c", 120);
    looked(&skiff, 40);

    // It leaves half an hour ago, an hour and a half after its
    // carry was ordered: it writes its done file, and its presence
    // goes.
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    let left = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(30);
    let done = json!({"session": "0e7c", "at": left.to_string()});
    fs::write(handover.join("0e7c.done.json"), done.to_string()).expect("done");
    store
        .remove_own_presence("0e7c")
        .expect("its presence goes");
    looked(&skiff, 29);
    assert!(ended(&skiff).is_empty(), "none ended while its hold stands");

    // What said it left is cleared away, and then its hold ends.
    fs::remove_dir_all(&scratch).expect("the scratch is cleared away");
    looked(&skiff, 10);
    hold_ends(dir.path(), "5e55107c");
    looks(&skiff);
    let kept = ends(&skiff);
    assert!(
        !kept.contains_key("0e7c"),
        "one a look saw leave, after its carry's hour, left, though what said so was \
         cleared away before its hold ended: {kept:?}"
    );
    let line = kept_line(dir.path(), "0e7c").expect("the one that left is kept");
    assert!(
        line["why"].is_null() && line["until"].is_string(),
        "as having left, and as no end: {line}"
    );
}

// A session may hand over with no carry kept here, as one the
// harness moves does: only its presence names the quest it leaves
// under, and that presence is gone by the look that could read its
// done file. The node keeps the quest it last named, and looks
// there.
#[tokio::test]
async fn a_leaving_is_found_under_the_quest_a_session_last_named_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let _let_go = joined_hold(dir.path(), &store, "5e551086", ("0e86", "0e87"));
    let wake = dir.path().join("held").join("5e551086.wake");
    runs_here(&store, "0e86", &json!({"wake": wake, "quest": QUEST}));
    looked(&skiff, 40);

    // It leaves half an hour ago with no carry ordered here: it
    // writes its done file, and its presence goes.
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    let left = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(30);
    let done = json!({"session": "0e86", "at": left.to_string()});
    fs::write(handover.join("0e86.done.json"), done.to_string()).expect("done");
    store
        .remove_own_presence("0e86")
        .expect("its presence goes");
    looked(&skiff, 29);
    fs::remove_dir_all(&scratch).expect("the scratch is cleared away");
    looked(&skiff, 10);
    hold_ends(dir.path(), "5e551086");
    looks(&skiff);
    let kept = ends(&skiff);
    assert!(
        !kept.contains_key("0e86"),
        "one a look saw leave, found by the quest it last named, left: {kept:?}"
    );
    let line = kept_line(dir.path(), "0e86").expect("the one that left is kept");
    assert!(line["why"].is_null(), "as no end: {line}");
}

/// Skiff's node over `dir` as one started there is, but yet to
/// look: its first look is the first a test has it take, so a test
/// can say the node began looking long ago.
pub(super) fn yet_to_look(dir: &Path, store: &Memory) -> Shared<Memory> {
    let first = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(48);
    let line = json!({"first": first.to_string()});
    fs::write(dir.join("lost-asked-work.jsonl"), format!("{line}\n")).expect("kept");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir, store.clone(), None, processes);
    skiff.held = dir.join("held");
    skiff
}

/// The scratch folder of quests in `dir`, made: a node reads a
/// handover only under one it can open.
pub(super) fn scratch_in(dir: &Path) -> PathBuf {
    let scratch = dir.join("scratch");
    fs::create_dir_all(&scratch).expect("the scratch folder");
    scratch
}

/// Has skiff look every four minutes from `from` minutes ago to
/// `to` minutes ago, as a node that never stops looking does: one
/// that looked no more than a few minutes apart watched all the
/// while.
pub(super) fn looked_through(skiff: &Shared<Memory>, from: i64, to: i64) {
    let mut minutes = from;
    while minutes >= to {
        looked(skiff, minutes);
        minutes -= 4;
    }
}

// What purges trees takes an end only by the rules it was noted by,
// and frees no tree on an end the node judged by the last look
// alone. An end of a session this node saw running, every look
// since reading all it needs, says so by a word of its own.
#[tokio::test]
async fn an_end_of_a_session_this_node_watched_says_its_leaving_was_watched() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.scratch = Some(scratch_in(dir.path()));
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e7e", &json!({}));
    looked_through(&skiff, 20, 16);
    assert!(ended(&skiff).is_empty(), "none ended while it runs");

    // Its process goes, in no hold.
    session(&store, "0e7e", false, 15, &json!({}));
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e7e").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen", "leaving"])),
        "one the node saw running, and watched since, ended by all three: {line}"
    );
}

// Our round on this word (council-20261209T023645169-000037, F3 and
// F5): a look that couldn't read all it needs takes the word from
// every session, one it saw running among them, since a session
// writes its done file while it still runs. It is said again of one
// the node sees running long enough after: more than the quarter
// hour what says a session left counts back from.
#[tokio::test]
async fn a_session_seen_running_long_after_a_look_that_couldnt_read_is_watched_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.scratch = Some(scratch_in(dir.path()));
    looked_through(&skiff, 90, 62);
    runs_here(&store, "0e8a", &json!({}));
    let blind = dir.path().join("unread");
    fs::write(&blind, "").expect("a file where a folder is read");
    let parked = std::mem::replace(&mut skiff.parked, blind);
    looked(&skiff, 60);
    skiff.parked = parked;
    looked_through(&skiff, 56, 28);

    // Its process goes, in no hold.
    session(&store, "0e8a", false, 25, &json!({}));
    looked_through(&skiff, 24, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e8a").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen", "leaving"])),
        "seen running half an hour past the look that couldn't read: {line}"
    );
}

// The other side of that word: an end is said watched of no session
// this node never saw running, as one that ended before the node
// started, nor of one it couldn't read at a look since it last ran:
// what said such a one left may have come and gone unseen. Each is
// noted by the two words, as before, which what purges trees keeps.
#[tokio::test]
async fn an_end_of_a_session_this_node_did_not_watch_says_no_leaving() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e7f", false, 40, &json!({}));
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.scratch = Some(scratch_in(dir.path()));
    looked_through(&skiff, 60, 32);
    runs_here(&store, "0e80", &json!({}));
    looked(&skiff, 28);

    // The second one's process goes, and the look after can't read
    // which sessions are parked.
    session(&store, "0e80", false, 26, &json!({}));
    let blind = dir.path().join("unread");
    fs::write(&blind, "").expect("a file where a folder is read");
    let parked = std::mem::replace(&mut skiff.parked, blind);
    looked(&skiff, 24);
    skiff.parked = parked;
    looked_through(&skiff, 20, 0);
    looks(&skiff);
    for unwatched in ["0e7f", "0e80"] {
        let line = kept_line(dir.path(), unwatched).expect("its end is kept");
        assert_eq!(
            (&line["why"], &line["by"]),
            (&json!("ended"), &json!(["own", "seen"])),
            "{unwatched}: ended, by the two words and no more: {line}"
        );
    }
}

// Nor is it said by a node that shares no quests, which has no
// scratch folders to read a handover in and so sees no session leave
// by a done file: its ends say the two words, though it saw the
// session running and every look since read all it could.
#[tokio::test]
async fn a_node_that_reads_no_handover_says_no_leaving_of_an_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    assert!(skiff.scratch.is_none(), "it shares no hyphae");
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e85", &json!({}));
    looked_through(&skiff, 20, 16);
    session(&store, "0e85", false, 15, &json!({}));
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e85").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen"])),
        "ended, by the two words and no more: {line}"
    );
}

// Nor of a session the node last saw running as it started: what
// says a session left counts from a quarter of an hour before that,
// and no look of this node's read then.
#[tokio::test]
async fn an_end_says_no_leaving_of_a_session_last_seen_running_as_the_node_started() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.scratch = Some(scratch_in(dir.path()));
    runs_here(&store, "0e8b", &json!({}));
    looked_through(&skiff, 20, 16);
    session(&store, "0e8b", false, 15, &json!({}));
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e8b").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen"])),
        "ended, by the two words and no more: {line}"
    );
}

// Our round on this word (council-20261209T023645169-000037, F3 and
// F26): nor of a session that a look that couldn't read all it needs
// saw running, where the node didn't see it running long enough
// after: it may have written its done file by then, and that look
// read none.
#[tokio::test]
async fn an_end_says_no_leaving_of_a_session_a_look_that_couldnt_read_saw_running() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.scratch = Some(scratch_in(dir.path()));
    looked_through(&skiff, 60, 32);
    runs_here(&store, "0e8c", &json!({}));
    looked(&skiff, 28);
    let blind = dir.path().join("unread");
    fs::write(&blind, "").expect("a file where a folder is read");
    let parked = std::mem::replace(&mut skiff.parked, blind);
    looked(&skiff, 24);
    skiff.parked = parked;
    looked(&skiff, 20);
    session(&store, "0e8c", false, 18, &json!({}));
    looked_through(&skiff, 16, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e8c").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen"])),
        "ended, by the two words and no more: {line}"
    );
}

// Our round on this word (000037, F16): nor of a session the node
// stopped looking at for longer than a node does, as one stalled or
// asleep with its machine: what said the session left may have come
// and gone meanwhile, and the looks either side read all they could.
#[tokio::test]
async fn an_end_says_no_leaving_of_a_session_the_node_stopped_looking_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.scratch = Some(scratch_in(dir.path()));
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e8e", &json!({}));
    looked_through(&skiff, 20, 16);
    session(&store, "0e8e", false, 15, &json!({}));
    // No look for eight minutes.
    looked_through(&skiff, 8, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e8e").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen"])),
        "ended, by the two words and no more: {line}"
    );
}

// The node keeper's row on this word (d90ae582, b) and our round
// (000037, F2, F9, F14 and F23): a look reads all it needs only where
// it reads the done file and the start's mark too. Where something
// stands at either's name that reads as none, as a folder does or a
// file the account can't open, the look can't say that session
// didn't leave, so its end says the two words and no more.
#[tokio::test]
async fn an_end_says_no_leaving_where_a_look_left_a_done_file_or_a_mark_unread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = scratch_in(dir.path());
    skiff.scratch = Some(scratch.clone());
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e88", &json!({"quest": QUEST}));
    runs_here(&store, "0e8d", &json!({"quest": QUEST}));
    looked_through(&skiff, 20, 16);

    // Their processes go, and what stands at the name of one's done
    // file and of the other's start's mark is a folder.
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(handover.join("0e88.done.json")).expect("a folder there");
    fs::create_dir_all(handover.join("0e8d.started")).expect("a folder there");
    for gone in ["0e88", "0e8d"] {
        session(&store, gone, false, 15, &json!({"quest": QUEST}));
    }
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    for unread in ["0e88", "0e8d"] {
        let line = kept_line(dir.path(), unread).expect("its end is kept");
        assert_eq!(
            (&line["why"], &line["by"]),
            (&json!("ended"), &json!(["own", "seen"])),
            "{unread}: ended, by the two words and no more: {line}"
        );
    }
}

// Our round on the follow-up to the mend
// (council-20261209T012833514-000036, F3, F10 and F15): a session
// that came back and ran here in no hold inside its carry's hour,
// then went, is kept as having left when the hold that still names
// it ends, as one seen in its hold so is.
#[tokio::test]
async fn a_holds_end_is_no_word_of_a_session_seen_outside_it_inside_its_carrys_hour() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let _let_go = joined_hold(dir.path(), &store, "5e551081", ("0e81", "0e82"));
    looked(&skiff, 180);
    carried_away(&skiff, "0e81", 120);
    store
        .remove_own_presence("0e81")
        .expect("its presence goes");
    looked(&skiff, 115);

    // It is back inside its carry's hour, in no hold, and then gone
    // again; the hold ends past that hour (our round 000037, F7: so
    // the outcome rests on when the node saw it running).
    runs_here(&store, "0e81", &json!({}));
    looked(&skiff, 70);
    store
        .remove_own_presence("0e81")
        .expect("its presence goes");
    hold_ends(dir.path(), "5e551081");
    looks(&skiff);
    let kept = ends(&skiff);
    assert!(
        !kept.contains_key("0e81"),
        "one seen running here inside its carry's hour left by it: {kept:?}"
    );
    let line = kept_line(dir.path(), "0e81").expect("the one carried away is kept");
    assert!(line["why"].is_null(), "as no end: {line}");
}

// The same round (F7): a look that can't read the carries still
// takes in when it saw a session running here in no hold, so one
// seen so past its carry's hour only by such a look ends with the
// hold that names it, and is not kept as having left by an older
// time.
#[tokio::test]
async fn a_look_that_cant_read_the_carries_still_sees_who_runs_in_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let _let_go = joined_hold(dir.path(), &store, "5e551083", ("0e83", "0e84"));
    looked(&skiff, 180);
    carried_away(&skiff, "0e83", 120);
    store
        .remove_own_presence("0e83")
        .expect("its presence goes");
    looked(&skiff, 100);

    // Back in no hold, seen only by a look that can't read the
    // carries, and gone again before they read.
    let blind = dir.path().join("unread");
    fs::create_dir(&blind).expect("a folder where a file is read");
    let carries = std::mem::replace(&mut skiff.carries, blind);
    runs_here(&store, "0e83", &json!({}));
    looked(&skiff, 30);
    store
        .remove_own_presence("0e83")
        .expect("its presence goes");
    skiff.carries = carries;
    hold_ends(dir.path(), "5e551083");
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e83"],
        "one seen running here past its carry's hour, by a look that couldn't read \
         the carries, ended with the hold that names it"
    );
}

// Our rounds on the mend (councils 000031 and 000032): a look that
// can note no end, as one that can't read which sessions are parked
// or one that can't read the carries, still sees who runs in a hold.
// When each was last seen running is taken in at those looks too:
// one that came back from a carry and was seen running only by such
// looks ended with its hold, as before, and is not kept as having
// left by a time from before them. Another that ended before them
// shows the look in the middle noted none.
#[tokio::test]
async fn a_look_that_can_note_no_end_still_sees_who_runs_in_a_hold() {
    for unread in ["the marks of parked sessions", "the carries"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        began(dir.path(), 2);
        let store = Memory::default();
        let held = dir.path().join("held");
        let mut skiff = started(dir.path(), &store);
        skiff.carries = dir.path().join("carries.jsonl");
        let (holder, program) = holds_for_real(&held, "5e551077");
        let _let_go = LetGo(vec![holder, program]);
        runs_here(&store, "0e77", &json!({"wake": held.join("5e551077.wake")}));
        looked(&skiff, 180);
        carried_away(&skiff, "0e77", 120);

        // A file where a folder is read, or a folder where a file
        // is, from here until the hold has ended.
        let blind = dir.path().join("unread");
        let read = if unread == "the carries" {
            fs::create_dir(&blind).expect("a folder where a file is read");
            std::mem::replace(&mut skiff.carries, blind)
        } else {
            fs::write(&blind, "").expect("a file where a folder is read");
            std::mem::replace(&mut skiff.parked, blind)
        };
        session(&store, "0e79", false, 40, &json!({}));
        looked(&skiff, 30);
        assert!(
            ended(&skiff).is_empty(),
            "a look that can't read {unread} notes no end"
        );
        store
            .remove_own_presence("0e77")
            .expect("its presence goes");
        hold_ends(dir.path(), "5e551077");
        if unread == "the carries" {
            skiff.carries = read;
        } else {
            skiff.parked = read;
        }
        looks(&skiff);
        assert_eq!(
            ended(&skiff),
            ["0e77", "0e79"],
            "one seen running in its hold after its carry's hour, by a look that \
             couldn't read {unread}, ended with that hold"
        );
    }
}

// Which session is away on a carry can't be told while the carries
// can't be read, so none is noted as ended until they read.
#[tokio::test]
async fn no_end_is_noted_while_the_carries_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    fs::create_dir(&skiff.carries).expect("a folder where the carries are read");
    session(&store, "0e51", false, 0, &json!({}));
    looks(&skiff);
    assert!(
        ended(&skiff).is_empty(),
        "none is noted while they can't be read"
    );
    fs::remove_dir(&skiff.carries).expect("the folder goes");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e51"], "and it is once they read");
}

// An end is kept thirty days from when it was first seen, and a line
// of the file that reads as no end is passed over. One that left
// never lapses into an end while it is still seen here.
#[tokio::test]
async fn an_end_is_kept_thirty_days() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seen = |days: i64| {
        (jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days)).to_string()
    };
    let lines = [
        json!({"began": seen(40)}),
        json!({"session": "0e81", "since": seen(29), "at": seen(29), "why": "ended"}),
        json!({"session": "0e82", "since": seen(31), "at": seen(31), "why": "ended"}),
        json!({"session": "0e83", "since": seen(1), "at": seen(1)}),
        json!({"session": "0e84", "since": seen(31), "at": seen(31), "left": seen(31)}),
    ];
    let kept = lines.map(|line| line.to_string()).join("\n");
    fs::write(
        dir.path().join("ends-work.jsonl"),
        format!("{kept}\nno line\n"),
    )
    .expect("kept");
    // One kept as having left that long ago is still seen ended here.
    let store = Memory::default();
    session(&store, "0e84", false, 31 * 24 * 60, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(
        ended(&skiff),
        ["0e81"],
        "the one seen twenty-nine days ago, not the one seen thirty-one, nor a line that \
         says neither that it ended nor that it left, nor one that left however long ago"
    );
}

// HBZALA (9831b5e6) and our round on #1673 (F1, F17, F20, F25): a
// line kept says what was so at the last look, a minute old at most,
// and its session may stand again since. None is told as ended that
// runs, or said something more, as it is asked.
#[tokio::test]
async fn an_end_is_told_of_no_session_that_stands_otherwise_as_it_is_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e52"], "both ended at the look");

    // One runs again and the other says something more, and the node
    // has heard so but not looked since.
    session(&store, "0e51", true, 0, &json!({}));
    session(&store, "0e52", false, 0, &json!({"busy": true}));
    skiff.read_sessions();
    assert!(
        ended(&skiff).is_empty(),
        "neither is told as ended before the node looks again"
    );
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e52"],
        "the one that ended again is, once the node saw it so"
    );
}

// The same round (F1, F17): while the carries couldn't be read the
// look stopped, and what it had kept went on being told, of sessions
// that may have stood again or left since.
#[tokio::test]
async fn no_end_is_told_after_a_look_that_could_not_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    looks(&skiff);
    let since = ends(&skiff)["0e51"]["since"].clone();
    assert!(since.is_string(), "it is told while all reads");

    fs::create_dir(&skiff.carries).expect("a folder where the carries are read");
    looks(&skiff);
    assert!(
        ended(&skiff).is_empty(),
        "what was kept is told no more while who is away can't be read"
    );
    fs::remove_dir(&skiff.carries).expect("the folder goes");
    looks(&skiff);
    assert_eq!(
        ends(&skiff)["0e51"]["since"],
        since,
        "and is again once it reads, since when it was first seen"
    );
}

// The same round (F2, F12, F19, F27): what says a session left is
// kept in the record's file alone once its handover is cleared, so a
// file new, lost or unreadable knows nothing of who left before it,
// and none that last said anything before it began is ever an end.
#[tokio::test]
async fn a_session_from_before_the_record_began_is_never_an_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    session(&store, "0e41", false, 5, &json!({}));
    let skiff = started(dir.path(), &store);
    assert!(
        ended(&skiff).is_empty(),
        "nothing is known of one that last said anything before the record began"
    );
    session(&store, "0e42", false, 0, &json!({}));
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e42"], "one that ends after it began is");
    drop(skiff);

    // The file can be read no more: a node started again begins
    // anew, and knows nothing of the one the last node noted.
    let file = dir.path().join("ends-work.jsonl");
    fs::remove_file(&file).expect("the file goes");
    fs::create_dir(&file).expect("a folder in its place");
    let again = started(dir.path(), &store);
    assert!(
        ended(&again).is_empty(),
        "a record that can't be read says ended of none from before it"
    );
}

// The same round (F6, F9): a session that went on says something on
// the machine it went to each minute, which is no cause to write the
// file again; and an end stands from when it was first seen.
#[tokio::test]
async fn a_look_that_sees_nothing_new_keeps_since_and_writes_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&held, "5e551072");
    let_go.0.extend([holder, program]);
    let says = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string(),
                      "owner": {"pid": std::process::id()},
                      "wake": held.join("5e551072.wake")});
    store.start_here("0e72", says, true);
    session(&store, "0e51", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    // Its hold ends, and it stands on kestrel after.
    fs::remove_file(held.join("5e551072.json")).expect("its record goes");
    ended_here(
        dir.path(),
        "5e551072",
        0,
        &json!({"code": 0, "asked": true}),
    );
    store
        .remove_own_presence("0e72")
        .expect("its presence goes");
    let there = |seconds: i64| {
        let at = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(seconds);
        json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
               "busy": false, "state": "listening", "at": at.to_string()})
    };
    store.start_elsewhere("0e72", "kestrel", there(5));
    looks(&skiff);
    let file = dir.path().join("ends-work.jsonl");
    let kept = fs::read_to_string(&file).expect("the file");
    assert!(
        kept.contains("0e72"),
        "the one that went on is kept: {kept}"
    );
    let since = ends(&skiff)["0e51"]["since"].clone();

    // It works on there, saying so a minute later.
    store.start_elsewhere("0e72", "kestrel", there(65));
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e51"], "the one that ended is told still");
    assert_eq!(
        ends(&skiff)["0e51"]["since"],
        since,
        "since when it was first seen"
    );
    assert_eq!(
        fs::read_to_string(&file).expect("the file"),
        kept,
        "nothing it keeps moved, so nothing is written"
    );
}

// The same round (F11, F21, F28): which sessions are parked to be
// woken was read so that anything unread passed for no park. A park
// the node marked beside its hold stands whatever reads of the hold,
// and none is told while the holds can't be listed.
#[tokio::test]
async fn a_park_is_no_end_where_its_hold_or_the_holds_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e53", false, 0, &json!({"state": "parked"}));
    let held = dir.path().join("held");
    fs::create_dir_all(&held).expect("the holds' folder");
    fs::write(held.join("5e551053.kept"), "0e53\n").expect("the node's mark of its park");
    let skiff = started(dir.path(), &store);
    assert!(
        ended(&skiff).is_empty(),
        "the node's own mark says it kept that park, though no hold reads"
    );

    session(&store, "0e51", false, 0, &json!({}));
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e51"], "one that ended is told");
    fs::remove_dir_all(&held).expect("the holds go");
    fs::write(&held, "no folder").expect("a file where the holds are listed");
    looks(&skiff);
    assert!(
        ended(&skiff).is_empty(),
        "none is told while the holds can't be listed"
    );
}

// The same round (F18, F26): a write that failed was never tried
// again until some other line changed, so a node started again read
// a file behind what the last one knew.
#[tokio::test]
async fn a_file_that_could_not_be_written_is_written_at_the_next_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    let file = dir.path().join("ends-work.jsonl");
    let _ = fs::remove_file(&file);
    fs::create_dir(&file).expect("a folder where the file is written");
    fs::write(file.join("held"), "so it can't be replaced").expect("something in it");
    session(&store, "0e51", false, 0, &json!({}));
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e51"], "it is kept for this node's life");

    fs::remove_dir_all(&file).expect("the folder goes");
    looks(&skiff);
    let kept = fs::read_to_string(&file).unwrap_or_default();
    assert!(
        kept.contains("0e51"),
        "what a failed write left behind is written at the next look: {kept:?}"
    );
}

// The same round (F29): a carry stands ordered while its session
// works on to where it can leave, up to half an hour before it is
// called stuck, so one that said something forty minutes after its
// carry was ordered left by it all the same, as the record of ends
// told to orchestrators takes a carry for an hour.
#[tokio::test]
async fn a_carry_holds_its_session_as_left_for_an_hour_after_it_was_ordered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let quest = json!({"quest": QUEST});
    session(&store, "0e66", false, 0, &quest);
    session(&store, "0e67", false, 0, &quest);
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    for (carried, minutes) in [("0e66", 40), ("0e67", 120)] {
        let ordered = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
        let carry = json!({"at": ordered.to_string(), "by": "person", "session": carried,
                           "address": carried.to_ascii_uppercase(), "quest": QUEST,
                           "from": "skiff", "to": "kestrel"});
        ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    }
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e67"],
        "the one that said something two hours after its carry came back or never \
         left; the one inside the hour left by it"
    );
}

// Our round on #1673 (F10): a session coming back through a turn,
// waiting for it or let through with its pi yet to say it runs, is
// coming back, and no end.
#[tokio::test]
async fn a_session_coming_back_through_a_turn_is_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e55", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e55"], "both ended");
    let sessions = skiff.lock().state.sessions();
    let _asked = {
        let mut inner = skiff.lock();
        inner
            .turns
            .ask("0e55", &sessions, tokio::time::Instant::now())
    };
    assert!(skiff.lock().turns.holds("0e55"), "it has its turn");
    assert_eq!(ended(&skiff), ["0e51"], "so it is no end as it is asked");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e51"], "nor once the node looked");
}

// The same round (F14, F15): the done file a session wrote as it
// left says it left with no mark of its start beside it, and a carry
// ordered after one the session refused is one it may have taken.
#[tokio::test]
async fn a_done_file_alone_and_a_carry_after_one_refused_each_say_it_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let quest = json!({"quest": QUEST});
    session(&store, "0e51", false, 5, &quest);
    session(&store, "0e68", false, 5, &quest);
    session(&store, "0e69", false, 5, &quest);
    let mut skiff = started(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    let done = json!({"session": "0e68"});
    fs::write(handover.join("0e68.done.json"), done.to_string()).expect("done");
    let carry = |minutes: i64| {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
        let carry = json!({"at": at.to_string(), "by": "person", "session": "0e69",
                           "address": "0E69", "quest": QUEST, "from": "skiff",
                           "to": "kestrel"});
        ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
        at
    };
    let first = carry(20);
    let refusal = json!({"session": "0e69", "why": "it holds a lease",
                         "at": (first + jiff::SignedDuration::from_mins(1)).to_string()});
    fs::write(handover.join("0e69.refused.json"), refusal.to_string()).expect("a refusal");
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e69"],
        "the one that refused its carry ended; the one that wrote a done file left"
    );
    carry(10);
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51"],
        "a carry ordered after the one it refused is one it may have left by"
    );
}

// Our round on #1687 (F1, F2, F21, F24): a node holds one presence a
// session, so once another machine says anything of a session kept
// as ended here, nothing here says how it stands: parked there to be
// woken, running there with that machine out of reach, or named by a
// stub another machine relayed, it passed for ended still. It went
// on, and is no end here though that machine forgets it later.
#[tokio::test]
async fn an_end_is_told_of_no_session_another_machine_says_anything_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    for id in ["0e51", "0e52", "0e53"] {
        session(&store, id, false, 0, &json!({}));
    }
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e52", "0e53"], "each ended");

    // One is parked on kestrel, and a stub kestrel relayed names the
    // next as tern's; the node has heard so but not looked since.
    let there = |id: &str, more: &Value| {
        let mut says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                              "groups": [], "busy": false,
                              "at": jiff::Timestamp::now().to_string()});
        for (key, value) in more.as_object().into_iter().flatten() {
            says[key] = value.clone();
        }
        says
    };
    store.start_elsewhere(
        "0e51",
        "kestrel",
        there("0e51", &json!({"state": "parked"})),
    );
    let stub = there("0e52", &json!({"relayedFrom": "kestrel"}));
    store.start_elsewhere("0e52", "tern", stub);
    skiff.read_sessions();
    assert_eq!(ended(&skiff), ["0e53"], "neither is ended as it is asked");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e53"], "nor once the node looked");

    // Kestrel forgets the one parked there: nothing says it ended.
    store
        .remove_presence("0e51", "kestrel")
        .expect("its presence goes");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e53"], "it went on, and is no end here");
}

// The same round (F3, F32): a reading of the presences that came up
// short says nothing of the sessions it left out, and each may stand
// as it did. None is told from one, nor noted by one.
#[tokio::test]
async fn no_end_is_told_while_the_presences_read_short() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e52"], "both ended");

    store.refuse_presences(&["0e52"]);
    skiff.read_sessions();
    assert!(ended(&skiff).is_empty(), "none as it is asked");
    session(&store, "0e54", false, 0, &json!({}));
    looks(&skiff);
    assert!(ended(&skiff).is_empty(), "nor once the node looked");

    store.refuse_presences(&[]);
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e52", "0e54"],
        "each is once every presence reads"
    );
}

// The same round (F4, F23, F36): a record that began later than the
// node's clock reads, as one whose clock went back does, began then
// all the same. Moved back to the clock's reading, it would take a
// session that left before it truly began for one it knows of.
#[tokio::test]
async fn a_record_that_began_past_the_clock_notes_none_until_then() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), -1);
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    session(&store, "0e51", false, 0, &json!({}));
    looks(&skiff);
    assert!(
        ended(&skiff).is_empty(),
        "one that last spoke before the record began is never noted"
    );
}

// HBZALA (20de1259) and the same round (F43): the file is the node
// account's to write, and a line laid there that says a session
// ended, of one that last said anything before the file began, says
// what the record can't know.
#[tokio::test]
async fn an_end_the_file_says_of_before_it_began_is_not_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seen = |days: i64| {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days);
        at.to_string()
    };
    let lines = [
        json!({"began": seen(2)}),
        json!({"session": "0e58", "since": seen(1), "at": seen(1), "why": "ended"}),
        json!({"session": "0e59", "since": seen(5), "at": seen(3), "why": "ended"}),
    ];
    let said: String = lines.iter().map(|line| line.to_string() + "\n").collect();
    fs::write(dir.path().join("ends-work.jsonl"), said).expect("the file");
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    assert_eq!(
        ended(&skiff),
        ["0e58"],
        "the one from since it began is told, and not the one from before"
    );
}

// Our round on #1687 (F22): another machine's word of when it last
// heard a session is that machine's to write, and a time no clock
// reaches, said of one this node saw end, stops no look: it says the
// session left, as any word of it standing there does.
#[tokio::test]
async fn a_time_past_any_clock_said_of_a_session_stops_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&held, "5e551072");
    let_go.0.extend([holder, program]);
    let says = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string(),
                      "owner": {"pid": std::process::id()},
                      "wake": held.join("5e551072.wake")});
    store.start_here("0e72", says, true);
    let skiff = started(dir.path(), &store);
    // Its hold ends, and kestrel says it stands there at the last
    // time there is.
    fs::remove_file(held.join("5e551072.json")).expect("its record goes");
    ended_here(
        dir.path(),
        "5e551072",
        0,
        &json!({"code": 0, "asked": true}),
    );
    store
        .remove_own_presence("0e72")
        .expect("its presence goes");
    let there = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                       "busy": false, "state": "listening",
                       "at": jiff::Timestamp::MAX.to_string()});
    store.start_elsewhere("0e72", "kestrel", there);
    session(&store, "0e51", false, 0, &json!({}));
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51"],
        "the look went on, and the one that went on is no end"
    );
}

// Our round on the word `leaving`
// (council-20261209T033502624-000038, F24): the command always names
// a scratch folder of quests, so a node whose folder is absent, as
// on a machine where no quest was ever loaded, or one it can't open,
// read every handover as empty and said the word. A look that can't
// open that folder read no handover: its ends say the two words.
#[tokio::test]
async fn a_node_whose_scratch_folder_cant_be_opened_says_no_leaving_of_an_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    skiff.scratch = Some(dir.path().join("no-such-scratch"));
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e98", &json!({}));
    looked_through(&skiff, 20, 16);
    session(&store, "0e98", false, 15, &json!({}));
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e98").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen"])),
        "ended, by the two words and no more: {line}"
    );
}

// The same round (F2): a session's presence may stand and name its
// quest no more, as one whose process went does, and the quest it
// named before was read under only once that presence was gone. So
// a done file there the node couldn't read went unseen, and the end
// said the word. The quest a presence last named is read under
// whatever the presence says since.
#[tokio::test]
async fn a_done_file_is_looked_for_under_the_quest_a_standing_presence_named_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e99", &json!({"quest": QUEST}));
    looked_through(&skiff, 20, 16);

    // Its process goes, its presence naming no quest now, and what
    // stands at its done file's name is a folder.
    fs::create_dir_all(handover.join("0e99.done.json")).expect("a folder there");
    session(&store, "0e99", false, 15, &json!({}));
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e99").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen"])),
        "ended, by the two words and no more: {line}"
    );
}

// Our round on the word `leaving`
// (council-20261209T033502624-000038, F1 and F10): the word is said
// of a session that names a quest, whose handover the node reads and
// finds nothing of that session in, another's done file beside: so a
// reading that took every handover as unread would be seen.
#[tokio::test]
async fn an_end_of_a_watched_session_that_names_a_quest_says_its_leaving_was_watched() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    let scratch = scratch_in(dir.path());
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    let done = json!({"session": "0e9b", "at": jiff::Timestamp::now().to_string()});
    fs::write(handover.join("0e9b.done.json"), done.to_string()).expect("another's done file");
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e9a", &json!({"quest": QUEST}));
    looked_through(&skiff, 20, 16);
    session(&store, "0e9a", false, 15, &json!({"quest": QUEST}));
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    let line = kept_line(dir.path(), "0e9a").expect("its end is kept");
    assert_eq!(
        (&line["why"], &line["by"]),
        (&json!("ended"), &json!(["own", "seen", "leaving"])),
        "its handover read, and nothing of it there: {line}"
    );
}

// The same round (F4 and F14): a reading of the presences that came
// up short says nothing of the sessions it left out, so what is kept
// of one it left out, when the node last saw it running, is kept.
#[tokio::test]
async fn a_short_reading_of_the_presences_lets_go_of_no_session_seen_running() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.carries = dir.path().join("carries.jsonl");
    runs_here(&store, "0e9c", &json!({}));
    looked(&skiff, 8);
    let seen = skiff.ran.spoke("0e9c");
    assert!(seen.is_some(), "seen running in no hold");

    store.refuse_presences(&["0e9c"]);
    looked(&skiff, 4);
    assert_eq!(
        skiff.ran.spoke("0e9c"),
        seen,
        "kept through a short reading"
    );
    store.refuse_presences(&[]);
    store
        .remove_own_presence("0e9c")
        .expect("its presence goes");
    looked(&skiff, 0);
    assert_eq!(skiff.ran.spoke("0e9c"), None, "and let go by a whole one");
}
