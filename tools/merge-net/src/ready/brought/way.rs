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
}

/// How many files' marks git is asked of at once. Each name is a word
/// of its command line, which a machine holds to so many bytes.
const ASKED: usize = 200;

/// The setting by which the tree `git` reads merges another way
/// than the plain merge, if one does: each word `plain` pins
/// (`gits.rs`) is read as the tree has it, and one set otherwise is
/// said with what it is set to and what the plain merge has, which
/// is the way back. Unset, git follows renames in a merge as it is
/// set to in a diff. Git reads a yes or a no itself: it takes an
/// empty value and a zero written any way for a no, which no reading
/// of the word here would, and a value it can't read is no answer.
/// One word more is read that the plain merge pins nothing for: how
/// lines are laid beside each other, which a merge of the tree's
/// own heeds and the plain one, made without a tree, never reads.
fn set_apart(git: &Git) -> Result<Option<String>, String> {
    let read = |kind: &str, key: &str, unset: &str| {
        git(&["config", kind, "--default", unset, "--get", key])
    };
    let word = "--type=bool-or-str";
    let renames = read(word, "merge.renames", &read(word, "diff.renames", "true")?)?;
    let follows = ["true", "copies", "copy"];
    let unfollowed = !follows.iter().any(|way| renames.eq_ignore_ascii_case(way));
    let renormalize = read("--type=bool", "merge.renormalize", "false")?;
    let folders = read("--no-type", "merge.directoryRenames", "conflict")?;
    let driver = read("--no-type", "merge.default", "text")?;
    let lines = read("--no-type", "diff.algorithm", "histogram")?;
    let each = [
        ("merge.renames or diff.renames", unfollowed, renames, "true"),
        (
            "merge.renormalize",
            renormalize != "false",
            renormalize,
            "false",
        ),
        (
            "merge.directoryRenames",
            !folders.eq_ignore_ascii_case("conflict"),
            folders,
            "conflict",
        ),
        ("merge.default", driver != "text", driver, "text"),
        (
            "diff.algorithm",
            !lines.eq_ignore_ascii_case("histogram"),
            lines,
            "histogram",
        ),
    ];
    let found = each.into_iter().find(|(_, apart, ..)| *apart);
    Ok(found.map(|(key, _, set, plain)| {
        format!(
            "this tree's git is set to merge another way ({key} is {}, where the plain \
             merge has {plain})",
            plainly(&set)
        )
    }))
}

/// What one side of a merge moved since the merge base: each file,
/// the ones it added and the ones it took away. Git is asked to
/// follow no rename, so a file renamed is one taken away and one
/// added.
struct Moved {
    all: Vec<String>,
    added: Vec<String>,
    gone: Vec<String>,
}

/// What `side` moved since `base`, as `git` names it.
fn moved_by(git: &Git, base: &str, side: &str) -> Result<Moved, String> {
    // The commits' place is ended, so a file of the tree's named as one
    // is no doubt.
    let asked = [
        "diff",
        "--name-status",
        "--no-renames",
        "-z",
        base,
        side,
        "--",
    ];
    let said = git(&asked)?;
    // Git answers how a file moved and then its name.
    let words: Vec<&str> = said.split_terminator('\0').collect();
    let (pairs, odd) = words.as_chunks::<2>();
    if !odd.is_empty() {
        return Err("git named a file with no word for how it moved".to_owned());
    }
    let moved_as = |how: &str| -> Vec<String> {
        let moved = pairs.iter().filter(|pair| pair[0].starts_with(how));
        moved.map(|pair| pair[1].to_owned()).collect()
    };
    Ok(Moved {
        all: moved_as(""),
        added: moved_as("A"),
        gone: moved_as("D"),
    })
}

/// What is said of a tree whose head and main meet at more than one
/// commit, where no mark of it is read ([`marked`]).
const CROSSED: &str = "the head and origin's main meet at more than one commit, where this \
                       tree may mark a file neither is seen to move from one of them";

/// The file the tree `git` reads marks to merge another way than by
/// lines, by a driver or by no line as `-merge` and `binary` say,
/// among those the merge of `main` into `head` may make of what both
/// wrote, if it marks one. Only such a file is merged by its lines,
/// so a mark on any other costs nothing: a tree that marks its
/// pictures `binary` is still moved where one side changed or added
/// one. A file both moved and neither took away is one. So is each
/// file a side added where it took away one the other moved and
/// kept: git follows a rename there, writes the file under its new
/// name and reads the mark by that name, never by the old one, and
/// which file it takes for the renamed one isn't asked, so each
/// added is, and is said as that. Git is asked what the mark is and
/// runs no driver for it.
///
/// The files each side moved are read from the one commit the two
/// meet at. Where they meet at more, git makes the merge from a base
/// of its own making, a file can be one both wrote there that one
/// side left alone since the commit read here, and the tree is left:
/// said as a tree whose marks the merge made here wouldn't heed,
/// which it is, and not as one git couldn't read.
fn marked(git: &Git, head: &str, main: &str) -> Result<Option<String>, String> {
    let bases = git(&["merge-base", "--all", head, main])?;
    let bases: Vec<&str> = bases.lines().collect();
    let [base] = bases.as_slice() else {
        return Ok(Some(CROSSED.to_owned()));
    };
    let sides = [moved_by(git, base, head)?, moved_by(git, base, main)?];
    let [ours, theirs] = &sides;
    let kept = |side: &Moved, file: &String| side.all.contains(file) && !side.gone.contains(file);
    let both = |file: &&String| kept(ours, file) && kept(theirs, file);
    // Each file with whether it is asked of as one a side added.
    let shared = ours.all.iter().filter(both);
    let mut files: Vec<(&String, bool)> = shared.map(|file| (file, false)).collect();
    for (side, other) in [(ours, theirs), (theirs, ours)] {
        if side.gone.iter().any(|file| kept(other, file)) {
            files.extend(side.added.iter().map(|file| (file, true)));
        }
    }
    files.sort();
    files.dedup_by_key(|(file, _)| *file);
    // What git said was read as text, so a name that isn't text is
    // another name here, and its mark would be asked of the wrong file.
    if files.iter().any(|(file, _)| file.contains('\u{fffd}')) {
        return Err("a file the merge may make of both has a name that isn't text".to_owned());
    }
    for asked in files.chunks(ASKED) {
        let mut words = vec!["check-attr", "-z", "merge", "--"];
        words.extend(asked.iter().map(|(file, _)| file.as_str()));
        let said = git(&words)?;
        // Git answers a file, the attribute's name and what it is set
        // to, for each file asked of: fewer is no answer for the rest.
        let words: Vec<&str> = said.split_terminator('\0').collect();
        if words.len() != asked.len() * 3 {
            return Err("git said the mark of fewer files than it was asked of".to_owned());
        }
        let (answers, _) = words.as_chunks::<3>();
        let mut answers = answers.iter().zip(asked);
        let apart =
            answers.find(|(answer, _)| !matches!(answer[2], "unspecified" | "set" | "text"));
        if let Some((answer, (_, added))) = apart {
            let which = if *added {
                "the name git may give a file one side renamed and the other moved"
            } else {
                "which both moved"
            };
            return Ok(Some(format!(
                "this tree marks {}, {which}, to merge another way (merge: {})",
                plainly(answer[0]),
                plainly(answer[2])
            )));
        }
    }
    Ok(None)
}

/// How the tree `git` reads would merge `main` into `head` another
/// way than the plain merge, if it would: by a setting, or by a
/// file's mark.
fn another_way(git: &Git, head: &str, main: &str) -> Result<Option<String>, String> {
    match set_apart(git)? {
        None => marked(git, head, main),
        set => Ok(set),
    }
}

/// What a writer is told where the tree `git` reads would merge
/// `main` into `head` another way than the plain merge made here, if
/// it would. The merge made here is committed on the writer's
/// branch, and no merge of the host's comes after it to refuse what
/// the tree's marks would have: so such a tree is left to its
/// writer, as one set for another strategy is (`brought.rs`). What
/// is read is what the plain merge pins against, a setting or a
/// file's mark, and each is named, so its writer knows what to look
/// at. Until 17 December the tree's own git was asked to make the
/// merge beside the plain one: that ran whatever driver the asker's
/// config names, with no limit of time, and could say only that the
/// two differed.
pub(super) fn unheeded(git: &Git, head: &str, main: &str) -> Option<String> {
    match another_way(git, head, main) {
        Ok(what) => what.map(|what| {
            format!(
                "merge-net takes origin's main in itself only by the plain merge the host \
                 makes, and {what}, which the merge made here wouldn't heed"
            )
        }),
        Err(why) => Some(format!(
            "merge-net couldn't read how this tree's own git merges, so it takes origin's \
             main in for no one here: {}",
            plainly(&why)
        )),
    }
}

/// What a writer is told where the plain merge of `main` into `head`
/// clashes, as `clash` names its files. Their own git may make
/// another merge of the two, as where the tree marks a file that
/// clashes for a union of lines: then the clash named here is one
/// their merge by hand won't show, so what sets their git apart is
/// said after the files. Where that can't be read the clash is said
/// alone, which leaves the tree as well; so it is where the two meet
/// at more than one commit, since no mark was read there and a
/// guess at one says nothing of this clash (council 000074, E).
pub(super) fn clashing(clash: &str, git: &Git, head: &str, main: &str) -> String {
    let too = another_way(git, head, main).ok().flatten();
    let too = too.filter(|what| what != CROSSED);
    let too = too.map_or_else(String::new, |what| {
        format!("; {what}, so its own git may merge the two otherwise")
    });
    format!(
        "merge-net takes origin's main in itself only where git merges it with no clash, \
         and merging it here clashes{clash}{too}"
    )
}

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
    // weighs. Where none is made, as in a tree whose git names a
    // program the merge would start, none is weighed.
    let ran = |arguments: &[&str]| {
        let mut git = crate::gits::plain(folder).map_err(|why| unweighed(&why))?;
        let made = git.args(arguments).output();
        made.map_err(|error| unweighed(&format!("running git: {error}")))
    };
    let merged = ran(&[
        "merge-tree",
        "--write-tree",
        "--name-only",
        "-z",
        head,
        main,
    ])?;
    let said = String::from_utf8_lossy(&merged.stdout);
    let tree = said.split('\0').next().unwrap_or_default();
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
