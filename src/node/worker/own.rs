//! What a worker's session may do with the hold it runs in, which the
//! node finds by the kernel's word for the asking process and never by
//! anything the session says: name it, so its presence says which hold
//! it is, and end it.

use std::path::Path;

use super::Processes;

/// The id of the one hold kept in `held` whose program process `pid`
/// runs in, as `processes` tell its forebears, or why there is none: it
/// may run in none, or the holds may nest, when its nearest isn't known.
pub(super) fn hold_of(held: &Path, pid: i32, processes: &Processes) -> Result<String, String> {
    let holds = crate::hold::held(held);
    let mut within = holds
        .iter()
        .filter(|one| super::super::runs_in(&holds, &one.id, pid, processes).is_ok());
    match (within.next(), within.next()) {
        (Some(one), None) => Ok(one.id.clone()),
        (None, _) => Err("this process runs in no hold here".to_owned()),
        (Some(_), Some(_)) => Err("this process runs in more than one hold here".to_owned()),
    }
}

/// The file that wakes the hold kept in `held` that process `pid` runs
/// in, if it runs in one. The node keeps a worker's presence under its
/// own process, so the program's pid a hold keeps never matches it, and
/// a fence passes the session no `MYCELIUM_WAKE` to say its hold by:
/// without this no link ever said a worker's hold, so no node's book
/// could name who started it (28 November).
pub(super) fn wake_of(held: &Path, pid: i32, processes: &Processes) -> Option<String> {
    let id = hold_of(held, pid, processes).ok()?;
    crate::hold::wake(held, &id).to_str().map(str::to_owned)
}

/// Ends the hold `held` in `folder` for the session running in it, as the
/// person's own end does, saying on the node's log that it ended itself.
pub(super) async fn end(folder: &Path, held: String) {
    let folder = folder.to_owned();
    let id = held.clone();
    let grace = crate::hold::end::GRACE;
    let ends = move || crate::hold::end::end(&folder, &id, grace);
    match tokio::task::spawn_blocking(ends).await {
        Ok(Ok(ending)) => {
            eprintln!("ended {held}, held here, by the worker's session in it: {ending:?}");
        }
        Ok(Err(error)) => eprintln!("{held} didn't end as its own session asked: {error}"),
        Err(error) => eprintln!("the end of {held} stopped: {error}"),
    }
}
