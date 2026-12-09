//! The memory the groups this process runs in leave it, so a run counts
//! its evaluations by what it may hold and not by what the machine has.
//!
//! `/proc/meminfo` speaks for the machine. On 9 December a room of 96
//! cores read 370 GB available there, while the session a gate ran in
//! was held to 113 GiB by its cgroup's `memory.high`, 36 GiB of what it
//! held being files' pages. A count made from the machine's figure alone
//! is one the session can't hold: on 7 December three trees at once,
//! eight evaluations a tree, took a room to that limit, and each gate's
//! evaluation took half an hour.

use std::fs;
use std::path::Path;

/// The bytes the tightest of this process's groups leaves it, or none
/// where none is bounded or none can be read, as on a machine without
/// cgroups.
pub fn left_here() -> Option<u64> {
    left(Path::new("/proc"), Path::new("/sys/fs/cgroup"))
}

/// The least any group leaves, of this process's own cgroup and each
/// above it, read under `proc` and `cgroups`.
fn left(proc: &Path, cgroups: &Path) -> Option<u64> {
    let own = crate::pressure::own_cgroup(proc)?;
    own.ancestors()
        .filter_map(|group| left_in(&cgroups.join(group.strip_prefix("/").unwrap_or(group))))
        .min()
}

/// What the group whose files are in `folder` leaves: the lower of its
/// `memory.high`, past which the kernel holds its processes up, and its
/// `memory.max`, less what it holds that isn't a file's pages, which the
/// kernel gives back before it holds anything up. None where the group
/// has neither bound, or doesn't say what it holds.
fn left_in(folder: &Path) -> Option<u64> {
    let figure = |file: &str| -> Option<u64> {
        // A file that isn't there, or says `max`, is a bound not set.
        let text = fs::read_to_string(folder.join(file)).ok()?;
        text.trim().parse().ok()
    };
    let bound = [figure("memory.high"), figure("memory.max")]
        .into_iter()
        .flatten()
        .min()?;
    let held = figure("memory.current")?;
    // With no word of its files' pages, all it holds counts as held.
    let stat = fs::read_to_string(folder.join("memory.stat")).unwrap_or_default();
    let files: u64 = ["inactive_file ", "active_file "]
        .into_iter()
        .filter_map(|field| stat.lines().find_map(|line| line.strip_prefix(field)))
        .filter_map(|pages| pages.trim().parse::<u64>().ok())
        .sum();
    Some(bound.saturating_sub(held.saturating_sub(files)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch `/proc` and cgroup tree whose process runs in
    /// `user.slice/agents.slice/session.scope`.
    fn room(
        name: &str,
    ) -> (
        crate::scratch::Scratch,
        std::path::PathBuf,
        std::path::PathBuf,
    ) {
        let root = crate::scratch::Scratch::new(name);
        let (proc, cgroups) = (root.join("proc"), root.join("cgroups"));
        fs::create_dir_all(proc.join("self")).expect("made");
        fs::create_dir_all(cgroups.join("user.slice/agents.slice/session.scope")).expect("made");
        fs::write(
            proc.join("self/cgroup"),
            "0::/user.slice/agents.slice/session.scope\n",
        )
        .expect("written");
        (root, proc, cgroups)
    }

    fn says(cgroups: &Path, group: &str, files: &[(&str, &str)]) {
        for (file, text) in files {
            fs::write(cgroups.join(group).join(file), text).expect("written");
        }
    }

    #[test]
    fn a_session_is_left_its_bound_less_what_it_holds_that_is_no_file() {
        let (_root, proc, cgroups) = room("bounded-session");
        says(
            &cgroups,
            "user.slice/agents.slice/session.scope",
            &[
                ("memory.high", "121713078272\n"),
                ("memory.max", "133884387328\n"),
                ("memory.current", "43917275136\n"),
                (
                    "memory.stat",
                    "anon 842919936\nfile 38960259072\ninactive_file 38907080704\n\
                     active_file 53026816\n",
                ),
            ],
        );
        says(
            &cgroups,
            "user.slice/agents.slice",
            &[("memory.high", "max\n"), ("memory.max", "max\n")],
        );

        assert_eq!(
            left(&proc, &cgroups),
            Some(121_713_078_272 - (43_917_275_136 - 38_907_080_704 - 53_026_816)),
            "a session held to its memory.high wasn't left that less its own pages"
        );
    }

    #[test]
    fn the_tightest_group_above_speaks_and_one_unbounded_says_nothing() {
        let (_root, proc, cgroups) = room("bounded-above");
        says(
            &cgroups,
            "user.slice/agents.slice/session.scope",
            &[("memory.max", "max\n"), ("memory.current", "1000\n")],
        );
        assert_eq!(
            left(&proc, &cgroups),
            None,
            "groups with no bound set left a figure"
        );

        says(
            &cgroups,
            "user.slice",
            &[("memory.max", "5000\n"), ("memory.current", "7000\n")],
        );
        assert_eq!(
            left(&proc, &cgroups),
            Some(0),
            "a group above holding past its bound, with no word of files, left room"
        );
    }

    #[test]
    fn a_machine_that_names_no_cgroup_is_left_no_figure() {
        let root = crate::scratch::Scratch::new("bounded-none");
        assert_eq!(
            left(&root.join("proc"), &root.join("cgroups")),
            None,
            "a machine without cgroups was given a bound"
        );
    }
}
