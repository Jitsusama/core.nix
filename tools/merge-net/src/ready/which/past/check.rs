//! The fourth term, run: clippy over every target of the merge's
//! `mycelium/`, in that tree's own shell.
//!
//! Two heads that each pass clippy can fail it joined: on 17
//! December 2026 a future one head awaited grew past clippy's bound
//! by what main had laid since, and main's own check stood red for
//! forty minutes, each head's lint green. A tree clippy passes
//! compiles, so the lint stands where a compile alone once did and
//! nothing is run beside it.
//!
//! What clippy is asked is no word of this file's. Main's check,
//! `mycelium-passes-clippy`, runs a program that holds its flags
//! (`mycelium/nix/checks.nix`), the crate's shell has that program
//! on its path, and it is run here by its name, [`LINTS`], handed
//! `--locked` alone: the flags and the clippy are those of the check
//! at the commit the merge lands as, whatever they come to be.
//!
//! The folder is laid afresh each ask in the net's state, as
//! `fourth/tree`, and cargo builds into `fourth/target` beside it,
//! which is kept, so the crates the lock names are checked once and
//! not at every ask. The shell is the flake's at the commit of the
//! merge, the one `ready` weighs (`merged.rs`): a head that moves the
//! toolchain is checked by the compiler it lands with, and nix reads
//! that commit once for both. One ask at a time holds the folder, and
//! the whole of it, shell and fetch and check, is ended at [`WITHIN`]
//! seconds.
//!
//! Only a check that ran and failed is a failure. Cargo ends
//! [`FAILED`] for a tree clippy refuses, for one that doesn't compile
//! and for a machine short of memory or disk alike, so a failure is
//! that end where cargo names a line of the tree an error lies at, a
//! lint's among them, or a lock the manifest has left behind. Any
//! other end but 0, a shell nix couldn't make, one with no such
//! program, crates that couldn't be fetched, a compiler the machine
//! killed, a stop at the bound, is a check that couldn't run, which
//! is said with its why and stays the writer's.
//!
//! A check that passed isn't run again on a tree clippy would read
//! the same: one whose crate's folder, flake and lock are those of a
//! tree it passed on, kept a line each in `fourth/linted`, a file of
//! the lint's own, since `fourth/passed` holds the trees a compile
//! alone passed on. Main moves
//! every minute or two in files the crate never reads, each move a
//! new tree, and a head asked again was checked again for nothing.
//! What that leans on: nothing outside those three reaches the
//! crate's shell or its build.

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use super::super::JUDGED;
use crate::state::State;

/// The program of the crate's shell that asks clippy what main's
/// check asks it: the check's own, by the name the check gives it.
macro_rules! lints {
    () => {
        "lints-as-mycelium-passes-clippy"
    };
}

/// [`lints!`], named.
pub const LINTS: &str = lints!();

/// What is run, as a head is told it.
pub const ASKED: &str = concat!("`", lints!(), " --locked`");

/// What that is, said once where a head hears how it ended.
pub const BEING: &str = "clippy over every target as main's check asks it";

/// The folder of the net's state the check keeps its own in.
const FOLDER: &str = "fourth";

/// The file, in that folder, of the trees the check passed on.
const PASSED: &str = "linted";

/// How many of them are kept, the newest.
const KEPT: usize = 200;

/// The seconds the shell, the fetch and the check have between them.
pub const WITHIN: u64 = 900;

/// How many of a failed check's lines are said, and how many bytes of
/// each.
pub const SAID: (usize, usize) = (8, 200);

/// What cargo ends with at any error of its own: a line clippy
/// refuses, a target that doesn't compile, and a compiler the
/// machine killed.
const FAILED: i32 = 101;

/// What [`SCRIPT`] ends with where the check failed behind a fetch
/// of the crates that failed.
const UNFETCHED: i32 = 90;

/// What cargo says of a lock the tree's manifest has left behind.
const STALE: &str = "needs to be updated but --locked was passed";

/// What cargo and the compiler say where the machine failed them: a
/// compiler killed, a disk with no room, a compiler's own fault.
const MACHINES: [&str; 3] = [
    "(signal:",
    "No space left on device",
    "internal compiler error",
];

/// What an asker's environment could change the compiling by, taken
/// out of the check's: the tree's own shell says how it compiles.
const ASKERS: [&str; 7] = [
    // A session's cargo is handed to nix-offload, which has a check
    // wait its turn; the wait would count against the bound, and one
    // ask at a time checks here as it is. Either of the two says a
    // session to the shell's cargo, a hosted session by the second
    // alone.
    "PI_CODING_AGENT",
    "PI_SESSION_ID",
    "RUSTC_WRAPPER",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO_BUILD_RUSTFLAGS",
];

/// What the shell runs in the folder. The crates are fetched first
/// and the check made with no fetch of its own, as the shell's
/// program asks cargo, whatever the fetch said: crates already here
/// need none, and a manifest or a lock cargo won't take is then said
/// by the check itself. A check that failed behind a fetch that
/// failed ends apart, since a machine that can't reach the crates
/// fails it as well.
const SCRIPT: &str = concat!(
    "cargo fetch --locked >&2; fetched=$?; ",
    lints!(),
    " --locked; checked=$?; \
     [ \"$checked\" = 101 ] && [ \"$fetched\" != 0 ] && exit 90; exit \"$checked\""
);

/// A merge the check is asked of.
pub struct Merge<'a> {
    /// The repository that holds it.
    pub repo: &'a Path,
    /// The main merged into.
    pub main: &'a str,
    /// The head merged.
    pub commit: &'a str,
    /// The tree git merges the two as.
    pub tree: &'a str,
}

/// How a check ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Checked {
    /// It ended 0, in this many seconds.
    Passed(u64),
    /// It ended 0 before on this tree, whose crate's folder, flake
    /// and lock the merge's are, and wasn't run again.
    Kept(String),
    /// A target didn't compile.
    Failed {
        /// The seconds it took.
        seconds: u64,
        /// The last lines cargo said of an error and where it lies.
        said: String,
    },
    /// It couldn't run, and why.
    Unrun(String),
}

/// What runs the check of a merge.
pub type Runs<'a> = &'a dyn Fn(&Merge) -> Checked;

/// The check of `merge`, run in the net's state by nix and cargo.
pub fn ran(merge: &Merge) -> Checked {
    let root = State::from_env().root.join(FOLDER);
    once(&root, merge, &|merge| {
        eprintln!(
            "merge-net: running {ASKED} on the tree {} in {}, within {WITHIN} seconds",
            crate::state::short(merge.tree),
            root.display()
        );
        over(&root, merge, &shell).unwrap_or_else(Checked::Unrun)
    })
}

/// What tells a tree that compiles as `merge`'s does: the ids git
/// gives its crate's folder, its flake and its lock, or nothing where
/// git names one of them no id.
fn alike(merge: &Merge) -> Option<String> {
    let within = |path: &str| format!("{}:{path}", merge.tree);
    let asked = [
        within(JUDGED.trim_end_matches('/')),
        within("flake.nix"),
        within("flake.lock"),
    ];
    let ids = crate::git_at(merge.repo, &["rev-parse", &asked[0], &asked[1], &asked[2]]);
    ids.ok()
        .map(|ids| ids.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The check of `merge` as `runs` ends it, but for a tree alike one
/// it passed on by the file under `root`, which isn't run again; a
/// pass is kept there.
pub(super) fn once(root: &Path, merge: &Merge, runs: &dyn Fn(&Merge) -> Checked) -> Checked {
    let file = root.join(PASSED);
    let alike = alike(merge);
    // A file that isn't there yet holds no pass, and one that can't
    // be read is said and holds none: the check is then run, which is
    // all a pass kept saves.
    let kept = fs::read_to_string(&file).unwrap_or_else(|error| {
        if error.kind() != io::ErrorKind::NotFound {
            eprintln!(
                "merge-net: {} couldn't be read, so the check is run: {error}",
                file.display()
            );
        }
        String::new()
    });
    // A line that names no tree as git names one is a damaged one,
    // and is passed over for the next.
    let names = |on: &&str| on.len() >= 40 && on.bytes().all(|b| b.is_ascii_hexdigit());
    let on = alike.as_deref().and_then(|alike| {
        let trees = kept
            .lines()
            .filter_map(|line| line.strip_prefix(alike)?.strip_prefix(' '));
        trees.filter(names).map(str::to_owned).next()
    });
    if let Some(on) = on {
        return Checked::Kept(on);
    }
    let checked = runs(merge);
    if let (Checked::Passed(_), Some(alike)) = (&checked, alike) {
        let mut lines: Vec<String> = kept.lines().map(str::to_owned).collect();
        lines.push(format!("{alike} {}", merge.tree));
        let newest = &lines[lines.len().saturating_sub(KEPT)..];
        let all = newest.join("\n") + "\n";
        // Written beside and moved over, so no ask reads half of it.
        let beside = file.with_extension("new");
        let wrote = fs::create_dir_all(root)
            .and_then(|()| fs::write(&beside, all))
            .and_then(|()| fs::rename(&beside, &file));
        if let Err(error) = wrote {
            eprintln!(
                "merge-net: the pass wasn't kept in {}, so a tree alike this one is \
                 checked again: {error}",
                file.display()
            );
        }
    }
    checked
}

/// The command that runs [`SCRIPT`] in the shell of the flake `at`,
/// stopped at the bound and killed ten seconds on where it doesn't
/// stop: it and all it started, as one group, so nothing a fetch or
/// a build left running holds the read of what it said past the
/// bound. A Ctrl-C at ready's terminal leaves it its bound at most
/// (`own/asks.rs`).
fn shell(at: &str) -> Command {
    let mut nix = Command::new("timeout");
    nix.args(["-k", "10", &WITHIN.to_string()])
        .args(["nix", "develop", at, "-c", "sh", "-c", SCRIPT]);
    nix
}

/// The check of `merge` with its folders under `root`, run by what
/// `shell` makes of the flake it names: why it couldn't run, where
/// the folder couldn't be held or laid.
pub(super) fn over(
    root: &Path,
    merge: &Merge,
    shell: &dyn Fn(&str) -> Command,
) -> Result<Checked, String> {
    let root = std::path::absolute(root)
        .map_err(|error| format!("the folder {} couldn't be named: {error}", root.display()))?;
    fs::create_dir_all(&root)
        .map_err(|error| format!("the folder {} couldn't be made: {error}", root.display()))?;
    let lock = root.join("lock");
    let held = File::create(&lock)
        .map_err(|error| format!("{} couldn't be written: {error}", lock.display()))?;
    match held.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Err(format!(
                "another ask's check holds {}, one at a time",
                root.display()
            ));
        }
        Err(TryLockError::Error(error)) => {
            return Err(format!("{} couldn't be held: {error}", lock.display()));
        }
    }
    let lands = crate::ready::merged::lands_as(merge.repo, merge.main, merge.commit)?;
    // A repository with no tree is named by its own folder, whole,
    // since nix reads the flake from the folder laid.
    let top = crate::git_at(merge.repo, &["rev-parse", "--show-toplevel"]).unwrap_or_else(|_| {
        let whole = std::path::absolute(merge.repo);
        whole.as_deref().unwrap_or(merge.repo).display().to_string()
    });
    let folder = lay(merge, &root)?;
    let began = Instant::now();
    let mut asked = shell(&format!("git+file://{top}?rev={lands}#mycelium"));
    for word in ASKERS {
        asked.env_remove(word);
    }
    let ended = asked
        .current_dir(&folder)
        .env("CARGO_TARGET_DIR", root.join("target"))
        // What is said of a failure is read by its plain words.
        .env("CARGO_TERM_COLOR", "never")
        .stdin(Stdio::null())
        .output();
    let seconds = began.elapsed().as_secs();
    let ended = ended.map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => "this machine has no timeout program to end it by".to_owned(),
        _ => format!("it didn't start: {error}"),
    })?;
    let said = String::from_utf8_lossy(&ended.stderr);
    Ok(read(ended.status.code(), seconds, &said))
}

/// What an end of `code` after `seconds` is, cargo and nix having
/// said `said`.
fn read(code: Option<i32>, seconds: u64, said: &str) -> Checked {
    let last = || {
        let line = said.lines().rev().find(|line| !line.trim().is_empty());
        cut(line.unwrap_or("it said nothing").trim()).to_owned()
    };
    match code {
        Some(0) => Checked::Passed(seconds),
        Some(code @ (FAILED | UNFETCHED)) => match errors(said) {
            Some(said) => Checked::Failed { seconds, said },
            None if code == UNFETCHED => Checked::Unrun(format!(
                "cargo couldn't fetch the crates that tree's lock names: {}",
                last()
            )),
            None => Checked::Unrun(format!(
                "cargo ended {FAILED} in {seconds} s and named no line of that tree an \
                 error lies at, as a machine short of memory or disk ends it: {}",
                last()
            )),
        },
        // `timeout` ends 124 where it stopped what it ran, and 137
        // where it had to kill it; a kill well short of the bound
        // is the machine's.
        Some(137) if seconds < WITHIN => Checked::Unrun(format!(
            "what ran it was killed after {seconds} s, short of its {WITHIN}, as a machine \
             out of memory kills"
        )),
        Some(124 | 137) => Checked::Unrun(format!(
            "it wasn't done within {WITHIN} seconds and was stopped"
        )),
        // A shell ends 127 at a program it doesn't find.
        Some(127) => Checked::Unrun(format!(
            "what ran it ended 127 in {seconds} s, as a shell ends it that has no `{LINTS}` \
             on its path, which the crate's shell has from the commit main's check first \
             carried that program: {}",
            last()
        )),
        Some(code) => Checked::Unrun(format!(
            "what ran it ended {code} in {seconds} s, which is no end of a check: {}",
            last()
        )),
        None => Checked::Unrun(format!(
            "what ran it was ended by a signal after {seconds} s"
        )),
    }
}

/// `line`, its first bytes alone where it is longer than is said.
fn cut(line: &str) -> &str {
    let mut end = line.len().min(SAID.1);
    while !line.is_char_boundary(end) {
        end -= 1;
    }
    &line[..end]
}

/// The last lines of `said` that name an error of the tree's, as many
/// as are said and each no longer than is: an error with the line
/// that says where it lies, and a lock the manifest has left behind.
/// None where cargo named no such error, or said the machine failed
/// it, which is no failure of the tree's.
fn errors(said: &str) -> Option<String> {
    if MACHINES.iter().any(|mark| said.contains(mark)) {
        return None;
    }
    let lines: Vec<&str> = said
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let mut named = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let place = lines.get(at + 1).filter(|next| next.starts_with("-->"));
        match place {
            Some(place) if line.starts_with("error") => named.extend([*line, *place]),
            _ if line.contains(STALE) => named.push(*line),
            _ => {}
        }
    }
    let last = named.len().saturating_sub(SAID.0);
    let said: Vec<&str> = named[last..].iter().map(|line| cut(line)).collect();
    (!said.is_empty()).then(|| said.join("; "))
}

/// Lays `merge`'s tree of the folder under `root`, afresh, and says
/// where: a file the last ask's tree held and this one doesn't would
/// be compiled wherever a `mod` still named it.
fn lay(merge: &Merge, root: &Path) -> Result<PathBuf, String> {
    let (index, tree) = (root.join("index"), root.join("tree"));
    let gone = |removed: io::Result<()>, what: &Path| match removed {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(format!(
            "{} of an earlier ask couldn't be removed: {error}",
            what.display()
        )),
        _ => Ok(()),
    };
    gone(fs::remove_file(&index), &index)?;
    gone(fs::remove_dir_all(&tree), &tree)?;
    let folder = tree.join(JUDGED);
    fs::create_dir_all(&folder)
        .map_err(|error| format!("{} couldn't be made: {error}", folder.display()))?;
    let within = format!("{}:{}", merge.tree, JUDGED.trim_end_matches('/'));
    let git = |asked: &[&str]| {
        let ran = crate::gits::git()
            .arg("-C")
            .arg(merge.repo)
            .arg(format!("--work-tree={}", folder.display()))
            .args(asked)
            .env("GIT_INDEX_FILE", &index)
            .output()
            .map_err(|error| format!("git didn't run: {error}"))?;
        if ran.status.success() {
            Ok(())
        } else {
            Err(format!(
                "git {} failed, laying that tree: {}",
                asked.join(" "),
                String::from_utf8_lossy(&ran.stderr).trim()
            ))
        }
    };
    git(&["read-tree", &within])?;
    git(&["checkout-index", "--all", "--force"])?;
    Ok(folder)
}

#[cfg(test)]
#[path = "check_tests.rs"]
mod tests;
