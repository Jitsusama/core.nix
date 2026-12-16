//! What the node's look keeps of a session between looks, each a
//! case of `super`. A look proves which process owns each session
//! by the files that process holds open, and walks the processes
//! below it for the agent fence's bubblewrap; a node at rest made
//! one three times in two seconds of every session standing on its
//! machine, sixteen of them, most of which said nothing between two
//! looks. A session that rests and says nothing new is answered as
//! it was last looked at, and a process proved to hold a session's
//! log is not asked what it holds again.

use super::*;

/// The pi that owns the session these cases look at, by its id and
/// when it started.
const PI: (i32, u64) = (58, 500);

/// A node looking at `dir`, where the pi [`PI`] owns the session
/// `aaaaaa` and began in no fence, with its table of open units.
pub(super) fn looking(dir: &Path) -> (Shared<Memory>, Open) {
    let shared = sensing_node(dir);
    let (open, why) = Open::read(shared.sensing.file.as_deref(), &shared.runs.declarers);
    assert_eq!(why, None, "the node's table is taken");
    runs_pi(dir, PI, "aaaaaa", "HOME=/home/jsama\0");
    (shared, open)
}

/// Has the session `aaaaaa` say it is in `state` and senses `said`,
/// as its pi writes its presence.
pub(super) fn says(shared: &Shared<Memory>, state: Option<&str>, said: &[&str]) {
    let mut body = presence("AAAAAA", Some(PI), said);
    if let Some(state) = state {
        body["state"] = json!(state);
        body["busy"] = json!(state == "busy");
    }
    shared.store.start_here("aaaaaa", body, true);
}

/// Writes under `dir` that the agent fence's bubblewrap runs below
/// the pi [`PI`], as it does while a fenced command of its session
/// runs.
pub(super) fn fences_a_command(dir: &Path) {
    let below = dir.join("proc").join("71");
    fs::create_dir_all(&below).expect("its folder is made");
    let status = format!("Name:\tbwrap\nPPid:\t{}\n", PI.0);
    fs::write(below.join("status"), status).expect("it is written");
}

/// The strictest fence the node has seen the session `aaaaaa` in.
pub(super) fn seen_in(shared: &Shared<Memory>) -> Kind {
    shared.fences.strictest("aaaaaa").expect("what was seen")
}
