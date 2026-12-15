//! Whether sessions rest parked, asked of skiff's node itself
//! ([`Shared::rest_parked`]) of session records laid by hand:
//! sessions none of which is here, a session the node holds whose
//! holder is gone, one parked in a host, one that parked in another
//! boot, one whose wake lies in another holders' folder, one listed
//! by its id, and the node's turns left unlooked at where it holds
//! none for the session. Asked of [`lies_parked`] alone: a holder's
//! record left unread once its wake file stands.

use super::*;
use crate::node::parked_already::lies_parked;
use crate::node::standing::Boot;
use crate::node::tests::told_lost::started;

/// The address sdozing is listed by, its id.
const LISTED: &str = "sdozing";

/// Skiff's node over `dir`, its inboxes in `dir`'s `steer`.
fn skiff_over(dir: &Path) -> Shared<Memory> {
    let mut skiff = started(dir, &Memory::default());
    skiff.steers = dir.join("steer");
    skiff
}

/// A record of the session sdozing laid by hand: ended on `machine`,
/// its presence saying parked, and held there as e0r1. It is listed by
/// its id, the one address its presence says being longer than a
/// cell's.
fn held_by_the_node(machine: &str) -> Session {
    let too_long = "z".repeat(forage::ADDRESS_MOST + 1);
    serde_json::from_value(json!({
        "id": LISTED, "address": LISTED, "machine": machine, "groups": [],
        "state": "ended", "at": "2026-12-14T18:00:00Z", "held": "e0r1",
        "presence": {"session": LISTED, "addresses": [too_long], "state": "parked"},
    }))
    .expect("a session")
}

/// `session` with `also` laid over what its presence says.
fn saying_also(session: &Session, also: &Value) -> Session {
    let mut presence = Value::clone(&session.presence);
    let said = presence.as_object_mut().expect("an object");
    said.extend(also.as_object().expect("an object").clone());
    Session {
        presence: presence.into(),
        ..session.clone()
    }
}

#[test]
fn no_session_rests_parked_where_none_of_them_is_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_over(dir.path());
    let _let_go = held_parked(&skiff.held, "e0r1");
    assert!(
        skiff.rest_parked(&[held_by_the_node("skiff")], LISTED),
        "one here rests parked"
    );
    assert!(
        !skiff.rest_parked(&[held_by_the_node("tern")], LISTED),
        "one on tern is no session of skiff's to judge"
    );
    assert!(
        !skiff.rest_parked(&[], LISTED),
        "and none at all rests nowhere"
    );
}

#[test]
fn a_session_the_node_holds_rests_only_while_its_holder_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_over(dir.path());
    let dozing = [held_by_the_node("skiff")];
    assert!(
        !skiff.rest_parked(&dozing, LISTED),
        "no holder that runs keeps a record of it, so nothing says it is parked"
    );
    let let_go = held_parked(&skiff.held, "e0r1");
    assert!(
        skiff.rest_parked(&dozing, LISTED),
        "its holder runs and says so"
    );
    drop(let_go);
    let patience = std::time::Instant::now() + PATIENCE;
    while skiff.rest_parked(&dozing, LISTED) && std::time::Instant::now() < patience {
        std::thread::yield_now();
    }
    assert!(
        !skiff.rest_parked(&dozing, LISTED),
        "its holder is gone, though the record it left still says parked"
    );
}

#[test]
fn a_session_parked_in_a_host_does_not_rest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_over(dir.path());
    let _let_go = held_parked(&skiff.held, "e0r1");
    let dozing = held_by_the_node("skiff");
    let host = json!({"hosted": {"host": "harbour-background", "conversation": "c-01a1"}});
    let hosted = saying_also(&dozing, &host);
    let in_none = saying_also(&dozing, &json!({"hosted": true}));
    let unnamed = saying_also(&dozing, &json!({"hosted": {}}));
    assert!(skiff.rest_parked(&[dozing], LISTED), "in no host");
    assert!(
        skiff.rest_parked(&[in_none], LISTED),
        "a `hosted` that is no object is taken here as no host"
    );
    assert!(
        !skiff.rest_parked(&[unnamed], LISTED),
        "and one that is an object as a host, named or not"
    );
    assert!(
        !skiff.rest_parked(&[hosted], LISTED),
        "its host wakes it, by what the node reads none of"
    );
}

#[test]
fn a_session_that_parked_in_another_boot_does_not_rest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = skiff_over(dir.path());
    skiff.boot = Boot {
        id: Some("this-boot".to_owned()),
        began: None,
    }
    .into();
    let _let_go = held_parked(&skiff.held, "e0r1");
    let dozing = held_by_the_node("skiff");
    let parked_in = |boot: &str| saying_also(&dozing, &json!({"owner": {"bootId": boot}}));
    assert!(
        skiff.rest_parked(&[parked_in("this-boot")], LISTED),
        "it parked in the boot the node runs in"
    );
    assert!(
        !skiff.rest_parked(&[parked_in("another-boot")], LISTED),
        "a park of another boot has no holder left to wake it"
    );
}

#[test]
fn a_session_is_judged_by_the_holder_in_the_folder_its_wake_lies_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_over(dir.path());
    let beside = dir.path().join("other.held");
    let _let_go = held_parked(&skiff.held, "e0r1");
    let (holder, program) = holds_for_real(&beside, "e0r1");
    let _let_go_beside = LetGo(vec![holder, program]);
    let _let_go_parked_beside = held_parked(&beside, "e0r2");
    let dozing = held_by_the_node("skiff");
    let woken_by = |id: &str| Session {
        held: None,
        ..saying_also(&dozing, &json!({"wake": hold::wake(&beside, id)}))
    };
    assert!(
        skiff.rest_parked(std::slice::from_ref(&dozing), LISTED),
        "the node's own holder e0r1 says its program is parked"
    );
    assert!(
        !skiff.rest_parked(&[woken_by("e0r1")], LISTED),
        "the holder e0r1 its wake lies beside says its program runs"
    );
    assert!(
        skiff.rest_parked(&[woken_by("e0r2")], LISTED),
        "the holder e0r2 beside it, which the node holds none of, says its program is parked"
    );
}

#[test]
fn a_session_listed_by_its_id_rests_until_a_steer_waits_unread_at_its_id() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_over(dir.path());
    let _let_go = held_parked(&skiff.held, "e0r1");
    let dozing = [held_by_the_node("skiff")];
    let dashed = Session {
        id: "s-napping".to_owned(),
        address: "s-napping".to_owned(),
        ..held_by_the_node("skiff")
    };
    assert!(skiff.rest_parked(&dozing, LISTED), "nothing waits for it");
    assert!(
        !skiff.rest_parked(&[dashed], "s-napping"),
        "an id that names no inbox can't be read as having nothing unread"
    );
    let inbox = skiff.steers.join("SDOZING");
    fs::create_dir_all(&inbox).expect("the inbox is made");
    let words = json!({"text": "carry on", "from": "OAR001"});
    fs::write(inbox.join("1.json"), words.to_string()).expect("words are left unread");
    assert!(
        !skiff.rest_parked(&dozing, LISTED),
        "words wait in the inbox of the address it is listed by"
    );
}

#[test]
fn judging_one_no_turn_is_held_for_looks_at_no_turns() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_over(dir.path());
    let _let_go = held_parked(&skiff.held, "e0r1");
    assert!(
        skiff.rest_parked(&[held_by_the_node("skiff")], LISTED),
        "it rests, the node holding no turn for it"
    );
    assert!(
        skiff.lock().turns.due(tokio::time::Instant::now()),
        "the turns were not looked at, so the look holders wait on is still due"
    );
}

#[test]
fn no_holders_record_is_read_once_a_wake_file_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let wake = dir.path().join("e0r1.wake");
    let read = std::cell::Cell::new(0);
    let parked = || {
        read.set(read.get() + 1);
        Some(true)
    };
    assert!(
        lies_parked(&wake, parked),
        "no wake stands, and it is parked"
    );
    assert_eq!(read.get(), 1, "its record is read once");
    fs::write(&wake, "").expect("a wake is left for its holder");
    assert!(!lies_parked(&wake, parked), "a wake stands for its holder");
    assert_eq!(
        read.get(),
        1,
        "the record is not read again once the wake is seen to stand"
    );
}
