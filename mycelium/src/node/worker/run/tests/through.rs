//! A run that names a machine which is no worker beside this one,
//! nor the machine that made it: asked through the machine that made
//! this one, which reaches the person's others and places it, and
//! what stays refused.
//!
//! The person's words, 15 November 2026: "we need to support our
//! mycelium network having the same access and visibility across
//! it. it is functionally a cluster." A session on a worker machine
//! named the machines its own node keeps a worker's record of, and
//! the machine that made it; every other machine of the person's it
//! was refused, though the machine that made it reaches them.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;

// This node keeps no record of gull, so a run that named it was
// refused as naming no worker beside. It is asked of the machine
// that made this one, which places it: needing gull and nothing
// else, as a strictly fenced agent's, since where it lands is that
// machine's to say and a person's things may be there. The record
// of runs keeps where it was asked to run and through which machine.
#[tokio::test]
async fn a_session_runs_a_command_on_a_machine_its_own_keeps_no_record_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let said = vec![Ran::Out("cmFuCg==".to_owned()), Ran::Exited(0)];
    let kestrel = skiff.asks.running_as("kestrel", said);
    let tern = skiff.asks.running_as("tern", Vec::new());
    let before = crate::lines::said().len();
    let mut asking = asks(&skiff, json!({"on": "gull", "command": ["echo", "ran"]}));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "gull"}}})),
        "the machine it is asked to run on, as the node's own socket answers a run"
    );
    assert_eq!(asking.next().await, Some(json!({"Out": "cmFuCg=="})));
    assert_eq!(asking.next().await, Some(json!({"Exited": 0})));
    assert_eq!(asking.next().await, None, "the connection ends with it");
    let asked = asked_of(&kestrel);
    let [run] = asked.as_slice() else {
        panic!("kestrel is asked one run: {asked:?}");
    };
    assert_eq!(
        (&run.command, run.quest.as_deref()),
        (&vec!["echo".to_owned(), "ran".to_owned()], Some(QUEST)),
        "the command as it was asked, for the quest its session's presence says"
    );
    assert_eq!(
        (&run.work.needs, &run.work.fence, run.by),
        (
            &vec![Need::Machine("gull".to_owned())],
            &None,
            Some(By::Agent(Kind::Strict))
        ),
        "needing gull and nothing else of a machine, as a strictly fenced agent's"
    );
    assert_eq!(
        (run.folder.as_ref(), run.asked_by, run.proven, run.made),
        (None, None, false, false),
        "in no folder, for no person, and marked by nothing: {run:?}"
    );
    assert!(asked_of(&tern).is_empty(), "no machine beside is asked");
    let asks_it = format!(
        "4UHC5Q in 5e551011 asks a run on gull through kestrel, which made skiff, for {QUEST}"
    );
    let said = &crate::lines::said()[before..];
    assert!(
        said.contains(&asks_it),
        "the log says who asked, where, through which machine and for which quest: {said:?}"
    );
    let kept = fs::read_to_string(&skiff.runs.journal).expect("the record of runs");
    let kept: Vec<Value> = kept
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect();
    let [begun, ended] = kept.as_slice() else {
        panic!("the record of runs keeps its start and its end: {kept:?}");
    };
    assert_eq!(
        (&begun["on"], &begun["through"], &begun["from"]),
        (&json!("gull"), &json!("kestrel"), &json!("skiff")),
        "kept as asked here to run on gull, through kestrel: {begun}"
    );
    assert_eq!(
        (&begun["quest"], &begun["by"], &begun["sessions"]),
        (&json!(QUEST), &json!({"Agent": "strict"}), &json!(["01a1"])),
        "as a strictly fenced agent's run for that quest, asked by its session: {begun}"
    );
    assert_eq!(
        (&ended["run"], &ended["ended"]),
        (&begun["run"], &json!({"Exited": 0})),
        "and how it ended: {ended}"
    );
}

// What the machine that made this one says of such a run is said to
// its asker as it came, since only that machine knows the machines
// it reaches. This machine itself stays refused here, where its
// session runs a command itself, and so does every machine that is
// no worker beside while no link reaches the machine that made this
// one: nothing is asked of any machine. KP0L6A's term (0279b699),
// 16 December 2026, on the person's words of 4 December ("mycelium
// cannot be a hub and spoke"): the road is taken only where this
// node can name the machine no other way, so one a link here
// reaches is asked through no other.
#[tokio::test]
async fn a_run_through_the_machine_that_made_this_one_is_refused_in_that_machines_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let unreached = refused(&skiff, on("gull")).await;
    assert!(
        unreached.starts_with(
            "\"gull\" is no room beside skiff that a run here may name, since this node \
             keeps no record of such a machine, so 5e551011 runs nothing there"
        ),
        "with no link to the machine that made skiff, it is refused as it was: {unreached}"
    );
    assert!(
        !skiff.runs.journal.exists(),
        "nor placed: the record of runs keeps none"
    );
    let no_such = "no machine kestrel reaches is gull";
    let kestrel = skiff
        .asks
        .running_as("kestrel", vec![Ran::Failed(no_such.to_owned())]);
    let mut asking = asks(&skiff, on("gull"));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "gull"}}})),
    );
    assert_eq!(
        asking.next().await,
        Some(json!({"Failed": no_such})),
        "what the machine that made skiff says of it, as it says it"
    );
    assert_eq!(asking.next().await, None, "the connection ends with it");
    assert_eq!(asked_of(&kestrel).len(), 1, "kestrel is asked the one run");
    let own = refused(&skiff, on("skiff")).await;
    assert!(
        own.starts_with(
            "\"skiff\" is no room beside skiff that a run here may name, since it is this \
             machine, where its session runs a command itself, so 5e551011 runs nothing \
             there"
        ),
        "its own machine is asked through no other: {own}"
    );
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let strict = refused(&skiff, on("gull")).await;
    assert!(
        strict.ends_with("only a hold its node says it started looser than strict asks one"),
        "a strict hold asks no run through it either: {strict}"
    );
    assert_eq!(asked_of(&kestrel).len(), 1, "kestrel is asked nothing more");
}

// KP0L6A's term again: a machine a link here reaches is asked
// through no other, so one this node keeps no record of stays
// refused for that, and neither it nor the machine that made this
// one is asked.
#[tokio::test]
async fn a_machine_a_link_here_reaches_is_asked_through_no_other() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    let gull = skiff.asks.running_as("gull", Vec::new());
    let reached = refused(&skiff, on("gull")).await;
    assert!(
        reached.starts_with(
            "\"gull\" is no room beside skiff that a run here may name, since this node \
             keeps no record of such a machine, so 5e551011 runs nothing there"
        ),
        "refused as it was, for what this node lacks of it: {reached}"
    );
    assert!(asked_of(&gull).is_empty(), "it is asked nothing itself");
    assert!(
        asked_of(&kestrel).is_empty(),
        "nor is the machine that made skiff"
    );
    assert!(
        !skiff.runs.journal.exists(),
        "nor placed: the record of runs keeps none"
    );
}
