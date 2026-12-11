//! The disk guard's ledger: each measurement of what holds the disks, kept
//! for two days and an hour, so a holder can say how much it grew in about a day. A leak
//! nobody configured then shows by name before it's big, rather than as a
//! disk filling for no reason anyone can give.

use crate::holders::Place;
use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// The file, in a guard's state folder.
pub const FILE: &str = "ledger.json";

/// How long a measurement is kept, and how far back growth is read
/// from one, in seconds: two days and an hour, so after a night with
/// no measure a night's, begun seconds later than the one two nights
/// before, still reads from that.
const KEPT: f64 = 2.0 * DAY + HOUR;

/// How old the measurement growth is read from is by choice, in
/// seconds: the nearest to it of those there are.
const DAY: f64 = 24.0 * 3600.0;

/// How old a measurement must be before growth is read from it, in
/// seconds, so the walk's own noise between two measurements close
/// together isn't said as growth.
const HOUR: f64 = 3600.0;

/// When the size of each place a measure rested is of, in wall seconds.
pub type Rested = BTreeMap<PathBuf, f64>;

/// One measurement: when, in wall seconds, each place's bytes, and when
/// the size of each place it rested is of, which an entry kept before
/// places rested lacks. Kept in the entry, so a guard started again
/// reads the sizes and their days from one file written at once.
///
/// A place a fault left short by a folder is kept apart, in `short`,
/// at what its walk counted: a guard started again says it as the one
/// that measured it did, and no growth is read from it or up to it,
/// since the folder hidden would read as growth once it's counted.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub at: f64,
    #[serde(with = "crate::state::paths::keys")]
    pub sizes: BTreeMap<PathBuf, u64>,
    #[serde(default, with = "crate::state::paths::keys")]
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub short: BTreeMap<PathBuf, u64>,
    #[serde(default, with = "crate::state::paths::keys")]
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub rested: Rested,
}

impl Entry {
    /// When its size of the place at `path` is of: the walk a rested
    /// place's size came from, or the measure itself.
    fn sized_at(&self, path: &Path) -> f64 {
        self.rested.get(path).copied().unwrap_or(self.at)
    }
}

/// How much a place grew, and over how long, in seconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Growth {
    pub bytes: u64,
    pub over: f64,
}

/// Each place that grew, by its path.
pub type Grown = BTreeMap<PathBuf, Growth>;

/// What a measure says of its places beside their sizes: how much each
/// had grown by then, and when the size of each it rested is of, in wall
/// seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Noted {
    pub grew: Grown,
    pub sized_at: Rested,
}

impl From<Grown> for Noted {
    fn from(grew: Grown) -> Self {
        Noted {
            grew,
            sized_at: Rested::new(),
        }
    }
}

/// One measure of what holds the disks: when, in wall seconds, each place
/// and its bytes, and what it noted beside them.
pub type Measure = (f64, Vec<(Place, u64)>, Noted);

/// The measurements in the state folder `state`, oldest first: none when
/// there's no file, or one that won't read, since the ledger is a signal
/// and starting it afresh loses only a day of it.
pub fn load(state: &Path) -> Vec<Entry> {
    state::load(&state.join(FILE))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Keeps the measurement `measured`, taken at `at`, with when the size
/// of each place it `rested` is of, letting go of those past `KEPT`,
/// and says how much each place sized whole grew. A place at one of the
/// paths `short` was left short by a folder: its size is kept apart
/// here, so no caller files one among the whole, or in both.
pub fn record(
    state: &Path,
    at: f64,
    measured: &[(Place, u64)],
    short: &[&Path],
    rested: &Rested,
) -> io::Result<Grown> {
    let mut entries = load(state);
    let hid = |place: &Place| short.iter().any(|path| *path == place.path);
    let (short, measured): (Vec<_>, Vec<_>) =
        measured.iter().cloned().partition(|(place, _)| hid(place));
    let grew = grown(&entries, at, &measured, rested);
    entries.retain(|entry| at - entry.at <= KEPT);
    let by_path = |sized: &[(Place, u64)]| {
        let paths = sized.iter();
        paths
            .map(|(place, bytes)| (place.path.clone(), *bytes))
            .collect()
    };
    entries.push(Entry {
        at,
        sizes: by_path(&measured),
        short: by_path(&short),
        rested: rested.clone(),
    });
    state::save(&state.join(FILE), &entries)?;
    Ok(grew)
}

/// The newest measurement in the state folder `state`, of those of
/// `places` it sized, when it was taken, and how much each had grown by
/// then. A guard started again says these until its own first measure
/// ends, which on a full home takes minutes, rather than holding nothing.
/// A place it didn't size, gone since or newly named, waits for that.
/// Each place that measure rested says when its size is of, and one it
/// left short by a folder is said at what it counted, of no growth.
pub fn last(state: &Path, places: Vec<Place>) -> Option<Measure> {
    let mut entries = load(state);
    let newest = entries.pop()?;
    let said = |place: &Place| {
        let whole = newest.sizes.get(&place.path);
        whole.or_else(|| newest.short.get(&place.path)).copied()
    };
    let sized: Vec<(Place, u64)> = places
        .into_iter()
        .filter_map(|place| Some((said(&place)?, place)))
        .map(|(bytes, place)| (place, bytes))
        .collect();
    let whole: Vec<(Place, u64)> = sized
        .iter()
        .filter(|(place, _)| newest.sizes.contains_key(&place.path))
        .cloned()
        .collect();
    let noted = Noted {
        grew: grown(&entries, newest.at, &whole, &newest.rested),
        sized_at: newest.rested,
    };
    Some((newest.at, sized, noted))
}

/// How much each place in `measured`, taken at `at`, grew since the
/// measurement nearest a day old, of those at least an hour old and
/// no older than one is `KEPT`: `record` reads growth before it lets
/// the old go, and a guard started again reads it after (`last`), so
/// with no far bound here the first measure after a week off said a
/// week's growth, listed as a leak, and the guard started next said
/// none. One within the day alone was read from until measures
/// kept to the night: each begins at the first step of its hours, a
/// few seconds earlier or later than the last, so every other night
/// the last lay seconds past the day and no holder said it grew. A
/// place that measurement didn't size has nothing to grow from, so a
/// place newly named isn't said to have grown from nothing. The
/// growth is over the time between the two walks its sizes are of,
/// which a holder says with it: for a place this measure `rested`, or
/// that one did, it is other than between the measurements, so a
/// day's growth read as a rest ends isn't said to have happened since
/// the measure before, and after a night with no measure it is two
/// days' and said as that.
pub fn grown(entries: &[Entry], at: f64, measured: &[(Place, u64)], rested: &Rested) -> Grown {
    let from_a_day = |entry: &&Entry| (at - entry.at - DAY).abs();
    let Some(then) = entries
        .iter()
        .filter(|entry| (HOUR..=KEPT).contains(&(at - entry.at)))
        .min_by(|one, other| from_a_day(one).total_cmp(&from_a_day(other)))
    else {
        return Grown::new();
    };
    measured
        .iter()
        .filter_map(|(place, bytes)| {
            let path = &place.path;
            let before = then.sizes.get(path)?;
            let bytes = bytes.checked_sub(*before).filter(|grew| *grew > 0)?;
            let over = rested.get(path).copied().unwrap_or(at) - then.sized_at(path);
            (over > 0.0).then(|| (path.clone(), Growth { bytes, over }))
        })
        .collect()
}
