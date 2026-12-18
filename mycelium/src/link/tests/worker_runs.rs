//! A run a worker asks of the machine that dialled it: handed to
//! that machine's node as a strictly fenced agent's, whatever it
//! says of who asks, so the node places it as it places a run
//! asked there; and one fed its asker's input or naming a folder is
//! refused saying what works.
//!
//! The person's words, 11 December 2026: "we need to support running
//! commands across machines connected to the mycelium. not being
//! able to keeps important shit from happening." A session on a
//! worker machine could run a command on the machines beside it and
//! on none else: the machine that made it ran nothing for a worker,
//! and only that machine reaches the person's others.
//!
//! And an act a worker machine beside this one asks: weighed by
//! every bar its run is weighed by but the one on its hypha, since
//! an act runs this machine's own declared words and brings of its
//! asker's only the one word its row says it takes.

use super::*;

/// A strictly fenced agent, as skiff's end says asks every run a
/// worker it dialled asks.
const STRICT: By = By::Agent(Kind::Strict);

/// What tern, a worker skiff dialled, asks skiff to run: `echo`,
/// with `more` said of it beside its command.
fn asked_saying(more: Value) -> Run {
    let mut run = json!({"work": {}, "command": ["echo", "ran"]});
    let (Some(said), Value::Object(more)) = (run.as_object_mut(), more) else {
        panic!("a run and what else is said of it are objects");
    };
    said.extend(more);
    serde_json::from_value(run).expect("a run")
}

#[tokio::test]
async fn a_dialled_workers_run_goes_to_the_node_as_a_strictly_fenced_agents() {
    let named = crate::placement::Need::Machine("osprey".to_owned());
    let mut placed = asked_saying(json!({"by": {"Agent": "fence"}, "quest": GIVEN}));
    placed.work.needs.push(named.clone());
    let asked = vec![
        asked_saying(json!({})),
        // Whatever it says of who asks, and of what its link proved.
        asked_saying(
            json!({"by": "Person", "asked_by": "Person", "from": "kestrel",
            "proven": true, "made": true, "made_alike": true}),
        ),
        // What it needs of a machine and the quest its node said go
        // on as said: the node places it and judges its quest.
        placed,
    ];
    let before = crate::lines::said().len();
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, asked).await;
    assert_eq!(
        failed,
        [HANDED, HANDED, HANDED],
        "each is answered by skiff's node, which refuses all it is asked here"
    );
    assert_eq!(handed.len(), 3, "and each was handed to it: {handed:?}");
    for run in &handed {
        assert_eq!(
            (run.by, run.asked_by, run.from.as_deref()),
            (Some(STRICT), None, Some("tern")),
            "as a strictly fenced agent's, asked by no person, from the worker"
        );
        assert!(
            !(run.proven || run.made || run.made_alike) && run.work.fence.is_none(),
            "marked by no word of its own, declaring no fence: {run:?}"
        );
        assert_eq!(run.command, ["echo", "ran"], "its command as it came");
    }
    // WCJQSG's term (6e7f66ac), 16 December 2026: on no machine but
    // one that says it runs Linux, whatever the node keeps of the
    // worker, so a session that reads strangers' text reaches no Mac.
    let linux = crate::placement::Need::System("linux".to_owned());
    assert_eq!(
        (&handed[2].work.needs, handed[2].quest.as_deref()),
        (&vec![named, linux.clone()], Some(GIVEN)),
        "the machine it names and its quest go on to the node, which places it, on a \
         machine that says it runs Linux alone"
    );
    let here = crate::placement::Need::Machine("skiff".to_owned());
    let pinned = vec![linux, here];
    assert_eq!(
        (&handed[0].work.needs, &handed[1].work.needs),
        (&pinned, &pinned),
        "and one naming no machine is pinned to skiff, as any run asked over a link, \
         held to Linux as well"
    );
    let said = crate::lines::said();
    let let_run = "run: let tern, a worker this machine dialled, run as a strictly fenced \
                   agent's: \"echo ran\"";
    assert!(
        said[before..].iter().any(|line| line.contains(let_run)),
        "the log says it was let, and how its command begins"
    );
}

// An act is a run that names what its machine declares and no
// command, so it reaches the node by the same road, where the act's
// own judging takes it.
#[tokio::test]
async fn a_dialled_workers_act_goes_to_the_node_as_its_run_does() {
    let act = json!({"name": "restarts-file-events", "asker": "tern/lane01"});
    let asked = vec![asked_saying(json!({"command": [], "act": act}))];
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, asked).await;
    assert_eq!(failed, [HANDED], "answered by skiff's node");
    let [run] = &handed[..] else {
        panic!("one run was handed to it: {handed:?}");
    };
    let named = run.act.as_deref().map(|act| act.name.as_str());
    assert_eq!(
        (run.by, run.asked_by, named),
        (Some(STRICT), None, Some("restarts-file-events")),
        "the act it names, as a strictly fenced agent's"
    );
}

// WCJQSG (0375fa49), 16 December 2026: what holds a worker's run to
// machines that say they run Linux is a run's, whose command is its
// asker's words. An act runs its machine's own words and none of
// its asker's, so it is held to no system: the machine it names
// goes on as named, and the log says an act was let, by its name.
#[tokio::test]
async fn a_dialled_workers_act_is_held_to_no_system_and_the_log_names_it() {
    let act = json!({"name": "restarts-file-events", "asker": "4UHC5Q"});
    let named = crate::placement::Need::Machine("wren".to_owned());
    let mut placed = asked_saying(json!({"command": [], "act": act}));
    placed.work.needs.push(named.clone());
    let asked = vec![placed, asked_saying(json!({"command": [], "act": act}))];
    let before = crate::lines::said().len();
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, asked).await;
    assert_eq!(failed, [HANDED, HANDED], "each answered by skiff's node");
    let here = crate::placement::Need::Machine("skiff".to_owned());
    let needs: Vec<_> = handed.iter().map(|run| run.work.needs.clone()).collect();
    assert_eq!(
        needs,
        [vec![named], vec![here]],
        "the machine it names goes on to the node and nothing else of a machine, and one \
         naming none is pinned to skiff: neither is held to a system"
    );
    let said = crate::lines::said();
    let let_act = "run: let tern, a worker this machine dialled, ask an act as a strictly \
                   fenced agent's: \"restarts-file-events\"";
    assert!(
        said[before..].iter().any(|line| line.contains(let_act)),
        "the log says an act was let, and its name"
    );
}

/// An act as tern's node says one across a link, with `more` said
/// of its run beside it: no command, and no hypha.
fn act_saying(more: Value) -> Run {
    let act = json!({"name": "reads-rounds", "asker": "T3RN22"});
    let mut said = json!({"command": [], "act": act});
    let (Some(run), Value::Object(more)) = (said.as_object_mut(), more) else {
        panic!("an act's run and what else is said of it are objects");
    };
    run.extend(more);
    asked_saying(said)
}

// The harm: a session on one worker machine asks another for the
// review rounds it holds, by an act both declare, and is refused
// for naming no hypha. An act names none: it runs the words
// the machine asked declares, so what ties a run's words to a hypha
// the two machines share bounds nothing of it. One a proved machine
// beside asks goes to the node under no hypha, whatever this end
// keeps of what that machine was given and whatever hypha or mark
// its ask says, marked as this end let it and never as let on that
// machine's own word, and the log names the act.
#[tokio::test]
async fn a_machine_besides_act_goes_to_the_node_under_no_hypha_marked_as_this_end_let_it() {
    let skiff = crate::placement::Need::Machine("skiff".to_owned());
    let said = json!({"quest": "QEST-20261124-OTHER1", "made": true, "made_alike": true});
    for (word, reached) in [
        (Word::Given, Reached::ByKey),
        (Word::Ungiven, Reached::ByLine),
        (Word::Unshared, Reached::ByKey),
    ] {
        let before = crate::lines::said().len();
        let asked = vec![act_saying(json!({})), act_saying(said.clone())];
        let (failed, handed) = runs_asked_of_skiff(word, reached, asked).await;
        assert_eq!(
            failed,
            [HANDED, HANDED],
            "{word:?}, {reached:?}: each is answered by skiff's node"
        );
        assert_eq!(handed.len(), 2, "{word:?}, {reached:?}: {handed:?}");
        for run in handed {
            let named = run.act.as_deref().map(|act| act.name.as_str());
            assert_eq!(
                (named, run.command.len(), run.quest.as_deref()),
                (Some("reads-rounds"), 0, None),
                "{word:?}: the act it names, with no command and under no hypha"
            );
            assert_eq!(
                (run.by, run.asked_by, run.from.as_deref()),
                (Some(STRICT), None, Some("tern")),
                "{word:?}: as a strictly fenced agent's, from the machine that asked"
            );
            assert!(
                run.proven && !run.made && !run.made_alike,
                "{word:?}: marked as one this end let, and by no word of its own: {run:?}"
            );
            assert!(
                run.folder.is_none() && run.work.fence.is_none(),
                "{word:?}: in no folder and declaring no fence: {run:?}"
            );
            assert_eq!(
                run.work.needs,
                std::slice::from_ref(&skiff),
                "{word:?}: pinned to skiff and needing nothing else"
            );
        }
        let let_act = "run: let tern, a machine beside this one, ask under no hypha an act \
                       that skiff's node holds to what skiff declares: \"reads-rounds\"";
        let said = crate::lines::said();
        let times = (said[before..].iter())
            .filter(|line| line.contains(let_act))
            .count();
        assert_eq!(
            times, 2,
            "{word:?}: the log says once an act that it was let, and its name"
        );
    }
}

// The bars a worker machine beside's run is weighed by stand for
// its act too, in their order, and one fed its asker's input is
// refused ahead of them all. A run that names a command, or runs
// at a commit, is no act whatever else it says, so under no hypha
// it is refused for that.
#[tokio::test]
async fn a_machine_besides_act_is_held_to_every_bar_of_a_run_ahead_of_its_hypha() {
    let named = |why: &str| format!("skiff runs nothing for tern: {why}");
    let persons = "it is the person's, or one they asked, and only an agent's runs for a room \
                   beside this one: ask it from the machine that made skiff, if one did, whose \
                   runs it takes";
    let needs = "it needs more of a machine than that it is skiff: ask it again needing nothing \
                 else of one";
    let prefers = "it prefers something of a machine: ask it again preferring nothing";
    let folder = "it names a folder to run in: ask it again naming none, and it runs where this \
                  machine's node puts it";
    let unnamed = format!("it names no hypha: {NO_MADE}tern asked skiff a run under no hypha");
    let fed = format!(
        "skiff feeds no run that a worker machine beside it asks yet, so nothing was started: {}",
        crate::acts::TELLS
    );
    let mut needing = act_saying(json!({}));
    let wren = crate::placement::Need::Machine("wren".to_owned());
    needing.work.needs.push(wren);
    let mut preferring = act_saying(json!({}));
    preferring.work.prefers.push(crate::placement::Need::Cloud);
    let commit = json!({"repository": "core", "id": "a".repeat(40), "command": ["echo"]});
    let cases = vec![
        (act_saying(json!({"by": "Person"})), named(persons)),
        (act_saying(json!({"asked_by": "Person"})), named(persons)),
        (needing, named(needs)),
        (preferring, named(prefers)),
        (act_saying(json!({"folder": "/srv/rows"})), named(folder)),
        (act_saying(json!({"fed": {"command": [], "bytes": 3}})), fed),
        (asked_saying(json!({})), named(&unnamed)),
        (
            act_saying(json!({"command": ["echo", "ran"]})),
            named(&unnamed),
        ),
        (act_saying(json!({"commit": commit})), named(&unnamed)),
    ];
    let (mut runs, mut whys): (Vec<Run>, Vec<String>) = cases.into_iter().unzip();
    // The last is let, so all refused ahead of it were weighed.
    runs.push(asked_saying(json!({"quest": GIVEN})));
    whys.push(HANDED.to_owned());
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::ByKey, runs).await;
    assert_eq!(
        failed, whys,
        "each is refused in the words its run is, and the last alone is let"
    );
    assert_eq!(
        handed.len(),
        1,
        "the last alone goes to the node: {handed:?}"
    );
    let (failed, handed) =
        runs_asked_of_skiff(Word::Given, Reached::Unproven, vec![act_saying(json!({}))]).await;
    let unproved = format!(
        "skiff runs nothing for tern: nothing proved it is tern, neither the key this link \
         came in by nor this node's dial of a line of its SSH file: {NO_MADE}skiff holds \
         nothing that proves tern"
    );
    assert_eq!(
        failed,
        [unproved],
        "an act asked by an end nothing proved is refused for that"
    );
    assert!(
        handed.is_empty(),
        "and its node is asked nothing: {handed:?}"
    );
}

#[tokio::test]
async fn a_dialled_workers_run_fed_input_or_naming_a_folder_is_refused_saying_what_works() {
    let fed = "skiff feeds no run that a worker it dialled asks yet, so nothing was started: \
               ask it again with no input, its command reading what it needs itself";
    let folder = "skiff runs what a worker it dialled asks only where its own node puts it, and \
                  this names a folder: ask it again naming none, and it begins in a scratch \
                  skiff keeps for its hypha or for tern";
    let asked = vec![
        asked_saying(json!({"command": [], "fed": {"command": ["cat"], "bytes": 3}})),
        asked_saying(json!({"folder": "/srv/rows"})),
    ];
    let before = crate::lines::said().len();
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, asked).await;
    assert_eq!(failed, [fed, folder]);
    assert!(
        failed.iter().all(|why| why.chars().count() < 240),
        "each short enough to read whole"
    );
    assert!(
        handed.is_empty(),
        "and its node is asked nothing: {handed:?}"
    );
    let said = crate::lines::said();
    for why in ["it is fed its asker's input", "it names a folder to run in"] {
        let refusal =
            format!("run: refused a run tern, a worker this machine dialled, asked: {why}");
        assert!(
            said[before..].iter().any(|line| line.contains(&refusal)),
            "the log says the refusal: {why}"
        );
    }
}
