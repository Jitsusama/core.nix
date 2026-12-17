//! What a worker's session is refused that a session on a machine
//! made for the person is given, as the worker socket counts it in
//! the node's own folder: which difference each refusal of a message
//! is counted as, which is counted as none, whom and when a count
//! says, and what its own harness refused and said by name.

use super::super::Holdings;
use super::super::sprout::tests::beside::skiff_beside_machines;
use super::super::sprout::tests::unlike::{counted as summed, keeps_in};
use super::asker::{asked, present};
use super::*;
use crate::unlike::Unlike;
use crate::wire::{Request, Response};

/// The first second of a UTC day, as the epoch counts them.
const MIDNIGHT: i64 = 1_797_379_200;

/// What a worker's node answers a session present on it as `7WRKR1`
/// for each message `said` makes of this millisecond, in turn, and
/// what the node counted by then ([`asked_for`]).
async fn counted_for(
    kept: Option<Value>,
    said: impl FnOnce(i64) -> Vec<Value> + Send + 'static,
) -> (Vec<Value>, Unlike) {
    let sends = |now| {
        (said(now).into_iter())
            .map(|message| json!({"Send": {"message": message}}))
            .collect::<Vec<Value>>()
    };
    asked_for(kept, sends).await
}

/// What a worker's node answers a session present on it as `7WRKR1`
/// for each ask `asks` makes of this millisecond, in turn, and what
/// the node counted in its own folder by the time the last was
/// answered. `kept`, where there is one, is a message another session
/// said that the node's store holds before the first is asked.
async fn asked_for(
    kept: Option<Value>,
    asks: impl FnOnce(i64) -> Vec<Value> + Send + 'static,
) -> (Vec<Value>, Unlike) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let state = dir.path().join("state");
    fs::create_dir_all(&state).expect("the node's own folder");
    let given = Given {
        state: state.clone(),
        ..worker_beside(dir.path(), own_uid())
    };
    if let Some(kept) = kept {
        let id = kept["id"].as_str().expect("a message's id").to_owned();
        store.send_here(&id, kept);
    }
    let began = jiff::Timestamp::now().as_second();
    let (stop, node) = alone_with(&store, &socket, given);
    let answered = tokio::task::spawn_blocking(move || {
        let mut present = Client::connect(&worker);
        let asked = present.ask(&json!({"Presence": {"presence": presence("01b2", "7WRKR1")}}));
        assert_eq!(asked, json!({"Ok": "Present"}));
        let asks = asks(jiff::Timestamp::now().as_millisecond());
        (asks.iter())
            .map(|ask| present.ask(ask))
            .collect::<Vec<Value>>()
    })
    .await
    .expect("the worker's run");
    let counted = crate::unlike::read(&crate::unlike::kept_in(&state, "work"), began);
    assert!(
        counted.kinds.values().all(|kind| began <= kind.first),
        "nothing is counted from before the node stood: {counted:?}"
    );
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
    (answered, counted)
}

/// Each name `counted` holds with how many times it was counted.
fn counts(counted: &Unlike) -> Vec<(&str, u64)> {
    (counted.kinds.iter())
        .map(|(name, kind)| (name.as_str(), kind.count))
        .collect()
}

/// What a message to the whole machine's group is refused in.
const MACHINES: &str = "#machine is the whole machine's, where a worker says only a hold or the \
                        end of one: answer what is said there, or say anything else, with a \
                        message of its own, by address";

/// A hold another session said to the whole machine, as a store keeps
/// it.
fn machines_hold() -> Value {
    json!({
        "v": 1, "id": "1797397280000-P9R1KI-1-b", "from": "P9R1KI", "to": ["#machine"],
        "intent": "hold", "text": "a restart",
    })
}

// A refusal a session on a machine made for the person would not
// have met is known only where it is counted as it is made: a
// session that trips on one tells of it late, once, or never.
#[tokio::test]
async fn a_refusal_a_session_meets_because_it_is_a_workers_is_counted_on_its_machine() {
    // News the whole machine heard, which is no hold.
    let mut news = machines_hold();
    news["intent"] = json!("fyi");
    let (answered, counted) = counted_for(Some(news), |now| {
        let mut answering = message(now + 5, &["@P9R1KI"], "fyi");
        answering["re"] = machines_hold()["id"].clone();
        vec![
            message(now, &["@P9R1KI"], "fyi"),
            message(now + 1, &["#peer/p9r1ki"], "fyi"),
            message(now + 2, &["#machine"], "fyi"),
            message(now + 3, &["#machine"], "fyi"),
            message(now + 4, &["@P9R1KI"], "pivot"),
            answering,
        ]
    })
    .await;
    let sent = answered.first().and_then(|sent| sent.get("Ok"));
    assert!(sent.is_some(), "the first is sent: {answered:?}");
    let whys: Vec<&str> = (answered.iter().skip(1))
        .map(|refused| refused["Err"].as_str().unwrap_or_default())
        .collect();
    assert_eq!(
        whys.get(..4),
        Some(
            &[
                "#peer/p9r1ki is no group of the mesh's, nor a peer by address",
                MACHINES,
                MACHINES,
                "a worker can't say a pivot",
            ][..]
        ),
        "each refused in its own words, whole"
    );
    // Its id is stamped by the millisecond, so the words after it are
    // asked whole.
    let steering = whys.get(4).and_then(|why| why.split_once(" is "));
    assert_eq!(
        steering.map(|(_, steers)| steers),
        Some(
            "what is the whole machine's alone, which a worker can't say; what the whole \
             machine hears is answered by a message of its own, by address, naming none it \
             answers"
        ),
        "and the answer to what the machine heard: {whys:?}"
    );
    assert_eq!(
        counts(&counted),
        [
            ("socket:say-intent", 1),
            ("socket:say-to-machine", 2),
            ("socket:steer", 1),
        ],
        "each by its kind, and neither what was sent nor what any session is refused"
    );
    let to_machine = &counted.kinds["socket:say-to-machine"];
    assert_eq!(
        to_machine.by.as_deref(),
        Some("7WRKR1"),
        "with the session last refused, by the address it is present under"
    );
    assert!(
        to_machine.first <= to_machine.last,
        "and when, from the first to the last: {to_machine:?}"
    );
}

// A hold said to the whole machine parks its sessions and stays on
// it, on a worker machine as on one made for the person: a session
// there says one, answers one another said and ends its own. Any
// other word to that group is still no worker's.
#[tokio::test]
async fn a_worker_holds_its_machine_answers_a_hold_said_there_and_ends_its_own() {
    let (answered, counted) = counted_for(Some(machines_hold()), |now| {
        let hold = message(now, &["#machine"], "hold");
        let mut answering = message(now + 1, &["@P9R1KI"], "fyi");
        answering["re"] = machines_hold()["id"].clone();
        let mut ending = message(now + 2, &["#machine"], "fyi");
        ending["re"] = hold["id"].clone();
        ending["endsHold"] = json!(true);
        let mut answers_there = message(now + 3, &["#machine"], "fyi");
        answers_there["re"] = hold["id"].clone();
        let mut ends_none = message(now + 4, &["#machine"], "fyi");
        ends_none["endsHold"] = json!(true);
        vec![hold, answering, ending, answers_there, ends_none]
    })
    .await;
    let sent: Vec<_> = (answered.iter().take(3))
        .map(|one| &one["Ok"]["Sent"])
        .map(|sent| (&sent["to"], &sent["intent"], sent["endsHold"].as_bool()))
        .collect();
    assert_eq!(
        sent,
        [
            (&json!(["#machine"]), &json!("hold"), None),
            (&json!(["@P9R1KI"]), &json!("fyi"), None),
            (&json!(["#machine"]), &json!("fyi"), Some(true)),
        ],
        "the hold, the answer to another's and the end of its own are kept: {answered:?}"
    );
    assert_eq!(answered[3]["Err"], json!(MACHINES), "an answer said there");
    let unended = answered[4]["Err"]
        .as_str()
        .and_then(|why| why.split_once(" is "));
    assert_eq!(
        unended.map(|(_, steers)| steers),
        Some("what is the whole machine's alone, which a worker can't say"),
        "nor an end said there of no hold it names: {answered:?}"
    );
    assert_eq!(
        counts(&counted),
        [("socket:say-to-machine", 1), ("socket:steer", 1)],
        "and only what was refused is counted"
    );
}

#[tokio::test]
async fn a_message_refused_because_its_sender_is_a_workers_is_counted_as_the_difference_it_is() {
    let (answered, counted) = counted_for(None, |now| {
        let mut named = message(now + 9, &["@P9R1KI"], "fyi");
        named["program"] = json!("backup");
        vec![
            message(now + 1, &["#quest/wcjqsg"], "pivot"),
            message(now + 3, &["#machine"], "fyi"),
            message(now + 4, &["#repo/mycelium", "#All"], "fyi"),
            message(now + 7, &["#outside"], "fyi"),
            message(now + 8, &["#Outside/github"], "fyi"),
            named,
        ]
    })
    .await;
    let given: Vec<&Value> = (answered.iter())
        .filter(|one| one.get("Err").is_none())
        .collect();
    assert!(given.is_empty(), "each is refused: {given:?}");
    assert_eq!(
        counts(&counted),
        [
            ("socket:say-intent", 1),
            ("socket:say-program", 1),
            ("socket:say-to-machine", 2),
            ("socket:say-to-receptors", 2),
        ]
    );
}

// What refuses a message for its own shape refuses any session's, or
// is a thing no session's harness makes, so it is no difference
// between the two kinds of machine and is counted as none.
#[tokio::test]
async fn a_message_refused_for_its_own_shape_is_counted_as_no_difference() {
    let (answered, counted) = counted_for(None, |now| {
        let long = format!("#repo/{}", "r".repeat(123));
        let many: Vec<String> = (0..65).map(|n| format!("#repo/r{n}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let mut anothers = message(now + 5, &["@P9R1KI"], "fyi");
        anothers["from"] = json!("P9R1KI");
        let mut withdrawing = message(now + 6, &["#repo/mycelium"], "fyi");
        withdrawing["supersedes"] = json!("17-P9R1KI-42-ab1");
        vec![
            message(now, &[], "fyi"),
            message(now + 1, &["#peer/p9r1ki"], "fyi"),
            message(now + 2, &["quest/wcjqsg"], "fyi"),
            message(now + 3, &[long.as_str()], "fyi"),
            message(now + 4, &many, "fyi"),
            message(now + 61_000, &["@P9R1KI"], "fyi"),
            anothers,
            withdrawing,
        ]
    })
    .await;
    let given: Vec<&Value> = (answered.iter())
        .filter(|one| one.get("Err").is_none())
        .collect();
    assert!(given.is_empty(), "each is refused: {given:?}");
    assert!(counted.kinds.is_empty(), "and none is counted: {counted:?}");
}

/// A refusal of the kind `kind` a session's harness says it made.
fn saying(kind: &str) -> Value {
    json!({"Unlike": {"kind": kind}})
}

// A session's own harness refuses it things on a worker machine that
// it does on a machine made for the person, where no node stands to
// count them. It says each to its node by the kind's name, and the
// node counts it as one it made itself: by that name, with the
// node's own words of what it is about and whom it last refused.
// One hold saying a kind over and over raises it no further than
// one under its bar, so a count that starts cells is never run up
// by one harness; the saying past that is answered as dropped.
#[tokio::test]
async fn a_refusal_a_sessions_harness_says_is_counted_by_name_twice_a_day_a_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    keeps_in(&mut skiff, &state);
    // The day is the case's own, told to the count of what each hold
    // said: the machine's clock decides nothing here.
    let holdings = Holdings::default();
    holdings.lock().unlike_said.told_by(|| MIDNIGHT + 5);
    let mut session = present(&skiff, &holdings, "01c3").await;
    let mut answered = Vec::new();
    for kind in [
        "harness:spawn",
        "harness:spawn",
        "harness:spawn",
        "harness:git",
    ] {
        let (asking, answer) = asked(session, saying(kind)).await;
        session = asking;
        answered.push(answer);
    }
    let spawn = json!({"Ok": {"Counted": {"kind": "harness:spawn"}}});
    let dropped = json!({"Ok": {"Uncounted": {"kind": "harness:spawn", "most": 2}}});
    assert_eq!(
        answered,
        [
            spawn.clone(),
            spawn.clone(),
            dropped.clone(),
            json!({"Ok": {"Counted": {"kind": "harness:git"}}}),
        ],
        "the third of a kind from one hold is dropped, and another kind is its own"
    );
    holdings.lock().unlike_said.told_by(|| MIDNIGHT + 86_399);
    let (session, last) = asked(session, saying("harness:spawn")).await;
    assert_eq!(last, dropped, "to the last second of its day");
    holdings.lock().unlike_said.told_by(|| MIDNIGHT + 86_400);
    let (_, next) = asked(session, saying("harness:spawn")).await;
    assert_eq!(next, spawn, "and anew the day after");
    assert_eq!(
        summed(&state),
        [
            ("harness:git".to_owned(), 1),
            ("harness:spawn".to_owned(), 3)
        ],
        "each one answered as counted, and no other"
    );
    let now = jiff::Timestamp::now().as_second();
    let kept = crate::unlike::read(&crate::unlike::kept_in(&state, "work"), now);
    let before = kept.before.map(|before| before.kinds).unwrap_or_default();
    let spawned = (kept.kinds.get("harness:spawn")).or_else(|| before.get("harness:spawn"));
    assert_eq!(
        spawned.map(|kind| (kind.about.join(" "), kind.by.as_deref())),
        Some(("harness spawn session fence".to_owned(), Some("7WRKR3"))),
        "about what this build says of the kind, by the address the node holds it under"
    );
}

// What a session says is taken for a name on the build's own list of
// what a harness refuses and nothing else: a kind the node counts
// where it refuses, a name of no kind, and a saying that carries any
// word beside the name are each refused and counted as nothing, so no
// session raises a count the node keeps itself or writes a word of
// its own into a machine's record.
#[tokio::test]
async fn a_saying_of_no_harness_kind_or_of_more_than_a_name_is_refused_and_counted_as_none() {
    let (answered, counted) = asked_for(None, |_| {
        vec![
            saying("socket:steer"),
            saying("harness:anything"),
            json!({"Unlike": {"kind": "harness:spawn", "by": "P9R1KI"}}),
            json!({"Unlike": {"kind": "harness:spawn", "about": ["a", "word"]}}),
        ]
    })
    .await;
    let whys: Vec<&str> = (answered.iter())
        .map(|refused| refused["Err"].as_str().unwrap_or_default())
        .collect();
    let no_kind = |name: &str| {
        format!(
            "{name:?} is no refusal a session's harness makes, and every other is counted \
             where this node makes it: say one of harness:spawn, harness:git, \
             harness:carry-git, harness:reload"
        )
    };
    let (counted_here, unknown) = (no_kind("socket:steer"), no_kind("harness:anything"));
    assert_eq!(
        whys.get(..2),
        Some(&[counted_here.as_str(), unknown.as_str()][..]),
        "a name the harness may not say is refused, naming those it may"
    );
    let more = |key: &str| format!("not an ask of the worker socket: unknown field `{key}`");
    let begins = |at: usize, key: &str| whys.get(at).is_some_and(|why| why.starts_with(&more(key)));
    assert!(
        begins(2, "by") && begins(3, "about"),
        "a key beside the name is no ask at all: {whys:?}"
    );
    assert!(counted.kinds.is_empty(), "and none is counted: {counted:?}");
}

// A made machine that left before anything read the machines took its
// day's refusals out of every answer with it: the node lists it no
// more, though its record, with the count its link last carried,
// stays in the node's store. The node says that count on its own
// machine's line. The day is read off the machine's clock by both the
// count laid here and the answer, so the kinds are asked of the day
// and the day before together, wherever midnight falls between.
#[tokio::test]
async fn a_machine_that_left_is_said_on_this_machines_line_with_what_it_last_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
    let state = dir.path().join("state");
    fs::create_dir_all(&state).expect("the node's own folder");
    skiff.builds.kept = state.join("taken.json");
    skiff.counts_busy = true;
    let now = jiff::Timestamp::now().as_second();
    let day = jiff::Timestamp::now().to_string();
    let counted = json!({
        "day": day.get(..10), "bar": 3,
        "kinds": {"socket:run-there": {"count": 2, "first": now - 7_200, "last": now - 7_000}},
    });
    let counted: Unlike = serde_json::from_value(counted).expect("a count");
    let left_at = jiff::Timestamp::from_second(now - 3_600).expect("an hour ago");
    for (name, leaves_at) in [("gull", Some(left_at)), ("heron", None)] {
        let mut one = crate::placement::tests::machine(name, "linux", 32, &["basin"]);
        one.declared.as_mut().expect("declared").leaves_at = leaves_at;
        one.unlike = Some(Box::new(counted.clone()));
        skiff.store.put_machine(&one).expect("its record is kept");
    }
    let Ok(Response::Machines(machines)) = skiff.answer(Request::Machines) else {
        panic!("the node says its machines");
    };
    let named = |name: &str| machines.iter().find(|one| one.name == name);
    assert!(named("gull").is_none(), "one that left is listed no more");
    assert!(
        named("heron").is_some_and(|heron| heron.unlike.is_some()),
        "one that stays says its own count on its own line"
    );
    let left = named("skiff")
        .and_then(|skiff| skiff.unlike.as_ref())
        .map(|own| own.left.clone())
        .unwrap_or_default();
    let said: Vec<_> = (left.iter())
        .map(|(name, gone)| {
            let before = gone.before.iter().flat_map(|before| &before.kinds);
            let kinds = gone.kinds.iter().chain(before);
            let kinds = kinds.map(|(name, kind)| (name.as_str(), kind.count));
            (name.as_str(), gone.at, kinds.collect::<Vec<_>>())
        })
        .collect();
    assert_eq!(
        said,
        [("gull", now - 3_600, vec![("socket:run-there", 2)])],
        "the machine that left, when it left and what it counted, and no machine listed"
    );
}
