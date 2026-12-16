//! The git clones in a shared quest's scratch, which cross as their remote
//! and branch rather than file by file.
//!
//! A clone copied file by file breaks when two machines write its `.git`
//! at once, and its worktrees name it by absolute path, so each machine
//! keeps a clone of its own, made from the same remote. One end says each
//! clone it holds; the other clones any it lacks, in a process of its own
//! the link never waits on, and never touches a folder that is already
//! there, so nothing a session did in a clone is lost.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread::{self, JoinHandle};

use serde::{Deserialize, Serialize};

use super::plain;

/// The most that is read of a clone's `config`, in bytes.
const CONFIG_MOST: u64 = 1 << 20;

/// The most that is read of a clone's `HEAD`, in bytes.
const HEAD_MOST: u64 = 4096;

/// A clone, as the other end can make it again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clone {
    /// Where its `origin` fetches from.
    pub remote: String,
    /// The branch it has checked out, or none where its head is detached.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
}

impl Clone {
    /// The clone at `folder`, as its `origin` and its head say it, or
    /// nothing where it has no `origin` to clone again from, or where its
    /// `.git` is a file, as a worktree's is, naming another clone.
    ///
    /// A clone in a shared scratch is a session's to lay, and a look
    /// reads it with its quest's ledger held. So its `.git` is opened
    /// as itself, and its `config` and `HEAD` each by one open that
    /// follows no link and waits on no pipe, judged by what was
    /// opened and read no further than a bound ([`plain`]): one
    /// whose `.git` is a link, or whose `config` or `HEAD` is no
    /// plain file or runs past its bound, is nothing here too.
    #[must_use]
    pub fn read(folder: &Path) -> Option<Self> {
        let git = plain::folder(&folder.join(".git")).ok()?;
        let config = plain::text_in(&git, "config", CONFIG_MOST).ok()??;
        let remote = origin(&config)?;
        let head = plain::text_in(&git, "HEAD", HEAD_MOST).ok()??;
        let branch = head
            .trim()
            .strip_prefix("ref: refs/heads/")
            .map(str::to_owned);
        Some(Self { remote, branch })
    }

    /// Whether another machine may clone this: a remote reached over the
    /// network, by `https://`, `ssh://` or `user@host:path`, and a branch
    /// git can't take for an option. A local path names the other machine's
    /// disk, and a transport such as `ext::` runs a command, so neither is.
    #[must_use]
    pub fn may_clone(&self) -> bool {
        let remote = self.remote.as_str();
        let networked = remote.starts_with("https://")
            || remote.starts_with("ssh://")
            || remote.split_once(':').is_some_and(|(at, path)| {
                at.contains('@')
                    && !at.contains('/')
                    && !path.starts_with(':')
                    && !at.starts_with('-')
            });
        networked
            && !remote.chars().any(char::is_whitespace)
            && self.branch.as_deref().is_none_or(|branch| {
                !branch.is_empty()
                    && !branch.starts_with('-')
                    && !branch.chars().any(char::is_whitespace)
            })
    }
}

/// The url of the `origin` remote in a git config's text.
fn origin(config: &str) -> Option<String> {
    let mut in_origin = false;
    for line in config.lines().map(str::trim) {
        if line.starts_with('[') {
            in_origin = line == "[remote \"origin\"]";
        } else if in_origin
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "url"
        {
            return Some(value.trim().to_owned());
        }
    }
    None
}

/// The clones this end is making, for those the other end holds.
#[derive(Default)]
pub struct Cloning {
    /// Each clone being made.
    making: Vec<Making>,
}

/// How much of what git says a failed clone's line keeps.
const WORDS_KEPT: u64 = 2048;

/// A clone being made.
struct Making {
    /// The folder it goes to.
    folder: PathBuf,
    /// The git making it.
    git: Child,
    /// What git says, read as it comes so a full pipe never stalls it, and
    /// kept for the line a failure says, which escapes it.
    words: Option<JoinHandle<String>>,
    /// How git ended, kept for one more look while its words are still
    /// being read.
    ended: Option<ExitStatus>,
}

impl Making {
    /// What git said, where its words have all been read.
    fn words(&mut self) -> Option<String> {
        self.words
            .take_if(|words| words.is_finished())
            .and_then(|words| words.join().ok())
    }
}

/// Reads what git says on its own thread, keeping the last of it, where
/// git says why it failed, and letting the rest go, so a clone that says
/// much is never stalled.
///
/// # Errors
///
/// When no thread can be started to read it.
fn heard(mut said: impl Read + Send + 'static) -> io::Result<JoinHandle<String>> {
    let keep = usize::try_from(WORDS_KEPT).unwrap_or(usize::MAX);
    thread::Builder::new().spawn(move || {
        let (mut kept, mut chunk) = (Vec::new(), [0; 4096]);
        loop {
            match said.read(&mut chunk) {
                Ok(0) => break,
                Ok(read) => kept.extend_from_slice(&chunk[..read]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
            if kept.len() > keep * 2 {
                kept.drain(..kept.len() - keep);
            }
        }
        let from = kept.len().saturating_sub(keep);
        String::from_utf8_lossy(&kept[from..]).trim().to_owned()
    })
}

/// The line a clone into `folder` that ended in `status` says, or none
/// where it was made.
fn ended_line(folder: &Path, status: ExitStatus, words: Option<&str>) -> Option<String> {
    if status.success() {
        return None;
    }
    let folder = folder.display();
    Some(match words.filter(|words| !words.is_empty()) {
        Some(words) => format!("cloning into {folder} failed: {status}: {words}"),
        None => format!("cloning into {folder} failed: {status}"),
    })
}

impl Cloning {
    /// Starts cloning `clone` into `folder`, unless the folder is there or
    /// a clone into it is being made; a clone that may not be made is
    /// passed over. Answers whether it began one.
    pub fn start(&mut self, folder: &Path, clone: &Clone) -> io::Result<bool> {
        if !clone.may_clone() {
            return Ok(false);
        }
        self.begin(folder, clone)
    }

    /// Starts cloning `clone` into `folder` as `start` does, whatever its
    /// remote. A machine with no `git` to clone with is told so, and the
    /// clone is passed over.
    fn begin(&mut self, folder: &Path, clone: &Clone) -> io::Result<bool> {
        if folder.exists() || self.making.iter().any(|making| making.folder == folder) {
            return Ok(false);
        }
        if let Some(parent) = folder.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut git = Command::new("git");
        git.arg("clone").arg("--quiet");
        if let Some(branch) = &clone.branch {
            git.arg("--branch").arg(branch);
        }
        let child = git
            .arg("--")
            .arg(&clone.remote)
            .arg(folder)
            // A clone needing a password fails rather than waiting on one
            // nobody is there to give.
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            // What git says, a remote's words among it, is kept for the
            // line a failure says rather than reaching the log raw.
            .stderr(Stdio::piped())
            .spawn();
        match child {
            Ok(mut git) => {
                let words = match git.stderr.take().map(heard).transpose() {
                    Ok(words) => words,
                    Err(error) => {
                        // Unread, git could stall on a full pipe.
                        let _ = git.kill();
                        let _ = git.wait();
                        said!(
                            "cloning into {}: what git says couldn't be read: {error}",
                            folder.display()
                        );
                        return Ok(false);
                    }
                };
                self.making.push(Making {
                    folder: folder.to_owned(),
                    git,
                    words,
                    ended: None,
                });
                Ok(true)
            }
            Err(error) => {
                said!("cloning into {}: git: {error}", folder.display());
                Ok(false)
            }
        }
    }

    /// Whether no clone is being made.
    #[must_use]
    pub fn idle(&self) -> bool {
        self.making.is_empty()
    }

    /// The folders being cloned into, for a test to see what was begun.
    #[cfg(test)]
    pub fn making(&self) -> Vec<PathBuf> {
        self.making
            .iter()
            .map(|making| making.folder.clone())
            .collect()
    }

    /// Lets go of the clones made since last asked, telling of any that
    /// failed and what git said of it. A clone whose words are still being
    /// read when it ends is looked at once more, then told without them,
    /// since a process git started may hold its stderr open.
    pub fn reap(&mut self) {
        self.making.retain_mut(|making| {
            let status = match making.ended {
                Some(status) => status,
                None => match making.git.try_wait() {
                    Ok(None) => return true,
                    Ok(Some(status)) => status,
                    Err(error) => {
                        said!("cloning into {}: {error}", making.folder.display());
                        return false;
                    }
                },
            };
            let words = making.words();
            let unheard = words.is_none() && making.words.is_some();
            if unheard && !status.success() && making.ended.is_none() {
                making.ended = Some(status);
                return true;
            }
            if let Some(line) = ended_line(&making.folder, status, words.as_deref()) {
                said!("{line}");
            }
            false
        });
    }

    /// Says how the clone `making` ended, once it has, waiting on it and
    /// on what it says.
    fn told(mut making: Making) {
        match making.ended.map_or_else(|| making.git.wait(), Ok) {
            Ok(status) => {
                let words = making.words.take().and_then(|words| words.join().ok());
                if let Some(line) = ended_line(&making.folder, status, words.as_deref()) {
                    said!("{line}");
                }
            }
            Err(error) => said!("cloning into {}: {error}", making.folder.display()),
        }
    }

    /// Waits for every clone being made, for a test that must see them
    /// made, answering the line each failure says, or none where it was.
    #[cfg(test)]
    pub fn wait(&mut self) -> Vec<Option<String>> {
        self.making
            .drain(..)
            .map(|mut making| {
                let status = making.git.wait().expect("git ends");
                let words = making.words.take().and_then(|words| words.join().ok());
                ended_line(&making.folder, status, words.as_deref())
            })
            .collect()
    }
}

impl Drop for Cloning {
    /// Hands each clone still being made to a thread that waits on it, so
    /// one that fails after its link has ended is still told of.
    fn drop(&mut self) {
        for making in self.making.drain(..) {
            let folder = making.folder.clone();
            if let Err(error) = thread::Builder::new().spawn(move || Self::told(making)) {
                said!("cloning into {} goes untold: {error}", folder.display());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clone(remote: &str, branch: Option<&str>) -> Clone {
        Clone {
            remote: remote.to_owned(),
            branch: branch.map(str::to_owned),
        }
    }

    #[test]
    fn a_clone_is_read_as_its_origin_and_branch() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let git = dir.path().join("ttc/.git");
        fs::create_dir_all(&git).expect("made");
        fs::write(
            git.join("config"),
            "[core]\n\tbare = false\n[remote \"upstream\"]\n\turl = https://example.com/up.git\n\
             [remote \"origin\"]\n\turl = git@github.com:example/widgets.git\n\
             \tfetch = +refs/heads/*:refs/remotes/origin/*\n",
        )
        .expect("written");
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n").expect("written");
        assert_eq!(
            Clone::read(&dir.path().join("ttc")),
            Some(clone("git@github.com:example/widgets.git", Some("main"))),
            "its origin, not another remote, and its branch"
        );
        fs::write(
            git.join("HEAD"),
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904\n",
        )
        .expect("written");
        assert_eq!(
            Clone::read(&dir.path().join("ttc")),
            Some(clone("git@github.com:example/widgets.git", None)),
            "a detached head names no branch"
        );
        fs::write(git.join("config"), "[core]\n\tbare = false\n").expect("written");
        assert_eq!(
            Clone::read(&dir.path().join("ttc")),
            None,
            "a clone with no origin can't be made again"
        );
    }

    /// A clone at `folder` with an origin and a branch, as git lays one.
    fn laid(folder: &Path) -> PathBuf {
        let git = folder.join(".git");
        fs::create_dir_all(&git).expect("made");
        fs::write(
            git.join("config"),
            "[remote \"origin\"]\n\turl = git@github.com:example/widgets.git\n",
        )
        .expect("written");
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n").expect("written");
        git
    }

    // A clone in a shared scratch is a session's to lay, and a look
    // reads it with the quest's ledger held: so its `.git` is opened
    // as itself, its two files through no link, and neither past a
    // bound. What is not read so is no clone to say.
    #[test]
    fn a_clone_is_read_through_no_link_and_no_further_than_a_bound() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("ttc");
        let git = laid(&folder);
        let whole = Some(clone("git@github.com:example/widgets.git", Some("main")));
        assert_eq!(
            Clone::read(&folder),
            whole,
            "the control: a clone as git lays it"
        );

        // Its config laid as a link to one elsewhere.
        let elsewhere = dir.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("made");
        fs::rename(git.join("config"), elsewhere.join("config")).expect("moved");
        std::os::unix::fs::symlink(elsewhere.join("config"), git.join("config")).expect("linked");
        assert_eq!(
            Clone::read(&folder),
            None,
            "a config that is a link is not read"
        );
        fs::remove_file(git.join("config")).expect("the link taken away");
        fs::rename(elsewhere.join("config"), git.join("config")).expect("moved back");
        assert_eq!(
            Clone::read(&folder),
            whole,
            "and is read again as a plain file"
        );

        // Its `.git` laid as a link to a clone's elsewhere.
        fs::rename(&git, elsewhere.join("git")).expect("moved");
        std::os::unix::fs::symlink(elsewhere.join("git"), &git).expect("linked");
        assert_eq!(
            Clone::read(&folder),
            None,
            "a `.git` that is a link is not opened"
        );
        fs::remove_file(&git).expect("the link taken away");
        fs::rename(elsewhere.join("git"), &git).expect("moved back");

        // Its config a plain file past the bound, its origin at the
        // start, where a read cut short at the bound would find it.
        let config = fs::read_to_string(git.join("config")).expect("read");
        let long = format!("{config}{}", "#\n".repeat(1 << 19));
        fs::write(git.join("config"), long).expect("written");
        assert_eq!(
            Clone::read(&folder),
            None,
            "a config past a mebibyte is not read"
        );
    }

    // A pipe's open waits for its other end, which a session need
    // never give: a clone's config laid as one is read by nothing.
    // On a tree that reads it, the reader is let go once the wait
    // is up, so the case ends either way.
    #[test]
    fn a_clones_config_laid_as_a_pipe_holds_no_read_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("ttc");
        let git = laid(&folder);
        fs::remove_file(git.join("config")).expect("the config taken away");
        let made = Command::new("mkfifo")
            .arg(git.join("config"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "a pipe laid as the config");

        let (said, heard) = std::sync::mpsc::channel();
        let reading = {
            let folder = folder.clone();
            thread::spawn(move || said.send(Clone::read(&folder)))
        };
        let read = heard.recv_timeout(std::time::Duration::from_secs(10));
        // A reader still waiting on the pipe is let go: a writer's
        // open finds it, and closes at once.
        let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
        let _ = rustix::fs::open(git.join("config"), flags, rustix::fs::Mode::empty());
        assert_eq!(read, Ok(None), "a pipe is no config, and holds no read");
        reading.join().expect("the reader ended").expect("said");
    }

    /// What reading the clone at `folder` says within ten seconds. A
    /// reader found waiting on `pipe` after them is let go: a
    /// writer's open finds it and closes at once, tried until the
    /// reader says, since it may not have reached its open yet.
    fn read_within(
        folder: &Path,
        pipe: &Path,
    ) -> Result<Option<Clone>, std::sync::mpsc::RecvTimeoutError> {
        let (said, heard) = std::sync::mpsc::channel();
        let reading = folder.to_owned();
        thread::spawn(move || said.send(Clone::read(&reading)));
        let read = heard.recv_timeout(std::time::Duration::from_secs(10));
        if read.is_err() {
            let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
            for _ in 0..100 {
                let _ = rustix::fs::open(pipe, flags, rustix::fs::Mode::empty());
                let let_go = heard.recv_timeout(std::time::Duration::from_millis(100));
                if let_go.is_ok() {
                    break;
                }
            }
        }
        read
    }

    // A clone's `HEAD` is a session's to lay as its `config` is: read
    // through no link, and no further than its own bound, which a
    // `HEAD` of exactly that length is within.
    #[test]
    fn a_clones_head_is_read_through_no_link_and_to_its_bound() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("ttc");
        let git = laid(&folder);
        let whole = Some(clone("git@github.com:example/widgets.git", Some("main")));
        assert_eq!(
            Clone::read(&folder),
            whole,
            "the control: a clone as git lays it"
        );

        let elsewhere = dir.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("made");
        fs::rename(git.join("HEAD"), elsewhere.join("HEAD")).expect("moved");
        std::os::unix::fs::symlink(elsewhere.join("HEAD"), git.join("HEAD")).expect("linked");
        assert_eq!(
            Clone::read(&folder),
            None,
            "a HEAD that is a link is not read"
        );
        fs::remove_file(git.join("HEAD")).expect("the link taken away");

        let head = "ref: refs/heads/main";
        let at_bound = format!("{head}{}", "\n".repeat(4096 - head.len()));
        fs::write(git.join("HEAD"), &at_bound).expect("written");
        assert_eq!(Clone::read(&folder), whole, "a HEAD of 4,096 bytes is read");
        fs::write(git.join("HEAD"), format!("{at_bound}\n")).expect("written");
        assert_eq!(Clone::read(&folder), None, "a HEAD of 4,097 bytes is not");
    }

    // The bound from its other side: a `config` of exactly a
    // mebibyte is read whole, its origin on its last lines.
    #[test]
    fn a_clones_config_of_exactly_its_bound_is_read_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let folder = dir.path().join("ttc");
        let git = laid(&folder);
        let config = fs::read_to_string(git.join("config")).expect("read");
        let at_bound = format!("{}{config}", "\n".repeat((1 << 20) - config.len()));
        assert_eq!(at_bound.len(), 1 << 20, "exactly a mebibyte");
        fs::write(git.join("config"), at_bound).expect("written");
        let whole = Some(clone("git@github.com:example/widgets.git", Some("main")));
        assert_eq!(
            Clone::read(&folder),
            whole,
            "a config of a mebibyte is read"
        );
    }

    // A pipe laid as a clone's `HEAD`, or as its `.git` itself, holds
    // no read either: each is no clone, said at once.
    #[test]
    fn a_clones_head_or_git_laid_as_a_pipe_holds_no_read_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let pipe = |at: &Path| {
            let made = Command::new("mkfifo")
                .arg(at)
                .status()
                .expect("mkfifo runs");
            assert!(made.success(), "a pipe laid at {}", at.display());
        };

        let folder = dir.path().join("ttc");
        let git = laid(&folder);
        fs::remove_file(git.join("HEAD")).expect("the HEAD taken away");
        pipe(&git.join("HEAD"));
        let read = read_within(&folder, &git.join("HEAD"));
        assert_eq!(read, Ok(None), "a pipe is no HEAD, and holds no read");

        let bare = dir.path().join("bare");
        fs::create_dir_all(&bare).expect("made");
        pipe(&bare.join(".git"));
        let read = read_within(&bare, &bare.join(".git"));
        assert_eq!(read, Ok(None), "a pipe is no `.git`, and holds no read");
    }

    #[test]
    fn only_a_remote_over_the_network_may_be_cloned() {
        for remote in [
            "https://github.com/Jitsusama/mycelium.git",
            "ssh://git@github.com/Jitsusama/mycelium.git",
            "git@github.com:Jitsusama/mycelium.git",
        ] {
            assert!(clone(remote, Some("main")).may_clone(), "{remote} may");
        }
        for remote in [
            "/home/jitsusama/src/mycelium",
            "file:///home/jitsusama/src/mycelium",
            "ext::sh -c touch% /tmp/owned",
            "-uhttps://evil",
            "../mycelium",
        ] {
            assert!(!clone(remote, None).may_clone(), "{remote} may not");
        }
        assert!(
            !clone("https://github.com/a/b.git", Some("--upload-pack=evil")).may_clone(),
            "nor may a branch git would take for an option"
        );
    }

    #[test]
    fn a_folder_already_there_is_never_cloned_into() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut cloning = Cloning::default();
        let there = dir.path().join("ttc");
        fs::create_dir_all(&there).expect("made");
        assert!(
            !cloning
                .start(&there, &clone("https://github.com/a/b.git", None))
                .expect("asked"),
            "a folder already there is left as it is"
        );
        assert!(
            !cloning
                .start(&dir.path().join("evil"), &clone("ext::sh -c id", None))
                .expect("asked"),
            "and a clone that may not be made isn't"
        );
        assert!(cloning.wait().is_empty(), "so nothing was begun");
    }

    #[test]
    fn a_failed_clone_says_what_git_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut cloning = Cloning::default();
        let gone = dir.path().join("no such\nremote");
        let from = clone(gone.to_str().expect("a utf-8 path"), None);
        assert!(
            cloning
                .begin(&dir.path().join("ttc"), &from)
                .expect("begun"),
            "a clone is begun"
        );
        let ended = cloning.wait();
        let [Some(line)] = ended.as_slice() else {
            panic!("one clone, failed: {ended:?}");
        };
        assert!(
            line.contains("failed") && line.contains("does not exist"),
            "git's own reason, as it said it: {line}"
        );
    }

    #[test]
    fn what_git_says_last_is_kept() {
        // Much said before git's reason, as a banner or a remote's lines
        // are, cut through a character two bytes wide: the reason's odd
        // length puts the cut inside one.
        let said = format!("{}fatal: the reason.\n", "\u{e9}".repeat(3000));
        let from = said.len() - usize::try_from(WORDS_KEPT).expect("small");
        assert!(!said.is_char_boundary(from), "the cut falls in a character");
        let kept = heard(io::Cursor::new(said.into_bytes()))
            .expect("a thread")
            .join()
            .expect("read");
        assert!(
            kept.ends_with("fatal: the reason."),
            "the reason, last: {kept}"
        );
        assert!(
            kept.starts_with('\u{fffd}'),
            "the half character cut is said as one unknown: {kept}"
        );
        assert!(
            kept.len() <= usize::try_from(WORDS_KEPT).expect("small") + 2,
            "and no more than is kept: {}",
            kept.len()
        );
    }

    #[test]
    fn a_clone_is_made_from_its_remote_at_its_branch() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let remote = dir.path().join("remote");
        let git = |args: &[&str]| {
            let status = Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .arg("-C")
                .arg(&remote)
                .args(args)
                .stdout(Stdio::null())
                .status()
                .expect("git runs");
            assert!(status.success(), "git {args:?}");
        };
        fs::create_dir_all(&remote).expect("made");
        git(&["init", "--quiet", "--initial-branch", "main"]);
        git(&["commit", "--quiet", "--allow-empty", "--message", "first"]);
        git(&["branch", "work"]);
        let mut cloning = Cloning::default();
        let folder = dir.path().join("scratch/notes/ttc");
        let from = clone(remote.to_str().expect("a utf-8 path"), Some("work"));
        assert!(
            cloning.begin(&folder, &from).expect("begun"),
            "a clone is begun"
        );
        assert!(
            !cloning.begin(&folder, &from).expect("asked"),
            "but only once while it is being made"
        );
        assert_eq!(cloning.wait(), vec![None], "and it is made");
        assert_eq!(
            Clone::read(&folder),
            Some(from),
            "from its remote, at its branch"
        );
    }
}
