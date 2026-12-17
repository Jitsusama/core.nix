//! What the hour says of the changes behind code-health's two medians
//! of the merges, and whom it asks of them: each measure's one owner,
//! whole, and no change's writer.
//!
//! Code-health gives each such change to the owner of the folders that
//! hold most of its files, since nothing a repository's tree keeps
//! says who wrote a change: every commit bears one address. So the
//! hour asked a folder's keeper what made a change wide or slow that
//! another session wrote: of ten asked at 11:10 UTC on 15 December
//! 2026, five answered that it wasn't theirs. It then asked each
//! change's writer, and neither median moved by it.
//!
//! How wide the middle change is, is no one writer's to move: asked of
//! each writer at 19:10 UTC on 15 December, seventeen sessions
//! answered within two minutes, a whole turn each, of one figure. Its
//! changes are asked of the measure's keeper alone, whole, the widest
//! behind it ([`of_its_keeper`]).
//!
//! Nor is how long a change waited to merge. Asked of each slow
//! change's writer on 17 December, at 59.8 minutes against at most
//! 40.3, every reply cadence's keeper read (G9XNTT 51bdab3d, U9EFJ1
//! 5531a760, B619F2B9 4cd1b432, FTAFFO 9e3b8e6c) said the minutes were
//! the wait for a lent machine, 21 to 47 of them, and step two's 21,
//! and none the change: a whole turn each again, of what the gate's
//! keeper moves. So the slow changes are their measure's own too,
//! slowest first ([`of_its_owner`]), asked of its one owner under the
//! measure's own key, an ask that waits for the figure and is due in a
//! week (`owing`). An ask filed with a writer before then closes by
//! its own words, a day after it was asked.
//!
//! A slow change is still said with its writer, in words beside it
//! and never after the mark that parts a line from an owner to ask
//! (`owing::by_owner`), so whoever answers for the figure reads whose
//! each wait was. The writer is first the one the merge's own trailer
//! names: a session that merges for others ends the merge's message
//! `Merged-By-Loop: GATE for WRITER`, and a trailer naming a gate
//! alone names none. The asks of 17 December read the mesh's notes
//! alone (`to_see::writers`), and by them laid core's #13299, merged
//! as 1ff0808c4cc4 `G9XNTT for RIHGA1`, to cadence's keeper, three
//! changes of others to the gate that merged them (G9XNTT 51bdab3d),
//! and #13637, merged `G9XNTT for O4ZKFK`, to the keeper of a folder
//! it changed (B3QV1X 389ecd4e). Where the trailer names none, or the
//! trailers can't be read, the writer is the one the notes name, of a
//! change landed no further back than [`BACK`]. A change neither
//! names is said with no writer, and with whose folders hold most of
//! its files where that is another than the measure's owner, to whom
//! code-health gives what no folder's owner holds. Only core's merges
//! are read, those its log holds: a change of any other repository is
//! said with no writer.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Value, json};

use super::to_see;
use crate::hour::moved;
use crate::hour::owing::{self, FILES_PER_CHANGE, MINUTES_TO_MERGE};
use crate::mesh::Mesh;

/// How far back a landing is read for whose its change was, in seconds:
/// two days. Code-health's read names a day of merges and stands up to
/// twelve hours, until its next, so an hour names changes merged up to
/// a day and a half before it.
const BACK: i64 = 2 * to_see::SINCE;

/// What a landing calls core, before `#` and a change's number.
const CORE: &str = "core.nix";

/// What opens the subject of a pull request's merge, before its number.
const A_PULL: &str = "Merge pull request #";

/// How much of a merge's commit opens code-health's entry for it.
const SHORT: usize = 12;

/// How git is asked to say a merge's trailers: a line for each commit,
/// the commit whole and then what each `Merged-By-Loop` trailer of its
/// message says, with a unit separator between two.
const TRAILERS: &str = "--format=%H %(trailers:key=Merged-By-Loop,valueonly,separator=%x1f)";

/// What parts two trailers of one merge, as [`TRAILERS`] asks for them.
const BETWEEN: char = '\u{1f}';

/// What parts the gate that merged a change from its writer, in what a
/// merge's trailer says.
const FOR: &str = " for ";

/// Code-health's hour, `health`, with the changes behind each of its
/// two medians of the merges made their measure's own, so the hour
/// asks its one owner of the whole: the wide ones as [`of_its_keeper`]
/// says, and the slow ones each with its writer said beside it, as
/// [`of_its_owner`] says. A slow change's writer is the one its merge's
/// trailer names, read from the clone of core at `core`, else the one
/// the mesh under `state_home` says wrote it, of those landed in the
/// two days before `now`; `core_log` is core main's log as the hour
/// reads it, a line for each commit, and only a merge it holds is read
/// for a writer. An hour that names no slow change opens neither the
/// clone nor the mesh, and one that names no change at all is `health`
/// as it was. A read that fails is said in the journal, and a change
/// it leaves with no writer is said with none.
#[must_use]
pub fn read(health: &str, core_log: &str, core: &Path, state_home: &Path, now: i64) -> String {
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    read_by(
        health,
        core_log,
        |merges| trailers(core, merges),
        || to_see::writers::read(&mesh, now, BACK),
    )
}

/// [`read`] with the merges' trailers and the mesh's notes each asked
/// for by the caller's own reader. The first is called only for an
/// hour that names a slow change core's log holds the merge of, once,
/// with each such merge's commit whole; the second only where one of
/// those merges is left with no writer, and then once.
fn read_by(
    health: &str,
    core_log: &str,
    trailers: impl FnOnce(&[&str]) -> Result<String, String>,
    notes: impl FnOnce() -> Result<BTreeMap<String, String>, String>,
) -> String {
    let health = of_its_keeper(health);
    let merged = merged(core_log);
    let slow = slow(&health);
    let named: Vec<(&str, &Merged)> = slow
        .iter()
        .filter_map(|merge| merged.get_key_value(merge.as_str()))
        .map(|(short, merge)| (*short, merge))
        .collect();
    let writers = if named.is_empty() {
        BTreeMap::new()
    } else {
        writers(&named, trailers, notes)
    };
    of_its_owner(&health, &writers)
}

/// Who wrote each of `named`, core's merges by the first of each one's
/// commit, of those anything says the writer of: the session its
/// trailer names, as `trailers` gives them for the commits whole, else
/// the one `notes` says wrote the change. The notes are asked for only
/// where a merge's trailer names no writer. Either read that fails is
/// said in the journal with why, and names nobody.
fn writers(
    named: &[(&str, &Merged)],
    trailers: impl FnOnce(&[&str]) -> Result<String, String>,
    notes: impl FnOnce() -> Result<BTreeMap<String, String>, String>,
) -> BTreeMap<String, String> {
    let merges: Vec<&str> = named.iter().map(|(_, merge)| merge.commit).collect();
    let mut writers = match trailers(&merges) {
        Ok(said) => by_trailer(&said),
        Err(why) => {
            eprintln!("{}", trailers_unread(&why));
            BTreeMap::new()
        }
    };
    if named.iter().all(|(short, _)| writers.contains_key(*short)) {
        return writers;
    }
    match notes() {
        Ok(notes) => {
            for (short, merge) in named {
                if let Some(writer) = notes.get(&merge.change) {
                    writers
                        .entry((*short).to_owned())
                        .or_insert_with(|| writer.clone());
                }
            }
        }
        Err(why) => eprintln!("{}", notes_unread(&why)),
    }
    writers
}

/// What the journal says when the merges' trailers couldn't be read,
/// with `why`.
fn trailers_unread(why: &str) -> String {
    format!(
        "cadence: the trailers of the merges behind the median of minutes to merge weren't \
         read, so a slow change's writer is the one the mesh's landing notes name: {why}"
    )
}

/// What the journal says when the mesh's notes couldn't be read, with
/// `why`.
fn notes_unread(why: &str) -> String {
    format!(
        "cadence: the mesh's landing notes weren't read, so a slow change behind the median \
         of minutes to merge whose merge's trailer names no writer is said with none: {why}"
    )
}

/// What git says of the trailers of `merges`, commits of the clone at
/// `core`, in one run, as [`TRAILERS`] asks for them.
///
/// # Errors
///
/// When git doesn't start or fails, as on a clone that lacks one of
/// the commits, said why.
fn trailers(core: &Path, merges: &[&str]) -> Result<String, String> {
    let mut args = vec!["log", "--no-walk=unsorted", TRAILERS];
    args.extend(merges);
    moved::git(core, "reading the merges' trailers", &args).map_err(|why| why.to_string())
}

/// The writer each merge's trailer names, by the first of the merge's
/// commit, from `said`, git's lines of them ([`TRAILERS`]). A trailer
/// names a writer as `GATE for WRITER`, where the writer reads as a
/// session's address (`owing::address`): one that names a gate alone,
/// or a gate for anything else, names none, and nor does a merge with
/// no trailer. Of two trailers the last is read, the one a loop ends
/// the merge's message on.
fn by_trailer(said: &str) -> BTreeMap<String, String> {
    said.lines()
        .filter_map(|line| {
            let (merge, trailers) = line.split_once(' ')?;
            let (_, writer) = trailers.rsplit(BETWEEN).next()?.split_once(FOR)?;
            let short = merge.get(..SHORT)?;
            owing::address(writer).then(|| (short.to_owned(), writer.to_owned()))
        })
        .collect()
}

/// `health` with the changes behind the median of files a change
/// touched made their measure's alone ([`whole`]), each said as
/// code-health says it. With no entry under an owner the hour says a
/// measure's own files, the first three, with no owner beside them,
/// and asks its one owner of the whole under the measure's own key, an
/// ask that waits for the figure and is due in a week (`owing`). A
/// title's own mark, which would part a line from an owner, is taken
/// out where the hour says each line (`measures::clean`), for this
/// measure and every other.
fn of_its_keeper(health: &str) -> String {
    whole(health, FILES_PER_CHANGE, |_, entry, _| entry.to_owned())
}

/// `health` with the changes behind the median of minutes to merge
/// made their measure's alone ([`whole`]), so the hour asks its one
/// owner of the whole as it does of the wide ones ([`of_its_keeper`]),
/// and no writer. Each is said with who wrote it beside it, in words
/// that hold no mark an owner is read after: the session `writers`
/// names for its merge, by the first of the merge's commit, which
/// opens the entry. One it names nobody for says so, and then whose
/// folders hold most of its files, the owner code-health gave it to,
/// unless that is the measure's own owner, who is given what no
/// folder's owner holds and is the one asked.
fn of_its_owner(health: &str, writers: &BTreeMap<String, String>) -> String {
    whole(health, MINUTES_TO_MERGE, |measure, entry, holder| {
        let merge = entry.split(' ').next().unwrap_or_default();
        match writers.get(merge) {
            Some(writer) => format!("{entry}, written by {writer}"),
            None if measure["owner"].as_str() == Some(holder) => {
                format!("{entry}, no writer said")
            }
            None => format!("{entry}, no writer said, most of its files in {holder}'s folders"),
        }
    })
}

/// `health` with the changes behind each measure called `named` made
/// that measure's alone. Code-health gives each to the owner of the
/// folders that hold most of it, up to twenty an owner, that owner's
/// most first; here every owner's become the measure's own `files`,
/// most first by the figure each says, and its `by_owner` is left
/// empty. Two that say as much are said in the order of their own
/// words, which open with the change's commit, and not of their
/// folders' owners' names, the thing this makes no matter. Each is
/// said as `said` says it, of the measure, the entry and the owner
/// code-health gave it to. A measure that names no change, and a
/// `health` that doesn't read as an hour, are as they were.
fn whole(health: &str, named: &str, said: impl Fn(&Value, &str, &str) -> String) -> String {
    let Ok(mut read) = serde_json::from_str::<Value>(health) else {
        return health.to_owned();
    };
    let mut kept = false;
    let measures = read.get_mut("measures").and_then(Value::as_array_mut);
    for measure in measures.into_iter().flatten() {
        if measure["measure"].as_str() != Some(named) {
            continue;
        }
        let mut most: Vec<(&str, &str)> = entries(measure).collect();
        if most.is_empty() {
            continue;
        }
        most.sort_by(|(one, _), (other, _)| {
            figure(other)
                .total_cmp(&figure(one))
                .then_with(|| one.cmp(other))
        });
        let lines: Vec<String> = most
            .iter()
            .map(|(entry, holder)| said(measure, entry, holder))
            .collect();
        measure["files"] = json!(lines);
        measure["by_owner"] = json!({});
        kept = true;
    }
    if kept {
        read.to_string()
    } else {
        health.to_owned()
    }
}

/// Each entry `measure`, one of code-health's, gives an owner, with
/// that owner.
fn entries(measure: &Value) -> impl Iterator<Item = (&str, &str)> {
    let owners = measure["by_owner"].as_object();
    owners.into_iter().flatten().flat_map(|(owner, entries)| {
        let theirs = entries.as_array().into_iter().flatten();
        theirs.filter_map(move |entry| Some((entry.as_str()?, owner.as_str())))
    })
}

/// How much `entry`, a change behind a median, says of itself: the
/// figure that opens what follows its title, its files of behaviour or
/// its minutes to merge. One that says none is placed after those that
/// do.
fn figure(entry: &str) -> f64 {
    let said = entry.rsplit_once(": ").map_or("", |(_, said)| said);
    let figure = said.split(' ').next().unwrap_or_default();
    figure.parse().unwrap_or(0.0)
}

/// The first of each merge `health` names behind the median of minutes
/// to merge, under any owner, which opens the change's entry: only an
/// hour that names one has a change to say a writer beside.
fn slow(health: &str) -> BTreeSet<String> {
    let Ok(read) = serde_json::from_str::<Value>(health) else {
        return BTreeSet::new();
    };
    let of_minutes = |measure: &&Value| measure["measure"].as_str() == Some(MINUTES_TO_MERGE);
    let measures = read.get("measures").and_then(Value::as_array);
    measures
        .into_iter()
        .flatten()
        .filter(of_minutes)
        .flat_map(entries)
        .filter_map(|(entry, _)| entry.split(' ').next())
        .map(str::to_owned)
        .collect()
}

/// A pull request core merged: its merge's commit, whole, and the
/// change as a landing names it.
struct Merged<'a> {
    commit: &'a str,
    change: String,
}

/// Each pull request `core_log` merged, by the first of its merge's
/// commit: a line is the commit, when, and its subject.
fn merged(core_log: &str) -> BTreeMap<&str, Merged<'_>> {
    core_log
        .lines()
        .filter_map(|line| {
            let mut words = line.splitn(3, ' ');
            let (commit, _, subject) = (words.next()?, words.next()?, words.next()?);
            let (number, _) = subject.strip_prefix(A_PULL)?.split_once(" from ")?;
            let change = format!("{CORE}#{number}");
            Some((commit.get(..SHORT)?, Merged { commit, change }))
        })
        .collect()
}

#[cfg(test)]
mod tests;
