//! An act whose machine names the hyphae it runs for (`hyphae`): run
//! for a session of one of them and refused any other, by the hypha
//! this node holds of the session that asks, which is what that
//! session's own node says of it.
//!
//! The steward's term on the acts that read the
//! person's things for cells on other machines: only the cells named
//! may ask. It is a filter and no proof, so no act is declared whose
//! harm depends on who asked.

use super::super::runs_beside::{heard, refused};
use super::super::runs_dialled::{WORKER, a_machine_that_dialled};
use super::dialled::{ACT, ASKER, act_from};
use super::*;

/// The hypha skiff's act runs for, under the word a hypha's id opens
/// with.
const NAMED: &str = "HYPH-20261216-KESTRL";

/// That hypha as a session's presence says it, under the older word.
const NAMED_AS_A_QUEST: &str = "QEST-20261216-KESTRL";

/// Has skiff declare [`ACT`] as words that say skiff ran, for the
/// sessions of `hyphae` alone.
fn declares_for(link: &Shared<Memory>, hyphae: &Value) {
    let said = fs::read(&link.declared).expect("skiff declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["acts"] = json!({ACT: {"runs": [stored("printf"), "skiff ran"], "hyphae": hyphae}});
    fs::write(&link.declared, said.to_string()).expect("its acts are declared");
}

/// Has skiff hold the session at [`ASKER`] as present on `machine`,
/// working `hypha`.
fn holds_the_asker(link: &Shared<Memory>, machine: &str, hypha: &str) {
    let asker = on_quest("s-asker", ASKER, machine, "busy", hypha);
    link.lock().state.set_sessions(vec![asker]);
}

/// What the node's log kept of refusals since it held `before` lines.
fn refusals_since(before: usize) -> Vec<String> {
    let said = crate::lines::said();
    let refusals = said[before..].iter();
    refusals
        .filter(|line| line.starts_with("a run is refused"))
        .cloned()
        .collect()
}

// A session on a worker asks an act of the machine that dialled it,
// which declares it for the hypha that session works. The node holds
// that session's presence, so it reads the hypha there by the address
// the worker's node proved and the worker its own link proved: no
// word of the ask says it. An id reads the same under either word.
#[tokio::test]
async fn an_act_that_names_hyphae_runs_for_a_session_of_one_of_them_on_another_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_for(&link, &json!(["QEST-20261115-HARBOR", NAMED]));
    holds_the_asker(&link, WORKER, NAMED_AS_A_QUEST);
    let (on, said) = (link.run(act_from(WORKER, "skiff")).await).expect("skiff runs it");
    let (out, ended) = heard(said).await;
    assert_eq!(
        (on.as_str(), String::from_utf8_lossy(&out).as_ref(), ended),
        ("skiff", "skiff ran", Ran::Exited(0)),
        "a session of a hypha the act names has it run"
    );
}

// A session of any other hypha is refused, machine first, in words
// that name the hyphae the act runs for and its own, and end on what
// mends it; the node's log keeps the refusal once, so the day's count
// says it with its reason, and nothing is kept as a run.
#[tokio::test]
async fn an_act_that_names_hyphae_is_refused_a_session_of_another_naming_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_for(&link, &json!([NAMED]));
    holds_the_asker(&link, WORKER, "QEST-20261115-HARBOR");
    let before = crate::lines::said().len();
    let why = refused(&link, act_from(WORKER, "skiff")).await;
    assert_eq!(
        why,
        format!(
            "skiff runs {ACT} only for sessions of {NAMED}, and yours is of \
             QEST-20261115-HARBOR. Ask it from a session of one of those, or have its \
             declaration there name yours"
        ),
    );
    assert_eq!(
        refusals_since(before),
        [format!("a run is refused: {why}")],
        "the log keeps it once, as its asker heard it"
    );
    assert!(
        !link.runs.journal.exists(),
        "and the record of runs keeps nothing of it"
    );
}

// Three hyphae named are said as the first and how many more, so a
// long declaration fills no refusal; and at a machine's name of 34
// letters and an act's of 24 the refusal is under 240 characters.
#[tokio::test]
async fn a_refusal_for_its_hypha_says_the_first_of_those_named_and_counts_the_rest() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_for(
        &link,
        &json!([NAMED, "QEST-20261216-OSPREY", "QEST-20261216-TERNAA"]),
    );
    holds_the_asker(&link, WORKER, "QEST-20261115-HARBOR");
    let why = refused(&link, act_from(WORKER, "skiff")).await;
    assert_eq!(
        why,
        format!(
            "skiff runs {ACT} only for sessions of {NAMED} and 2 more, and yours is of \
             QEST-20261115-HARBOR. Ask it from a session of one of those, or have its \
             declaration there name yours"
        ),
    );
    let longest = why
        .replacen("skiff", &"m".repeat(34), 1)
        .replacen(ACT, &"a".repeat(24), 1);
    assert!(
        longest.len() < 240,
        "under 240 characters at the longest names a machine and an act go by here: {}",
        longest.len()
    );
}

// The hypha is read of the presence this node holds, by the address
// and the machine together. A session it holds none of, one whose
// presence names no hypha, and one of that address on a machine the
// ask didn't come from are each refused as of no hypha it holds: an
// address alone would let a session on one machine ask as a session
// of the same address on another.
#[tokio::test]
async fn an_act_that_names_hyphae_is_refused_a_session_whose_hypha_its_node_doesnt_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    declares_for(&link, &json!([NAMED]));
    let says = format!(
        "skiff runs {ACT} only for sessions of {NAMED}, and its node holds no hypha of \
         yours. Ask it from a session of one of those"
    );
    assert_eq!(
        refused(&link, act_from(WORKER, "skiff")).await,
        says,
        "a session it holds no presence of"
    );
    let mut silent = on_quest("s-asker", ASKER, WORKER, "busy", NAMED_AS_A_QUEST);
    silent.quest = None;
    link.lock().state.set_sessions(vec![silent]);
    assert_eq!(
        refused(&link, act_from(WORKER, "skiff")).await,
        says,
        "a session whose presence names no hypha"
    );
    holds_the_asker(&link, "wren", NAMED_AS_A_QUEST);
    assert_eq!(
        refused(&link, act_from(WORKER, "skiff")).await,
        says,
        "a session of that address on another machine than the ask came from"
    );
}

// A session asks an act of its own machine, which names its hypha:
// the session is the one the kernel and pi's records prove, and its
// hypha the one its presence says. Named another, it is refused.
#[tokio::test]
async fn a_session_asks_an_act_of_its_own_machine_that_names_its_hypha_and_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    let runs = json!([stored("printf"), "skiff ran"]);
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": runs, "hyphae": ["HYPH-20261007-WCJQSG"]}}),
    );
    asks_below(&socket, P7001);
    let came = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    let came = came.expect("an act that names the asking session's hypha runs");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("skiff ran", Some(Ran::Exited(0))),
        "it runs for a session of the hypha it names"
    );
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": runs, "hyphae": ["QEST-20261115-HARBOR"]}}),
    );
    let other = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    assert_eq!(
        other.err(),
        Some(
            "skiff runs says-so only for sessions of QEST-20261115-HARBOR, and yours is \
             of QEST-20261007-WCJQSG. Ask it from a session of one of those, or have its \
             declaration there name yours"
                .to_owned()
        ),
        "and is refused a session of another"
    );
}

// The key holds sessions to the hyphae named, and the person is no
// session: an act the person asks runs whatever hyphae it names, as
// the command it runs would for them at that machine.
#[tokio::test]
async fn the_person_asks_an_act_that_names_hyphae_and_it_runs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    declares_acts(
        &socket,
        &json!({"says-so": {"runs": [stored("printf"), "%s", "ran"], "hyphae": [NAMED]}}),
    );
    let (_stop, _node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let came = asked_through(socket.clone(), act_of("says-so", "skiff")).await;
    let came = came.expect("the person's act runs");
    assert_eq!(
        (String::from_utf8_lossy(&came.out).as_ref(), came.ended),
        ("ran", Some(Ran::Exited(0))),
        "the person is held to no hypha"
    );
}
