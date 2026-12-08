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
//! Its log gains no line for ten minutes or more while its checks are
//! evaluated, and a fenced shell sees neither its processes nor its
//! unit by the plain door: on 7 December a writer took one for gone,
//! started a run by hand at a newer head, and the two shared the tree
//! and the machine for a quarter hour. So the line that says a run
//! goes says the log is quiet meanwhile and gives the command that
//! stops it, through the door that answered, and a run asked for by
//! hand stops the one `ready` started in its tree at another head.
//!
//! The run ends its log with how it ended, as `merge-net run-again` says
//! it, so the log's last line is never a note from along the way. On 15
//! November one that passed ended on nix-offload failing to share a kept
//! record, which read as its outcome. Only that ending counts as failed:
//! a run that passed, and main moved under again, runs again.
//!
//! Long because its cases sit beside it: they run what `ready` does
//! with the user's manager against stand-ins, through functions kept
//! to this file, and its folder holds as many entries as one may, so
//! a file of their own has nowhere to go.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::manager::{Door, Failed, Manager};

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
    last_line(words).is_some_and(|line| line.starts_with(FAILED))
}

/// Whether the run whose log says `words` passed, by its last line.
#[must_use]
pub fn passed(words: &str) -> bool {
    last_line(words).is_some_and(|line| line.starts_with(PASSED))
}

/// The last line of `words` that says anything.
fn last_line(words: &str) -> Option<&str> {
    words.lines().map(str::trim).rfind(|line| !line.is_empty())
}

/// The gate a change runs by hand, which the run again is, asking to
/// wait for its turn on a machine that builds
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
    let here = std::env::current_dir().ok();
    again_with(here.as_deref(), commit, &Manager::of_the_user(), gate())
}

/// As `again`, asked in the folder `here`, where it could be named, of
/// the manager `manager` reaches, with `gate` to run.
fn again_with(
    here: Option<&Path>,
    commit: &str,
    manager: &Manager,
    mut gate: Command,
) -> Result<ExitCode, String> {
    for said in here.map_or(Vec::new(), |here| stop_older(here, commit, manager)) {
        eprintln!("merge-net: {said}");
    }
    let ended = gate
        .status()
        .map_err(|error| format!("running nix-offload: {error}"))?;
    println!("{}", ending(commit, ended.code()));
    Ok(if ended.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// What the manager is asked to show of a unit a run by hand may
/// stop: where it runs too, since a unit is named after the last part
/// of its tree's folder alone, which another tree may share.
const SHOWN_WITH_TREE: &str = "--property=Description,ActiveState,WorkingDirectory";

/// Stops the run `ready` started in the tree at `folder` where it goes
/// at another commit than `commit`, for a run asked for there by hand:
/// the tree has left that head, and the two would share the tree and
/// the machine. What it says of that is given back. The unit's own run
/// asks at its own commit and stops nothing, however either is named,
/// a unit of another tree of the same name is left alone, and so is
/// one no door reaches. A manager that gave no answer is said, since
/// it answers slowest while a run builds.
fn stop_older(folder: &Path, commit: &str, manager: &Manager) -> Vec<String> {
    let unit = unit(folder);
    let (door, shown) = match manager.reached(&["show", &unit, SHOWN_WITH_TREE]) {
        Ok(reached) => reached,
        Err(Failed::Silent(said)) => {
            return vec![format!(
                "{}, so whether a run merge-net started goes in this tree, as {unit}, isn't \
                 known ({said}): this run goes on, beside that one if it does",
                crate::manager::UNHEARD
            )];
        }
        // No door reached a manager, so none started a run here.
        Err(Failed::Refused(_)) => return Vec::new(),
    };
    let here = format!("WorkingDirectory={}", folder.display());
    let in_this_tree = shown.lines().any(|line| line == here);
    let same = |older: &str| {
        let read = |name: &str| resolved(folder, name);
        older == commit || read(older).is_some_and(|older| Some(older) == read(commit))
    };
    let Some(older) = going_at(&shown).filter(|older| in_this_tree && !same(older)) else {
        return Vec::new();
    };
    let mut said = vec![format!(
        "the run merge-net started in this tree at {} still goes, as {unit}, and the tree \
         has left that head: it is stopped",
        crate::state::short(older)
    )];
    if let Err(why) = manager.stopped(&door, &unit) {
        said.push(format!("the stop of {unit} didn't end well: {why}"));
    }
    said
}

/// The commit git reads `name` as in `folder`: none where it reads it
/// as none, or the folder is no tree.
fn resolved(folder: &Path, name: &str) -> Option<String> {
    let commit = format!("{name}^{{commit}}");
    git_in(folder, &["rev-parse", "--verify", "--quiet", &commit])
        .map(|said| said.trim().to_owned())
}

/// The commit the unit the manager `shown` goes at: none where it
/// doesn't go, or isn't a run again.
fn going_at(shown: &str) -> Option<&str> {
    let field = |name: &str| {
        let said = shown.lines().find_map(|line| line.strip_prefix(name));
        said.and_then(|said| said.strip_prefix('='))
    };
    let active = matches!(field("ActiveState"), Some("active" | "activating"));
    field("Description").and_then(running_at).filter(|_| active)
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
/// `commit`, with its run's words in `log`, `stop` being the command
/// that stops the run. A run started ends only what main's moves left
/// stale, so its line promises nothing of what else may stand before
/// the merge, which `ready` says beside it.
#[must_use]
pub fn said(done: &Rerun, commit: &str, log: &Path, stop: &str) -> Option<String> {
    let short = crate::state::short(commit);
    let log = log.display();
    // A quiet log reads as a run that died, and a fenced shell can't
    // see that it didn't.
    let stops = match stop {
        "" => String::new(),
        stop => format!(
            ", and `{stop}` stops it, leaving its log, which a run of your own in this tree \
             needs done first"
        ),
    };
    let quiet = format!(
        "its log gains no line for ten minutes or more while its checks are evaluated, so \
         a quiet log is no sign that it stopped{stops}"
    );
    match done {
        Rerun::Start | Rerun::Restart => Some(format!(
            "merge-net started changed-checks at {short} in this tree itself, its words \
             going to {log}, so start no other run here and change nothing in this tree \
             until it ends; it still runs, a quarter hour or more; {quiet}: merge again \
             from this folder, where the ask waits for the run to end, or from any tree \
             once it has passed"
        )),
        Rerun::Runs => Some(format!(
            "merge-net's own run of changed-checks at {short} still runs, its words going \
             to {log}; {quiet}; merge again once it ends"
        )),
        Rerun::Failed => Some(format!(
            "merge-net's own run of changed-checks at {short} ended without passing; its \
             words are in {log}: fix what it says, commit, and run changed-checks yourself"
        )),
        Rerun::Leave => None,
    }
}

/// What `offer` did for a change.
#[derive(Debug, PartialEq, Eq)]
pub struct Offered {
    /// What the asker is told; nothing when the run is left to its
    /// author.
    pub said: Option<String>,
    /// Whether this ask sent the change to run again: a run was started
    /// for it, a start was sent that got no answer and may be taken
    /// yet, or it was left to its author to run. A run found going, or
    /// one that failed, was counted by the ask that started it, and a
    /// manager silent at the first ask was sent no start.
    pub sent: bool,
}

/// Start, or find, the run again for the change at `commit`, asked in the
/// tree at `folder`, and say what was done.
#[must_use]
pub fn offer(folder: &Path, commit: &str, gates: &[crate::going::Gate]) -> Offered {
    let root = crate::state::State::from_env().root;
    let read = git_in(folder, &["rev-parse", "HEAD"]).zip(git_in(
        folder,
        &["status", "--porcelain", "--untracked-files=no"],
    ));
    let Some((head, dirty)) = read else {
        return Offered {
            said: None,
            sent: true,
        };
    };
    let asked = Asked {
        root: &root,
        folder,
        commit,
        gates,
        head: head.trim(),
        clean: dirty.trim().is_empty(),
    };
    offer_with(&asked, &Manager::of_the_user())
}

/// Whether a full run speaks for the head at `commit`: a run `ready`
/// started itself there, from any tree, that goes on or didn't pass; a
/// gate that goes in the tree asked from, which its writer started at
/// its head; or one that can't be asked after. A full run at a head
/// says more than what an earlier pass named, so nothing narrower is
/// weighed over it (`ready/overlap.rs`).
///
/// The tree is the folder asked from, given whole as `offer` is given
/// it, since the unit is named after the folder's last part. A run
/// started from another tree goes as that tree's unit, and `ready`'s
/// own words send its writer to another tree while it goes, so the
/// commit's log is read whatever the unit says: it has no ending while
/// its run goes. One stopped has none either, and speaks until a run
/// at the commit passes, which a head on main is then sent to start.
#[must_use]
pub fn speaks(commit: &str) -> bool {
    let root = crate::state::State::from_env().root;
    let gates = crate::going::folder()
        .map(|folder| crate::going::gates(&folder))
        .unwrap_or_default();
    match std::env::current_dir() {
        Ok(here) => speaks_with(&root, &here, commit, &gates, &Manager::of_the_user()),
        // A folder that can't be named may hold a run going.
        Err(_) => true,
    }
}

/// As `speaks`, of the tree at `folder`, the `gates` that go and the
/// manager `manager` reaches, for an asker whose state folder is `root`.
fn speaks_with(
    root: &Path,
    folder: &Path,
    commit: &str,
    gates: &[crate::going::Gate],
    manager: &Manager,
) -> bool {
    // A folder that ends in no name, as `.` does, names no tree's unit,
    // and a run that goes in it would be asked after as no run goes.
    if folder.file_name().is_none() {
        return true;
    }
    // `ready` sends a head to take main in and gate it: asked again
    // while that gate goes, the head would be weighed over it.
    if gated(folder, gates) {
        return true;
    }
    let shown = match manager.reached(&["show", &unit(folder), SHOWN]) {
        Ok((_, shown)) => shown,
        Err(Failed::Silent(_)) => return true,
        // No door reached a manager, so none started a run here.
        Err(Failed::Refused(_)) => String::new(),
    };
    if going_at(&shown) == Some(commit) {
        return true;
    }
    // One that goes at another commit says nothing of the run at this.
    // A log that isn't there is of no run started here, so none speaks.
    // One that is there and can't be read is of a run nothing is known
    // of, which speaks as one going does: read as no run, the head
    // was weighed over a run that may have failed (council 000067).
    // It is named with its way out, since one that stays unreadable
    // speaks at every ask and no other line says why (000070).
    match kept(root, commit) {
        Ok(words) => !passed(&words),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => false,
        Err(why) => {
            eprintln!("merge-net: {}", unreadable(&log(root, commit), &why));
            true
        }
    }
}

/// What an asker is told of a run's log at `log` that is there and
/// couldn't be read, for `why`.
fn unreadable(log: &Path, why: &std::io::Error) -> String {
    format!(
        "the log of the run started at this head, {}, is there and can't be read ({why}), \
         so nothing is known of how that run ended and nothing is weighed over it: where \
         asking again says the same, remove that file, and the head is weighed as one no \
         run was started at",
        log.display()
    )
}

/// The words of the run started at `commit`, or none where none was
/// started from here. They are read by the byte, since what a check
/// says goes into them: read as text, one byte of it that is no UTF-8
/// made the log read as no run, which neither spoke for the head nor
/// was waited for while it went (council 000060, F26).
///
/// Only `offer` reads them so, to tell a run that failed: a log it
/// can't read is of no run known to have failed, so it starts one.
/// Whether that run can write such a log wasn't tried: `speaks`
/// names the file to whoever asked.
fn words(root: &Path, commit: &str) -> Option<String> {
    kept(root, commit).ok()
}

/// What the log of the run started at `commit` holds, read by the
/// byte, or why it couldn't be read.
fn kept(root: &Path, commit: &str) -> std::io::Result<String> {
    let bytes = std::fs::read(log(root, commit))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Whether one of the `gates` goes in the tree at `folder`.
fn gated(folder: &Path, gates: &[crate::going::Gate]) -> bool {
    let here = |gate: &crate::going::Gate| gate.folder == folder && crate::going::alive(gate);
    gates.iter().any(here)
}

/// Whether the run `ready` started at a commit is seen going in the
/// tree asked from, where `ready` can wait for it to end
/// (`ready/turn.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// It goes there.
    Going,
    /// None was started from here, or the one that was has ended and
    /// its log says how.
    Over,
    /// One was started and its log has no ending, yet none is seen
    /// going there: it was stopped, or goes from another tree.
    Gone,
    /// The manager that would say gave no answer, no door to it took
    /// the ask, or the run's log is there and couldn't be read:
    /// nothing is known of the run.
    Unasked,
}

/// Whether the run `ready` started at `commit` is seen going in the
/// tree asked from.
///
/// Less than `speaks` says. A gate, a run started from another tree,
/// one stopped with no ending in its log and a folder that ends in no
/// name each speak for the head, and none is seen going: a gate names
/// no head, so waiting for one would hold every ask made from its
/// tree, whatever head it was made of (council 000057, F2), and
/// nothing here says when the others end.
///
/// Every ask of `ready` begins here, so the manager is asked only of
/// a commit whose log is there and has no ending: a commit `ready`
/// started no run at has no log, and one whose run ended says how.
///
/// The tree is the folder at `folder`, which a wait names once as it
/// begins: named afresh at each look, a tree moved or removed while
/// an ask waited read as a run that stopped (council 000063, F59).
#[must_use]
pub fn goes(folder: &Path, commit: &str) -> Seen {
    let root = crate::state::State::from_env().root;
    goes_with(&root, folder, commit, &Manager::of_the_user())
}

/// As `goes`, of the tree at `folder` and the manager `manager`
/// reaches, for an asker whose state folder is `root`.
fn goes_with(root: &Path, folder: &Path, commit: &str, manager: &Manager) -> Seen {
    if folder.file_name().is_none() {
        return Seen::Gone;
    }
    // What the log says of its run, with no manager's word of one
    // going. A log that isn't there is of a commit no run was started
    // at from here. One that is there and can't be read says nothing:
    // read as the run's end, one look that failed ended a wait with
    // no ending seen (council 000063, F58).
    let unseen = || match kept(root, commit) {
        Ok(words) if passed(&words) || failed(&words) => Seen::Over,
        Ok(_) => Seen::Gone,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Seen::Over,
        Err(_) => Seen::Unasked,
    };
    let first = unseen();
    if first != Seen::Gone {
        return first;
    }
    match manager.reached(&["show", &unit(folder), SHOWN]) {
        Ok((_, shown)) if going_at(&shown) == Some(commit) => Seen::Going,
        // A run that ended between the two reads has said how by now,
        // so the log is read again: told by the first read, a run
        // that had just passed was said to have stopped.
        Ok(_) => unseen(),
        // Council 000060, F27: a door that refuses one look says no
        // more of the run's end than a manager that gives no answer.
        Err(Failed::Silent(_) | Failed::Refused(_)) => Seen::Unasked,
    }
}

/// What `offer` is asked: the change at `commit` in the tree at
/// `folder`, whose head is `head` and which is `clean` where nothing
/// in it is uncommitted, beside the `gates` that go, by an asker whose
/// state folder is `root`.
struct Asked<'a> {
    root: &'a Path,
    folder: &'a Path,
    commit: &'a str,
    gates: &'a [crate::going::Gate],
    head: &'a str,
    clean: bool,
}

/// As `offer`, of the manager `manager` reaches.
fn offer_with(asked: &Asked, manager: &Manager) -> Offered {
    let Asked {
        root,
        folder,
        commit,
        gates,
        head,
        clean,
    } = *asked;
    let log = log(root, commit);
    let unit = unit(folder);
    // The door to the user's manager that answers, the machine's where
    // the asker's own bus is fenced off, is the one a run goes through.
    let reached = manager.reached(&["show", &unit, SHOWN]);
    // A manager stopped at its bound said nothing of this tree's unit,
    // and it answers slowest while a run builds: read as no run of
    // merge-net's own, the asker was told to run the change itself
    // beside one that may well go. A door that refused is another
    // matter, as an asker no door reaches has always run its own.
    if let Err(Failed::Silent(said)) = &reached {
        return Offered {
            said: Some(unheard(&unit, said)),
            sent: false,
        };
    }
    let (door, shown) = reached
        .as_ref()
        .map_or((None, ""), |(door, shown)| (Some(door), shown.as_str()));
    let field = |name: &str| {
        shown
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
    };
    let ours = going_at(shown);
    let main_pid: u32 = field("MainPID")
        .and_then(|pid| pid.parse().ok())
        .unwrap_or(0);
    let theirs = gates
        .iter()
        .any(|gate| gate.folder == folder && gate.pid != main_pid && crate::going::alive(gate));
    let tree = Tree {
        asked: commit,
        head,
        clean,
        ours,
        theirs,
        // Read by the byte, as every reader of the log reads it: read
        // as text, a failed run whose words held one byte that is no
        // UTF-8 was started again at every ask (council 000063, F54).
        failed: ours.is_none() && words(root, commit).is_some_and(|words| failed(&words)),
    };
    let done = decide(&tree);
    let run = Run {
        root,
        folder,
        commit,
        log: &log,
    };
    let begun = match (&reached, door) {
        (_, Some(door)) => begun(manager, door, &done, &run),
        (Err(refused), _) if matches!(done, Rerun::Start | Rerun::Restart) => {
            Err(Failed::Refused(format!(
                "the user's manager answered through no door, so no run again is started \
                 here: {refused}"
            )))
        }
        _ => Ok(()),
    };
    match begun {
        Ok(()) => Offered {
            said: said(
                &done,
                commit,
                &log,
                &door.map_or(String::new(), |door| door.stop_of(&unit)),
            ),
            sent: matches!(done, Rerun::Start | Rerun::Restart | Rerun::Leave),
        },
        Err(Failed::Refused(why)) => {
            // The asker is told only to run the change itself, so why
            // no run was started for it is said beside that.
            eprintln!("merge-net: {why}");
            Offered {
                said: None,
                sent: true,
            }
        }
        // A start stopped at its bound may be taken yet, and the ask
        // that then finds its run going keeps no line.
        Err(Failed::Silent(said)) => Offered {
            said: Some(unheard(&unit, &said)),
            sent: true,
        },
    }
}

/// What `ready` tells an asker whose manager gave no answer of the
/// run again's unit `unit`, `said` saying what kept it unheard: a run
/// of merge-net's own may go in this tree, or a start may yet be
/// taken, so the asker starts none beside it and asks again.
fn unheard(unit: &str, said: &str) -> String {
    format!(
        "{}, so whether merge-net's own run of changed-checks goes in this tree, as {unit}, \
         isn't known ({said}): start no run here and change nothing in this tree; ask \
         merge-net ready again",
        crate::manager::UNHEARD
    )
}

/// What the user's manager is asked to show of a run again's unit.
const SHOWN: &str = "--property=Description,ActiveState,MainPID";

/// A run again as `ready` starts one: at `commit` in the tree at
/// `folder`, its words going to `log`, for an asker whose state folder
/// is `root`.
struct Run<'a> {
    root: &'a Path,
    folder: &'a Path,
    commit: &'a str,
    log: &'a Path,
}

/// Do what `done` asks of the user's manager for `run`, through `door`,
/// the one that answered the ask about its unit: a run started again
/// is stopped and started through that same door. What asks nothing of
/// the manager is done already.
///
/// A start the manager refuses is asked about once. A unit of that
/// name still there is why systemd refuses one: where it has gone by
/// then the start is tried once more, and where it is the run asked
/// for, a start that was cut off at its bound having been taken after
/// all, the run has begun.
///
/// # Errors
///
/// Why no run was started, for the asker to read: refused, where the
/// manager took no start, and silent, where a start or the ask after
/// it got no answer, so a run may come up all the same.
fn begun(manager: &Manager, door: &Door, done: &Rerun, run: &Run) -> Result<(), Failed> {
    let unit = unit(run.folder);
    match done {
        Rerun::Restart => {
            // A stop that failed is said, and the start tried all the
            // same, as the unit may be gone whatever its stop said.
            if let Err(why) = manager.stopped(door, &unit) {
                eprintln!("merge-net: the stop of {unit} didn't end well: {why}");
            }
        }
        Rerun::Start => {}
        _ => return Ok(()),
    }
    let Err(first) = start(manager, door, run) else {
        return Ok(());
    };
    let Some(shown) = manager.asked(door, &["show", &unit, SHOWN]) else {
        return Err(Failed::Silent(format!(
            "the ask after a start that didn't end well gave no answer ({first})"
        )));
    };
    let field = |name: &str| {
        shown
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
    };
    let state = field("ActiveState").unwrap_or("unknown");
    let second = match state {
        "active" | "activating"
            if field("Description").and_then(running_at) == Some(run.commit) =>
        {
            return Ok(());
        }
        "inactive" | "failed" => match start(manager, door, run) {
            Ok(()) => return Ok(()),
            Err(second) => Some(second),
        },
        _ => None,
    };
    // A start stopped at its bound was refused nothing, and the
    // manager may take it yet: the asker isn't told to run the change
    // itself beside a unit that may come up.
    let silent = [Some(first), second]
        .into_iter()
        .flatten()
        .find(|start| matches!(start, Failed::Silent(_)));
    Err(silent.map_or_else(
        || {
            Failed::Refused(format!(
                "the user's manager took no start of {unit}, which reads {} after it, so no \
                 run again is started here",
                crate::manager::said_on(state)
            ))
        },
        |silent| Failed::Silent(format!("its start may yet be taken, as {silent}")),
    ))
}

/// Start `run` through `door`.
///
/// # Errors
///
/// Where systemd didn't take it, or it couldn't be asked to.
fn start(manager: &Manager, door: &Door, run: &Run) -> Result<(), Failed> {
    let Run {
        root,
        folder,
        commit,
        log,
    } = *run;
    let made = log.parent().map(std::fs::create_dir_all);
    if !matches!(made, Some(Ok(()))) {
        return Err(Failed::Refused(
            "its log's folder couldn't be made".to_owned(),
        ));
    }
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let slice = slice_of(&cgroup).unwrap_or("app.slice");
    let path = std::env::var("PATH").unwrap_or_default();
    // The merge-net that asked, rather than whichever comes first on the
    // asker's path.
    let Ok(merge_net) = std::env::current_exe() else {
        return Err(Failed::Refused(
            "no merge-net was found to run it".to_owned(),
        ));
    };
    let words = started([folder, &merge_net], commit, slice, log, &path);
    manager.started(door, root, &words)
}

/// What git says in `folder`, or nothing when it fails.
fn git_in(folder: &Path, arguments: &[&str]) -> Option<String> {
    let ran = crate::gits::git()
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
        // carries too. This gate asks by a mark of its own, since no
        // session reads its words to move it.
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

    use crate::manager::stand_ins::{StandIns, nothing};

    /// A state folder of `name`'s own, empty.
    fn state(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("merge-net-rerun-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    /// The ask whether a run again's unit goes, as the stand-ins keep
    /// one made through the machine's door.
    const ASKED: &str = "--user --machine=1001@.host show merge-net-rerun-a-tree.service \
                         --property=Description,ActiveState,MainPID";

    // A run started again is stopped and then started through the door
    // that answered the ask about its unit, told its asker's state
    // folder, where its log is kept, and a run that goes asks nothing
    // more of the manager. A first run is started through that door
    // too, with nothing stopped.
    #[test]
    fn a_run_again_is_stopped_and_started_through_the_door_that_answered() {
        let root = state("begun");
        let log = log(&root, "c1");
        let run = Run {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            log: &log,
        };
        let stand_ins = StandIns::new("rerun", "machine");
        let door = Door::Machine("1001".to_owned());
        let begun_for =
            |done: &Rerun| stand_ins.with(nothing, |manager| begun(manager, &door, done, &run));
        assert_eq!(
            (begun_for(&Rerun::Runs), begun_for(&Rerun::Leave)),
            (Ok(()), Ok(())),
            "what asks nothing of the manager wasn't done already"
        );
        assert_eq!(
            stand_ins.order(),
            Vec::<String>::new(),
            "the manager was asked or a unit started where nothing was to be"
        );
        assert_eq!(
            begun_for(&Rerun::Start),
            Ok(()),
            "a first run systemd took wasn't said to be started"
        );
        assert_eq!(
            stand_ins.order(),
            ["systemd-run"],
            "a first run wasn't started alone, with nothing stopped"
        );
        assert_eq!(
            begun_for(&Rerun::Restart),
            Ok(()),
            "a run systemd took wasn't said to be started again"
        );
        assert_eq!(
            stand_ins.order()[1..],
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

    /// What `offer_with` says and what its stand-ins kept, asked of the
    /// change at c1 in a clean tree at c1 with no gate going, by a
    /// fenced asker whose manager is set up by `set`.
    fn offered(name: &str, set: impl FnOnce(&StandIns)) -> (Option<String>, StandIns) {
        let root = state(name);
        let asked = Asked {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            gates: &[],
            head: "c1",
            clean: true,
        };
        let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
        set(&stand_ins);
        let said = stand_ins.with(nothing, |manager| offer_with(&asked, manager).said);
        let _ = std::fs::remove_dir_all(&root);
        (said, stand_ins)
    }

    /// Whether `offer_with` counts the change at c1 as sent to run
    /// again, asked in a tree at c1 that is `clean` or not, by a fenced
    /// asker whose manager and state folder `set` prepares.
    fn sent(name: &str, clean: bool, set: impl FnOnce(&StandIns, &Path)) -> bool {
        let root = state(name);
        let asked = Asked {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            gates: &[],
            head: "c1",
            clean,
        };
        let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
        set(&stand_ins, &root);
        let offered = stand_ins.with(nothing, |manager| offer_with(&asked, manager));
        let _ = std::fs::remove_dir_all(&root);
        offered.sent
    }

    // `ready` keeps a line for a change sent to run again, which a day's
    // count reads. It kept one at every ask, whatever was done: while
    // the run it started went on, after that run failed, and where the
    // manager said nothing, so nothing was known to run. A start that
    // got no answer is counted, since it may be taken yet and the ask
    // that finds it going keeps no line; the case of a manager that
    // gave no answer holds that, and that a silent first ask isn't.
    #[test]
    fn a_change_is_sent_again_only_where_its_run_starts_or_is_left_to_its_author() {
        assert!(
            sent("sent-started", true, |_, _| {}),
            "a change whose run was started wasn't counted as sent again"
        );
        assert!(
            sent("sent-left", false, |_, _| {}),
            "a change left to its author to run wasn't counted as sent again"
        );
        assert!(
            sent("sent-refused", true, |stand_ins, _| stand_ins
                .refuses_starts()),
            "a change no start was taken for, left to its author, wasn't counted as sent again"
        );
        let another = format!("Description={AT}c0\nActiveState=active\nMainPID=7\n");
        assert!(
            sent("sent-restarted", true, |stand_ins, _| stand_ins
                .shows(&another)),
            "a change whose run was started over another commit's wasn't counted as sent again"
        );
        let going = format!("Description={AT}c1\nActiveState=active\nMainPID=7\n");
        assert!(
            !sent("sent-going", true, |stand_ins, _| stand_ins.shows(&going)),
            "a change whose run was found going was counted as sent a second time"
        );
        assert!(
            !sent("sent-failed", true, |_, root| {
                let log = log(root, "c1");
                std::fs::create_dir_all(log.parent().unwrap()).unwrap();
                std::fs::write(&log, ending("c1", Some(1))).unwrap();
            }),
            "a change whose own run failed, which nothing runs again, was counted as sent"
        );
        // Council 000063, F54: read as text, a failed run's log that
        // held one byte that is no UTF-8 read as no run that failed.
        assert!(
            !sent("sent-failed-torn", true, |_, root| {
                let log = log(root, "c1");
                std::fs::create_dir_all(log.parent().unwrap()).unwrap();
                let said = b"a check said \xff\n".as_slice();
                let torn = [said, ending("c1", Some(1)).as_bytes()].concat();
                std::fs::write(&log, torn).unwrap();
            }),
            "a run that failed, a byte of its log no UTF-8, was started again"
        );
    }

    #[test]
    fn a_run_ready_started_speaks_for_its_head_while_it_goes_or_once_it_failed() {
        let folder = Path::new("/trees/a-tree");
        let spoke = |name: &str, set: &dyn Fn(&StandIns, &Path)| {
            let root = state(name);
            let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
            set(&stand_ins, &root);
            let spoke = stand_ins.with(nothing, |manager| {
                speaks_with(&root, folder, "c1", &[], manager)
            });
            let _ = std::fs::remove_dir_all(&root);
            let asked = stand_ins.asked();
            let unit = "merge-net-rerun-a-tree.service";
            assert!(
                !asked.is_empty() && asked.iter().all(|ask| ask.contains(unit)),
                "{name}: the manager wasn't asked after the tree's own unit: {asked:?}"
            );
            spoke
        };
        let ended = |root: &Path, code: i32| {
            let log = log(root, "c1");
            std::fs::create_dir_all(log.parent().unwrap()).unwrap();
            std::fs::write(&log, ending("c1", Some(code))).unwrap();
        };
        let going = |at: &str, state: &str| {
            format!("Description={AT}{at}\nActiveState={state}\nMainPID=7\n")
        };
        let (here, soon) = (going("c1", "active"), going("c1", "activating"));
        let (elsewhere, over) = (going("c0", "active"), going("c1", "inactive"));
        let spoken = [
            ("speaks-none", spoke("speaks-none", &|_, _| {}), false),
            (
                "speaks-going",
                spoke("speaks-going", &|stand_ins, _| stand_ins.shows(&here)),
                true,
            ),
            (
                "speaks-soon",
                spoke("speaks-soon", &|stand_ins, _| stand_ins.shows(&soon)),
                true,
            ),
            (
                "speaks-another",
                spoke("speaks-another", &|stand_ins, root| {
                    stand_ins.shows(&elsewhere);
                    ended(root, 1);
                }),
                true,
            ),
            (
                "speaks-elsewhere",
                spoke("speaks-elsewhere", &|stand_ins, _| {
                    stand_ins.shows(&elsewhere);
                }),
                false,
            ),
            (
                "speaks-over",
                spoke("speaks-over", &|stand_ins, _| stand_ins.shows(&over)),
                false,
            ),
            (
                "speaks-failed",
                spoke("speaks-failed", &|_, root| ended(root, 1)),
                true,
            ),
            (
                "speaks-passed",
                spoke("speaks-passed", &|_, root| ended(root, 0)),
                false,
            ),
        ];
        for (name, spoke, speaks) in spoken {
            assert_eq!(
                spoke, speaks,
                "{name}: whether a run ready started at c1 speaks for it was misread"
            );
        }
        // A manager that gave no answer may hold a run going.
        let root = state("speaks-silent");
        let stand_ins = StandIns::new("rerun-speaks-silent", "plain");
        let bound = ["/bin/sh", "-c", "exit 126", "timeout"];
        let silent = stand_ins.within(&bound, nothing, |manager| {
            speaks_with(&root, folder, "c1", &[], manager)
        });
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            silent,
            "a manager that gave no answer was read as holding no run"
        );
    }

    #[test]
    fn a_logs_ending_is_its_last_line_that_says_anything() {
        let ended = |code| format!("along the way\n{}\n \n\n", ending("c1", Some(code)));
        for (name, words, ends) in [
            ("passed", ended(0), (true, false)),
            ("failed", ended(1), (false, true)),
            ("going", "along the way\n".to_owned(), (false, false)),
            ("empty", String::new(), (false, false)),
        ] {
            assert_eq!(
                (passed(&words), failed(&words)),
                ends,
                "{name}: how a run's log says it ended was misread"
            );
        }
    }

    #[test]
    fn a_run_speaks_from_any_tree_until_its_log_says_it_passed() {
        // A run `ready` started in one tree goes as that tree's unit,
        // and ready's own words send the writer to another tree at the
        // same head. Asked from there, no unit of that tree's goes, and
        // the log, which has no ending while the run goes, was read
        // only for one that failed: the head was weighed over the run.
        // A log that is there and can't be read, here a folder, read
        // as no run too (council 000067). It speaks now, so a log read
        // as text would speak wherever one byte of a check's is no
        // UTF-8: the run that passed with such a byte holds the read
        // by the byte, since that one must not (000070).
        let folder = Path::new("/trees/another-tree");
        let clean = b"changed-checks: evaluates the tree\n".as_slice();
        let torn = [b"along \xff the way\n", ending("c1", Some(0)).as_bytes()].concat();
        for (name, words, speaks, what) in [
            ("speaks-unended", Some(clean), true, "a run that goes on"),
            ("speaks-unread", None, true, "a run whose log can't be read"),
            ("speaks-torn", Some(&*torn), false, "a run that passed"),
        ] {
            let root = state(name);
            let log = log(&root, "c1");
            std::fs::create_dir_all(log.parent().unwrap()).unwrap();
            match words {
                Some(words) => std::fs::write(&log, words).unwrap(),
                None => std::fs::create_dir(&log).unwrap(),
            }
            let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
            let spoke = stand_ins.with(nothing, |manager| {
                speaks_with(&root, folder, "c1", &[], manager)
            });
            let _ = std::fs::remove_dir_all(&root);
            assert_eq!(
                spoke, speaks,
                "{name}: whether {what} as another tree's unit speaks for its head was misread"
            );
        }
    }

    #[test]
    fn a_folder_that_ends_in_no_name_is_taken_as_holding_a_run() {
        // Asked of `.`, the unit was named after nothing, so a run that
        // went in the tree was never found and didn't speak for its head.
        let root = state("speaks-nameless");
        let stand_ins = StandIns::new("rerun-speaks-nameless", "machine");
        let here = Path::new(".");
        let spoke = stand_ins.with(nothing, |manager| {
            speaks_with(&root, here, "c1", &[], manager)
        });
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            spoke,
            "a folder that names no tree was read as holding no run"
        );
        assert_eq!(
            stand_ins.asked(),
            Vec::<String>::new(),
            "a unit named after no tree was asked after"
        );
    }

    // A run started ends only what main's moves made stale. Needs not
    // yet asked, a VM test it named or a draft still stand before the
    // merge, and are said beside it, so the run's own line promises
    // nothing of them: it said merging again "needs nothing more".
    #[test]
    fn a_run_started_promises_nothing_of_what_else_stands_before_the_merge() {
        for done in [Rerun::Start, Rerun::Restart] {
            let said = said(&done, "c1", Path::new("/logs/c1.log"), "stop it").unwrap_or_default();
            let waits = "merge again from this folder, where the ask waits for the run to \
                         end, or from any tree once it has passed";
            assert!(
                said.ends_with(waits) && !said.contains("nothing more"),
                "a run started was said to be all that stands before the merge, or its \
                 writer wasn't told that asking again from the folder waits for it: {said}"
            );
        }
    }

    // 7 December: a run's log was quiet for a quarter hour while its
    // checks were evaluated, and from a fenced shell neither its
    // processes nor its unit showed, so its writer took it for gone.
    #[test]
    fn a_run_that_goes_is_said_to_be_quiet_a_while_with_the_command_that_stops_it() {
        let going = format!("Description={AT}c1\nActiveState=active\nMainPID=7\n");
        let (found, _) = offered("quiet-found", |stand_ins| stand_ins.shows(&going));
        let (started, _) = offered("quiet-started", |_| {});
        let stop = "`systemctl --user --machine=1001@.host stop merge-net-rerun-a-tree.service` \
                    stops it";
        for (name, said) in [("found going", found), ("started", started)] {
            assert!(
                said.as_ref().is_some_and(|said| said.contains(stop)
                    && said.contains("gains no line for ten minutes or more")),
                "a run {name} wasn't said to be quiet while it evaluates, or the command \
                 that stops it wasn't given by the door that answered: {said:?}"
            );
        }
        assert_eq!(
            Door::Plain.stop_of("a.service"),
            "systemctl --user stop a.service",
            "the plain door's stop isn't the plain ask"
        );
        let unnamed = said(&Rerun::Runs, "c1", Path::new("/logs/c1.log"), "").unwrap_or_default();
        assert!(
            !unnamed.contains('`') && unnamed.contains("gains no line"),
            "a stop no door names was printed as an empty command: {unnamed}"
        );
    }

    // 7 December: a run by hand at the head that took main in went
    // beside the one ready had started at the head before it.
    #[test]
    fn a_run_by_hand_stops_the_run_ready_started_in_its_tree_at_another_head() {
        let tree = Path::new("/trees/a-tree");
        let unit = "merge-net-rerun-a-tree.service";
        let shown = |commit: &str, state: &str, folder: &str| {
            format!("Description={AT}{commit}\nActiveState={state}\nWorkingDirectory={folder}\n")
        };
        // Each unit shown, and whether a run by hand at c1 stops it.
        let rows = [
            (
                "a run at an older head",
                shown("c0", "active", "/trees/a-tree"),
                true,
            ),
            (
                "one still starting",
                shown("c0", "activating", "/trees/a-tree"),
                true,
            ),
            (
                "the unit's own run",
                shown("c1", "active", "/trees/a-tree"),
                false,
            ),
            (
                "one that ended",
                shown("c0", "inactive", "/trees/a-tree"),
                false,
            ),
            (
                "another tree's of the same name",
                shown("c0", "active", "/other/a-tree"),
                false,
            ),
            (
                "a unit that is no run again",
                "ActiveState=active\n".to_owned(),
                false,
            ),
        ];
        for (row, (name, shown, stops)) in rows.into_iter().enumerate() {
            let stand_ins = StandIns::new(&format!("rerun-by-hand-{row}"), "machine");
            stand_ins.shows(&shown);
            let said = stand_ins.with(nothing, |manager| stop_older(tree, "c1", manager));
            let stop = format!("--user --machine=1001@.host stop {unit}");
            assert_eq!(
                (stand_ins.order().contains(&stop), said.len()),
                (stops, usize::from(stops)),
                "{name} was stopped by a run by hand at c1, or left to go beside it, or \
                 not said so: {:?} {said:?}",
                stand_ins.order()
            );
            let ask = format!("show {unit} {SHOWN_WITH_TREE}");
            assert!(
                stand_ins.asked().iter().any(|asked| asked.ends_with(&ask))
                    && SHOWN_WITH_TREE.ends_with(",WorkingDirectory"),
                "the manager wasn't asked where the unit runs: {:?}",
                stand_ins.asked()
            );
        }
    }

    // The manager answers slowest while a run builds, and a head named
    // another way than the unit names it is the same head.
    #[test]
    fn a_run_by_hand_says_a_silent_manager_and_knows_its_own_head_by_any_name() {
        use crate::tests::{commit, git_in};
        let tree = Path::new("/trees/a-tree");
        let stand_ins = StandIns::new("rerun-by-hand-silent", "plain");
        stand_ins.answers_slowly();
        let bound = ["timeout", "-k", "1", "3"];
        let said = stand_ins.within(&bound, nothing, |manager| stop_older(tree, "c1", manager));
        assert!(
            said.len() == 1 && said[0].contains("isn't known") && said[0].contains("goes on"),
            "a manager that gave no answer wasn't said to a run by hand: {said:?}"
        );
        let repo = std::env::temp_dir().join(format!("merge-net-by-hand-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(&repo).unwrap();
        git_in(&repo, &["init", "-q", "-b", "main"]);
        std::fs::write(repo.join("w"), "none").unwrap();
        git_in(&repo, &["add", "w"]);
        let (main, head) = (commit(&repo, "main's"), commit(&repo, "the head's"));
        let unit = unit(&repo);
        let shown = format!(
            "Description={AT}{head}\nActiveState=active\nWorkingDirectory={}\n",
            repo.display()
        );
        let stopped = |name: &str, commit: &str| {
            let stand_ins = StandIns::new(&format!("rerun-by-hand-{name}"), "plain");
            stand_ins.shows(&shown);
            stand_ins.with(nothing, |manager| stop_older(&repo, commit, manager));
            stand_ins.order().contains(&format!("--user stop {unit}"))
        };
        assert_eq!(
            (stopped("named", "HEAD"), stopped("other", &main)),
            (false, true),
            "a run by hand at the unit's own head, named as the tree's head, stopped it, \
             or one at another head left it"
        );
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_run_by_hand_asks_after_the_older_run_and_ends_as_its_gate_does() {
        let tree = Path::new("/trees/a-tree");
        let shown =
            format!("Description={AT}c0\nActiveState=active\nWorkingDirectory=/trees/a-tree\n");
        let ended = |name: &str, exit: &str| {
            let stand_ins = StandIns::new(&format!("rerun-again-{name}"), "plain");
            stand_ins.shows(&shown);
            let mut gate = Command::new("sh");
            gate.args(["-c", exit]);
            let ended = stand_ins.with(nothing, |manager| {
                again_with(Some(tree), "c1", manager, gate)
            });
            let stop = "--user stop merge-net-rerun-a-tree.service".to_owned();
            (format!("{ended:?}"), stand_ins.order().contains(&stop))
        };
        let as_said = |code: ExitCode| format!("{:?}", Ok::<_, String>(code));
        assert_eq!(
            (ended("passed", "exit 0"), ended("failed", "exit 3")),
            (
                (as_said(ExitCode::SUCCESS), true),
                (as_said(ExitCode::FAILURE), true)
            ),
            "a run by hand didn't stop the older run in its tree, or didn't end as its \
             gate did"
        );
    }

    /// A gate nix-offload would say goes in `folder` as this process,
    /// begun `late` ticks after it did: one begun late isn't going.
    #[cfg(target_os = "linux")]
    fn gate_in(folder: &str, late: u64) -> crate::going::Gate {
        let here = std::process::id();
        let began = crate::going::ticks(here).expect("this process has no stat");
        crate::going::Gate {
            pid: here,
            ticks: began + late,
            folder: folder.into(),
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_gate_going_in_the_asking_tree_speaks_for_its_head() {
        // A head refused the short proof is told to take main in and
        // gate that head. Asked again while the gate went, no run of
        // ready's own was found, and the head was weighed over it.
        for (name, gate, speaks) in [
            ("spoken-gate-here", gate_in("/trees/a-tree", 0), true),
            ("spoken-gate-ended", gate_in("/trees/a-tree", 1), false),
            ("spoken-gate-elsewhere", gate_in("/trees/another", 0), false),
        ] {
            let root = state(name);
            let (folder, gates) = (Path::new("/trees/a-tree"), [gate]);
            let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
            let spoke = stand_ins.with(nothing, |manager| {
                speaks_with(&root, folder, "c1", &gates, manager)
            });
            let _ = std::fs::remove_dir_all(&root);
            assert_eq!(
                spoke, speaks,
                "{name}: whether a gate going in the tree speaks for its head was misread"
            );
        }
    }

    /// Whether the run `ready` started at `c1` is seen going from the
    /// tree at `at`, for `ready` to wait for, with what the manager
    /// was asked: beside a log that says `words` where it is there,
    /// and the unit a manager shows as `shown`.
    fn seen_going(
        name: &str,
        at: &Path,
        words: Option<&[u8]>,
        shown: Option<&str>,
    ) -> (Seen, Vec<String>) {
        let root = state(name);
        if let Some(words) = words {
            let log = log(&root, "c1");
            std::fs::create_dir_all(log.parent().unwrap()).unwrap();
            std::fs::write(&log, words).unwrap();
        }
        let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
        if let Some(shown) = shown {
            stand_ins.shows(shown);
        }
        let seen = stand_ins.with(nothing, |manager| goes_with(&root, at, "c1", manager));
        let _ = std::fs::remove_dir_all(&root);
        (seen, stand_ins.asked())
    }

    // `ready` waits for a run that ends by itself. One that speaks
    // for a head without being seen going would be waited for in
    // vain: a unit at another commit or one that ended, and a log
    // that says how its run ended, which the manager isn't asked of.
    // Council 000060, F26: a check's output that is no UTF-8 made the
    // log read as no run, though its run went.
    #[test]
    fn only_its_own_run_seen_going_at_the_head_is_one_to_wait_for() {
        let folder = Path::new("/trees/a-tree");
        let shown_at = |at: &str, state: &str| {
            format!("Description={AT}{at}\nActiveState={state}\nMainPID=7\n")
        };
        let (going, failed) = ("along the way\n".as_bytes(), ending("c1", Some(1)));
        let (passed, torn) = (ending("c1", Some(0)), b"along \xff the way\n".as_slice());
        let (here, soon) = (shown_at("c1", "active"), shown_at("c1", "activating"));
        let (elsewhere, over) = (shown_at("c0", "active"), shown_at("c1", "inactive"));
        let ask = format!("show {} {SHOWN}", unit(folder));
        for (name, words, shown, goes) in [
            ("goes-none", going, None, Seen::Gone),
            ("goes-here", going, Some(&here), Seen::Going),
            ("goes-torn", torn, Some(&here), Seen::Going),
            ("goes-soon", going, Some(&soon), Seen::Going),
            ("goes-another", going, Some(&elsewhere), Seen::Gone),
            ("goes-over", going, Some(&over), Seen::Gone),
            ("goes-failed", failed.as_bytes(), Some(&here), Seen::Over),
            ("goes-passed", passed.as_bytes(), Some(&here), Seen::Over),
        ] {
            let shown = shown.map(String::as_str);
            let (seen, asked) = seen_going(name, folder, Some(words), shown);
            let after = asked.iter().any(|asked| asked.ends_with(&ask));
            let ended = goes == Seen::Over;
            assert_eq!(
                (seen, after, asked.is_empty()),
                (goes, !ended, ended),
                "{name}: whether a run is seen going, for ready to wait for, was misread, \
                 or the manager wasn't asked after the tree's unit where the log has no \
                 ending, and nothing where it has one: {asked:?}"
            );
        }
    }

    // Council 000063, F62: the log is read again once the manager has
    // answered, and no case held that read. Told by the first read, a
    // run that passed between the two was said to have stopped, and
    // its ask ended with no yes.
    #[test]
    fn a_run_that_ends_while_its_manager_is_asked_is_over_and_not_stopped() {
        let folder = Path::new("/trees/a-tree");
        let over = format!("Description={AT}c1\nActiveState=inactive\nMainPID=0\n");
        for (name, code, seen) in [
            ("goes-ends", Some(Some(0)), Seen::Over),
            ("goes-ends-failed", Some(Some(1)), Seen::Over),
            ("goes-ends-not", None, Seen::Gone),
        ] {
            let root = state(name);
            let log = log(&root, "c1");
            std::fs::create_dir_all(log.parent().unwrap()).unwrap();
            std::fs::write(&log, "along the way\n").unwrap();
            let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
            stand_ins.shows(&over);
            if let Some(code) = code {
                stand_ins.ends_as_asked(&log, &ending("c1", code));
            }
            let goes = stand_ins.with(nothing, |manager| goes_with(&root, folder, "c1", manager));
            let _ = std::fs::remove_dir_all(&root);
            assert_eq!(
                goes, seen,
                "{name}: a run whose unit goes no more wasn't told by its log as read \
                 after the manager answered: over where it gained its ending, stopped \
                 where it has none"
            );
        }
    }

    // Council 000063, F58: a log that is there and couldn't be read
    // at one look read as a commit no run was started at, so a wait
    // ended as the run's end with no ending seen.
    #[test]
    fn a_log_that_is_there_and_cant_be_read_says_nothing_of_its_run() {
        let root = state("goes-unread");
        // A folder where the log would be is there and reads as no file.
        std::fs::create_dir_all(log(&root, "c1")).unwrap();
        let stand_ins = StandIns::new("rerun-goes-unread", "machine");
        let goes = stand_ins.with(nothing, |manager| {
            goes_with(&root, Path::new("/trees/a-tree"), "c1", manager)
        });
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(
            (goes, stand_ins.asked()),
            (Seen::Unasked, Vec::new()),
            "a log that couldn't be read was taken as its run's end, or as a run stopped, \
             or the manager was asked after a run nothing is known of"
        );
    }

    // Every ask of `ready` begins here, so one of a commit no run was
    // started at, or made from a folder that names no tree, asks the
    // manager nothing. And a manager that gives no answer is told
    // apart from one that shows no run: a wait under way goes on
    // through one ask unanswered (council 000057, F1), and through one
    // every door refused (000060, F27).
    #[test]
    fn a_run_is_asked_after_only_where_one_was_started_and_silence_is_told_apart() {
        let folder = Path::new("/trees/a-tree");
        let here = format!("Description={AT}c1\nActiveState=active\nMainPID=7\n");
        let going = b"along the way\n".as_slice();
        for (name, at, words, none) in [
            ("goes-unlogged", folder, None, Seen::Over),
            ("goes-nameless", Path::new("."), Some(going), Seen::Gone),
        ] {
            let (seen, asked) = seen_going(name, at, words, Some(&here));
            assert!(
                seen == none && asked.is_empty(),
                "{name}: a run was seen going, or the manager asked, of a commit with \
                 no log of a run or from a folder that names no tree: {seen:?} {asked:?}"
            );
        }
        let refused = state("goes-refused");
        std::fs::create_dir_all(refused.join("reruns")).unwrap();
        std::fs::write(log(&refused, "c1"), going).unwrap();
        let doors = StandIns::new("rerun-goes-refused", "neither");
        let unasked = doors.with(nothing, |manager| {
            goes_with(&refused, folder, "c1", manager)
        });
        let _ = std::fs::remove_dir_all(&refused);
        assert_eq!(
            unasked,
            Seen::Unasked,
            "a manager every door refused the ask of was read as showing a run, or none"
        );
        let root = state("goes-silent");
        std::fs::create_dir_all(root.join("reruns")).unwrap();
        std::fs::write(log(&root, "c1"), "along the way\n").unwrap();
        let stand_ins = StandIns::new("rerun-goes-silent", "plain");
        let bound = ["/bin/sh", "-c", "exit 126", "timeout"];
        let silent = stand_ins.within(&bound, nothing, |manager| {
            goes_with(&root, folder, "c1", manager)
        });
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(
            silent,
            Seen::Unasked,
            "a manager that gave no answer was read as showing a run, or as showing none"
        );
    }

    // The one thing `ready` still reads of the gates going on the
    // machine: a gate of its author's going in the asking tree leaves
    // the run to its author, and one that ended, or goes in another
    // tree, doesn't. Only Linux says a process's start in /proc, and
    // the Mac's development shell builds merge-net too.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_gate_going_in_the_asking_tree_leaves_the_run_to_its_author() {
        for (name, gate, starts) in [
            ("gate-here", gate_in("/trees/a-tree", 0), 0),
            ("gate-ended", gate_in("/trees/a-tree", 1), 1),
            ("gate-elsewhere", gate_in("/trees/another", 0), 1),
        ] {
            let root = state(name);
            let gates = [gate];
            let asked = Asked {
                root: &root,
                folder: Path::new("/trees/a-tree"),
                commit: "c1",
                gates: &gates,
                head: "c1",
                clean: true,
            };
            let stand_ins = StandIns::new(&format!("rerun-{name}"), "machine");
            let offered = stand_ins.with(nothing, |manager| offer_with(&asked, manager));
            let _ = std::fs::remove_dir_all(&root);
            assert_eq!(
                (offered.said.is_some(), stand_ins.heard().len()),
                (starts == 1, starts),
                "{name}: a run was started beside its author's gate, or left to an author \
                 with none going in the tree"
            );
        }
    }

    // What `ready` does with the door, from the ask to the start: a
    // fenced asker's manager refuses the plain door and answers the
    // machine's, and the run is started through the one that answered.
    #[test]
    fn a_fenced_askers_run_again_is_asked_of_and_started_through_the_machines_door() {
        let (said, stand_ins) = offered("offered", |_| {});
        assert!(
            said.is_some_and(|said| said.starts_with("merge-net started changed-checks at c1")),
            "a run started for a fenced asker wasn't said to be"
        );
        assert_eq!(
            stand_ins.order()[1..],
            [ASKED, "systemd-run"],
            "the unit wasn't asked of through the machine's door and then started"
        );
        assert_eq!(
            stand_ins.heard()[0][..2],
            ["--user", "--machine=1001@.host"],
            "the run wasn't started through the door that answered the ask"
        );
    }

    // systemd refuses a start while a unit of that name is there, as
    // one still stopping is: asked of once, a unit gone by then is
    // started once more, and one still there leaves the asker told why
    // nothing was started, beside being told to run the change itself.
    #[test]
    fn a_start_refused_is_tried_once_more_only_once_its_unit_has_gone() {
        let (said, stand_ins) = offered("gone-by-then", StandIns::refuses_one_start);
        assert!(
            said.is_some(),
            "a start refused while the unit went wasn't tried again once it had gone"
        );
        assert_eq!(
            stand_ins.order()[1..],
            [ASKED, "systemd-run", ASKED, "systemd-run"],
            "the unit wasn't asked of after the refused start, and started once more"
        );
        let (said, stand_ins) = offered("still-stopping", |stand_ins| {
            stand_ins.refuses_starts();
            stand_ins.shows_once_tried("ActiveState=deactivating\n");
        });
        assert_eq!(said, None, "a run systemd took no start of was said to run");
        assert_eq!(
            stand_ins.heard().len(),
            1,
            "a start was tried again over a unit still stopping"
        );
        let (said, stand_ins) = offered("refused-twice", StandIns::refuses_starts);
        assert_eq!(
            (said, stand_ins.heard().len()),
            (None, 2),
            "a start refused with its unit gone wasn't tried once more and no more"
        );
    }

    // Why no run was started is the asker's to read: the unit's state
    // after the start that was refused, said on as another program's
    // word is.
    #[test]
    fn a_start_the_manager_refuses_says_how_its_unit_reads() {
        let root = state("refused");
        let log = log(&root, "c1");
        let run = Run {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            log: &log,
        };
        let stand_ins = StandIns::new("rerun-refused", "plain");
        stand_ins.refuses_starts();
        stand_ins.shows_once_tried("ActiveState=deactivating\n");
        let why = stand_ins
            .with(nothing, |manager| {
                begun(manager, &Door::Plain, &Rerun::Restart, &run)
            })
            .unwrap_err();
        assert_eq!(
            why,
            Failed::Refused(
                "the user's manager took no start of merge-net-rerun-a-tree.service, which \
                 reads deactivating after it, so no run again is started here"
                    .to_owned()
            ),
            "why no run was started wasn't said"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// As `offered`, of an unfenced asker, each ask and start of whose
    /// manager is stopped after three seconds: long enough for one
    /// that answers to answer on a loaded builder, and shorter than
    /// the five a slow one takes.
    fn offered_within_a_bound(name: &str, set: impl FnOnce(&StandIns)) -> (Offered, StandIns) {
        let root = state(name);
        let asked = Asked {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            gates: &[],
            head: "c1",
            clean: true,
        };
        let stand_ins = StandIns::new(&format!("rerun-{name}"), "plain");
        set(&stand_ins);
        let bound = ["timeout", "-k", "1", "3"];
        let offered = stand_ins.within(&bound, nothing, |manager| offer_with(&asked, manager));
        let _ = std::fs::remove_dir_all(&root);
        (offered, stand_ins)
    }

    /// Whether `said` tells the asker to start no run and ask again.
    fn told_to_ask_again(said: Option<&str>) -> bool {
        said.is_some_and(|said| {
            said.contains("gave no answer")
                && said.contains("start no run here")
                && said.ends_with("ask merge-net ready again")
        })
    }

    // A manager that gives no answer, as one busy beside the very run
    // asked of does, hasn't said that no run of merge-net's own goes
    // in this tree. Read so, the asker was told to run the change
    // itself, in a tree it had been told to start no other run in. It
    // is told to start none and ask again, at the first ask and where
    // a start or the ask after it got no answer, since a start stopped
    // at its bound may be taken yet.
    #[test]
    fn an_asker_whose_manager_gave_no_answer_is_told_to_start_no_run_and_ask_again() {
        let (offered, stand_ins) = offered_within_a_bound("silent", StandIns::answers_slowly);
        assert!(
            !offered.sent,
            "a change whose manager said nothing, and was sent no start, was counted as sent"
        );
        let said = offered.said;
        assert!(
            told_to_ask_again(said.as_deref()),
            "an asker whose manager gave no answer wasn't told to ask again: {said:?}"
        );
        assert_eq!(
            (stand_ins.asked().len(), stand_ins.heard().len()),
            (1, 0),
            "a manager that gave no answer was asked again, or a run started through it"
        );
        let (offered, stand_ins) = offered_within_a_bound("start-silent", StandIns::starts_slowly);
        assert!(
            offered.sent,
            "a change whose start got no answer, and may be taken yet, wasn't counted as sent"
        );
        let said = offered.said;
        assert!(
            told_to_ask_again(said.as_deref()),
            "an asker whose start got no answer was told to run the change itself: {said:?}"
        );
        assert_eq!(
            stand_ins.heard().len(),
            2,
            "the start wasn't tried once more"
        );
        let (Offered { said, .. }, _) = offered_within_a_bound("ask-silent", |stand_ins| {
            stand_ins.refuses_starts();
            stand_ins.answers_slowly_once_tried();
        });
        assert!(
            told_to_ask_again(said.as_deref()),
            "an asker whose ask after a start got no answer wasn't told to ask again: {said:?}"
        );
    }

    // A manager no door reaches is another matter: a shell fenced off
    // from every door has always run its own, so it is left the
    // change to run, with nothing started for it.
    #[test]
    fn an_asker_every_door_refuses_is_left_to_run_the_change_itself() {
        let root = state("refused-by-all");
        let asked = Asked {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            gates: &[],
            head: "c1",
            clean: true,
        };
        let stand_ins = StandIns::new("rerun-refused-by-all", "neither");
        let said = stand_ins.with(nothing, |manager| offer_with(&asked, manager).said);
        assert_eq!(
            (said, stand_ins.heard().len()),
            (None, 0),
            "an asker no door answers wasn't left to run the change itself"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // A shell that finds `systemctl` and may not run it is such a
    // shell under the bound each ask runs in, where `timeout` ends 126
    // at every ask: read as a silence, the asker was told to start no
    // run and ask again, with nothing that ends it. It is left the
    // change to run. A bound that ended so over a program merge-net
    // can start met a want that passes, and its asker asks again.
    #[test]
    fn an_asker_that_may_not_run_systemctl_under_its_bound_runs_the_change_itself() {
        let root = state("may-not-run");
        let asked = Asked {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            gates: &[],
            head: "c1",
            clean: true,
        };
        let found = format!("{}-systemctl", root.display());
        std::fs::write(&found, "").unwrap();
        let may_not = Manager {
            within: &["timeout", "-k", "1", "3"],
            stops_within: &[],
            systemctl: &[&found],
            systemd_run: &[&found],
            user: Some("1001".to_owned()),
            named: nothing,
        };
        let said = offer_with(&asked, &may_not).said;
        std::fs::remove_file(&found).unwrap();
        assert_eq!(
            said, None,
            "an asker that may not run systemctl wasn't left to run the change itself"
        );
        let stand_ins = StandIns::new("rerun-no-memory", "plain");
        let script = "echo 'timeout: Cannot allocate memory' >&2; exit 126";
        let bound = ["/bin/sh", "-c", script, "timeout"];
        let said = stand_ins.within(&bound, nothing, |manager| offer_with(&asked, manager).said);
        let its_words = "ended 126, its program never run: timeout: Cannot allocate memory)";
        assert!(
            told_to_ask_again(said.as_deref())
                && said.as_deref().is_some_and(|said| said.contains(its_words)),
            "an asker whose bound ran nothing for a want that passes wasn't told to ask \
             again, and why: {said:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // A stop waits on the unit's own processes, and a run again's gate
    // takes ten seconds to end: the stop is given its own, longer
    // bound where it is asked for, and one that fails all the same is
    // said and the start tried, as the unit may be gone whatever its
    // stop said.
    #[test]
    fn a_run_started_again_is_stopped_within_a_stops_bound_and_started_whatever_it_said() {
        let root = state("stop-bound");
        let log = log(&root, "c1");
        let run = Run {
            root: &root,
            folder: Path::new("/trees/a-tree"),
            commit: "c1",
            log: &log,
        };
        let stand_ins = StandIns::new("rerun-stop-bound", "plain");
        stand_ins.stops_slowly();
        // A stop takes four seconds here, an ask is given two and the
        // start after it answers at once, so a loaded builder that is
        // slow to start a program fails neither.
        let ask = ["timeout", "-k", "1", "2"];
        let begun_within = |stop: &[&str]| {
            stand_ins.bounded(&ask, stop, nothing, |manager| {
                begun(manager, &Door::Plain, &Rerun::Restart, &run)
            })
        };
        let began = std::time::Instant::now();
        let waited_out = begun_within(&["timeout", "-k", "1", "12"]);
        assert!(
            began.elapsed() >= std::time::Duration::from_secs(4),
            "a stop that takes four seconds was cut off at an ask's bound: {:?}",
            began.elapsed()
        );
        assert_eq!(
            (waited_out, stand_ins.heard().len()),
            (Ok(()), 1),
            "a run wasn't started again once its stop was waited out"
        );
        assert_eq!(
            (begun_within(&ask), stand_ins.heard().len()),
            (Ok(()), 2),
            "a stop that failed kept the start from being tried"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    // A start cut off at its bound may have been taken all the same, a
    // manager that stalls being one that wakes: where the unit then
    // goes as the run asked for, the run has begun, and the asker is
    // told to start no other, not to run the change itself beside it.
    #[test]
    fn a_start_that_read_as_refused_and_was_taken_is_a_run_that_began() {
        let going = format!("Description={AT}c1\nActiveState=active\nMainPID=7\n");
        let (said, stand_ins) = offered("taken-after-all", |stand_ins| {
            stand_ins.refuses_starts();
            stand_ins.shows_once_tried(&going);
        });
        assert!(
            said.is_some_and(|said| said.starts_with("merge-net started changed-checks at c1")),
            "a run that goes after a start read as refused wasn't said to have begun"
        );
        assert_eq!(
            stand_ins.heard().len(),
            1,
            "a run that goes was started over"
        );
        let another = format!("Description={AT}c0\nActiveState=active\nMainPID=7\n");
        let (said, _) = offered("anothers-run", |stand_ins| {
            stand_ins.refuses_starts();
            stand_ins.shows_once_tried(&another);
        });
        assert_eq!(
            said, None,
            "a run at another commit was taken for the one asked for"
        );
    }
}
