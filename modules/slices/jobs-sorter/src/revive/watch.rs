//! The reviver as the sorter runs it: made for the cgroup the sorter is
//! told and the running kernel's pages, and given a look every [`EVERY`]
//! on a thread of its own, before each of which it takes the lists the
//! kernel ranks pages by now (`src/lists.rs`). What a look does is in
//! `src/revive.rs`, and this is apart from it so that file stays one a
//! reader takes in whole.

use super::{EVERY, Reviver, page};
use crate::lists::{Followed, Lists};
use std::io::Write;
use std::path::Path;
use std::thread;
use std::time::Instant;

/// The reviver the sorter runs for the cgroup at `jobs`: one that asks
/// the groups beside it for idle cache, but those named `never`, on
/// the running kernel's pages.
pub fn watching(jobs: &Path, never: &[String]) -> Reviver {
    Reviver::new(jobs, page()).wide().never(never)
}

/// One look of [`watch`] at `now`: `reviver`, which last counted idle
/// cache by `counted`, counts it by the lists `ranked` reads now, and
/// then takes its turn at the text at `zoneinfo`. A turn of the
/// kernel's ranking no other asker has said is written to `journal`
/// before the turn's own lines.
fn look(
    reviver: Reviver,
    counted: &mut Lists,
    ranked: &Followed,
    zoneinfo: &Path,
    now: Instant,
    journal: &mut impl Write,
) -> Reviver {
    let (turned, said) = ranked.turned(counted);
    if let Some(line) = said {
        // A journal that takes no line stops no ask.
        let _ = writeln!(journal, "{line}");
    }
    let mut reviver = match turned {
        Some(lists) => reviver.counting(lists),
        None => reviver,
    };
    reviver.turn(zoneinfo, now, journal);
    reviver
}

/// Has `reviver`, which counts idle cache by `lists`, revive kswapd for
/// as long as the program runs, on a thread of its own, since an ask
/// can take a second, counting by what `ranked` reads at each look.
pub fn watch(mut reviver: Reviver, lists: Lists, ranked: Followed) {
    thread::spawn(move || {
        let mut counted = lists;
        loop {
            reviver = look(
                reviver,
                &mut counted,
                &ranked,
                Path::new("/proc/zoneinfo"),
                Instant::now(),
                &mut std::io::stderr(),
            );
            thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::own_dir;
    use std::fs;

    /// A node that gave up, 99 pages short of its high watermark, so
    /// the ask is the least, 64 MiB.
    const GAVE_UP: &str = "Node 0, zone Normal\n  pages free 1\n        high 100\n  \
                           node_unreclaimable: 1\n";

    /// 200 MiB of cache read twice, none of it on the inactive list.
    const READ_TWICE: &str = "file 209715200\nfile_mapped 0\nfile_dirty 0\nfile_writeback 0\n\
                              inactive_file 0\nactive_file 209715200\n";

    #[test]
    fn a_look_counts_idle_cache_by_the_lists_the_kernel_ranks_by_then() {
        for (name, reads, asked, said) in [
            ("as-it-was", "0x0007\n", "67108864", false),
            ("turned", "0x0000\n", "67108864 swappiness=0", true),
        ] {
            let own = own_dir(&format!("revive-look-{name}"));
            let jobs = own.0.join("jobs.slice");
            fs::create_dir(&jobs).unwrap();
            fs::write(jobs.join("memory.stat"), READ_TWICE).unwrap();
            let zoneinfo = own.0.join("zoneinfo");
            fs::write(&zoneinfo, GAVE_UP).unwrap();
            let switch = own.0.join("enabled");
            fs::write(&switch, reads).unwrap();
            // Started under the generations, as the sorter read at its start.
            let reviver = watching(&jobs, &[]).counting(Lists::Generations);
            let ranked = Followed::from(&switch, Lists::Generations);
            let mut counted = Lists::Generations;
            let mut journal = Vec::new();
            let _reviver = look(
                reviver,
                &mut counted,
                &ranked,
                &zoneinfo,
                Instant::now(),
                &mut journal,
            );
            let journal = String::from_utf8_lossy(&journal);
            assert_eq!(
                fs::read_to_string(jobs.join("memory.reclaim"))
                    .ok()
                    .as_deref(),
                Some(asked),
                "a look with the switch reading {reads:?} asked as if the kernel ranked by \
                 other lists: {journal}"
            );
            assert_eq!(
                journal.starts_with("The kernel's ranking of pages turned under the sorter. "),
                said,
                "a look with the switch reading {reads:?} said this first: {journal}"
            );
        }
    }
}
