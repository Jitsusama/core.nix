//! What a carry says once its node refused to tell a later session.
//!
//! Those told before it have left by then, so the carry's last line
//! says what became of each: the ones its node carries on, and the
//! ones carried from the command, which end started nowhere where
//! the node can't say whether they would start. A link's end answers
//! that line to whoever asked on another machine, where "this
//! machine" is their own, so each clause names the node by its
//! machine's name, the one the carry is handed as where it runs.
//! Each clause is read alone as often as beside the other, so where
//! both stand each says the name.

use super::*;

/// Why the node couldn't say whether tern would start those told,
/// as a stand-in says it here.
const UNASKED: &str = "tern didn't answer";

/// Three sessions of the quest on `machine`, each carrying once
/// told to.
fn three_on(machine: &str) -> Realm {
    let none = json!({});
    Realm {
        by: Some("WCJQSG".to_owned()),
        sessions: vec![
            session("BUSY01", machine, QUEST, "busy", &none),
            session("NAPS02", machine, QUEST, "busy", &none),
            session("LAST03", machine, QUEST, "busy", &none),
        ],
        carries: ["s-busy01", "s-naps02", "s-last03"]
            .map(str::to_owned)
            .into(),
        untold: Some(("LAST03".to_owned(), STOPPED.to_owned())),
        ..realm()
    }
}

#[test]
fn a_carry_refused_a_later_session_says_whose_node_carries_the_one_told_on() {
    let mut realm = Realm {
        by: Some("WCJQSG".to_owned()),
        carrying_on: ["BUSY01".to_owned()].into(),
        untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
        ..realm()
    };
    let (done, lines) = ordered(&mut realm);
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "it fails past the push, since the node may start the one told on tern: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!(
            "NAPS02 wasn't told: {STOPPED}; BUSY01, told before it, skiff's node carries on \
             to tern without it"
        ),
        "its last line says whose node carries the one told on, by its machine's name"
    );
}

#[test]
fn a_carry_refused_a_later_session_says_whose_node_couldnt_judge_the_starts() {
    let mut realm = Realm {
        by: Some("WCJQSG".to_owned()),
        untold: Some(("NAPS02".to_owned(), STOPPED.to_owned())),
        untaken_again: Some(Untaken::Unasked(UNASKED.to_owned())),
        ..realm()
    };
    let (done, lines) = ordered(&mut realm);
    assert_eq!(
        done,
        Err(Failed { step: Step::Push }),
        "it fails at the push, since nothing started on tern: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!(
            "NAPS02 wasn't told: {STOPPED}; BUSY01, told before it, carry their work into \
             the handover and end, started nowhere, since skiff's node couldn't say whether \
             tern would start them: {UNASKED}"
        ),
        "its last line says whose node couldn't judge the starts, by its machine's name"
    );
}

// Each clause is read alone as often as beside the other, so both
// say the name where both stand.
#[test]
fn a_carry_refused_a_later_session_names_the_node_in_each_clause_where_both_stand() {
    let mut realm = Realm {
        carrying_on: ["BUSY01".to_owned()].into(),
        untaken_again: Some(Untaken::Unasked(UNASKED.to_owned())),
        ..three_on("skiff")
    };
    let (done, lines) = ordered(&mut realm);
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "it fails past the push, since the node may start the first told on tern: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!(
            "LAST03 wasn't told: {STOPPED}; BUSY01, told before it, skiff's node carries on \
             to tern without it; NAPS02, told before it, carry their work into the handover \
             and end, started nowhere, since skiff's node couldn't say whether tern would \
             start them: {UNASKED}"
        ),
        "its last line names the node in each clause, by its machine's name"
    );
}

// Before the command carries on those it told itself, a line says
// what the node carries on too, since it may be the last to name it.
#[test]
fn a_carry_refused_a_later_session_says_whose_node_carries_on_before_it_carries_the_rest() {
    let mut realm = Realm {
        carrying_on: ["BUSY01".to_owned()].into(),
        ..three_on("skiff")
    };
    let (done, lines) = ordered(&mut realm);
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "it fails past the push, since the rest is carried on to tern: {lines:?}"
    );
    let said: Vec<&str> = (lines.iter())
        .filter_map(|line| line["said"].as_str())
        .collect();
    let before = format!(
        "LAST03 wasn't told: {STOPPED}; BUSY01, told before it, skiff's node carries on to \
         tern without it; NAPS02, told before it, carry their work and end, so this carries \
         them on to tern without it"
    );
    let at = said.iter().position(|line| *line == before);
    assert!(
        at.is_some(),
        "a line says whose node carries BUSY01 on, by its machine's name, and that the \
         command carries NAPS02 on: {said:?}"
    );
    assert!(
        at < said.len().checked_sub(1),
        "that line stands ahead of the last, which is said once the rest is carried: {said:?}"
    );
}

// The name is the one the carry is handed as where it runs: carried
// from osprey, the same refusal says osprey's node.
#[test]
fn a_carry_refused_a_later_session_names_the_machine_it_is_handed_as_where_it_runs() {
    let mut realm = Realm {
        carrying_on: ["BUSY01", "NAPS02"].map(str::to_owned).into(),
        ..three_on("osprey")
    };
    let mut lines = Vec::new();
    let asked = Asked::Ordered("it needs the camera");
    let mut say = |line: &Value| lines.push(line.clone());
    let done = carry(&mut realm, QUEST, "osprey", "tern", asked, &mut say);
    assert_eq!(
        done.map(|carried| carried.step),
        Err(Failed { step: Step::Answer }),
        "it fails past the push, since the node may start those told on tern: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!(
            "LAST03 wasn't told: {STOPPED}; BUSY01, NAPS02, told before it, osprey's node \
             carries on to tern without it"
        ),
        "its last line names the machine the carry was handed as where it runs"
    );
}
