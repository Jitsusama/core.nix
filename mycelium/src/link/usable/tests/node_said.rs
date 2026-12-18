//! The tests of where an answer to a line a node said goes: no
//! presence lists a node's name, so it goes by the machine whose
//! node said the line it answers.

use super::*;

/// The line kestrel's node said for a program, which a session
/// elsewhere answers.
const ASKED: &str = "1796321306000-mycelium@kestrel-812-0a1b2c3d";

/// An answer to [`ASKED`], sent to a peer that lives on osprey: a
/// session's answer names some peer, and none answers to a node's
/// name.
fn answer() -> Value {
    json!({"from": "16V6F4", "to": ["@16V6F4"], "re": ASKED})
}

/// What a link finds [`ASKED`] to be, said by the node of `machine`
/// under a program's label.
fn said_by_the_node_of(machine: &'static str) -> impl Fn(&str) -> Option<Value> {
    move |id| {
        let from = format!("mycelium@{machine}");
        (id == ASKED).then(|| json!({"from": from, "to": ["@16V6F4"], "program": "run-placer"}))
    }
}

// A program that is no session has its node say its line, and reads
// what answers it on that node's machine. Nobody lives under a
// node's name, so the answer went only where the peer it names
// lives, and the program that asked never read it. It goes to the
// machine whose node said the line: to a worker, only its own.
#[test]
fn an_answer_to_a_line_a_node_said_goes_to_that_nodes_machine() {
    let to_kestrel = lives_as(true);

    assert!(
        to_kestrel.use_for(&answer(), said_by_the_node_of("kestrel")),
        "kestrel's node said the line, so kestrel is sent its answer"
    );
    assert!(
        !to_kestrel.use_for(&answer(), said_by_the_node_of("osprey")),
        "a worker passes nothing on, so it is sent no answer to another node's line"
    );
    let a_sessions = |id: &str| (id == ASKED).then(|| json!({"from": "16V6F4"}));
    assert!(
        !to_kestrel.use_for(&answer(), a_sessions),
        "an answer to a session's line goes where that session lives, as before"
    );
    assert!(
        !to_kestrel.use_for(&answer(), |_| None),
        "one whose line isn't found is held back, as before"
    );
}

// A machine's name may be spelled with `-`, and its node's name
// spells that `_`, in whatever case the line kept it.
#[test]
fn a_nodes_name_is_read_as_its_machine_spells_it() {
    let presences = [presence(
        "osprey-1",
        Some("osprey"),
        json!({"addresses": ["16V6F4"]}),
    )];
    let to_the_hub = Lives::of(&presences, "kestrel-two", true, NOW);
    let said = |id: &str| (id == ASKED).then(|| json!({"from": "Mycelium@KESTREL_two"}));

    assert!(
        to_the_hub.use_for(&answer(), said),
        "a node's name is its machine's however either is spelled"
    );
}

// Two workers that hang from one machine reach each other only
// through it. So over a link that is no worker's the answer to any
// node's line goes on, since that far end may pass it to the
// machine whose node said it.
#[test]
fn an_answer_to_a_nodes_line_goes_on_through_a_far_end_that_passes_it_on() {
    let through = lives_as(false);

    assert!(
        through.use_for(&answer(), said_by_the_node_of("tern")),
        "kestrel may pass it on to tern, whose node said the line"
    );
    let a_sessions = |id: &str| (id == ASKED).then(|| json!({"from": "16V6F4"}));
    assert!(
        !through.use_for(&answer(), a_sessions),
        "an answer to a session's line is judged by where that session lives"
    );
}

// The sender of the line an answer names is kept with what a link
// holds back, so the answer is judged the same at the next
// catch-up without the line being read again.
#[test]
fn an_answer_held_back_is_judged_again_by_the_node_kept_of_it() {
    let body = json!({"from": "16V6F4", "to": ["@7ARV2T"], "re": ASKED});
    let here = [presence("here-1", None, json!({"addresses": ["7ARV2T"]}))];
    let to_osprey = Lives::of(&here, "osprey", true, NOW);
    let to_kestrel = Lives::of(&here, "kestrel", true, NOW);

    let (goes, kept) = to_osprey.judged(&body, said_by_the_node_of("kestrel"));

    assert!(!goes, "osprey's node didn't say it");
    let mut aim = kept.expect("what it was judged by is kept");
    assert!(
        to_kestrel.aimed(&mut aim, |_| panic!("the line is read once")),
        "kestrel's link sends it by the sender kept"
    );
}
