//! Whose a change behind one of code-health's medians is. Code-health
//! gives each to the owner of the folders that hold most of its files,
//! since nothing a repository keeps says who wrote a change: every
//! commit bears one address. So the hour asked a folder's keeper what
//! made a change wide or slow that another session wrote: of ten asked
//! at 11:10 UTC on 15 December, five answered that it wasn't theirs. The
//! mesh does say: a landing's notes name the session whose change it
//! was (`to_see::writers`). A change core merged, which code-health
//! names by its merge, is here its writer's where the notes say one,
//! and stays its folders' owner's where they don't: one landed further
//! back than [`BACK`], one a session that merges for others merged and
//! named no writer of, and one of any repository but core, whose merges
//! this reads no log of. A session merges for others by its own word:
//! one that never said a change it merged was another's is taken to
//! have written what the mesh says it merged.
//!
//! That is so of how long a change waited to merge, which its writer
//! and its gate can shorten. How wide the middle change is, is no one
//! writer's to move: asked of each writer at 19:10 UTC on 15 December,
//! seventeen sessions answered within two minutes, a whole turn each,
//! of one figure. Its changes are asked of the measure's keeper alone,
//! whole, the widest behind it ([`of_its_keeper`]).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::to_see;
use crate::hour::owing::{OF_ITS_KEEPER, OF_WRITERS};
use crate::mesh::Mesh;

/// How far back a landing is read for whose its change was, in seconds:
/// two days. Code-health's read names a day of merges and stands up to
/// twelve hours, until its next, so an hour is asked of changes merged
/// up to a day and a half before it.
const BACK: i64 = 2 * to_see::SINCE;

/// What a landing calls core, before `#` and a change's number.
const CORE: &str = "core.nix";

/// What opens the subject of a pull request's merge, before its number.
const A_PULL: &str = "Merge pull request #";

/// How much of a merge's commit opens code-health's entry for it.
const SHORT: usize = 12;

/// Code-health's hour, `health`, with each change behind one of its
/// medians given to the session the mesh under `state_home` says wrote
/// it, of those landed in the two days before `now`, as [`by_writer`]
/// says; `core_log` is core main's log as the hour reads it, a line for
/// each commit. An hour that names no such change is `health` as it
/// was, with the mesh unopened. With the mesh unread it is `health` as
/// it was, said in the journal: each change is then asked of its
/// folders' owner, as before. The changes behind the median of files
/// are first made their measure's keeper's ([`of_its_keeper`]), which
/// reads no mesh, so they are no writer's and open none. The clone of
/// core at `_core` is not read yet.
#[must_use]
pub fn read(health: &str, core_log: &str, _core: &Path, state_home: &Path, now: i64) -> String {
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let unread = |_: &[&str]| Err("not read yet".to_owned());
    read_by(health, core_log, unread, || {
        to_see::writers::read(&mesh, now, BACK)
    })
}

/// [`read`] with the mesh's `writers` asked for by the caller's own
/// reader, which is called only for an hour that names a change behind
/// a median, and then once. Its reader of the merges' trailers is not
/// called yet.
fn read_by(
    health: &str,
    core_log: &str,
    _trailers: impl FnOnce(&[&str]) -> Result<String, String>,
    writers: impl FnOnce() -> Result<BTreeMap<String, String>, String>,
) -> String {
    let health = of_its_keeper(health);
    if !names_a_change(&health) {
        return health;
    }
    match writers() {
        Ok(writers) => by_writer(&health, core_log, &writers),
        Err(why) => {
            eprintln!(
                "cadence: the mesh's landing notes weren't read, so each slow change behind \
                 the median of minutes to merge is asked of its folders' owner and not its \
                 writer: {why}"
            );
            health
        }
    }
}

/// `health` with the changes behind the median of files a change
/// touched made their measure's alone. Code-health gives each to the
/// owner of the folders that hold most of it, up to twenty an owner,
/// that owner's widest first; here every owner's become the measure's
/// own `files`, widest first, and its `by_owner` is left empty. Two as
/// wide are said in the order of their own words, which open with the
/// change's commit, and not of their folders' owners' names, the
/// thing this makes no matter. With no entry under an owner the hour
/// says a measure's own files, the first three, with no owner beside
/// them, and asks its one owner of the whole under the measure's own
/// key, an ask that waits for the figure and is due in a week
/// (`owing`). A title's own mark, which would part a line from an
/// owner, is taken out where the hour says each line
/// (`measures::clean`), for this measure and every other. A measure
/// that names no change, and a `health` that doesn't read as an hour,
/// are as they were.
fn of_its_keeper(health: &str) -> String {
    let Ok(mut read) = serde_json::from_str::<Value>(health) else {
        return health.to_owned();
    };
    let mut kept = false;
    let measures = read.get_mut("measures").and_then(Value::as_array_mut);
    for measure in measures.into_iter().flatten() {
        if measure["measure"].as_str() != Some(OF_ITS_KEEPER) {
            continue;
        }
        let entries = |owner: &Value| owner.as_array().cloned().unwrap_or_default();
        let owners = measure["by_owner"].as_object();
        let mut widest: Vec<String> = owners
            .into_iter()
            .flat_map(|owners| owners.values().flat_map(entries))
            .filter_map(|entry| Some(entry.as_str()?.to_owned()))
            .collect();
        if widest.is_empty() {
            continue;
        }
        widest.sort_by(|one, other| {
            width(other)
                .total_cmp(&width(one))
                .then_with(|| one.cmp(other))
        });
        measure["files"] = json!(widest);
        measure["by_owner"] = json!({});
        kept = true;
    }
    if kept {
        read.to_string()
    } else {
        health.to_owned()
    }
}

/// How many files of behaviour `entry`, a change behind the median of
/// files, says it touched: the figure that opens what follows its
/// title. One that says none is placed after those that do.
fn width(entry: &str) -> f64 {
    let said = entry.rsplit_once(": ").map_or("", |(_, said)| said);
    let figure = said.split(' ').next().unwrap_or_default();
    figure.parse().unwrap_or(0.0)
}

/// Whether `measure`, one of code-health's, is the median whose
/// entries are changes each asked of its writer.
fn of_writers(measure: &Value) -> bool {
    measure["measure"].as_str() == Some(OF_WRITERS)
}

/// Whether `health` names a change behind the median its writers are
/// asked of, under any owner: only such an hour has an entry a writer
/// could be asked of.
fn names_a_change(health: &str) -> bool {
    let Ok(read) = serde_json::from_str::<Value>(health) else {
        return false;
    };
    let names = |measure: &Value| {
        let entries = |owner: &Value| owner.as_array().is_some_and(|all| !all.is_empty());
        let owners = measure["by_owner"].as_object();
        of_writers(measure) && owners.is_some_and(|owners| owners.values().any(entries))
    };
    let measures = read.get("measures").and_then(Value::as_array);
    measures.is_some_and(|measures| measures.iter().any(names))
}

/// `health` with each entry of the median its writers are asked of
/// moved, in its `by_owner`, to the session that wrote it: an entry opens with its
/// merge, `core_log` says which pull request that merged, and `writers`
/// says whose that change was, by the change. An entry stays where it is
/// when any of the three is missing. With nothing to move, or a `health`
/// that doesn't read as an hour, it is `health` as it was.
#[must_use]
pub fn by_writer(health: &str, core_log: &str, writers: &BTreeMap<String, String>) -> String {
    let Ok(mut read) = serde_json::from_str::<Value>(health) else {
        return health.to_owned();
    };
    let merged = merged(core_log);
    let writer = |entry: &str| {
        let change = merged.get(entry.split(' ').next()?)?;
        writers.get(change).map(String::as_str)
    };
    let mut moved = false;
    let measures = read.get_mut("measures").and_then(Value::as_array_mut);
    for measure in measures.into_iter().flatten() {
        if !of_writers(measure) {
            continue;
        }
        let Some(owners) = measure["by_owner"].as_object() else {
            continue;
        };
        let mut whose: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
        for (owner, entries) in owners {
            for entry in entries.as_array().into_iter().flatten() {
                let to = entry.as_str().and_then(writer).unwrap_or(owner);
                moved |= to != owner;
                whose.entry(to).or_default().push(entry);
            }
        }
        measure["by_owner"] = json!(whose);
    }
    if moved {
        read.to_string()
    } else {
        health.to_owned()
    }
}

/// Each pull request `core_log` merged, as a landing names it, by the
/// first of its merge's commit: a line is the commit, when, and its
/// subject.
fn merged(core_log: &str) -> BTreeMap<&str, String> {
    core_log
        .lines()
        .filter_map(|line| {
            let mut words = line.splitn(3, ' ');
            let (merge, _, subject) = (words.next()?, words.next()?, words.next()?);
            let (number, _) = subject.strip_prefix(A_PULL)?.split_once(" from ")?;
            Some((merge.get(..SHORT)?, format!("{CORE}#{number}")))
        })
        .collect()
}

#[cfg(test)]
mod tests;
