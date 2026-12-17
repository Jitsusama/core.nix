//! What stands in the way of the merge `ready` makes in a writer's
//! tree, read before anything in the tree is moved.
//!
//! The merge is weighed by `git merge-tree`, which writes objects and
//! moves nothing, and the tree it makes is the one committed, so what
//! is weighed is what is made. One that clashes is made by no one
//! here. Each path that tree holds and the head doesn't is where the
//! move writes what wasn't there. A file that isn't committed standing
//! at one, or at a folder on the way to it, is its writer's whether
//! git ignores it or not, and so is anything not committed in a folder
//! the merge makes a file.
//!
//! What stands at a path is asked of git twice: for files it doesn't
//! track there, and, where it names none, for files it does. Only a
//! path git names as committed, or an empty folder, is clear. Git
//! saying nothing to both is no answer: a file under another case of
//! the name, on a filesystem that folds case, and a file in a checkout
//! nested in the tree are named by neither. One such file is clear
//! all the same: the file git tracks under another case of the name,
//! found to be the very file that stands there, as where main renames
//! a file by its case alone (`folded`). Git isn't asked here by a
//! name that isn't text. What stands under one where the merge adds a
//! file is in the way with no asking: the head holds no such path and
//! the tree holds no change, so it isn't committed. What stands under
//! one on the way to such a file can't be told, and the tree is left.
//!
//! Git guards the move as well (`brought.rs`), so a file that appears
//! between this reading and the move isn't lost. This reading is what
//! names the files to their writer before anything is tried, and says
//! that a merge by hand loses them the same way.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::Git;
use crate::ready::merged::{among, conflicting, named};
use crate::ready::plainly;
use crate::state::short;

/// What merging origin's main into a tree's head makes, weighed with
/// nothing in the tree moved.
pub(super) struct Weighed {
    /// The tree the merge makes, which holds a clash's marks where it
    /// clashes.
    pub tree: String,
    /// Each path that tree holds and the head doesn't: where the move
    /// writes what wasn't there.
    pub writes: Vec<PathBuf>,
    /// Where the merge clashes, as a refusal names the files, if it
    /// does.
    pub clash: Option<String>,
    /// What its writer is told where the tree's own git makes
    /// another merge of the two than the plain one.
    pub otherwise: Option<String>,
}

/// What a writer is told where the tree's own git, set as the tree
/// and its writer set it, makes another merge of the two than the
/// plain one weighed here. The merge made here is committed on the
/// writer's branch, and no merge of the host's comes after it to
/// refuse what the tree's marks would have: so such a tree is left
/// to its writer, as one set for another strategy is (`brought.rs`).
const OTHERWISE: &str = "merge-net takes origin's main in itself only by the plain merge \
                         the host makes, and this tree's own git makes another of the \
                         two, as where the tree marks a file for a merge driver, to \
                         merge by no line or as binary, which the merge made here \
                         wouldn't heed";

/// What merging `main` into `head`, the commit asked of, makes in the
/// tree at `folder`, or what its writer is told where git can't say.
/// The commit is named, never read as the tree's head: the merge is
/// committed with it as a parent, and a head that moved since the tree
/// was read would give a tree that leaves the commit's own work out. A
/// merge that clashes writes too, its marks and what either side left,
/// so its paths are read all the same.
pub(super) fn weighed(folder: &Path, head: &str, main: &str) -> Result<Weighed, String> {
    let unweighed = |why: &str| {
        format!(
            "merge-net couldn't weigh the merge of origin's main here, so it takes main \
             in for no one here: {}",
            plainly(why.trim())
        )
    };
    // Git is set for the plain merge (`gits.rs`), so what is taken
    // in is the tree the host makes of the two, and the tree `ready`
    // weighs.
    let ran = |arguments: &[&str]| {
        crate::gits::plain(folder)
            .args(arguments)
            .output()
            .map_err(|error| unweighed(&format!("running git: {error}")))
    };
    let asked = [
        "merge-tree",
        "--write-tree",
        "--name-only",
        "-z",
        head,
        main,
    ];
    let merged = ran(&asked)?;
    let said = String::from_utf8_lossy(&merged.stdout);
    let tree = said.split('\0').next().unwrap_or_default();
    // The same merge by the tree's own git: another end or another
    // tree is a mark or a setting the plain merge passed over.
    let own = crate::gits::git()
        .arg("-C")
        .arg(folder)
        .args(asked)
        .output()
        .map_err(|error| unweighed(&format!("running git: {error}")))?;
    let owns = String::from_utf8_lossy(&own.stdout);
    let alike = own.status.code() == merged.status.code() && owns.split('\0').next() == Some(tree);
    let otherwise = (!alike).then(|| OTHERWISE.to_owned());
    let clash = match merged.status.code() {
        Some(0) if !tree.is_empty() => None,
        // A clash exits 1 and writes a tree with its marks in.
        Some(1) if !tree.is_empty() => Some(conflicting(&said)),
        _ => return Err(unweighed(&String::from_utf8_lossy(&merged.stderr))),
    };
    // Asked of git's plumbing, which no config of the asker's or of
    // the tree's leaves a path out of, and with the paths' place
    // ended, so a file of the tree's named as a revision is no doubt.
    let differs = ran(&[
        "diff-tree",
        "-r",
        "--name-only",
        "-z",
        "--diff-filter=A",
        "--ignore-submodules=none",
        head,
        tree,
        "--",
    ])?;
    if !differs.status.success() {
        return Err(unweighed(&String::from_utf8_lossy(&differs.stderr)));
    }
    let writes = differs
        .stdout
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| PathBuf::from(OsStr::from_bytes(name)))
        .collect();
    Ok(Weighed {
        tree: tree.to_owned(),
        writes,
        clash,
        otherwise,
    })
}

/// Each file that isn't committed standing, in the tree at `folder`,
/// where the merge `writes`, as a refusal names it: none where the
/// tree is clear. Where the tree or git can't say what stands at one,
/// what its writer is told.
pub(super) fn clear(git: &Git, folder: &Path, writes: &[PathBuf]) -> Result<Vec<String>, String> {
    let unread = |why: String| {
        format!(
            "merge-net couldn't read what stands where the merge of origin's main writes, \
             so it takes main in for no one here: {}",
            plainly(&why)
        )
    };
    let mut way: Vec<String> = Vec::new();
    for file in writes {
        let mut above: Vec<&Path> = file
            .ancestors()
            .filter(|at| !at.as_os_str().is_empty())
            .collect();
        above.reverse();
        for at in above {
            let shown = named(&at.to_string_lossy());
            let found = match folder.join(at).symlink_metadata() {
                // Nothing stands here, nor below.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                Err(error) => return Err(unread(format!("{shown}: {error}"))),
                Ok(found) => found,
            };
            if found.is_dir() && at != file.as_path() {
                continue;
            }
            let Some(name) = at.to_str() else {
                if at != file.as_path() {
                    return Err(unread(format!(
                        "{shown} stands there, under a name that isn't text"
                    )));
                }
                let clear = found.is_dir() && empty(&folder.join(at));
                if !clear && !way.contains(&shown) {
                    way.push(shown);
                }
                break;
            };
            let asked = |which: &[&str]| {
                let listed = [
                    &["--literal-pathspecs", "ls-files", "-z"],
                    which,
                    &["--", name],
                ];
                git(&listed.concat()).map_err(unread)
            };
            let others = asked(&["--others"])?;
            let mut stands: Vec<String> = others
                .split('\0')
                .filter(|other| !other.is_empty())
                .map(named)
                .collect();
            // Git names nothing it doesn't track here: what stands is
            // clear only where git names it as committed, or it is a
            // folder holding nothing.
            if stands.is_empty()
                && asked(&[])?.is_empty()
                && !(found.is_dir() && empty(&folder.join(at)))
                && !folded(git, folder, name, &found)
            {
                stands.push(shown);
            }
            for stood in stands {
                if !way.contains(&stood) {
                    way.push(stood);
                }
            }
            break;
        }
    }
    Ok(way)
}

/// Whether what stands at `name` in the tree at `folder`, read as
/// `found`, is a file git tracks under another case of the name: the
/// committed file itself, on a filesystem that folds case, which a
/// merge moves as git moves any file it tracks. Git that can't say
/// names none, and what stands there is then in the way.
fn folded(git: &Git, folder: &Path, name: &str, found: &std::fs::Metadata) -> bool {
    let any_case = format!(":(icase,literal){name}");
    git(&["ls-files", "-z", "--", &any_case]).is_ok_and(|tracked| {
        tracked
            .split('\0')
            .filter(|other| !other.is_empty())
            .any(|other| {
                // One that can't be read isn't known to be the same file.
                let stood = folder.join(other).symlink_metadata();
                stood.is_ok_and(|same| same.dev() == found.dev() && same.ino() == found.ino())
            })
    })
}

/// Whether the folder at `path` holds nothing, which a file may take
/// the place of.
fn empty(path: &Path) -> bool {
    // A folder that can't be read isn't known to hold nothing.
    std::fs::read_dir(path).is_ok_and(|mut within| within.next().is_none())
}

/// What a writer is told where the merge would write over `files`,
/// and where it clashes too, as `clash` names the files. It is the
/// last thing said: taking main in by hand is no next step while the
/// files stand there.
pub(super) fn in_the_way(files: &[String], clash: Option<&str>) -> String {
    let clashes = clash.map_or_else(String::new, |clash| {
        format!("; the merge clashes too{clash}, so main is then taken in by hand")
    });
    format!(
        "merge-net takes origin's main in itself only where the merge writes over no file \
         that isn't committed, and it would over {} in this tree: move what is named away \
         or commit it, then ask merge-net ready again; a merge by hand before that loses \
         it, since git writes over a file it ignores without a word{clashes}",
        among(files)
    )
}

/// What a writer is told, after why `ready` left their tree, where
/// the merge they are left to make would write over `files`. It is
/// the last thing said, and sends them to ask again and to no merge:
/// a line names only so many files, and the ask that finds none in
/// the way is the one that says how main is taken in.
pub(super) fn stands_too(files: &[String]) -> String {
    format!(
        "and the merge of origin's main would write over {} in this tree, which isn't \
         committed, as a merge by hand does without a word where git ignores the file: \
         move what is named away or commit it, then ask merge-net ready again, which \
         names any other that stands there, before main is taken in by hand",
        among(files)
    )
}

/// What a writer is told, after why `ready` left a tree that isn't at
/// the commit `asked` of, where merging main into that tree as it
/// stands would write over `files`. How the head takes main in is
/// said after it, so this says that main is taken in here only once
/// an ask names no file: a line names only so many, and the rest
/// would be lost to a merge made on the files named alone. The ask
/// is named by the commit asked of, since one of a head that holds
/// main reads no tree and names nothing.
pub(super) fn stands_here(files: &[String], asked: &str) -> String {
    format!(
        "and a merge of origin's main into this tree as it stands would write over {}, \
         which isn't committed, without a word where git ignores the file: before main \
         is taken in here, move what is named away or commit it, then ask merge-net \
         ready of {} here again, which names any other that stands there",
        among(files),
        short(asked)
    )
}

#[cfg(test)]
mod tests;
