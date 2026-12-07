//! Evaluating a tree's checks with each read of a built path refused, so
//! a change that has a check read one fails its own gate.
//!
//! A check that asks a package's output anything while it is evaluated,
//! as `builtins.pathExists` of a file in it does, has Nix build that
//! package inside every evaluation, before anything is compared. Two of
//! main's did: with both, one round of the after-merge net spent 1343.6 s
//! evaluating on 7 December, and 397.0 s once the first was mended. Such
//! a read passes every check and costs only time, so nothing showed it.
//!
//! Only a run that builds refuses, which is the gate before a merge. A
//! run that only names what moved, as the after-merge net's and
//! `merge-net needs`' do, has main's head or a merged change as its tree:
//! refused there, a read that reached main would stop every round rather
//! than cost it time. A base is asked so only to tell whose a read is.
//!
//! A read the base holds among the same checks isn't the change's, so it
//! is said and those checks are evaluated as they were before, the path
//! built: a branch cut before main mended a read, or a main that holds
//! one, turns no gate red. What that leaves unseen is a second read a
//! change adds among checks evaluated together with one the base holds.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Once;
use std::thread;

use terminal_kit::{Exit, Failure};

use crate::by_tree;
use crate::checks::Derivations;
use crate::evaluating::pure;

/// What has Nix refuse each read of a built path as it evaluates.
const REFUSING: [&str; 3] = ["--option", "allow-import-from-derivation", "false"];

/// What Nix 2.35 says of a read it refused so, after the path's name.
const REFUSED: &str = "because the option 'allow-import-from-derivation' is disabled";

/// Why an evaluation failed where Nix refused a read of a built path that
/// the base's checks don't hold.
pub const READS_BUILT: &str = "a check reads a built path while it is evaluated";

/// A comparison that couldn't go on, as it said why. One Nix refused for
/// a check's read of a built path, which the base's same checks don't
/// hold, says that the change brought it and what to do.
pub fn stopped(why: String) -> Failure {
    if !why.contains(READS_BUILT) {
        return crate::broke(why);
    }
    Failure::new(
        Exit::Failed,
        "this change has a check read a built path while it is evaluated, which the base's \
         checks don't: Nix builds the path inside every evaluation",
    )
    .because(
        "look at the built file in the check's build instead; Nix's trace, above, names the \
         file and line that read it",
    )
}

/// How an evaluation asked with such reads refused failed.
pub enum Ended {
    /// Nix refused a read of a built path.
    Refused,
    /// It failed otherwise, as said.
    Failed(String),
}

/// Have Nix evaluate as `asked`, pure, with each read of a built path
/// refused, and give what it printed, trimmed. What it says of itself
/// goes to standard error as it comes where `aloud`, and is only read
/// for a refusal otherwise.
pub fn asked(asked: &[&str], aloud: bool) -> Result<String, Ended> {
    let unrun = |error: std::io::Error| Ended::Failed(format!("running nix: {error}"));
    let words: Vec<&str> = pure(asked).into_iter().chain(REFUSING).collect();
    let mut nix = Command::new("nix")
        .args(&words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(unrun)?;
    let said = nix.stderr.take();
    // Read beside its answer, so neither pipe fills while the other waits.
    let heard = thread::spawn(move || {
        let mut refused = false;
        for line in said
            .into_iter()
            .flat_map(|said| BufReader::new(said).split(b'\n'))
        {
            let Ok(line) = line else { break };
            let line = String::from_utf8_lossy(&line);
            refused |= line.contains(REFUSED);
            if aloud {
                eprintln!("{line}");
            }
        }
        refused
    });
    let ran = nix.wait_with_output().map_err(unrun)?;
    let refused = heard.join().unwrap_or(false);
    if ran.status.success() {
        return String::from_utf8(ran.stdout)
            .map(|said| said.trim().to_owned())
            .map_err(|_| {
                Ended::Failed(format!("nix {} printed what isn't text", words.join(" ")))
            });
    }
    Err(if refused {
        Ended::Refused
    } else {
        Ended::Failed(format!("nix {} failed: {}", words.join(" "), ran.status))
    })
}

/// Have Nix say the trace of an evaluation it refused as `asked`, which
/// names the file and line that read the built path. Only the trace is
/// wanted, so its answer is dropped and how it ends is left unread: it
/// fails as the first did.
pub fn traced(asked: &[&str]) {
    let words: Vec<&str> = pure(asked).into_iter().chain(REFUSING).collect();
    let _ = Command::new("nix")
        .args(&words)
        .arg("--show-trace")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status();
}

/// Say, once a run, that a read Nix refused is the base's too.
pub fn say_the_bases() {
    static SAID: Once = Once::new();
    SAID.call_once(|| {
        eprintln!(
            "changed-checks: a check reads a built path while it is evaluated, and one among \
             the same checks does at the base, so it isn't taken as this change's: they are \
             evaluated again with the path built, which takes as long as the build does. Take \
             main in if it has mended the read since this base; if main's head still holds \
             it, it is main's to mend"
        );
    });
}

/// Where it is noted that a tree's checks for a system were evaluated
/// with reads of built paths refused, under the cache folder given.
fn noting(cache: &Path, tree: &str, system: &str) -> PathBuf {
    cache
        .join("changed-checks/refusing")
        .join(format!("{tree}-{system}"))
}

/// The tree `commit` holds, or the commit where git can't say.
fn tree_of(root: &str, commit: &str) -> String {
    let tree = format!("{commit}^{{tree}}");
    crate::run("git", &["-C", root, "rev-parse", "--verify", &tree])
        .unwrap_or_else(|_| commit.to_owned())
}

/// Give `commit`'s derivations kept by it or its tree, or `evaluate` and
/// keep them, as `by_tree::kept` does; where the run `refuses`, a commit
/// kept by no run that evaluated its tree with such reads refused is
/// evaluated again. A commit's are kept by whichever run evaluated it
/// first, and one that refused nothing, as `merge-net needs` asks, would
/// else spare the gate after it the evaluation that refuses. A tree that
/// is its base's changed nothing, so it is asked nothing more.
pub fn kept(
    root: &str,
    (commit, base): (&str, &str),
    system: &str,
    refuses: bool,
    evaluate: impl FnOnce() -> Result<Derivations, String>,
) -> Result<Derivations, String> {
    if !refuses || by_tree::one_tree(root, commit, base) {
        return by_tree::kept(root, commit, system, evaluate);
    }
    let noted = noting(&crate::cache(), &tree_of(root, commit), system);
    let found = if by_tree::has(root, commit, system) && !noted.exists() {
        evaluate()
    } else {
        by_tree::kept(root, commit, system, evaluate)
    }?;
    // One that can't be noted is evaluated so again by the next run.
    if let Some(folder) = noted.parent() {
        let _ = fs::create_dir_all(folder);
    }
    let _ = fs::write(noted, "");
    Ok(found)
}
