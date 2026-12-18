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
//!
//! The machine's program is told only what git says of the tree, which
//! is the tree's own word: an origin its config names and a commit its
//! refs say a branch of that origin holds. So the program holds both to
//! what it knows itself, and is handed the origin with no password in
//! it, since its words can be read by every process of the machine. It
//! ends as cargo did where cargo ran, and otherwise with one of three
//! codes ([`NOT_TAKEN`], [`REFUSES`], [`UNHEARD`]), each said apart
//! here: until 18 December one code stood both for a run no machine
//! took and for one whose hour had passed, so a run that might still be
//! going was told to ask again. It is waited for [`HANDED_LONGEST`] at
//! the most, and a stop sent here is passed on to it (`waited.rs`),
//! since the run it started elsewhere is its to stop.

use std::io::Write as _;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use terminal_kit::{Exit, Failure};

use super::waited::{self, Ended};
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

/// What the machine's program ends with where it won't take the run as
/// it was asked, having said why: the kit's refusal, apart from
/// [`NOT_TAKEN`], since asking again changes nothing.
pub const REFUSES: i32 = 77;

/// What the machine's program ends with where it handed the run over
/// and its end never came home: sysexits.h's unavailable service. The
/// run may still be going, which the program says.
pub const UNHEARD: i32 = 69;

/// How long the machine's program is waited for, unless
/// `NIX_OFFLOAD_HANDED_LONGEST` says how many seconds: past the hour
/// such a program gives a run of its own, so its own word of a run that
/// outlasts it is heard first.
pub const HANDED_LONGEST: Duration = Duration::from_mins(90);

/// How long the machine's program is waited for, from the environment
/// or [`HANDED_LONGEST`].
fn handed_longest() -> Duration {
    let named = std::env::var("NIX_OFFLOAD_HANDED_LONGEST").ok();
    let (longest, read) = longest_of(named.as_deref());
    if !read {
        eprintln!(
            "nix-offload: NIX_OFFLOAD_HANDED_LONGEST={} is no count of seconds, so the \
             program is waited for {} as ever",
            named.unwrap_or_default(),
            spell(longest)
        );
    }
    longest
}

/// How long the program is waited for where `named` is what the
/// environment says, and whether that could be read: whole seconds,
/// one at the least. Unsaid, a mistyped bound read as ninety minutes
/// with nobody the wiser, and a zero stopped the program as it started.
fn longest_of(named: Option<&str>) -> (Duration, bool) {
    match named.map(str::parse::<u64>) {
        None => (HANDED_LONGEST, true),
        Some(Ok(seconds)) if seconds > 0 => (Duration::from_secs(seconds), true),
        Some(_) => (HANDED_LONGEST, false),
    }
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
/// its remote holds. With neither road it's refused for that first: told
/// to commit or to push, a run that had then nowhere to go was refused
/// again once it had.
pub fn road(lent: bool, plain: bool, through: bool, tree: &Tree) -> Road {
    if !(through || lent && plain) {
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
    let Some(origin) = named(origin) else {
        return Road::Refused(
            "the tree's origin opens with a dash, which a program would read as an option",
            None,
        );
    };
    Road::Through {
        origin,
        commit: commit.clone(),
    }
}

/// `origin` as the machine's program is handed it, or nothing where it
/// opens with a dash, which a program reads as an option. A URL goes
/// without its password, and one fetched over HTTP without its user
/// too, where a token most often stands: the program's words can be
/// read by every process of the machine, and the machine elsewhere
/// fetches as itself. The user of any other URL stays, as the `git` of
/// an ssh one, without which nothing answers.
pub fn named(origin: &str) -> Option<String> {
    if origin.starts_with('-') {
        return None;
    }
    let Some((scheme, rest)) = origin.split_once("://") else {
        return Some(origin.to_owned());
    };
    let (host, path) = match rest.find('/') {
        Some(at) => rest.split_at(at),
        None => (rest, ""),
    };
    let Some((user, host)) = host.rsplit_once('@') else {
        return Some(origin.to_owned());
    };
    let user = user.split_once(':').map_or(user, |(user, _)| user);
    // A scheme reads the same in any case, so a token under `HTTPS` is
    // a token still; and it is the last of its parts that fetches, a
    // helper's name standing before it, as in `helper::https://`.
    let fetches = scheme.rsplit("::").next().unwrap_or(scheme);
    Some(
        if fetches.to_ascii_lowercase().starts_with("http") || user.is_empty() {
            format!("{scheme}://{host}{path}")
        } else {
            format!("{scheme}://{user}@{host}{path}")
        },
    )
}

/// The words the machine's program is given for cargo's `sent`, in
/// `folder` of `commit` from `origin`: the copy's own dev shell gives the
/// cargo it runs, as on a lent builder. A folder that opens with a dash
/// is named from the tree's top, so no program reads it as an option.
pub fn handed(origin: &str, commit: &str, folder: &str, sent: &[String]) -> Vec<String> {
    let folder = match folder {
        "" => ".".to_owned(),
        dashed if dashed.starts_with('-') => format!("./{dashed}"),
        plain => plain.to_owned(),
    };
    [
        "run", origin, commit, &folder, "nix", "develop", "-c", "cargo",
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
                let (sent, offline) = for_a_lender(words, offline_here.as_deref());
                if offline {
                    eprintln!(
                        "nix-offload: asked offline, it goes online where it runs, held to \
                         the lockfile, since a machine elsewhere has no crates until it \
                         fetches them"
                    );
                }
                let longest = handed_longest();
                let ended = waited::within(
                    Command::new(program).args(handed(&origin, &commit, &tree.folder, &sent)),
                    longest,
                );
                return through(ended, &run, &program.display().to_string(), longest, away);
            }
        }
    }
}

/// How a run handed to the machine's `program` ends here, by how the
/// program `ended`, having been waited for `longest` at the most: as
/// cargo did where it ran, refused where nothing ran, and as a run not
/// heard of again where the program, or its time, gave up on it.
fn through(
    ended: std::io::Result<Ended>,
    run: &str,
    program: &str,
    longest: Duration,
    away: &Away,
) -> Result<(), Failure> {
    let status = match ended {
        Err(error) => {
            return Err(away.refuses(run, &format!("{program} couldn't start: {error}"), None));
        }
        // It started, so the run may have too: said as one that
        // couldn't start, it read as a run that never was.
        Ok(Ended::Unread(error)) => {
            return Err(Failure::new(
                Exit::Unavailable,
                format!("{run} was handed to {program}, and how that ended couldn't be read"),
            )
            .because(format!("{error}, so {STILL_GOING}")));
        }
        Ok(Ended::Outlasted { heeded }) => {
            return Err(Failure::new(
                Exit::Unavailable,
                format!(
                    "{run} was handed to {program}, which hadn't ended after {}",
                    spell(longest)
                ),
            )
            // What it ended with is its word on the stop, and the one
            // thing here that says whether the run was put down.
            .because(match heeded {
                Some(code) => format!(
                    "{program} was told to stop, and ended {code}; the run it started is its \
                     to stop too"
                ),
                None => format!("{program} didn't heed the stop and was ended, so {STILL_GOING}"),
            }));
        }
        // A program ended here stopped nothing: said as stopped, the
        // one end where the run surely goes on read as the one where
        // it was put down.
        Ok(Ended::Deaf) => {
            return Err(Failure::new(
                Exit::Unavailable,
                format!(
                    "{run} was stopped here, and {program} hadn't ended {} after it was told",
                    spell(waited::GRACE)
                ),
            )
            .because(format!("{program} was ended, so {STILL_GOING}")));
        }
        // Said by what was to stop it: one sentence for both left a
        // run whose time had passed unsaid as such.
        Ok(Ended::Held { outlasted }) => {
            return Err(Failure::new(
                Exit::Unavailable,
                if outlasted {
                    format!(
                        "{run} was handed to {program}, which hadn't ended after {} and \
                         couldn't be stopped from here",
                        spell(longest)
                    )
                } else {
                    format!("{run} was stopped here, and {program} couldn't be stopped from here")
                },
            )
            .because(format!(
                "{program} goes on, no longer waited for, so {STILL_GOING}"
            )));
        }
        // What a program ends with once it is stopped is its word on
        // the stop: read as cargo's, a run put down as asked was said
        // as a test that failed.
        Ok(Ended::Stopped(status)) => {
            return match status.code() {
                // Said too, though it ends done: silent, a run put down
                // part way by a program that answers a stop with 0 read
                // as one that passed.
                // Written, not printed: a caller that stopped reading
                // would end this process there, the 0 lost.
                Some(0) => {
                    let _ = writeln!(
                        std::io::stderr(),
                        "nix-offload: {run} was stopped here, and {program}, told so, ended 0, \
                         its word that the run had ended done before the stop reached it"
                    );
                    Ok(())
                }
                Some(code) => Err(Failure::passed(
                    u8::try_from(code).unwrap_or(1),
                    format!("{run} was stopped here, and {program}, told so, ended {code}"),
                )),
                None => Err(ended_unsaid(run, program, status)),
            };
        }
        Ok(Ended::As(status)) => status,
    };
    let Some(code) = status.code() else {
        return Err(ended_unsaid(run, program, status));
    };
    match code {
        code if code == i32::from(NOT_TAKEN) => Err(away.refuses(
            run,
            &format!("{program} found no machine to run it"),
            Some("ask again once one has room"),
        )),
        REFUSES => Err(away.refuses(
            run,
            &format!("{program} won't take it as it was asked, as it said above"),
            None,
        )),
        UNHEARD => Err(Failure::new(
            Exit::Unavailable,
            format!("{run} was handed over by {program}, and its end never came home"),
        )
        .because(format!(
            "it may still be running where it went, as {program} said above"
        ))),
        code => ended_as(Some(code), run, "where it was handed"),
    }
}

/// What is said of `run` where a signal ended `program` with `status`,
/// a stop passed on among them: it said nothing of the run, and a
/// silent 1 read as cargo's own.
fn ended_unsaid(run: &str, program: &str, status: std::process::ExitStatus) -> Failure {
    let signal = status.signal().map_or_else(
        || "a signal".to_owned(),
        |signal| format!("signal {signal}"),
    );
    Failure::new(
        Exit::Unavailable,
        format!(
            "{run} was handed over by {program}, which {signal} ended before the run's end \
             came home"
        ),
    )
    .because(STILL_GOING)
}

/// What is said of a run whose program ended without stopping it.
const STILL_GOING: &str = "the run it started may still be going where it went";

/// How long `time` is, in whole minutes where it is some, else seconds.
fn spell(time: Duration) -> String {
    match time.as_secs() {
        60 => "1 minute".to_owned(),
        seconds if seconds >= 60 && seconds % 60 == 0 => format!("{} minutes", seconds / 60),
        seconds => format!("{seconds} s"),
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
