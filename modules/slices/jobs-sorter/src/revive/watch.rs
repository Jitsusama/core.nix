//! The reviver as the sorter runs it: made for the cgroup the sorter is
//! told and the running kernel's pages, and given a look every [`EVERY`]
//! on a thread of its own. What a look does is in `src/revive.rs`, and
//! this is apart from it so that file stays one a reader takes in whole.

use super::{EVERY, Reviver, page};
use std::path::Path;
use std::thread;
use std::time::Instant;

/// The reviver the sorter runs for the cgroup at `jobs`: one that asks
/// the groups beside it for idle cache, but those named `never`, on
/// the running kernel's pages.
pub fn watching(jobs: &Path, never: &[String]) -> Reviver {
    Reviver::new(jobs, page()).wide().never(never)
}

/// Has `reviver` revive kswapd for as long as the program runs, on a
/// thread of its own, since an ask can take a second.
pub fn watch(mut reviver: Reviver) {
    thread::spawn(move || {
        loop {
            reviver.turn(
                Path::new("/proc/zoneinfo"),
                Instant::now(),
                &mut std::io::stderr(),
            );
            thread::sleep(EVERY);
        }
    });
}
