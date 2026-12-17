//! A head that moves a file where a change can reach the person is
//! refused until a his-side reader has read it.
//!
//! Some files decide what the person is rung for, which rows of
//! theirs are laid, moved or dropped, whether their answer arrives
//! and what is posted in their name. `ready` weighs what a head
//! builds and nothing of that, so such a head merged with no one
//! having read what it does on the person's side. Those files are
//! listed in `tools/merge-net/his-side.txt`, a path or a folder a
//! line, read as origin's main has it and never the head's own copy,
//! so a head can't take a file it moves off the list.
//!
//! A head that moves a listed file from where it meets main wants a
//! commit status at GitHub named [`CONTEXT`], a yes, which a reader
//! writes with `merge-net his-side-read SHA ID` once the head is
//! read. The yes stands on the head itself, or on a commit under it
//! that main doesn't hold, where none of the listed files the head
//! moves differs between the two: taking main in leaves a read
//! standing unless main moved one of those files. The newest status
//! under the name speaks for a commit, and the newest commit that
//! bears one speaks for the head, so a reader's no on a later commit
//! isn't passed over for a yes under it.
//!
//! Nothing is asked of a head that moves no listed file, nor of one
//! whose every commit over main undoes a merge main holds by exactly
//! what that merge changed: a revert waits on no reader. The list
//! isn't on itself and no build reads it, so a head that moves it
//! alone is asked nothing here and builds nothing of merge-net.
//!
//! Statuses that can't be read are no yes: `ready` says what it
//! couldn't read and judges nothing of the head. What this gives up:
//! a head made again on a newer main is a new commit with none of
//! its own under it, so it is read again; no more than [`ASKED`]
//! commits are asked of GitHub, newest first; and a checkout whose
//! origin isn't the repository merge-net watches reads no status, so
//! a head that moves a listed file gets no yes there.

use std::path::Path;
use std::process::ExitCode;

use serde_json::Value;

use super::super::stamped;
use crate::pulls;
use crate::state::short;

/// The list of the person's side, as origin's main has it.
const LIST: &str = "tools/merge-net/his-side.txt";

/// The name a read is written under.
pub const CONTEXT: &str = "his-side/read";

/// How long GitHub is given for each call, in seconds: an ask waits
/// this long on each commit it asks of where GitHub doesn't answer.
const WITHIN: u32 = 20;

/// How many commits GitHub is asked of at most, newest first.
const ASKED: usize = 10;

/// How many of the files a refusal names before it counts the rest.
const NAMED: usize = 5;

/// What `ready` makes of a head and its readers.
#[derive(Debug, PartialEq, Eq)]
enum Read {
    /// Nothing is asked: the head moves no listed file, or undoes
    /// merges and nothing else.
    Unasked,
    /// A reader's yes stands on the commit `at`, for the listed
    /// `files` the head moves.
    Stands { files: Vec<String>, at: String },
    /// No yes stands for the listed `files` the head moves: no
    /// commit asked of bears a status, or the newest that bears one,
    /// `said` with its state, is no yes.
    Wanted {
        files: Vec<String>,
        said: Option<(String, String)>,
    },
}

/// The paths `text` lists, a line each. Blank lines and those that
/// open with `#` are passed over, and a trailing ` ?`, which marks a
/// line its owner hasn't read, is cut: the line counts all the same.
fn listed(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            line.strip_suffix('?')
                .filter(|path| path.ends_with(char::is_whitespace))
                .map_or(line, str::trim_end)
        })
        .collect()
}

/// Whether `file` is a test or a README, which a folder of the list
/// doesn't count: one named `README.md` or `tests.rs`, or one under a
/// folder named `tests`.
fn beside(file: &str) -> bool {
    let mut parts = file.rsplit('/');
    let name = parts.next().unwrap_or(file);
    name == "README.md" || name == "tests.rs" || parts.any(|part| part == "tests")
}

/// Whether `file` is on the `list`: named whole by a line, or under a
/// folder a line names and neither a test nor a README.
fn on(list: &[&str], file: &str) -> bool {
    list.iter().any(|line| {
        if line.ends_with('/') {
            file.starts_with(*line) && !beside(file)
        } else {
            *line == file
        }
    })
}

/// Why a no is said where git or GitHub didn't say `what` of `head`.
fn unread(head: &str, what: &str, why: &str) -> String {
    format!(
        "merge-net couldn't read {what}, so it says no yes of {}: {why}; ask merge-net ready \
         again once that can be read from here",
        short(head)
    )
}

/// The list as origin's `main` has it in the repository at `repo`, or
/// nothing where main holds none: a main from before the list came.
fn read(repo: &Path, main: &str) -> Result<Option<String>, String> {
    let named = ["ls-tree", "--name-only", "--full-tree", main, "--", LIST];
    if crate::git_at(repo, &named)?.is_empty() {
        return Ok(None);
    }
    crate::said_at(repo, &["cat-file", "blob", &format!("{main}:{LIST}")]).map(Some)
}

/// The listed files `head` moves from where it meets origin's `main`
/// in the repository at `repo`, as git orders them.
fn moved(repo: &Path, head: &str, main: &str) -> Result<Vec<String>, String> {
    let Some(list) = read(repo, main)? else {
        return Ok(Vec::new());
    };
    let list = listed(&list);
    let base = crate::git_at(repo, &["merge-base", main, head])?;
    let files = crate::touched_in(repo, &base, head)?;
    Ok(files.into_iter().filter(|file| on(&list, file)).collect())
}

/// Whether `commit` undoes a merge origin's `main` holds, by exactly
/// what that merge changed from its first parent. Git's own words in
/// the commit name the merge, and the two changes are held to each
/// other, so the words alone exempt nothing; a commit git can't say
/// this of undoes none.
fn undoes(repo: &Path, commit: &str, main: &str) -> bool {
    let Ok(said) = crate::git_at(repo, &["log", "-1", "--format=%P%n%B", commit]) else {
        return false;
    };
    let (parent, words) = said.split_once('\n').unwrap_or((said.as_str(), ""));
    let named = words
        .split("This reverts commit ")
        .nth(1)
        .and_then(|rest| rest.get(..40))
        .filter(|name| name.bytes().all(|byte| byte.is_ascii_hexdigit()));
    let Some(merge) = named else {
        return false;
    };
    if parent.is_empty() || parent.contains(' ') {
        return false;
    }
    let change = |from: &str, to: &str| {
        let raw = ["diff-tree", "-r", "--raw", "--no-renames"];
        crate::git_at(repo, &[raw, ["--no-abbrev", "-z", from, to]].concat())
    };
    let first = format!("{merge}^1");
    let second = format!("{merge}^2^{{commit}}");
    crate::git_at(repo, &["merge-base", "--is-ancestor", merge, main]).is_ok()
        && crate::git_at(repo, &["rev-parse", "--verify", "--quiet", &second]).is_ok()
        && change(merge, &first).is_ok_and(|undone| change(parent, commit) == Ok(undone))
}

/// The commits `head` holds that origin's `main` doesn't, `head`
/// first and each before those under it.
fn over(repo: &Path, head: &str, main: &str) -> Result<Vec<String>, String> {
    let range = format!("{main}..{head}");
    let over = crate::git_at(repo, &["rev-list", "--topo-order", &range])?;
    Ok(over.lines().map(str::to_owned).collect())
}

/// What `ready` makes of `head` against origin's `main` in the
/// repository at `repo`, the state of a commit's newest status under
/// [`CONTEXT`] read by `state_of`: `Err` where git or GitHub didn't
/// say, which is no yes.
fn judged(
    repo: &Path,
    head: &str,
    main: &str,
    state_of: &dyn Fn(&str) -> Result<Option<String>, String>,
) -> Result<Read, String> {
    let git = |why: String| unread(head, "which listed files it moves", &why);
    let files = moved(repo, head, main).map_err(git)?;
    if files.is_empty() {
        return Ok(Read::Unasked);
    }
    let over = over(repo, head, main).map_err(git)?;
    if !over.is_empty() && over.iter().all(|commit| undoes(repo, commit, main)) {
        return Ok(Read::Unasked);
    }
    let mut asked = 0;
    for commit in &over {
        let same = commit == head
            || !crate::touched_in(repo, commit, head)
                .map_err(git)?
                .iter()
                .any(|file| files.contains(file));
        if !same {
            continue;
        }
        if asked == ASKED {
            break;
        }
        asked += 1;
        let state = state_of(commit)
            .map_err(|why| unread(head, "whether a his-side reader has read it", &why))?;
        match state {
            Some(state) if state == "success" => {
                let at = commit.clone();
                return Ok(Read::Stands { files, at });
            }
            Some(state) => {
                let said = Some((commit.clone(), state));
                return Ok(Read::Wanted { files, said });
            }
            None => {}
        }
    }
    Ok(Read::Wanted { files, said: None })
}

/// How many `files` are, as a line says it.
fn count(files: usize) -> String {
    if files == 1 {
        "1 file".to_owned()
    } else {
        format!("{files} files")
    }
}

/// What ready's log says of `read`: that a read was asked, of how
/// many files, and the commit a yes stands on or that the head is
/// held for want of one. Nothing where none was asked.
fn line(read: &Read) -> Option<String> {
    match read {
        Read::Unasked => None,
        Read::Stands { files, at } => Some(format!(
            "his-side: asked, {}, read at {at}",
            count(files.len())
        )),
        Read::Wanted { files, .. } => Some(format!(
            "his-side: asked, {}, held: no read stands",
            count(files.len())
        )),
    }
}

/// What `head`, by its whole name, is refused with where `read` finds
/// no reader's yes: the listed files it moves, what GitHub holds, and
/// the command a reader writes the yes with.
fn refusal(head: &str, read: &Read) -> Option<String> {
    let Read::Wanted { files, said } = read else {
        return None;
    };
    let named: Vec<&str> = files.iter().take(NAMED).map(String::as_str).collect();
    let named = super::super::plainly(&named.join(", "));
    let more = match files.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let lacks = match said {
        None => format!(
            "GitHub holds no status named {CONTEXT} on it, nor on a commit under it that \
             left those files as they are"
        ),
        Some((at, state)) => format!(
            "the newest status named {CONTEXT} that GitHub holds, on {}, says {state} and \
             no yes",
            short(at)
        ),
    };
    Some(format!(
        "merge-net says no yes of {} until a his-side reader has read it: it moves {} of \
         {LIST}, where a change can reach the person ({named}{more}), and {lacks}; ask a \
         his-side reader to read {head}, who then writes the yes with merge-net \
         his-side-read {head} ID, ID being the id of the message that says so",
        short(head),
        count(files.len())
    ))
}

/// The state of the newest status under [`CONTEXT`] in `listed`,
/// GitHub's list of a commit's statuses, which it gives newest
/// first; nothing where none bears the name.
fn state(listed: &str) -> Result<Option<String>, String> {
    let statuses: Value = serde_json::from_str(listed).map_err(|error| {
        format!("GitHub's list of the commit's statuses couldn't be read: {error}")
    })?;
    let statuses = statuses
        .as_array()
        .ok_or("GitHub's answer was no list of the commit's statuses")?;
    Ok(statuses
        .iter()
        .find(|status| status["context"] == CONTEXT)
        .map(|status| status["state"].as_str().unwrap_or("no state").to_owned()))
}

/// [`state`] of the commit `sha`, read from a checkout whose origin
/// is `origin` by a merge-net that watches `watched`, GitHub asked by
/// `gh` for the hundred newest statuses it holds on the commit.
fn state_by(
    origin: &Result<String, String>,
    watched: &str,
    sha: &str,
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<Option<String>, String> {
    let slug = origin.clone()?;
    if let Some(why) = stamped::elsewhere(&slug, watched) {
        return Err(why);
    }
    let statuses = format!("repos/{slug}/commits/{sha}/statuses?per_page=100");
    state(&gh(&["api", statuses.as_str()])?)
}

/// What `commit`, by its whole name, is refused with where it moves
/// a listed file from where it meets origin's `main` and no reader's
/// yes stands, in the repository at `repo`; nothing where none is
/// asked or one stands, which ready's log is told. `Err` where git or
/// GitHub didn't say, which is no yes and judges nothing of the head.
pub fn told(repo: &Path, commit: &str, main: &str) -> Result<Option<String>, String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    let origin = pulls::origin();
    let read = judged(repo, commit, main, &|sha| {
        state_by(&origin, &watched, sha, &|asked| {
            pulls::gh_within(WITHIN, asked)
        })
    })?;
    if let Some(line) = line(&read) {
        eprintln!("merge-net: {line}");
    }
    Ok(refusal(commit, &read))
}

/// What `gh` is asked, to write a reader's yes on the commit `sha` of
/// the repository `slug`, with `id` as what it says.
fn marking(slug: &str, sha: &str, id: &str) -> Vec<String> {
    [
        "api",
        "--method",
        "POST",
        &format!("repos/{slug}/statuses/{sha}"),
        "-f",
        "state=success",
        "-f",
        &format!("context={CONTEXT}"),
        "-f",
        &format!("description={id}"),
    ]
    .map(str::to_owned)
    .to_vec()
}

/// [`write`], from a checkout whose origin is `origin` by a merge-net
/// that watches `watched`, GitHub asked by `gh`.
fn written_by(
    origin: Result<String, String>,
    watched: &str,
    (sha, id): (&str, &str),
    gh: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<(), String> {
    let unwritten = |why: String| {
        format!(
            "merge-net wrote no read on {}, so ready still asks one of it: {why}; ask \
             merge-net his-side-read again from a checkout that can write a status at GitHub",
            short(sha)
        )
    };
    let slug = origin.map_err(unwritten)?;
    if let Some(why) = stamped::elsewhere(&slug, watched) {
        return Err(unwritten(why));
    }
    let asked = marking(&slug, sha, id);
    let asked: Vec<&str> = asked.iter().map(String::as_str).collect();
    gh(&asked).map(drop).map_err(unwritten)
}

/// Write a reader's yes on the commit `sha`, by its whole name, at
/// GitHub under [`CONTEXT`], with `id`, the id of the message that
/// says the commit was read, as what the status says.
pub fn write(sha: &str, id: &str) -> Result<ExitCode, String> {
    let watched =
        std::env::var("MERGE_NET_REPOSITORY").unwrap_or_else(|_| crate::REPOSITORY.to_owned());
    written_by(pulls::origin(), &watched, (sha, id), &|asked| {
        pulls::gh_within(WITHIN, asked)
    })?;
    println!("his-side: {sha} is written as read, by {id}");
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests;
