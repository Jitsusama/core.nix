//! Every session a node saw end for good, kept whatever its quest and
//! past the node's own life: one that ended here, unparked or parked
//! with nothing left to wake it, and on a room the one a hold that is
//! over ran; never one that stands here again, nor one that left for
//! another machine.

use super::told_lost::{ended_here, started};
use super::*;

/// A quest a session here works on.
const QUEST: &str = "QEST-20261115-HARBOR";

/// The ends skiff's node keeps, as the daemon interface lists the
/// kind, by the session each names.
fn ends(skiff: &Shared<Memory>) -> BTreeMap<String, Value> {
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
fn ended(skiff: &Shared<Memory>) -> Vec<String> {
    ends(skiff).into_keys().collect()
}

/// Stands the session `id` in `store` as one of skiff's, its process
/// living or gone, last heard `minutes` ago and saying `more` besides.
fn session(store: &Memory, id: &str, lives: bool, minutes: i64, more: &Value) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let mut says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": at.to_string(), "owner": {"pid": 4242}});
    for (key, value) in more.as_object().into_iter().flatten() {
        says[key] = value.clone();
    }
    store.start_here(id, says, lives);
}

/// Has `skiff` read its sessions and look at them as it does each
/// minute.
fn looks(skiff: &Shared<Memory>) {
    skiff.read_sessions();
    skiff.tell_idle();
}

// On 8 December 2026 nothing said when the session a tree was cut
// for was gone: the record of ends tells one only while its quest
// goes on and names an orchestrator, and forgets it in a day.
#[tokio::test]
async fn a_session_that_ended_here_is_kept_whatever_its_quest_and_past_the_nodes_life() {
    let dir = tempfile::tempdir().expect("a temporary folder");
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
    let settled = |at| first.ends.ended(at, ended::SETTLED_AFTER).len();
    assert_eq!(settled(now), 0, "it hasn't settled as it is first seen");
    let later = now + jiff::SignedDuration::from_mins(11);
    assert_eq!(settled(later), 1, "and has ten minutes on");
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
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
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
        assert!(line["left"].is_string(), "it left: {line}");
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

// A room's node lets a seat's presence go as its hold ends, so no
// presence there says a session ended: what its holder kept of the
// end names the hold, and the node the session it last saw run in
// it. One that stands on another machine by that machine's own word
// went on.
#[tokio::test]
async fn a_hold_that_is_over_names_the_session_it_ran_as_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let seat = |id: &str, hold: &str| {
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
        seat(id, hold);
    }
    let skiff = started(dir.path(), &store);
    assert!(ended(&skiff).is_empty(), "neither ended while it runs");

    // Each hold ends as asked, and the node lets its presence go; the
    // second seat stands on kestrel after, as one carried there does.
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

// Which session is away on a carry can't be told while the carries
// can't be read, so none is noted as ended until they read.
#[tokio::test]
async fn no_end_is_noted_while_the_carries_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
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
