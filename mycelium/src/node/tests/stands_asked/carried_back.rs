//! A session carried from a worker machine and brought back there
//! by a start that names it. What said it left outlives its coming
//! back: its carry's order for an hour, and the done file it wrote
//! and the mark that the other machine started it until its
//! hypha's handover is cleared away. The hold it came back into
//! began after each of them, so none of them says it left that
//! hold: its end there is answered as an end, and a carry from
//! there is answered by what was said since.

use super::super::every_end_known::{minted, said_in, worker_machine};
use super::*;

/// A time `minutes` ago.
fn ago(minutes: i64) -> jiff::Timestamp {
    jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes)
}

/// Skiff as a worker machine's node over `dir`, reading its carries
/// and the handover its sessions of [`QUEST`] write, which is made.
fn carrying(dir: &Path, store: &Memory) -> (Shared<Memory>, PathBuf) {
    let mut skiff = worker_machine(dir, store);
    skiff.carries = dir.join("carries.jsonl");
    let scratch = dir.join("scratch");
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.hostname);
    fs::create_dir_all(&handover).expect("the handover");
    (skiff, handover)
}

/// Lays what a carry of `session` from skiff to `to` leaves there:
/// its order, kept `ordered` minutes ago, and in `handover` the
/// done file the session wrote a minute after, saying so.
pub(super) fn ordered_away(
    skiff: &Shared<Memory>,
    handover: &Path,
    (session, to): (&str, &str),
    ordered: i64,
) {
    let carry = json!({"at": ago(ordered).to_string(), "by": "person", "session": session,
                       "address": "0E99", "quest": QUEST, "from": "skiff", "to": to});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    let done = json!({"session": session, "at": ago(ordered - 1).to_string()});
    fs::write(
        handover.join(format!("{session}.done.json")),
        done.to_string(),
    )
    .expect("its done file");
}

/// Lays in `handover` the mark that `machine` started `session`,
/// written `minutes` ago.
pub(super) fn marked_started(handover: &Path, session: &str, machine: &str, minutes: u64) {
    let mark = handover.join(format!("{session}.started"));
    fs::write(&mark, format!("{session}\n{machine}\nabc\n")).expect("a mark");
    let written = std::time::SystemTime::now() - Duration::from_secs(60 * minutes);
    let file = fs::File::options()
        .write(true)
        .open(&mark)
        .expect("it opens");
    file.set_modified(written).expect("its time is set");
}

/// The command a carry from kestrel starts `session` on skiff by.
fn arrival(session: &str) -> Vec<String> {
    let done = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    crate::carry::arriving(QUEST, "kestrel", "skiff", &done, None).command
}

/// Has the hold `hold` that lives in `records` say it began
/// `minutes` ago, as its holder keeps when a hold began.
fn began_ago(records: &Path, hold: &str, minutes: i64) {
    let record = records.join(format!("{hold}.json"));
    let mut kept: Value =
        serde_json::from_slice(&fs::read(&record).expect("its record")).expect("a record");
    kept["since"] = json!(ago(minutes).to_string());
    fs::write(&record, kept.to_string()).expect("its record is kept");
}

/// Ends now, as asked, the hold `hold` kept in `dir`, started by
/// `command` and begun `since` minutes ago, its presence of
/// `session` let go as a worker machine's node lets one go.
fn ends_now(
    dir: &Path,
    store: &Memory,
    (hold, command, since): (&str, &[&str], i64),
    session: &str,
) {
    fs::remove_file(dir.join("held").join(format!("{hold}.json"))).expect("its record goes");
    let how = json!({"code": 0, "asked": true, "command": command,
                     "since": ago(since).to_string()});
    ended_here(dir, hold, 0, &how);
    store
        .remove_own_presence(session)
        .expect("its presence goes");
}

/// A session begun on skiff in the hold `5e5510a1`, carried to
/// kestrel ten minutes ago and back two minutes after, by a start
/// that names it, into the hold `5e5510a2`: its id, with the look
/// at each step taken.
fn carried_and_back(
    dir: &Path,
    store: &Memory,
    (skiff, handover): (&Shared<Memory>, &Path),
    let_go: &mut LetGo,
) -> String {
    let id = minted(jiff::SignedDuration::from_mins(12), 21);
    let held = dir.join("held");
    let said = (id.as_str(), &json!({}));
    said_in((store, &held), ("5e5510a1", &["pi"]), said, let_go);
    began_ago(&held, "5e5510a1", 12);
    looks(skiff);
    ordered_away(skiff, handover, (&id, "kestrel"), 10);
    marked_started(handover, &id, "kestrel", 9);
    ends_now(dir, store, ("5e5510a1", &["pi"], 12), &id);
    looks(skiff);
    let away = stands(skiff, &[id.as_str()]);
    assert_eq!(
        away[&id],
        json!({"is": "carried", "to": "kestrel"}),
        "while it is away it is carried to the machine that started it: {away}"
    );
    let back = arrival(&id);
    let back: Vec<&str> = back.iter().map(String::as_str).collect();
    said_in((store, &held), ("5e5510a2", &back), said, let_go);
    began_ago(&held, "5e5510a2", 8);
    looks(skiff);
    let here = stands(skiff, &[id.as_str()]);
    assert_eq!(
        here[&id],
        json!({"is": "runs"}),
        "back in the hold begun for it, it runs here: {here}"
    );
    id
}

// A finder's reading on two worker machines: a session carried out,
// carried back within two minutes and ended there a quarter of an
// hour after was answered as carried to the machine it had come
// back from, and still so once its hypha's handover was cleared
// away. A reader that takes any answer but ended as one that may
// run yet then looked for it where it no longer was.
#[tokio::test]
async fn a_session_carried_back_and_ended_here_is_answered_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let store = Memory::default();
    let mut let_go = LetGo::default();
    let (skiff, handover) = carrying(dir.path(), &store);
    let id = carried_and_back(dir.path(), &store, (&skiff, &handover), &mut let_go);

    let back = arrival(&id);
    let back: Vec<&str> = back.iter().map(String::as_str).collect();
    ends_now(dir.path(), &store, ("5e5510a2", &back, 8), &id);
    looks(&skiff);
    let over = stands(&skiff, &[id.as_str()]);
    assert_eq!(
        over[&id]["is"], "ended",
        "what said it left is older than the hold it came back into: {over}"
    );
    assert_eq!(
        ended(&skiff),
        std::slice::from_ref(&id),
        "and the record of every end tells it"
    );

    // Its hypha's handover is cleared away, as a hypha put down
    // clears it.
    fs::remove_dir_all(dir.path().join("scratch")).expect("the scratch goes");
    looks(&skiff);
    let cleared = stands(&skiff, &[id.as_str()]);
    assert_eq!(
        cleared[&id]["is"], "ended",
        "nor does its carry's order alone say it left, inside its hour: {cleared}"
    );
}

// The other side: what is said after the hold it came back into
// began says it left that hold, as it says of any. One carried on
// from there is no end, and until its start elsewhere is marked
// anew the mark of the carry it came back from names no machine
// for it.
#[tokio::test]
async fn a_session_carried_back_and_carried_on_is_answered_by_what_was_said_since() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 9);
    let store = Memory::default();
    let mut let_go = LetGo::default();
    let (skiff, handover) = carrying(dir.path(), &store);
    let id = carried_and_back(dir.path(), &store, (&skiff, &handover), &mut let_go);

    // It is carried on five minutes ago, to tern, and its hold ends.
    ordered_away(&skiff, &handover, (&id, "tern"), 5);
    let back = arrival(&id);
    let back: Vec<&str> = back.iter().map(String::as_str).collect();
    ends_now(dir.path(), &store, ("5e5510a2", &back, 8), &id);
    looks(&skiff);
    let leaving = stands(&skiff, &[id.as_str()]);
    assert_eq!(
        leaving[&id],
        json!({"is": "unknown"}),
        "it left again, and nothing said since names the machine that started it: {leaving}"
    );
    assert!(ended(&skiff).is_empty(), "and it is no end");

    marked_started(&handover, &id, "tern", 3);
    looks(&skiff);
    let on = stands(&skiff, &[id.as_str()]);
    assert_eq!(
        on[&id],
        json!({"is": "carried", "to": "tern"}),
        "once its start there is marked, it is carried to that machine: {on}"
    );
}
