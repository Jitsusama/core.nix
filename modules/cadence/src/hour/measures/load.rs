//! How loaded the machine was this hour, minute by minute, as three lines
//! with an owner each. One line used to hold the whole machine to
//! velocity's limits of 25 November, so the agents' work io.cost holds
//! behind Joel on purpose read as the laptop stuck, 60 minutes of 60 for
//! hours while his own slices waited a fraction of a percent (J3CCRG's
//! disk research, 30 November). Now:
//!
//! - Joel slowed: minutes his apps or his desktop waited on a CPU, memory
//!   or the disk past 2% of the minute. His apps are his own units in
//!   app.slice, not the hourly test call or an agent's pi in there. Each
//!   wait past it is said with the minute of its worst, in UTC as
//!   lag-watch's windows are dated: on 6 December the one minute an hour
//!   counted was read as three others before its windows were read.
//! - The agents held with room: of the time the agents' work (pi itself,
//!   the commands it runs, and Nix's builds) waited on the disk, the share
//!   it waited while the drive had room, which holding it back can't
//!   explain. Its CPU waits aren't judged here, as the research's target
//!   speaks of the drive alone: the commands and builds are kept to the
//!   efficient cores, so idle CPUs elsewhere are no room of theirs, and
//!   pi itself, held to no cores, slowing Joel shows in the first line.
//! - The drive slow: of the minutes busy enough to tell, the share in
//!   which the drive itself, never a layer over it, took over 3 ms a read
//!   on average. One slow minute never trips it (16V6F4's ruling, 30
//!   November): where it alone would, the hour is unread.
//!
//! The memory left is no longer judged: it forecasts a hurt rather than
//! being one. Joel's slices stalling on memory are in the first line, and
//! a program killed for memory is counted by the day (WCJQSG, 30
//! November). lag-watch keeps a window every ten seconds; six of them
//! make each minute judged here.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::Timestamp;
use serde_json::Value;

use super::super::lines::figure;
use super::super::records::tail;
use super::{Class, Measure};

/// Joel slowed, by its key from one hour to the next.
pub const SLOWED: &str = "joel-slowed";

/// The agents held with room, by its key.
pub const HELD: &str = "agents-held-with-room";

/// The drive slow, by its key.
pub const DRIVE: &str = "drive-slow";

/// Minutes Joel may be slowed in an hour: none, as "under 2% of every
/// minute" asks.
pub const SLOWED_TARGET: f64 = 0.0;

/// The share of the work's waiting that may fall while there was room,
/// in percent: under a fifth, from 61% on 30 November.
pub const HELD_TARGET: f64 = 20.0;

/// The share of busy minutes the drive may be slow in, in percent: past
/// when over one in twenty, so exactly one in twenty is within (16V6F4's
/// ruling, 30 November, on J3CCRG's "slow in fewer than one minute in
/// twenty"), judged among the minutes busy enough to tell rather than
/// the whole hour, so a quiet hour can't hide slow minutes behind idle
/// ones.
pub const DRIVE_TARGET: f64 = 5.0;

/// The fewest slow minutes that may pass the line: a single one never
/// trips it, however few minutes were busy, while two of two do (16V6F4's
/// ruling, 30 November).
const DRIVE_FEWEST: usize = 2;

/// Who watches Joel slowed and the drive: 16V6F4, which said yes on 30
/// November.
pub const MACHINE_OWNER: &str = "16V6F4";

/// Who answers for the work held with room: the jobs queue's keeper, who
/// took it on 30 November.
const HELD_OWNER: &str = "1OGSE7";

/// Where lag-watch keeps its windows, a file a day by the UTC date.
const FOLDER: &str = "lag-watch";

/// How much of a day's file is read from its end: an hour's 360 windows
/// with room over, so a long day isn't read whole.
const READ: u64 = 4 << 20;

/// Minutes an hour must have whole to be judged: three quarters, so a
/// few missed windows are forgiven and an hour mostly unwatched, asleep
/// or with lag-watch stopped, is said unread rather than passing.
const READ_ENOUGH: usize = 45;

/// Seconds of windows that make a minute watched.
const WATCHED: f64 = 30.0;

/// The most of a minute Joel's slices may wait, in percent.
const HIS_MOST: f64 = 2.0;

/// What lag-watch keeps the stall of Joel's own units in app.slice under,
/// read for his apps in place of the slice's: the slice's own counted the
/// hourly test call, waiting for a CPU at :35, as him, 27 of 55 such
/// minutes on 1 December (16V6F4). A window kept before it was written
/// reads the slice's.
const HIS_APPS: &str = "app-his";

/// Joel's slices and what each waits on, as lag-watch names them, with
/// what the card calls it.
const HIS: [(&str, &str, &str); 6] = [
    ("app", "cpu_some", "his apps waiting for a CPU"),
    ("app", "memory_some", "his apps waiting on memory"),
    ("app", "io_some", "his apps waiting on the disk"),
    ("session", "cpu_some", "his desktop waiting for a CPU"),
    ("session", "memory_some", "his desktop waiting on memory"),
    ("session", "io_some", "his desktop waiting on the disk"),
];

/// The slices holding the agents' work: the commands they run, Nix's
/// builds, and pi itself. Each counts where it's read: a slice with
/// nothing in it has no cgroup to read, and waited nothing. A window
/// with the drive's reading is read for them, since lag-watch reads the
/// slices whenever it reads the drive. Nix's builds are mostly the
/// agents', but the daemon
/// runs every build in build.slice, so one Joel starts counts too. The
/// rest of Joel's own work is left out: his daemons in
/// background.slice, and his terminal's in jobs-awaited.slice, so the
/// agents' commands are read from jobs-work.slice rather than jobs.slice
/// whole, beside their timed work in jobs-timed.slice and the work other
/// sessions wait on in shared.slice. A command pi just started waits in
/// jobs.service until the sorter moves it, a moment that goes uncounted.
const WORK: [&str; 5] = ["jobs-work", "jobs-timed", "shared", "build", "agents"];

/// Seconds the work must wait on the disk in an hour for its share to
/// tell anything: a minute of it wholly stalled. Less is noise, as a
/// fraction of a second all waited with room would read 100%, so such
/// an hour is unread: neither past nor back within, so a quiet night
/// neither asks the owner nor closes the ask.
const HELD_FLOOR: f64 = 60.0;

/// The drive has room while io.cost reckons under half its time used and
/// lets it run at full rate or more, so it isn't missing its latency goal.
const ROOM_USED: f64 = 0.5;
const ROOM_VRATE: f64 = 100.0;

/// Reads a minute must hold for its mean to tell the drive slow: fewer
/// are noise (J3CCRG's guard).
const BUSY_READS: u64 = 1_000;

/// A busy minute's mean read past which the drive is slow, in ms: on 30
/// November its fast minutes read 0.97 ms on average and none passed 3,
/// while its slow ones read 3.2 to 8.8.
const SLOW_MS: f64 = 3.0;

/// How long the work waited on the disk, weighted by each window's
/// length: all of it, and that while the drive had room.
#[derive(Default)]
struct Held {
    disk: f64,
    room: f64,
}

/// One minute's windows.
#[derive(Default)]
struct Minute {
    /// Which minute, counted from 1970.
    at: i64,
    seconds: f64,
    /// Each of Joel's waits weighted by its window's length, and how long
    /// it was read.
    his: [f64; HIS.len()],
    his_read: [f64; HIS.len()],
    held: Held,
    /// How long the work and its room were read.
    held_read: f64,
    reads: u64,
    read_ms: u64,
    /// How long the drive was read.
    drive_read: f64,
}

impl Minute {
    fn add(&mut self, window: &Value, seconds: f64) {
        self.seconds += seconds;
        let stalls = &window["stalls"];
        for (i, (group, field, _)) in HIS.iter().enumerate() {
            // His own units' stall in app.slice, where lag-watch keeps one,
            // leaves out the hourly test call and agents' pis in there.
            let own = if *group == "app" && stalls[HIS_APPS].is_object() {
                HIS_APPS
            } else {
                group
            };
            if let Some(share) = stalls[own][field].as_f64() {
                self.his[i] += share * seconds;
                self.his_read[i] += seconds;
            }
        }
        let drive = &window["drive"];
        let room = drive["used"]
            .as_f64()
            .zip(drive["vrate"].as_f64())
            .map(|(used, vrate)| used < ROOM_USED && vrate >= ROOM_VRATE);
        if let Some(room) = room {
            let disk = WORK
                .iter()
                .filter_map(|group| stalls[group]["io_full"].as_f64())
                .sum::<f64>()
                * seconds;
            self.held.disk += disk;
            if room {
                self.held.room += disk;
            }
            self.held_read += seconds;
        }
        if let (Some(reads), Some(read_ms)) = (drive["reads"].as_u64(), drive["read_ms"].as_u64()) {
            self.reads += reads;
            self.read_ms += read_ms;
            self.drive_read += seconds;
        }
    }

    fn watched(&self) -> bool {
        self.seconds >= WATCHED
    }

    /// Each of Joel's waits as a share of the minute, or none for one read
    /// in under half of it.
    fn his_shares(&self) -> [Option<f64>; HIS.len()] {
        std::array::from_fn(|i| {
            (self.his_read[i] >= self.seconds / 2.0).then(|| self.his[i] / self.his_read[i])
        })
    }

    /// The drive's mean read in the minute, in ms, where it was read for
    /// most of it and busy enough to tell.
    fn mean_read_ms(&self) -> Option<f64> {
        (self.drive_read >= self.seconds / 2.0 && self.reads >= BUSY_READS)
            .then(|| count(self.read_ms) / count(self.reads))
    }
}

/// A tally as a float, exact up to u32's top and held there, far past any
/// minute's reads or milliseconds; a cast would want a lint turned off.
fn count(n: u64) -> f64 {
    u32::try_from(n).map_or(f64::from(u32::MAX), f64::from)
}

/// The hour to `now` judged from lag-watch's windows beside `state_home`.
#[must_use]
pub fn hour(state_home: &Path, now: i64) -> [Measure; 3] {
    load(&read(state_home, now), now)
}

/// lag-watch's windows in the hour to `now`, from the end of each day's
/// file the hour touches, today's and, early in the day, yesterday's.
#[must_use]
pub fn read(state_home: &Path, now: i64) -> String {
    let mut days: Vec<String> = [now - 3600, now]
        .iter()
        .filter_map(|&at| Timestamp::from_second(at).ok())
        .map(|at| at.strftime("%Y-%m-%d").to_string())
        .collect();
    days.dedup();
    let folder = state_home.join(FOLDER);
    days.iter()
        .filter_map(|day| tail(&folder.join(format!("{day}.jsonl")), READ))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The hour to `now` judged from lag-watch's windows in `text`, as its
/// three lines. A window is put in the minute it ended in, so six make
/// one; a line with fewer than `READ_ENOUGH` minutes read for it is said
/// unread, naming what fell short, and never judged.
#[must_use]
pub fn load(text: &str, now: i64) -> [Measure; 3] {
    let mut minutes: BTreeMap<i64, Minute> = BTreeMap::new();
    for line in text.lines() {
        let Ok(window) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(ended) = window["ended"].as_i64() else {
            continue;
        };
        let seconds = window["seconds"].as_f64().unwrap_or(0.0);
        if ended <= now - 3600 || ended > now || seconds <= 0.0 {
            continue;
        }
        let at = ended.div_euclid(60);
        minutes
            .entry(at)
            .or_insert_with(|| Minute {
                at,
                ..Minute::default()
            })
            .add(&window, seconds);
    }
    let watched: Vec<&Minute> = minutes.values().filter(|m| m.watched()).collect();
    [slowed(&watched), held(&watched), drive(&watched)]
}

/// A line of `class` read from too little of the hour, unjudged and
/// saying `why`.
fn unread(key: &str, class: Class, says: &str, owner: &str, why: &str) -> Measure {
    Measure {
        key: key.to_owned(),
        class,
        says: format!("{says}, unread: {why}"),
        now: 0.0,
        target: None,
        owner: owner.to_owned(),
        behind: Vec::new(),
    }
}

/// Why an hour with `read` of its `watched` minutes read for `what` can't
/// be judged, or none when it can.
fn short(watched: usize, read: usize, what: &str) -> Option<String> {
    if watched < READ_ENOUGH {
        return Some(format!("{watched} of 60 minutes watched by lag-watch"));
    }
    (read < READ_ENOUGH).then(|| format!("{what} read in {read} of 60 minutes"))
}

/// The minute `at`, counted from 1970, as its hour and minute in UTC.
fn clock(at: i64) -> String {
    Timestamp::from_second(at.saturating_mul(60)).map_or_else(
        |_| "a minute out of range".to_owned(),
        |at| at.strftime("%H:%MZ").to_string(),
    )
}

/// Minutes Joel's apps or desktop waited past `HIS_MOST`, each wait past
/// it named under them with its minutes, its worst and the first minute
/// it was that bad.
fn slowed(watched: &[&Minute]) -> Measure {
    const SAYS: &str = "minutes his apps or desktop waited past 2%, this hour";
    let shares: Vec<[Option<f64>; HIS.len()]> = watched.iter().map(|m| m.his_shares()).collect();
    let (fewest, i) = (0..HIS.len())
        .map(|i| (shares.iter().filter(|s| s[i].is_some()).count(), i))
        .min()
        .unwrap_or((0, 0));
    if let Some(why) = short(watched.len(), fewest, HIS[i].2) {
        return unread(SLOWED, Class::Apps, SAYS, MACHINE_OWNER, &why);
    }
    let mut past = [(0_u32, 0.0_f64, 0_i64); HIS.len()];
    let mut over = 0_u32;
    for (minute, each) in watched.iter().zip(&shares) {
        let mut any = false;
        for (i, share) in each.iter().enumerate() {
            if let Some(share) = share.filter(|&share| share > HIS_MOST) {
                let (spent, worst, at) = past[i];
                past[i] = if share > worst {
                    (spent + 1, share, minute.at)
                } else {
                    (spent + 1, worst, at)
                };
                any = true;
            }
        }
        over += u32::from(any);
    }
    let mut behind: Vec<(u32, String)> = HIS
        .iter()
        .zip(past)
        .filter(|(_, (spent, _, _))| *spent > 0)
        .map(|((_, _, said), (spent, worst, at))| {
            let line = format!(
                "{said} over {}%: {spent} min, worst {}% at {}",
                figure(HIS_MOST),
                figure(worst),
                clock(at)
            );
            (spent, line)
        })
        .collect();
    behind.sort_by_key(|a| std::cmp::Reverse(a.0));
    Measure {
        key: SLOWED.to_owned(),
        class: Class::Apps,
        says: SAYS.to_owned(),
        now: f64::from(over),
        target: Some(SLOWED_TARGET),
        owner: MACHINE_OWNER.to_owned(),
        behind: behind.into_iter().map(|(_, line)| line).collect(),
    }
}

/// A part of a whole, in percent; nought of nothing.
fn percent(part: f64, whole: f64) -> f64 {
    if whole > 0.0 {
        part / whole * 100.0
    } else {
        0.0
    }
}

/// The share of the work's waiting on the disk that fell while the drive
/// had room, in percent, with how long it waited. Filed with shipping, as
/// work landing later, so it's asked of its owner like any line there but
/// never leads the drag over his own apps.
fn held(watched: &[&Minute]) -> Measure {
    const SAYS: &str = "% of the agents' disk waiting held while the drive had room, this hour";
    let read: Vec<&&Minute> = watched
        .iter()
        .filter(|m| m.held_read >= m.seconds / 2.0)
        .collect();
    let what = "the drive io.cost paces and the agents' work";
    if let Some(why) = short(watched.len(), read.len(), what) {
        return unread(HELD, Class::Ship, SAYS, HELD_OWNER, &why);
    }
    let (disk, room) = read.iter().fold((0.0, 0.0), |(disk, room), m| {
        (disk + m.held.disk, room + m.held.room)
    });
    // Each wait is a share of its window in percent, weighted by the
    // window's seconds, so a hundredth of it is seconds waited.
    let behind = vec![format!(
        "{} s waited on the disk, {} s of it with room",
        figure(disk / 100.0),
        figure(room / 100.0)
    )];
    if disk / 100.0 < HELD_FLOOR {
        let why = format!(
            "{} s waited on the disk, too little to tell under {} s",
            figure(disk / 100.0),
            figure(HELD_FLOOR)
        );
        return Measure {
            behind,
            ..unread(HELD, Class::Ship, SAYS, HELD_OWNER, &why)
        };
    }
    Measure {
        key: HELD.to_owned(),
        class: Class::Ship,
        says: SAYS.to_owned(),
        now: percent(room, disk),
        target: Some(HELD_TARGET),
        owner: HELD_OWNER.to_owned(),
        behind,
    }
}

/// The share of busy minutes whose mean read on the drive itself passed
/// `SLOW_MS`, with how many were busy and slow and the slowest; unread
/// when fewer than `DRIVE_FEWEST` slow minutes alone would pass it.
fn drive(watched: &[&Minute]) -> Measure {
    const SAYS: &str = "% of busy minutes the drive took over 3 ms a read, this hour";
    let read = watched
        .iter()
        .filter(|m| m.drive_read >= m.seconds / 2.0)
        .count();
    if let Some(why) = short(watched.len(), read, "the drive io.cost paces") {
        return unread(DRIVE, Class::Apps, SAYS, MACHINE_OWNER, &why);
    }
    let busy: Vec<f64> = watched.iter().filter_map(|m| m.mean_read_ms()).collect();
    let slow = busy.iter().filter(|&&ms| ms > SLOW_MS).count();
    let mut behind = vec![format!(
        "{} of {read} minutes busy enough to tell, {BUSY_READS} reads or more",
        busy.len()
    )];
    let Some(slowest) = busy.iter().copied().reduce(f64::max) else {
        // An idle hour witnesses nothing of the drive, so it's unread
        // rather than back within, closing no ask.
        let why = format!("no minute busy enough to tell, {BUSY_READS} reads or more");
        return unread(DRIVE, Class::Apps, SAYS, MACHINE_OWNER, &why);
    };
    behind.push(format!(
        "{slow} slow, slowest {} ms a read",
        figure(slowest)
    ));
    let minutes = |n: usize| f64::from(u32::try_from(n).unwrap_or(u32::MAX));
    let now = percent(minutes(slow), minutes(busy.len()));
    if slow < DRIVE_FEWEST && now > DRIVE_TARGET {
        // A lone slow minute among few busy ones would pass the share by
        // itself, which the ruling forbids, yet it witnesses the drive
        // slow, so it can't close an ask as back within either.
        let why = format!(
            "{slow} slow of {} busy minutes, and one alone neither trips the line \
             nor shows it back",
            busy.len()
        );
        return Measure {
            behind,
            ..unread(DRIVE, Class::Apps, SAYS, MACHINE_OWNER, &why)
        };
    }
    Measure {
        key: DRIVE.to_owned(),
        class: Class::Apps,
        says: SAYS.to_owned(),
        now,
        target: Some(DRIVE_TARGET),
        owner: MACHINE_OWNER.to_owned(),
        behind,
    }
}

#[cfg(test)]
mod tests;
