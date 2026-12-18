//! The local backup repository and the git plumbing it's built with.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fmt::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::error::{Doing, Error, Result};
use crate::run::{Tool, Tools};
use crate::scratch::Scratch;

pub const BRANCH: &str = "refs/heads/main";
const FILE_MODE: &str = "100644";
pub const ZERO: &str = "0000000000000000000000000000000000000000";

// How many packs git keeps before folding them into one, with deltas, so a
// day or so of hourly packs each holding a whole memory dump is the most the
// repository carries.
const PACK_LIMIT: u32 = 24;

// The most git tries to store as a delta of another object. Records stay
// far below it, the largest a few MB; sealed pieces reach 16 MiB and never
// delta, being ciphertext, yet searching them for deltas took most of a
// fold's time and memory.
const DELTA_LIMIT: &str = "core.bigFileThreshold=8m";

/// A bare backup repository, bare because the records stay where pi writes
/// them. Each tree is built straight from blobs in a scratch index.
#[derive(Debug, Clone)]
pub struct Repository {
    git_dir: PathBuf,
    tools: Tools,
}

impl Repository {
    /// The repository at `git_dir`, which needn't exist yet.
    pub fn new(git_dir: &Path, tools: &Tools) -> Repository {
        Repository {
            git_dir: git_dir.to_owned(),
            tools: tools.clone(),
        }
    }

    pub fn git_dir(&self) -> &Path {
        &self.git_dir
    }

    pub fn tools(&self) -> &Tools {
        &self.tools
    }

    /// git, run on the repository.
    pub fn command<I, S>(&self, args: I) -> Tool
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut git_dir = std::ffi::OsString::from("--git-dir=");
        git_dir.push(&self.git_dir);
        self.tools.tool("git").arg(git_dir).args(args)
    }

    /// Run git on the repository and return what it printed, as text,
    /// failing when it does.
    pub fn git<I, S>(&self, args: I) -> Result<String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.command(args).text()
    }

    /// Make the repository when it isn't there yet.
    pub fn ensure(&self) -> Result<()> {
        if self.git_dir.join("HEAD").exists() {
            return Ok(());
        }
        if let Some(parent) = self.git_dir.parent() {
            std::fs::create_dir_all(parent).doing(|| format!("making {}", parent.display()))?;
        }
        self.tools
            .tool("git")
            .args(["init", "--quiet", "--bare", "--initial-branch=main"])
            .arg(&self.git_dir)
            .showing_output()
            .showing_errors()
            .output()
            .map(drop)
    }

    /// The commit a ref names, or None when the repository doesn't hold it.
    pub fn rev(&self, reference: &str) -> Result<Option<String>> {
        match self.git(["rev-parse", "--verify", "--quiet", reference]) {
            Ok(commit) => Ok(Some(commit.trim().to_owned())),
            Err(Error::Failed(_)) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// The backup branch's commit, or None before the first backup.
    pub fn head(&self) -> Result<Option<String>> {
        self.rev(BRANCH)
    }

    /// A commit's files by path, each with its blob, or none for no commit.
    ///
    /// A tree can hold a commit where a file would be, as a checkout kept
    /// inside another is. The backup writes none, so a commit that holds
    /// one is refused here, before a restore has written anything, rather
    /// than failing as its blob is read, some quests already in place.
    pub fn blobs(&self, rev: Option<&str>) -> Result<BTreeMap<String, String>> {
        let Some(rev) = rev else {
            return Ok(BTreeMap::new());
        };
        let listing = self.git(["ls-tree", "-r", "-z", rev])?;
        let mut blobs = BTreeMap::new();
        for entry in listing.split('\0').filter(|entry| !entry.is_empty()) {
            let unexpected = || Error::Unexpected(format!("git ls-tree listed {entry:?}"));
            let (meta, path) = entry.split_once('\t').ok_or_else(unexpected)?;
            let mut words = meta.split_whitespace().skip(1);
            let kind = words.next().ok_or_else(unexpected)?;
            let blob = words.next().ok_or_else(unexpected)?;
            if kind != "blob" {
                return Err(Error::Refused(format!(
                    "the backup holds {path:?}, which is a {kind} and no file. No backup this \
                     program made holds one, and others may be able to push to the remote, so \
                     find where this chain came from before restoring from it"
                )));
            }
            blobs.insert(path.to_owned(), blob.to_owned());
        }
        Ok(blobs)
    }

    /// What a blob holds.
    pub fn read(&self, blob: &str) -> Result<Vec<u8>> {
        self.command(["cat-file", "blob", blob]).output()
    }

    /// Store files as blobs, returning their ids in the same order.
    ///
    /// git reads the paths a line each, so a path holding a line break is
    /// refused, and an answer that isn't one id for each path is too: either
    /// would put each id after it beside the wrong file.
    pub fn store_files(&self, paths: &[&Path]) -> Result<Vec<String>> {
        if paths.is_empty() {
            return Ok(Vec::new());
        }
        let mut listing = Vec::new();
        for path in paths {
            let bytes = path.as_os_str().as_bytes();
            if bytes.contains(&b'\n') {
                return Err(Error::Unexpected(format!(
                    "{} has a line break in its name, which git can't be given",
                    path.display()
                )));
            }
            listing.extend_from_slice(bytes);
            listing.push(b'\n');
        }
        let stored = self
            .command(["hash-object", "-w", "--no-filters", "--stdin-paths"])
            .input(listing)
            .text()?;
        let ids: Vec<String> = stored.split_whitespace().map(str::to_owned).collect();
        if ids.len() != paths.len() {
            return Err(Error::Unexpected(format!(
                "git hash-object gave {} ids for {} files",
                ids.len(),
                paths.len()
            )));
        }
        Ok(ids)
    }

    /// The id bytes would have as a blob, storing nothing: for what may
    /// never be committed, as a memory dump held back is each hour, whose
    /// every copy would otherwise be written out and left loose.
    pub fn hash_bytes(&self, data: &[u8]) -> Result<String> {
        let hashed = self
            .command(["hash-object", "--stdin"])
            .input(data)
            .text()?;
        Ok(hashed.trim().to_owned())
    }

    /// Store bytes as a blob, returning its id.
    pub fn store_bytes(&self, data: &[u8]) -> Result<String> {
        let stored = self
            .command(["hash-object", "-w", "--stdin"])
            .input(data)
            .text()?;
        Ok(stored.trim().to_owned())
    }

    /// Write a tree holding each blob at its path, returning the tree's id.
    pub fn write_tree(&self, blobs: &BTreeMap<String, String>) -> Result<String> {
        let scratch = Scratch::new()?;
        let index = scratch.join("index");
        let mut entries = String::new();
        for (path, blob) in blobs {
            let _ = write!(entries, "{FILE_MODE} {blob}\t{path}\0");
        }
        self.command(["update-index", "--add", "-z", "--index-info"])
            .env("GIT_INDEX_FILE", &index)
            .input(entries)
            .output()?;
        let tree = self
            .command(["write-tree"])
            .env("GIT_INDEX_FILE", &index)
            .text()?;
        Ok(tree.trim().to_owned())
    }

    /// Whether one commit is in another's history: false when this
    /// repository doesn't even hold it.
    pub fn is_ancestor(&self, ancestor: &str, descendant: &str) -> Result<bool> {
        let finished = self
            .command(["merge-base", "--is-ancestor", ancestor, descendant])
            .finish()?;
        Ok(finished.status.success())
    }

    /// A commit's tree.
    pub fn tree_of(&self, rev: &str) -> Result<String> {
        Ok(self
            .git(["rev-parse", &format!("{rev}^{{tree}}")])?
            .trim()
            .to_owned())
    }

    /// Make a commit of a tree on its parent, if it has one, moving no ref.
    pub fn commit_tree(&self, tree: &str, parent: Option<&str>, message: &str) -> Result<String> {
        // Never signed. Signing would tie an hourly background job to each
        // machine's interactive signing key (a YubiKey's OpenPGP on the Mac,
        // a TPM agent's socket here) and fail when that changes, while
        // nothing reads the signatures: a restore can't check them. So
        // nothing vouches for a bundle on a remote others can push to, as
        // a machine's may be (home.nix).
        let mut args = vec!["commit-tree", "--no-gpg-sign", tree, "-m", message];
        if let Some(parent) = parent {
            args.extend(["-p", parent]);
        }
        Ok(self.git(args)?.trim().to_owned())
    }

    /// Pack what this run wrote, where it wrote history (`wrote`), and let
    /// git fold the packs together now and then. Plumbing never does
    /// either, and an hour's commit would otherwise leave every record it
    /// changed loose. A run that wrote no history has nothing new a pack
    /// would take, since a pack takes only what a ref reaches, so it is
    /// spared the walk; git is still asked whether a fold is due, which
    /// costs it a look at one folder. What a run that committed and then
    /// failed left loose waits for the next run that writes history.
    ///
    /// A fold drops at once what no commit reaches, as an old chain's pieces
    /// after a checkpoint, rather than keeping it two weeks beside the
    /// chain, since every run holds the repository's lock and nothing else
    /// writes to it.
    pub fn maintain(&self, wrote: bool) -> Result<()> {
        if wrote {
            self.git(["-c", DELTA_LIMIT, "repack", "-d", "-q"])?;
        }
        self.git([
            "-c",
            DELTA_LIMIT,
            "-c",
            "gc.pruneExpire=now",
            "-c",
            "gc.autoDetach=false",
            "-c",
            &format!("gc.autoPackLimit={PACK_LIMIT}"),
            "gc",
            "--auto",
            "--quiet",
        ])?;
        Ok(())
    }

    /// Commit a tree onto the backup branch, moving it only from the parent
    /// given.
    pub fn commit(&self, tree: &str, parent: Option<&str>, message: &str) -> Result<String> {
        let commit = self.commit_tree(tree, parent, message)?;
        self.git(["update-ref", BRANCH, &commit, parent.unwrap_or(ZERO)])?;
        Ok(commit)
    }

    /// Move several refs at once, or none of them: each to its new commit,
    /// from the old one it names, or from nothing.
    pub fn update_refs(&self, updates: &[(&str, &str, Option<&str>)]) -> Result<()> {
        let mut script = String::new();
        for (reference, new, old) in updates {
            let _ = writeln!(script, "update {reference} {new} {}", old.unwrap_or(ZERO));
        }
        self.command(["update-ref", "--stdin"])
            .input(script)
            .output()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Scene, write};

    #[test]
    fn files_are_stored_as_blobs_in_the_order_given() {
        let scratch = Scratch::new().unwrap();
        let repository = Repository::new(&scratch.join("r.git"), &Tools::inherited());
        repository.ensure().unwrap();
        let one = write(&scratch.join("one"), "one\n");
        let two = write(&scratch.join("two"), "two\n");

        let ids = repository.store_files(&[&two, &one]).unwrap();

        assert_eq!(repository.read(&ids[0]).unwrap(), b"two\n");
        assert_eq!(repository.read(&ids[1]).unwrap(), b"one\n");
    }

    #[test]
    fn a_file_with_a_line_break_in_its_name_is_refused_rather_than_misfiled() {
        let scratch = Scratch::new().unwrap();
        let repository = Repository::new(&scratch.join("r.git"), &Tools::inherited());
        repository.ensure().unwrap();
        let broken = write(&scratch.join("two\nlines"), "broken\n");
        let plain = write(&scratch.join("plain"), "plain\n");

        let refused = repository.store_files(&[&broken, &plain]).unwrap_err();

        assert!(refused.to_string().contains("line break"), "{refused}");
    }

    /// A repository with its own config, out of the git config of whoever
    /// runs the tests.
    fn repository(scene: &Scene) -> Repository {
        let repository = Repository::new(&scene.repo, &scene.tools);
        repository.ensure().unwrap();
        repository
    }

    /// Commit blobs onto the backup branch as each in a file of its own.
    fn commit_blobs(repository: &Repository, blobs: &[&str]) {
        let tree = repository
            .write_tree(
                &blobs
                    .iter()
                    .enumerate()
                    .map(|(number, blob)| (format!("{number}"), (*blob).to_owned()))
                    .collect(),
            )
            .unwrap();
        let parent = repository.head().unwrap();
        repository
            .commit(&tree, parent.as_deref(), "blobs")
            .unwrap();
    }

    #[test]
    fn a_tree_entry_that_is_no_file_is_refused_rather_than_read_as_one() {
        let scene = Scene::new();
        let repository = repository(&scene);
        let index = scene.root().join("index");
        // A commit where a file would be, as a checkout inside another's is
        // kept: nothing the backup writes, and no blob to read.
        repository
            .command(["update-index", "--add", "-z", "--index-info"])
            .env("GIT_INDEX_FILE", &index)
            .input(format!("160000 {}\tquests/inner\0", "1".repeat(40)))
            .output()
            .unwrap();
        let tree = repository
            .command(["write-tree"])
            .env("GIT_INDEX_FILE", &index)
            .text()
            .unwrap();
        let commit = repository.commit(tree.trim(), None, "forged").unwrap();

        let refused = repository.blobs(Some(&commit)).unwrap_err();

        assert!(
            matches!(&refused, Error::Refused(why) if why.contains("quests/inner")),
            "{refused}"
        );
    }

    #[test]
    fn a_hook_laid_in_the_repository_is_not_run_as_its_branch_moves() {
        use std::os::unix::fs::PermissionsExt;
        let scene = Scene::new();
        let repository = repository(&scene);
        let ran = scene.root().join("ran");
        let hook = write(
            &scene.repo.join("hooks/reference-transaction"),
            format!("#!/bin/sh\ntouch '{}'\n", ran.display()),
        );
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
        let kept = repository.store_bytes(b"kept\n").unwrap();

        commit_blobs(&repository, &[&kept]);

        assert!(
            repository.head().unwrap().is_some(),
            "the branch didn't move, so nothing asked git for the hook"
        );
        assert!(!ran.exists(), "git ran the hook laid in its repository");
    }

    #[test]
    fn test_folding_the_packs_keeps_nothing_no_commit_reaches() {
        let scene = Scene::new();
        let repository = repository(&scene);
        let kept = repository.store_bytes(b"kept\n").unwrap();
        commit_blobs(&repository, &[&kept]);
        for number in 0..=PACK_LIMIT {
            let blob = repository
                .store_bytes(format!("{number}\n").as_bytes())
                .unwrap();
            commit_blobs(&repository, &[&kept, &blob]);
            repository.git(["repack", "-d", "-q"]).unwrap();
        }
        let lost = repository.store_bytes(b"an old chain's piece\n").unwrap();

        repository.maintain(true).unwrap();

        assert_eq!(repository.read(&kept).unwrap(), b"kept\n");
        assert!(
            repository.git(["cat-file", "-e", &lost]).is_err(),
            "git kept {lost}, which nothing reaches"
        );
    }

    #[test]
    fn test_packs_a_piece_too_big_to_delta_whole() {
        let scene = Scene::new();
        let repository = repository(&scene);
        let piece: Vec<u8> = (0..9 * 1024 * 1024u32)
            .map(|index| u8::try_from(index.wrapping_mul(7) % 251).unwrap())
            .collect();
        let first = repository.store_bytes(&piece).unwrap();
        let second = repository
            .store_bytes(&[piece.as_slice(), b"!"].concat())
            .unwrap();
        commit_blobs(&repository, &[&first, &second]);

        repository.maintain(true).unwrap();

        let pack = std::fs::read_dir(scene.repo.join("objects/pack"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.extension().is_some_and(|extension| extension == "idx"))
            .unwrap();
        let listing = repository
            .git(["verify-pack", "-v", &pack.to_string_lossy()])
            .unwrap();
        let deltas: Vec<&str> = listing
            .lines()
            .filter(|line| line.starts_with(&first) || line.starts_with(&second))
            .filter(|line| line.split_whitespace().count() > 5)
            .collect();
        assert!(deltas.is_empty(), "{deltas:?}");
    }
}
