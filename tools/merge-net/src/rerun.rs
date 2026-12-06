//! A change that passed and must run again because main moved under it
//! gets that run started by `ready` itself, in the asking tree, rather
//! than when its author next reads the answer. From 18:00 to midnight on
//! 14 November, 20 such runs again started a median 1.2 minutes after
//! `ready` asked for them, but a mean 8.9, 9 of them 2.5 to 64 minutes on,
//! while the run itself took a median 13.
//!
//! It runs as a user unit of its own, named for the tree, so it outlives
//! the command that asked, in the asker's own slice, writing its words to
//! a log named for the commit under the net's state folder. Nothing is
//! rebased or pushed: the head already sits on main. It starts only in a
//! tree whose head is the commit asked about, with nothing uncommitted and
//! no other gate going there; a run it started for a head the tree has
//! since left, as when its author rebased by hand, is stopped and started
//! again at the new head; and one that failed at this head is left to its
//! author rather than run again.
//!
//! The run ends its log with how it ended, as `merge-net run-again` says
//! it, so the log's last line is never a note from along the way. On 15
//! November one that passed ended on nix-offload failing to share a kept
//! record, which read as its outcome. Only that ending counts as failed:
//! a run that passed, and main moved under again, runs again.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::train::manager::{Door, Manager};

/// What `ready` does for a change that must run again.
#[derive(Debug, PartialEq, Eq)]
pub enum Rerun {
    /// Nothing goes in its tree: start the run.
    Start,
    /// The run started for an earlier head goes on: stop it, then start.
    Restart,
    /// The run started for this head goes on.
    Runs,
    /// Its own run at this head failed: its author reads why.
    Failed,
    /// Its tree isn't at the head, has changes not committed, or has a
    /// gate of its author's going: the author runs it.
    Leave,
}

/// The tree a change asks to merge from, as `ready` sees it.
#[derive(Debug)]
pub struct Tree<'a> {
    /// The commit `ready` was asked about.
    pub asked: &'a str,
    /// The tree's head now.
    pub head: &'a str,
    /// Whether every tracked file is as committed.
    pub clean: bool,
    /// The commit the run `ready` started here goes at, if one goes.
    pub ours: Option<&'a str>,
    /// Whether another gate goes here, its author's.
    pub theirs: bool,
    /// Whether a run `ready` started at `asked` ended without passing.
    pub failed: bool,
}

/// What to do for the change at `tree.asked`.
#[must_use]
pub fn decide(tree: &Tree) -> Rerun {
    if tree.ours == Some(tree.asked) {
        return Rerun::Runs;
    }
    if tree.theirs || tree.head != tree.asked || !tree.clean {
        return Rerun::Leave;
    }
    if tree.ours.is_some() {
        Rerun::Restart
    } else if tree.failed {
        Rerun::Failed
    } else {
        Rerun::Start
    }
}

/// The user unit a run started for the tree at `folder` goes as: one per
/// tree, so a second ask finds the first.
#[must_use]
pub fn unit(folder: &Path) -> String {
    let name: String = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("merge-net-rerun-{name}.service")
}

/// The words a run that passed ends its log with.
const PASSED: &str = "merge-net: changed-checks passed at ";

/// The words a run that ended without passing ends its log with.
const FAILED: &str = "merge-net: changed-checks ended without passing at ";

/// The log's last line, for the run at `commit` that ended with `code`,
/// none when a signal ended it.
#[must_use]
pub fn ending(commit: &str, code: Option<i32>) -> String {
    match code {
        Some(0) => format!("{PASSED}{commit}"),
        Some(code) => format!("{FAILED}{commit}: it ended {code}"),
        None => format!("{FAILED}{commit}: a signal ended it"),
    }
}

/// Whether the run whose log says `words` ended without passing, by its
/// last line: a log that never says how its run ended, as one stopped to
/// start again, doesn't.
#[must_use]
pub fn failed(words: &str) -> bool {
    words
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .is_some_and(|line| line.starts_with(FAILED))
}

/// The gate a change runs by hand, which the run again and the train's
/// candidate are, asking to wait for its turn on a machine that builds
/// for itself: no session reads this gate's words to take it elsewhere,
/// so nix-offload holds it in line, where a gate run by hand is turned
/// away at once.
pub fn gate() -> Command {
    let mut gate = Command::new("nix-offload");
    gate.args(["there", "--lent-only", "--changed"])
        .env("NIX_OFFLOAD_WAITS_HERE", "1");
    gate
}

/// Run the gate at `commit`, as the unit `ready` started does, and end its
/// words with how it ended.
///
/// # Errors
///
/// When nix-offload can't be started.
pub fn again(commit: &str) -> Result<ExitCode, String> {
    let ended = gate()
        .status()
        .map_err(|error| format!("running nix-offload: {error}"))?;
    println!("{}", ending(commit, ended.code()));
    Ok(if ended.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// What the unit's description says of the commit it runs at.
const AT: &str = "merge-net runs changed-checks again at ";

/// The arguments `systemd-run` is given, after those of the door to the
/// user's manager, to start changed-checks at
/// `commit` in `folder`, in `slice`, its words going to `log`. The agent
/// socket is left out, as a gate run by hand leaves it, so nothing it
/// does asks for a key, and `path` is the asker's own.
#[must_use]
pub fn started(
    [folder, merge_net]: [&Path; 2],
    commit: &str,
    slice: &str,
    log: &Path,
    path: &str,
) -> Vec<String> {
    vec![
        "--quiet".to_owned(),
        "--collect".to_owned(),
        "--no-block".to_owned(),
        format!("--unit={}", unit(folder)),
        format!("--description={AT}{commit}"),
        format!("--slice={slice}"),
        format!("--working-directory={}", folder.display()),
        format!("--setenv=PATH={path}"),
        "--property=UnsetEnvironment=SSH_AUTH_SOCK".to_owned(),
        format!("--property=StandardOutput=truncate:{}", log.display()),
        "--property=StandardError=inherit".to_owned(),
        merge_net.display().to_string(),
        "run-again".to_owned(),
        commit.to_owned(),
    ]
}

/// The commit a unit described as `description` runs at.
#[must_use]
pub fn running_at(description: &str) -> Option<&str> {
    description.strip_prefix(AT).map(str::trim)
}

/// The slice a process in `cgroup`, as `/proc/self/cgroup` gives it, runs
/// in under the user manager, so the run started for it goes beside it.
#[must_use]
pub fn slice_of(cgroup: &str) -> Option<&str> {
    cgroup
        .lines()
        .find_map(|line| line.strip_prefix("0::"))?
        .split('/')
        .rfind(|part| {
            Path::new(part)
                .extension()
                .is_some_and(|kind| kind == "slice")
                && !part.starts_with("user")
        })
}

/// Where the run at `commit` writes its words.
#[must_use]
pub fn log(root: &Path, commit: &str) -> PathBuf {
    root.join("reruns").join(format!("{commit}.log"))
}

/// What `ready` tells the asker, having done `done` for the change at
/// `commit`, with its run's words in `log`.
#[must_use]
pub fn said(done: &Rerun, commit: &str, log: &Path) -> Option<String> {
    let short = crate::state::short(commit);
    let log = log.display();
    match done {
        Rerun::Start | Rerun::Restart => Some(format!(
            "merge-net started changed-checks at {short} in this tree itself, its words \
             going to {log}, so start no other run here and change nothing in this tree \
             until it ends; it still runs, about 13 minutes, and merging again once it \
             has passed needs nothing more"
        )),
        Rerun::Runs => Some(format!(
            "merge-net's own run of changed-checks at {short} still runs, its words going \
             to {log}; merge again once it ends"
        )),
        Rerun::Failed => Some(format!(
            "merge-net's own run of changed-checks at {short} ended without passing; its \
             words are in {log}: fix what it says, commit, and run changed-checks yourself"
        )),
        Rerun::Leave => None,
    }
}

/// Start, or find, the run again for the change at `commit`, asked in the
/// tree at `folder`, and say what was done; nothing when it's left to the
/// author.
#[must_use]
pub fn offer(folder: &Path, commit: &str, gates: &[crate::turn::Gate]) -> Option<String> {
    let root = crate::state::State::from_env().root;
    let log = log(&root, commit);
    let unit = unit(folder);
    // The door to the user's manager that answers, the machine's where
    // the asker's own bus is fenced off, is the one a run goes through.
    let manager = Manager::of_the_user();
    let reached = manager.reached(&["show", &unit, "--property=Description,ActiveState,MainPID"]);
    let (door, shown) = reached
        .as_ref()
        .map_or((None, ""), |(door, shown)| (Some(door), shown.as_str()));
    let field = |name: &str| {
        shown
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
    };
    let active =
        field("ActiveState") == Some("active") || field("ActiveState") == Some("activating");
    let ours = field("Description").and_then(running_at).filter(|_| active);
    let main_pid: u32 = field("MainPID")
        .and_then(|pid| pid.parse().ok())
        .unwrap_or(0);
    let head = git_in(folder, &["rev-parse", "HEAD"])?;
    let dirty = git_in(folder, &["status", "--porcelain", "--untracked-files=no"])?;
    let theirs = gates
        .iter()
        .any(|gate| gate.folder == folder && gate.pid != main_pid && crate::turn::alive(gate));
    let tree = Tree {
        asked: commit,
        head: head.trim(),
        clean: dirty.trim().is_empty(),
        ours,
        theirs,
        failed: ours.is_none() && std::fs::read_to_string(&log).is_ok_and(|words| failed(&words)),
    };
    let done = decide(&tree);
    let run = Run {
        root: &root,
        folder,
        commit,
        log: &log,
    };
    if !begun(&manager, door, &done, &run) {
        // The asker is told only to run the change itself, so why no
        // run was started for it is said beside that.
        if let Err(refused) = &reached {
            eprintln!(
                "merge-net: the user's manager answered through no door, so no run again is \
                 started here: {refused}"
            );
        }
        return None;
    }
    said(&done, commit, &log)
}

/// A run again as `ready` starts one: at `commit` in the tree at
/// `folder`, its words going to `log`, for an asker whose state folder
/// is `root`.
struct Run<'a> {
    root: &'a Path,
    folder: &'a Path,
    commit: &'a str,
    log: &'a Path,
}

/// Whether what `done` asks of the user's manager for `run` was done,
/// through `door`, the one that answered the ask about its unit: a run
/// started again is stopped and started through that same door, and
/// where no door answered none can be started. What asks nothing of
/// the manager is done already.
fn begun(manager: &Manager, door: Option<&Door>, done: &Rerun, run: &Run) -> bool {
    match done {
        Rerun::Restart => door.is_some_and(|door| {
            manager.asked(door, &["stop", &unit(run.folder)]);
            start(manager, door, run)
        }),
        Rerun::Start => door.is_some_and(|door| start(manager, door, run)),
        _ => true,
    }
}

/// Start `run` through `door`: whether systemd took it.
fn start(manager: &Manager, door: &Door, run: &Run) -> bool {
    let Run {
        root,
        folder,
        commit,
        log,
    } = *run;
    let Some(parent) = log.parent() else {
        return false;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return false;
    }
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let slice = slice_of(&cgroup).unwrap_or("app.slice");
    let path = std::env::var("PATH").unwrap_or_default();
    // The merge-net that asked, rather than whichever comes first on the
    // asker's path.
    let Ok(merge_net) = std::env::current_exe() else {
        return false;
    };
    let words = started([folder, &merge_net], commit, slice, log, &path);
    manager.started(door, root, &words)
}

/// What git says in `folder`, or nothing when it fails.
fn git_in(folder: &Path, arguments: &[&str]) -> Option<String> {
    let ran = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(arguments)
        .output()
        .ok()?;
    ran.status
        .success()
        .then(|| String::from_utf8_lossy(&ran.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree<'a>(asked: &'a str, head: &'a str) -> Tree<'a> {
        Tree {
            asked,
            head,
            clean: true,
            ours: None,
            theirs: false,
            failed: false,
        }
    }

    #[test]
    fn a_clean_tree_at_the_head_with_nothing_going_starts_its_run() {
        assert_eq!(
            decide(&tree("c1", "c1")),
            Rerun::Start,
            "a change asked to run again had to start the run itself"
        );
    }

    #[test]
    fn a_run_left_behind_by_an_author_rebasing_by_hand_is_started_again_at_the_new_head() {
        // The author rebased by hand while the run ready started at c1
        // went on, and asks again at c2: c1's run builds what no merge
        // will use.
        let mut moved = tree("c2", "c2");
        moved.ours = Some("c1");
        assert_eq!(
            decide(&moved),
            Rerun::Restart,
            "the run for the head the author left went on beside the new one"
        );
        moved.clean = false;
        assert_eq!(
            decide(&moved),
            Rerun::Leave,
            "a run was started in a tree its author was still changing"
        );
    }

    #[test]
    fn its_own_run_going_at_the_head_is_waited_on() {
        let mut going = tree("c1", "c1");
        going.ours = Some("c1");
        assert_eq!(
            decide(&going),
            Rerun::Runs,
            "a second run was started beside one going at the same head"
        );
    }

    #[test]
    fn the_author_runs_it_where_the_tree_isnt_ready_or_is_theirs() {
        assert_eq!(
            decide(&tree("c1", "c2")),
            Rerun::Leave,
            "a run started in a tree whose head isn't the one asked about"
        );
        let mut dirty = tree("c1", "c1");
        dirty.clean = false;
        assert_eq!(
            decide(&dirty),
            Rerun::Leave,
            "a run started over changes not committed"
        );
        let mut busy = tree("c1", "c1");
        busy.theirs = true;
        assert_eq!(
            decide(&busy),
            Rerun::Leave,
            "a run started beside its author's own gate"
        );
    }

    #[test]
    fn a_run_that_failed_at_the_head_is_not_started_again() {
        let mut ended = tree("c1", "c1");
        ended.failed = true;
        assert_eq!(
            decide(&ended),
            Rerun::Failed,
            "a run that failed was started again at the same head"
        );
    }

    #[test]
    fn the_run_goes_as_one_unit_per_tree_beside_its_asker() {
        let folder = Path::new("/trees/worktree-x.y");
        let log = Path::new("/state/reruns/c1.log");
        let merge_net = Path::new("/bin/merge-net");
        let arguments = started([folder, merge_net], "c1", "agents-pi.slice", log, "/bin");
        for wanted in [
            "--unit=merge-net-rerun-worktree-x-y.service",
            "--slice=agents-pi.slice",
            "--working-directory=/trees/worktree-x.y",
            "--property=UnsetEnvironment=SSH_AUTH_SOCK",
            "--property=StandardOutput=truncate:/state/reruns/c1.log",
        ] {
            assert!(
                arguments.iter().any(|argument| argument == wanted),
                "the run wasn't started with {wanted}: {arguments:?}"
            );
        }
        assert_eq!(
            arguments[arguments.len() - 3..],
            ["/bin/merge-net", "run-again", "c1"],
            "the run wasn't started as the merge-net that asked, to say how it ended"
        );
        let described = arguments
            .iter()
            .find_map(|argument| argument.strip_prefix("--description="))
            .and_then(running_at);
        assert_eq!(
            described,
            Some("c1"),
            "the unit didn't say the commit it runs at"
        );
    }

    #[test]
    fn only_a_log_ending_without_a_pass_reads_as_failed() {
        let along = "changed  vm-boots\nnix-offload: lent didn't take c1's kept json: it ended 255";
        assert!(
            !failed(&format!("{along}\n{}\n", ending("c1", Some(0)))),
            "a run that passed read as failed, so a second move under it wasn't run again"
        );
        assert!(
            failed(&format!("{along}\n{}\n", ending("c1", Some(1)))),
            "a run that ended 1 didn't read as failed"
        );
        assert!(
            failed(&ending("c1", None)),
            "a run ended by a signal didn't read as failed"
        );
        assert!(
            !failed(along),
            "a log that never said how its run ended, as a stopped one, read as failed"
        );
    }

    #[test]
    fn the_run_again_is_the_gate_a_change_runs_by_hand() {
        let gate = gate();
        let words: Vec<String> = std::iter::once(gate.get_program())
            .chain(gate.get_args())
            .map(|word| word.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            words,
            ["nix-offload", "there", "--lent-only", "--changed"],
            "the run again wasn't the gate a change runs by hand"
        );
        // #8091's second round, F38 and F57: nix-offload read who waits
        // for a turn from `--lent-only`, which a fenced session's gate
        // carries too. The train's gate and this one ask by a mark of
        // their own, since no session reads their words to move them.
        let asks: Vec<(String, Option<String>)> = gate
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|value| value.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert_eq!(
            asks,
            [("NIX_OFFLOAD_WAITS_HERE".to_owned(), Some("1".to_owned()))],
            "the gate didn't ask to wait for its turn where it runs, and for that alone"
        );
    }

    #[test]
    fn a_run_says_how_it_ended_last() {
        assert_eq!(
            ending("c1", Some(0)),
            "merge-net: changed-checks passed at c1",
            "a passed run didn't say so"
        );
        assert_eq!(
            ending("c1", Some(2)),
            "merge-net: changed-checks ended without passing at c1: it ended 2",
            "a failed run didn't say how it ended"
        );
    }

    #[test]
    fn the_run_goes_in_the_askers_own_slice() {
        let cgroup = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice/\
                      agents-pi.slice/pi-host.service\n";
        assert_eq!(
            slice_of(cgroup),
            Some("agents-pi.slice"),
            "the run wasn't put in the slice its asker runs in"
        );
    }

    // A run started again is stopped and then started through the door
    // that answered the ask about its unit, told its asker's state
    // folder, where its log is kept; one no door answered for can't be
    // started, and a run that goes asks nothing more of the manager.
    #[test]
    fn a_run_again_is_stopped_and_started_through_the_door_that_answered() {
        use crate::train::manager::stand_ins::{StandIns, nothing};
        let root = std::env::temp_dir().join(format!("merge-net-rerun-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let log = log(&root, "c1");
        let run = Run {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            log: &log,
        };
        let stand_ins = StandIns::new("rerun", "machine");
        let door = Door::Machine("1001".to_owned());
        let begun_for = |door: Option<&Door>, done: &Rerun| {
            stand_ins.with(nothing, |manager| begun(manager, door, done, &run))
        };
        assert!(
            !begun_for(None, &Rerun::Start) && !begun_for(None, &Rerun::Restart),
            "a run was said to be started through no door"
        );
        assert!(
            begun_for(Some(&door), &Rerun::Runs) && begun_for(None, &Rerun::Leave),
            "what asks nothing of the manager wasn't done already"
        );
        assert_eq!(
            stand_ins.order(),
            Vec::<String>::new(),
            "the manager was asked or a unit started where nothing was to be"
        );
        assert!(
            begun_for(Some(&door), &Rerun::Restart),
            "a run systemd took wasn't said to be started again"
        );
        assert_eq!(
            stand_ins.order(),
            [
                "--user --machine=1001@.host stop merge-net-rerun-a-tree.service",
                "systemd-run"
            ],
            "the run wasn't stopped and then started, each through the door that answered"
        );
        let heard = &stand_ins.heard()[0];
        assert_eq!(
            heard[..3],
            [
                "--user".to_owned(),
                "--machine=1001@.host".to_owned(),
                format!("--setenv=MERGE_NET_STATE={}", root.display()),
            ],
            "the run wasn't started through that door, told its asker's state folder"
        );
        assert!(
            heard.contains(&"--unit=merge-net-rerun-a-tree.service".to_owned())
                && heard.ends_with(&["run-again".to_owned(), "c1".to_owned()]),
            "what was started wasn't the tree's run again at its commit: {heard:?}"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
