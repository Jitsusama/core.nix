//! A run asked of the machine that made this one: asked of it
//! strictly fenced, for the quest its session's presence says, and
//! what stays refused.
//!
//! The person's words, 11 December 2026: "we need to support running
//! commands across machines connected to the mycelium. not being
//! able to keeps important shit from happening." A session on a
//! worker machine ran a command on the machines beside its own and
//! on none else, and only the machine that made it reaches the
//! person's others.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;

// That machine is no worker beside this one, so a run that named it
// was refused as naming this machine's home. It is asked of it as a
// strictly fenced agent's, whatever fence its asker's hold runs in,
// since a person's things are there: needing that machine and
// nothing else, in no folder, for the quest its session's presence
// says, and kept in the record of runs as any run is.
#[tokio::test]
async fn a_session_runs_a_command_on_the_machine_that_made_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let said = vec![Ran::Out("cmFuCg==".to_owned()), Ran::Exited(0)];
    let kestrel = skiff.asks.running_as("kestrel", said);
    let tern = skiff.asks.running_as("tern", Vec::new());
    let before = crate::lines::said().len();
    let mut asking = asks(&skiff, json!({"on": "kestrel", "command": ["echo", "ran"]}));
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "kestrel"}}})),
        "where it runs, as the node's own socket answers a run"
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
        run.by,
        Some(By::Agent(Kind::Strict)),
        "as a strictly fenced agent's, where a person's things are"
    );
    assert_eq!(
        (&run.work.needs, &run.work.fence),
        (&vec![Need::Machine("kestrel".to_owned())], &None),
        "needing kestrel and nothing else of a machine, declaring no fence"
    );
    assert_eq!(
        (run.folder.as_ref(), run.asked_by, run.proven, run.made),
        (None, None, false, false),
        "in no folder, for no person, and marked by nothing: {run:?}"
    );
    assert!(asked_of(&tern).is_empty(), "no machine beside is asked");
    let asks_it =
        format!("4UHC5Q in 5e551011 asks a run on kestrel, which made skiff, for {QUEST}");
    let said = &crate::lines::said()[before..];
    assert!(
        said.contains(&asks_it),
        "the log says who asked, where and for which quest: {said:?}"
    );
    let kept = fs::read_to_string(&skiff.runs.journal).expect("the record of runs");
    let begun: Value = kept
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["on"] == json!("kestrel"))
        .expect("the record of runs keeps it");
    assert_eq!(
        (&begun["quest"], &begun["by"], &begun["from"]),
        (&json!(QUEST), &json!({"Agent": "strict"}), &json!("skiff")),
        "kept as a strictly fenced agent's run for that quest, asked here: {begun}"
    );
}

// A run there is asked only over a link that reaches that machine
// now, and only by a hold that may ask a run of a machine beside:
// one its node says it started looser than strict. Each refusal is
// one line, and nothing is placed or asked of any machine.
#[tokio::test]
async fn a_run_on_the_machine_that_made_this_one_wants_a_link_and_a_hold_looser_than_strict() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    assert_eq!(
        refused(&skiff, on("kestrel")).await,
        "no link here reaches kestrel, which made skiff, so 5e551011 runs nothing there \
         now: ask again once one does"
    );
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    let strict = refused(&skiff, on("kestrel")).await;
    assert!(
        strict.ends_with("only a hold its node says it started looser than strict asks one"),
        "a strict hold asks no run there either: {strict}"
    );
    assert!(
        asked_of(&kestrel).is_empty(),
        "the machine that made skiff is asked nothing"
    );
    assert!(
        !skiff.runs.journal.exists(),
        "nor placed: the record of runs keeps none"
    );
}
