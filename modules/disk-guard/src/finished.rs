//! Whether a checkout's work is finished, as a predicate says: a command
//! run in the checkout, told its branch, head and remote, which prints
//! `{"finished": true}` or `{"finished": false}`. Anything else, a
//! failure or a timeout, means not finished, so a predicate that breaks
//! keeps what it was asked about.

use crate::commands::{self, Job, Ran};
use regex_lite::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct Checkout {
    /// `None` when its head is detached.
    pub branch: Option<String>,
    pub head: String,
    /// The branch's remote's URL, or origin's, and empty with neither.
    pub remote: String,
}

pub struct Predicate {
    pub remote: Regex,
    pub command: Vec<OsString>,
    pub timeout: Duration,
}

/// How long git is given to answer about a checkout.
const GIT_TIMEOUT: Duration = Duration::from_secs(10);

/// How long an unfinished answer is believed.
const RECHECK: f64 = 3_600.0;

/// Git asked `args` of the checkout at `dir`, keeping `limit` bytes of
/// what it says, without taking the optional locks a status would, so a
/// checkout someone is working in sees nothing of it, and in its own
/// words whatever the machine's language.
fn git_job(dir: &Path, args: &[&str], limit: usize) -> Job {
    let mut command = vec![OsString::from("git"), OsString::from("-C"), dir.into()];
    command.extend(args.iter().map(OsString::from));
    let env = [("GIT_OPTIONAL_LOCKS", "0"), ("LC_ALL", "C")];
    Job {
        argv: command,
        cwd: None,
        env: env.map(|(name, value)| (name.into(), value.into())).into(),
        timeout: GIT_TIMEOUT,
        limit,
        idle: false,
    }
}

/// What git says of the checkout at `dir`, asked `args`.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    match commands::run(&git_job(dir, args, 64 << 10)).ok()? {
        Ran::Finished(output) if output.status == Some(0) => {
            Some(String::from_utf8(output.stdout).ok()?.trim().to_owned())
        }
        _ => None,
    }
}

/// A checkout's branch, head and remote, or `None` when it isn't one git
/// can read.
pub fn read(dir: &Path) -> Option<Checkout> {
    // A checkout with no commit yet fails this, having no head to name.
    let named = git(dir, &["rev-parse", "HEAD", "--symbolic-full-name", "HEAD"])?;
    let mut lines = named.lines();
    let head = lines.next()?.to_owned();
    let branch = lines
        .next()
        .and_then(|name| name.strip_prefix("refs/heads/"))
        .map(str::to_owned);
    let remote = branch
        .as_ref()
        .and_then(|branch| {
            git(
                dir,
                &["config", "--get", &format!("branch.{branch}.remote")],
            )
        })
        .unwrap_or_else(|| "origin".to_owned());
    let remote = git(dir, &["remote", "get-url", &remote]).unwrap_or_default();
    Some(Checkout {
        branch,
        head,
        remote,
    })
}

/// Whether a checkout holds work not yet committed to what it tracks,
/// edited or added: work still going on, whatever its head says. Files git
/// doesn't track are left out, since a build folder is often one. A git
/// that can't say in time counts as changed, so the checkout is kept.
pub fn changed(dir: &Path) -> bool {
    git(
        dir,
        &[
            "status",
            "--porcelain",
            "--untracked-files=no",
            "--ignore-submodules",
        ],
    )
    .is_none_or(|out| !out.is_empty())
}

/// The folders an install is named as, wherever one lies in a checkout.
const INSTALLS: [&str; 2] = [":(glob)**/node_modules/**", ":(glob)**/.venv/**"];

/// The files git tracks in a folder named as an install is, anywhere in
/// the checkout at `dir`: such a folder is the checkout's own, as a
/// test's fixture named `node_modules` is, and emptied it reads as work
/// not committed for ever. None where git reads no repository there, and
/// no answer where git can't say in time or says more than is kept, so
/// every such folder of the checkout is kept.
#[must_use]
pub fn tracked_installs(dir: &Path) -> Option<Vec<PathBuf>> {
    use std::os::unix::ffi::OsStrExt;
    let mut args = vec!["ls-files", "-z", "--"];
    args.extend(INSTALLS);
    match commands::run(&git_job(dir, &args, 1 << 20)).ok()? {
        Ran::Finished(said) if said.status == Some(0) && !said.truncated => Some(
            said.stdout
                .split(|byte| *byte == 0)
                .filter(|file| !file.is_empty())
                .map(|file| dir.join(std::ffi::OsStr::from_bytes(file)))
                .collect(),
        ),
        Ran::Finished(said) => String::from_utf8_lossy(&said.stderr)
            .contains("not a git repository")
            .then(Vec::new),
        _ => None,
    }
}

/// The first predicate for a checkout's remote.
pub fn predicate_for<'a>(predicates: &'a [Predicate], remote: &str) -> Option<&'a Predicate> {
    predicates
        .iter()
        .find(|predicate| predicate.remote.is_match(remote))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    finished: bool,
}

/// Asks a predicate about a checkout.
pub fn ask(predicate: &Predicate, dir: &Path, checkout: &Checkout) -> bool {
    let told = |name: &str, value: &str| (OsString::from(name), OsString::from(value));
    let job = Job {
        argv: predicate.command.clone(),
        cwd: Some(dir.to_owned()),
        env: vec![
            told(
                "DISK_GUARD_BRANCH",
                checkout.branch.as_deref().unwrap_or(""),
            ),
            told("DISK_GUARD_HEAD", &checkout.head),
            told("DISK_GUARD_REMOTE", &checkout.remote),
        ],
        timeout: predicate.timeout,
        limit: 64 << 10,
        idle: false,
    };
    match commands::run(&job) {
        Ok(Ran::Finished(output)) if output.status == Some(0) && !output.truncated => {
            serde_json::from_slice::<Answer>(&output.stdout).is_ok_and(|answer| answer.finished)
        }
        _ => false,
    }
}

/// Answers remembered per checkout: a finished head stays finished, and
/// an unfinished one is asked about again after an hour. Kept across
/// restarts, since asking a forge about every checkout again costs a
/// round trip each.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Answers {
    #[serde(with = "crate::state::paths::keys")]
    known: HashMap<PathBuf, (String, bool, f64)>,
    /// The files git tracks in each checkout's installs, where it could
    /// say, and when it was asked: asked again after an hour, and by a
    /// guard that starts.
    #[serde(skip)]
    tracked: HashMap<PathBuf, (Option<Vec<PathBuf>>, f64)>,
}

impl Answers {
    /// Drops the answers for checkouts that are gone.
    pub fn forget_gone(&mut self) {
        self.known.retain(|dir, _| dir.symlink_metadata().is_ok());
        self.tracked.retain(|dir, _| dir.symlink_metadata().is_ok());
    }

    /// Whether the work of the checkout at `dir` is finished at `now`, as
    /// the first of `predicates` for its remote says of its head: never
    /// one git can't read, one with no predicate, or one changed.
    pub fn done(&mut self, dir: &Path, predicates: &[Predicate], now: f64) -> bool {
        let Some(checkout) = read(dir) else {
            return false;
        };
        let Some(predicate) = predicate_for(predicates, &checkout.remote) else {
            return false;
        };
        // Asked afresh each time, before what's remembered of its head:
        // a merged head stays merged while someone goes on editing.
        if changed(dir) {
            return false;
        }
        self.finished(dir, &checkout.head, now, || ask(predicate, dir, &checkout))
    }

    /// Whether git tracks a file in `folder` of the checkout at `dir`, as
    /// `ask` gives the tracked files of its installs where it wasn't
    /// asked within the hour. With no answer the folder counts as
    /// tracked, and so is kept.
    pub fn tracks(
        &mut self,
        (dir, folder): (&Path, &Path),
        now: f64,
        ask: impl FnOnce() -> Option<Vec<PathBuf>>,
    ) -> bool {
        let fresh = |(_, at): &(_, f64)| now - at < RECHECK;
        if !self.tracked.get(dir).is_some_and(fresh) {
            self.tracked.insert(dir.to_owned(), (ask(), now));
        }
        let (files, _) = &self.tracked[dir];
        let within = |files: &Vec<PathBuf>| files.iter().any(|file| file.starts_with(folder));
        files.as_ref().is_none_or(within)
    }

    pub fn finished(
        &mut self,
        dir: &Path,
        head: &str,
        now: f64,
        ask: impl FnOnce() -> bool,
    ) -> bool {
        if let Some((known, finished, at)) = self.known.get(dir)
            && known == head
            && (*finished || now - at < RECHECK)
        {
            return *finished;
        }
        let finished = ask();
        self.known
            .insert(dir.to_owned(), (head.to_owned(), finished, now));
        finished
    }
}
