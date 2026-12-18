//! A park dated before now steered to a session parked this boot, its
//! holder running and that holder's record saying its program runs:
//! it is answered as put and left in the inbox, and does not wake the
//! session, since it asks what is already so. A park dated ahead
//! steered to the same session wakes it, and so do a pause, a stop, a
//! resume and words, each steered once saying no time and once dated
//! as the first park is, and each is left in the inbox once, as it
//! was steered. So it is where the session's presence names its
//! holder's wake file, and where only its park marker does. Where the
//! holder's record says its program is parked too, the cases lie
//! beside (`left_asleep/README.md`).

use super::*;

mod answered_bare;
mod asks_no_turn;
mod rest_parked;
mod written_nowhere;

/// Holds a session in `held` as `id` by a holder that runs, its
/// record saying its program is parked, answering what lets its
/// stand-ins go as the test ends.
fn held_parked(held: &Path, id: &str) -> LetGo {
    let (holder, program) = holds_for_real(held, id);
    let let_go = LetGo(vec![holder, program]);
    let record = held.join(format!("{id}.json"));
    let mut kept: Value = serde_json::from_slice(&fs::read(&record).expect("the record is read"))
        .expect("the record is JSON");
    kept["parked"] = json!(true);
    fs::write(&record, kept.to_string()).expect("the record says its program is parked");
    let_go
}

/// A time before now.
const PAST: &str = "2020-01-01T00:00:00Z";

/// Steers `steer` to DOZING through `client` as its ask `id`,
/// answering what the node said of it.
async fn steered(client: &mut Speaking, id: usize, steer: &Value) -> Value {
    client
        .ask(json!({"id": id, "ask": "steer", "address": "DOZING", "steer": steer}))
        .await;
    client.next().await
}

/// Steers a park dated before now, then one dated ahead, then a
/// pause, a stop, a resume and words, each of the four saying no time
/// and then dated as the first park, to DOZING, parked this boot on
/// skiff under a running holder whose wake file its presence names or,
/// where `marked`, only its park marker does.
async fn left_asleep_then_woken(marked: bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node) = alone(&store, "skiff", &socket);
    let held = held_of(&socket);
    let wake = held.join("e0r1.wake");
    let now = jiff::Timestamp::now().to_string();
    let mut presence = json!({"session": "s-dozing", "addresses": ["DOZING"],
                              "state": "parked", "at": now});
    if marked {
        let names = json!({"session": "s-dozing", "addresses": ["DOZING"], "wake": wake});
        fs::create_dir_all(parks_of(&socket)).expect("the parks' folder is made");
        fs::write(parks_of(&socket).join("s-dozing.json"), names.to_string()).expect("a marker");
    } else {
        presence["wake"] = json!(wake);
    }
    let mut watching = watching_sessions(&socket).await;
    store.start_here("s-dozing", presence, false);
    let (holder, program) = holds_for_real(&held, "e0r1");
    let _let_go = LetGo(vec![holder, program]);
    changed_to(&mut watching, &["session:s-dozing"], |_| true).await;
    let mut client = Speaking::greeted(&socket).await;

    let park = json!({"act": "park", "at": PAST, "from": "OAR001"});
    let put = steered(&mut client, 1, &park).await;
    assert_eq!(
        put["steered"]["machine"],
        json!("skiff"),
        "a park for a parked session is answered as put: {put}"
    );
    assert!(!wake.exists(), "a park wakes no session already parked");
    let inbox = inboxes(&socket).join("DOZING");
    assert_eq!(held_in(&inbox), [park], "the park waits in the inbox");
    let wakes = [
        json!({"act": "park", "at": "2999-01-01T00:00:00Z", "from": "OAR001"}),
        json!({"act": "pause", "from": "OAR001"}),
        json!({"act": "pause", "at": PAST, "from": "OAR001"}),
        json!({"act": "stop", "from": "OAR001"}),
        json!({"act": "stop", "at": PAST, "from": "OAR001"}),
        json!({"act": "resume", "from": "OAR001"}),
        json!({"act": "resume", "at": PAST, "from": "OAR001"}),
        json!({"text": "carry on", "from": "OAR001"}),
        json!({"text": "carry on", "at": PAST, "from": "OAR001"}),
    ];
    for (id, steer) in (2..).zip(wakes) {
        let put = steered(&mut client, id, &steer).await;
        assert_eq!(
            put["steered"]["machine"],
            json!("skiff"),
            "{steer} for a parked session is answered as put: {put}"
        );
        assert!(wake.exists(), "{steer} wakes a parked session");
        fs::remove_file(&wake).expect("the wake file is taken away");
        let left = held_in(&inbox);
        assert!(
            left.contains(&steer),
            "{steer} waits in the inbox as steered: {left:?}"
        );
        assert_eq!(left.len(), id, "{steer} is left once: {left:?}");
    }
}

#[tokio::test]
async fn a_park_wakes_no_session_parked_with_a_holder() {
    left_asleep_then_woken(false).await;
}

#[tokio::test]
async fn a_park_wakes_no_session_whose_wake_file_only_its_park_marker_names() {
    left_asleep_then_woken(true).await;
}
