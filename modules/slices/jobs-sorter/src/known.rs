//! Remembers what the door read of each process, so a look a second reads
//! only what's new. The door weighs every process under its cgroup on
//! every pass, and read three files of each to do it: its stat, its
//! command line and its cgroup. With about 1,000 processes under jobs at
//! 01:40 on 2 December, that was 3,000 reads a second, and the sorter took
//! 0.19 of a core on a machine whose 12 were all busy.
//!
//! A process's start never changes, and its cgroup is where the walk that
//! found it found it, so neither is read again. Its command line changes
//! only when it execs, and the door weighs a command only while its
//! process is young ([`door::YOUNG`]), so a young one's is read on each
//! look and an older one's is kept as it was last read. A pid seen on the
//! last look is the same process on this one: the kernel hands pids out in
//! turn up to `pid_max`, millions on every 64-bit Linux, so none comes
//! round again within a second.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::door;

/// One process as the door weighs it: its pid, its start in ticks since
/// boot, its command line's words joined by spaces, and its cgroup.
pub type Seen = (u32, u64, String, PathBuf);

/// What was read of each process at the last look, by pid.
#[derive(Default)]
pub struct Known {
    last: HashMap<u32, (u64, String)>,
}

impl Known {
    /// The processes `found` by the walk, each with its cgroup, as the door
    /// weighs them at `uptime`. `start` reads a process's start and `words`
    /// its command line; either gives none for a process gone since the
    /// walk, which is left out. What isn't found is forgotten.
    pub fn look(
        &mut self,
        found: Vec<(u32, PathBuf)>,
        uptime: u64,
        mut start: impl FnMut(u32) -> Option<u64>,
        mut words: impl FnMut(u32) -> Option<String>,
    ) -> Vec<Seen> {
        let mut now = HashMap::with_capacity(found.len());
        let mut seen = Vec::with_capacity(found.len());
        for (pid, scope) in found {
            let began = match self.last.get(&pid) {
                Some((began, _)) => Some(*began),
                None => start(pid),
            };
            let Some(began) = began else {
                continue;
            };
            let young = uptime.saturating_sub(began) <= door::YOUNG;
            let read = match self.last.remove(&pid) {
                Some((_, said)) if !young => Some(said),
                _ => words(pid),
            };
            let Some(read) = read else {
                continue;
            };
            now.insert(pid, (began, read.clone()));
            seen.push((pid, began, read, scope));
        }
        self.last = now;
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::Path;

    fn scope(name: &str) -> PathBuf {
        Path::new("/c").join(name)
    }

    /// Looks at `found` at `uptime` with every process started at `began`
    /// and running `said`, and says what was read of whom.
    fn look(
        known: &mut Known,
        found: &[u32],
        uptime: u64,
        began: u64,
        said: &str,
    ) -> (Vec<Seen>, Vec<u32>, Vec<u32>) {
        let starts = RefCell::new(Vec::new());
        let lines = RefCell::new(Vec::new());
        let seen = known.look(
            found
                .iter()
                .map(|pid| (*pid, scope("work-1.scope")))
                .collect(),
            uptime,
            |pid| {
                starts.borrow_mut().push(pid);
                Some(began)
            },
            |pid| {
                lines.borrow_mut().push(pid);
                Some(said.to_owned())
            },
        );
        (seen, starts.into_inner(), lines.into_inner())
    }

    #[test]
    fn a_process_first_seen_is_read_whole() {
        let mut known = Known::default();
        let (seen, starts, lines) = look(&mut known, &[7], 10_000, 100, "nix build");
        assert_eq!(
            seen,
            vec![(7, 100, "nix build".to_owned(), scope("work-1.scope"))]
        );
        assert_eq!((starts, lines), (vec![7], vec![7]));
    }

    #[test]
    fn an_old_process_seen_again_is_read_not_at_all() {
        let mut known = Known::default();
        look(&mut known, &[7], 10_000, 100, "nix build");
        let (seen, starts, lines) = look(&mut known, &[7], 10_100, 100, "changed");
        assert_eq!(
            seen,
            vec![(7, 100, "nix build".to_owned(), scope("work-1.scope"))]
        );
        assert_eq!((starts, lines), (vec![], vec![]));
    }

    #[test]
    fn a_young_process_seen_again_has_its_command_read_again_as_it_may_have_execed() {
        let mut known = Known::default();
        let young = 100 + door::YOUNG;
        look(&mut known, &[7], young, 100, "bash");
        let (seen, starts, lines) = look(&mut known, &[7], young, 100, "nix eval .#x");
        assert_eq!(seen[0].2, "nix eval .#x");
        assert_eq!((starts, lines), (vec![], vec![7]));
    }

    #[test]
    fn a_process_seen_again_keeps_the_cgroup_the_walk_found_it_in() {
        let mut known = Known::default();
        look(&mut known, &[7], 10_000, 100, "sleep 9");
        let seen = known.look(vec![(7, scope("work-2.scope"))], 10_100, |_| None, |_| None);
        assert_eq!(
            seen,
            vec![(7, 100, "sleep 9".to_owned(), scope("work-2.scope"))]
        );
    }

    #[test]
    fn a_process_gone_between_the_walk_and_its_reads_is_left_out() {
        let mut known = Known::default();
        let seen = known.look(vec![(7, scope("work-1.scope"))], 10_000, |_| None, |_| None);
        assert_eq!(seen, Vec::<Seen>::new());
        let seen = known.look(
            vec![(8, scope("work-1.scope"))],
            10_000,
            |_| Some(100),
            |_| None,
        );
        assert_eq!(seen, Vec::<Seen>::new());
    }

    #[test]
    fn a_process_not_found_is_forgotten_and_read_whole_if_its_pid_comes_back() {
        let mut known = Known::default();
        look(&mut known, &[7], 10_000, 100, "sleep 9");
        look(&mut known, &[8], 10_000, 100, "sleep 9");
        let (seen, starts, lines) = look(&mut known, &[7], 10_000, 200, "nix build");
        assert_eq!(seen[0].1, 200);
        assert_eq!(seen[0].2, "nix build");
        assert_eq!((starts, lines), (vec![7], vec![7]));
    }
}
