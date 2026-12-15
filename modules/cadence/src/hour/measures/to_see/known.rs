//! What the machine knows of the day's landings beyond their notes, read
//! for their pieces (`pieces`): the files each change's merge moved, from
//! core's mirror as cadence's tick last fetched it; the looks Joel
//! opened, from the harness's folder of them; and when each change
//! reached his machine, from the two journals `axes/landings/reach.rs`
//! reads, asked only of a session with a look he opened in the days
//! read. Nothing is fetched. A source that doesn't read says so in the
//! hour's journal and leaves what it would have told unknown, so each
//! landing is a piece of its own and none is seen: the count as it was
//! before pieces were told, never a lower one.
//!
//! Only core's merges are read. A change of another repository is a
//! piece of its own, seen by its landing's words alone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;

use super::pieces::{Known, Opened};
use super::{Landing, READ, the_same};
use crate::axes::landings::reach::Reach;
use crate::hour::measures::misses::merged_numbers;
use crate::{command, looks};

/// How far before the notes read core's merges are read, in seconds: a
/// note is sent as its change merges, by a clock that may run a little
/// apart from the one that stamped the merge.
const SLACK: i64 = 3600;

/// How a commit's record opens in the log read. A subject that held it
/// would begin a record of its own, read as a commit only where forty
/// letters of a name and a time follow, and git lets no line of a
/// file's name hold it unquoted.
const RECORD: char = '\u{1}';

/// One merge of core's main: its commit, when it merged, in seconds,
/// and the files it moved.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Merge {
    sha: String,
    at: i64,
    files: BTreeSet<String>,
}

/// Core's main over the days read: its commits, newest first, and each
/// change it merged, by its name as a landing holds it.
#[derive(Debug, Default, PartialEq, Eq)]
struct Main {
    commits: Vec<String>,
    merged: BTreeMap<String, Merge>,
}

/// A main as its `log` says it. The log is each commit's record, opened
/// by [`RECORD`]: its name, when it was made and its subject on a line,
/// then the files it moved, a line each. A change merged twice is its
/// newest merge's.
fn main(log: &str) -> Main {
    let mut main = Main::default();
    for record in log.split(RECORD) {
        let mut lines = record.lines();
        let mut first = lines.next().unwrap_or_default().splitn(3, ' ');
        let (Some(sha), Some(Ok(at))) = (first.next(), first.next().map(str::parse::<i64>)) else {
            continue;
        };
        if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        main.commits.push(sha.to_owned());
        let files: BTreeSet<String> = lines
            .filter(|file| !file.is_empty())
            .map(str::to_owned)
            .collect();
        for number in merged_numbers(first.next().unwrap_or_default()) {
            main.merged
                .entry(the_same(&format!("core#{number}")))
                .or_insert_with(|| Merge {
                    sha: sha.to_owned(),
                    at,
                    files: files.clone(),
                });
        }
    }
    main
}

/// The main in the mirror at `core` over the days the landings are read
/// from, as [`main`] reads it; empty, said why, where git can't say.
/// Git is told how to say it, whatever the account's settings: each
/// file's name as it is, and no line of a signature.
fn main_read(core: &Path, now: i64) -> Main {
    let since = format!("--since=@{}", now - READ - SLACK);
    let log = command(
        "git",
        &[
            "-c",
            "core.quotePath=false",
            "-c",
            "log.showSignature=false",
            "-C",
            &core.to_string_lossy(),
            "log",
            "--first-parent",
            "--diff-merges=first-parent",
            "--no-renames",
            "--name-only",
            &since,
            "--format=%x01%H %ct %s",
            "main",
        ],
    );
    match log {
        Ok(log) => main(&log),
        Err(error) => {
            eprintln!(
                "cadence: core's merges at {} weren't read, so each landing is a piece of its \
                 own this hour: {error}",
                core.display()
            );
            Main::default()
        }
    }
}

/// The looks he opened himself among `texts`, each a look's file as it
/// reads, that one of `sessions` laid, with when he opened each: those
/// opened in the days read to `now`, in seconds, since an older one
/// sees no piece of them, and one dated ahead is no record of his. A
/// look opened by word from away says he read of it, not that he saw
/// the piece on his machine, so it is none; nor is one kept before
/// looks said when, or one whose time doesn't read.
fn opened(texts: &[String], sessions: &BTreeSet<&str>, now: i64) -> Vec<Opened> {
    texts
        .iter()
        .filter_map(|text| {
            let look: Value = serde_json::from_str(text).ok()?;
            let by = look.get("address")?.as_str()?;
            let at: Timestamp = look.get("openedAt")?.as_str()?.parse().ok()?;
            let at = at.as_second();
            let his = look.get("openedBy").and_then(Value::as_str) != Some("word");
            (his && sessions.contains(by) && (now - READ - SLACK..=now).contains(&at)).then(|| {
                Opened {
                    by: by.to_owned(),
                    at,
                }
            })
        })
        .collect()
}

/// When each change of `landings` that gave him nothing reached his
/// machine, of the sessions with a look in `opened`, the only ones it
/// says more of. `reach` reads the machine since a time, in seconds:
/// asked once, from the oldest merge there is to ask of, and not at all
/// where there is none.
fn reached(
    landings: &[Landing],
    main: &Main,
    opened: &[Opened],
    reach: impl FnOnce(i64) -> Reach,
) -> BTreeMap<String, i64> {
    let looked: BTreeSet<&str> = opened.iter().map(|look| look.by.as_str()).collect();
    let asked: Vec<(&str, &Merge)> = landings
        .iter()
        .filter(|one| one.gave.said() && one.gave.words().is_none())
        .filter(|one| looked.contains(one.by.as_str()))
        .filter_map(|one| Some((one.change.as_str(), main.merged.get(&one.change)?)))
        .collect();
    let Some(since) = asked.iter().map(|(_, merge)| merge.at).min() else {
        return BTreeMap::new();
    };
    let reach = reach(since);
    asked
        .iter()
        .filter_map(|(change, merge)| {
            let at = reach.at(&merge.sha, &merge.files)?;
            Some(((*change).to_owned(), at))
        })
        .collect()
}

/// What the machine knows of `landings` at `now`, in seconds: from
/// core's mirror in cadence's `folder`, and the looks under
/// `state_home`.
#[must_use]
pub fn read(folder: &Path, state_home: &Path, now: i64, landings: &[Landing]) -> Known {
    // Only a session with a landing that said nothing can have a run.
    let quiet: BTreeSet<&str> = landings
        .iter()
        .filter(|one| one.gave.said() && one.gave.words().is_none())
        .map(|one| one.by.as_str())
        .collect();
    if quiet.is_empty() {
        return Known::default();
    }
    let main = main_read(&folder.join("core.git"), now);
    let list = state_home.join("pi/agentic-harness.pi/looks");
    let opened = looks::texts(&list).map_or_else(
        || {
            eprintln!(
                "cadence: the looks at {} weren't listed, so no piece is seen by one this hour",
                list.display()
            );
            Vec::new()
        },
        |texts| opened(&texts, &quiet, now),
    );
    let reached = reached(landings, &main, &opened, |since| {
        Reach::read(main.commits.clone(), since)
    });
    Known {
        moved: main
            .merged
            .into_iter()
            .map(|(change, merge)| (change, merge.files))
            .collect(),
        reached,
        opened,
    }
}

#[cfg(test)]
pub(crate) mod tests;
