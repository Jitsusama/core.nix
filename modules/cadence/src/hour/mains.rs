//! A checkout's main as the hour reads it: each commit of its first-parent
//! line once, read on from the tip the hour before read to, and kept in
//! cadence's folder for as far back as its readers ask. At 15:10 UTC on 18
//! December the hour's walk of a busy main, back days to the oldest miss
//! still wanting a merge, read 1,076 MiB from disk for 0.9 MiB of
//! subjects, cold each hour since the hour's ceiling gives its pages back
//! (`home.nix`), and Joel's apps waited on the disk about twice a usual
//! minute's wait while it ran. A walk reads every commit it passes from
//! the checkout's packs, so what an hour reads is now only what merged
//! since the last one. The journals' tick was mended the same way
//! (`units/journal.rs`).
//!
//! What a reader is told is what git says of the main read whole: a tip
//! kept that main no longer holds on its first-parent line, as a main
//! rewritten leaves it, is read whole again, and a main that won't read
//! is an error whatever is kept of it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::reads;
use crate::write_whole;

/// The folder the mains are kept in, under cadence's own.
const FOLDER: &str = "mains";

/// How long a span of asks lasts, in seconds. What is kept reaches back to
/// the oldest time asked from in this span or the one before, so readers
/// asking from different times, each once an hour, never cut it under one
/// another, and a reader that stops asking is forgotten within two spans.
const SPAN: i64 = 6 * 3600;

/// How a commit's record opens in the log read, as the landings' reader
/// has it (`measures/to_see/known.rs`): no line git writes of a commit
/// holds it.
const RECORD: char = '\u{1}';

/// What git is asked of each commit: its parents, then, past a tab none
/// of those can hold, its name, when it was made and its subject.
const FORMAT: &str = "--format=%x01%P%x09%H %ct %s";

/// How every log is asked: of main's first-parent line, and with no line
/// of a signature, which an account's settings may ask for and which
/// would be read as said of the commit above it.
const LOG: [&str; 3] = ["log", "--first-parent", "--no-show-signature"];

/// One commit of a main's first-parent line: its name, when it was made
/// in seconds, and what git said of it past those, its subject and under
/// it whatever more its reader asks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commit {
    pub sha: String,
    pub at: i64,
    pub said: String,
}

/// What a reader asks of a main.
pub struct Ask<'a> {
    /// What its reader calls what it keeps of the main, which names its
    /// file: a checkout's name, or one for each reader of a checkout that
    /// asks `more` of it.
    pub name: &'a str,
    /// What more git's log says of each commit, such as the files it
    /// moved, as words of `git log`.
    pub more: &'a [&'a str],
    /// The main, as git names it in the checkout.
    pub main: &'a str,
    /// From when its commits are wanted, in seconds, as `--since` reads:
    /// the walk stops at the first commit made before it.
    pub since: i64,
    /// When it is asked, in seconds.
    pub now: i64,
}

/// How a main was read.
#[derive(Debug, PartialEq, Eq)]
pub enum Read {
    /// From what was kept alone, its tip being main's.
    AsKept,
    /// On from the tip kept, by so many commits.
    On(usize),
    /// Whole, with none of it kept, or kept from a later time than asked.
    Whole,
    /// Whole again though some was kept, and why.
    Again(String),
}

/// What is kept of a main.
#[derive(Default, Serialize, Deserialize)]
struct Kept {
    /// What more git was asked of each commit, so what was kept for one
    /// ask is never read for another.
    more: Vec<String>,
    /// The commit its line was read to.
    tip: String,
    /// From when its commits are kept, as the `--since` of a whole read
    /// at `tip` would give them.
    from: i64,
    /// The oldest time asked from in this span of asks, and in the one
    /// before it.
    wanted: i64,
    wanted_before: i64,
    /// When this span of asks began.
    span_began: i64,
    /// Its commits, newest first.
    commits: Vec<Commit>,
}

/// The commits of the main `ask` names since the time it names, newest
/// first, as `git log --first-parent --since` gives them: read on from
/// what `folder` keeps of it where its tip still stands on main's line,
/// and whole otherwise, which is said on stderr where some was kept. `git`
/// runs git on the checkout with the words given, from its command on.
///
/// # Errors
///
/// Where git can't say the main's tip, or can't read it whole. What is
/// kept is then left as it was.
pub fn since(
    folder: &Path,
    ask: &Ask<'_>,
    git: &dyn Fn(&[&str]) -> io::Result<String>,
) -> io::Result<Vec<Commit>> {
    let before = reads::from_disk();
    let (commits, read) = read(folder, ask, git)?;
    if let Read::Again(why) = &read {
        eprintln!(
            "cadence: {}'s main is read whole again, not on from what was kept: {why}",
            ask.name
        );
    }
    reads::of_a_main(ask.name, &read, before);
    Ok(commits)
}

/// [`since`], with how the main was read.
fn read(
    folder: &Path,
    ask: &Ask<'_>,
    git: &dyn Fn(&[&str]) -> io::Result<String>,
) -> io::Result<(Vec<Commit>, Read)> {
    let named = format!("{}^{{commit}}", ask.main);
    let tip = git(&["rev-parse", "--verify", "--end-of-options", &named])?;
    let tip = tip.trim();
    let path = kept_at(folder, ask.name);
    let (mut kept, torn) = match path.as_deref().map(load) {
        Some(Ok(kept)) => (kept, None),
        Some(Err(why)) => (Kept::default(), Some(why)),
        None => (Kept::default(), None),
    };
    let same_ask = kept
        .more
        .iter()
        .map(String::as_str)
        .eq(ask.more.iter().copied());
    let again = if let Some(why) = torn {
        Some(why)
    } else if kept.tip.is_empty() || ask.since < kept.from {
        None
    } else if !same_ask {
        Some("it was kept for another ask of each commit".to_owned())
    } else if kept.tip == tip {
        return Ok(answered(path.as_deref(), kept, ask, Read::AsKept, false));
    } else {
        match on_from(&kept.tip, tip, ask, git) {
            Ok(mut commits) => {
                let read = Read::On(commits.len());
                commits.append(&mut kept.commits);
                kept.commits = commits;
                tip.clone_into(&mut kept.tip);
                return Ok(answered(path.as_deref(), kept, ask, read, true));
            }
            Err(why) => Some(why),
        }
    };
    // Read from as far back as was kept, where that is further than asked,
    // so one whole read serves each reader of a main that was rewritten.
    let from = if again.is_some() && same_ask && !kept.tip.is_empty() {
        ask.since.min(kept.from)
    } else {
        ask.since
    };
    let since = format!("--since=@{from}");
    let mut words = LOG.to_vec();
    words.extend_from_slice(ask.more);
    words.extend([since.as_str(), FORMAT, tip]);
    kept.commits = commits_of(&git(&words)?)
        .into_iter()
        .map(|(_, c)| c)
        .collect();
    kept.more = ask.more.iter().map(|word| (*word).to_owned()).collect();
    tip.clone_into(&mut kept.tip);
    kept.from = from;
    let read = again.map_or(Read::Whole, Read::Again);
    Ok(answered(path.as_deref(), kept, ask, read, true))
}

/// The commits on main's first-parent line from `tip`, a commit's name,
/// down to `kept`, the tip kept, newest first; or why they can't be read
/// on from it: git doesn't know it, as when it was pruned away, or main's
/// line doesn't pass through it, as when main was rewritten, or when it
/// is now reached only through a branch main merged.
fn on_from(
    kept: &str,
    tip: &str,
    ask: &Ask<'_>,
    git: &dyn Fn(&[&str]) -> io::Result<String>,
) -> Result<Vec<Commit>, String> {
    let range = format!("{kept}..{tip}");
    let mut words = LOG.to_vec();
    words.extend_from_slice(ask.more);
    words.extend([FORMAT, range.as_str()]);
    let log = git(&words).map_err(|why| format!("git couldn't read on from {kept}: {why}"))?;
    let commits = commits_of(&log);
    // The oldest commit read stands on the tip kept only where main's
    // line still passes through it; none read, of a main that isn't the
    // tip kept, is a main put back behind it.
    let stands = commits
        .last()
        .is_some_and(|(parent, _)| parent.as_deref() == Some(kept));
    if !stands {
        return Err(format!("main's line no longer passes through {kept}"));
    }
    Ok(commits.into_iter().map(|(_, commit)| commit).collect())
}

/// Each commit of git's `log`, asked by [`FORMAT`], with its first
/// parent's name, where it has one.
fn commits_of(log: &str) -> Vec<(Option<String>, Commit)> {
    log.split(RECORD)
        .filter_map(|record| {
            let (parents, rest) = record.split_once('\t')?;
            let mut words = rest.splitn(3, ' ');
            let sha = words.next()?.to_owned();
            let at = words.next()?.trim_end().parse().ok()?;
            let said = words.next().unwrap_or_default().trim_end_matches('\n');
            let parent = parents.split(' ').next().filter(|name| !name.is_empty());
            let commit = Commit {
                sha,
                at,
                said: said.to_owned(),
            };
            Some((parent.map(str::to_owned), commit))
        })
        .collect()
}

/// `commits`, newest first, down to the first made before `since`, where
/// git's own walk from `--since` stops.
fn down_to(commits: &mut Vec<Commit>, since: i64) {
    let stop = commits
        .iter()
        .position(|commit| commit.at < since)
        .unwrap_or(commits.len());
    commits.truncate(stop);
}

/// What `ask` is told of `kept`, read as `read`, once what was kept is
/// kept on at `path`: `changed` where the read moved it, or where the ask
/// moved what is wanted of it. It is cut to the oldest time asked from in
/// this span of asks and the one before.
fn answered(
    path: Option<&Path>,
    mut kept: Kept,
    ask: &Ask<'_>,
    read: Read,
    mut changed: bool,
) -> (Vec<Commit>, Read) {
    if kept.span_began == 0 {
        (kept.wanted, kept.wanted_before) = (ask.since, ask.since);
        kept.span_began = ask.now;
        changed = true;
    } else if !(0..SPAN).contains(&(ask.now - kept.span_began)) {
        (kept.wanted, kept.wanted_before) = (ask.since, kept.wanted);
        kept.span_began = ask.now;
        changed = true;
    } else if ask.since < kept.wanted {
        kept.wanted = ask.since;
        changed = true;
    }
    let wanted = kept.wanted.min(kept.wanted_before);
    if wanted > kept.from {
        down_to(&mut kept.commits, wanted);
        kept.from = wanted;
    }
    if let Some(path) = path.filter(|_| changed) {
        let written = fs::create_dir_all(path.parent().unwrap_or(path))
            .and_then(|()| serde_json::to_string(&kept).map_err(io::Error::other))
            .and_then(|text| write_whole(path, &text));
        // Unkept, the main is read whole again the next time, as it was
        // before any was kept.
        if let Err(why) = written {
            eprintln!("cadence: keeping {}: {why}", path.display());
        }
    }
    down_to(&mut kept.commits, ask.since);
    (kept.commits, read)
}

/// Where what is kept of the main a reader calls `name` lives under
/// `folder`, or nowhere where the name is none a file can safely take,
/// such as one holding a slash: a checkout is named by the machine's
/// settings, and such a main is read whole each time, as all were.
fn kept_at(folder: &Path, name: &str) -> Option<PathBuf> {
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.');
    (!name.is_empty() && !name.starts_with('.') && name.chars().all(plain))
        .then(|| folder.join(FOLDER).join(format!("{name}.json")))
}

/// What is kept at `path`: none where none was yet, or why it can't be
/// read, which its main is then read whole for.
fn load(path: &Path) -> Result<Kept, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map_err(|why| format!("{} isn't what was kept of it: {why}", path.display())),
        Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(Kept::default()),
        Err(why) => Err(format!("{} can't be read: {why}", path.display())),
    }
}

#[cfg(test)]
mod tests;
