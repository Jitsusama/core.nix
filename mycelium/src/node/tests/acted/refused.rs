//! An act a node refuses, or hears refused: what its asker reads,
//! whole, and the line each refusal leaves in the node's log.

use super::*;

// A node from before named acts reads past the word and refuses the
// run that is left, which names no command, in words that say
// nothing of acts. Its asker hears what that means and who is told;
// any other failure comes as the machine said it.
#[tokio::test]
async fn an_older_nodes_refusal_of_an_act_is_heard_as_what_it_means_and_any_other_as_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    let unread = "kestrel refused the run: nothing to run: name a command";
    let full = "tern refused the run: its disk is full";
    let _kestrel = shared
        .asks
        .running_as("kestrel", vec![Ran::Failed(unread.to_owned())]);
    let _tern = shared
        .asks
        .running_as("tern", vec![Ran::Failed(full.to_owned())]);
    let mut says = act_asked_of(&shared, "says-so", "kestrel").await;
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Failed(
            "kestrel's node is from before named acts, so nothing ran there. What mends \
             it is a build of mycelium there that has them, which is for whoever keeps \
             kestrel to bring about. No ask runs an act there until then: a session that \
             meets this tells its orchestrator, as a finding"
                .to_owned()
        )),
        "an older node's refusal of a run with no command is said as what it means, \
         with what mends it, whose that is and who is told"
    );
    let mut says = act_asked_of(&shared, "says-so", "tern").await;
    assert_eq!(
        next_said(&mut says).await,
        Some(Ran::Failed(full.to_owned())),
        "any other failure is heard as the machine said it"
    );
}

// Council, 11 December 2026: three of an act's refusals left no line
// in the node's log, so whoever keeps the machine read nothing there
// of an act asked and refused. Each leaves one, as a run's does, and
// ends with the ask that works.
#[tokio::test]
async fn each_refusal_of_an_act_leaves_one_line_in_the_nodes_log_and_names_the_ask_that_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    declares_acts(
        &dir.path().join("node.sock"),
        &json!({"waits": {"runs": [stored("sleep"), "600"]}}),
    );
    let running = shared.acts.begin("waits", "K3STR1", "skiff", None);
    let _running = running.expect("nothing of the name runs yet");
    let mut several = act_as_a_run("waits", "skiff");
    several.work.needs.push(Need::Machine("kestrel".to_owned()));
    let mut nowhere = act_as_a_run("waits", "skiff");
    nowhere.work.needs.clear();
    let unnamed = act_as_a_run("Says So", "skiff");
    let again = "skiff runs waits now, asked by K3STR1: nothing is queued, so ask it again \
                 once that one ends, as `mycelium act waits --on skiff`";
    let unplaced = "an act names the one machine it runs on, and this ask for waits names \
                    none or several: ask it as `mycelium act NAME --on MACHINE`";
    for (asked, says, how) in [
        (act_as_a_run("waits", "skiff"), again, "a name running now"),
        (unnamed, crate::acts::UNNAMED, "a name none goes by"),
        (several, unplaced, "one naming two machines"),
        (nowhere, unplaced, "one naming no machine"),
    ] {
        let before = crate::lines::said().len();
        let Err(why) = shared.run(asked).await else {
            panic!("{how} is refused, and it was begun");
        };
        assert_eq!(
            why, says,
            "{how} is refused in these words, ending with the ask that works"
        );
        let said = crate::lines::said();
        let logged: Vec<&String> = said[before..]
            .iter()
            .filter(|line| line.starts_with("a run is refused"))
            .collect();
        assert_eq!(
            logged,
            [&format!("a run is refused: {why}")],
            "{how} leaves its refusal in the node's log, once, as its asker heard it"
        );
    }
}

// A refusal went to the log through its debug form, so each
// apostrophe and quote in it was written behind a backslash, and
// whoever read the journal read other words than the asker heard.
// It is said as any line is: what breaks a line escaped, and the
// rest as written.
#[test]
fn a_refusals_line_in_the_log_reads_as_its_asker_heard_it_on_one_line() {
    let before = crate::lines::said().len();
    refused("a run can't begin in \"quay\",\nwhich isn't a folder");
    assert_eq!(
        crate::lines::said()[before..],
        [r#"a run is refused: a run can't begin in "quay",\nwhich isn't a folder"#],
        "its apostrophes and quotes as written, its line break escaped"
    );
}

// A refusal that says an act's name back says one that passed for a
// name, of small letters, digits and dashes: a name that is none is
// refused as that first, whatever machines its run names, so no
// refusal past it holds a word of the asker's making.
#[tokio::test]
async fn a_name_that_is_none_is_refused_as_that_before_its_machines_are_counted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = skiff_asked_by_the_person(dir.path());
    let mut nowhere = act_as_a_run("wake `true`", "skiff");
    nowhere.work.needs.clear();
    let mut several = act_as_a_run("wake `true`", "skiff");
    several.work.needs.push(Need::Machine("kestrel".to_owned()));
    for (asked, how) in [(nowhere, "no machine"), (several, "two machines")] {
        let refused = shared.run(asked).await.map(|(on, _)| on);
        assert_eq!(
            refused,
            Err(crate::acts::UNNAMED.to_owned()),
            "a name holding a call of its asker's making, asked of {how}, is refused as \
             no name and said back nowhere"
        );
    }
}
