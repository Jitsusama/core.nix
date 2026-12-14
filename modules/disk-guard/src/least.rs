//! The least of each disk that was in use each day, thirty days of them.
//!
//! A disk past a line it's held to says how far past it is now, and
//! nothing of how long: on 9 December a disk 471 GiB past its budget
//! read the same as one that crossed it that morning, and whoever read
//! it couldn't tell a standing debt from a day's spike. Whether a disk
//! was within a line on a day is answered by the least it had in use
//! that day, so each guard reads the disks it watches at its heartbeat
//! and keeps each day's least: the machine's guard and each account's,
//! since a home on a disk of its own is watched by its account's guard
//! alone. The account then says of a disk past a line the last day it
//! was within it, or on how many days kept it was past it, and the
//! oldest of them: no more than the days say, since the oldest was read
//! from when its guard started and a day no guard ran has no reading.
//!
//! Beside each day's least stands its most, read at the same beats. A
//! day's least within a line says the disk came back under it, and
//! nothing of how far over it went between: on 13 December «no beat
//! read the disk at or over the line» could be said of no day, since
//! only each day's lowest reading was kept. A day has a most only
//! where its first reading was kept with one, so a day begun under an
//! earlier guard has none: a most of the beats since would read as the
//! whole day's, and say a day never went over a line it did. It
//! changes no line a disk is held to: nothing reads it but whoever
//! asks how high a day went. A rise alone waits for the next write, or
//! `SAVE_EVERY` from the last, so a disk that fills writes the file no
//! more often than that, and a guard that stops takes what rose since
//! with it.
//!
//! Days are kept by the place a guard watches, with the number its
//! disk had then. That number names a disk across boots only on Btrfs:
//! elsewhere it's a device's, or a container's, which a boot may hand
//! to another disk. So a place's days are a disk's only while the place
//! is on the disk they were kept of, rather than be said of another
//! disk. A place read on another disk has its days set by, not let go,
//! where the disk they are of is Btrfs: a beat can meet a place between
//! its disk's unmounting and the guard's next look, when the folder
//! left is on the disk beneath, and the days are taken up again once
//! the place is on their disk. Elsewhere they are let go, since the
//! number met again may be another disk's.
//!
//! The days are the wall clock's, in UTC, and a clock set wrong for a
//! beat leaves a day that isn't one. The days kept are the thirty
//! newest up to today, by count and not by the calendar, so a clock
//! far ahead lets go of one day, not thirty, and the day it leaves
//! isn't read until the clock reaches it: it is then read as that
//! day's own, and stands unless the disk falls a step under it. A
//! clock behind leaves a day that reads as the oldest until thirty
//! newer are kept. Neither is told from a real day: that would take
//! a clock the guard could trust more than the one that was wrong.

use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The file, in a guard's state folder: the machine's for any account
/// to read.
pub const FILE: &str = "least.json";

/// Where a file that won't read is set aside, beside it.
pub const UNREAD: &str = "least.json.unread";

/// How many days' least are kept of a place: the newest up to today.
pub const KEPT: usize = 30;

/// How many places' days are kept. A guard watches a few; one it no
/// longer does, as a disk since taken away, is let go when a new place
/// needs its room, the one whose newest day is oldest first. A guard
/// watching more than these at once keeps no day of the rest.
pub const PLACES: usize = 16;

/// How many other disks a place's days are kept of, besides the one it
/// is on: the ones it was on last.
pub const BEFORE: usize = 3;

/// How far under a day's least a reading must fall before it replaces
/// it, so a disk being cleared writes the file a few times rather than
/// at every beat. A day that dipped within a line by less than this may
/// so read as one that stayed past it. A day's most is replaced only by
/// a reading as far over it, so a day may have gone over its most by
/// less than this.
pub const STEP: u64 = 64 << 20;

/// The longest a day's most that rose goes unwritten: what each disk
/// was written is saved as often (`crate::written::SAVE_EVERY`), so a
/// disk that fills has whoever watches the files a guard keeps read
/// no more than one that is written does.
pub const SAVE_EVERY: f64 = 600.0;

/// When what a reading changed is to be written, the sooner the
/// greater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Due {
    /// With the next write, or `SAVE_EVERY` from the last: a day's
    /// most that rose, and nothing else.
    Soon,
    /// At this beat: a day's least, a new day or another disk.
    Now,
}

/// One disk's least use, in bytes, by the day in UTC as `2026-12-09`.
pub type Days = BTreeMap<String, u64>;

/// What a later guard keeps beside what this one knows, written back
/// as it was read, so going back a release loses none of it: beside a
/// place's days it goes with them, set by and taken up as they are,
/// and is let go where they are.
pub type Rest = BTreeMap<String, serde_json::Value>;

/// The days kept of a place on a disk it has since been read off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Earlier {
    pub disk: u64,
    #[serde(default)]
    pub days: Days,
    /// The most it had in use on each of those days a guard that
    /// keeps a day's most read it.
    #[serde(default, skip_serializing_if = "Days::is_empty")]
    pub most: Days,
    #[serde(flatten)]
    pub rest: Rest,
}

/// What is kept of one place a guard watches.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Written", into = "Written")]
pub struct Place {
    /// The disk it was on as its days were kept, as `crate::pool::pool`
    /// numbers it.
    pub disk: u64,
    pub days: Days,
    /// The most it had in use on each of its days a guard that keeps
    /// a day's most read it: none of a day only an earlier guard read.
    pub most: Days,
    /// Its days on the disks it was read on before, the one left
    /// longest ago first.
    pub before: Vec<Earlier>,
    /// What a later guard wrote among them in a shape this one can't
    /// read: passed over alone, and written back as it was read, ahead
    /// of those this guard sets by.
    pub unread: Vec<serde_json::Value>,
    pub rest: Rest,
}

/// A place as the file holds it. Its days set by are read one by one:
/// read as one value with the file, an entry a later guard wrote in
/// another shape would have the file taken for one that won't read,
/// and every place's days set aside for the sake of days already set
/// by. A value there that is no list is kept beside the place as any
/// name this guard doesn't know is, until the place has days to set
/// by, whose list takes its name.
#[derive(Serialize, Deserialize)]
struct Written {
    disk: u64,
    #[serde(default)]
    days: Days,
    #[serde(default, skip_serializing_if = "Days::is_empty")]
    most: Days,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    before: Option<Before>,
    #[serde(flatten)]
    rest: Rest,
}

/// What a file holds as a place's days set by.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Before {
    Listed(Vec<SetBy>),
    Unlisted(serde_json::Value),
}

/// One entry of a place's days set by, as this guard reads it or not.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum SetBy {
    Read(Earlier),
    Unread(serde_json::Value),
}

impl From<Written> for Place {
    fn from(file: Written) -> Place {
        let mut place = Place {
            disk: file.disk,
            days: file.days,
            most: file.most,
            rest: file.rest,
            ..Place::default()
        };
        match file.before {
            Some(Before::Listed(entries)) => {
                for entry in entries {
                    match entry {
                        SetBy::Read(earlier) => place.before.push(earlier),
                        SetBy::Unread(entry) => place.unread.push(entry),
                    }
                }
            }
            Some(Before::Unlisted(kept)) => {
                place.rest.insert("before".to_owned(), kept);
            }
            None => {}
        }
        place
    }
}

impl From<Place> for Written {
    fn from(place: Place) -> Written {
        let mut rest = place.rest;
        let unlisted = rest.remove("before").map(Before::Unlisted);
        let unread = place.unread.into_iter().map(SetBy::Unread);
        let entries: Vec<SetBy> = unread
            .chain(place.before.into_iter().map(SetBy::Read))
            .collect();
        let before = if entries.is_empty() {
            unlisted
        } else {
            Some(Before::Listed(entries))
        };
        Written {
            disk: place.disk,
            days: place.days,
            most: place.most,
            before,
            rest,
        }
    }
}

/// Whether `disk` is a number that names one disk across boots: a
/// Btrfs pool's, made from the filesystem's own id with the top bit
/// set (`crate::linux`). A device's, and a container's on a Mac, is
/// handed to another disk by a boot or by whatever is plugged in next.
/// The id is whoever made the filesystem's to set, so a disk imaged
/// from another takes up the days of the one it was imaged from.
fn named(disk: u64) -> bool {
    named_on(cfg!(target_os = "linux"), disk)
}

/// Whether `disk` names one disk across boots on a machine that is
/// Linux where `linux`: what `named` asks of the machine it runs on.
#[must_use]
pub fn named_on(linux: bool, disk: u64) -> bool {
    linux && disk >> 63 == 1
}

impl Place {
    /// Sets its days by as those of the disk it was on, with what a
    /// later guard kept beside them, and takes up the ones kept of
    /// `disk`, or none: the disks before past `BEFORE` go, the one left
    /// longest ago first. Only a number that names a disk has its days
    /// set by or taken up: a device's are let go, since the same number
    /// met again may be another disk's, and one a file holds set by,
    /// as an earlier guard may have written it, is let go untaken.
    fn turn_to(&mut self, disk: u64) {
        let kept = |earlier: &Earlier| earlier.disk == disk && named(disk);
        let found = self.before.iter().position(kept);
        let mut taken = found.map(|at| self.before.remove(at)).unwrap_or_default();
        // Beside a place's days it would be written as the place's own
        // disks before, where it has none set by: let go, the one
        // thing kept beside days set by that isn't taken up with them.
        taken.rest.remove("before");
        let left = Earlier {
            disk: std::mem::replace(&mut self.disk, disk),
            days: std::mem::replace(&mut self.days, taken.days),
            most: std::mem::replace(&mut self.most, taken.most),
            rest: std::mem::replace(&mut self.rest, taken.rest),
        };
        if !(left.days.is_empty() && left.rest.is_empty()) {
            self.before.push(left);
        }
        // What was just left too, and what an earlier guard set by.
        self.before.retain(|earlier| named(earlier.disk));
        let past = self.before.len().saturating_sub(BEFORE);
        self.before.drain(..past);
    }

    /// Its days on `disk`, where any were kept.
    fn days_on(&self, disk: u64) -> Option<&Days> {
        if self.disk == disk {
            return Some(&self.days);
        }
        let kept = |earlier: &&Earlier| earlier.disk == disk && named(disk);
        Some(&self.before.iter().find(kept)?.days)
    }
}

/// What a guard keeps: each place it watches, by its path. A reader
/// passes over what it doesn't know and a keeper writes it back, so a
/// later guard may keep more here beside a place or the places, and an
/// earlier one neither takes the file for one that won't read nor
/// drops what it doesn't know.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Least {
    #[serde(default)]
    pub places: BTreeMap<String, Place>,
    #[serde(flatten)]
    pub rest: Rest,
}

/// Whether `day` is written as a day is, `2026-12-09`: another key in
/// a file isn't one to count or say. The disk-account daemon tells a
/// day in a record by this too (../../disk-account/src/serve/told.rs).
#[must_use]
pub fn dated(day: &str) -> bool {
    let day = day.as_bytes();
    day.len() == 10
        && day.iter().enumerate().all(|(at, letter)| match at {
            4 | 7 => *letter == b'-',
            _ => letter.is_ascii_digit(),
        })
}

/// What the state folder `state` keeps, or nothing when there's no
/// file.
///
/// # Errors
///
/// When there is a file and it won't read, for the caller to say.
pub fn read(state: &Path) -> std::io::Result<Least> {
    Ok(state::load(&state.join(FILE))?.unwrap_or_default())
}

/// What the state folder `state` keeps, for a reader that only says
/// what was kept: nothing when there's no file, or one that won't read,
/// since a day not kept is said as none, which is what it is.
#[must_use]
pub fn load(state: &Path) -> Least {
    read(state).unwrap_or_default()
}

/// Keeps `used`, what the place `place` on `disk` had in use at `now`,
/// where it's the day's first reading of that place or falls `STEP`
/// under the day's least, and as the day's most where it's the day's
/// first or rises `STEP` over the most kept of it; a day whose least
/// stands with no most gains none, and a day let go takes its most
/// with it. A place on another disk than its days were
/// kept of has them set by and goes on from those kept of this one. A
/// new day lets go of the days past the newest `KEPT` up to it, of the
/// days after it past as many, and of what isn't a day. Says when what
/// changed is to be written, or nothing where nothing did. That the
/// place has room among those kept is the caller's to have asked
/// (`room`).
pub fn note(least: &mut Least, now: f64, place: &str, disk: u64, used: u64) -> Option<Due> {
    let today = crate::swap::day(now);
    let kept = least.places.entry(place.to_owned()).or_default();
    let turned = kept.disk != disk;
    if turned {
        kept.turn_to(disk);
    }
    let turned = turned.then_some(Due::Now);
    // A clock past the year 9999 writes no day a reader would take.
    if !dated(&today) {
        return turned;
    }
    match kept.days.get_mut(&today) {
        Some(low) if used.saturating_add(STEP) <= *low => *low = used,
        Some(_) => {
            let rose = match kept.most.get_mut(&today) {
                Some(high) if used >= high.saturating_add(STEP) => {
                    *high = used;
                    Some(Due::Soon)
                }
                _ => None,
            };
            return turned.or(rose);
        }
        None => {
            kept.days.insert(today.clone(), used);
            kept.most.insert(today.clone(), used);
            kept.days.retain(|day, _| dated(day));
            let past: Vec<String> = kept.days.range(..=today.clone()).map(day_of).collect();
            for day in past.iter().rev().skip(KEPT) {
                kept.days.remove(day);
            }
            // Left by a clock that ran ahead, which may do so again.
            let after = (std::ops::Bound::Excluded(today), std::ops::Bound::Unbounded);
            let ahead: Vec<String> = kept.days.range(after).map(day_of).collect();
            for day in ahead.iter().skip(KEPT) {
                kept.days.remove(day);
            }
            let days = &kept.days;
            kept.most.retain(|day, _| days.contains_key(day));
        }
    }
    Some(Due::Now)
}

/// The day of one of a place's days.
fn day_of((day, _): (&String, &u64)) -> String {
    day.clone()
}

/// Whether `place` may have a day kept at `now`: one kept already, or
/// one there is room for among `PLACES`, made where there's none by
/// letting go of a place `watched` says the guard doesn't watch now,
/// the one whose newest day up to today is oldest and of those the
/// first by its path: a day a clock left after today, or a key that is
/// no day, keeps no place. With every place kept watched still,
/// there's no room: letting one of them go would have it read as new
/// at the next beat and take another's.
pub fn room(least: &mut Least, now: f64, place: &str, watched: &dyn Fn(&str) -> bool) -> bool {
    if least.places.contains_key(place) {
        return true;
    }
    let today = crate::swap::day(now);
    while least.places.len() >= PLACES {
        let newest = |place: &Place| {
            let read = place.days.range(..=today.clone()).map(day_of);
            read.rev().find(|day| dated(day))
        };
        let unwatched = least.places.iter().filter(|(path, _)| !watched(path));
        let Some(stale) = unwatched
            .min_by_key(|(_, place)| newest(place))
            .map(|(path, _)| path.clone())
        else {
            return false;
        };
        least.places.remove(&stale);
    }
    true
}

/// The days up to `today` kept of `disk` in the state folders `states`,
/// the machine's guard's and an account's: those each place kept of
/// that disk which `on` says is on it now, and where more than one
/// kept a day, the least of them, since each read the same disk at
/// moments of its own. A key that isn't written as a day is none.
#[must_use]
pub fn of(disk: u64, states: &[&Path], today: &str, on: impl Fn(&Path) -> Option<u64>) -> Days {
    let mut days = Days::new();
    for state in states {
        for (path, place) in load(state).places {
            let Some(kept) = place.days_on(disk) else {
                continue;
            };
            if on(Path::new(&path)) != Some(disk) {
                continue;
            }
            for (day, least) in kept {
                if !dated(day) || **day > *today {
                    continue;
                }
                let low = days.entry(day.clone()).or_insert(*least);
                *low = (*low).min(*least);
            }
        }
    }
    days
}

/// How long a disk has been past a line, as far as its days say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Since {
    /// The last day its least use was within the line, and how many
    /// days are kept after it, each past the line: it went past it that
    /// day or after, and a day no guard ran isn't among them.
    Within { day: String, after: usize },
    /// No day kept had it within the line: how many days were kept, and
    /// the oldest of them.
    Each { days: usize, oldest: String },
}

/// Since when a disk whose days are `days` has been past `may`, the
/// most a line lets it have in use, or nothing where no day was kept.
/// For a disk that is past the line now: one within it has no since.
#[must_use]
pub fn since(days: &Days, may: u64) -> Option<Since> {
    let within = days.iter().rev().position(|(_, least)| *least <= may);
    if let Some(after) = within {
        let day = days.keys().rev().nth(after)?.clone();
        return Some(Since::Within { day, after });
    }
    let oldest = days.keys().next()?.clone();
    Some(Since::Each {
        days: days.len(),
        oldest,
    })
}

/// A reading of one disk: which it is, asked by `disk` before `space`
/// gives its size and what is free of it and again after, with what it
/// has in use. None where either ask or the measure won't say, or where
/// the two asks differ, as when a mount lands between them: the bytes
/// of one disk would be kept as a day of the other.
pub fn of_one_disk(
    mut disk: impl FnMut() -> Option<u64>,
    space: impl FnOnce() -> Option<(u64, u64)>,
) -> Option<(u64, u64)> {
    let first = disk()?;
    let (total, free) = space()?;
    (disk()? == first).then(|| (first, total.saturating_sub(free)))
}

/// What hears each line a keeper says, where it isn't the guard's log.
pub type Hears = Box<dyn Fn(&str) + Send>;

/// A place a guard watches at a beat and, where both were read of one
/// disk, the disk it is on and what it has in use.
pub type Watched = (PathBuf, Option<(u64, u64)>);

/// Keeps each day's least as a guard's heartbeat calls it.
pub struct Keeper {
    state: PathBuf,
    /// Whether the file is for any account to read, as the machine's
    /// is: an account's guard keeps its own to its account.
    shared: bool,
    /// What the last guard kept and this one has since: none until a
    /// beat with a disk has read the file.
    least: Option<Least>,
    /// When what it holds and the file doesn't is to be written, or
    /// none where the file holds it all. Due now, a write that failed
    /// is tried again at the next beat, changed or not.
    owed: Option<Due>,
    /// When a write was last tried: a day's most that rose waits
    /// `SAVE_EVERY` from then, so a disk too full to take it isn't
    /// asked at every beat.
    tried: Option<f64>,
    /// What last failed, the read or the write, why, and the day it
    /// was said: said once a day for as long as both stand.
    failed: Option<(String, String, String)>,
    /// The day the file first failed to read, while it does.
    unread_since: Option<String>,
    /// Whether it has said that more places are watched than are kept.
    crowded: bool,
    hears: Option<Hears>,
}

impl Keeper {
    /// A keeper writing to the state folder `state`, going on from what
    /// the last guard kept, for any account to read where `shared` and
    /// for its owner alone where not. The file is read at the first
    /// beat with a disk, so a guard that watches none touches nothing.
    #[must_use]
    pub fn new(state: PathBuf, shared: bool) -> Keeper {
        Keeper {
            state,
            shared,
            least: None,
            owed: None,
            tried: None,
            failed: None,
            unread_since: None,
            crowded: false,
            hears: None,
        }
    }

    /// Has each line it says go to `hears` and not the guard's log.
    pub fn heard_by(&mut self, hears: Hears) {
        self.hears = Some(hears);
    }

    fn say(&self, line: &str) {
        match &self.hears {
            Some(hears) => hears(line),
            None => say!("{line}"),
        }
    }

    /// Says that `doing`, the read or the write, failed for `why`, once
    /// a day for as long as it fails so: a disk that is full fails
    /// every beat, a write that fails as the read before it did is
    /// said as its own, and one that fails for weeks stands in each
    /// day's log, not only in the day's the guard started on.
    fn fails(&mut self, now: f64, doing: &str, why: String) {
        let failed = (doing.to_owned(), why, crate::swap::day(now));
        if self.failed.as_ref() != Some(&failed) {
            self.say(&format!("disk-guard: {doing}: {}", failed.1));
            self.failed = Some(failed);
        }
    }

    /// What the last guard kept, or nothing where there is no file. One
    /// that isn't what a guard keeps is said and set aside as `UNREAD`,
    /// whatever was set aside before, and the days start again. One
    /// that can't be read for another reason, as a disk's error, is
    /// left as it is and said, and none: nothing is kept or written
    /// until a beat can read it, since a write would take its days.
    /// Whether such an error passes isn't the guard's to tell: one may
    /// at the next beat, as a guard out of handles for one, so the day
    /// it begins it is said as tried again, and only on a day after is
    /// it said with the way out, which costs the days the file holds:
    /// its owner moves it aside. That it fails no longer is said too,
    /// whether the file reads or is gone.
    fn kept(&mut self, now: f64) -> Option<Least> {
        let file = self.state.join(FILE);
        let error = match read(&self.state) {
            Ok(least) => {
                if self.unread_since.take().is_some() {
                    let reads = format!("disk-guard: reading {} fails", file.display());
                    self.say(&format!(
                        "{reads} no longer, so each disk's days are kept again"
                    ));
                }
                return Some(least);
            }
            Err(error) => error,
        };
        if error.kind() != std::io::ErrorKind::InvalidData {
            let today = crate::swap::day(now);
            let since = self.unread_since.get_or_insert_with(|| today.clone());
            let unread = if *since == today {
                format!(
                    "reading {}, so no day is kept until it reads, which is tried again \
                     at each beat",
                    file.display()
                )
            } else {
                format!(
                    "reading {}, as since {since}, so no day is kept until it reads, or \
                     is moved aside for the days to start again",
                    file.display()
                )
            };
            self.fails(now, &unread, error.to_string());
            return None;
        }
        let aside = self.state.join(UNREAD);
        let set_aside = match std::fs::rename(&file, &aside) {
            Ok(()) => format!("set aside as {}", aside.display()),
            Err(error) => format!("written over, since it can't be set aside: {error}"),
        };
        self.say(&format!(
            "disk-guard: {} won't read, so each disk's days start again and it's \
             {set_aside}: {error}",
            file.display()
        ));
        Some(Least::default())
    }

    /// Keeps what each of `disks` had in use at `now`, each given as the
    /// place watched and, where both were read, its disk and its bytes,
    /// where it's a day's least. A place that wasn't read is watched
    /// all the same, so it keeps its room. A place whose path isn't
    /// text has no days kept, since the file names each by its path,
    /// nor one past the `PLACES` a guard may watch at once, which is
    /// said once.
    pub fn beat(&mut self, now: f64, disks: impl IntoIterator<Item = Watched>) {
        let disks: Vec<(String, Option<(u64, u64)>)> = disks
            .into_iter()
            .filter_map(|(place, read)| Some((place.to_str()?.to_owned(), read)))
            .collect();
        if self.least.is_none() && disks.iter().any(|(_, read)| read.is_some()) {
            self.least = self.kept(now);
        }
        // Taken out for the beat, so what it says can be said beside.
        if let Some(mut least) = self.least.take() {
            self.keep(&mut least, now, &disks);
            self.least = Some(least);
        }
    }

    /// Keeps what `disks` say at `now` in `least`, and writes it where
    /// a least, a day or a disk changed or the last such write failed,
    /// and a most that rose with it or `SAVE_EVERY` from the last write
    /// tried.
    fn keep(&mut self, least: &mut Least, now: f64, disks: &[(String, Option<(u64, u64)>)]) {
        let watched = |path: &str| disks.iter().any(|(place, _)| place == path);
        let mut unkept = Vec::new();
        // Whether a place with no day kept went unread: where it would
        // have had no room, it is one past those kept, and the guard is
        // as crowded as it was.
        let mut unread = false;
        for (place, read) in disks {
            let Some((disk, used)) = read else {
                unread |= !least.places.contains_key(place);
                continue;
            };
            if room(least, now, place, &watched) {
                self.owed = self.owed.max(note(least, now, place, *disk, *used));
            } else {
                unkept.push(place);
            }
        }
        if let Some(place) = unkept.first().filter(|_| !self.crowded) {
            self.say(&format!(
                "disk-guard: more than {PLACES} places are watched at once, so no day's \
                 least is kept of {} of them, {place} the first",
                unkept.len()
            ));
        }
        // No room: each place kept is watched still.
        let full = least.places.keys().all(|path| watched(path));
        self.crowded = !unkept.is_empty() || (self.crowded && unread && full);
        // A clock set back writes too, rather than wait out the time
        // it was set back by.
        let waited = self
            .tried
            .is_none_or(|at| now - at >= SAVE_EVERY || now < at);
        let due = match self.owed {
            Some(Due::Now) => true,
            Some(Due::Soon) => waited,
            None => false,
        };
        if !due {
            return;
        }
        self.tried = Some(now);
        // Unflushed: this is the heartbeat's thread, and a flush on a
        // disk that's filling waits behind whatever fills it. A least
        // a machine that stops takes with it is read again at the next
        // beat, for today, and a most it takes is the day's most less
        // what rose since the last write; a file it leaves that won't
        // read is said.
        let file = self.state.join(FILE);
        let written = if self.shared {
            state::share_unflushed(&file, least)
        } else {
            state::save_unflushed(&file, least)
        };
        match written {
            Ok(()) => {
                self.owed = None;
                self.failed = None;
            }
            Err(error) => self.fails(now, "keeping each disk's least use", error.to_string()),
        }
    }
}
