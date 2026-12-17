//! A tree's files as they stand, asked of a git apart from the tree's own
//! repository (`archived.rs`).
//!
//! In the tree's own, a diff or a status reads a file whose time moved
//! through the clean filter its config and attributes name, asks the
//! watcher its config names what changed, and runs its hook once the
//! index is written, as the person, outside the fence of the session
//! that wrote them: no setting given ahead of it takes a filter away,
//! since the attributes pick it by any name. So each is asked of a git of
//! the run's own that borrows the tree's objects and a copy of its index,
//! reads none of its config and no attributes at all, and never asks a
//! submodule's repository anything. Each file is compared byte for byte,
//! so a tree whose attributes change what git stores of a file reads as
//! changed.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{Borrowed, Run, cones, copied, in_git_dir, opened, setting, shared_indexes};

/// The files of one git tree, read in a folder of the run's own in the
/// scratch, which is gone when this is dropped.
pub struct Files {
    top: PathBuf,
    borrowed: Borrowed,
    /// The copy of the tree's index git reads them by.
    index: PathBuf,
    /// The tree's sparse settings, given ahead of what's asked.
    sparse: Vec<&'static str>,
    run: Run,
}

impl Files {
    /// Those of the git tree `top`, read in `scratch`, or why they can't
    /// be.
    pub fn new(top: &Path, scratch: &Path) -> Result<Self, String> {
        let run = Run::new(scratch)?;
        match lent(top, &run) {
            Ok((borrowed, index, sparse)) => Ok(Self {
                top: top.to_owned(),
                borrowed,
                index,
                sparse,
                run,
            }),
            Err(why) => {
                run.gone();
                Err(why)
            }
        }
    }

    /// git reading the tree's files by the copy of its index, in the
    /// repository that borrows its objects.
    fn git(&self) -> Command {
        let mut command = self.borrowed.git();
        command
            .args(&self.sparse)
            .current_dir(&self.top)
            .env("GIT_WORK_TREE", &self.top)
            .env("GIT_INDEX_FILE", &self.index)
            .env("GIT_ATTR_SOURCE", self.borrowed.empty);
        command
    }

    /// Whether the files are the commit `head`'s. No submodule is read,
    /// and that's said to the diff itself: said as a setting, the tree's
    /// `.gitmodules` takes it back, and git then asks the submodule's own
    /// repository, which runs what that one's config names.
    pub fn unchanged(&self, head: &str) -> Result<bool, String> {
        let diffed = self
            .git()
            .args([
                "diff",
                "--quiet",
                "--ignore-submodules=all",
                "--no-ext-diff",
                "--no-textconv",
                head,
                "--",
            ])
            .status();
        match diffed.map(|status| status.code()) {
            Ok(Some(0)) => Ok(true),
            Ok(Some(1)) => Ok(false),
            _ => Err("couldn't tell whether it has changes".to_owned()),
        }
    }

    /// The files that aren't the commit `base`'s, committed since or not,
    /// each from the tree's top. A submodule is one where its commit
    /// moved, which the tree's own files say; its repository isn't asked.
    pub fn changed_from(&self, base: &str) -> Result<Vec<String>, String> {
        let listed = self
            .git()
            .args([
                "diff",
                "--name-only",
                "--ignore-submodules=dirty",
                "--no-ext-diff",
                "--no-textconv",
                base,
                "--",
            ])
            .output()
            .ok()
            .filter(|listed| listed.status.success())
            .ok_or("couldn't list what it changes")?;
        Ok(String::from_utf8_lossy(&listed.stdout)
            .lines()
            .map(str::to_owned)
            .collect())
    }

    /// Whether git tracks every file here it isn't told to ignore, by
    /// the tree's `.gitignore` files, its git folder's list and the
    /// person's own.
    pub fn all_tracked(&self) -> Result<bool, String> {
        let others = self
            .git()
            .args([
                "ls-files",
                "--others",
                "--exclude-standard",
                "--directory",
                "--no-empty-directory",
            ])
            .output()
            .ok()
            .filter(|others| others.status.success())
            .ok_or("couldn't list the files git doesn't track")?;
        Ok(others.stdout.is_empty())
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.run.dir);
    }
}

/// What reading the git tree `top`'s files takes, made in `run`'s folder:
/// the repository that borrows its objects, a copy of its index, and its
/// sparse settings.
fn lent(top: &Path, run: &Run) -> Result<(Borrowed, PathBuf, Vec<&'static str>), String> {
    let borrowed =
        Borrowed::new(top, run).ok_or("couldn't borrow its objects to read its changes")?;
    let own = in_git_dir(top, None, "index")
        .map_err(|error| format!("has no index to read its changes by: {error}"))?;
    let index = run.dir.join("index");
    copied(own, &index).map_err(|error| format!("couldn't copy its index: {error}"))?;
    // A split index keeps most of its entries in a shared file beside it,
    // which git looks for beside the index it's given too.
    for shared in shared_indexes(top) {
        in_git_dir(top, None, &shared)
            .and_then(|file| copied(file, &run.dir.join(&shared)))
            .map_err(|error| format!("couldn't copy its split index's {shared}: {error}"))?;
    }
    let info = borrowed.dir.join("info");
    fs::create_dir_all(&info).map_err(|error| format!("couldn't make its info: {error}"))?;
    // The list of files git ignores in this tree alone names files and
    // runs nothing; without it, each would read as one git doesn't track.
    // It's beside the objects, in the folder every worktree shares.
    if let Ok(own) = opened(&borrowed.objects.with_file_name("info"), "exclude") {
        copied(own, &info.join("exclude"))
            .map_err(|error| format!("couldn't copy its list of ignored files: {error}"))?;
    }
    // Without the tree's cones and sparse settings, git expands a sparse
    // index to every file of HEAD before it diffs, reading each tree
    // outside the cones: in a large repository that's minutes and
    // gigabytes. Cone mode's own file names folders alone, and nothing in
    // it runs. Whether the index is kept sparse is the tree's own say,
    // since git can't make a split index sparse.
    let mut sparse: Vec<&str> = Vec::new();
    if cones(top)?.is_some() {
        let text = super::sparse_file(top)
            .map_err(|why| format!("is sparse, but its sparse file {why}"))?;
        fs::write(info.join("sparse-checkout"), text)
            .map_err(|error| format!("couldn't copy its sparse file: {error}"))?;
        sparse = vec![
            "-c",
            "core.sparseCheckout=true",
            "-c",
            "core.sparseCheckoutCone=true",
            "-c",
            if setting(top, "index.sparse")? {
                "index.sparse=true"
            } else {
                "index.sparse=false"
            },
        ];
    }
    Ok((borrowed, index, sparse))
}
