//! An agent's cargo on a machine that sends its builds away (`away.rs`):
//! what compiles never runs there. It goes to a lent builder while one
//! stands, as a whole suite does on any machine, and otherwise to the
//! program the machine names, which runs the commit's cargo on a machine
//! elsewhere; where neither can take it, it's refused aloud, saying why,
//! what puts it right and what the machine says to do instead.
//!
//! Every subcommand that compiles goes, not a whole suite alone: a named
//! test compiles its crate as the whole suite does, and `run`, `rustc`
//! and a test runner such as nextest compiled where they were asked with
//! no word said. What it builds stays where it ran, which the run says as
//! it goes, so a build wanted here for this machine's hardware is asked
//! with `NIX_OFFLOAD_CARGO=here`.
//!
//! Only a commit goes, since neither road reads a tree's files, and
//! through the machine's program only one its origin holds, since the
//! machine elsewhere fetches it from there. What changes files where it
//! runs, as `fix` and `install` do, or runs again as they change, as
//! `watch` does, can't go at all. A subcommand asked only for its help
//! or its version compiles nothing and runs here.

use std::path::Path;
use std::process::Command;

use terminal_kit::Failure;

use super::{VALUED, for_a_lender, loose, plain, subcommand};
use crate::archived::Files;
use crate::away::Away;
use crate::changed::NOT_TAKEN;
use crate::ended;
use crate::there;

/// cargo's own subcommands that compile nothing: they read or write the
/// manifest, the lockfile, the registry or the tree's files.
const LIGHT: [&str; 28] = [
    "add",
    "clean",
    "config",
    "fetch",
    "fmt",
    "generate-lockfile",
    "help",
    "info",
    "init",
    "locate-project",
    "login",
    "logout",
    "metadata",
    "new",
    "owner",
    "pkgid",
    "read-manifest",
    "remove",
    "report",
    "rm",
    "search",
    "tree",
    "uninstall",
    "update",
    "vendor",
    "verify-project",
    "version",
    "yank",
];

/// Subcommands that compile: cargo's own, then those of the tools a dev
/// shell most often adds, each of which builds the crate it's asked of.
const COMPILES: [&str; 28] = [
    "b",
    "bench",
    "build",
    "c",
    "check",
    "clippy",
    "d",
    "doc",
    "miri",
    "package",
    "publish",
    "r",
    "run",
    "rustc",
    "rustdoc",
    "t",
    "test",
    "bloat",
    "careful",
    "criterion",
    "expand",
    "hack",
    "llvm-cov",
    "mutants",
    "nextest",
    "semver-checks",
    "tarpaulin",
    "udeps",
];

/// Subcommands that compile and change files where they run, so a run
/// elsewhere would leave here as it was: `insta` writes the snapshots
/// it was asked to accept and `fuzz` the inputs it found, as `fix`
/// writes the tree and `install` the home.
const CHANGES_HERE: [&str; 4] = ["fix", "fuzz", "insta", "install"];

/// The subcommand that compiles again at each change of the files where
/// it runs: sent away it would see none of them and never end.
const WATCHES: &str = "watch";

/// Words that ask a subcommand only what it is. A session that asks a
/// tool's version before using it read a refusal as the tool being
/// missing.
const ASKS_ONLY: [&str; 4] = ["--help", "-h", "--version", "-V"];

/// Whether the words past a subcommand, `after`, ask it only what it is:
/// the last of its own, before any `--`, is its help or its version, and
/// none before it is more than an option. So `run serve --help`, which
/// builds the program to hand it the word, and `install a --version 1`,
/// which names the version to build, still compile.
fn asks_only(after: &[String]) -> bool {
    let own = after.split(|word| word == "--").next().unwrap_or_default();
    own.split_last()
        .is_some_and(|(last, before)| ASKS_ONLY.contains(&last.as_str()) && !loose(before, &VALUED))
}

/// What cargo given some words does, by the words alone.
#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    /// Compiles nothing, or asks for no subcommand at all.
    Light,
    /// A subcommand nothing here knows, as a tool's own is.
    Unknown,
    /// Compiles, and what it says is all that's wanted of it.
    Compiles,
    /// Compiles, and changes files where it runs.
    ChangesHere,
    /// Compiles again at each change of the files where it runs.
    Watches,
}

/// What cargo given `words` does.
pub fn kind(words: &[String]) -> Kind {
    let Some((at, subcommand)) = subcommand(words) else {
        return Kind::Light;
    };
    if asks_only(&words[at + 1..]) {
        Kind::Light
    } else if CHANGES_HERE.contains(&subcommand) || words.iter().any(|word| word == "--fix") {
        Kind::ChangesHere
    } else if subcommand == WATCHES {
        Kind::Watches
    } else if COMPILES.contains(&subcommand) {
        Kind::Compiles
    } else if LIGHT.contains(&subcommand) {
        Kind::Light
    } else {
        Kind::Unknown
    }
}

/// Why a tree names no commit to send.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Lacks {
    /// It holds a change git would name.
    #[default]
    Changes,
    /// The folder is in no git tree, or the tree is at no commit yet.
    Tree,
    /// Whether it holds a change couldn't be read.
    Reading,
}

/// What git says of the tree a run is asked in.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tree {
    /// The commit it's at, where it holds no change git would name.
    pub commit: Option<String>,
    /// Why it names no commit, where it names none.
    pub lacks: Lacks,
    /// Where its remote is, as `origin` names it.
    pub origin: Option<String>,
    /// Whether a branch of `origin` holds the commit.
    pub pushed: bool,
    /// The folder the run is in, below the tree's top.
    pub folder: String,
}

/// Where a run that compiles goes.
#[derive(Debug, PartialEq, Eq)]
pub enum Road {
    /// To a lent builder, as `there --run` sends it.
    Lent,
    /// To the machine's program, with the origin and commit it fetches.
    Through { origin: String, commit: String },
    /// Nowhere: why, and what puts it right where the run itself can be.
    Refused(&'static str, Option<&'static str>),
}

/// Where a run that compiles goes: to a lent builder while one is `lent`
/// and its words are `plain`, as a shell there reads them, else through
/// the machine's program where it names one (`through`), for a commit
/// its remote holds.
pub fn road(lent: bool, plain: bool, through: bool, tree: &Tree) -> Road {
    let Some(commit) = &tree.commit else {
        // Each is said apart: told to commit, a run whose folder is in no
        // tree, or whose changes couldn't be read, was refused again with
        // the same words once it had.
        return match tree.lacks {
            Lacks::Changes => Road::Refused(
                "the tree has changes not committed, and only a commit is sent away",
                Some("commit them and ask again"),
            ),
            Lacks::Tree => Road::Refused(
                "this folder is at no commit of a git tree, and only a commit is sent away",
                None,
            ),
            Lacks::Reading => Road::Refused(
                "whether the tree has changes couldn't be read, and only a commit is sent away",
                None,
            ),
        };
    };
    if lent && plain {
        return Road::Lent;
    }
    if !through {
        return Road::Refused(
            if lent {
                "its words would read differently in a lent builder's shell, and this machine \
                 names no program to hand it to"
            } else {
                "no lent builder stands, and this machine names no program to hand it to"
            },
            None,
        );
    }
    let Some(origin) = &tree.origin else {
        return Road::Refused(
            "the tree names no origin for a machine elsewhere to fetch its commit from",
            None,
        );
    };
    if !tree.pushed {
        return Road::Refused(
            "its commit is on no branch of its origin, where a machine elsewhere fetches it",
            Some("push it and ask again"),
        );
    }
    Road::Through {
        origin: origin.clone(),
        commit: commit.clone(),
    }
}

/// The words the machine's program is given for cargo's `sent`, in
/// `folder` of `commit` from `origin`: the copy's own dev shell gives the
/// cargo it runs, as on a lent builder.
pub fn handed(origin: &str, commit: &str, folder: &str, sent: &[String]) -> Vec<String> {
    let folder = if folder.is_empty() { "." } else { folder };
    [
        "run", origin, commit, folder, "nix", "develop", "-c", "cargo",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(sent.iter().cloned())
    .collect()
}

/// What git says of the tree `folder` is in, its files read in `scratch`
/// as [`super::committed`] reads them.
fn tree(folder: &Path, scratch: &Path) -> Tree {
    let git = |arguments: &[&str]| there::git_with(folder, arguments, None, &[]);
    let at = git(&["rev-parse", "--show-toplevel"]).zip(git(&[
        "rev-parse",
        "--verify",
        "HEAD^{commit}",
    ]));
    let (commit, lacks) = match at {
        None => (None, Lacks::Tree),
        Some((top, head)) => {
            let clean = Files::new(Path::new(&top), scratch)
                .and_then(|files| Ok(files.unchanged(&head)? && files.all_tracked()?));
            match clean {
                Ok(true) => (Some(head), Lacks::default()),
                Ok(false) => (None, Lacks::Changes),
                Err(why) => {
                    // Said here, since the refusal has only the words of
                    // its kind and whoever reads it needs the cause.
                    eprintln!("nix-offload: whether the tree has changes couldn't be read: {why}");
                    (None, Lacks::Reading)
                }
            }
        }
    };
    // Only origin's branches count, since origin is where the machine
    // elsewhere is told to fetch from: a commit only another remote's
    // branch holds was handed over, and its failed fetch read as cargo's.
    let pushed = commit.as_deref().is_some_and(|commit| {
        git(&[
            "for-each-ref",
            "--count=1",
            "--contains",
            commit,
            "refs/remotes/origin",
        ])
        .is_some_and(|held| !held.is_empty())
    });
    Tree {
        commit,
        lacks,
        origin: git(&["remote", "get-url", "origin"]).filter(|origin| !origin.is_empty()),
        pushed,
        folder: git(&["rev-parse", "--show-prefix"])
            .map(|prefix| prefix.trim_end_matches('/').to_owned())
            .unwrap_or_default(),
    }
}

/// cargo at `real` given `words`, on a machine that sends its builds
/// `away`, `lenders` being the lent builders' folders: run here where it
/// compiles nothing, else sent away or refused. It ends with cargo's own
/// code, wherever it ran.
pub fn cargo(
    real: &str,
    words: &[String],
    away: &Away,
    lenders: [&Path; 2],
) -> Result<(), Failure> {
    let what = subcommand(words).map_or("", |(_, subcommand)| subcommand);
    let run = format!("cargo {what}");
    match kind(words) {
        Kind::Light => return Err(super::as_asked(real, words)),
        Kind::Unknown => {
            eprintln!(
                "nix-offload: {run} is no subcommand nix-offload knows to compile, so it runs \
                 here"
            );
            return Err(super::as_asked(real, words));
        }
        Kind::ChangesHere => {
            return Err(away.refuses(
                &run,
                "it changes files where it runs, so a run elsewhere would leave here as it was",
                None,
            ));
        }
        Kind::Watches => {
            return Err(away.refuses(
                &run,
                "it compiles again at each change of the files here, which a run elsewhere \
                 never sees",
                None,
            ));
        }
        Kind::Compiles => {}
    }
    let tree = tree(Path::new("."), &crate::scratch());
    let plain = words.iter().all(|word| plain(word));
    let mut lent = lenders
        .iter()
        .any(|lender| there::builder_stands(lender) || there::lends(lender));
    loop {
        match road(lent, plain, away.through.is_some(), &tree) {
            Road::Refused(why, then) => return Err(away.refuses(&run, why, then)),
            Road::Lent => {
                eprintln!(
                    "nix-offload: {run} goes to a lent builder, since this machine sends its \
                     builds away; what it builds stays there"
                );
                match super::sent(words) {
                    Some(code) if code == i32::from(NOT_TAKEN) => {
                        eprintln!("nix-offload: no lent builder took {run}");
                        lent = false;
                    }
                    code => return ended_as(code, &run, "on a builder"),
                }
            }
            Road::Through { origin, commit } => {
                let Some(program) = &away.through else {
                    return Err(away.refuses(&run, "this machine names no program", None));
                };
                eprintln!(
                    "nix-offload: {run} of {} is handed to {}, since this machine sends its \
                     builds away; what it builds stays where it runs",
                    commit.get(..12).unwrap_or(&commit),
                    program.display()
                );
                let offline_here = std::env::var("CARGO_NET_OFFLINE").ok();
                let (sent, _) = for_a_lender(words, offline_here.as_deref());
                let status = Command::new(program)
                    .args(handed(&origin, &commit, &tree.folder, &sent))
                    .status();
                return match status.map(|status| status.code()) {
                    Err(error) => Err(away.refuses(
                        &run,
                        &format!("{} couldn't start: {error}", program.display()),
                        None,
                    )),
                    Ok(Some(code)) if code == i32::from(NOT_TAKEN) => Err(away.refuses(
                        &run,
                        &format!("{} found no machine to run it", program.display()),
                        Some("ask again once one has room"),
                    )),
                    Ok(code) => ended_as(code, &run, "where it was handed"),
                };
            }
        }
    }
}

/// How a run sent away ends here: done, with its own code, or as one a
/// signal ended, having said nothing more than the run did.
fn ended_as(code: Option<i32>, run: &str, place: &str) -> Result<(), Failure> {
    match code {
        Some(code) => ended::passed(code, || format!("{run} failed {place}")),
        None => Err(
            Failure::passed(1, format!("{run}'s run was ended here by a signal")).said_already(),
        ),
    }
}

#[cfg(test)]
mod tests;
