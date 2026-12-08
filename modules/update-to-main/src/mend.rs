//! What root's copy lacks of a main's folder it holds the commit of, and
//! the filling of it from the host's API. A checkout can hold a commit
//! without every object under it: on 7 December the Mac's held main's
//! commit but not every file in its folder, so each update's unpack failed
//! at git's archive with "invalid object", and on 8 December it lacked the
//! folder's own tree ("unable to read tree"). Root's copy is looked through
//! first, a tree at a time, so the host's token is asked for only where
//! something lacks. Each tree and file written is checked against the id
//! its tree names, as a read of main's head checks them.

use crate::config::Config;
use crate::git::{self, Repo};
use crate::read::{Host, fill};
use crate::run::{self, Failure};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::path::Path;

/// Writes to root's copy whatever of the folder's tree `top` it holds only
/// in part, from the host's API, asked with the token `token` gives, and
/// says how many objects it wrote.
pub fn mend(
    config: &Config,
    api: &str,
    token: impl FnOnce() -> Result<String, Failure>,
    top: &str,
) -> Result<usize, Failure> {
    let repo = Repo::main(config);
    let work = config.reads().join(".mend");
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| Failure::new(format!("{}: {e}", work.display())))?;
    let looked = lacking(&repo, &work, top);
    let _ = fs::remove_dir_all(&work);
    let (trees, blobs) = looked?;
    if trees.is_empty() && blobs.is_empty() {
        return Ok(0);
    }
    let token = token()?;
    let host = Host::new(config, api, &token)?;
    for tree in &trees {
        fill(&host, tree)?;
    }
    host.write_blobs(&blobs)?;
    Ok(trees.len() + blobs.len())
}

/// The trees and the files under `top` that root's copy can't read, found
/// a level at a time from the trees it can. A tree it lacks is given whole,
/// since nothing under it can be listed here, and so is `top` itself where
/// its parent names it but root's copy lacks it.
fn lacking(repo: &Repo, work: &Path, top: &str) -> Result<(Vec<String>, Vec<String>), Failure> {
    let gone = absent_from(repo, work, &[top.to_owned()])?;
    if !gone.is_empty() {
        return Ok((gone, Vec::new()));
    }
    let mut lost = Vec::new();
    let mut files = BTreeSet::new();
    let mut level = vec![top.to_owned()];
    while !level.is_empty() {
        let mut next = Vec::new();
        for tree in &level {
            let listed = run::output(
                git::git(repo),
                "looking through main's folder in root's copy",
                ["ls-tree", tree.as_str()],
            )?;
            for line in listed.lines() {
                let about = line.split_once('\t').map_or(line, |(about, _)| about);
                match about.split(' ').collect::<Vec<_>>()[..] {
                    [_, "tree", id] => next.push(id.to_owned()),
                    [_, "blob", id] => {
                        files.insert(id.to_owned());
                    }
                    _ => {}
                }
            }
        }
        next.sort();
        next.dedup();
        let gone = absent_from(repo, work, &next)?;
        next.retain(|id| !gone.contains(id));
        lost.extend(gone);
        level = next;
    }
    let files = absent_from(repo, work, &files.into_iter().collect::<Vec<_>>())?;
    Ok((lost, files))
}

/// Of `ids`, those `repo` can't read, in their order, listed to git in a
/// file under `work`.
pub(crate) fn absent_from(
    repo: &Repo,
    work: &Path,
    ids: &[String],
) -> Result<Vec<String>, Failure> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let list = work.join("ids");
    fs::write(&list, ids.join("\n") + "\n")
        .map_err(|e| Failure::new(format!("{}: {e}", list.display())))?;
    let mut command = git::git(repo);
    command.stdin(File::open(&list).map_err(|e| Failure::new(e.to_string()))?);
    let said = run::output(
        command,
        "looking for main's folder in root's copy",
        ["cat-file", "--batch-check=%(objectname)"],
    )?;
    Ok(said
        .lines()
        .filter_map(|line| line.strip_suffix(" missing"))
        .map(str::to_owned)
        .collect())
}
