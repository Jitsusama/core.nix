//! The day's feedings as a node keeps them across a start: one file,
//! `fed.json`, in a folder of its own beside the receptors' folder,
//! since a file there named for no source would be read as a
//! receptor's at every look.
//!
//! On 16 December 2026 a laptop's node said a receptor had fed cells
//! once that day, and three hours on said none: it had started four
//! times between, once for each update of its machine, and counted
//! from none each time. So a count of what receptors fed in a day
//! could be read on no day a machine was updated.
//!
//! What is kept is how many feedings each source's receptor counted
//! from each minute of the hour before the file was written and from
//! each hour before that, back a day: 85 counts a source at the most,
//! so the file stays within 32 kB for the seventeen a node takes
//! finds of. No cell is named in it, so which cells a receptor is
//! tied to is still said from none after a start. A count kept by the
//! hour leaves its day as its hour began, up to an hour before its
//! feedings would have.
//!
//! The file names the UTC day it was written on, and a node takes it
//! up only where that is the day it starts on: one written the day
//! before is left where it lies and written over by the first feeding
//! counted. It is written and read as the tray's own file is
//! ([`rest`]), so a link or a pipe planted at its name is never
//! written through, followed or waited on. Only what a node could
//! have counted is taken from it.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::super::{at, rest};
use super::{DAY, Fed, HOUR, MINUTE, MOST_CELLS};
use crate::receptor;

/// The folder the file lies in, beside the receptors' folder.
const FOLDER: &str = "sensed";

/// The file's name there.
const FILE: &str = "fed.json";

/// The most the file is read to, in bytes: twice what a node writes
/// at its fullest.
const LARGEST: u64 = 64 << 10;

/// The most sources the file is read for: each a table may say, and
/// `changes`.
const MOST_SOURCES: usize = crate::sense::sources::MOST_SOURCES + 1;

/// The most counts read of one source: the sixty minutes of the last
/// hour, and the hours of the day before it, the one it began in
/// too.
const MOST_COUNTS: usize = 60 + 25;

/// The most feedings one count holds: every cell a receptor is tied
/// to, fed each minute of an hour.
const MOST_FED: u64 = 60 * MOST_CELLS as u64;

/// What the node before this one counted on this UTC day, by source:
/// how many feedings from when, the earliest first, each a time in
/// milliseconds since the epoch.
pub(super) type Before = BTreeMap<String, Vec<(i64, u32)>>;

/// Where the node whose receptors' folder is `receptors` keeps the
/// day's feedings.
pub(super) fn file(receptors: &Path) -> PathBuf {
    receptors.with_file_name(FOLDER).join(FILE)
}

/// The UTC day `now` is in, as the file names it.
fn day(now: i64) -> String {
    at(now).chars().take(10).collect()
}

/// What `before` and `fed` come to as of `now` as the file holds
/// them: the day, and under each source its counts as pairs of a
/// time and how many, a feeding of the last hour counted from its
/// minute and an older one from its hour. One a day old or older is
/// left out, and one after `now` is taken as of `now`.
pub(super) fn resting(
    before: &Before,
    fed: &BTreeMap<String, BTreeMap<String, Fed>>,
    now: i64,
) -> String {
    let counted = fed.iter().flat_map(|(source, cells)| {
        let each = cells.values().flat_map(|one| one.at.iter());
        each.map(move |at| (source, *at, 1))
    });
    let kept = before.iter().flat_map(|(source, counts)| {
        let each = counts.iter();
        each.map(move |(at, count)| (source, *at, u64::from(*count)))
    });
    let mut all: BTreeMap<&String, BTreeMap<i64, u64>> = BTreeMap::new();
    for (source, at, count) in counted.chain(kept) {
        let at = at.min(now);
        if now - at >= DAY {
            continue;
        }
        let wide = if now - at < HOUR { MINUTE } else { HOUR };
        let from = at - at.rem_euclid(wide);
        *all.entry(source).or_default().entry(from).or_default() += count;
    }
    let fed: Map<String, Value> = all
        .into_iter()
        .map(|(source, counts)| {
            (
                source.clone(),
                json!(counts.into_iter().collect::<Vec<_>>()),
            )
        })
        .collect();
    json!({"day": day(now), "fed": fed}).to_string()
}

/// What the file `file` says the node before this one counted on the
/// UTC day `now` is in: none where no file is there, or where it
/// names another day. Taken from it are only a source a node takes
/// finds of, and a count of one feeding or more, up to
/// [`MOST_FED`], from a time in the day before `now`.
///
/// # Errors
///
/// When the file can't be read, is no file of its own, is larger than
/// [`LARGEST`], or isn't the object a node keeps there. Why names the
/// file and nothing in it.
pub(super) fn rested(file: &Path, now: i64) -> Result<Before, String> {
    let unread = |why: &str| {
        format!(
            "the day's feedings aren't taken up again, so each receptor's count of them \
             starts from none: {} {why}",
            file.display()
        )
    };
    let Some(kept) = rest::read(file, LARGEST).map_err(|why| unread(&why))? else {
        return Ok(Before::new());
    };
    let kept: Option<Value> = (kept.len() as u64 <= LARGEST)
        .then(|| serde_json::from_slice(&kept).ok())
        .flatten();
    let (Some(of), Some(fed)) = (
        kept.as_ref().and_then(|kept| kept.get("day")?.as_str()),
        kept.as_ref().and_then(|kept| kept.get("fed")?.as_object()),
    ) else {
        return Err(unread("isn't what a node keeps there"));
    };
    if of != day(now) {
        return Ok(Before::new());
    }
    let count = |said: &Value| {
        let [at, count] = said.as_array()?.as_slice() else {
            return None;
        };
        let (at, count) = (at.as_i64()?, count.as_u64()?);
        let sound = (0..DAY).contains(&now.checked_sub(at)?) && (1..=MOST_FED).contains(&count);
        sound.then_some((at, u32::try_from(count).ok()?))
    };
    let sources = fed
        .iter()
        .filter(|(source, _)| receptor::Source::of(source).is_some())
        .take(MOST_SOURCES);
    let before = sources.filter_map(|(source, counts)| {
        let mut counts: Vec<_> = counts.as_array()?.iter().filter_map(count).collect();
        counts.sort_unstable();
        counts.truncate(MOST_COUNTS);
        (!counts.is_empty()).then(|| (source.clone(), counts))
    });
    Ok(before.collect())
}
