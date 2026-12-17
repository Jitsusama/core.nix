//! A quest a live session works on, for the cases that survey one.

use crate::discover::{dir, file};
use crate::survey::{config, surveyed};
use disk_guard::activity::Process;
use disk_guard::config::Config;
use disk_guard::replaced::Uses;
use disk_guard::sizes::Sizes;
use disk_guard::survey::Offer;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A quest a live session works on, its config and its workspace.
pub(crate) fn live_quest(home: &Path, id: &str) -> (Config, PathBuf) {
    let quests = dir(&home.join("quests"));
    let workspaces = dir(&home.join("workspaces"));
    let sessions = dir(&home.join("sessions"));
    file(
        &quests.join(format!("{id}/README.md")),
        &format!("---\nid: {id}\nstatus: active\nupdated: 2020-01-01\n---\n# At work\n"),
    );
    file(
        &sessions.join(format!("{id}.json")),
        &format!(r#"{{"quest":"{id}","process":{{"pid":41,"startTicks":500}}}}"#),
    );
    let config = config(&format!(
        r#""workspaces": {{ "kind": "workspaces", "path": "{}", "quests": "{}",
            "sessions": "{}" }}"#,
        workspaces.display(),
        quests.display(),
        sessions.display()
    ));
    (config, dir(&workspaces.join(id)))
}

/// The session `live_quest` records, running in `cwd`.
pub(crate) fn session(cwd: &Path) -> Process {
    Process {
        pid: 41,
        uid: unsafe { libc::geteuid() },
        start_ticks: 500,
        cwd: Some(cwd.to_owned()),
        readable: true,
        ..Process::default()
    }
}

/// What a survey at `at`, in wall seconds, offers with `processes` running.
pub(crate) fn surveyed_at(config: &Config, processes: &[Process], at: f64) -> Vec<Offer> {
    let ran = BTreeMap::new();
    surveyed(
        config,
        processes,
        &|_| false,
        &ran,
        &Uses::default(),
        (at, Sizes::default()),
    )
    .0
}
