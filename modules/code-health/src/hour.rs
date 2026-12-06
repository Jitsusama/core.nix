//! The hour's figures, held against their targets, for cadence's hourly
//! read: each repository's measures beside the target its machine set,
//! the figure the hour before, the owner and the first files it counted,
//! those holding more than the day before first, what each of those holds
//! by who owns it, and the one furthest past its target. It's
//! `hour.json`, rewritten whole each hour, so it always says this hour and
//! the last. A measure a read left out is in it too, with why and no
//! figure (see `unread`), so its reader can tell it from one that had
//! nothing to count, which isn't.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// How many of a measure's files the hour names; the day's named file
/// holds the rest.
pub const FILES: usize = 20;

/// How many of the newest day records a target is ratcheted by: a week,
/// so a gain holds a week after it's lost, and a change to how a measure
/// counts is forgotten within one.
pub const DAYS: usize = 7;

/// The measures of the day's merges, which swing with how many merged
/// and what, so their lowest says nothing of what's kept; they're held
/// only to the target set.
const SWINGING: [&str; 3] = crate::merges::MEASURES;

/// The folders a repository's owners are given that own nothing, which
/// is always a mistake, so it's held to none where no target is set.
pub const STRAY_OWNERS: &str = "stray-owners";

/// What a repository's machine judges it by: a target for some of its
/// measures, the day some were set, why some are what they are, who owns
/// each, by measure or for the whole repository, and who owns each folder,
/// by its path from the repository's top.
#[derive(Debug, Default, PartialEq)]
pub struct Judged {
    pub targets: BTreeMap<String, f64>,
    pub set_on: BTreeMap<String, jiff::civil::Date>,
    pub notes: BTreeMap<String, String>,
    pub owner: Option<String>,
    pub owners: BTreeMap<String, String>,
    pub folders: BTreeMap<String, String>,
}

/// The hour at `at`: every measure of every repository, held against its
/// target, and the worst, from the figures and names read and the hour
/// before, `before`, as it was written, if it could be read.
///
/// A measure's files name first each entry of a file it counts more of
/// than in `earlier`, the newest day's counts by file before today's, so
/// what was just added leads rather than what sorts first, among all of
/// a measure's names rather than the first the day's record keeps. Lines
/// move as files change, so a file is held against itself whole. Every
/// entry of those files goes to who owns it, in `by_owner`: the owner of
/// its deepest folder the repository's `folders` name, else the measure's;
/// with no counts the day before, there's no `by_owner`.
///
/// A target ratchets down to the lowest figure `days`, the newest day
/// records, held two in a row, so a gain is kept rather than lost back to
/// the target set, which it then says as `set`; the merges' figures,
/// which swing day to day, are held only to the target set. A target given
/// the day it was set ratchets only by the records from that day on, so
/// one raised to a figure ruled on isn't undercut by the week before it
/// and asked of as past until that week has gone. A measure
/// the machine gives a note, saying why its target is what it is, says it
/// as `note`, so cadence's card can tell Joel.
///
/// The worst is the measure most past its target for the target's size,
/// so 22 tests past 21 outranks 227 lines past 7,000; a measure with no
/// target, or at or under it, is never the worst, and with none past
/// theirs the worst is null.
pub fn hour(
    at: &str,
    figures: &BTreeMap<String, BTreeMap<&'static str, f64>>,
    named: &BTreeMap<String, BTreeMap<&'static str, Vec<String>>>,
    judged: &BTreeMap<String, Judged>,
    before: Option<&Value>,
    earlier: Option<&Value>,
    days: &[(jiff::civil::Date, Value)],
) -> Value {
    let unjudged = Judged::default();
    let mut measures = Vec::new();
    let mut worst: Option<(f64, usize)> = None;
    for (repo, read) in figures {
        let judged = judged.get(repo).unwrap_or(&unjudged);
        for (measure, now) in read {
            let set = judged
                .targets
                .get(*measure)
                .copied()
                .or_else(|| (*measure == STRAY_OWNERS).then_some(0.0));
            let since = judged.set_on.get(*measure);
            let lowest = held(days, since, repo, measure).filter(|_| !SWINGING.contains(measure));
            let target = set.map(|set| lowest.map_or(set, |lowest| set.min(lowest)));
            let owner = judged.owners.get(*measure).or(judged.owner.as_ref());
            let counted = named.get(repo).and_then(|named| named.get(measure));
            let had = earlier.map(|earlier| &earlier[repo][*measure]);
            let gained = counted.and_then(|counted| gained_files(counted, had));
            let files =
                counted.map_or_else(Vec::new, |counted| gained_first(counted, gained.as_ref()));
            if let Some(target) = target.filter(|target| now > target) {
                let past = (now - target) / target.max(1.0);
                if worst.is_none_or(|(most, _)| past > most) {
                    worst = Some((past, measures.len()));
                }
            }
            let mut said = json!({
                "repo": repo,
                "measure": measure,
                "now": now,
                "target": target,
                "was": was(before, repo, measure),
                "owner": owner,
                "files": files,
            });
            if target != set {
                said["set"] = json!(set);
            }
            if let Some(note) = judged.notes.get(*measure) {
                said["note"] = json!(note);
            }
            if let (Some(counted), Some(gained)) = (counted, &gained) {
                said["by_owner"] = json!(by_owner(counted, gained, &judged.folders, owner));
            }
            measures.push(said);
        }
    }
    let worst = worst.map_or(Value::Null, |(_, index)| measures[index].clone());
    json!({"at": at, "measures": measures, "worst": worst})
}

/// Adds to `hour` each measure a read left out, by repository, as
/// `left` has them with why: its repository, its name, a `now` of null,
/// its owner as `judged` names one, and the why as `unread`. It has no
/// figure, so it's held to no target and is never the worst; what it
/// says is that the hour couldn't look, where a measure not in the hour
/// at all had nothing to count. Cadence closes an ask a day after its
/// measure goes from an hour that holds its repository's others, as one
/// its source dropped, so a measure only absent while unread lost its
/// ask with no fix shown (G9XNTT, 6 December). One the hour holds a
/// figure for isn't added, whatever `left` says of it.
pub fn unread(
    hour: &mut Value,
    left: &BTreeMap<String, BTreeMap<&'static str, String>>,
    judged: &BTreeMap<String, Judged>,
) {
    let Some(measures) = hour["measures"].as_array_mut() else {
        return;
    };
    for (repo, left) in left {
        let judged = judged.get(repo);
        for (measure, why) in left {
            let read = |each: &Value| each["repo"] == *repo && each["measure"] == *measure;
            if measures.iter().any(read) {
                continue;
            }
            let owner =
                judged.and_then(|judged| judged.owners.get(*measure).or(judged.owner.as_ref()));
            measures.push(json!({
                "repo": repo,
                "measure": measure,
                "now": null,
                "owner": owner,
                "unread": why,
            }));
        }
    }
}

/// The lowest figure `days` held for a measure two records in a row, the
/// higher of each two, so one odd read doesn't lower it; of the records
/// from `since` on, when its target was set that day.
fn held(
    days: &[(jiff::civil::Date, Value)],
    since: Option<&jiff::civil::Date>,
    repo: &str,
    measure: &str,
) -> Option<f64> {
    let figures: Vec<Option<f64>> = days
        .iter()
        .filter(|(day, _)| since.is_none_or(|since| day >= since))
        .map(|(_, record)| record[repo][measure].as_f64())
        .collect();
    figures
        .windows(2)
        .filter_map(|two| Some(two[0]?.max(two[1]?)))
        .reduce(f64::min)
}

/// The files `counted` names more entries of than `had`, the day before's
/// count of each file; with no counts the day before, none.
fn gained_files<'a>(counted: &'a [String], had: Option<&Value>) -> Option<BTreeSet<&'a str>> {
    let had = had.and_then(Value::as_object)?;
    let now = per_file(counted.iter().map(String::as_str));
    let more = |(file, now): &(&str, usize)| {
        let was = had.get(*file).and_then(Value::as_u64).unwrap_or(0);
        u64::try_from(*now).unwrap_or(u64::MAX) > was
    };
    Some(now.into_iter().filter(more).map(|(file, _)| file).collect())
}

/// The first of a measure's entries, each of a file that `gained`, first,
/// in their order, then the rest.
fn gained_first<'a>(counted: &'a [String], gained: Option<&BTreeSet<&str>>) -> Vec<&'a String> {
    let Some(gained) = gained else {
        return counted.iter().take(FILES).collect();
    };
    let (first, rest): (Vec<&String>, Vec<&String>) = counted
        .iter()
        .partition(|entry| gained.contains(file_of(entry)));
    first.into_iter().chain(rest).take(FILES).collect()
}

/// Each entry of a file that `gained`, by who owns it: the owner of its
/// deepest folder of `folders`, else `owner`; with neither, it's left out.
fn by_owner<'a>(
    counted: &'a [String],
    gained: &BTreeSet<&str>,
    folders: &BTreeMap<String, String>,
    owner: Option<&String>,
) -> BTreeMap<String, Vec<&'a String>> {
    let mut each: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    for entry in counted {
        let file = file_of(entry);
        if !gained.contains(file) {
            continue;
        }
        let within = |folder: &&String| holds(folder, file);
        let deepest = folders
            .iter()
            .filter(|(folder, _)| within(folder))
            .max_by_key(|(folder, _)| folder.len());
        if let Some(whose) = deepest.map(|(_, whose)| whose).or(owner) {
            each.entry(whose.clone()).or_default().push(entry);
        }
    }
    each
}

/// The folders of `folders` holding none of `paths`, read as `by_owner`
/// reads an entry's file: a folder misspelt, gone or empty, which owns
/// nothing, so what it should hold goes to the owner of a folder above
/// it, else the measure's or the repository's.
pub fn astray<'a>(folders: &'a BTreeMap<String, String>, paths: &[String]) -> Vec<&'a str> {
    folders
        .keys()
        .filter(|folder| !paths.iter().any(|path| holds(folder, file_of(path))))
        .map(String::as_str)
        .collect()
}

/// Whether `folder` holds `file`, by whole parts of its path.
fn holds(folder: &str, file: &str) -> bool {
    file.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with('/'))
}

/// How many entries name each file.
pub fn per_file<'a>(entries: impl Iterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for entry in entries {
        *counts.entry(file_of(entry)).or_default() += 1;
    }
    counts
}

/// The file an entry names: what comes before its first colon, if any.
fn file_of(entry: &str) -> &str {
    entry.split(':').next().unwrap_or(entry)
}

/// A measure's figure in the hour before, if that hour was read whole
/// enough to hold it.
fn was(before: Option<&Value>, repo: &str, measure: &str) -> Value {
    before
        .and_then(|before| before["measures"].as_array())
        .and_then(|measures| {
            measures
                .iter()
                .find(|each| each["repo"] == repo && each["measure"] == measure)
        })
        .map(|each| each["now"].clone())
        .filter(Value::is_number)
        .unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests;
