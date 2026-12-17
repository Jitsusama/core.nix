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
//! A base a log names is held to being one of origin's main's first
//! parents, a commit main once was. Where a folder isn't named, a
//! log isn't the head's own pass, a pass was lent by another head or
//! git doesn't answer, no main is read, and the head is weighed as it
//! was before: against origin's main as it stands.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::ready::{harness, writers};
use crate::{git_at, said_at};

/// The harness's folder, from the top of the tree.
const HARNESS: &str = ":(top)harness";

/// Mycelium's folder, from the top of the tree.
const MYCELIUM: &str = ":(top)mycelium";

/// What this ask's environment names by a word.
pub(super) type Named<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// Whether the change `head` makes from where it left `main` moves
/// `folder`, in the repository at `repo`: none where git didn't say.
fn moves(repo: &Path, main: &str, head: &str, folder: &str) -> Option<bool> {
    let change = format!("{main}...{head}");
    let ran = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["diff", "--quiet", &change, "--", folder])
        .status()
        .ok()?;
    match ran.code() {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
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

/// The base the log of `head`'s own pass names in `folder`, where it
/// is one of `main`'s first parents in the repository at `repo`.
fn base_in(repo: &Path, folder: &Path, head: &str, main: &str) -> Option<String> {
    let left = writers::left_in(folder, head);
    let (_, base) = writers::own_run(head, &left).ok()?;
    (whole(base) && newest_held(repo, main, base)? == base).then(|| base.to_owned())
}

/// The folder `word` names in `named`, where it names one.
fn folder(named: Named, word: &str) -> Option<PathBuf> {
    named(word)
        .filter(|folder| !folder.is_empty())
        .map(PathBuf::from)
}

/// The mains the gates of `head` were joined on, in the repository at
/// `repo`, where origin's main is `main` and the changed checks the
/// head merges on passed at `pass`, the folders its gates left read as
/// `named` names them: none where one of them can't be read.
pub(super) fn mains(
    repo: &Path,
    (head, main, pass): (&str, &str, &str),
    named: Named,
) -> Option<Vec<String>> {
    let mut mains = Vec::new();
    if moves(repo, main, head, HARNESS)? {
        let folder = folder(named, harness::FOLDER)?;
        let joined = harness::join::left_in(repo, &folder, head, main).ok()?;
        mains.push(match joined {
            Some(join) => join.main,
            None => base_in(repo, &folder, head, main)?,
        });
    }
    if moves(repo, main, head, MYCELIUM)? {
        let folder = folder(named, writers::FOLDER)?;
        let base = base_in(repo, &folder, head, main)?;
        if !mains.contains(&base) {
            mains.push(base);
        }
    }
    if mains.is_empty() {
        mains.push(newest_held(repo, main, pass)?);
    }
    Some(mains)
}

#[cfg(test)]
#[path = "joined_tests.rs"]
mod tests;
