//! `merge-net ready COMMIT`: whether a branch's head may merge, asked
//! before merging by whatever merges it. It may when it sits on origin's
//! main as it is now, changed-checks built what it named there, and
//! `needs` was asked of the change (`gated.rs`). A head behind main may
//! merge as it stands, as a merge commit, when main moved none of its
//! files since its base, as a rebased head's earlier run is judged
//! ([`speakers`]). Before any of it, the run `ready` started at the head
//! is waited for while it goes (`turn.rs`), a head main already holds is told
//! so, one that meets main at more than one commit is refused (`pull/crosses.rs`),
//! as is one whose pull request someone holds (`pull/held.rs`),
//! a yes GitHub holds on the head stands where main has since
//! moved no path of the head's but pages (`pull/still.rs`),
//! and then the merge-net asked is the one
//! main builds (`built.rs`), or builds that one and hands it the ask
//! (`handed.rs`), and after it, each VM test `needs` named
//! passed as the head builds it (`passes.rs`), the gate of its writers' own
//! passed there where it moves mycelium's folder (`writers.rs`), or
//! at an earlier head it differs from in pages alone
//! (`writers/lent.rs`), or
//! the harness's (`harness.rs`), the rows it changes in the lists
//! that only shrink hold no more than main's do (`lists/rows.rs`), each
//! commit it brings bears main's own address (`address.rs`), and the
//! checks that judge the whole tree pass at what the head lands as
//! (`merged.rs`).
//!
//! On 8 November four checks were red on main by 11:00. changed-checks
//! named each at its merge, but one branch was built before main gained
//! what it collided with, and the others built only some of what was named,
//! or nothing. Both show in nix-offload's record of what passed at each
//! commit (`/var/lib/nix-offload-passed/COMMIT` where its keeper stands,
//! else `~/.local/state/nix-offload/passed/COMMIT`), which keeps a line
//! for each changed-checks run sent that passed, with its arguments.

pub mod added;
pub mod address;
pub mod brought;
pub mod built;
pub mod carried;
pub mod draft;
pub mod handed;
pub mod hangs;
pub mod harness;
pub mod lists;
pub mod merged;
pub mod once;
pub mod overlap;
pub mod own;
pub mod partial;
pub mod passes;
pub mod pull;
pub mod rewired;
pub mod stale;
pub mod stamped;
pub mod stands;
pub mod turn;
pub mod unchanged;
pub mod weighed;
pub mod which;
pub mod writers;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::apart::{
    LISTS, apart, cases_apart, checks_apart, is_cases, is_prose, lines_apart, prose_apart,
};

/// `text` as `ready` says it where the tree, nix or another program
/// wrote it: each letter the terminal kit keeps from a terminal said as
/// a space. Which those are is the kit's to say
/// (`modules/terminal-kit/src/layout/words.rs`): what a terminal obeys
/// and what a reader can't see, and not the joiners that shape a
/// script or the tags that spell a flag. The kit is asked of the whole
/// text (`blanked`), since it keeps a tag by where it stands, straight
/// after a flag or not, which no letter alone tells. The kit drops most
/// of them elsewhere; a space here keeps the words either side apart, as
/// these lines did before. A path is the tree's own text and a check's
/// log is its own,
/// and whoever asked `ready` keeps its last line: a newline in one
/// would forge a line of what `ready` says, and a mark that turns text
/// round would show a path as another.
pub fn plainly(text: &str) -> String {
    terminal_kit::layout::blanked(text).into_owned()
}

/// Whether nix-offload's record for a commit holds a changed-checks run that
/// passed there and built what it named, against a base `on_main` says
/// origin's main holds, so it named everything a merge onto main moves.
/// A run that only named or only kept a base built nothing, and one for
/// another system built none of this one's checks: a Mac's comparison
/// keeps a run line too, and a record brought from one would read as
/// the gate.
pub fn built_there(record: &str, on_main: &dyn Fn(&str) -> bool) -> bool {
    record
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["dir"].is_null())
        .filter_map(|line| line["run"].as_array().cloned())
        .any(|run| {
            let words: Vec<&str> = run.iter().filter_map(serde_json::Value::as_str).collect();
            counts(&words, on_main)
        })
}

/// Whether a run asked with `words` is one a pass stands on: it built
/// what it named, for this system, against main or a base on it. What
/// reads a pass's names (`overlap.rs`) asks it too, so a run that
/// isn't the pass never names what the pass built.
fn counts(words: &[&str], on_main: &dyn Fn(&str) -> bool) -> bool {
    built_ours(words) && given(words, "--base").is_none_or(on_main)
}

/// The word after `flag` among a run's `words`.
fn given<'a>(words: &[&'a str], flag: &str) -> Option<&'a str> {
    let at = words.iter().position(|word| *word == flag)?;
    words.get(at + 1).copied()
}

/// Whether a run asked with `words` built what it named, for this
/// system.
fn built_ours(words: &[&str]) -> bool {
    let built = !words
        .iter()
        .any(|word| matches!(*word, "--name-only" | "--keep-base"));
    built && given(words, "--system").is_none_or(|system| system == crate::SYSTEM)
}

/// What an earlier commit of the same change says of a head with no run of
/// its own.
#[derive(Debug, PartialEq, Eq)]
pub enum Before {
    /// The same change passed at this commit, and main has since moved
    /// none of its files, so the rebase changed nothing it was checked on.
    Clean(String),
    /// The same change passed at this commit, the newest that did, but
    /// main has since moved these of its files, so changed-checks runs
    /// again at the head, however many earlier commits passed.
    Shares(String, Vec<String>),
    /// No commit of the same change passed.
    Unchecked,
}

impl Before {
    /// The commit whose run lets the head merge as it stands, with no run
    /// of its own: one only when main moved none of its files, since no
    /// run saw what main moved.
    pub fn speaker(&self) -> Option<&str> {
        match self {
            Self::Clean(checked) => Some(checked.as_str()),
            Self::Shares(..) | Self::Unchecked => None,
        }
    }
}

/// How many passes of the same change sharing files with main's moves are
/// read before the newest is answered: what main moved since a base is a
/// diff of hundreds of files, so a day of a change's passes isn't each
/// read. Candidates come newest record first (a head behind main before
/// them, as [`speakers`] puts it), not newest base, so a clean
/// pass past these two can go unread; that costs a run at the head, since
/// the cap only ever turns a `Clean` into `Shares`, never the other way.
const SHARING_READ: usize = 2;

/// Whether the head is the same change as one of `candidates`, newest
/// first, that a changed-checks run passed at (its `record`, judged as
/// `built_there` does with `on_main`). `same` says, of a candidate,
/// whether it makes the same change and, if so, which files it shares
/// with what main moved since the base it was checked on, as `shared`
/// works them out. On 8 November a
/// rule let a change merge after a rebase onto main without running its
/// checks again when main's new commits share none of its files, so the
/// gate takes what the rule takes. When they share some, only changed-checks
/// at the head counts, since which checks read a file shows only in their
/// derivations: on 9 November #2504 merged with words.json's checks rerun
/// at its head after main moved two other of its files, which no check
/// that ran read. Nix builds only what the rebase moved, and takes the
/// rest from the builders. Passing at more commits speaks no louder: no
/// run saw what main moved since, and at 11:07 on 26 November #6727,
/// passed at two commits, merged as it stood after main moved a file it
/// shared, so formatting went red on main. A change main outruns takes
/// main in and runs again at the head that makes.
pub fn checked_before(
    candidates: &[String],
    record: &dyn Fn(&str) -> String,
    on_main: &dyn Fn(&str) -> bool,
    same: &dyn Fn(&str) -> Option<Vec<String>>,
) -> Before {
    let mut newest_shared: Option<(String, Vec<String>)> = None;
    let mut sharing = 0;
    for candidate in candidates {
        if sharing == SHARING_READ {
            break;
        }
        if !built_there(&record(candidate), on_main) {
            continue;
        }
        let Some(shared) = same(candidate) else {
            continue;
        };
        if shared.is_empty() {
            return Before::Clean(candidate.clone());
        }
        sharing += 1;
        newest_shared.get_or_insert((candidate.clone(), shared));
    }
    newest_shared.map_or(Before::Unchecked, |(newest, shared)| {
        Before::Shares(newest, shared)
    })
}

/// The commits whose changed-checks runs may speak for `head`, newest
/// first, from the `candidates` of the same change: `head` itself first
/// when it's `behind` origin's main, since its own run checked it against
/// the main it branched from, as an earlier commit's run checks a rebased
/// head. A head on main with a run of its own is judged by it before
/// this, so it never speaks for itself here.
pub fn speakers(head: &str, behind: bool, candidates: &[String]) -> Vec<String> {
    let others = candidates
        .iter()
        .filter(|candidate| *candidate != head)
        .cloned();
    if behind {
        std::iter::once(head.to_owned()).chain(others).collect()
    } else {
        others.collect()
    }
}

/// What `then` makes of `candidate`'s base (`base_of`), only when the
/// change from that base to it has the patch id `change` (`id_of`).
/// Nearly every candidate is another change, and its id, from a diff of
/// that change alone, tells it apart in milliseconds, while what main
/// moved since a base hours old is a diff of hundreds of files, with
/// renames found. On 9 November the gate read that for each of a day's
/// 1,245 passed records before it compared ids, so `ready` took five
/// minutes and the review tool's merge gave up on #2687.
pub fn when_same<T>(
    candidate: &str,
    change: &str,
    base_of: impl Fn(&str) -> Option<String>,
    id_of: impl Fn(&str, &str) -> Option<String>,
    then: impl FnOnce(String) -> Option<T>,
) -> Option<T> {
    let base = base_of(candidate)?;
    if id_of(&base, candidate).as_deref() != Some(change) {
        return None;
    }
    then(base)
}

/// The paths renamed or deleted from `base` to `head` in the repo at
/// `repo`, by their old names, each as the tree had it (`-z`). In
/// git's quoting, as they were read until 9 December, a path with a
/// quote or an accent in it was a name no file's words hold, so a file
/// the other side moved that names it left a pass standing.
pub fn gone_in(repo: &Path, base: &str, head: &str) -> Result<Vec<String>, String> {
    let asked = ["diff", "--name-status", "-z", "-M", "--diff-filter=DR"];
    taken_away(&crate::said_at(
        repo,
        &[&asked[..], &[base, head]].concat(),
    )?)
}

/// The old name of each path in what git `said` went away, each word
/// ended by a NUL: how it went, its old name and, where renamed, its
/// new. Anything else is no list of paths, and is why not rather than
/// a shorter list, which would read as fewer paths taken away.
fn taken_away(said: &str) -> Result<Vec<String>, String> {
    let (mut parts, mut gone) = (said.split('\0'), Vec::new());
    while let Some(how) = parts.next().filter(|how| !how.is_empty()) {
        let renamed = how.starts_with('R');
        let mut named = || parts.next().filter(|name| !name.is_empty());
        let old = named().filter(|_| renamed || how == "D");
        match old {
            Some(old) if !renamed || named().is_some() => gone.push(old.to_owned()),
            _ => {
                return Err(format!(
                    "git said a path went {how:?}, which is no path deleted, or renamed, \
                     with each of its names"
                ));
            }
        }
    }
    Ok(gone)
}

/// What `file` holds at `rev` in the repo at `repo`: nothing where
/// the commit has no such path, and git's reason where it has one git
/// couldn't show. Until 8 December both read as an empty file, so a
/// file whose object a clone lacked named no path the other side took
/// away, and a pass that move had left stale stood.
pub fn text_at(repo: &Path, rev: &str, file: &str) -> Result<String, String> {
    // A name git gave in bytes that are no text is read with this
    // mark where each was, and so names no one file: a file truly
    // named with the mark may stand beside it, and would be read in
    // its place. Either is told as one git couldn't show, which
    // costs a build.
    if file.contains(char::REPLACEMENT_CHARACTER) {
        return Err(format!(
            "{file} is named in bytes that are no text, or with the mark such bytes \
             are read as, so git can't be asked what {rev} holds there"
        ));
    }
    let named = format!("{rev}:{file}");
    let shown = crate::git_at(repo, &["show", &named]);
    if shown.is_ok() {
        return shown;
    }
    // The commit's folders are asked for the path by its very name,
    // which reads no file: where git lists them and names none such,
    // the commit has none. A folder git can't read on the way is no
    // path the commit lacks, and nor is a commit git doesn't know.
    // No `--` parts the commit from the path: after the end of the
    // options git takes one for a path to list too.
    let listed = crate::gits::git()
        .arg("-C")
        .arg(repo)
        .args(["--literal-pathspecs", "ls-tree", "--full-tree", "-z"])
        .args(["--end-of-options", rev, file])
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    if listed.status.success() && listed.stdout.is_empty() {
        return Ok(String::new());
    }
    shown
}

/// One side of a rebase: the files it changed, the paths it renamed or
/// deleted, and what a file holds on that side.
pub struct Side<'a> {
    pub changed: &'a [String],
    pub gone: &'a [String],
    pub text: &'a dyn Fn(&str) -> String,
}

/// The files a branch shares with what main moved since its base: those
/// both changed, and those either side changed that name a path the other
/// renamed or deleted. On 9 November #2597 renamed a script after #2613,
/// merged since its run, named the old path in a list #2597 never touched,
/// and main broke when #2597 merged with no run of its own.
pub fn shared(branch: &Side, main: &Side) -> Vec<String> {
    let mut shared: Vec<String> = main
        .changed
        .iter()
        .filter(|file| branch.changed.contains(file))
        .cloned()
        .collect();
    for file in names_gone(branch, main) {
        if !shared.contains(&file) {
            shared.push(file);
        }
    }
    shared
}

/// The files either side changed that name a path the other renamed or
/// deleted, which no earlier run speaks for, since the run that reads the
/// old path never saw it gone.
fn names_gone(branch: &Side, main: &Side) -> Vec<String> {
    let mut naming: Vec<String> = Vec::new();
    for (side, other) in [(main, branch), (branch, main)] {
        // No file is read where the other side took nothing away.
        let changed = side.changed.iter().filter(|_| !other.gone.is_empty());
        for file in changed {
            let text = (side.text)(file);
            if !naming.contains(file) && other.gone.iter().any(|path| names(&text, file, path)) {
                naming.push(file.clone());
            }
        }
    }
    naming
}

/// Whether `text`, the file at `file`, names `path`: whole, from the
/// repository's root, or from the file's own folder, as a Nix path does.
fn names(text: &str, file: &str, path: &str) -> bool {
    let folder = file.rfind('/').map_or("", |at| &file[..=at]);
    holds(text, path)
        || path
            .strip_prefix(folder)
            .is_some_and(|near| !folder.is_empty() && holds(text, &format!("./{near}")))
}

/// Whether `text` holds `path`, as the tree has it or as a string of
/// code spells it.
fn holds(text: &str, path: &str) -> bool {
    text.contains(path) || as_code_spells(path).is_some_and(|spelling| text.contains(&spelling))
}

/// `path` as a string of JSON, Nix or Rust spells it, where that is
/// not as the tree has it: a quote, a backslash, a tab or a line's end
/// each written after a backslash. Until 9 December a path taken away
/// was read in git's quoting, which spells them so, and a file naming
/// it in a string was found; read as the tree has it alone, it wasn't.
fn as_code_spells(path: &str) -> Option<String> {
    let letters = path.chars().map(|letter| match letter {
        '"' => "\\\"".to_owned(),
        '\\' => "\\\\".to_owned(),
        '\t' => "\\t".to_owned(),
        '\n' => "\\n".to_owned(),
        plain => plain.to_string(),
    });
    let spelling: String = letters.collect();
    (spelling != path).then_some(spelling)
}

/// Whether `file`, which the branch shares with main, is a JSON file, a
/// folder's checks.nix, a list of modules, a pytest file or a note in
/// docs/, both changed `apart`, so it stands as two files would.
/// One naming a path either side renamed or deleted stays shared, as
/// `shared` holds. `base` gives a file where the branch was checked from,
/// and `checked` where it was checked at.
pub fn stands_apart(
    file: &str,
    branch: &Side,
    main: &Side,
    base: &dyn Fn(&str) -> String,
    checked: &dyn Fn(&str) -> String,
) -> bool {
    let json = std::path::Path::new(file)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
    let checks = file == "checks.nix" || file.ends_with("/checks.nix");
    let read: fn(&str, &str, &str, &str) -> bool = if file == "checks.nix" {
        // The root's checks.nix gives checks and lists every folder's.
        |base, branch, main, head| {
            checks_apart(base, branch, main, head) || lines_apart(base, branch, main, head)
        }
    } else if LISTS.contains(&file) {
        lines_apart
    } else if checks {
        checks_apart
    } else if is_cases(file) {
        cases_apart
    } else if is_prose(file) {
        prose_apart
    } else if json {
        apart
    } else {
        return false;
    };
    let both = [branch, main]
        .iter()
        .all(|side| side.changed.iter().any(|changed| changed == file));
    if !both {
        return false;
    }
    let head = (branch.text)(file);
    let names_gone = branch
        .gone
        .iter()
        .chain(main.gone)
        .any(|path| holds(&head, path));
    !names_gone && read(&base(file), &checked(file), &(main.text)(file), &head)
}

/// The commits a passed record was kept for in the last day, newest
/// first: nix-offload's here, and those brought from another machine
/// (`passes.rs`). Round 1 of #8139: a brought gate was read for its own
/// commit but never listed, so a head rebased since couldn't find it as
/// an earlier commit of the same change, as it finds one gated here.
pub fn recent_records() -> Vec<String> {
    let brought = passes::brought(&crate::state::State::from_env().root, "");
    match record_of("") {
        Some(own) => recent_in(&[own.as_path(), brought.as_path()]),
        None => recent_in(&[brought.as_path()]),
    }
}

/// The commits a record in any of `folders` was written for in the
/// last day, the one written last first, each once. Only a commit's
/// own name is one: these are handed to git and written into the
/// flake nix is asked of (`carried.rs`).
pub fn recent_in(folders: &[&Path]) -> Vec<String> {
    let day_ago = std::time::SystemTime::now() - std::time::Duration::from_hours(24);
    let mut kept: Vec<(std::time::SystemTime, String)> = folders
        .iter()
        .flat_map(|folder| fs::read_dir(folder).into_iter().flatten())
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let at = entry.metadata().ok()?.modified().ok()?;
            let name = entry.file_name().into_string().ok()?;
            let commit = name.len() == 40 && name.bytes().all(|byte| byte.is_ascii_hexdigit());
            (at >= day_ago && commit).then_some((at, name))
        })
        .collect();
    kept.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut seen = std::collections::HashSet::new();
    kept.into_iter()
        .map(|(_, name)| name)
        .filter(|name| seen.insert(name.clone()))
        .collect()
}

/// Where nix-offload's keeper keeps what passed, which only it may change,
/// as nix-offload's `keep::FOLDER` names it.
const KEPT: &str = "/var/lib/nix-offload-passed";

/// The keeper's socket unit, as `keep::UNIT` names it: there while the
/// machine runs the keeper, so a folder one left behind isn't read.
const KEEPER: &str = "/etc/systemd/system/nix-offload-keep.socket";

/// nix-offload's folder under the account's state.
pub fn offload_state() -> Option<PathBuf> {
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))?;
    Some(state.join("nix-offload"))
}

/// The file nix-offload keeps what passed at `commit` in: its keeper's,
/// where the machine has one, else the account's own.
pub fn record_of(commit: &str) -> Option<PathBuf> {
    if Path::new(KEEPER).exists() {
        return Some(Path::new(KEPT).join(commit));
    }
    Some(offload_state()?.join("passed").join(commit))
}

/// What passed at `commit`: nix-offload's lines for it in `own`, then
/// those brought from another machine under the net's state at `root`
/// (`passes.rs`), each on a line of its own. Until 5 December only the
/// VM tests' passes were read from what was brought, so a gate counted
/// only on the machine that merged, and every gate a seat was asked
/// for waited its turn on that seat's one machine. A changed-checks run
/// another machine kept for the commit counts as one kept here does.
pub fn record_in(own: Option<&Path>, root: &Path, commit: &str) -> String {
    let own = own
        .and_then(|file| fs::read_to_string(file).ok())
        .unwrap_or_default();
    let brought = passes::brought_at(root, commit);
    let between = if own.is_empty() || own.ends_with('\n') {
        ""
    } else {
        "\n"
    };
    format!("{own}{between}{brought}")
}

/// What passed at `commit`, here or brought from another machine, or
/// nothing ([`record_in`]).
pub fn record(commit: &str) -> String {
    record_in(
        record_of(commit).as_deref(),
        &crate::state::State::from_env().root,
        commit,
    )
}

#[cfg(test)]
mod tests;
