//! The steers that wake a session parked on a worker machine, as its
//! node tells them to that hold's holder when it marks the hold
//! parked: the inbox of each address the session presenting in that
//! hold is judged by, and which steers wake it. A program writes
//! that file for itself where it may write beside its hold; a
//! worker's session may not, and without the file nothing wakes it
//! for a steer a link carried, which only its holder's watch wakes
//! for. Each is read here as a holder reads it.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::super::asker::asked;
use super::super::presence;
use super::super::reads::{client_with, worker_machine};
use crate::hold::steering::Steers;
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::steer::Steer;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// Has session 01c3, which says `addresses`, present in hold 5e551011
/// of `machine` and ask that hold marked parked.
async fn parks(machine: &Shared<Memory>, addresses: &[&str]) {
    let mut says = presence("01c3", addresses[0]);
    says["addresses"] = json!(addresses);
    let said = json!({"Presence": {"presence": says}});
    let (session, answer) = asked(client_with(machine, &Holdings::default()), said).await;
    assert_eq!(answer, json!({"Ok": "Present"}), "it is present");
    let (_, parked) = asked(session, json!({"ParkOwn": {}})).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "its hold is marked parked");
}

/// Whether a steer that wakes the program of hold 5e551011 waits, as
/// its holder reads the file the hold names for that in `held`: none
/// where no such file stands.
fn waits(held: &Path) -> bool {
    let told = Steers::read(&crate::hold::steers(held, "5e551011"));
    told.as_ref().is_some_and(Steers::waiting)
}

/// Whether `steer`, delivered to `address` on `machine` as the far
/// end of a link delivers one, waits to wake the program of hold
/// 5e551011; the steer is taken out of its inbox again.
fn wakes(machine: &Shared<Memory>, held: &Path, address: &str, steer: &Value) -> bool {
    let steer = Steer::new(address, steer).expect("a steer");
    let name = steer.deliver(&machine.steers).expect("it is delivered");
    let waits = waits(held);
    fs::remove_file(machine.steers.join(address).join(name)).expect("it is taken");
    waits
}

// A resume sent from another machine reaches a worker's parked
// session by a link, whose far end writes the inbox alone: only this
// file has its holder wake the session for it.
#[tokio::test]
async fn a_hold_marked_parked_is_told_which_steers_wake_its_session() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    parks(&machine, &["7WRKR3"]).await;

    assert!(!waits(&held), "with no steer in its inbox, none waits");
    let waking = [
        json!({"act": "resume", "from": "OAR001"}),
        json!({"act": "close", "from": "OAR001"}),
        json!({"act": "fill", "text": "ready", "from": "OAR001"}),
        json!({"act": "move", "to": "pi", "from": "OAR001"}),
        json!({"act": "carry", "to": "tern", "from": "OAR001"}),
        json!({"act": "ordered-carry", "to": "tern", "why": "skiff is full"}),
        json!({"act": "answer", "want": "w1", "value": "yes", "from": "OAR001"}),
        json!({"text": "carry on", "from": "OAR001"}),
        json!({"act": "resume", "text": "carry on", "from": "OAR001"}),
    ];
    for steer in waking {
        assert!(
            wakes(&machine, &held, "7WRKR3", &steer),
            "{steer} wakes it, as its harness says where it writes the file itself"
        );
    }
    let asleep = [
        json!({"act": "pause", "from": "OAR001"}),
        json!({"act": "stop", "from": "OAR001"}),
        json!({"act": "park", "at": "2020-01-01T00:00:00Z", "from": "OAR001"}),
        json!({"act": "park", "at": "2999-01-01T00:00:00Z", "from": "OAR001"}),
    ];
    for steer in asleep {
        assert!(
            !wakes(&machine, &held, "7WRKR3", &steer),
            "{steer} wakes none, and is read at the session's next start"
        );
    }
}

#[tokio::test]
async fn each_address_its_session_says_is_an_inbox_its_holder_watches() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    parks(&machine, &["7WRKR3", "quay01"]).await;

    let words = json!({"text": "carry on", "from": "OAR001"});
    for address in ["7WRKR3", "QUAY01"] {
        assert!(
            wakes(&machine, &held, address, &words),
            "words left for {address}, an address it says, wake it"
        );
    }
}

// A session is reached by the addresses its presence is judged by,
// the first it lists and those it lists last, so its holder watches
// those inboxes and none past them.
#[tokio::test]
async fn no_inbox_is_watched_past_the_addresses_its_presence_is_judged_by() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    let listed: Vec<String> = (0..66).map(|at| format!("WREN{at:02}")).collect();
    let said: Vec<&str> = listed.iter().map(String::as_str).collect();
    parks(&machine, &said).await;

    let words = json!({"text": "carry on", "from": "OAR001"});
    for kept in ["WREN00", "WREN65"] {
        assert!(
            wakes(&machine, &held, kept, &words),
            "words left for {kept}, an address its presence is judged by, wake it"
        );
    }
    assert!(
        !wakes(&machine, &held, "WREN01", &words),
        "words left for WREN01, listed past the most a presence is judged by, wake none"
    );
}

// A steer's line may say who asked it, a key no reader here names:
// the line wakes the session as one without it does, and the holder
// that read it leaves it in its inbox as it was laid, for the
// session to read whole.
#[tokio::test]
async fn a_line_bearing_who_asked_wakes_its_session_and_stays_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    parks(&machine, &["7WRKR3"]).await;
    let line = concat!(
        r#"{"act":"resume","from":"OAR001","asked":{"by":"person","#,
        r#""surface":"launcher","at":"2031-01-01T07:30:00Z"}}"#
    );
    let inbox = machine.steers.join("7WRKR3");
    fs::create_dir_all(&inbox).expect("its inbox is made");
    let laid = inbox.join("1-asked.json");
    fs::write(&laid, line).expect("the line is laid");

    assert!(
        waits(&held),
        "a resume whose line says who asked it wakes the session"
    );
    assert_eq!(
        fs::read_to_string(&laid).ok().as_deref(),
        Some(line),
        "the line stays in its inbox as it was laid, for the session to read"
    );
}

/// Whether hold 5e551011 of a worker machine is told of any steers
/// as it is marked parked while its store keeps the presence
/// `changed` makes of one naming that hold's wake: this machine's
/// own, or tern's where `far`.
async fn told_beside(session: &str, far: bool, changed: impl Fn(&mut Value, &Path)) -> bool {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    let mut said = presence(session, "KITE01");
    said["wake"] = json!(crate::hold::wake(&held, "5e551011"));
    changed(&mut said, &held);
    if far {
        said["machine"] = json!("tern");
        let kept = machine.store.put_presence(session, "tern", &said);
        assert!(kept.is_ok(), "tern's presence is kept: {kept:?}");
    } else {
        machine.store.start_here(session, said, false);
    }
    let parking = json!({"ParkOwn": {}});
    let (_, parked) = asked(client_with(&machine, &Holdings::default()), parking).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "the hold is marked parked");
    crate::hold::steers(&held, "5e551011").exists()
}

// A hold is woken for the steers of the session that presents in it
// and no other's, and through no folder but a steer inbox: a
// presence is its session's own word.
#[tokio::test]
async fn only_a_session_presenting_in_the_hold_names_the_inboxes_it_is_woken_by() {
    assert!(
        told_beside("0f4d", false, |_, _| ()).await,
        "this machine's session whose presence names the hold's wake is the one it is told of"
    );
    let ended = |said: &mut Value, _: &Path| said["ended"] = json!("2031-01-01T07:30:00Z");
    assert!(
        !told_beside("0e4d", false, ended).await,
        "one that said it ended names no inbox the hold is woken by"
    );
    let shapeless = |said: &mut Value, _: &Path| {
        said["addresses"] = json!(["../elsewhere", "", "two words", 7]);
    };
    assert!(
        !told_beside("0b4d", false, shapeless).await,
        "one whose addresses are no letters and digits names no inbox"
    );
    let anothers = |said: &mut Value, held: &Path| {
        said["wake"] = json!(crate::hold::wake(held, "b0b0d1ce"));
    };
    assert!(
        !told_beside("0a4d", false, anothers).await,
        "one presenting in another hold names no inbox this one is woken by"
    );
    assert!(
        !told_beside("02f9", true, |_, _| ()).await,
        "another machine's session names no inbox a hold here is woken by"
    );
}

// The file is the hold's, and a holder reads it at each park: one an
// earlier session of the hold left would have its holder wake the
// hold for another session's steers.
#[tokio::test]
async fn a_hold_no_session_presents_in_is_told_of_no_steers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    let earlier = json!({
        "inboxes": [machine.steers.join("7WRKR3")],
        "wakes": {"acts": [], "talk": true, "resumeWithWords": false},
    });
    fs::write(crate::hold::steers(&held, "5e551011"), earlier.to_string()).expect("one left");
    let words = Steer::new("7WRKR3", &json!({"text": "carry on"})).expect("a steer");
    words.deliver(&machine.steers).expect("it is delivered");
    assert!(
        waits(&held),
        "as an earlier session left it, the hold is woken"
    );

    // A process in the hold, where no session presents, asks its park.
    let parking = json!({"ParkOwn": {}});
    let (_, parked) = asked(client_with(&machine, &Holdings::default()), parking).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "the hold is marked parked");
    assert!(
        !waits(&held),
        "what an earlier session of the hold was woken by wakes the hold no more"
    );
}
