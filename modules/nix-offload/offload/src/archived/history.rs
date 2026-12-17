//! The repository `ask` fetches origin's main into and bundles from,
//! apart from the tree's own (`gate/ask.rs`).
//!
//! In the tree's own, a fetch reaches its remote by what the tree's
//! config names: an address rewritten to a program's, the program that
//! runs ssh or answers for the far side, a helper that gives a
//! credential, each run as the person, outside the fence of the session
//! that wrote them. No list of settings given ahead of it names them
//! all, and a fetch told to read no config couldn't reach the remote as
//! the person does. So origin's main is fetched into a repository of the
//! run's own, by the person's git with the person's config and the
//! machine's, which reads nothing of the tree's but the objects it
//! borrows and the commits its references name, said to the remote as
//! ones it has. What's fetched stays here: nothing is written among the
//! tree's objects or its references, so the tree's own record of
//! origin's main is left as it was. The commits past main are counted
//! and bundled here too, where the fetched ones are, with no config at
//! all.

use std::path::Path;
use std::process::{Command, Stdio};

use super::Borrowing;
use crate::changed::itself::GITS;

/// The reference that names what's fetched here, which is no branch's,
/// so the head a bundle names stays the commit it's told.
const THEIRS: &str = "refs/theirs/head";

/// A repository of an ask's own in the scratch, which borrows the tree's
/// objects; its folder is gone when it's dropped.
pub struct History {
    own: Borrowing,
}

impl History {
    /// One for the git tree `top`, in a folder of its own in `scratch`,
    /// or why not.
    pub fn new(top: &Path, scratch: &Path) -> Result<Self, String> {
        Borrowing::new(top, scratch, "a fetch").map(|own| Self { own })
    }

    /// The commit `branch` names at `url`, fetched here, or what git
    /// said. It's the person's git, rather than the store's, that
    /// fetches, since their config may name a helper only theirs has;
    /// the caller's environment says nothing of where a repository is.
    pub fn fetched(&self, url: &str, branch: &str) -> Result<String, String> {
        let mut command = Command::new("git");
        for name in GITS {
            command.env_remove(name);
        }
        let output = command
            .arg("--git-dir")
            .arg(&self.own.borrowed.dir)
            .args([
                "fetch",
                "--quiet",
                "--no-tags",
                "--no-recurse-submodules",
                "--no-auto-maintenance",
                "--no-write-fetch-head",
                "--end-of-options",
            ])
            .arg(url)
            .arg(format!("+refs/heads/{branch}:{THEIRS}"))
            .current_dir(&self.own.borrowed.dir)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| format!("git couldn't start: {error}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        self.said(&["rev-parse", "--verify", &format!("{THEIRS}^{{commit}}")])
    }

    /// How many commits `commit` has past `base`, or what git said.
    pub fn past(&self, base: &str, commit: &str) -> Result<u64, String> {
        let counted = self.said(&["rev-list", "--count", &format!("{base}..{commit}")])?;
        counted
            .parse()
            .map_err(|_| format!("git counted {counted}"))
    }

    /// The commits `commit` has past `base`, as a bundle at `file` whose
    /// one head is named HEAD, as `answer` fetches it, or what git said.
    pub fn bundled(&self, base: &str, commit: &str, file: &Path) -> Result<(), String> {
        // git here stands in this repository's folder, so a file named
        // from where the run stands is named whole first.
        let file = std::path::absolute(file).map_err(|error| error.to_string())?;
        self.said(&["update-ref", "--no-deref", "HEAD", commit])?;
        self.said(&[
            "bundle",
            "create",
            "--quiet",
            &file.to_string_lossy(),
            &format!("{base}..HEAD"),
        ])?;
        Ok(())
    }

    /// git's answer to `arguments` here, trimmed, read with no config,
    /// or what it said.
    fn said(&self, arguments: &[&str]) -> Result<String, String> {
        let output = self
            .own
            .borrowed
            .git()
            .args(arguments)
            .stderr(Stdio::piped())
            .output()
            .map_err(|error| format!("git couldn't start: {error}"))?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
        }
    }
}
