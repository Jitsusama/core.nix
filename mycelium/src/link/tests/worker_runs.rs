//! A run a worker asks of the machine that dialled it: handed to
//! that machine's node as a strictly fenced agent's, whatever it
//! says of who asks, so the node places it as it places a run
//! asked there; and one fed its asker's input or naming a folder is
//! refused saying what works, and counted once for each ask that
//! differs, however often the worker asks it.
//!
//! The person's words, 11 December 2026: "we need to support running
//! commands across machines connected to the mycelium. not being
//! able to keeps important shit from happening." A session on a
//! worker machine could run a command on the machines beside it and
//! on none else: the machine that made it ran nothing for a worker,
//! and only that machine reaches the person's others.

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

/// A run tern asks skiff that is fed its asker's input for `command`.
fn fed_for(command: &str) -> Run {
    asked_saying(json!({"command": [], "fed": {"command": [command], "bytes": 3}}))
}

/// How many of the refusals counted on this thread are a run's.
fn runs_counted() -> usize {
    let counted = crate::unlike::counted_here();
    counted.iter().filter(|kind| **kind == "link:run").count()
}

// A caller that asks again what it was refused meets one difference,
// however often it knocks: a worker asked the machine that dialled
// it the same fed run every twenty seconds, and the count took each
// knock as a refusal more, so one loop read as a pain of the
// machine. Each is refused and said in the log as ever. Three asks
// that differ are three differences, and reach the bar.
#[tokio::test]
async fn a_run_a_worker_asks_again_alike_is_refused_each_time_and_counted_once() {
    let again: Vec<Run> = (0..180).map(|_| fed_for("cat")).collect();
    let before = crate::lines::said().len();
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, again).await;
    assert_eq!(failed.len(), 180, "each is refused as it is asked");
    assert!(
        handed.is_empty(),
        "and its node is asked nothing: {handed:?}"
    );
    let refusal = "run: refused a run tern, a worker this machine dialled, asked: it is fed";
    let said = crate::lines::said();
    let logged = said[before..].iter().filter(|line| line.contains(refusal));
    assert_eq!(logged.count(), 180, "the log says each refusal");
    assert_eq!(
        runs_counted(),
        1,
        "one ask refused, however often it was asked"
    );

    // On a link of its own, which counts afresh what it refuses.
    let differing = vec![
        fed_for("cat"),
        fed_for("tee"),
        fed_for("cat"),
        asked_saying(json!({"folder": "/srv/rows"})),
        fed_for("tee"),
        asked_saying(json!({"folder": "/srv/rows"})),
    ];
    let (failed, _) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, differing).await;
    assert_eq!(failed.len(), 6, "each of these is refused too");
    let bar = usize::try_from(crate::unlike::BAR).expect("a bar that fits");
    assert_eq!(
        runs_counted(),
        1 + bar,
        "three asks that differ are counted each once, which is the bar"
    );
}

// Two asks are alike where they name one command, one folder, one
// command to be fed for and one act asked with one word: one that
// differs in any of those is another ask, counted for itself, and
// none of them again.
#[tokio::test]
async fn runs_a_worker_asks_that_differ_in_what_they_ask_are_each_counted() {
    let act = |name: &str| json!({"name": name, "asker": "tern/lane01"});
    let worded = json!({"name": "reads-file-events", "asker": "tern/lane01", "with": "rows"});
    let fed = json!({"command": ["cat"], "bytes": 3});
    let differing = [
        json!({"folder": "/srv/rows"}),
        json!({"folder": "/srv/logs"}),
        json!({"folder": "/srv/rows", "command": ["ls"]}),
        json!({"folder": "/srv/rows", "command": [], "act": act("restarts-file-events")}),
        json!({"folder": "/srv/rows", "command": [], "act": act("reads-file-events")}),
        json!({"folder": "/srv/rows", "command": [], "act": worded}),
        json!({"folder": "/srv/rows", "command": [], "fed": fed}),
    ];
    let twice = differing.iter().chain(&differing).cloned();
    let asked: Vec<Run> = twice.map(asked_saying).collect();
    let (failed, _) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, asked).await;
    assert_eq!(failed.len(), 14, "each is refused, both times it is asked");
    assert_eq!(
        runs_counted(),
        7,
        "each that differs is counted once, and none again"
    );
}

// An end keeps so many differing asks as counted and no more: one
// past them is counted each time it is asked, as every refusal was
// before any was kept.
#[tokio::test]
async fn a_run_refused_past_the_asks_an_end_keeps_is_counted_each_time() {
    let kept = 64;
    let once: Vec<Run> = (0..=kept)
        .map(|nth| fed_for(&format!("cat-{nth}")))
        .collect();
    let asked: Vec<Run> = once.iter().chain(&once).cloned().collect();
    let (failed, _) = runs_asked_of_skiff(Word::Given, Reached::AsItsWorker, asked).await;
    assert_eq!(failed.len(), 2 * (kept + 1), "each is refused");
    assert_eq!(
        runs_counted(),
        kept + 2,
        "each kept is counted once, and the one past them both times it was asked"
    );
}

// A worker machine beside this one that asks again what it was
// refused is counted as a worker this machine dialled is.
#[tokio::test]
async fn a_run_a_worker_beside_asks_again_alike_is_counted_once() {
    let fed = || Run {
        by: Some(By::Agent(Kind::Fence)),
        quest: Some(GIVEN.to_owned()),
        ..fed_for("cat")
    };
    let asked = vec![fed(), fed(), fed()];
    let (failed, handed) = runs_asked_of_skiff(Word::Given, Reached::ByKey, asked).await;
    assert_eq!(failed.len(), 3, "each is refused as it is asked");
    assert!(
        handed.is_empty(),
        "and its node is asked nothing: {handed:?}"
    );
    assert_eq!(
        runs_counted(),
        1,
        "one ask refused, however often it was asked"
    );
}
