//! Whether a path a change took away is still named in what its merge
//! lands, by a file main has moved since the change passed.
//!
//! A head behind main merges on its own pass where git merges the two
//! with no conflict (`once.rs`). One break of that reads off git
//! alone: the change took a path away, and a file main moved names it,
//! read by a check the change's pass never named. Until 12 December
//! any path taken away ended that say, named or not, and the head took
//! main in: its gate and VM tests again, half an hour in which main
//! moved again. That day two such heads were merged by hand with the
//! rule on main off: one that brought a crate into the tree, and one
//! that took 64 files of two sites away while main moved 69 files,
//! none naming one once merged.
//!
//! What is read is what lands that the pass never saw. The pass may be
//! an earlier commit's of the same change, cut from an older main and
//! made again over a newer one with no run since: what main moved
//! between the two is in the head's own tree, and judged by nobody.
//! So the files are those that differ between the commit that passed
//! and the tree git merges the head and main into, and those that
//! differ between the head and that tree, each by the name it lands
//! under: main's moves as the merge lays them, so a file main changed
//! that the head renamed is read where it lands, and one the head
//! mended on its own side holds the mended line. Each is read whole in
//! that tree. A file in neither list is as the pass had it.
//!
//! A name is looked for as the tree spells one (`spellings`): the path
//! whole from the root; the way from the reading file's own folder,
//! up through `../` or down with `./` or without; and a file's bare
//! name where the two share a folder, with its ending or, of a QML
//! or Python file, without, as a type or a module is named. A folder
//! none of whose files is left in the merged tree is taken away too,
//! and so is one whose `default.nix` went, which Nix reads the folder
//! as: each is looked for the same ways but for its bare name, which
//! is a word. Each is a plain search of the text, so a longer path or
//! word holding one is read as naming it: the say ends, and the head
//! is weighed as it was before. What it doesn't find: Rust's `mod
//! NAME;`, a name built of parts, a type or module named from another
//! folder, and a path named from a third folder. The net judges those
//! after the merge, as it does everything two changes make together.
//!
//! Whatever git doesn't say ends the say: what the change took away,
//! the merged tree, what differs in it, its folders, or a file's text.

use std::collections::BTreeSet;
use std::path::Path;

/// How many paths `commit`'s change took away since it parted from
/// `main`, in the repository at `repo`, where nothing that lands in
/// `merged`, the tree git makes of the two, and that the pass at
/// `checked` never saw names one: none taken away is such a count
/// too. Else why the pass isn't left standing: the file that names
/// one and the path, or what git didn't say.
pub fn unnamed(
    repo: &Path,
    main: &str,
    (commit, checked): (&str, &str),
    merged: Option<&str>,
) -> Result<usize, String> {
    let gone = super::overlap::parted(repo, main, commit, true)
        .ok_or("git didn't say what the change took away")?;
    if gone.is_empty() {
        return Ok(0);
    }
    let tree = merged.ok_or(
        "the change took paths away and git made no tree of its merge to read for their names",
    )?;
    // The pass's own commit first, then the head: one list where the
    // head is the commit that passed.
    let mut landed = BTreeSet::new();
    for seen in [checked, commit] {
        let differs = [
            "diff",
            "--name-only",
            "--no-renames",
            "-z",
            seen,
            tree,
            "--",
        ];
        landed.extend(nul_ended(&crate::said_at(repo, &differs)?));
    }
    // From the top, wherever in the tree this is asked: without it git
    // lists the asking folder's own, and each folder over a path taken
    // away would read as left empty.
    let kept = nul_ended(&crate::said_at(
        repo,
        &[
            "ls-tree",
            "--full-tree",
            "-r",
            "-d",
            "--name-only",
            "-z",
            tree,
        ],
    )?);
    let folders = stood_for(&gone, &folders_gone(&gone, &kept));
    for file in &landed {
        let text = super::text_at(repo, tree, file).map_err(|why| {
            format!("{why}; so {file} is taken as naming a path the change took away")
        })?;
        if let Some(path) = named_in(&text, file, &gone, &folders) {
            return Err(format!(
                "{file}, as it lands with what origin's main has moved, names {path}, which \
                 the change took away"
            ));
        }
    }
    Ok(gone.len())
}

/// The names in what git `said`, each ended by a NUL.
fn nul_ended(said: &str) -> Vec<String> {
    said.split('\0')
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The folders over the paths in `gone` that are not among `kept`, the
/// folders the merged tree has: each lost every file it held.
fn folders_gone(gone: &[String], kept: &[String]) -> Vec<String> {
    let kept: BTreeSet<&str> = kept.iter().map(String::as_str).collect();
    let mut folders = BTreeSet::new();
    for path in gone {
        let mut over = path.as_str();
        while let Some((folder, _)) = over.rsplit_once('/') {
            if kept.contains(folder) || !folders.insert(folder) {
                break;
            }
            over = folder;
        }
    }
    folders.into_iter().map(str::to_owned).collect()
}

/// Each folder a name may stand for, with the path taken away that it
/// stands for: each of `emptied`, itself, and the folder of each
/// `default.nix` among `gone`, which Nix reads the folder as.
fn stood_for(gone: &[String], emptied: &[String]) -> Vec<(String, String)> {
    let defaults = gone.iter().filter_map(|path| {
        let folder = path.strip_suffix("/default.nix")?;
        Some((folder.to_owned(), path.clone()))
    });
    emptied
        .iter()
        .map(|folder| (folder.clone(), folder.clone()))
        .chain(defaults)
        .collect()
}

/// The first of `gone`, the files a change took away, or of the paths
/// `folders` stand for, that `text`, the file at `file`, names.
fn named_in<'a>(
    text: &str,
    file: &str,
    gone: &'a [String],
    folders: &'a [(String, String)],
) -> Option<&'a String> {
    let names = |path: &String, bare: bool| {
        spellings(file, path, bare)
            .iter()
            .any(|spelling| super::holds(text, spelling))
    };
    gone.iter().find(|path| names(path, true)).or_else(|| {
        folders
            .iter()
            .find(|(folder, _)| names(folder, false))
            .map(|(_, path)| path)
    })
}

/// The ways the file at `file` may spell `path`: whole from the root,
/// and from its own folder, up through `../` or down with `./` before
/// it or nothing. A name of one part straight in that folder is given
/// without `./` only where `bare`, as a file's is and a folder's, a
/// word, is not; a QML or Python file's is given without its ending
/// too, as the type or the module a file beside it names.
fn spellings(file: &str, path: &str, bare: bool) -> Vec<String> {
    let mut spellings = vec![path.to_owned()];
    let folder: Vec<&str> = file
        .rsplit_once('/')
        .map_or(Vec::new(), |(folder, _)| folder.split('/').collect());
    if folder.is_empty() {
        // From the root, the way down is the path whole.
        spellings.push(format!("./{path}"));
        return spellings;
    }
    let parts: Vec<&str> = path.split('/').collect();
    let shared = folder
        .iter()
        .zip(&parts)
        .take_while(|(ours, theirs)| ours == theirs)
        .count();
    let rest = parts.get(shared..).unwrap_or_default().join("/");
    if rest.is_empty() {
        return spellings;
    }
    let ups = folder.len() - shared;
    if ups > 0 {
        spellings.push(format!("{}{rest}", "../".repeat(ups)));
        return spellings;
    }
    spellings.push(format!("./{rest}"));
    if bare && !rest.contains('/') {
        let stem = [".qml", ".py"]
            .iter()
            .find_map(|ending| rest.strip_suffix(ending));
        spellings.extend(stem.map(str::to_owned));
    }
    if bare || rest.contains('/') {
        spellings.push(rest);
    }
    spellings
}

#[cfg(test)]
mod tests;
