//! The misses Joel found himself, and whether the check each one's owner
//! named runs here: a miss closes on the merge itself, read from the
//! repository's main, once this machine runs it, never on the owner's word
//! that a check exists. Long because its cases each replay a miss the card
//! misread, and they read best beside the rule each one pins.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Class, DAY, Measure, count, first_owner, lines, seconds};
use crate::findings::shown::Live;
use crate::hour::mains;
use crate::{axes, command, now_ms, write_whole};

pub mod asked;
mod held;
#[cfg(test)]
mod read_on;
mod running;
pub mod spared;
// The causes measure lists the mesh's files by when they were written
// here, as this one does.
pub(super) mod symbiosis;
mod tested;

pub use held::{BLIND, HELD, held};
use running::LASTING;
pub(super) use running::PACKAGES;
pub use running::{UNRUN, UNSEEN, hosts_resumed, hosts_started};
pub use symbiosis::{Findings, KEY as FINDINGS, findings, held_for_good, held_unseen};
pub use tested::{UNTESTED, untested};

/// How far before the oldest miss naming a repository its main is read: a
/// check may be one that merged a little before Joel found the miss. Two
/// days of a busy main is some 9,000 merges, read in about a second.
const BEFORE: i64 = 2 * DAY;

/// A change a check names, such as `core #4568`: its repository, as cadence
/// calls it, and its number there.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Named {
    pub repo: String,
    pub number: u64,
}

/// The checkouts whose mains cadence can read, by the name a check calls
/// each by, lowercased: core's and the harness's mirrors, and any the
/// machine names with `--checkout`.
pub type Checkouts = BTreeMap<String, PathBuf>;

/// The repository the word ending `before` names, as the word before a
/// `#N`: lowercased, its quotes and punctuation trimmed and any owner
/// before a `/` dropped, so "`core`", "Jitsusama/core.nix" and
/// "core.nix" are one.
fn repo_word(before: &str) -> String {
    let word = before
        .trim_end()
        .rsplit(|c: char| c.is_whitespace() || c == '(' || c == ',')
        .next()
        .unwrap_or_default()
        .trim_matches(|c: char| !c.is_ascii_alphanumeric())
        .to_lowercase();
    match word.rsplit('/').next().unwrap_or_default() {
        "core.nix" | "core-nix" => "core".to_owned(),
        "agentic-harness.pi" | "agentic-harness-pi" | "agentic-harness" => "harness".to_owned(),
        other => other.to_owned(),
    }
}

/// The changes `check` names in a repository cadence can read: each `#N`
/// after its name, as `core #4568`, `core#4500` or `harness #1592`. A
/// number after any other word, such as a memory's, names nothing here.
fn named(check: &str, repos: &Checkouts) -> Vec<Named> {
    check
        .match_indices('#')
        .filter_map(|(at, _)| {
            let digits: String = check[at + 1..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            let repo = repo_word(&check[..at]);
            repos.contains_key(&repo).then_some(())?;
            Some(Named {
                repo,
                number: digits.parse().ok()?,
            })
        })
        .collect()
}

/// Every change the misses' checks name in a repository cadence can read,
/// each with when its miss was found, so each main is read from there.
fn named_in(text: &str, repos: &Checkouts) -> Vec<(Named, i64)> {
    lines(text)
        .filter_map(|miss| {
            let at = seconds(&miss["at"])?;
            let check = miss["check"].as_str()?;
            Some(
                named(check, repos)
                    .into_iter()
                    .map(move |change| (change, at)),
            )
        })
        .flatten()
        .collect()
}

/// The pull requests a main's merge subjects say they merged: GitHub's
/// "Merge pull request #N from", or a squashed merge's trailing "(#N)". A
/// revert's subject ends with its own number, not the one it undoes.
pub(in crate::hour::measures) fn merged_numbers(subjects: &str) -> BTreeSet<u64> {
    subjects
        .lines()
        .filter_map(|subject| {
            let number = match subject.strip_prefix("Merge pull request #") {
                Some(rest) => rest.split_once(" from ")?.0,
                None => subject.trim_end().strip_suffix(')')?.rsplit_once("(#")?.1,
            };
            number.parse().ok()
        })
        .collect()
}

/// Each repository whose main must be read for `wanted`, and from when:
/// `BEFORE` its oldest miss whose change isn't yet `known` merged.
fn walks(wanted: &[(Named, i64)], known: &BTreeSet<Named>) -> BTreeMap<String, i64> {
    let mut since: BTreeMap<String, i64> = BTreeMap::new();
    for (change, at) in wanted.iter().filter(|(change, _)| !known.contains(change)) {
        let from = since.entry(change.repo.clone()).or_insert(at - BEFORE);
        *from = (*from).min(at - BEFORE);
    }
    since
}

/// Whether `repo`'s changes can't be told by number on the main at
/// `path`: the harness's, once its mirror is core's. The harness's own
/// repository numbered its changes apart from core's, so a number there
/// names core's change, another one, and reading it would call a harness
/// change merged, or say when, by a change that isn't it. A change not
/// known merged by then stays unmerged, which asks its owner: that
/// repository takes no more merges, so the check wants another change.
/// `None` where git can't say whose the mirror is, which reads no number
/// either, as a main unread: a guess would be the same wrong reading.
fn renumbered(repo: &str, path: &Path) -> Option<bool> {
    if repo == "harness" {
        axes::landings::in_core(path)
    } else {
        Some(false)
    }
}

/// The changes of `wanted` merged, `known` among them, and the repositories
/// whose main couldn't be read: each repository still wanting one has its
/// main's first-parent subjects read, from its main as `main_of` finds
/// it, on from what `folder` keeps of it ([`main_since`]).
fn merged(
    wanted: &[(Named, i64)],
    repos: &Checkouts,
    known: &BTreeSet<Named>,
    folder: &Path,
) -> (BTreeSet<Named>, BTreeSet<String>) {
    let mut found = known.clone();
    let mut unread = BTreeSet::new();
    for (repo, since) in walks(wanted, known) {
        let Some(path) = repos.get(&repo) else {
            continue;
        };
        match renumbered(&repo, path) {
            Some(false) => {}
            Some(true) => continue,
            None => {
                eprintln!(
                    "cadence: couldn't tell whose main {repo}'s is at {}",
                    path.display()
                );
                unread.insert(repo);
                continue;
            }
        }
        // An unread main leaves its misses open, which is safe, but says
        // why: at 10:10 on 15 November World's merge went unfound and
        // nothing told which step failed.
        let commits = main_since(folder, &repo, path, since).unwrap_or_else(|said| {
            eprintln!("cadence: {said}");
            unread.insert(repo.clone());
            Vec::new()
        });
        let numbers: BTreeSet<u64> = commits
            .iter()
            .flat_map(|commit| merged_numbers(&commit.said))
            .collect();
        found.extend(
            wanted
                .iter()
                .filter(|(change, _)| change.repo == repo && numbers.contains(&change.number))
                .map(|(change, _)| change.clone()),
        );
    }
    (found, unread)
}

/// The commits on the first-parent line of `repo`'s main, in its checkout
/// at `path`, since `since`, in seconds, newest first, each said by its
/// subject; or what to say of a main that didn't read. They are read on
/// from what `folder` keeps of that main, so an hour reads only what
/// merged since the one before, as [`mains::since`] says.
fn main_since(
    folder: &Path,
    repo: &str,
    path: &Path,
    since: i64,
) -> Result<Vec<mains::Commit>, String> {
    let path = path.to_string_lossy();
    let main = main_of(&path);
    let ask = mains::Ask {
        name: repo,
        more: &[],
        main,
        since,
        now: now_ms() / 1000,
    };
    let git = |words: &[&str]| command("git", &[&["-C", &path], words].concat());
    mains::since(folder, &ask, &git)
        .map_err(|error| format!("couldn't read {repo}'s {main} at {path}: {error}"))
}

/// A checkout's main, as a full ref name so no other ref can shadow it:
/// its prefetched `origin/main`, which git's background prefetch keeps
/// fresh while plain fetches fail, where that holds its `origin/main`;
/// else its `origin/main`; with only a prefetch, that; with neither, its
/// own `main`. The prefetch is taken over origin's only as a descendant
/// of it, as update-to-main takes a fetched main, since committer dates
/// say nothing of order: a prefetch that stopped before a push rewrote
/// main can't outrank a fetched main that dropped its merges. Where the
/// two have diverged, the checkout can't say which is fresher, so
/// origin's is read, as it was before the prefetch was, and the
/// divergence is said, since a fetch would settle it; where both have
/// stopped, nothing here can tell that main was rewritten.
fn main_of(path: &str) -> &'static str {
    let git = |args: &[&str]| command("git", &[&["-C", path], args].concat()).is_ok();
    let has = |name: &str| {
        git(&[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{name}^{{commit}}"),
        ])
    };
    let holds = |newer: &str, older: &str| git(&["merge-base", "--is-ancestor", older, newer]);
    match (has(PREFETCHED_MAIN), has(ORIGIN_MAIN)) {
        (true, true) if holds(PREFETCHED_MAIN, ORIGIN_MAIN) => PREFETCHED_MAIN,
        (true, true) => {
            if !holds(ORIGIN_MAIN, PREFETCHED_MAIN) {
                eprintln!(
                    "cadence: {path}'s prefetched main and origin/main have diverged, so \
                     origin/main is read; a fetch would settle it"
                );
            }
            ORIGIN_MAIN
        }
        (false, true) => ORIGIN_MAIN,
        (true, false) => PREFETCHED_MAIN,
        (false, false) => OWN_MAIN,
    }
}

/// A checkout's own main.
const OWN_MAIN: &str = "refs/heads/main";

/// Where a fetch keeps origin's main.
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";

/// Where git's background prefetch (`git maintenance`) keeps origin's main.
const PREFETCHED_MAIN: &str = "refs/prefetch/remotes/origin/main";

/// The misses in `text`, each closed once its check merged on a main
/// cadence reads, core's and the harness's, as `folder` and pi-packages
/// keep them, and each of `checkouts`, as `NAME=PATH`, and runs here, as
/// the last of `switches` and the pi hosts' runtimes say. The changes
/// found merged are kept in `folder`, so a main is never read again for
/// them, and so are those seen running, so a closed miss stays closed.
/// The `findings` of the work system are judged in the same pass, so the
/// mains are walked and what runs here is read once for both: it gives
/// the misses' measure, and the findings' as of `now`.
///
/// # Errors
///
/// Where the changes found merged can't be kept.
pub fn checked_beside(
    text: &str,
    folder: &Path,
    checkouts: &[String],
    switches: &str,
    findings: Option<&Findings>,
    now: i64,
) -> io::Result<(Measure, Option<Measure>)> {
    let beside = findings.map_or("", Findings::text);
    let both = if beside.is_empty() {
        text.to_owned()
    } else {
        format!("{text}\n{beside}")
    };
    // Each measure judges its own lines, never the two joined, so a
    // finding can't be read as a miss Joel found himself.
    judged(&both, folder, checkouts, switches, |repos, judged| {
        (
            open_misses(text, repos, judged),
            findings.map(|found| found.measured(repos, judged, now)),
        )
    })
}

/// How each of `said`, an owner's reply naming the change that fixed a
/// line, with when its line was filed in seconds, stands here: it runs
/// once a change it names in a repository cadence reads, merged since the
/// line was filed, runs here, and is merged once one has merged but none
/// runs yet. A change merged before its line was filed can't have fixed
/// it, so it counts for nothing. Each is judged as a miss's check is, from
/// the merges and runs the misses keep in `folder`, so a change seen
/// running for either is known to both, keyed by its words and when. One
/// naming a change in a main that doesn't read this hour is judged from
/// the mains that do: wholly where one of theirs runs, as merged at least
/// where one merged, and not at all otherwise, so its line stands as it
/// was rather than its fix counting for nothing.
///
/// # Errors
///
/// Where the changes found merged can't be kept.
pub fn live(
    said: &[(String, i64)],
    folder: &Path,
    checkouts: &[String],
    switches: &str,
) -> io::Result<Lives> {
    let text = said
        .iter()
        .filter_map(|(text, at)| {
            let at = Timestamp::from_second(*at).ok()?.to_string();
            Some(serde_json::json!({ "at": at, "check": text }).to_string())
        })
        .collect::<Vec<_>>()
        .join("\n");
    judged(&text, folder, checkouts, switches, |repos, judged| {
        let (merged_at, unlogged) = merged_at(said, repos, judged.merged, folder);
        said.iter()
            .map(|(text, since)| {
                let unread =
                    |c: &Named| judged.unread.contains(&c.repo) || unlogged.contains(&c.repo);
                let (unseen, changes): (Vec<Named>, Vec<Named>) =
                    named(text, repos).into_iter().partition(unread);
                let merged: Vec<&Named> = changes
                    .iter()
                    .filter(|c| merged_at.get(*c).is_some_and(|at| at >= since))
                    .filter(|c| judged.merged.contains(*c))
                    .collect();
                let live = if merged.iter().any(|c| !judged.unrun.contains_key(*c)) {
                    Live::Runs
                } else if merged.is_empty() {
                    Live::No
                } else {
                    Live::Merged
                };
                ((text.clone(), *since), live, unseen.is_empty())
            })
            .fold(Lives::default(), |mut lives, (said, live, whole)| {
                // A change in a main unread this hour might be the one
                // that merged or runs, so only a change seen running is
                // sure enough to judge the reply by, and one seen merged
                // says only that it merged at least.
                match (live, whole) {
                    (Live::Merged, false) => {
                        lives.merged_at_least.insert(said);
                    }
                    (Live::No, false) => {}
                    (live, _) => {
                        lives.judged.insert(said, live);
                    }
                }
                lives
            })
    })
}

/// How the changes each reply names stand here this hour, keyed by the
/// reply's words and when its line was filed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Lives {
    /// Each reply judged as it stands.
    pub judged: BTreeMap<(String, i64), Live>,
    /// Each reply a main that read shows merged, beside a change in one
    /// that didn't: merged at least, though the unread one may run.
    pub merged_at_least: BTreeSet<(String, i64)>,
}

/// When each change `said` names that is among `merged` merged on its
/// repository's main, in seconds, read from the main back to the oldest
/// line naming one there. The changes found merged are kept without when,
/// so this is read again, but only for a repository where one was found,
/// and from what `folder` keeps of its main ([`main_since`]); a main
/// whose log doesn't read is given back apart, so its changes are left
/// unjudged rather than counting for nothing.
fn merged_at(
    said: &[(String, i64)],
    repos: &Checkouts,
    merged: &BTreeSet<Named>,
    folder: &Path,
) -> (BTreeMap<Named, i64>, BTreeSet<String>) {
    let mut since: BTreeMap<String, i64> = BTreeMap::new();
    for (text, at) in said {
        for change in named(text, repos)
            .into_iter()
            .filter(|c| merged.contains(c))
        {
            let from = since.entry(change.repo).or_insert(*at);
            *from = (*from).min(*at);
        }
    }
    let mut found = BTreeMap::new();
    let mut unlogged = BTreeSet::new();
    for (repo, since) in since {
        let Some(path) = repos.get(&repo) else {
            continue;
        };
        // When a change known merged did so can be read no more, so its
        // replies are left unjudged, as with a main that doesn't read.
        if renumbered(&repo, path) != Some(false) {
            unlogged.insert(repo);
            continue;
        }
        let commits = match main_since(folder, &repo, path, since) {
            Ok(commits) => commits,
            // A change already known merged is read only here, so a main
            // that stops reading would leave its replies unjudged hour
            // after hour with nothing saying why.
            Err(said) => {
                eprintln!("cadence: {said}");
                unlogged.insert(repo);
                continue;
            }
        };
        for commit in &commits {
            // The commits run newest first, so a change merged twice
            // keeps its latest merge.
            for number in merged_numbers(&commit.said) {
                found
                    .entry(Named {
                        repo: repo.clone(),
                        number,
                    })
                    .or_insert(commit.at);
            }
        }
    }
    (found, unlogged)
}

/// What `then` makes of the checks of `text`'s lines, each shaped as a
/// miss, once they are judged as the misses' are.
fn judged<T>(
    text: &str,
    folder: &Path,
    checkouts: &[String],
    switches: &str,
    then: impl FnOnce(&Checkouts, &Judged<'_>) -> T,
) -> io::Result<T> {
    let repos = checkouts_of(folder, checkouts);
    let kept_at = folder.join("merged.json");
    let known = std::fs::read_to_string(&kept_at)
        .ok()
        .and_then(|kept| serde_json::from_str(&kept).ok())
        .unwrap_or_default();
    let (found, unread) = merged(&named_in(text, &repos), &repos, &known, folder);
    if found != known {
        write_whole(&kept_at, &serde_json::to_string(&found)?)?;
    }
    let wanted = wanted_merged(text, &repos, &found);
    let unrun = running::unrun(&wanted, &repos, switches, folder);
    let here = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
    let judged = Judged {
        merged: &found,
        unread: &unread,
        unrun: &unrun,
        here: here.trim(),
    };
    Ok(then(&repos, &judged))
}

/// The checkouts whose mains cadence reads: core's and the harness's, as
/// `folder` and pi-packages keep them, and each of `checkouts`, as
/// `NAME=PATH`.
pub(super) fn checkouts_of(folder: &Path, checkouts: &[String]) -> Checkouts {
    let mut repos = Checkouts::from([
        ("core".to_owned(), folder.join("core.git")),
        ("harness".to_owned(), axes::landings::harness_mirror()),
    ]);
    for named in checkouts {
        if let Some((name, path)) = named.split_once('=') {
            repos.insert(name.to_lowercase(), path.into());
        }
    }
    repos
}

/// The changes the misses' checks name now that have merged: only these
/// are asked whether they run, since `merged` keeps every one ever found.
fn wanted_merged(text: &str, repos: &Checkouts, merged: &BTreeSet<Named>) -> BTreeSet<Named> {
    named_in(text, repos)
        .into_iter()
        .map(|(change, _)| change)
        .filter(|change| merged.contains(change))
        .collect()
}

/// What each miss in `misses.jsonl` was, in Joel's own words and when he
/// said them, in `zone`, by the text the misses measure names it with. The
/// card tells him one is fixed in these words, since a cause in a
/// session's words tells him nothing he can place: on 16 November he asked
/// that everything reaching him say what it belongs to without his looking
/// it up. Two misses named alike keep the older's words, as the card can't
/// tell them apart either.
#[must_use]
pub fn said(text: &str, zone: &TimeZone) -> BTreeMap<String, String> {
    let mut said = BTreeMap::new();
    for miss in lines(text) {
        let Some(words) = miss["words"].as_str() else {
            continue;
        };
        let when = miss["at"]
            .as_str()
            .and_then(|at| at.parse::<Timestamp>().ok())
            .map(|at| {
                at.to_zoned(zone.clone())
                    .strftime(" on %-d %b at %H:%M")
                    .to_string()
            })
            .unwrap_or_default();
        // One line of the card each: a newline in his words would end it,
        // and a double quote inside would close the quote early.
        let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let words = words.replace('"', "'");
        said.entry(named_as(&miss).to_owned())
            .or_insert_with(|| format!("what you ran into{when}, \"{words}\""));
    }
    said
}

/// The text a miss is named by on the card and in the hour it keeps: its
/// owner's account of what went wrong, else Joel's own words.
fn named_as(miss: &Value) -> &str {
    miss["what"]
        .as_str()
        .or_else(|| miss["words"].as_str())
        .unwrap_or_default()
}

/// The key of the misses their owners said in the last day were none.
pub const SAID_NONE: &str = "misses-said-none";

/// Whether its owner said `miss` was none, with why, through
/// `pain-points test --none`: a pain heard as a miss that wasn't one, such
/// as his reassurance, can't name a test, so the owner's word closes it
/// instead, as a finding closes on its owner's word of why it's expected.
/// A reason with no time it was said stays open, since the card couldn't
/// show it for its day.
fn no_miss(miss: &Value) -> bool {
    said_with_time(miss, Said::None)
}

/// The key of the misses their owners said in the last day were fixed
/// with no check to name.
pub const SAID_FIXED: &str = "misses-said-fixed";

/// Whether its owner said `miss` was fixed with no check to name, with
/// how, through `pain-points test --fixed`: a hurt mended by a change of
/// conduct or of a page, such as a session no longer asking him what isn't
/// his, has no test to run, so the owner's word closes it, read on the
/// card a day rather than told as a check now catching it. A word with no
/// time it was said stays open, as a none's does. One beside a check is
/// judged by that check, still to run or run, as pain-points' listener
/// reads it, and its writer refuses to write both.
fn fixed_unchecked(miss: &Value) -> bool {
    let checked = miss.get("check").is_some_and(|check| !check.is_null());
    said_with_time(miss, Said::Fixed) && !checked
}

/// What an owner can say closes a miss with no check: that it was none,
/// or fixed with none to name.
#[derive(Clone, Copy)]
enum Said {
    None,
    Fixed,
}

impl Said {
    /// The line's field for what was said, and for when.
    fn fields(self) -> (&'static str, &'static str) {
        match self {
            Said::None => ("none", "none_at_ms"),
            Said::Fixed => ("fixed", "fixed_at_ms"),
        }
    }
}

/// Whether `miss` holds what's `said` of it, not blank, and when.
fn said_with_time(miss: &Value, said: Said) -> bool {
    let (field, at) = said.fields();
    let words = miss[field]
        .as_str()
        .is_some_and(|words| !words.trim().is_empty());
    words && miss[at].is_i64()
}

/// Whether pain-points closed `miss` on a commit it found in the core this
/// machine switched to, so its fix runs here.
fn closed(miss: &Value) -> bool {
    miss["heard_by"] == PAIN_POINTS && miss["closed_by"].is_string()
}

/// Whether `miss` leaves the open misses without being told fixed by a
/// check: one its owner said was none, which wasn't, and one said fixed
/// with no check, whose how the card shows a day instead. The open misses
/// and the misses forgotten untold both read it, so a miss never leaves
/// the one without the other. One the keeper once carried into the asks
/// list stays: that list tracked its fix until it stopped being written
/// on 29 November, and 23 of his pains carried there were left open in
/// no place at all, so a line's `carried` says nothing now.
fn left_unfixed(miss: &Value) -> bool {
    no_miss(miss) || fixed_unchecked(miss)
}

/// Takes from `open`, last hour's open misses as the card listed them,
/// each miss that left them unfixed by `text`, so the hour closes it
/// without telling Joel it's fixed. At 21:10 on 24 November the card told
/// him his process path stuck in the footer was fixed as it left the open
/// misses, with its fix days off. The card tells a miss fixed by its words
/// alone, so a line goes when some miss in its words left unfixed and the
/// ledger holds none in its words and owner still to close, as one moved
/// to a new owner since; another owner's miss in the same words stays.
pub fn forget_unfixed(text: &str, open: &mut Vec<String>) {
    let (unfixed, to_close): (Vec<Value>, Vec<Value>) = lines(text).partition(left_unfixed);
    let words: Vec<&str> = unfixed.iter().map(named_as).collect();
    let still: Vec<(&str, String)> = to_close
        .iter()
        .map(|miss| {
            let owner = first_owner(miss["owner"].as_str().unwrap_or_default());
            (named_as(miss), owner)
        })
        .collect();
    let forgotten = |line: &String| {
        // A line is its words, then its owner, then any note, which opens
        // with a comma, as the open misses write each.
        let (what, rest) = line.rsplit_once(" · ").unwrap_or((line.as_str(), ""));
        let owner = rest.split(',').next().unwrap_or_default();
        words.contains(&what) && !still.iter().any(|(w, o)| *w == what && o == owner)
    };
    open.retain(|line| !forgotten(line));
}

/// The misses in `text` their owners said in the day before `now` were
/// none, each with why, shown unjudged so the word that closed each is
/// read before it goes; none when no owner said so in that day. It's
/// filed with the cells' health, as the untested misses are, since a
/// measure of the misses' own class left unjudged would leave every miss
/// unjudged on the card.
#[must_use]
pub fn said_none(text: &str, now: i64) -> Option<Measure> {
    said_in_day(
        text,
        now,
        Said::None,
        SAID_NONE,
        "misses their owners said in the last day were none, each with why",
    )
}

/// The misses in `text` their owners said in the day before `now` were
/// fixed with no check to name, each with how, shown unjudged as the
/// misses said none are, so how each closed is read before it goes; none
/// when no owner said so in that day.
#[must_use]
pub fn said_fixed(text: &str, now: i64) -> Option<Measure> {
    said_in_day(
        text,
        now,
        Said::Fixed,
        SAID_FIXED,
        "misses their owners said in the last day were fixed with no check, each with how",
    )
}

/// The misses in `text` whose owners said `said` of them in the day
/// before `now`, each line its words, owner and what they said, as the
/// measure `key` that `says` so.
fn said_in_day(text: &str, now: i64, said: Said, key: &str, says: &str) -> Option<Measure> {
    let since_ms = (now - DAY) * 1000;
    let (field, at) = said.fields();
    let lines: Vec<(String, String)> = lines(text)
        .filter(|miss| match said {
            Said::None => no_miss(miss),
            Said::Fixed => fixed_unchecked(miss),
        })
        .filter(|miss| miss[at].as_i64().is_some_and(|at| at > since_ms))
        .map(|miss| {
            let owner = first_owner(miss["owner"].as_str().unwrap_or_default());
            let words = miss[field].as_str().unwrap_or_default().trim();
            (format!("{} · {owner}: {words}", named_as(&miss)), owner)
        })
        .collect();
    let owner = lines.first()?.1.clone();
    Some(Measure {
        key: key.to_owned(),
        class: Class::Cells,
        says: says.to_owned(),
        now: count(lines.len()),
        target: None,
        owner,
        behind: lines.into_iter().map(|(line, _)| line).collect(),
    })
}

/// The misses ledger under the state folder, as the orchestrator keeps
/// it. Named here alone, so each reader takes its name from this module.
pub const MISSES: &str = "mission/misses.jsonl";

/// Reads the misses ledger at `path`, with which of the misses open last
/// hour, `was_open` as the card listed them, it no longer holds: a miss
/// closes on its check and never leaves the ledger, so one gone was cut or
/// renamed, and the hour can't say whether it was fixed. None when it
/// can't be read at all, or is missing, empty or torn while misses were
/// open; one not yet written holds none. Why is said on stderr.
pub fn ledger(path: &Path, was_open: &[String]) -> (String, Option<Vec<String>>) {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            eprintln!("cadence: couldn't read {}: {e}", path.display());
            return (String::new(), None);
        }
    };
    // One missing, emptied or torn under open misses is caught mid-write
    // or broken, not cut: it names none gone, so the hour carries them all.
    let torn = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .any(|line| serde_json::from_str::<Value>(line).is_err());
    if !was_open.is_empty() && (torn || text.trim().is_empty()) {
        eprintln!(
            "cadence: {} is missing, empty or torn under open misses",
            path.display()
        );
        return (text, None);
    }
    let held: BTreeSet<String> = lines(&text)
        .map(|miss| named_as(&miss).to_owned())
        .collect();
    let gone: Vec<String> = was_open
        .iter()
        .filter(|open| {
            let what = open
                .rsplit_once(" · ")
                .map_or(open.as_str(), |(what, _)| what);
            !held.contains(what)
        })
        .cloned()
        .collect();
    if !gone.is_empty() {
        eprintln!(
            "cadence: {} no longer holds {} of last hour's open misses",
            path.display(),
            gone.len()
        );
    }
    (text, Some(gone))
}

#[cfg(test)]
fn misses(
    text: &str,
    repos: &Checkouts,
    merged: &BTreeSet<Named>,
    unread: &BTreeSet<String>,
) -> Measure {
    let judged = Judged {
        merged,
        unread,
        unrun: &BTreeMap::new(),
        here: "here",
    };
    open_misses(text, repos, &judged)
}

/// What the hour knows of the misses' checks: which `merged`, the
/// repositories whose main went `unread`, which merged but don't run here
/// yet with why (`unrun`), and the machine it runs on, `here`.
#[derive(Clone, Copy)]
struct Judged<'a> {
    merged: &'a BTreeSet<Named>,
    unread: &'a BTreeSet<String>,
    unrun: &'a BTreeMap<Named, &'static str>,
    here: &'a str,
}

/// The misses Joel found himself, from the orchestrator's `misses.jsonl`:
/// one stays open until its owner names the check that would have caught
/// it and that check has merged, as `merged` holds them, and runs here, as
/// `unrun` says of those that don't yet, with why. A check naming no
/// change cadence can see merge, such as a memory, leaves it open, since
/// its words alone would tell Joel it's fixed before it is. One whose check
/// is in an `unread` main says so, since the hour, not its owner, is then
/// what keeps it open: at 12:10 on 15 November the card asked the
/// orchestrator to steer a miss whose check had merged in a main stock git
/// couldn't open. A miss whose line names another `machine` than this one
/// stays open until the line says when its check `runs` there, since the
/// hour sees only this machine: at 22:10 on 19 November it told Joel his
/// Mac's log-out miss fixed on harness #1860 installed here.
fn open_misses(text: &str, repos: &Checkouts, judged: &Judged<'_>) -> Measure {
    let Judged {
        merged,
        unread,
        unrun,
        here,
    } = *judged;
    let changes = |miss: &Value| {
        miss["check"]
            .as_str()
            .map(|check| named(check, repos))
            .unwrap_or_default()
    };
    // A pain the hearer closed was closed by a commit it found in the core
    // this machine switched to, so its fix runs here, whatever change its
    // check names.
    let open: Vec<(String, String, String)> = lines(text)
        .filter(|miss| !left_unfixed(miss) && !closed(miss))
        .filter_map(|miss| {
            let changes = changes(&miss);
            let elsewhere = miss["machine"].as_str().filter(|machine| {
                !machine.eq_ignore_ascii_case(here) && miss["runs"].as_str().is_none()
            });
            let ran = |change: &Named| merged.contains(change) && !unrun.contains_key(change);
            if !changes.is_empty() && changes.iter().all(ran) && elsewhere.is_none() {
                return None;
            }
            let what = named_as(&miss).to_owned();
            let owner = first_owner(miss["owner"].as_str().unwrap_or_default());
            // A check merged but not yet running is held, as a measure holds
            // one, so its owner isn't asked again which check would catch it.
            // A part seen unmerged is still its owner's to land, so nothing
            // holds the line, and an unread main holds only what it hides.
            let owed = changes
                .iter()
                .any(|change| !merged.contains(change) && !unread.contains(&change.repo));
            let note = changes
                .iter()
                .filter(|_| !owed)
                .find(|change| !merged.contains(*change))
                .map(|change| {
                    format!(
                        ", though cadence couldn't read {}'s main to see its check",
                        change.repo
                    )
                })
                .or_else(|| {
                    // Every part merged here. What its owner can mend speaks
                    // first, then what an hour can, and a lasting reason only
                    // when nothing else waits, or one would hide another.
                    let lasts = |why: &str| LASTING.iter().any(|it| why.starts_with(it));
                    let waiting = || {
                        changes
                            .iter()
                            .filter(|_| !owed)
                            .filter_map(|change| Some((change, *unrun.get(change)?)))
                    };
                    let (change, why) = waiting()
                        .find(|&(_, why)| !why.starts_with(UNSEEN))
                        .or_else(|| waiting().find(|&(_, why)| !lasts(why)))
                        .or_else(|| waiting().next())?;
                    Some(format!(
                        "{HELD}{} #{}{UNRUN}{why}",
                        change.repo, change.number
                    ))
                })
                .or_else(|| {
                    let machine = elsewhere.filter(|_| !owed)?;
                    let change = changes.iter().find(|c| ran(c))?;
                    Some(format!(
                        "{HELD}{} #{}{UNRUN}its miss was on {machine}, and no one has said \
                         it runs there",
                        change.repo, change.number
                    ))
                })
                .unwrap_or_default();
            Some((what, owner, note))
        })
        .collect();
    // A line half-written as the hour reads, or broken, would drop its miss
    // from the open list and tell Joel it's fixed, so the hour judges none.
    let whole = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .all(|line| serde_json::from_str::<Value>(line).is_ok());
    let mut says =
        "misses Joel found himself, with no check yet running here to catch the next".to_owned();
    if !whole {
        says.push_str(UNREAD);
    }
    Measure {
        key: "misses".to_owned(),
        class: Class::Miss,
        says,
        now: count(open.len()),
        target: whole.then_some(0.0),
        // The oldest open miss's owner moves it first.
        owner: open.first().map(|(_, o, _)| o.clone()).unwrap_or_default(),
        behind: open
            .iter()
            .map(|(what, owner, note)| format!("{what} · {owner}{note}"))
            .collect(),
    }
}

/// What a line the pain listener wrote says heard it.
const PAIN_POINTS: &str = "pain-points";

/// What the misses measure says after its words when the ledger wasn't
/// read whole, and so judges nothing.
pub const UNREAD: &str = " (misses.jsonl wasn't read whole)";

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "2026-11-14T17:34:00-05:00";
    const AT_SECONDS: i64 = 1_794_695_640;

    pub(super) fn change(repo: &str, number: u64) -> Named {
        Named {
            repo: repo.to_owned(),
            number,
        }
    }

    pub(super) fn repos() -> Checkouts {
        ["core", "harness", "world"]
            .into_iter()
            .map(|name| (name.to_owned(), PathBuf::from(format!("/{name}"))))
            .collect()
    }

    /// Joel's zone in November, fixed so a test reads the same anywhere.
    fn eastern() -> TimeZone {
        TimeZone::fixed(jiff::tz::offset(-5))
    }

    #[test]
    fn each_miss_is_said_in_joels_own_words_and_when() {
        let text = [
            miss("core #1"),
            serde_json::json!({"at": "2026-11-03T14:05:00Z",
                "words": "the dock lost my screens"})
            .to_string(),
            serde_json::json!({"at": "this morning", "what": "the bar",
                "words": "it said \"done\"\n  and hung"})
            .to_string(),
            serde_json::json!({"at": AT, "what": "no words kept"}).to_string(),
            serde_json::json!({"at": AT, "what": "the cat waits", "words": "later"}).to_string(),
        ]
        .join("\n");
        assert_eq!(
            said(&text, &eastern()),
            BTreeMap::from([
                (
                    "the cat waits".to_owned(),
                    "what you ran into on 14 Nov at 17:34, \"w\"".to_owned()
                ),
                (
                    "the dock lost my screens".to_owned(),
                    "what you ran into on 3 Nov at 09:05, \"the dock lost my screens\"".to_owned()
                ),
                (
                    "the bar".to_owned(),
                    "what you ran into, \"it said 'done' and hung\"".to_owned()
                ),
            ]),
            "a miss wasn't said by Joel's own words, on one line, and when in his zone, \
             or one without his words was, or a later one named alike took the words"
        );
    }

    #[test]
    fn a_miss_is_said_by_the_name_the_measure_gives_it() {
        let text = [
            miss("core #1"),
            serde_json::json!({"at": AT, "words": "only words", "owner": "KNURBN"}).to_string(),
        ]
        .join("\n");
        let open = misses(&text, &repos(), &BTreeSet::new(), &BTreeSet::new());
        let said = said(&text, &eastern());
        for line in &open.behind {
            let (name, _) = line.rsplit_once(" · ").unwrap_or((line, ""));
            assert!(
                said.contains_key(name),
                "the card names a miss {name:?} that has no words of Joel's: {said:?}"
            );
        }
    }

    pub(super) fn miss(check: &str) -> String {
        serde_json::json!({"at": AT, "words": "w", "what": "the cat waits", "owner": "XY9H5C",
            "check": check})
        .to_string()
    }

    #[test]
    fn a_pain_the_listener_closed_or_its_owner_said_none_is_no_open_miss() {
        let text = [
            serde_json::json!({"at": AT, "words": "still open", "owner": "ABC123",
                "pain": "s/e1", "heard_by": "pain-points"}),
            serde_json::json!({"at": AT, "words": "carried on", "owner": "ABC123",
                "pain": "s/e2", "heard_by": "pain-points", "carried": true}),
            serde_json::json!({"at": AT, "words": "closed here", "owner": "ABC123",
                "pain": "s/e3", "heard_by": "pain-points", "check": "landed it",
                "closed_by": "255494bb414c"}),
            serde_json::json!({"at": AT, "words": "said closed", "owner": "KNURBN",
                "closed_by": "255494bb414c"}),
            serde_json::json!({"at": AT, "words": "said none", "owner": "IKQ63G",
                "pain": "s/e4", "heard_by": "pain-points", "none": "he was reassuring",
                "none_at_ms": 1}),
            serde_json::json!({"at": AT, "words": "said none, no time", "owner": "IKQ63G",
                "none": "he was reassuring"}),
        ]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        let open = misses(&text, &repos(), &BTreeSet::new(), &BTreeSet::new());
        let named: Vec<&str> = open
            .behind
            .iter()
            .filter_map(|line| line.rsplit_once(" · "))
            .map(|(what, _)| what)
            .collect();
        assert_eq!(
            named,
            [
                "still open",
                "carried on",
                "said closed",
                "said none, no time"
            ],
            "a pain once carried into the asks list, which nothing reads now, left the \
             open misses, or one closed by a commit running here stayed, or another \
             writer's closed_by closed a miss, or one its owner said was none stayed, or \
             one said none with no time it was said closed"
        );
    }

    #[test]
    fn a_miss_said_none_shows_why_for_a_day_and_is_never_told_fixed() {
        let now = 1_795_600_000;
        let text = [
            serde_json::json!({"at": AT, "words": "it's fine", "owner": "IKQ63G (WCJQSG)",
                "none": "he was reassuring", "none_at_ms": (now - 60) * 1000}),
            serde_json::json!({"at": AT, "words": "long ago", "owner": "XY9H5C",
                "none": "no pain", "none_at_ms": (now - DAY - 1) * 1000}),
            serde_json::json!({"at": AT, "words": "still open", "owner": "ABC123"}),
            serde_json::json!({"at": AT, "words": "it's fine", "owner": "ABC123"}),
        ]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        let shown = said_none(&text, now).expect("one said in the day");
        assert_eq!(
            (shown.behind, shown.target, shown.owner, shown.class),
            (
                vec!["it's fine · IKQ63G: he was reassuring".to_owned()],
                None,
                "IKQ63G".to_owned(),
                Class::Cells
            ),
            "a miss said none in the day wasn't shown with why, unjudged, beside the cells \
             rather than the misses it would leave unjudged, or an older one was"
        );
        assert!(
            said_none(&text, now + DAY).is_none(),
            "a day on, a miss said none still showed"
        );
        let mut open = vec![
            "it's fine · IKQ63G".to_owned(),
            "it's fine · ABC123".to_owned(),
            "still open · ABC123".to_owned(),
        ];
        forget_unfixed(&text, &mut open);
        assert_eq!(
            open,
            ["it's fine · ABC123", "still open · ABC123"],
            "a miss said none was kept open, so it would be told fixed, or another owner's \
             still open in the same words was forgotten"
        );
    }

    #[test]
    fn a_miss_said_fixed_with_no_check_shows_how_for_a_day_and_is_never_told_caught() {
        let now = 1_795_600_000;
        let text = [
            serde_json::json!({"at": AT, "words": "asked what isn't his", "owner": "IKQ63G",
                "fixed": "asks go through a look with choices", "fixed_at_ms": (now - 60) * 1000}),
            serde_json::json!({"at": AT, "words": "long ago", "owner": "XY9H5C",
                "fixed": "a page says so", "fixed_at_ms": (now - DAY - 1) * 1000}),
            serde_json::json!({"at": AT, "words": "said, no time", "owner": "ABC123",
                "fixed": "a page says so"}),
            serde_json::json!({"at": AT, "words": "said blank", "owner": "ABC123",
                "fixed": "  ", "fixed_at_ms": (now - 60) * 1000}),
            serde_json::json!({"at": AT, "words": "owes its fix", "owner": "ABC123",
                "fixed": "x", "fixed_at_ms": (now - 60) * 1000, "check": "core #1"}),
            serde_json::json!({"at": AT, "words": "its check ran", "owner": "ABC123",
                "fixed": "x", "fixed_at_ms": (now - 60) * 1000, "check": "core #2",
                "heard_by": PAIN_POINTS, "closed_by": "abc"}),
            serde_json::json!({"at": AT, "words": "still open", "owner": "ABC123"}),
        ]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        let shown = said_fixed(&text, now).expect("one said in the day");
        assert_eq!(
            (shown.key.as_str(), shown.behind, shown.target, shown.class),
            (
                SAID_FIXED,
                vec![
                    "asked what isn't his · IKQ63G: asks go through a look with choices".to_owned()
                ],
                None,
                Class::Cells
            ),
            "a miss said fixed in the day wasn't shown with how, unjudged, or an older, \
             untimed or blank one was"
        );
        assert!(
            said_fixed(&text, now + DAY).is_none(),
            "a day on, a miss said fixed still showed"
        );
        assert!(
            said_none(&text, now).is_none(),
            "a miss said fixed was shown as said none"
        );
        let mut open = vec![
            "asked what isn't his · IKQ63G".to_owned(),
            "said, no time · ABC123".to_owned(),
            "said blank · ABC123".to_owned(),
            "owes its fix · ABC123".to_owned(),
            "its check ran · ABC123".to_owned(),
            "still open · ABC123".to_owned(),
        ];
        forget_unfixed(&text, &mut open);
        assert_eq!(
            open,
            [
                "said, no time · ABC123",
                "said blank · ABC123",
                "owes its fix · ABC123",
                "its check ran · ABC123",
                "still open · ABC123"
            ],
            "a miss said fixed with no check was kept open, so the card would tell a check \
             catches it, or one untimed, blank or judged by its check, run or not, left"
        );
        let open = misses(&text, &Checkouts::new(), &BTreeSet::new(), &BTreeSet::new());
        assert!(
            !open
                .behind
                .iter()
                .any(|line| line.starts_with("asked what isn't his")),
            "a miss said fixed stayed among the open misses: {:?}",
            open.behind
        );
    }

    #[test]
    fn a_miss_that_left_unfixed_is_forgotten_by_its_words_and_owner_alone() {
        let none = |words: &str, owner: &str| {
            serde_json::json!({"at": AT, "words": words, "owner": owner, "none": "x",
                "none_at_ms": 1})
        };
        let text = [
            // Said none by a new owner since the card listed it under WCJQSG.
            none("process path stuck", "FCKPWX"),
            serde_json::json!({"at": AT, "words": "process path stuck", "owner": "ABC123"}),
            // Said none with no owner, or by an owner whose name begins
            // another's.
            none("no owner", ""),
            serde_json::json!({"at": AT, "words": "no owner", "owner": "ABC123",
                "check": "core #1"}),
            none("fixed", "ABC"),
            serde_json::json!({"at": AT, "words": "fixed", "owner": "ABC123",
                "check": "core #1"}),
            none("held", "XYZ"),
            serde_json::json!({"at": AT, "words": "held", "owner": "ABC123"}),
            // Once carried into the asks list, or said none with no time.
            serde_json::json!({"at": AT, "words": "kept", "owner": "ABC123",
                "carried": true}),
            serde_json::json!({"at": AT, "words": "said", "owner": "ABC123",
                "none": "x"}),
        ]
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
        let stays = [
            "process path stuck · ABC123",
            "no owner · ABC123",
            "fixed · ABC123",
            "held · ABC123, though its check core #1 merged, but",
            "kept · ABC123",
            "said · ABC123",
        ];
        let mut open = vec!["process path stuck · WCJQSG".to_owned()];
        open.extend(stays.map(str::to_owned));
        forget_unfixed(&text, &mut open);
        assert_eq!(
            open, stays,
            "a miss that left unfixed was kept open, so it would be told fixed, or another \
             owner's in the same words was forgotten, or one once carried into the asks \
             list, or said none with no time, was"
        );
    }

    #[test]
    fn a_miss_stays_open_until_a_check_is_named_for_it() {
        let text = concat!(
            r#"{"words":"w","what":"the map had no network","owner":"KNURBN (VKCF3Z)","check":null}"#,
            "\n",
            r#"{"words":"w","what":"History paused","owner":"RCTRF8","check":"core#4500"}"#,
            "\n",
        );
        let merged = BTreeSet::from([change("core", 4500)]);
        let m = misses(text, &repos(), &merged, &BTreeSet::new());
        assert!((m.now - 1.0).abs() < 0.5, "one open, got {}", m.now);
        assert_eq!(m.owner, "KNURBN", "its first owner moves it");
        assert_eq!(
            m.behind,
            ["the map had no network · KNURBN"],
            "it says what it was"
        );
    }

    /// At 21:10 on 19 November the card told Joel his 19:05 miss was fixed on
    /// core #5800's merge, which neither the last switch nor the pi hosts
    /// carried yet.
    #[test]
    fn a_merged_check_this_machine_doesnt_run_keeps_its_miss_open() {
        let text = format!(
            "{}\n{}\n",
            miss("core #5800's red case"),
            miss_of("core #4500")
        );
        let merged = BTreeSet::from([change("core", 5800), change("core", 4500)]);
        let unrun = BTreeMap::from([(change("core", 5800), "the pi hosts don't load it yet")]);
        let judged = Judged {
            merged: &merged,
            unread: &BTreeSet::new(),
            unrun: &unrun,
            here: "here",
        };
        let m = open_misses(&text, &repos(), &judged);
        assert!(
            (m.now - 1.0).abs() < 0.5,
            "the unrun one open, got {}",
            m.now
        );
        assert_eq!(
            m.behind,
            [format!(
                "the cat waits · XY9H5C{HELD}core #5800{UNRUN}the pi hosts don't load it yet"
            )],
            "it says its check merged and why it doesn't run yet"
        );
        assert_eq!(
            wanted_merged(&text, &repos(), &merged),
            merged,
            "a merged check wasn't asked whether it runs"
        );
        assert!(
            wanted_merged(&text, &repos(), &BTreeSet::new()).is_empty(),
            "a check not merged was asked whether it runs"
        );
    }

    fn miss_of(check: &str) -> String {
        serde_json::json!({"at": AT, "words": "x", "what": "the dock", "owner": "Y2YBTS",
            "check": check})
        .to_string()
    }

    /// At 22:10 on 19 November the card told Joel his Mac's log-out miss was
    /// fixed on harness #1860, installed here but not on the Mac.
    #[test]
    fn a_miss_on_another_machine_stays_open_until_its_check_runs_there() {
        let on = |machine: &str, runs: Option<&str>| {
            let mut miss: Value = serde_json::from_str(&miss("harness #1860")).expect("a miss");
            miss["machine"] = machine.into();
            if let Some(runs) = runs {
                miss["runs"] = runs.into();
            }
            format!("{miss}\n")
        };
        let merged = BTreeSet::from([change("harness", 1860)]);
        let judged = Judged {
            merged: &merged,
            unread: &BTreeSet::new(),
            unrun: &BTreeMap::new(),
            here: "here",
        };
        let m = open_misses(&on("yonder", None), &repos(), &judged);
        assert_eq!(
            m.behind,
            [format!(
                "the cat waits · XY9H5C{HELD}harness #1860{UNRUN}its miss was on yonder, and \
                 no one has said it runs there"
            )],
            "a miss on another machine closed on its check running here"
        );
        let runs = on("yonder", Some("2026-11-19T23:00:00-05:00"));
        assert!(
            open_misses(&runs, &repos(), &judged).behind.is_empty(),
            "a miss whose check the ledger says runs there stayed open"
        );
        assert!(
            open_misses(&on("Here", None), &repos(), &judged)
                .behind
                .is_empty(),
            "a miss on this machine waited on the ledger"
        );
    }

    #[test]
    fn a_miss_whose_check_has_not_merged_stays_open() {
        let two = format!(
            "{}\n{}\n",
            miss("core #4568 (the deleted-row check; merge ~07:30)"),
            miss("rule memory #5331, plus harness #1592 (mesh gate), merge ~06:00")
        );
        assert_eq!(
            named_in(&two, &repos()),
            [
                (change("core", 4568), AT_SECONDS),
                (change("harness", 1592), AT_SECONDS)
            ],
            "a check's changes in the repositories cadence reads weren't each found"
        );
        let open = misses(&two, &repos(), &BTreeSet::new(), &BTreeSet::new());
        assert_eq!(
            open.behind,
            ["the cat waits · XY9H5C", "the cat waits · XY9H5C"],
            "a miss closed on a check named but not merged"
        );
        let one = misses(
            &two,
            &repos(),
            &BTreeSet::from([change("harness", 1592)]),
            &BTreeSet::new(),
        );
        assert!(
            (one.now - 1.0).abs() < 0.5,
            "a merged check didn't close its miss, or an unmerged one did: {}",
            one.now
        );
    }

    #[test]
    fn a_check_in_a_checkout_the_machine_names_closes_once_it_merges() {
        let world = miss("a-backup-that-works-again-says-so (World #2450001, live switch949)");
        assert_eq!(
            named_in(&world, &repos()),
            [(change("world", 2_450_001), AT_SECONDS)],
            "a checkout's name, as the check capitalises it, wasn't read"
        );
        let mut unread = repos();
        unread.remove("world");
        let merged = BTreeSet::from([change("world", 2_450_001)]);
        assert!(
            (misses(&world, &unread, &merged, &BTreeSet::new()).now - 1.0).abs() < 0.5,
            "a check in a repository cadence can't read closed its miss"
        );
        assert!(
            misses(&world, &repos(), &merged, &BTreeSet::new()).now < 0.5,
            "a merged check in a named checkout didn't close its miss"
        );
    }

    #[test]
    fn a_miss_whose_main_went_unread_says_so_rather_than_wait_on_its_owner() {
        let world = miss("a-backup-that-works-again-says-so (World #2450001, live switch949)");
        let open = misses(
            &world,
            &repos(),
            &BTreeSet::new(),
            &BTreeSet::from(["world".to_owned()]),
        );
        assert_eq!(
            open.behind,
            ["the cat waits · XY9H5C, though cadence couldn't read world's main to see its check"],
            "an open miss blamed its owner for a main the hour itself couldn't read"
        );
    }

    /// The harness's own repository numbered its changes apart from
    /// core's, so once its mirror is core's a number there is core's
    /// change, which neither merges a harness change nor says when.
    #[test]
    fn a_harness_change_isnt_read_by_its_number_in_cores_mirror() {
        use crate::axes::landings::mirror::tests::merged as history;
        let root = tempfile::tempdir().expect("a scratch folder");
        let (own, _) = history(root.path(), "own", &[("a", "")], &[&["b"]]);
        let (core, _) = history(root.path(), "core", &[("harness/a", "")], &[&["b"]]);
        let wanted = [(change("harness", 1), jiff::Timestamp::now().as_second())];
        let said = [("harness #1".to_owned(), wanted[0].1 - DAY)];
        let known = BTreeSet::from([change("harness", 1)]);
        let at = |mirror: &Path| Checkouts::from([("harness".to_owned(), mirror.to_owned())]);
        // Each mirror is another machine's, so each main is kept apart.
        let keeps = |machine: &str| root.path().join(machine);
        let none = BTreeSet::new();
        assert_eq!(
            merged(&wanted, &at(&own), &none, &keeps("its-own")),
            (known.clone(), BTreeSet::new()),
            "a change merged in the harness's own repository wasn't found there"
        );
        assert_eq!(
            merged(&wanted, &at(&core), &none, &keeps("in-core")),
            (BTreeSet::new(), BTreeSet::new()),
            "a harness change was found merged by core's change of its number"
        );
        let nowhere = root.path().join("nowhere");
        assert_eq!(
            merged(&wanted, &at(&nowhere), &none, &keeps("unread")),
            (BTreeSet::new(), BTreeSet::from(["harness".to_owned()])),
            "a mirror git couldn't read wasn't said unread"
        );
        assert_eq!(
            merged_at(&said, &at(&nowhere), &known, &keeps("unread")).1,
            BTreeSet::from(["harness".to_owned()]),
            "when a harness change merged was read from a mirror git couldn't say the owner of"
        );
        let (found, unlogged) = merged_at(&said, &at(&own), &known, &keeps("its-own"));
        assert!(
            found.contains_key(&change("harness", 1)) && unlogged.is_empty(),
            "when a harness change merged wasn't read from its own repository"
        );
        assert_eq!(
            merged_at(&said, &at(&core), &known, &keeps("in-core")),
            (BTreeMap::new(), BTreeSet::from(["harness".to_owned()])),
            "when a harness change merged was read from core's change of its number, or its \
             replies weren't left unjudged"
        );
    }

    /// A line half-written as the hour reads, or broken, would drop its
    /// miss from the open list and tell Joel it's fixed.
    #[test]
    fn a_ledger_line_that_doesnt_parse_leaves_the_misses_unjudged() {
        let text = format!("{}\n{{\"what\": \"half writ", miss("core #9"));
        let m = misses(&text, &repos(), &BTreeSet::new(), &BTreeSet::new());
        assert!(
            m.target.is_none() && m.says.contains("wasn't read whole"),
            "a ledger with a broken line was judged: {m:?}"
        );
        let spaced = format!("{}\n\n  \n", miss("core #9"));
        let m = misses(&spaced, &repos(), &BTreeSet::new(), &BTreeSet::new());
        assert!(
            m.target.is_some(),
            "a ledger with blank lines was read as torn: {m:?}"
        );
    }

    /// A ledger that can't be read, is missing, reads empty or has a torn
    /// line while last hour had misses open says nothing of which are
    /// gone, so the hour carries them all: misses never leave it, they close
    /// on their checks, and one dropped would never be told fixed.
    #[test]
    fn a_ledger_missing_emptied_or_torn_names_no_miss_gone() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let open = ["the cat waits · XY9H5C".to_owned()];
        let file = root.path().join("misses.jsonl");
        assert_eq!(
            ledger(&file, &open).1,
            None,
            "a missing ledger named misses gone"
        );
        std::fs::write(&file, "\n").expect("the ledger written");
        assert_eq!(
            ledger(&file, &open).1,
            None,
            "an emptied ledger named misses gone"
        );
        let torn = format!("{}\n{{\"what\": \"the cat wa", miss("core #9"));
        std::fs::write(&file, torn).expect("the ledger written");
        assert_eq!(
            ledger(&file, &open).1,
            None,
            "a torn ledger named misses gone"
        );
    }

    /// A ledger that can't be read, or reads empty while last hour had
    /// misses open, isn't read whole.
    #[test]
    fn a_ledger_unread_or_gone_empty_under_open_misses_is_not_read_whole() {
        let root = tempfile::tempdir().expect("a scratch folder");
        let open = ["the cat waits · XY9H5C".to_owned()];
        let file = root.path().join("misses.jsonl");
        let whole = |path: &Path, was_open: &[String]| {
            ledger(path, was_open).1.is_some_and(|gone| gone.is_empty())
        };
        assert_eq!(
            ledger(root.path(), &open).1,
            None,
            "a folder read as a ledger"
        );
        let cases = [
            (
                file.clone(),
                &open[..],
                false,
                "a missing ledger under open misses",
            ),
            (file.clone(), &[][..], true, "a ledger not yet written"),
        ];
        for (path, was_open, read_whole, what) in cases {
            assert_eq!(
                whole(&path, was_open),
                read_whole,
                "{what} read whole: {}",
                !read_whole
            );
        }
        std::fs::write(&file, "\n").expect("the ledger written");
        assert!(
            !whole(&file, &open),
            "a ledger gone empty under open misses was read whole"
        );
        assert!(
            whole(&file, &[]),
            "an empty ledger with nothing open wasn't read whole"
        );
        let other = r#"{"words":"w","what":"the map drew cells alone","owner":"WCJQSG"}"#;
        std::fs::write(&file, other).expect("the ledger written");
        assert_eq!(
            ledger(&file, &open).1,
            Some(open.to_vec()),
            "a ledger cut of a miss open last hour didn't name it gone"
        );
        // Only the miss's whole words hold it, not words it starts with.
        let longer = ["the cat waits · XY9H5C · KNURBN".to_owned()];
        std::fs::write(&file, miss("core #9")).expect("the ledger written");
        assert!(
            !whole(&file, &longer),
            "a miss whose words only begin another's was read as held"
        );
        assert_eq!(
            ledger(&file, &open),
            (miss("core #9"), Some(Vec::new())),
            "a whole ledger wasn't read as it is"
        );
    }

    #[test]
    fn a_main_says_what_merged_in_either_form_and_a_revert_its_own() {
        let subjects = "Merge pull request #4602 from Jitsusama/jitsusama/stacked\n\
                        Take Back the Quest Backup's Failure Notice (#2450001)\n\
                        Revert \"Make a Folder\" (#2450100) (#2450236)\n\
                        fix: the cat waits on #12\n";
        assert_eq!(
            merged_numbers(subjects),
            BTreeSet::from([4602, 2_450_001, 2_450_236]),
            "a merge's number was missed, or a mention or an undone one taken"
        );
    }

    #[test]
    fn a_main_is_read_from_before_its_oldest_miss_not_yet_known_merged() {
        let wanted = [
            (change("world", 1), AT_SECONDS - 100),
            (change("world", 2), AT_SECONDS),
            (change("core", 3), AT_SECONDS - 50),
        ];
        let known = BTreeSet::from([change("world", 1)]);
        assert_eq!(
            walks(&wanted, &known),
            BTreeMap::from([
                ("core".to_owned(), AT_SECONDS - 50 - BEFORE),
                ("world".to_owned(), AT_SECONDS - BEFORE),
            ]),
            "a walk went further back than its oldest unknown change, or read a known one"
        );
        assert!(
            walks(&wanted[..1], &known).is_empty(),
            "a main whose every change is known merged was read again"
        );
    }

    /// Commits `subject` to `repo`'s main as made at `at`, in seconds,
    /// apart from the account's config, so it neither signs nor asks who.
    pub(super) fn commit_at(repo: &Path, subject: &str, at: i64) {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["commit", "-q", "--allow-empty", "-m", subject])
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "here")
            .env("GIT_AUTHOR_EMAIL", "here@example.org")
            .env("GIT_COMMITTER_NAME", "here")
            .env("GIT_COMMITTER_EMAIL", "here@example.org")
            .env("GIT_AUTHOR_DATE", format!("@{at} +0000"))
            .env("GIT_COMMITTER_DATE", format!("@{at} +0000"))
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git commit {subject:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// A change merged before its line was filed can't have fixed it, even
    /// one merged within the days a miss's main is read back over, so only
    /// one merged since counts as the line's fix.
    #[test]
    fn a_reply_s_change_counts_only_if_it_merged_after_its_line_was_filed() {
        let filed = 1_800_000_000;
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let root = scratch.path();
        let repo = root.join("elsewhere");
        std::fs::create_dir_all(&repo).expect("a scratch history");
        let init = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["init", "-q", "-b", "main"])
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .expect("git runs");
        assert!(init.success(), "the scratch history wasn't made");
        commit_at(&repo, "the root", filed - 2 * BEFORE);
        commit_at(&repo, "fix(x): before (#100)", filed - DAY);
        commit_at(&repo, "fix(x): after (#200)", filed + DAY);
        let said = [
            ("elsewhere #100".to_owned(), filed),
            ("elsewhere #200".to_owned(), filed),
        ];
        let checkouts = [format!("elsewhere={}", repo.display())];
        let live = live(&said, root, &checkouts, "").expect("the changes judged");
        assert_eq!(
            live,
            Lives {
                judged: BTreeMap::from([
                    (("elsewhere #100".to_owned(), filed), Live::No),
                    (("elsewhere #200".to_owned(), filed), Live::Runs),
                ]),
                merged_at_least: BTreeSet::new(),
            },
            "a change merged before its line was filed counted as its fix, \
             or one merged since didn't"
        );
    }

    /// A change in a main that doesn't read this hour can't be judged, so
    /// it's left as it stood rather than judged not merged, which would
    /// start its line's clock towards unnamed for the hour's fault. A
    /// reply naming beside it a change seen running is judged by that one,
    /// and one naming a change seen merged is merged at least.
    #[test]
    fn a_reply_s_change_in_an_unread_main_is_left_unjudged() {
        let filed = 1_800_000_000;
        let scratch = tempfile::tempdir().expect("a scratch folder");
        let root = scratch.path();
        let repo = root.join("elsewhere");
        std::fs::create_dir_all(&repo).expect("a scratch history");
        let init = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["init", "-q", "-b", "main"])
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .status()
            .expect("git runs");
        assert!(init.success(), "the scratch history wasn't made");
        commit_at(&repo, "the root", filed - 2 * BEFORE);
        commit_at(&repo, "fix(x): after (#200)", filed + DAY);
        let said = [
            ("gone #100".to_owned(), filed),
            ("elsewhere #200, after gone #100".to_owned(), filed),
            ("elsewhere #300, after gone #100".to_owned(), filed),
            ("core #200, after gone #100".to_owned(), filed),
        ];
        // The same history as core, whose changes wait on a switch the
        // empty journal never ran.
        let checkouts = [
            format!("gone={}", root.join("gone").display()),
            format!("elsewhere={}", repo.display()),
            format!("core={}", repo.display()),
        ];
        let live = live(&said, root, &checkouts, "").expect("the changes judged");
        assert_eq!(
            live,
            Lives {
                judged: BTreeMap::from([(
                    ("elsewhere #200, after gone #100".to_owned(), filed),
                    Live::Runs
                )]),
                merged_at_least: BTreeSet::from([("core #200, after gone #100".to_owned(), filed)]),
            },
            "a change in a main that didn't read was judged, or held back one seen running \
             or merged"
        );
    }
}
