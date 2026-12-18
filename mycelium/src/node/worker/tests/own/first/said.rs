//! A machine's record says how its holds follow the harness laid
//! for its sessions: that none has gone first on it, that one went
//! and nothing is known of it, that it came back, or that it didn't
//! and the lay stopped there, with which hold went, when and why.
//! So whoever laid a harness reads of the machine what once stood
//! only in one line of its node's log.

use super::*;

/// What `machine`'s record says of its lay, as it is measured now.
fn lay(machine: &Shared<Memory>) -> Value {
    serde_json::to_value(machine.measure()).expect("a machine's record")["lay"].clone()
}

/// Whether `said` is a time, as a record says one.
fn is_a_time(said: &Value) -> bool {
    (said.as_str()).is_some_and(|at| at.parse::<jiff::Timestamp>().is_ok())
}

/// Has what `machine`'s node keeps of its lay say the first hold
/// went an hour ago, so it is past waiting on.
fn went_an_hour_ago(machine: &Shared<Memory>) {
    let file = machine.held.join("laid-harness.first");
    let mut kept: Value =
        serde_json::from_slice(&fs::read(&file).expect("what is kept")).expect("a kept lay");
    let then = jiff::Timestamp::now() - std::time::Duration::from_secs(3600);
    kept["first"]["at"] = json!(then.to_string());
    fs::write(file, kept.to_string()).expect("what is kept is written");
}

// A lay that stopped was said in one line of its node's log and to
// each hold refused, so a machine sat on an old harness unseen. Its
// record says it: which hold went first, when and why, and that it
// lifted once a harness is laid anew, before any hold asks again.
#[tokio::test]
async fn a_machines_record_says_its_lay_stopped_with_the_hold_and_why_and_then_that_it_lifted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        assert_eq!(
            lay(&machine),
            json!({"state": "laid"}),
            "a harness is laid and no hold has gone first on it"
        );

        the_first_goes_and_the_second_waits(&machine, &dir);
        let waiting = lay(&machine);
        assert_eq!(
            (&waiting["state"], &waiting["hold"], waiting.get("why")),
            (&json!("waiting"), &json!(FIRST), None),
            "the first went and nothing is known of it: {waiting}"
        );
        assert!(is_a_time(&waiting["at"]), "and when it went: {waiting}");

        ends(&machine.held, FIRST);
        let refused = follows(&machine, "01b2");
        assert_eq!(refused["lay"], "stopped", "the lay stopped: {refused}");
        assert_eq!(
            lay(&machine),
            json!({"state": "stopped", "hold": FIRST, "at": waiting["at"], "why": "ended"}),
            "the record says it stopped, which hold went, when and why"
        );

        lays(&dir, "two");
        assert_eq!(
            lay(&machine),
            json!({"state": "laid"}),
            "a harness laid anew lifts it, though no hold has asked since"
        );
    })
    .await
    .expect("the worker's run");
}

// A machine follows a laid harness once its first hold is back, and
// only then: the record says so by what the node kept of the first,
// and a machine whose link names no harness, or whose sessions run
// as its node's own account, which keeps nothing of a lay, says
// nothing of one.
#[tokio::test]
async fn a_machines_record_says_its_lay_followed_once_the_first_hold_is_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        the_first_goes_and_the_second_waits(&machine, &dir);
        let holdings = Holdings::default();
        below(&dir, P4242, 500);
        assert_eq!(present(&machine, &holdings), json!({"Ok": "Present"}));
        assert_eq!(
            lay(&machine)["state"],
            "waiting",
            "its old program's presence proves nothing"
        );

        begins(&machine.held, FIRST, P4444);
        below(&dir, P4444, 900);
        assert_eq!(present(&machine, &holdings), json!({"Ok": "Present"}));
        let followed = lay(&machine);
        assert_eq!(
            (&followed["state"], &followed["hold"], followed.get("why")),
            (&json!("followed"), &json!(FIRST), None),
            "the first is back, so the machine follows the lay: {followed}"
        );

        let link = dir.join("profiles").join(crate::take::harness::NAME);
        fs::remove_file(link).expect("the link goes");
        assert_eq!(
            lay(&machine),
            Value::Null,
            "a link that names no harness says nothing of a lay"
        );
        lays(&dir, "one");
        assert_eq!(
            lay(&machine)["state"],
            "followed",
            "and its link back, as before"
        );

        machine.starts_apart = false;
        assert_eq!(
            lay(&machine),
            Value::Null,
            "a node that keeps nothing of a lay says nothing of one"
        );
    })
    .await
    .expect("the worker's run");
}

// A first whose holder began a program since, in which its session
// was never present, is lost too, for another cause than a hold that
// ended: the record says which, in the node's own word and never its
// sentence, since a record is read on every machine of its realm.
#[tokio::test]
async fn a_machines_record_says_a_first_that_was_never_present_again_as_absent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        the_first_goes_and_the_second_waits(&machine, &dir);
        begins(&machine.held, FIRST, P4444);
        went_an_hour_ago(&machine);
        let refused = follows(&machine, "01b2");
        assert_eq!(refused["lay"], "stopped", "the lay stopped: {refused}");
        let stopped = lay(&machine);
        assert_eq!(
            (&stopped["state"], &stopped["hold"], &stopped["why"]),
            (&json!("stopped"), &json!(FIRST), &json!("absent")),
            "the first began a program its session was never present from: {stopped}"
        );
    })
    .await
    .expect("the worker's run");
}

// A first whose holder couldn't start what was named falls back to
// the program it held and is present within seconds, which is no
// coming back: the record says the lay stopped for a start that
// failed, and nothing of what the failed start said.
#[tokio::test]
async fn a_machines_record_says_a_first_whose_named_start_failed_as_unstarted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = machine(dir.path());
    let dir = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let holdings = Holdings::default();
        the_first_falls_back_and_the_lay_stops(&machine, &dir, &holdings, &tried(FIRST));
        let stopped = lay(&machine);
        assert_eq!(
            (&stopped["state"], &stopped["hold"], &stopped["why"]),
            (&json!("stopped"), &json!(FIRST), &json!("unstarted")),
            "the first's holder couldn't start what was named: {stopped}"
        );
        assert!(
            !stopped.to_string().contains("os error"),
            "and the record holds no word nor number of the start that failed: {stopped}"
        );
    })
    .await
    .expect("the worker's run");
}
