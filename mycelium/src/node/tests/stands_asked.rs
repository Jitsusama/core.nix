//! How a session stands on this machine, answered by its id at the
//! node's own socket: it runs here, is parked to be woken, was
//! carried to a machine that started it, ended here for good, or
//! isn't known. What purges trees reads the answer, so each case
//! here holds it to the record of every end beside it
//! ([`super::every_end`]): ended is answered of no session that
//! record wouldn't tell as it is asked.

use super::every_end::{
    began, ended, looked_through, looks, runs_here, scratch_in, session, yet_to_look,
};
use super::told_lost::{ended_here, started};
use super::*;

// Of one carried from a worker machine and brought back there.
mod carried_back;
// And of one carried from a machine whose sessions are its node's.
mod carried_back_own;
// Of one whose newest carry from here failed.
mod carry_failed;
// Of one woken through a turn whose hold then ended.
mod woken_ended;

/// A quest a session here works on.
const QUEST: &str = "QEST-20261115-HARBOR";

/// What skiff's node answers an ask of how `ids` stand, as its own
/// socket takes the line.
fn answered(skiff: &Shared<Memory>, ids: &[String]) -> Value {
    let asked = serde_json::from_value(json!({"Stands": ids})).expect("an ask the node knows");
    serde_json::to_value(skiff.answer(asked)).expect("an answer")
}

/// How each of `ids` stands on skiff, by its id.
fn stands(skiff: &Shared<Memory>, ids: &[&str]) -> Value {
    let ids: Vec<String> = ids.iter().map(|id| (*id).to_owned()).collect();
    answered(skiff, &ids)["Ok"]["Stands"].clone()
}

/// The sessions of `ids` skiff answers as ended.
fn said_ended(skiff: &Shared<Memory>, ids: &[&str]) -> Vec<String> {
    let stands = stands(skiff, ids);
    (ids.iter())
        .filter(|id| stands[**id]["is"] == "ended")
        .map(|id| (*id).to_owned())
        .collect()
}

// KP0L6A's order of 8 December 2026 (f8e9a695): a tree is claimed
// in a session's name, and nothing could be asked of one session by
// its id. Each is answered exactly one way.
#[tokio::test]
async fn a_session_is_answered_as_it_stands_here_by_its_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", true, 0, &json!({}));
    session(&store, "0e53", false, 0, &json!({"state": "parked"}));
    session(&store, "0e54", false, 0, &json!({"state": "parked"}));
    session(&store, "0e56", true, 0, &json!({"busy": true}));
    let parked = dir.path().join("parked");
    fs::create_dir_all(&parked).expect("the park markers' folder");
    fs::write(parked.join("0e53.json"), "{}").expect("a park's marker");
    let mut skiff = started(dir.path(), &store);
    skiff.parked = parked;
    looks(&skiff);

    let ids = ["0e51", "0e52", "0e53", "0e54", "0e56", "0e99"];
    let stands = stands(&skiff, &ids);
    assert_eq!(stands["0e52"], json!({"is": "runs"}), "{stands}");
    assert_eq!(stands["0e56"], json!({"is": "runs"}), "{stands}");
    assert_eq!(
        stands["0e53"],
        json!({"is": "parked"}),
        "parked where its holder can wake it: {stands}"
    );
    assert_eq!(
        stands["0e99"],
        json!({"is": "unknown"}),
        "an id of no session here: {stands}"
    );
    for gone in ["0e51", "0e54"] {
        assert_eq!(stands[gone]["is"], "ended", "{gone}: {stands}");
        let since = stands[gone]["since"].as_str().unwrap_or_default();
        assert!(
            since.parse::<jiff::Timestamp>().is_ok(),
            "{gone} says since when the node has seen it: {stands}"
        );
    }
    assert_eq!(
        stands.as_object().map(serde_json::Map::len),
        Some(ids.len()),
        "each id asked is answered once: {stands}"
    );
    assert_eq!(
        said_ended(&skiff, &ids),
        ended(&skiff),
        "ended is answered of just those the record of every end tells"
    );
}

// HBZALA's word on what purges trees by this answer (323d7b21): it
// removes nothing on an end a node judged by older rules than it
// needs, by that node's own answer. No answer said what its end was
// judged by. Where sessions run as the node's own account, that is
// the hold's own session alone.
#[tokio::test]
async fn an_end_is_answered_with_the_rules_it_was_noted_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e57", false, 0, &json!({}));
    session(&store, "0e58", true, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    looks(&skiff);
    let stands = stands(&skiff, &["0e57", "0e58", "0e99"]);
    assert_eq!(
        stands["0e57"]["by"],
        json!(["own", "seen"]),
        "each rule by its word: {stands}"
    );
    for other in ["0e58", "0e99"] {
        assert!(stands[other].get("by").is_none(), "{other}: {stands}");
    }
}

// What purges trees (`mycelium claims`, src/claims.rs) frees one
// only on an end by exactly the rules it takes, and a node notes
// its own by `ended::every::OWN`, with `ended::every::LEAVING`
// after them of a session it watched. When `seen` joined `own`
// there on 9 December 2026 the reader still took `own` alone, so it
// would have kept every tree for good and said only `rules`. The
// node's own answer of an end it noted is judged by the reader's
// own code here, so the two lists can't part unseen again: an end
// of a session the node saw running and watched since is one the
// reader takes, and an end of one it never saw running is said
// apart and frees no tree.
#[tokio::test]
async fn an_end_this_node_notes_of_its_own_is_one_the_claims_reader_takes() {
    use crate::claims::{Claim, Is, Why};
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e5d", false, 0, &json!({}));
    let mut skiff = yet_to_look(dir.path(), &store);
    skiff.scratch = Some(scratch_in(dir.path()));
    looked_through(&skiff, 60, 24);
    runs_here(&store, "0e5c", &json!({}));
    looked_through(&skiff, 20, 16);
    session(&store, "0e5c", false, 15, &json!({}));
    looked_through(&skiff, 12, 0);
    looks(&skiff);
    let asked =
        serde_json::from_value(json!({"Stands": ["0e5c", "0e5d"]})).expect("an ask the node knows");
    let Ok(Response::Stands(stands)) = skiff.answer(asked) else {
        panic!("the node answered nothing of how its session stands");
    };
    let claim = |name: &str, session: &str| Claim {
        claim: format!("{name}.json"),
        tree: Some(format!("/trees/{name}")),
        sessions: Some(vec![session.to_owned()]),
    };
    let claims = [claim("harbor", "0e5c"), claim("quay", "0e5d")];
    let now = jiff::Timestamp::now();
    let judged = crate::claims::all(&claims, &stands, now, jiff::SignedDuration::ZERO);
    assert_eq!(
        (judged[0].is, judged[0].why),
        (Is::Free, Why::Ended),
        "an end of a session the node watched, given no grace: {judged:?}"
    );
    assert_eq!(
        (judged[1].is, judged[1].why),
        (Is::Lesser, Why::Lesser),
        "an end of a session the node never saw running: {judged:?}"
    );
}

// A purger reads the rules an end was judged by as its node said
// them, whichever build of this program the purger is.
#[test]
fn the_rules_an_end_was_judged_by_are_read_as_they_were_said() {
    let said = json!({"is": "ended", "since": "2026-12-08T12:00:00Z", "by": ["seat"]});
    let read: crate::wire::Stands = serde_json::from_value(said.clone()).expect("it reads");
    assert_eq!(serde_json::to_value(read).expect("it writes"), said);
}

// An answer of a node older than any rule says none, and reads as
// an end judged by none.
#[test]
fn an_end_said_with_no_rules_reads_as_one_judged_by_none() {
    let said = json!({"is": "ended", "since": "2026-12-08T12:00:00Z"});
    let read: crate::wire::Stands = serde_json::from_value(said.clone()).expect("it reads");
    assert_eq!(serde_json::to_value(read).expect("it writes"), said);
}

// Our round on those rules (000021 F2, F5, F10, F14): they are the
// noting's, never the keeper's. An end a node older than any rule
// noted is kept with none for as long as this node sees its session
// gone as it was, look after look, and is answered so.
#[tokio::test]
async fn an_end_noted_with_no_rules_keeps_none_while_its_session_is_seen_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ago = |hours: i64| {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(hours);
        at.to_string()
    };
    let hour = ago(1);
    let noted = json!({"session": "0e58", "since": hour, "at": hour, "why": "ended"});
    let said = format!("{}\n{noted}\n", json!({"began": ago(48)}));
    let file = dir.path().join("ends-work.jsonl");
    fs::write(&file, said).expect("the file");
    let store = Memory::default();
    session(&store, "0e58", false, 0, &json!({"at": hour}));
    let skiff = started(dir.path(), &store);
    for look in 1..=2 {
        looks(&skiff);
        let kept = fs::read_to_string(&file).expect("the file");
        let kept: Vec<Value> = (kept.lines())
            .filter_map(|line| serde_json::from_str(line).ok())
            .filter(|line: &Value| line["session"] == "0e58")
            .collect();
        let noted = std::slice::from_ref(&noted);
        assert_eq!(kept.as_slice(), noted, "look {look}: kept as it was noted");
        let stands = stands(&skiff, &["0e58"]);
        assert_eq!(
            stands["0e58"],
            json!({"is": "ended", "since": hour}),
            "look {look}: and answered with no rules: {stands}"
        );
    }
}

// Our round on the mend of 8 December (council 000031, F9): an end
// noted by `own` alone is one a node from before `seen` judged,
// which read a hold's end as its session's last word. It is kept
// and answered with `own` alone, look after look, by a node that
// notes its own by both: what purges by `seen` takes it as no end.
#[tokio::test]
async fn an_end_noted_by_own_alone_is_kept_and_answered_by_own_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ago = |hours: i64| {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(hours);
        at.to_string()
    };
    let hour = ago(1);
    let noted = json!({"session": "0e59", "since": hour, "at": hour, "why": "ended",
                       "by": ["own"]});
    let said = format!("{}\n{noted}\n", json!({"began": ago(48)}));
    let file = dir.path().join("ends-work.jsonl");
    fs::write(&file, said).expect("the file");
    let store = Memory::default();
    session(&store, "0e59", false, 0, &json!({"at": hour}));
    let skiff = started(dir.path(), &store);
    for look in 1..=2 {
        looks(&skiff);
        let kept = fs::read_to_string(&file).expect("the file");
        let kept: Vec<Value> = (kept.lines())
            .filter_map(|line| serde_json::from_str(line).ok())
            .filter(|line: &Value| line["session"] == "0e59")
            .collect();
        let noted = std::slice::from_ref(&noted);
        assert_eq!(kept.as_slice(), noted, "look {look}: kept as it was noted");
        let stands = stands(&skiff, &["0e59"]);
        assert_eq!(
            stands["0e59"],
            json!({"is": "ended", "since": hour, "by": ["own"]}),
            "look {look}: and answered by the rule it was noted by alone: {stands}"
        );
    }
}

// The line a person reads of an end says the rules it was judged by,
// whatever a rule holds said as text, or that its node said none.
#[test]
fn the_line_of_an_end_says_its_rules_or_that_none_were_said() {
    let line = |by: &[&str]| {
        let by = by.iter().map(|rule| (*rule).to_owned()).collect();
        let since = "2026-12-08T12:00:00Z".to_owned();
        let (how, asked_by) = (None, None);
        let ended = crate::wire::Stands::Ended {
            since,
            by,
            how,
            code: None,
            asked_by,
        };
        ended.to_string()
    };
    let ended = "ended here for good, as this node has seen since 2026-12-08T12:00:00Z";
    assert_eq!(
        line(&["seat", "spoke"]),
        format!("{ended}, judged by seat, spoke")
    );
    assert_eq!(
        line(&["se\nat"]),
        format!("{ended}, judged by se\\nat"),
        "a rule is said as text"
    );
    assert_eq!(
        line(&[]),
        format!("{ended}, noted by a node that says no rule it judged by")
    );
}

// One coming back through a turn is being woken: its holder waits,
// or its pi has started and is yet to say it runs.
#[tokio::test]
async fn a_session_coming_back_through_a_turn_is_parked_and_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e55", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(stands(&skiff, &["0e55"])["0e55"]["is"], "ended");
    let sessions = skiff.lock().state.sessions();
    let _asked = {
        let mut inner = skiff.lock();
        inner
            .turns
            .ask("0e55", &sessions, tokio::time::Instant::now())
    };
    assert_eq!(
        stands(&skiff, &["0e55"])["0e55"],
        json!({"is": "parked"}),
        "it has its turn, before any look"
    );
    looks(&skiff);
    assert_eq!(
        stands(&skiff, &["0e55"])["0e55"],
        json!({"is": "parked"}),
        "and once the node looked"
    );
}

// VTE40Q's term (d1408082): carried and started on a machine rests
// on the mark this node laid once that machine answered the start,
// never on a presence heard. One that left any other way is not
// known, and a handover cleared away later changes neither.
#[tokio::test]
async fn one_that_left_is_carried_only_where_its_start_was_marked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let quest = json!({"quest": QUEST});
    for id in ["0e51", "0e61", "0e62", "0e63", "0e64"] {
        session(&store, id, false, 5, &quest);
    }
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
    for left in ["0e63", "0e64"] {
        let done = json!({"session": left});
        fs::write(handover.join(format!("{left}.done.json")), done.to_string()).expect("done");
    }
    fs::write(handover.join("0e63.started"), "0e63\nkestrel\nabc\n").expect("a mark");
    looks(&skiff);

    let ids = ["0e51", "0e61", "0e62", "0e63", "0e64"];
    let read = |skiff: &Shared<Memory>| {
        let stands = stands(skiff, &ids);
        assert_eq!(
            stands["0e63"],
            json!({"is": "carried", "to": "kestrel"}),
            "the one whose start there was marked: {stands}"
        );
        assert_eq!(
            stands["0e61"],
            json!({"is": "unknown"}),
            "a carry ordered says no machine started it: {stands}"
        );
        assert_eq!(
            stands["0e64"],
            json!({"is": "unknown"}),
            "nor does a done file alone: {stands}"
        );
        assert_eq!(stands["0e51"]["is"], "ended", "{stands}");
        assert_eq!(
            stands["0e62"]["is"], "ended",
            "it refused its carry: {stands}"
        );
    };
    read(&skiff);
    assert_eq!(
        said_ended(&skiff, &ids),
        ended(&skiff),
        "as the record tells"
    );

    fs::remove_dir_all(&scratch).expect("the handover is cleared away");
    looks(&skiff);
    read(&skiff);
}

// The one fault this must never have is a wrong "ended": whatever
// the node can't know is not known. Each of these the record of
// every end holds back, and so does the answer.
#[tokio::test]
async fn nothing_the_node_cant_know_is_answered_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", false, 0, &json!({}));
    // Another machine's session, never one of this node's.
    let there = json!({"session": "0e71", "addresses": ["0E71"], "groups": [],
                       "busy": false, "state": "ended",
                       "at": jiff::Timestamp::now().to_string()});
    store.start_elsewhere("0e71", "kestrel", there.clone());
    let held = dir.path().join("held");
    fs::create_dir_all(&held).expect("the holds' folder");
    let skiff = started(dir.path(), &store);
    let ids = ["0e51", "0e52", "0e71"];
    let not_known = |why: &str| {
        let stands = stands(&skiff, &ids);
        for id in ids {
            assert_eq!(
                stands[id],
                json!({"is": "unknown"}),
                "{id}, {why}: {stands}"
            );
        }
    };
    let none_ended = |why: &str| {
        not_known(why);
        assert!(
            ended(&skiff).is_empty(),
            "nor does the record tell one, {why}"
        );
    };
    let both_ended = |why: &str| {
        assert_eq!(said_ended(&skiff, &ids), ["0e51", "0e52"], "{why}");
        assert_eq!(ended(&skiff), ["0e51", "0e52"], "{why}");
        assert_eq!(
            stands(&skiff, &ids)["0e71"],
            json!({"is": "unknown"}),
            "another machine's session is that machine's to say, {why}"
        );
    };
    both_ended("while all reads");

    // A reading of the presences that came up short.
    store.refuse_presences(&["0e52"]);
    skiff.read_sessions();
    none_ended("as a reading comes up short");
    looks(&skiff);
    none_ended("once the node looked at a short reading");
    store.refuse_presences(&[]);
    looks(&skiff);
    both_ended("once every presence reads");

    // A reading that left a presence file out.
    store.give_up_presences(&["0e52"]);
    skiff.read_sessions();
    none_ended("as a presence is left out");
    store.give_up_presences(&[]);
    looks(&skiff);
    both_ended("once none is left out");

    // A mark of a park that can't be read: who is parked isn't
    // known, which the answer reads as it is asked, a look or none.
    let mark = held.join("5e551053.kept");
    fs::write(&mark, "0".repeat(4097)).expect("a mark past what one holds");
    not_known("as a mark can't be read, before any look");
    looks(&skiff);
    none_ended("once the node looked past a mark it can't read");
    fs::remove_file(&mark).expect("the mark goes");
    looks(&skiff);
    both_ended("once the mark is gone");
}

// A node holds one presence a session, so one this node kept as
// ended that another machine then says anything of stands as that
// machine says; and one that last spoke before the record began left
// nothing this node knows.
#[tokio::test]
async fn one_another_machine_speaks_of_or_older_than_the_record_is_not_known() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 0);
    let store = Memory::default();
    // It last spoke five minutes before the record began.
    session(&store, "0e57", false, 5, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(
        stands(&skiff, &["0e57"])["0e57"],
        json!({"is": "unknown"}),
        "who left before the record began was kept nowhere"
    );

    let later = (jiff::Timestamp::now() + jiff::SignedDuration::from_mins(1)).to_string();
    session(&store, "0e51", false, 0, &json!({"at": later}));
    looks(&skiff);
    assert_eq!(stands(&skiff, &["0e51"])["0e51"]["is"], "ended");
    let there = json!({"session": "0e51", "addresses": ["0E51"], "groups": [],
                       "busy": false, "state": "parked", "at": later});
    store.start_elsewhere("0e51", "kestrel", there);
    skiff.read_sessions();
    assert_eq!(
        stands(&skiff, &["0e51"])["0e51"],
        json!({"is": "unknown"}),
        "as it is asked, before any look"
    );
    assert!(ended(&skiff).is_empty(), "as the record tells none");
    looks(&skiff);
    assert_eq!(
        stands(&skiff, &["0e51"])["0e51"],
        json!({"is": "unknown"}),
        "and once the node looked: nothing says that machine started it"
    );
}

// An ask names so many ids and no more, said in words; one that
// names an id twice is answered of it once.
#[tokio::test]
async fn an_ask_names_two_hundred_and_fifty_six_ids_at_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e52", true, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    let ids = |count: usize| -> Vec<String> { (0..count).map(|n| format!("0f{n:04}")).collect() };
    let most = answered(&skiff, &ids(256));
    assert_eq!(
        most["Ok"]["Stands"].as_object().map(serde_json::Map::len),
        Some(256),
        "{most}"
    );
    let over = answered(&skiff, &ids(257));
    let refused = over["Err"].as_str().unwrap_or_default();
    assert!(
        refused.contains("256 at most") && refused.contains("257"),
        "one more is refused in words: {over}"
    );
    let twice = answered(&skiff, &["0e52".to_owned(), "0e52".to_owned()]);
    assert_eq!(
        twice,
        json!({"Ok": {"Stands": {"0e52": {"is": "runs"}}}}),
        "an id named twice is answered once"
    );
}

// Our round on this change (F3, F10, F26): a room's node lets a
// seat's presence go as its hold ends, so the session a tree there
// was cut for is in no list of sessions, and no case asked of one.
// It is answered as the record keeps it, and not at all while the
// marks of parks can't be read, a look or none: nothing here says
// then that it isn't parked to be woken.
#[tokio::test]
async fn a_session_whose_hold_is_over_is_answered_with_no_presence_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    for (id, hold) in [("0e71", "5e551071"), ("0e72", "5e551072")] {
        let (holder, program) = holds_for_real(&held, hold);
        let_go.0.extend([holder, program]);
        let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                          "groups": [], "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": std::process::id()},
                          "wake": held.join(format!("{hold}.wake"))});
        store.start_here(id, says, true);
    }
    let skiff = started(dir.path(), &store);
    let ids = ["0e71", "0e72"];
    let sessions = stands(&skiff, &ids);
    for id in ids {
        assert_eq!(sessions[id], json!({"is": "runs"}), "{id}: {sessions}");
    }

    // Each hold ends as asked, and the node lets its presence go;
    // the second session stands on kestrel after, as one that went on.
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
    let sessions = stands(&skiff, &ids);
    assert_eq!(
        sessions["0e71"]["is"], "ended",
        "its hold is over: {sessions}"
    );
    assert_eq!(
        sessions["0e72"],
        json!({"is": "unknown"}),
        "the one that went on is that machine's to say: {sessions}"
    );
    assert_eq!(
        said_ended(&skiff, &ids),
        ended(&skiff),
        "as the record tells"
    );

    let mark = held.join("5e551053.kept");
    fs::write(&mark, "0".repeat(4097)).expect("a mark past what one holds");
    let sessions = stands(&skiff, &ids);
    assert_eq!(
        sessions["0e71"],
        json!({"is": "unknown"}),
        "none is ended while a mark can't be read, before any look: {sessions}"
    );
    fs::remove_file(&mark).expect("the mark goes");
    assert_eq!(stands(&skiff, &ids)["0e71"]["is"], "ended", "and is again");

    // Our rounds on that mend (000010: F10, F14, F20; 000011: F1,
    // F12): a mark that reads and names the seat holds nothing back
    // by itself. A park is woken through a presence here that says
    // so, and the node takes a mark with none away as no park, so
    // the answer stays with the record, which tells the seat ended.
    fs::write(&mark, "0e71\n").expect("a mark of a park that names it");
    let sessions = stands(&skiff, &ids);
    assert_eq!(
        sessions["0e71"]["is"], "ended",
        "a mark with no presence beside it is no park: {sessions}"
    );
    assert_eq!(
        said_ended(&skiff, &ids),
        ended(&skiff),
        "as the record tells"
    );
    fs::remove_file(&mark).expect("the mark goes");
}

// Our round on the mend after (000011: F1, F7, F11, F18): a marker
// of a park outlives a reboot and no holder does, so a session
// parked in an earlier boot has nothing left to wake it. The record
// tells it ended, and so does the answer by id, whatever marker
// still names it: an answer that held back every id a mark names
// kept such a session's tree for as long as its marker lay there.
#[tokio::test]
async fn one_parked_before_this_boot_is_ended_though_its_marker_outlived_it() {
    if standing::Boot::this().id.is_none() {
        // A machine that names no boot judges a park by when its
        // session last changed, which this case doesn't stand.
        return;
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let before = json!({"state": "parked", "owner": {"bootId": "an-earlier-boot"}});
    session(&store, "0e57", false, 0, &before);
    let parked = dir.path().join("parked");
    fs::create_dir_all(&parked).expect("the park markers' folder");
    fs::write(parked.join("0e57.json"), "{}").expect("a park's marker");
    let mut skiff = started(dir.path(), &store);
    skiff.parked = parked;
    looks(&skiff);

    let ids = ["0e57"];
    assert_eq!(ended(&skiff), ids, "the record tells it ended");
    let stands = stands(&skiff, &ids);
    assert_eq!(
        stands["0e57"]["is"], "ended",
        "nothing is left to wake it, whatever its marker says: {stands}"
    );
    assert_eq!(
        said_ended(&skiff, &ids),
        ended(&skiff),
        "as the record tells"
    );
}

// The same round (F12, F13): a line the file keeps says what was so
// when a node last looked, which may be one that ran before this
// one, so none is answered ended until this node has looked; and
// since when is the record's own word, the time it first saw the
// end.
#[tokio::test]
async fn none_is_answered_ended_before_the_node_looked_and_since_is_the_records() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ago = |days: i64| {
        let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days);
        at.to_string()
    };
    let day = ago(1);
    let lines = [
        json!({"began": ago(2)}),
        json!({"session": "0e58", "since": day, "at": day, "why": "ended"}),
        json!({"session": "0e59", "since": day, "at": day, "until": day, "to": "kestrel"}),
    ];
    let said: String = lines.iter().map(|line| line.to_string() + "\n").collect();
    fs::write(dir.path().join("ends-work.jsonl"), said).expect("the file");
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let skiff = holding_skiff(dir.path(), store.clone(), None, processes);
    let ids = ["0e58", "0e59"];
    let before = stands(&skiff, &ids);
    assert_eq!(
        before["0e58"],
        json!({"is": "unknown"}),
        "not ended before this node looked: {before}"
    );
    assert_eq!(
        before["0e59"],
        json!({"is": "carried", "to": "kestrel"}),
        "one kept as carried keeps what was held for it, a look or none: {before}"
    );
    looks(&skiff);
    let after = stands(&skiff, &ids);
    assert_eq!(
        after["0e58"],
        json!({"is": "ended", "since": day}),
        "once it has looked, since when the record first saw it ended: {after}"
    );
}
