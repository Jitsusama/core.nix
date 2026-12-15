//! What the machine knows of the day's landings beyond their notes, read
//! for their pieces (`pieces`): the files each change's merge moved, from
//! core's mirror as cadence's tick last fetched it; the looks Joel
//! opened, from the harness's folder of them; and when each change
//! reached his machine, from the updates' journal and his install's
//! moves, read only where a session with a run has a look he opened.
//! Nothing is fetched. A source that doesn't read says so in the hour's
//! journal and leaves what it would have told unknown, so each landing
//! is a piece of its own and none is seen: the count as it was before
//! pieces were told, never a lower one.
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

/// How a merge's record opens in the log read, which no subject or
/// file's name holds.
const RECORD: char = '\u{1}';

/// One merge of core's main: its commit and the files it moved.
type Merge = (String, BTreeSet<String>);

/// Each change a main's `log` says it merged, by its name as a landing
/// holds it, with its merge. The log is each merge's record, opened by
/// [`RECORD`]: its commit and subject on a line, then the files it
/// moved, a line each. A change merged twice is its newest merge's.
fn merged(log: &str) -> BTreeMap<String, Merge> {
    let mut merged = BTreeMap::new();
    for record in log.split(RECORD) {
        let mut lines = record.lines();
        let Some((sha, subject)) = lines.next().and_then(|first| first.split_once(' ')) else {
            continue;
        };
        let files: BTreeSet<String> = lines
            .filter(|file| !file.is_empty())
            .map(str::to_owned)
            .collect();
        for number in merged_numbers(subject) {
            merged
                .entry(the_same(&format!("core#{number}")))
                .or_insert_with(|| (sha.to_owned(), files.clone()));
        }
    }
    merged
}

/// The merges of the main in the mirror at `core` over the days the
/// landings are read from, as [`merged`] reads them; none, said why,
/// where git can't say.
fn merges(core: &Path, now: i64) -> BTreeMap<String, Merge> {
    let since = format!("--since=@{}", now - READ - SLACK);
    let log = command(
        "git",
        &[
            "-C",
            &core.to_string_lossy(),
            "log",
            "--first-parent",
            "--diff-merges=first-parent",
            "--no-renames",
            "--name-only",
            &since,
            "--format=%x01%H %s",
            "main",
        ],
    );
    match log {
        Ok(log) => merged(&log),
        Err(error) => {
            eprintln!(
                "cadence: core's merges at {} weren't read, so each landing is a piece of its \
                 own this hour: {error}",
                core.display()
            );
            BTreeMap::new()
        }
    }
}

/// The looks he opened among `texts`, each a look's file as it reads,
/// that one of `sessions` laid, with when he opened each. A look kept
/// before looks said when, or one whose time doesn't read, is none.
fn opened(texts: &[String], sessions: &BTreeSet<&str>) -> Vec<Opened> {
    texts
        .iter()
        .filter_map(|text| {
            let look: Value = serde_json::from_str(text).ok()?;
            let by = look.get("address")?.as_str()?;
            let at: Timestamp = look.get("openedAt")?.as_str()?.parse().ok()?;
            sessions.contains(by).then(|| Opened {
                by: by.to_owned(),
                at: at.as_second(),
            })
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
    let merges = merges(&folder.join("core.git"), now);
    let list = state_home.join("pi/agentic-harness.pi/looks");
    let opened = looks::texts(&list).map_or_else(
        || {
            eprintln!(
                "cadence: the looks at {} weren't listed, so no piece is seen by one this hour",
                list.display()
            );
            Vec::new()
        },
        |texts| opened(&texts, &quiet),
    );
    // The journal and the install's moves are read only for the merges
    // of a session he opened a look of, the only ones they say more of.
    let looked: BTreeSet<&str> = opened.iter().map(|look| look.by.as_str()).collect();
    let asked: Vec<(&str, &str)> = landings
        .iter()
        .filter(|one| looked.contains(one.by.as_str()))
        .filter_map(|one| Some((one.change.as_str(), merges.get(&one.change)?.0.as_str())))
        .collect();
    let reached = if asked.is_empty() {
        BTreeMap::new()
    } else {
        let reach = Reach::read(folder, now);
        asked
            .iter()
            .filter_map(|(change, sha)| Some(((*change).to_owned(), reach.at(sha)?)))
            .collect()
    };
    Known {
        moved: merges
            .into_iter()
            .map(|(change, (_, files))| (change, files))
            .collect(),
        reached,
        opened,
    }
}

#[cfg(test)]
mod tests;
