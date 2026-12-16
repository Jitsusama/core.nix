//! What a worker's session is refused that a session on a machine
//! made for the person is given, as the worker socket counts it in
//! the node's own folder: which difference each refusal of a message
//! is counted as, which is counted as none, and whom and when a count
//! says.

use super::*;
use crate::unlike::Unlike;

/// What a worker's node answers a session present on it as `7WRKR1`
/// for each message `said` makes of this millisecond, in turn, and
/// what the node counted in its own folder by the time the last was
/// answered. `kept`, where there is one, is a message another session
/// said that the node's store holds before the first is sent.
async fn counted_for(
    kept: Option<Value>,
    said: impl FnOnce(i64) -> Vec<Value> + Send + 'static,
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
        let said = said(jiff::Timestamp::now().as_millisecond());
        (said.into_iter())
            .map(|message| present.ask(&json!({"Send": {"message": message}})))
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

/// A hold another session said to the whole machine, as a store keeps
/// it.
fn machines_hold() -> Value {
    json!({
        "v": 1, "id": "1797397280000-P9R1KI-1-b", "from": "P9R1KI", "to": ["#machine"],
        "intent": "hold", "text": "a restart",
    })
}

// Nothing said which refusals a session on a machine made for the
// person would not have met, or how often one was: each was found
// when a session tripped on it and told of it (16 December 2026).
#[tokio::test]
async fn a_refusal_a_session_meets_because_it_is_a_workers_is_counted_on_its_machine() {
    let (answered, counted) = counted_for(Some(machines_hold()), |now| {
        let mut answering = message(now + 5, &["@P9R1KI"], "fyi");
        answering["re"] = machines_hold()["id"].clone();
        vec![
            message(now, &["@P9R1KI"], "fyi"),
            message(now + 1, &["#peer/p9r1ki"], "fyi"),
            message(now + 2, &["#machine"], "fyi"),
            message(now + 3, &["#machine"], "fyi"),
            message(now + 4, &["@P9R1KI"], "hold"),
            answering,
        ]
    })
    .await;
    assert!(answered[0].get("Ok").is_some(), "{answered:?}");
    let whys: Vec<&str> = (answered[1..].iter())
        .map(|refused| refused["Err"].as_str().unwrap_or_default())
        .collect();
    assert!(whys[1].contains("whole machine's"), "{whys:?}");
    assert!(whys[2].contains("whole machine's"), "{whys:?}");
    assert!(whys[3].contains("can't say a hold"), "{whys:?}");
    assert!(whys[4].contains("which a worker can't say"), "{whys:?}");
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

#[tokio::test]
async fn a_message_refused_because_its_sender_is_a_workers_is_counted_as_the_difference_it_is() {
    let (answered, counted) = counted_for(None, |now| {
        let mut ending = message(now + 2, &["@P9R1KI"], "fyi");
        ending["endsHold"] = json!(true);
        vec![
            message(now, &["@P9R1KI"], "hold"),
            message(now + 1, &["#quest/wcjqsg"], "pivot"),
            ending,
            message(now + 3, &["#machine"], "fyi"),
            message(now + 4, &["#repo/mycelium", "#All"], "fyi"),
            message(now + 5, &["#quest"], "fyi"),
            message(now + 6, &["#peer"], "question"),
            message(now + 7, &["#outside"], "fyi"),
            message(now + 8, &["#Outside/github"], "fyi"),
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
            ("socket:end-hold", 1),
            ("socket:say-intent", 2),
            ("socket:say-to-kind", 2),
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
