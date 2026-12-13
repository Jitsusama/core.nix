//! The harness's history, as pi-packages keeps it to install from, and
//! the moves of his install. The harness was a repository of its own and
//! is a folder of core's, and its mirror turns from the one to the other
//! at whichever fetch pi-packages is first told to: until then its main
//! is the old repository's, every merge a harness change, and from then
//! it is core's whole, where only a merge that moved the folder is one.
//! pi-packages names a version by such a merge, so the moves its journal
//! tells of name commits this log holds either way.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{DAYS, Sources, main_of, side_by_side};
use crate::records::Look;
use crate::{DAY, command};

/// The harness's folder in core.
pub const IN_CORE: &str = "harness";

/// The harness's mirror, as pi-packages keeps it to install from. Its
/// place is the package's name, which stays the old repository's however
/// the package is fetched.
#[must_use]
pub fn harness_mirror() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME").map_or_else(
        || PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"),
        PathBuf::from,
    );
    data.join("pi-packages/github.com/Jitsusama/agentic-harness.pi/mirror.git")
}

/// Whether the repository at `mirror` is core's, its main holding the
/// harness as a folder, rather than the harness's own. One git can't read
/// counts as the harness's own, whose every merge is a harness change.
#[must_use]
pub fn in_core(mirror: &Path) -> bool {
    let mirror = mirror.to_string_lossy();
    let folder = format!("main:{IN_CORE}");
    command("git", &["-C", &mirror, "cat-file", "-t", &folder])
        .is_ok_and(|kind| kind.trim() == "tree")
}

/// What of the main at `mirror` is the harness's, as [`main_of`] takes
/// it: the folder where the mirror is core's, and all of it while it is
/// the harness's own.
fn folder_of(mirror: &Path) -> &'static [&'static str] {
    if in_core(mirror) { &[IN_CORE] } else { &[] }
}

/// Core's merges that moved the harness's folder, from core's mirror in
/// `folder` as [`super::core_main`] reads it, for the hour: a part of
/// core's main, which lands and is reviewed as the rest of it is.
#[must_use]
pub fn harness_of_core(folder: &Path, now: i64) -> String {
    main_of(&folder.join("core.git"), now, &[IN_CORE])
}

/// Core's merges that moved anything outside the harness's folder, from
/// core's mirror in `folder`.
pub(super) fn core_outside(folder: &Path, now: i64) -> String {
    let outside = format!(":(exclude){IN_CORE}");
    main_of(&folder.join("core.git"), now, &[&outside])
}

/// The merges of core's `main` that moved the harness's folder alone,
/// those its log `outside` the folder lacks: an update brings a session
/// none of the folder, so each reaches him as a harness change, at his
/// install's move, and is no core change an update brought. With no log
/// outside it, as when git couldn't say, none is known to be one.
pub(super) fn harness_alone(main: &str, outside: &str) -> BTreeSet<String> {
    let commit = |line: &str| line.split(' ').next().map(str::to_owned);
    let outside: BTreeSet<String> = outside.lines().filter_map(commit).collect();
    if outside.is_empty() {
        return BTreeSet::new();
    }
    main.lines()
        .filter_map(commit)
        .filter(|sha| !outside.contains(sha))
        .collect()
}

/// The harness's changes, read the way core's are: its mirror as
/// pi-packages last fetched it, and each move of his install from
/// pi-packages's journal, as a look that built the commit it moved to.
pub fn gather_harness(now: i64) -> Sources {
    let mirror = harness_mirror();
    let only = folder_of(&mirror);
    let at = mirror.to_string_lossy();
    let since = format!("--since=@{}", now - DAYS * DAY);
    let reverts = || {
        let mut args = vec![
            "-C",
            &at,
            "log",
            &since,
            "--grep=This reverts commit",
            "--format=%b",
            "main",
        ];
        if !only.is_empty() {
            args.push("--");
            args.extend_from_slice(only);
        }
        command("git", &args).unwrap_or_default()
    };
    let (main, reverts, journal) = side_by_side(
        || main_of(&mirror, now, only),
        reverts,
        || {
            command(
                "journalctl",
                &[
                    "--user",
                    "-t",
                    "pi-packages",
                    &since,
                    "-o",
                    "short-unix",
                    "--no-pager",
                    "--grep=agentic-harness.pi: moved from",
                ],
            )
            .unwrap_or_default()
        },
    );
    Sources {
        main,
        beside: BTreeSet::new(),
        reverts,
        looks: moves(&journal),
        bills: String::new(),
    }
}

/// pi-packages's moves of the harness install, "<at> ... moved from <sha>
/// to <sha>", each as a look at the commit it moved to.
fn moves(journal: &str) -> Vec<Look> {
    journal
        .lines()
        .filter(|line| line.contains("agentic-harness.pi: moved from "))
        .filter_map(|line| {
            let at: f64 = line.split(' ').next()?.parse().ok()?;
            let core = line.rsplit(" to ").next()?.trim().to_owned();
            #[expect(clippy::cast_possible_truncation, reason = "a time in seconds")]
            let at = at as i64;
            Some(Look {
                at,
                core,
                switched: true,
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::process::Command;

    use super::*;

    /// Runs git in `at` with a config of its own, so the test reads and
    /// signs with nobody's, giving what it printed. The hour's clone of
    /// core is tested with it too.
    pub(crate) fn git(at: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(at)
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "here")
            .env("GIT_AUTHOR_EMAIL", "here@example.org")
            .env("GIT_COMMITTER_NAME", "here")
            .env("GIT_COMMITTER_EMAIL", "here@example.org")
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// A repository in `root` named `name`, its main holding `first`, and
    /// then a change to each of `files` merged in turn, giving its place
    /// and each merge's commit.
    fn merged(root: &Path, name: &str, first: &str, files: &[&str]) -> (PathBuf, Vec<String>) {
        let dir = root.join(name);
        let write = |file: &str| {
            let at = dir.join(file);
            std::fs::create_dir_all(at.parent().expect("a folder")).expect("a folder made");
            std::fs::write(at, file).expect("a file written");
            git(&dir, &["add", file]);
        };
        std::fs::create_dir(&dir).expect("a repository folder");
        git(&dir, &["init", "-q", "-b", "main"]);
        write(first);
        git(&dir, &["commit", "-q", "-m", "the first"]);
        let merges = files
            .iter()
            .map(|file| {
                git(&dir, &["checkout", "-q", "-b", file, "main"]);
                write(file);
                git(&dir, &["commit", "-q", "-m", file]);
                git(&dir, &["checkout", "-q", "main"]);
                git(&dir, &["merge", "-q", "--no-ff", "-m", file, file]);
                git(&dir, &["rev-parse", "HEAD"])
            })
            .collect();
        (dir, merges)
    }

    /// The commits `log` names, newest first.
    fn named(log: &str) -> Vec<&str> {
        log.lines()
            .filter_map(|line| line.split(' ').next())
            .collect()
    }

    fn now() -> i64 {
        jiff::Timestamp::now().as_second()
    }

    #[test]
    fn every_merge_of_the_harnesss_own_repository_is_a_harness_change() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (own, merges) = merged(
            root.path(),
            "own",
            "scripts/first.mjs",
            &["extensions/a.ts", "docs/b.md"],
        );
        assert!(
            !in_core(&own),
            "the harness's own repository, which holds no such folder, read as core's"
        );
        let log = main_of(&own, now(), folder_of(&own));
        assert_eq!(
            named(&log)[..2],
            [merges[1].as_str(), merges[0].as_str()],
            "a merge to the harness's own main wasn't read as a harness change"
        );
    }

    #[test]
    fn in_cores_mirror_only_a_merge_that_moved_the_folder_is_a_harness_change() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (core, merges) = merged(
            root.path(),
            "core",
            "harness/scripts/first.mjs",
            &[
                "harness/extensions/a.ts",
                "modules/cadence/b.rs",
                "harnesses/c",
            ],
        );
        assert!(
            in_core(&core),
            "a main holding the harness as a folder read as the harness's own"
        );
        let log = main_of(&core, now(), folder_of(&core));
        assert!(
            named(&log).contains(&merges[0].as_str()),
            "a core merge that moved the harness's folder was left out: {log}"
        );
        for (merge, what) in [
            (&merges[1], "the rest of core"),
            (&merges[2], "a folder beside it"),
        ] {
            assert!(
                !named(&log).contains(&merge.as_str()),
                "a core merge that moved only {what} read as a harness change: {log}"
            );
        }
        assert!(
            !in_core(&root.path().join("nowhere")),
            "a mirror git can't read counted as core's, which would leave its merges out"
        );
        // The hour and the days read core's own mirror, `core.git` in
        // cadence's folder, the same two ways.
        std::fs::rename(&core, root.path().join("core.git")).expect("the mirror moved");
        let inside = harness_of_core(root.path(), now());
        let outside = core_outside(root.path(), now());
        let whole = super::super::core_main(root.path(), now());
        let alone = harness_alone(&whole, &outside);
        assert!(
            alone.contains(&merges[0])
                && !alone.contains(&merges[1])
                && !alone.contains(&merges[2]),
            "the merges that moved the harness alone weren't those main holds past the rest: \
             {alone:?}"
        );
        assert_eq!(
            harness_alone(&whole, ""),
            BTreeSet::new(),
            "a log git couldn't give made every core merge the harness's"
        );
        assert!(
            named(&inside).contains(&merges[0].as_str())
                && !named(&inside).contains(&merges[1].as_str()),
            "the hour's harness merges weren't those that moved the folder: {inside}"
        );
        assert!(
            !named(&outside).contains(&merges[0].as_str())
                && named(&outside).contains(&merges[1].as_str())
                && named(&outside).contains(&merges[2].as_str()),
            "a merge that moved the harness alone counted as a core change an update brings, \
             or one that moved the rest didn't: {outside}"
        );
    }

    #[test]
    fn a_move_of_the_install_is_a_look_at_the_commit_it_moved_to() {
        let journal = "1794478400.5 here pi-packages[7]: github.com/Jitsusama/agentic-harness.pi: \
            moved from 6f867474 to 32301441\n\
            1794478401.0 here pi-packages[7]: github.com/Jitsusama/neovim.pi: at d5b46091\n";
        assert_eq!(
            moves(journal),
            vec![Look {
                at: 1_794_478_400,
                core: "32301441".to_owned(),
                switched: true
            }]
        );
    }
}
