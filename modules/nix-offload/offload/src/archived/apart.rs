//! The repository a replay merges in, apart from the tree's own
//! (`replay.rs`).
//!
//! In the tree's own, a merge runs the merge driver its config and
//! attributes name for a file both sides changed, and with
//! `merge.renormalize` their filters, as the person, outside the fence of
//! the session that wrote them: no setting given ahead of it takes a
//! driver away, since the attributes pick it by any name. So the merge is
//! made in a repository of the run's own that borrows the tree's objects,
//! reads none of its config and no attributes at all, and merges every
//! file as text, whatever the tree says of it. A repository with no files
//! of its own reads attributes from nowhere but the tree it's told to,
//! and it's told the empty one, so that holds whatever a later git reads
//! them from where it's told nothing.
//!
//! Since 17 December a replay also reads here what main moved and the
//! lines of a module list, ahead of any merge, for the same reason: the
//! tree's config and attributes say what a diff prints and what makes it.

use std::fs;
use std::path::{Path, PathBuf};

use super::{Borrowed, Run};

/// A repository of a replay's own in the scratch. What git makes here is
/// written among the tree's own objects, where the bundle of a replay is
/// made; its folder is gone when it's dropped.
pub struct Apart {
    borrowed: Borrowed,
    run: Run,
}

impl Apart {
    /// One for the git tree `top`, in a folder of its own in `scratch`,
    /// or why not.
    pub fn new(top: &Path, scratch: &Path) -> Result<Self, String> {
        let run = Run::new(scratch)?;
        let Some(borrowed) = Borrowed::new(top, &run) else {
            run.gone();
            // Said before any merge is in sight: a replay reads what
            // moved here first (council on pull 14057, F36).
            return Err("couldn't lend its objects to a repository apart".to_owned());
        };
        Ok(Self { borrowed, run })
    }

    /// A file `name` in its folder, for what git here reads from one: a
    /// replay that's killed leaves it where the next run sweeps.
    pub fn file(&self, name: &str) -> PathBuf {
        self.run.dir.join(name)
    }

    /// git's answer to `arguments` here, trimmed, with `vars` set as
    /// well, or the code it failed with: none where it never ran or a
    /// signal ended it.
    pub fn said(&self, arguments: &[&str], vars: &[(&str, &str)]) -> Result<String, Option<i32>> {
        let output = self
            .borrowed
            .git()
            .env("GIT_OBJECT_DIRECTORY", &self.borrowed.objects)
            .env("GIT_ATTR_SOURCE", self.borrowed.empty)
            .envs(vars.iter().copied())
            .args(arguments)
            .output()
            .map_err(|_| None)?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        } else {
            Err(output.status.code())
        }
    }
}

impl Drop for Apart {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.run.dir);
    }
}
