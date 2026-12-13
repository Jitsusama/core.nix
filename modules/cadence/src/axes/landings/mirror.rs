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

use super::{DAYS, Sources, main_of, main_read, side_by_side};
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
/// harness as a folder, rather than the harness's own; `None` where git
/// couldn't read its main. One answer of git's says all three, since a
/// main that reads and names no such folder is an answer too: a guess
/// either way would, for the hour git failed in, read core's every merge
/// as a harness change, or find an old harness change by core's number.
#[must_use]
pub fn in_core(mirror: &Path) -> Option<bool> {
    in_core_at(mirror, "main")
}

/// [`in_core`], of the commit `rev` of the repository at `mirror` rather
/// than its main: what reads a file at a revision asks of that revision,
/// since pi-packages fetches core's main into the mirror some minutes
/// before the install moves to it.
#[must_use]
pub fn in_core_at(mirror: &Path, rev: &str) -> Option<bool> {
    // A name from a link or a state file reaches git as no option.
    if rev.starts_with('-') {
        return None;
    }
    let mirror = mirror.to_string_lossy();
    let held = command("git", &["-C", &mirror, "ls-tree", rev, "--", IN_CORE]).ok()?;
    Some(held.split_whitespace().nth(1) == Some("tree"))
}

/// Whether `text` is a commit's name git can only read as one: hex, at
/// least seven long, so nothing from a link or a state file reaches git
/// as an option, or as the name of a branch or of another revision.
#[must_use]
pub fn is_rev(text: &str) -> bool {
    (7..=40).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The commit a version's folder, or its mark, is named by: pi-packages
/// names a rebuild of the same commit `<commit>+<seconds>`.
#[must_use]
pub fn commit_of(folder: &str) -> &str {
    folder.split_once('+').map_or(folder, |(commit, _)| commit)
}

/// The harness's commit installed from the mirror at `mirror`, as the
/// name of the version pi-packages' `current`, beside it, points at,
/// where that names a commit ([`is_rev`]).
#[must_use]
pub fn installed_from(mirror: &Path) -> Option<String> {
    let current = std::fs::read_link(mirror.parent()?.join("current")).ok()?;
    let name = commit_of(&current.file_name()?.to_string_lossy()).to_owned();
    is_rev(&name).then_some(name)
}

/// What of the main at `mirror` is the harness's, as [`main_of`] takes
/// it: the folder where the mirror is core's, and all of it while it is
/// the harness's own; `None` where git couldn't say which it is.
fn folder_of(mirror: &Path) -> Option<&'static [&'static str]> {
    in_core(mirror).map(|core| if core { &[IN_CORE][..] } else { &[] })
}

/// Everything outside the harness's folder, as git's pathspec.
fn outside() -> String {
    format!(":(exclude){IN_CORE}")
}

/// Core's merges that moved the harness's folder, from core's mirror in
/// `folder` as [`super::core_main`] reads it, for the hour: a part of
/// core's main, which lands and is reviewed as the rest of it is.
#[must_use]
pub fn harness_of_core(folder: &Path, now: i64) -> String {
    main_of(&folder.join("core.git"), now, &[IN_CORE])
}

/// Core's merges that reach him by his install alone, from core's mirror
/// in `folder`: those that moved the harness's folder and nothing beside
/// it, once his install, from the mirror at `harness`, is a commit of
/// core's. Until it is, none has reached him that way, and none may for
/// as long as the first version from core fails to build, so each stays
/// a core change an update brought, as it was counted before, rather
/// than being counted by neither; the mirror's main says nothing of it,
/// turning to core's at a fetch, before the install moves. Nor is one
/// merged before `first`, his install's first move in the days read,
/// which the harness's side counts nothing before ([`super::reached`]):
/// that move is often the turn itself, the old repository taking no more
/// merges, and each merge to the folder before it was counted as core's
/// on its day. Where git can't say whose commit his install is, or which
/// merges moved the folder alone, each stays core's too, and the hour's
/// log says so, since his install's move may then count it again.
pub(super) fn by_install_alone(
    folder: &Path,
    harness: &Path,
    now: i64,
    first: impl FnOnce() -> Option<i64>,
) -> BTreeSet<String> {
    let Some(installed) = installed_from(harness) else {
        return BTreeSet::new();
    };
    match in_core_at(harness, &installed) {
        Some(true) => {}
        Some(false) => return BTreeSet::new(),
        None => {
            eprintln!(
                "cadence: can't tell whether his install, {installed}, is a commit of \
                 core's, so each of core's merges to the harness alone counts as a core \
                 change, and again when his install moves past it"
            );
            return BTreeSet::new();
        }
    }
    let Some(first) = first() else {
        return BTreeSet::new();
    };
    let core = folder.join("core.git");
    let inside = main_read(&core, now, &[IN_CORE]);
    let outside = main_read(&core, now, &[&outside()]);
    harness_alone(inside.as_deref(), outside.as_deref(), first).unwrap_or_else(|| {
        eprintln!(
            "cadence: can't read which of core's merges moved the harness alone, so each \
             counts as a core change, and again when his install moves past it"
        );
        BTreeSet::new()
    })
}

/// The commits a log names, each line's first word.
fn commits(log: &str) -> BTreeSet<String> {
    log.lines()
        .filter_map(|line| line.split(' ').next())
        .map(str::to_owned)
        .collect()
}

/// The merges that moved the harness's folder alone, at or after
/// `first`: those of the log `inside` it that the log `outside` it
/// lacks. An update brings a session none of the folder, so each reaches
/// him as a harness change, at his install's move, and is no core change
/// an update brought. A merge that moved nothing is in neither log, and
/// so stays core's. `None` where git couldn't give either log: with one
/// alone, every merge to the folder, or none, would read as the
/// harness's alone.
fn harness_alone(
    inside: Option<&str>,
    outside: Option<&str>,
    first: i64,
) -> Option<BTreeSet<String>> {
    let outside = commits(outside?);
    let alone = inside?.lines().filter_map(|line| {
        let mut words = line.splitn(3, ' ');
        let sha = words.next()?;
        let at: i64 = words.next()?.parse().ok()?;
        (at >= first && !outside.contains(sha)).then(|| sha.to_owned())
    });
    Some(alone.collect())
}

/// pi-packages' journal of the moves of his install over the days read
/// to `now`, as [`moves`] reads it.
fn moved(now: i64) -> String {
    let since = format!("--since=@{}", now - DAYS * DAY);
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
}

/// When his install first moved in the days read to `now`, if it did.
pub(super) fn first_move(now: i64) -> Option<i64> {
    moves(&moved(now)).iter().map(|look| look.at).min()
}

/// The merges that moved the harness's folder and the rest of core too:
/// those the logs `inside` and `outside` it both hold. An update brings
/// each, so it is counted once, as a core change, and his install's move
/// past it counts nothing more. `None` where git couldn't give the log
/// outside it, which would read as no merge moving the rest.
fn core_too(inside: &str, outside: Option<&str>) -> Option<BTreeSet<String>> {
    let outside = commits(outside?);
    Some(
        commits(inside)
            .into_iter()
            .filter(|sha| outside.contains(sha))
            .collect(),
    )
}

/// The harness's changes, read the way core's are: its mirror as
/// pi-packages last fetched it, and each move of his install from
/// pi-packages's journal, as a look that built the commit it moved to.
pub fn gather_harness(now: i64) -> Sources {
    gathered(&harness_mirror(), now)
}

/// The harness's merges on the main at `mirror`, `only` naming what of
/// it is the harness's as [`folder_of`] says, and which of them an update
/// brings, since they moved the rest of core too; `None` where git
/// couldn't read either. No merge of the harness's own repository is
/// one an update brings.
fn merges_of(mirror: &Path, now: i64, only: &[&str]) -> Option<(String, BTreeSet<String>)> {
    let main = main_read(mirror, now, only)?;
    if only.is_empty() {
        return Some((main, BTreeSet::new()));
    }
    let beside = core_too(&main, main_read(mirror, now, &[&outside()]).as_deref())?;
    Some((main, beside))
}

/// [`gather_harness`], of the mirror at `mirror`. Where git can't say
/// whose the mirror is, or which of its merges an update brings, nothing
/// is read, so the day is short of the harness's changes rather than
/// holding core's every merge as one, or one an update brought twice.
fn gathered(mirror: &Path, now: i64) -> Sources {
    let unread = |what: &str| {
        if mirror.exists() {
            eprintln!(
                "cadence: can't tell {what} in {}, so the harness's changes go unread",
                mirror.display()
            );
        }
        Sources::default()
    };
    let Some(only) = folder_of(mirror) else {
        return unread("whether it is the harness's own repository or core's");
    };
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
    let (merges, reverts, journal) =
        side_by_side(|| merges_of(mirror, now, only), reverts, || moved(now));
    let Some((main, beside)) = merges else {
        return unread("which of main's merges moved the harness");
    };
    Sources {
        main,
        beside,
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

    /// A repository in `root` named `name`, its main holding each file
    /// of `first` with its text, and then a change to each of `changes`'
    /// files merged in turn, as pull requests numbered from one, giving
    /// its place and each merge's commit. A change to no file merges all
    /// the same, moving nothing.
    pub(crate) fn merged(
        root: &Path,
        name: &str,
        first: &[(&str, &str)],
        changes: &[&[&str]],
    ) -> (PathBuf, Vec<String>) {
        let dir = root.join(name);
        let write = |file: &str, text: &str| {
            let at = dir.join(file);
            std::fs::create_dir_all(at.parent().expect("a folder")).expect("a folder made");
            std::fs::write(at, text).expect("a file written");
            git(&dir, &["add", file]);
        };
        std::fs::create_dir(&dir).expect("a repository folder");
        git(&dir, &["init", "-q", "-b", "main"]);
        for (file, text) in first {
            write(file, text);
        }
        git(&dir, &["commit", "-q", "-m", "the first"]);
        let merges = changes
            .iter()
            .zip(1..)
            .map(|(files, number)| {
                let branch = format!("b{number}");
                let subject = format!("Merge pull request #{number} from J/{branch}");
                git(&dir, &["checkout", "-q", "-b", &branch, "main"]);
                for file in *files {
                    write(file, file);
                }
                git(&dir, &["commit", "-q", "--allow-empty", "-m", &branch]);
                git(&dir, &["checkout", "-q", "main"]);
                git(&dir, &["merge", "-q", "--no-ff", "-m", &subject, &branch]);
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
            &[("scripts/first.mjs", "")],
            &[&["extensions/a.ts"], &["docs/b.md"]],
        );
        assert_eq!(
            in_core(&own),
            Some(false),
            "the harness's own repository, which holds no such folder, read as core's"
        );
        let only = folder_of(&own).expect("a main that reads");
        let (log, beside) = merges_of(&own, now(), only).expect("a main that reads");
        assert_eq!(
            named(&log)[..2],
            [merges[1].as_str(), merges[0].as_str()],
            "a merge to the harness's own main wasn't read as a harness change"
        );
        // Every commit there is outside a folder it doesn't have.
        assert_eq!(
            beside,
            BTreeSet::new(),
            "a merge of the harness's own repository was left to an update to count"
        );
    }

    #[test]
    fn in_cores_mirror_only_a_merge_that_moved_the_folder_is_a_harness_change() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (core, merges) = merged(
            root.path(),
            "core",
            &[("harness/scripts/first.mjs", "")],
            &[
                &["harness/extensions/a.ts"],
                &["modules/cadence/b.rs"],
                &["harnesses/c"],
                &["harness/extensions/d.ts", "modules/pi/d.nix"],
                &[],
            ],
        );
        assert_eq!(
            in_core(&core),
            Some(true),
            "a main holding the harness as a folder read as the harness's own"
        );
        let log = main_of(&core, now(), folder_of(&core).expect("a main that reads"));
        assert!(
            named(&log).contains(&merges[3].as_str()),
            "a core merge that moved the folder and the rest was left out: {log}"
        );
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
        let nowhere = root.path().join("nowhere");
        assert_eq!(
            in_core(&nowhere),
            None,
            "a mirror git can't read was taken for the one repository or the other"
        );
        assert!(
            gathered(&nowhere, now()).main.is_empty(),
            "a mirror git can't read gave the harness changes"
        );
        // His install's move past a merge an update brought counts nothing
        // more, since core's side counts it.
        assert_eq!(
            merges_of(&core, now(), &[IN_CORE]).map(|(_, beside)| beside),
            Some(BTreeSet::from([merges[3].clone()])),
            "the harness's merges an update brings weren't those that moved the rest too"
        );
        // The hour and the days read core's own mirror, `core.git` in
        // cadence's folder, the same two ways, his install fetched from
        // another copy of it.
        let core = root.path().join("core.git");
        std::fs::rename(root.path().join("core"), &core).expect("the mirror moved");
        let inside = harness_of_core(root.path(), now());
        let outside = main_of(&core, now(), &[&outside()]);
        assert_eq!(
            named(&inside)[..2],
            [merges[3].as_str(), merges[0].as_str()],
            "the hour's harness merges weren't those that moved the folder: {inside}"
        );
        assert_eq!(
            named(&outside)[..3],
            [merges[3].as_str(), merges[2].as_str(), merges[1].as_str()],
            "a merge that moved the harness alone counted as a core change an update brings, \
             or one that moved the rest didn't: {outside}"
        );
    }

    #[test]
    fn a_merge_to_the_folder_alone_is_the_installs_once_the_install_is_cores() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (core, merges) = merged(
            root.path(),
            "core.git",
            &[("harness/scripts/first.mjs", "")],
            &[
                &["harness/extensions/a.ts"],
                &["modules/cadence/b.rs"],
                &["harness/extensions/d.ts", "modules/pi/d.nix"],
                &[],
            ],
        );
        // The mirror's main turns to core's at a fetch, and his install,
        // a rebuild of a commit of the harness's own repository, hasn't
        // moved: no install has carried a core merge, so each is core's.
        let (own, olds) = merged(root.path(), "own", &[("scripts/first.mjs", "")], &[&["a"]]);
        git(&core, &["fetch", "-q", &own.to_string_lossy(), "main:old"]);
        let install = |commit: &str| {
            let link = root.path().join("current");
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(format!("versions/{commit}+1794478400"), link)
                .expect("the install's link");
        };
        let always = || Some(0);
        install(&olds[0]);
        assert_eq!(
            by_install_alone(root.path(), &core, now(), always),
            BTreeSet::new(),
            "a core merge to the harness alone was left for an install that isn't core's \
             yet to count, so nothing counted it"
        );
        // A merge that moved nothing is in neither log, so stays core's.
        install(&merges[3]);
        let alone = by_install_alone(root.path(), &core, now(), always);
        assert_eq!(
            merges
                .iter()
                .filter(|merge| alone.contains(*merge))
                .collect::<Vec<_>>(),
            [&merges[0]],
            "the merges that moved the harness alone weren't those that moved the folder and \
             nothing beside it"
        );
        assert!(
            named(&super::super::core_main(root.path(), now())).contains(&merges[3].as_str()),
            "a merge that moved nothing isn't on core's main"
        );
        // One log read and the other not would make every merge to the
        // folder the harness's alone, or none of them an update's.
        assert_eq!(
            by_install_alone(&root.path().join("nowhere"), &core, now(), always),
            BTreeSet::new(),
            "logs git couldn't give made a merge the harness's alone"
        );
        let inside = harness_of_core(root.path(), now());
        let outside = main_of(&core, now(), &[&outside()]);
        assert!(
            harness_alone(Some(&inside), None, 0).is_none()
                && harness_alone(None, Some(&outside), 0).is_none()
                && core_too(&inside, None).is_none(),
            "a log git couldn't give read as a log that holds no merge"
        );
        // A link that names no commit names nothing to ask git of.
        std::fs::remove_file(root.path().join("current")).expect("the link gone");
        std::os::unix::fs::symlink("versions/main", root.path().join("current"))
            .expect("the install's link");
        assert_eq!(
            (
                installed_from(&core),
                by_install_alone(root.path(), &core, now(), always)
            ),
            (None, BTreeSet::new()),
            "a link naming a branch was asked of git as his install"
        );
    }

    /// The harness's side counts no merge from before his install's first
    /// move in the days read, often the turn itself, so core's side must
    /// keep each such merge: whenever that move was, every commit counts
    /// once between the two.
    #[test]
    fn a_merge_to_the_folder_alone_counts_once_whenever_the_install_first_moved() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let (core, merges) = merged(
            root.path(),
            "core.git",
            &[("harness/scripts/first.mjs", "")],
            &[&["harness/extensions/a.ts"], &["modules/cadence/b.rs"]],
        );
        std::os::unix::fs::symlink(
            format!("versions/{}", merges[0]),
            root.path().join("current"),
        )
        .expect("the install's link");
        let look = |at: i64, core: &str| Look {
            at,
            core: core.to_owned(),
            switched: true,
        };
        let kept = |s: &Sources| {
            super::super::reached(s, &jiff::tz::TimeZone::UTC)
                .values()
                .map(|day| day.kept)
                .sum::<usize>()
        };
        // An update built core's newest an hour before the merges, as the
        // test reads it, and his install's one move was `first`.
        let counted = |first: i64| {
            let cores = Sources {
                main: super::super::core_main(root.path(), now()),
                beside: by_install_alone(root.path(), &core, now(), || Some(first)),
                looks: vec![look(now() - 3600, &merges[1])],
                ..Sources::default()
            };
            let (main, beside) = merges_of(&core, now(), &[IN_CORE]).expect("a main that reads");
            let harnesss = Sources {
                main,
                beside,
                looks: vec![look(first, &merges[0])],
                ..Sources::default()
            };
            (kept(&cores), kept(&harnesss))
        };
        // The first commit and the first merge moved the folder alone.
        assert_eq!(
            counted(now() - 60),
            (1, 2),
            "a merge to the folder alone, since his install first moved, wasn't the \
             harness's side's to count, once"
        );
        assert_eq!(
            counted(now() + 60),
            (3, 0),
            "a merge to the folder alone from before his install first moved, which the \
             harness's side leaves out, was counted by neither side"
        );
        assert_eq!(
            by_install_alone(root.path(), &core, now(), || None),
            BTreeSet::new(),
            "with no move of his install read, a merge was left for it to count"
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
