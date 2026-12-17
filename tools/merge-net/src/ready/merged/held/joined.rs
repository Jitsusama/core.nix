//! The main a head's gate was joined on, whose room its own rise in a
//! held count is weighed against (`fits.rs`).
//!
//! A gate judges a head against one main: the one its run read, or
//! the one it was told to join the head with. That is the main the
//! head's writer could count its rise against, and the only one whose
//! room was the head's to take. Each kind of head `ready` knows says
//! it another way.
//!
//! A head that moves the harness's folder says it in the folder
//! `HARNESS_GATE_OUT` names: the `main` of its `join.txt`, where a
//! kept run gated the head joined with a main, held to git as the
//! gate's own reading holds it (`ready/harness/join.rs`), and else
//! the base its `gate-HEAD8.log` names in the line `head SHA base
//! SHA tip none`. A head that moves mycelium's folder says it in the
//! same line of its log in the folder `WRITERS_GATE_OUT` names. One
//! that moves both names two mains, and is held to the lesser room.
//!
//! Any other head merges on a pass of changed-checks, which compares
//! a tree with the commit it left main at, so its main is the newest
//! of origin's main's first parents that the commit of that pass
//! holds: the head itself, or the earlier commit of the same change
//! whose pass speaks for it.
//!
//! A base a log names is held to git: it is the newest of origin's
//! main's first parents the head holds, which is the merge base
//! either gate writes. The log picks the room, and nothing signs
//! the folder it lies in, so a base git doesn't give for the head is
//! no main of its gate's: one written by a gate whose checkout held
//! an older main, or laid by hand, would name a roomier main than
//! the one the head's tree stands on.
//!
//! Where a folder isn't named, a log isn't the head's own pass, as
//! where its writers' gate was lent by another head and so left no
//! log of this one, or git doesn't answer, no main is read. The head
//! is then weighed as it was before, against origin's main as it
//! stands, and told why (`fits.rs`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::ready::{harness, writers};
use crate::{git_at, said_at};

/// The harness's folder.
const HARNESS: &str = "harness";

/// Mycelium's folder.
const MYCELIUM: &str = "mycelium";

/// What this ask's environment names by a word.
pub(super) type Named<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// The head a rise is weighed for, each commit by its whole name.
#[derive(Clone, Copy)]
pub(crate) struct Head<'a> {
    /// The head itself.
    pub commit: &'a str,
    /// Origin's main as it stands.
    pub main: &'a str,
    /// The commit the changed checks it merges on passed at: the head
    /// itself, or the earlier commit of the same change whose pass
    /// speaks for it.
    pub pass: &'a str,
}

impl<'a> Head<'a> {
    /// `commit` on `main`, whose checks passed at `passes` as
    /// `own::At` holds them: the commit of the changed checks' pass
    /// is the last, and the head itself where there is none.
    pub(crate) fn by(commit: &'a str, main: &'a str, passes: &[&'a str]) -> Self {
        Self {
            commit,
            main,
            pass: passes.last().copied().unwrap_or(commit),
        }
    }
}

/// Whether the change `of` makes from where it left main moves
/// `folder`, a folder at the top of the tree, in the repository at
/// `repo`: why not where git didn't say.
fn moves(repo: &Path, of: &Head, folder: &str) -> Result<bool, String> {
    let change = format!("{}...{}", of.main, of.commit);
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["diff", "--quiet", &change, "--"])
        .arg(format!(":(top){folder}"))
        .status();
    match ran.ok().and_then(|ran| ran.code()) {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        _ => Err(String::new()),
    }
}

/// The newest of `main`'s first parents, `main` among them, that
/// `commit` holds, in the repository at `repo`. Only what `commit`
/// doesn't hold is walked, so the walk is as long as main moved since.
fn newest_held(repo: &Path, main: &str, commit: &str) -> Option<String> {
    let held = format!("^{commit}");
    let past = said_at(repo, &["rev-list", "--first-parent", main, &held]).ok()?;
    let newest = match past.lines().last() {
        Some(oldest) => format!("{oldest}^"),
        None => main.to_owned(),
    };
    git_at(
        repo,
        &["rev-parse", "--verify", &format!("{newest}^{{commit}}")],
    )
    .ok()
}

/// Whether `name` is a commit's whole name, as a gate's log writes one.
fn whole(name: &str) -> bool {
    name.len() == 40 && name.bytes().all(|letter| letter.is_ascii_hexdigit())
}

/// The base the log of the own pass of `of` names in `folder`, where
/// it is one of main's first parents in the repository at `repo`, as
/// it is read today: a stand-in that says nothing of why not.
fn base_in(repo: &Path, (_, folder): (&str, &Path), of: &Head) -> Result<String, String> {
    let left = writers::left_in(folder, of.commit);
    let (_, base) = writers::own_run(of.commit, &left).map_err(|_| String::new())?;
    let held = whole(base) && newest_held(repo, of.main, base).as_deref() == Some(base);
    held.then(|| base.to_owned()).ok_or_else(String::new)
}

/// The folder `word` names in `named`, for a head that moves `moved`:
/// why not where it names none.
fn folder(named: Named, word: &str, _moved: &str) -> Result<PathBuf, String> {
    named(word)
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
        .ok_or_else(String::new)
}

/// The mains the gates of `of` were joined on, in the repository at
/// `repo`, the folders its gates left read as `named` names them: why
/// not, where one of them can't be read.
pub(super) fn mains(repo: &Path, of: &Head, named: Named) -> Result<Vec<String>, String> {
    let mut mains = Vec::new();
    if moves(repo, of, HARNESS)? {
        let word = harness::FOLDER;
        let folder = folder(named, word, HARNESS)?;
        let joined =
            harness::join::left_in(repo, &folder, of.commit, of.main).map_err(|_| String::new())?;
        mains.push(match joined {
            Some(join) => join.main,
            None => base_in(repo, (word, &folder), of)?,
        });
    }
    if moves(repo, of, MYCELIUM)? {
        let word = writers::FOLDER;
        let base = base_in(repo, (word, &folder(named, word, MYCELIUM)?), of)?;
        if !mains.contains(&base) {
            mains.push(base);
        }
    }
    if mains.is_empty() {
        mains.push(newest_held(repo, of.main, of.pass).ok_or_else(String::new)?);
    }
    Ok(mains)
}

#[cfg(test)]
#[path = "joined_tests.rs"]
mod tests;
