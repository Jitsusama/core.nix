//! Who asked an end, said with it. A hold ended as asked says so and
//! nothing of who asked: the node that passed the end on judged the
//! asker, so it keeps who that was beside the hold, and says it with
//! the end of the session that ran there, in its record of the end
//! and in its answer of how that session stands. It says it of no
//! end but the one the asker was kept of.

use super::super::every_end::{began, ends, looks};
use super::super::told_lost::{ended_here, started};
use super::super::*;

/// When each hold below is said to have begun, by its outcome.
const SINCE: &str = "2026-12-07T19:00:00Z";

/// A session that ended: its id, the hold it ran in, how that
/// hold's holder says it ended, and what lies beside that as the
/// word of who asked, where anything does.
type Ran<'a> = (&'a str, &'a str, Value, Option<Value>);

/// How a holder says a hold begun at [`SINCE`] ended as asked.
fn as_asked() -> Value {
    json!({"code": 0, "asked": true, "since": SINCE})
}

/// What a node keeps of who asked the end of a hold begun at
/// `since`: that it was `by`.
fn kept(since: &str, by: &str) -> Value {
    json!({"since": since, "by": by})
}

/// What lies in `held`, the folder of holds, as the word of who
/// asked the end of the hold `id`; nothing where nothing reads.
fn kept_beside(held: &Path, id: &str) -> Value {
    let beside = fs::read_to_string(held.join(format!("{id}.asker"))).unwrap_or_default();
    serde_json::from_str(&beside).unwrap_or_default()
}

/// Skiff's node over `dir`, having seen each of `ran` running in its
/// hold and then gone, as each says its hold ended and with what
/// lies beside it of who asked, and having looked since.
fn seen_ended(dir: &Path, ran: &[Ran<'_>]) -> Shared<Memory> {
    began(dir, 2);
    let store = Memory::default();
    let held = dir.join("held");
    let mut let_go = LetGo::default();
    for (id, hold, _, _) in ran {
        let (holder, program) = holds_for_real(&held, hold);
        let_go.0.extend([holder, program]);
        let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": held.join(format!("{hold}.wake"))});
        store.start_here(id, says, true);
    }
    let skiff = started(dir, &store);
    for (id, hold, outcome, asker) in ran {
        fs::remove_file(held.join(format!("{hold}.json"))).expect("its record goes");
        ended_here(dir, hold, 0, outcome);
        if let Some(asker) = asker {
            let beside = held.join(format!("{hold}.asker"));
            fs::write(beside, asker.to_string()).expect("who asked is kept");
        }
        store.remove_own_presence(id).expect("its presence goes");
    }
    looks(&skiff);
    skiff
}

/// What the end skiff tells of `session` says of how its hold ended
/// and of who asked that.
fn asked_by(skiff: &Shared<Memory>, session: &str) -> [Value; 2] {
    let one = ends(skiff).remove(session).unwrap_or_default();
    ["how", "asked_by"].map(|word| one[word].clone())
}

// Of 123 sessions that ended on machines no person sits at, 73 read
// as taken by a signal with nobody named as asking: each was ended
// as asked, by a cell, the person or itself, and the end said only
// that it was asked. The node that passes an end on is the one that
// proved who asked it.
#[tokio::test]
async fn an_end_asked_says_who_asked_it_as_its_node_kept_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ran = [
        ("0a61", "5e5a0061", as_asked(), Some(kept(SINCE, "KESTRL"))),
        ("0a62", "5e5a0062", as_asked(), Some(kept(SINCE, "person"))),
        ("0a63", "5e5a0063", as_asked(), Some(kept(SINCE, "itself"))),
        ("0a64", "5e5a0064", as_asked(), None),
    ];
    let skiff = seen_ended(dir.path(), &ran);
    let said = [
        ("0a61", json!("KESTRL"), "a cell, by its address"),
        ("0a62", json!("person"), "the person"),
        ("0a63", json!("itself"), "a process in the hold itself"),
        ("0a64", Value::Null, "nobody the node kept"),
    ];
    for (id, by, who) in &said {
        assert_eq!(
            asked_by(&skiff, id),
            [json!("asked"), by.clone()],
            "{id}: ended as asked, by {who}"
        );
    }

    // What purges and what draws a session that ended asks how it
    // stands by its id, so that answer says the same.
    let asked =
        serde_json::from_value(json!({"Stands": ["0a61", "0a64"]})).expect("an ask the node knows");
    let stands = serde_json::to_value(skiff.answer(asked)).expect("an answer");
    let stands = &stands["Ok"]["Stands"];
    let of = |id: &str| ["is", "how", "asked_by"].map(|word| stands[id][word].clone());
    assert_eq!(
        of("0a61"),
        [json!("ended"), json!("asked"), json!("KESTRL")],
        "how it stands says how its hold ended and who asked: {stands}"
    );
    assert_eq!(
        of("0a64"),
        [json!("ended"), json!("asked"), Value::Null],
        "and names nobody where the node kept nobody: {stands}"
    );
}

// An end the node asks of itself keeps no asker, and a hold is
// started again under its id, so what is kept of who asked is read
// only beside the outcome of the hold it was kept of: one begun at
// another time, one not ended as asked, and words no node keeps an
// asker as each name nobody. An address is kept in capitals, so
// neither of the two words that are no address reads as one.
#[tokio::test]
async fn who_asked_is_said_of_no_end_but_the_one_it_was_kept_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let left = json!({"code": 3, "since": SINCE});
    let earlier = "2026-12-06T19:00:00Z";
    let ran = [
        ("0a71", "5e5a0071", as_asked(), Some(kept(SINCE, "KESTRL"))),
        (
            "0a72",
            "5e5a0072",
            as_asked(),
            Some(kept(earlier, "KESTRL")),
        ),
        ("0a73", "5e5a0073", left, Some(kept(SINCE, "KESTRL"))),
        ("0a74", "5e5a0074", as_asked(), Some(kept(SINCE, "kestrl"))),
        (
            "0a75",
            "5e5a0075",
            as_asked(),
            Some(kept(SINCE, "the person")),
        ),
        ("0a76", "5e5a0076", as_asked(), Some(json!("KESTRL"))),
    ];
    let skiff = seen_ended(dir.path(), &ran);
    assert_eq!(
        asked_by(&skiff, "0a71"),
        [json!("asked"), json!("KESTRL")],
        "the control: what is kept of this very hold's end is said"
    );
    let unsaid = [
        ("0a72", "asked", "kept of a hold begun at another time"),
        ("0a73", "exited", "kept beside a hold its program left"),
        ("0a74", "asked", "an address not in capitals"),
        ("0a75", "asked", "words that are no asker's"),
        ("0a76", "asked", "kept in no shape a node keeps it"),
    ];
    for (id, how, why) in &unsaid {
        assert_eq!(
            asked_by(&skiff, id),
            [json!(how), Value::Null],
            "{id}: {why}, so nobody is named as asking"
        );
    }
}

// The node keeps who asked as it passes the end on, before the hold
// is told anything, so the asker lies beside the hold by the time
// anything reads how it ended. A cell's end asked of the node's own
// socket is judged there, and it is kept by the address it proved.
#[tokio::test]
async fn an_end_a_cell_asks_of_its_node_keeps_that_cell_beside_the_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let kestrel = standing_as(
        "s-kestrel",
        "KESTRL",
        P7006,
        &["#orchestration/ospht4"],
        "QEST-20261120-KESTRL",
    );
    let (_node, held, holder, program) =
        kestrels_start_held(&store, &socket, &[kestrel], false).await;

    let ended = ends_e0d4(&socket, P7006).await;

    assert!(ended.is_ok(), "its starter ends it: {ended:?}");
    assert!(
        !runs(holder) && !runs(program),
        "its holder and program are gone"
    );
    assert_eq!(
        kept_beside(&held, "e0d4"),
        kept("2026-11-16T15:00:00Z", "KESTRL"),
        "who asked, and when the hold it asked the end of began"
    );
}

// A lane on another machine is ended by the cell that started it
// through the node that cell runs under, which proves the cell and
// relays its end here: how most sessions end on a machine no person
// sits at. It is kept by the address that node proved.
#[tokio::test]
async fn a_starters_end_relayed_here_keeps_that_starter_beside_the_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let at = jiff::Timestamp::now().as_millisecond();
    let started = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "HARBOR",
                         "machine": "skiff", "held": "e0d4", "relayed_from": "wren"});
    fs::write(dir.path().join("starts.jsonl"), format!("{started}\n")).expect("a book");
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let mut skiff = holding_skiff(dir.path(), Memory::default(), None, processes);
    skiff.client = Some(1);
    skiff.held = dir.path().join("held");
    let (holder, program) = holds_for_real(&skiff.held, "e0d4");
    let _let_go = LetGo(vec![holder, program]);

    let ended = skiff.end_start("e0d4", "wren", "HARBOR").await;

    assert!(ended.is_ok(), "its starter's end is taken: {ended:?}");
    assert_eq!(
        kept_beside(&skiff.held, "e0d4"),
        kept("2026-11-16T15:00:00Z", "HARBOR"),
        "the cell whose start it is, as the relaying node proved it"
    );
}
