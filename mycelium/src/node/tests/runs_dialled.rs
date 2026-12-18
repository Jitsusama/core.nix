//! The tests of a run a worker asks of the machine that dialled it,
//! and of where an agent's run asked from another machine begins
//! when it names no folder and its quest doesn't count here.
//!
//! The person's words, 11 December 2026: "we need to support running
//! commands across machines connected to the mycelium." A worker's
//! session could ask a run of no machine but those beside its own,
//! and a run sent from one machine to another naming no folder began
//! in the far account's home, which its fence refuses, so it ended
//! 126 having run nothing (the count of 16 December: 7 of the day's
//! runs from the person's machine, and every one that named none).

use super::makers::{Keeps, MAKER, a_machine};
use super::runs_beside::{GOES_ON, heard, refused, says_beside, taken};
use super::runs_made_alike::begun;
use super::*;

// And the lanes such a worker sprouts there.
mod lanes;
// And where a run handed on for one says it was asked.
mod asked_on;
// And a run at a commit, which any machine asks.
mod at_commit;
// And a stranger's run, which any machine asks too.
mod strangers;
// And the cores a machine beside's run says, told its launcher.
mod told_cores;

/// A worker skiff dialled.
pub(super) const WORKER: &str = "osprey";

/// A quest the worker's session works, which skiff doesn't share.
const THEIRS: &str = "QEST-20261216-THEIRS";

/// What a run says of its fence, the folder it began in and the
/// temporary folder it was told.
const SAYS_WHERE: &str = "echo ${FENCED:-unfenced}; pwd -P; echo \"$TMPDIR\"";

/// Skiff, a machine a person works on that keeps no maker, its
/// asker a link's end, keeping a scratch under `dir` and [`WORKER`]
/// as a worker it dialled.
pub(super) fn a_machine_that_dialled(dir: &Path) -> Shared<Memory> {
    let (mut link, _) = a_machine(dir, Keeps::None, true);
    link.scratch = Some(dir.join("scratch"));
    link.store.mark_worker(WORKER, true);
    link
}

/// A run of `script` on skiff as its link's end hands on one that
/// `machine` asked for [`THEIRS`], naming no folder.
pub(super) fn asked_from(machine: &str, script: &str) -> Run {
    Run {
        folder: None,
        by: Some(By::Agent(crate::declared::Kind::Strict)),
        from: Some(machine.to_owned()),
        quest: Some(THEIRS.to_owned()),
        ..run_of("skiff", script)
    }
}

/// `run` as it is read of a machine that says it was asked on
/// `machine`.
pub(super) fn saying_asked_on(run: &Run, machine: &str) -> Run {
    let mut said = serde_json::to_value(run).expect("a run writes");
    said["asked_on"] = json!(machine);
    serde_json::from_value(said).expect("it reads back")
}

/// The scratch skiff keeps under `dir` for `machine` alone, made.
fn scratch_for(dir: &Path, machine: &str) -> (PathBuf, PathBuf) {
    let scratch = (dir.join("scratch").join(format!("beside.{machine}"))).join("tmp");
    let real = fs::canonicalize(&scratch).expect("the scratch kept for it was made");
    (scratch, real)
}

#[tokio::test]
async fn a_machine_runs_what_a_worker_it_dialled_asks_strictly_fenced_in_a_scratch_of_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    // Whatever it says of who asks: its link's end says a strictly
    // fenced agent, and the node takes no laxer word of a worker.
    let fence = By::Agent(crate::declared::Kind::Fence);
    for by in [None, Some(fence), Some(By::Person)] {
        let laxer = Run {
            by,
            asked_by: Some(By::Person),
            ..asked_from(WORKER, SAYS_WHERE)
        };
        let (on, said) = link.run(laxer).await.expect("it is taken");
        assert_eq!(on, "skiff", "it runs on the machine it named");
        let (scratch, real) = scratch_for(dir.path(), WORKER);
        let (out, ended) = heard(said).await;
        assert_eq!(
            String::from_utf8_lossy(&out),
            format!("strict\n{}\n{}\n", real.display(), scratch.display()),
            "one saying {by:?} is strictly fenced, begun in the scratch kept for the \
             worker, which it is told as its temporary folder"
        );
        assert_eq!(ended, Ran::Exited(0), "and it says how it ended");
    }
    let strict = By::Agent(crate::declared::Kind::Strict);
    let kept = begun(&link);
    assert_eq!(kept.len(), 3, "one line of the record a run: {kept:?}");
    for line in &kept {
        assert_eq!(
            (&line["from"], &line["by"], &line["names"]),
            (&json!(WORKER), &json!(strict), &json!(THEIRS)),
            "naming the worker and its fence, its quest kept as its own word: {line}"
        );
        assert!(
            line["quest"].is_null() && line["asked_by"].is_null(),
            "it runs for no quest of skiff's and no person asked it: {line}"
        );
    }
}

#[tokio::test]
async fn a_dialled_workers_run_for_a_quest_shared_with_it_begins_in_that_quests_scratch() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let places = link.shares.clone().expect("it shares");
    shares_quest(&places, THEIRS, &[WORKER]);
    let persons = Run {
        by: Some(By::Person),
        ..asked_from(WORKER, SAYS_WHERE)
    };
    let (_, said) = link.run(persons).await.expect("it is taken");
    let scratch = dir.path().join("scratch").join(THEIRS).join("tmp");
    let real = fs::canonicalize(&scratch).expect("its quest's scratch was made");
    assert_eq!(
        String::from_utf8_lossy(&heard(said).await.0),
        format!("strict\n{}\n{}\n", real.display(), scratch.display()),
        "strictly fenced whatever it says, begun in the scratch of the quest, as any \
         agent's run for one that counts here"
    );
    assert_eq!(begun(&link)[0]["quest"], json!(THEIRS), "kept as its quest");
}

// KP0L6A's yes (000a54c7), 16 December 2026: four at once for one
// machine it made and eight for all, counted with those taken for
// machines beside, and the refusal says the count.
#[tokio::test]
async fn a_dialled_workers_runs_are_counted_and_the_refusal_says_the_count() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    let mut going = Vec::new();
    for _ in 0..4 {
        going.push(taken(&link, asked_from(WORKER, GOES_ON)).await);
    }
    assert_eq!(
        says_beside(&link),
        json!({"going": {WORKER: 4}, "ran": 4}),
        "its facts say how many go for the worker"
    );
    let fifth = refused(&link, asked_from(WORKER, GOES_ON)).await;
    assert_eq!(
        fifth,
        "a run \"osprey\" asked of skiff, which dialled it, isn't taken: skiff runs 4 for it \
         already, the most it runs at once for one machine it dialled: ask it again once one \
         of them ends"
    );
    link.store.mark_worker("kestrel", true);
    for _ in 0..4 {
        going.push(taken(&link, asked_from("kestrel", GOES_ON)).await);
    }
    link.store.mark_worker("wren", true);
    let ninth = refused(&link, asked_from("wren", GOES_ON)).await;
    assert_eq!(
        ninth,
        "a run \"wren\" asked of skiff, which dialled it, isn't taken: skiff runs 8 already \
         for other machines, the most it runs at once for them all: ask it again once one \
         of them ends"
    );
    assert!(
        ninth.chars().count() < 240 && fifth.chars().count() < 240,
        "each short enough to read whole"
    );
    drop(going);
    let again = taken(&link, asked_from("wren", "true")).await;
    assert_eq!(
        heard(again).await.1,
        Ran::Exited(0),
        "a place is free once a run's asker lets go"
    );
}

/// Skiff keeps `name` as a machine of its realm that says it runs
/// `system`, or says none.
fn keeps_a_machine(link: &Shared<Memory>, name: &str, system: Option<&str>) {
    let mut said = fenced_each_way(name, false);
    said.system = system.map(str::to_owned);
    link.store.put_machine(&said).expect("what it said is kept");
}

// WCJQSG's term (6e7f66ac), 16 December 2026: a strictly fenced
// command on a Mac wrote a session's files that its unfenced holder
// then ran, and a session on a worker reads strangers' text. So
// until a Mac's fence is read to close those, what a worker asks is
// placed on machines that say they run Linux and on no other.
#[tokio::test]
async fn a_dialled_workers_run_is_placed_on_no_machine_but_one_that_says_it_runs_linux() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let link = a_machine_that_dialled(dir.path());
    keeps_a_machine(&link, "wren", Some("macos"));
    keeps_a_machine(&link, "gull", None);
    let naming = |machine: &str| {
        let mut asked = asked_from(WORKER, "true");
        asked.work.needs = vec![Need::Machine(machine.to_owned())];
        asked
    };
    let mac = refused(&link, naming("wren")).await;
    assert_eq!(
        mac,
        "a run \"osprey\" asked of skiff, which dialled it, isn't taken: it would run on \
         wren, which runs macos, and skiff runs what a machine it dialled asks on linux \
         machines alone: ask it of a machine that runs linux"
    );
    assert!(mac.chars().count() < 240, "short enough to read whole");
    let unsaid = refused(&link, naming("gull")).await;
    assert!(
        unsaid.contains("gull hasn't said system linux"),
        "one that hasn't said its system is taken for none that runs linux: {unsaid}"
    );
    assert_eq!(
        (says_beside(&link), link.runs.journal.exists()),
        (Value::Null, false),
        "neither is counted among the worker's, and the record of runs keeps none"
    );
    // The person's own run there is held to no system.
    let persons = Run {
        from: None,
        by: Some(By::Person),
        ..naming("wren")
    };
    let why = refused(&link, persons).await;
    assert!(
        !why.contains("linux"),
        "what the person asks here of a Mac is refused for no system: {why}"
    );
}

// The count of 16 December: a run the person's machine sent to a
// machine it made, naming no folder, began in the home of the
// account its launcher runs as and ended 126 there.
#[tokio::test]
async fn an_agents_run_from_another_machine_naming_no_folder_begins_in_a_scratch_kept_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _) = a_machine(dir.path(), Keeps::AsAWorker, false);
    link.scratch = Some(dir.path().join("scratch"));
    let makers = Run {
        made: true,
        by: Some(By::Agent(crate::declared::Kind::Fence)),
        ..asked_from(MAKER, SAYS_WHERE)
    };
    let (_, said) = link
        .run(makers.clone())
        .await
        .expect("its maker's run is taken");
    let (scratch, real) = scratch_for(dir.path(), MAKER);
    assert_eq!(
        String::from_utf8_lossy(&heard(said).await.0),
        format!("fence\n{}\n{}\n", real.display(), scratch.display()),
        "in the fence it asked as, begun in the scratch kept for the machine that asked"
    );
    assert_eq!(
        says_beside(&link),
        Value::Null,
        "counted with no worker's: this machine dialled none"
    );
    // One naming no quest begins there too.
    let unnamed = Run {
        quest: None,
        ..makers.clone()
    };
    let (_, said) = link.run(unnamed).await.expect("it is taken");
    assert_eq!(
        String::from_utf8_lossy(&heard(said).await.0),
        format!("fence\n{}\n{}\n", real.display(), scratch.display()),
    );
    // One naming a folder begins there, as before, and is told no
    // scratch of another machine's.
    let named = Run {
        folder: Some(dir.path().to_owned()),
        ..makers
    };
    let (_, said) = link.run(named).await.expect("it is taken");
    let here = fs::canonicalize(dir.path()).expect("it resolves");
    let out = heard(said).await.0;
    let out = String::from_utf8_lossy(&out);
    assert!(
        out.starts_with(&format!("fence\n{}\n", here.display())) && !out.contains("beside."),
        "one naming a folder begins in it: {out}"
    );
}
