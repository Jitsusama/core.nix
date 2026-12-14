//! A pause and a park steered with no words to a session parked this
//! boot, its holder running: each is answered as put and left in the
//! inbox, and neither wakes the session, since a pause is read at its
//! next start and a park asks what is already so. A pause with words,
//! a stop, a resume and words steered to the same session each wake
//! it. So it is where the session's presence names its holder's wake
//! file, and where only its park marker does.

use super::*;

/// Steers `steer` to DOZING through `client` as its ask `id`,
/// answering what the node said of it.
async fn steered(client: &mut Speaking, id: usize, steer: &Value) -> Value {
    client
        .ask(json!({"id": id, "ask": "steer", "address": "DOZING", "steer": steer}))
        .await;
    client.next().await
}

/// Steers a pause and a park, then a pause with words, a stop, a
/// resume and words, to DOZING, parked this boot on skiff under a
/// running holder whose wake file its presence names or, where
/// `marked`, only its park marker does.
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

    let pause = json!({"act": "pause", "from": "OAR001"});
    let park = json!({"act": "park", "at": now, "from": "OAR001"});
    for (id, steer) in (1..).zip([pause, park]) {
        let act = steer["act"].as_str().expect("an act");
        let put = steered(&mut client, id, &steer).await;
        assert_eq!(
            put["steered"]["machine"],
            json!("skiff"),
            "a {act} for a parked session is answered as put: {put}"
        );
        assert!(!wake.exists(), "a {act} wakes no session already parked");
        let left = held_in(&inboxes(&socket).join("DOZING"));
        assert_eq!(left.len(), id, "the {act} waits in the inbox: {left:?}");
        assert!(
            left.iter().any(|one| one["act"] == json!(act)),
            "the inbox holds a {act}: {left:?}"
        );
    }
    let hush = json!({"act": "pause", "text": "hold on", "from": "OAR001"});
    let stop = json!({"act": "stop", "from": "OAR001"});
    let resume = json!({"act": "resume", "from": "OAR001"});
    let words = json!({"text": "carry on", "from": "OAR001"});
    for (id, steer) in (3..).zip([hush, stop, resume, words]) {
        let put = steered(&mut client, id, &steer).await;
        assert_eq!(
            put["steered"]["machine"],
            json!("skiff"),
            "{steer} for a parked session is answered as put: {put}"
        );
        assert!(wake.exists(), "{steer} wakes a parked session");
        fs::remove_file(&wake).expect("the wake file is taken away");
    }
}

#[tokio::test]
async fn a_pause_and_a_park_wake_no_session_parked_with_a_holder() {
    left_asleep_then_woken(false).await;
}

#[tokio::test]
async fn nor_one_whose_holders_wake_file_only_its_park_marker_names() {
    left_asleep_then_woken(true).await;
}
