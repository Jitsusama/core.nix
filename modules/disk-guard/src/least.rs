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
//! where its first reading was kept with one, and a day is begun with
//! one only where the place has an earlier day kept of that disk and
//! didn't turn to it at that beat. So a day begun under an earlier
//! guard has none, nor a place's first day, nor a day begun again
//! partway, as after a turn that let its days go, a file set aside or
//! a place let go for another's room and watched again: a most of the
//! beats since would read as the whole day's, and say a day never
//! went over a line it did. It changes no line a disk is held to:
//! nothing reads it but whoever asks how high a day went.
//!
//! A rise alone waits for the next write, or `SAVE_EVERY` from the
//! last, unless it stands `FAR` over what the file holds, which is
//! written at that beat while the last write tried landed. So a guard
//! that stops, however it is stopped, takes less than `FAR` of a
//! day's most with it where its writes landed, and all that rose
//! since the last that did where they didn't, as on a disk with no
//! room, which is asked for a most no more than each `SAVE_EVERY`. A
//! most leaves out, too, what no beat read: a day a guard wasn't
//! running for part of, and the beats of an earlier guard gone back
//! to and forward from within one day, which raise no most. And two
//! mosts say more than they read: a day begun by the guard before
//! this rule keeps the most it was begun with until the day is let
//! go, whatever began it, and a day kept before today under a clock
//! that read behind stands as an earlier day does, so a place first
//! watched so begins its first real day with one.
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
use std::path::Path;

mod keeper;

pub use keeper::{Hears, Keeper, Watched};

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

/// The longest a day's most that rose goes unwritten: as often as
/// what each disk was written is saved, so a disk that fills has
/// whoever watches the files a guard keeps read no more than one that
/// is written does.
pub const SAVE_EVERY: f64 = crate::written::SAVE_EVERY;

/// How far over the most the file holds of a day a rise is written at
/// its beat, without waiting: what a guard that stops may take of a
/// day's most with it. Whoever watches the files a guard keeps reads
/// every disk again once one moved a tenth of this, so the write of a
/// rise this far costs it one read more at most, where it lands after
/// the look that read the move, and none on a disk that goes on
/// filling.
pub const FAR: u64 = 1 << 30;

/// When what a reading changed is to be written, the sooner the
/// greater.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Due {
    /// With the next write, or `SAVE_EVERY` from the last: a day's
    /// most that rose, and nothing else.
    Soon,
    /// At this beat, and at each after it until a write lands: a
    /// day's least, a new day or another disk.
    Now,
}

/// One disk's use in bytes, a day's least or its most, by the day in
/// UTC as `2026-12-09`.
pub type Days = BTreeMap<String, u64>;

/// What a later guard keeps beside what this one knows, written back
/// as it was read, so going back a release loses none of it: beside a
/// place's days it goes with them, set by and taken up as they are,
/// and is let go where they are.
pub type Rest = BTreeMap<String, serde_json::Value>;

/// The days kept of a place on a disk it has since been read off.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SetAside", into = "SetAside")]
pub struct Earlier {
    pub disk: u64,
    pub days: Days,
    /// The most it had in use on each of those days a guard that
    /// keeps a day's most read it.
    pub most: Days,
    pub rest: Rest,
}

/// Days set by as the file holds them: their most is read as a
/// place's is, so one in another shape goes with the days it stands
/// beside, to a disk's days set by and back, and reads at each end.
#[derive(Serialize, Deserialize)]
struct SetAside {
    disk: u64,
    #[serde(default)]
    days: Days,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    most: Option<serde_json::Value>,
    #[serde(flatten)]
    rest: Rest,
}

impl From<SetAside> for Earlier {
    fn from(mut file: SetAside) -> Earlier {
        Earlier {
            disk: file.disk,
            days: file.days,
            most: most_read(file.most, &mut file.rest),
            rest: file.rest,
        }
    }
}

impl From<Earlier> for SetAside {
    fn from(mut kept: Earlier) -> SetAside {
        SetAside {
            disk: kept.disk,
            days: kept.days,
            most: most_written(kept.most, &mut kept.rest),
            rest: kept.rest,
        }
    }
}

/// The most a file holds of some days, where it is one this guard
/// reads: whole numbers by the day. Anything else is kept in `rest`
/// under its name, to be written back as it was read. A key that is
/// no day makes it another shape too, since a new day lets go of
/// every most without a day kept, and this guard's own would be
/// written where a later guard's stood. A null is none kept, as no
/// most at all is, and this guard keeps its own in its place.
fn most_read(most: Option<serde_json::Value>, rest: &mut Rest) -> Days {
    let Some(most) = most else {
        return Days::new();
    };
    match Days::deserialize(&most) {
        Ok(days) if days.keys().all(|day| dated(day)) => days,
        _ => {
            rest.insert(MOST.to_owned(), most);
            Days::new()
        }
    }
}

/// What a file is to hold as the most of some days: what was kept in
/// `rest` as read in another shape, and otherwise `most`, where it
/// has any.
fn most_written(most: Days, rest: &mut Rest) -> Option<serde_json::Value> {
    if let Some(unread) = rest.remove(MOST) {
        return Some(unread);
    }
    let days = most.into_iter().map(|(day, used)| (day, used.into()));
    let days: serde_json::Map<String, serde_json::Value> = days.collect();
    (!days.is_empty()).then_some(serde_json::Value::Object(days))
}

/// The name a place's days' most goes by in the file.
const MOST: &str = "most";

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
/// by, whose list takes its name. Its days' most is read so too
/// (`most_read`): one in another shape is kept beside the place and
/// written back as it was read, and for as long as it stands this
/// guard keeps no most of the place, rather than write its own shape
/// over a later guard's. It stands until a guard that reads it writes
/// another, or the place turns to a disk that lets its days go.
#[derive(Serialize, Deserialize)]
struct Written {
    disk: u64,
    #[serde(default)]
    days: Days,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    most: Option<serde_json::Value>,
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
    fn from(mut file: Written) -> Place {
        let mut place = Place {
            disk: file.disk,
            days: file.days,
            most: most_read(file.most, &mut file.rest),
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
        let most = most_written(place.most, &mut rest);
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
            most,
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
    /// Whether the file keeps a most of it in a shape this guard
    /// can't read, so that it gains none of this guard's.
    #[must_use]
    pub fn most_unread(&self) -> bool {
        self.rest.contains_key(MOST)
    }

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
/// under the day's least, and as the day's most where it rises `STEP`
/// over the most kept of it, or is the first of a day begun where the
/// days before were read: the place has an earlier day kept of this
/// disk, didn't turn to it at this beat, and has no most kept in a
/// shape this guard can't read. A day whose least stands with no most
/// gains none, and a day let go takes its most with it. A place on
/// another disk than its days were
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
            // Only a day begun where the days before it were read: one
            // begun partway would say its most of the beats since.
            let earlier = kept.days.range(..today.clone()).any(|(day, _)| dated(day));
            let whole = earlier && turned.is_none() && !kept.most_unread();
            kept.days.insert(today.clone(), used);
            if whole {
                kept.most.insert(today.clone(), used);
            }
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
