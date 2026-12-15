//! What a carry is kept as, and what its session is told, once its
//! session is seen back on the machine it was carried from.

use super::*;

/// HARBOR's carry to tern, ordered `hours` ago, as carried from `from`.
pub(super) fn carried_from(from: &str, hours: i64) -> Kept {
    let mut carry = carried(hours);
    carry.line["from"] = json!(from);
    carry
}

/// What is kept of `carry` once `pi-carry`, asked to settle it, answers
/// that it held a tree, where the carry's session was seen back on the
/// machine it was carried from while `pi-carry` was asked.
pub(super) fn held_while_seen_back(carry: &Kept) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gate = dir.path().join("gate");
    let made = std::process::Command::new("mkfifo")
        .arg(&gate)
        .status()
        .expect("mkfifo runs");
    assert!(made.success(), "the gate is made");
    // It answers only once the gate is opened, so the carry's session
    // is seen back while it is asked.
    let (program, _given) = stand_in(
        dir.path(),
        &format!(
            "cat {} > /dev/null\necho '{{\"kind\":\"failed\",\"why\":\"a tree holds work\"}}'\nexit 1",
            gate.display()
        ),
    );
    let settler = settler(dir.path(), program, PATIENCE);
    let (told, kept) = mpsc::channel();
    assert!(
        settler.settle(carry, move |_| told.send(()).expect("the test waits")),
        "it begins"
    );
    assert_eq!(
        settler.stands(carry, State::Back, None),
        State::Back,
        "its session is seen back while pi-carry is asked"
    );
    // Opened off the test's thread, so a pi-carry that never reads the
    // gate fails the test in time rather than hanging it.
    std::thread::spawn(move || {
        drop(fs::OpenOptions::new().write(true).open(&gate));
    });
    // The settler waits on past its patience, so waiting no longer
    // than it would fail a loaded machine just as the answer comes;
    // ten times it fails only one that never answers.
    kept.recv_timeout(PATIENCE * 10)
        .expect("it is kept in time");
    let settled = settler.settled().expect("it reads");
    let kept = settled.get(&carry.id);
    kept.expect("wanted the carry's answer kept").clone()
}

// A carry whose trees pi-carry held is kept for good once its session
// is seen back, by a why that names the machine it came back to: the
// one the carry itself says it was carried from.
#[test]
fn a_held_carry_seen_back_is_kept_saying_the_machine_its_session_came_back_to() {
    for from in ["osprey", "skiff"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let settler = settler(dir.path(), dir.path().join("pi-carry"), PATIENCE);
        let carry = carried_from(from, 25);
        assert_eq!(
            settler.stands(&carry, State::Back, None),
            State::Back,
            "its session is seen back on {from}"
        );
        settler
            .keep(&carry.id, &Outcome::Held("a tree holds work".into()))
            .expect("its held line is kept");
        let lines = settler.settled().expect("it reads");
        assert_eq!(
            settler.stands(&carry, State::Carrying, lines.get(&carry.id)),
            State::Carrying,
            "its session ended on {from} since"
        );
        let lines = settler.settled().expect("it reads");
        let said = lines.get(&carry.id).expect("its carry keeps a line");
        assert_eq!(
            (&said["did"], &said["why"], &said["again"]),
            (
                &json!("kept"),
                &json!(format!("its session came back to {from}")),
                &Value::Null
            ),
            "kept for good, saying where its session came back to: {said}"
        );
    }
}

// Trees whose session came back to them are its own again, so it is
// told nothing of them, on whichever machine that is.
#[test]
fn a_session_that_came_back_to_its_trees_is_told_nothing_of_them() {
    for from in ["osprey", "skiff"] {
        let carry = carried_from(from, 30);
        let held = Outcome::Held("a tree holds work".to_owned());
        let back = Outcome::Kept(format!("its session came back to {from}"));
        assert_eq!(
            telling(&carry, Some(&held.said()), &back),
            None,
            "the trees left on {from} are its session's again"
        );
    }
}

// A why of pi-carry's own that only opens as that word does, or that
// names another machine, is no word of a session come back: its trees
// stay for good and its session is told so.
#[test]
fn trees_kept_by_a_why_that_only_opens_as_a_return_does_are_told_as_kept_for_good() {
    let carry = carried_from("skiff", 30);
    let held = Outcome::Held("a tree holds work".to_owned());
    for why in [
        "its session came back",
        "its session came back to skiff's trees too late",
        "its session came back to osprey",
    ] {
        let kept = Outcome::Kept(why.to_owned());
        assert_eq!(
            telling(&carry, Some(&held.said()), &kept),
            Some(format!(
                "The trees your carry from skiff to tern left on skiff weren't let go; \
                 pi-carry said: {why}. They stay for good: take what's in them, or let \
                 them go on skiff by hand."
            )),
            "a session is told its trees stay for good, and why as pi-carry said it"
        );
    }
}

// An answer that pi-carry held a tree, kept once the carry's session
// was seen back while it was asked, is kept for good by a why that
// names the machine the carry itself says it was carried from.
#[test]
fn a_held_answer_kept_once_its_session_came_back_names_where_it_came_back_to() {
    let said = held_while_seen_back(&carried_from("osprey", 25));
    assert_eq!(
        (&said["did"], &said["why"], &said["again"]),
        (
            &json!("kept"),
            &json!("its session came back to osprey"),
            &Value::Null
        ),
        "kept for good, saying where its session came back to: {said}"
    );
}
