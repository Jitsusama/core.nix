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
//! file as text, whatever the tree says of it.

use std::fs;
use std::path::Path;

use super::{Borrowed, Run};
use crate::there;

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
        match Borrowed::new(top, &run) {
            Some(borrowed) => Ok(Self { borrowed, run }),
            None => {
                run.gone();
                Err("couldn't lend its objects to a merge".to_owned())
            }
        }
    }

    /// git's answer to `arguments` here, trimmed, with `vars` set as
    /// well, or none when it fails.
    pub fn said(&self, arguments: &[&str], vars: &[(&str, &str)]) -> Option<String> {
        let output = self
            .borrowed
            .git()
            .env("GIT_OBJECT_DIRECTORY", &self.borrowed.objects)
            .env("GIT_ATTR_SOURCE", there::EMPTY_TREE)
            .envs(vars.iter().copied())
            .args(arguments)
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }
}

impl Drop for Apart {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.run.dir);
    }
}
