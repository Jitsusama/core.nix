//! The node every case of `super` gathers on, moved here whole from
//! `../../sensing.rs`: a node on skiff with its table taken, its
//! processes, logs, hosts and parks read from a folder of the case's.

use super::*;
use crate::link::membership::{Membership as _, Realm};

/// A node on skiff reading its table of open units from `dir`, and
/// looking at the processes and pi's logs that [`runs_pi`] writes
/// there: none, until it does.
pub(super) fn sensing_node(dir: &Path) -> Shared<Memory> {
    sensing_node_keeping(dir, None)
}

/// [`sensing_node`], judging the receptors of the folder `receptors`
/// where it names one.
pub(super) fn sensing_node_keeping(dir: &Path, receptors: Option<PathBuf>) -> Shared<Memory> {
    let mut given = crate::node::tests::bare(dir.join("steer"), None);
    given.receptors = receptors;
    given.senses = Some(table_in(dir));
    given.runs.declarers = declarers();
    given.processes = crate::node::Processes::Folder(dir.join("proc"));
    given.logs = dir.join("logs");
    given.hosts = dir.join("hosts");
    given.parked = dir.join("parked");
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = tokio::sync::mpsc::unbounded_channel();
    let node = (membership.hello(), dir.join("node"));
    let mut shared = Shared::of(Memory::default(), node, given, to_dial).0;
    // Kept under `dir`, which exists: a fence that rose and couldn't
    // be kept would leave every cell's fence untold from then on.
    shared.fences = Arc::new(crate::node::fences::Seen::at(dir.join("fences.json")));
    shared
}
