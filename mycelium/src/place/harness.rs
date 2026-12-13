//! Where the sessions' harness keeps its own things on this machine:
//! its mesh's folders, the sessions' steer inboxes, its notes of
//! their jobs, its work trees with their records, pi's hosts' records
//! and the sessions it parks.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::state_home;

/// The variable a node's unit names in the folder its sessions'
/// harness keeps its state in, as `--harness-state` names it, where
/// that is not under the node's own state home: a worker machine's
/// node runs as one account and its sessions as another. The node
/// starts itself again told so by the flag, the variable gone from
/// what it starts.
pub const HARNESS_STATE: &str = "MYCELIUM_HARNESS_STATE";

/// The harness mesh's folders on this machine, where the harness keeps
/// them.
pub fn mesh() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("mesh-workflow")
}

/// The sessions' steer inboxes on this machine, a folder an address, where
/// the harness reads them.
pub fn steer() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("steer")
}

/// Where the harness notes the jobs each session of this machine has
/// out, a file a session: under `told`, the folder the node was told
/// its sessions' harness keeps its state in ([`HARNESS_STATE`]), or,
/// told none, beside `steers`, the sessions' steer inboxes, where
/// the harness keeps both.
pub fn jobs(told: Option<&Path>, steers: &Path) -> PathBuf {
    let noted = |harness: &Path| harness.join("job-workflow");
    told.map_or_else(|| steers.with_file_name("job-workflow"), noted)
        .join("running")
}

/// Where the harness's work broker on this machine cuts its work trees,
/// a folder a tree, and records the sessions holding each, and where pi
/// records the quest each session works: under the harness's folder in
/// the node's own state home, or under `told`, the folder `machine`'s
/// node was told its sessions' harness keeps its state in
/// ([`HARNESS_STATE`]). It lists what it was told and says in the log
/// what it finds there ([`trees_as`]), so it is asked once, as the
/// node is made.
pub fn trees(told: Option<&Path>, machine: &str) -> crate::node::Trees {
    trees_as(told, &state_home(), machine)
}

/// The work trees of `machine`'s node ([`trees`]), whose own state
/// home is `own`.
///
/// Trees found under a folder told are another account's to write,
/// so a run is refused by them and spared nothing by them
/// ([`crate::node::Trees::told`]). Three things amiss of what was
/// told are said in the log, each for whoever keeps the machine: a
/// name not whole from the root, which would be read from wherever
/// the node was started, so the node reads its own state home; a
/// folder that isn't there, or is no folder; and records that can't
/// be listed, other than as ones no tree was cut for yet. For the
/// last two the trees are sought under the folder told all the same.
/// A folder told with none of them amiss is said once too, so the log
/// holds which records the node judges a run by. Nothing is said of a
/// node told nothing, whatever its own records are, nor of a folder
/// told once the node is made.
pub(crate) fn trees_as(told: Option<&Path>, own: &Path, machine: &str) -> crate::node::Trees {
    let told = told.filter(|told| whole(told, machine));
    let harness = told.map_or_else(|| own.join("pi").join("agentic-harness.pi"), Path::to_owned);
    let work = harness.join("work");
    let trees = crate::node::Trees {
        root: work.join("trees"),
        records: work.join("cut"),
        sessions: harness.join("quest-workflow").join("sessions"),
        told: told.map(Path::to_owned),
    };
    if let Some(told) = told {
        said!("{}", found(told, &trees, machine));
    }
    trees
}

/// Whether `told` is named whole from the root. Where it isn't, the
/// log is told that `machine`'s node reads its own state home.
fn whole(told: &Path, machine: &str) -> bool {
    if !told.is_absolute() {
        said!(
            "{machine}'s node is told of no folder its sessions' harness keeps its state in: \
             {} isn't named whole from the root, as --harness-state, or {HARNESS_STATE} in \
             its unit, must name it. It reads its own state home, as a node told nothing \
             does, which is for whoever keeps {machine} to mend",
            told.display()
        );
    }
    told.is_absolute()
}

/// What the log is told of `told`, the folder `machine`'s node was
/// told: that it isn't there or is no folder, or else that the
/// records of `trees`, sought under it, can't be listed other than as
/// ones no tree was cut for yet, or else that the node judges by
/// them.
fn found(told: &Path, trees: &crate::node::Trees, machine: &str) -> String {
    let opens = format!(
        "{machine}'s node is told {} as where its sessions' harness keeps its state",
        told.display()
    );
    let ends = format!(
        "It is told so by --harness-state, or by {HARNESS_STATE} in its unit, which is for \
         whoever keeps {machine} to mend"
    );
    let none_there = |kind| matches!(kind, io::ErrorKind::NotFound | io::ErrorKind::NotADirectory);
    if let Err(error) = fs::read_dir(told)
        && none_there(error.kind())
    {
        return format!(
            "{opens}, and no folder is there: {error}. Until one is, a run another machine's \
             agent asks of {machine} is judged as in no work tree. {ends}"
        );
    }
    match fs::read_dir(&trees.records) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => format!(
            "{opens}, and the records of its work trees, {}, can't be read: {error}. While \
             they can't, a run another machine's agent asks in a tree the node can find \
             under {} is refused, and any other is judged as in no work tree. {ends}",
            trees.records.display(),
            trees.root.display()
        ),
        _ => format!(
            "{opens}, and judges a run another machine's agent asks by the work trees \
             recorded there"
        ),
    }
}

/// Where pi's hosts on this machine each keep their record of the
/// sessions they hold, a file named by the host's process and its start.
pub fn hosts() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("hosts")
}

/// Where the harness marks each session it parks on this machine, a file
/// named by the session's id.
pub fn parked() -> PathBuf {
    state_home()
        .join("pi")
        .join("agentic-harness.pi")
        .join("park-workflow")
        .join("parked")
}
