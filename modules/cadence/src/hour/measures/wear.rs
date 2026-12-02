//! The drive's wear, from each NVMe drive's own health log as UDisks2
//! reads it: how much of its rated life the drive says it has used, and
//! how much was written to it in the last day. On 1 December one laptop's
//! 1 TB drive said 10% used at 164 TB written, about 16 TB a percent, and
//! took 155 GB in a busy hour, so its writes, not its age, are what spend
//! it. The day's writes are on the card the day a writer starts, where the
//! share used moves a percent in a fortnight at that rate.
//!
//! A day's writes need the total a day before, so each hour keeps its
//! reading in cadence's folder and judges against the one 23 to 25 hours
//! old. With none, as on the first day or after a missed read, or with a
//! drive the old reading doesn't have, the day is unread, never nought.
//! A reading is dated when UDisks2 last read the drive's log, which it
//! keeps between reads, and one whose log is an hour old is unread too.

use crate::card::one_line;
use crate::whole::write_whole;
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::{Class, Measure, unread};

/// The share of its rated life the most worn drive says it has used.
pub const WORN: &str = "drive-worn";

/// The terabytes written to the drives in the last day.
pub const WRITTEN: &str = "drive-written";

/// The most a drive may say it has used, in percent: past it, the drive
/// is near the end its maker rates it for, with time left to replace it.
pub const WORN_TARGET: f64 = 80.0;

/// The most the drives may be written in a day together, in terabytes:
/// what spends a 1 TB drive's rated life in five years, at the 16 TB a
/// percent one read on 1 December. It is one drive's budget, as each
/// laptop has one NVMe drive; a second would share it.
pub const WRITTEN_TARGET: f64 = 0.9;

/// Who keeps the machine's drive, and moves its writers.
const OWNER: &str = "16V6F4";

/// The readings kept from one hour to the next, in cadence's folder.
pub const KEPT: &str = "drive-written.jsonl";

/// Where a kept file that can't be read is set aside, so the day's
/// readings start again rather than staying unread for good.
pub const SET_ASIDE: &str = "drive-written.jsonl.unreadable";

/// How old the reading a day's writes are judged against may be, in
/// seconds: an hour either side of a day, so an hour run late still reads.
const DAY_FROM: i64 = 23 * 3600;
const DAY_TO: i64 = 25 * 3600;

/// How long each call to UDisks2 may take before the drives read as
/// unread, as every reading of the hour waits on it in turn.
const READ_WITHIN: Duration = Duration::from_secs(30);

const UDISKS: &str = "org.freedesktop.UDisks2";
const CONTROLLER: &str = "org.freedesktop.UDisks2.NVMe.Controller";
const DRIVE: &str = "org.freedesktop.UDisks2.Drive";

const WORN_SAYS: &str = "percent of its rated life the most worn drive says it has used";
const WRITTEN_SAYS: &str = "TB written to the drives in the last day";

/// How old a drive's health log may be, in seconds, before the drives
/// read as unread: UDisks2 hands back the log it last read and says when
/// in `SmartUpdated`, 0 where it never has. One laptop's read it again
/// every 600 s through 1 December's afternoon, so an hour is six reads
/// missed.
const FRESH_WITHIN: i64 = 3600;

/// How old a kept reading may be and still be judged: a day's writes are
/// judged from when the oldest log was read, up to `FRESH_WITHIN` before
/// the hour, against a reading up to `DAY_TO` before that.
const KEPT_FOR: i64 = DAY_TO + FRESH_WITHIN;

/// One drive's health, as its log says it: its serial, the share of its
/// life used, the bytes ever written to it and when UDisks2 read the log.
#[derive(Debug, Clone, PartialEq)]
pub struct Drive {
    pub serial: String,
    pub worn: f64,
    pub written: u64,
    pub updated: i64,
}

/// The hour's two measures, keeping this hour's reading beside the last
/// day's in `folder` when `keeps`, as only the hour that files does: a
/// look by hand keeps nothing.
#[must_use]
pub fn hour(folder: &Path, now: i64, keeps: bool) -> [Measure; 2] {
    hour_of(folder, now, keeps, read)
}

/// `hour`, with the drives as `drives` reads them.
fn hour_of(
    folder: &Path,
    now: i64,
    keeps: bool,
    drives: impl FnOnce() -> Option<Vec<Drive>>,
) -> [Measure; 2] {
    let file = folder.join(KEPT);
    let (kept, keeps) = match fs::read_to_string(&file) {
        Ok(kept) => (kept, keeps),
        // None kept yet, as in the first hour: the day reads unread.
        Err(e) if e.kind() == ErrorKind::NotFound => (String::new(), keeps),
        // Kept but unreadable: set aside, not written over, and judged
        // as a first hour is, so a day on the readings read again.
        Err(e) if keeps => match fs::rename(&file, folder.join(SET_ASIDE)) {
            Ok(()) => {
                eprintln!("cadence: the drives' kept reading didn't read, so set aside: {e}");
                (String::new(), true)
            }
            Err(moved) => {
                eprintln!("cadence: the drives' kept reading didn't read ({e}) or move: {moved}");
                (String::new(), false)
            }
        },
        Err(e) => {
            eprintln!("cadence: reading the drives' kept reading: {e}");
            (String::new(), false)
        }
    };
    let (measures, keep) = judged(drives().as_deref(), &kept, now);
    if !keeps {
        return measures;
    }
    if let Err(e) = write_whole(&file, &keep) {
        eprintln!("cadence: keeping the drives' reading: {e}");
    }
    measures
}

/// Each NVMe drive UDisks2 holds, or none when any of them can't be read,
/// so a drive missed isn't counted as written nothing.
fn read() -> Option<Vec<Drive>> {
    let objects = busctl(&[
        "/org/freedesktop/UDisks2",
        "org.freedesktop.DBus.ObjectManager",
        "GetManagedObjects",
    ])?;
    controllers(&objects)
        .into_iter()
        .map(|(path, serial, updated)| {
            // Never a prompt on the screen: a call polkit would ask about
            // fails, and the drives read as unread.
            let said = busctl(&[
                &path,
                CONTROLLER,
                "SmartGetAttributes",
                "a{sv}",
                "1",
                "auth.no_user_interaction",
                "b",
                "true",
            ])?;
            let drive = health(&said, serial, updated);
            if drive.is_none() {
                eprintln!("cadence: {path}'s health log gave no share used or bytes written");
            }
            drive
        })
        .collect()
}

/// What busctl prints for a call to UDisks2 on the system bus, as json,
/// or none when it fails or takes past `READ_WITHIN`.
fn busctl(call: &[&str]) -> Option<String> {
    let mut args = vec!["--system", "--json=short", "call", UDISKS];
    args.extend_from_slice(call);
    crate::watch::down::answer("busctl", &args, READ_WITHIN)
        .inspect_err(|e| eprintln!("cadence: UDisks2's drives: {e}"))
        .ok()
}

/// Each object with an NVMe controller in UDisks2's managed objects, by
/// its path, with its drive's serial on one line, or its path where the
/// serial is unsaid, blank or another drive's too, so two drives aren't
/// kept as one, and when its log was last read, 0 where it doesn't say.
#[must_use]
pub fn controllers(objects: &str) -> Vec<(String, String, i64)> {
    let Ok(said) = serde_json::from_str::<Value>(objects) else {
        return Vec::new();
    };
    let Some(objects) = said["data"][0].as_object() else {
        return Vec::new();
    };
    let found: Vec<_> = objects
        .iter()
        .filter(|(_, faces)| faces.get(CONTROLLER).is_some())
        .map(|(path, faces)| {
            let serial = faces[DRIVE]["Serial"]["data"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map_or_else(|| path.clone(), one_line);
            let updated = faces[CONTROLLER]["SmartUpdated"]["data"].as_i64();
            // Unsaid reads as never updated, so the drives read as unread.
            (path.clone(), serial, updated.unwrap_or(0))
        })
        .collect();
    let shared = |serial: &str| found.iter().filter(|(_, s, _)| s == serial).count() > 1;
    found
        .iter()
        .map(|(path, serial, updated)| {
            let key = if shared(serial) { path } else { serial };
            (path.clone(), one_line(key), *updated)
        })
        .collect()
}

/// One drive's health from its log's attributes as busctl prints them,
/// read at `updated`, or none when either figure is missing.
#[must_use]
pub fn health(said: &str, serial: String, updated: i64) -> Option<Drive> {
    let said: Value = serde_json::from_str(said).ok()?;
    let log = &said["data"][0];
    Some(Drive {
        serial,
        worn: log["percent_used"]["data"].as_f64()?,
        written: log["total_data_written"]["data"].as_u64()?,
        updated,
    })
}

/// The two measures from `drives`, none where they couldn't be read or a
/// log is an hour old, and what to keep: the readings in `kept` a later
/// hour may still judge a day against, at most `KEPT_FOR` old now, with
/// this hour's after them, dated when its oldest log was read.
#[must_use]
pub fn judged(drives: Option<&[Drive]>, kept: &str, now: i64) -> ([Measure; 2], String) {
    let within = |r: &Reading| r.at >= now - KEPT_FOR;
    let mut readings: Vec<Reading> = kept
        .lines()
        .filter_map(Reading::from_line)
        .filter(|r| within(r) && r.at < now)
        .collect();
    let drives = drives.filter(|d| !d.is_empty());
    let stale = drives.and_then(|d| d.iter().find(|d| d.updated <= now - FRESH_WITHIN));
    let measures = match (drives, stale) {
        (None, _) => unread_both("no NVMe drive's health read from UDisks2"),
        (Some(_), Some(d)) => unread_both(&format!(
            "{}'s health log not read again in the last hour",
            d.serial
        )),
        (Some(drives), None) => {
            let at = drives.iter().map(|d| d.updated).min().unwrap_or(now);
            let measures = [worn(drives), written(drives, &readings, at)];
            // A log read once and judged in two hours is kept once.
            if !readings.iter().any(|r| r.at == at) {
                readings.push(Reading {
                    at,
                    written: drives
                        .iter()
                        .map(|d| (d.serial.clone(), d.written))
                        .collect(),
                });
            }
            measures
        }
    };
    let keep: String = readings
        .iter()
        .filter(|r| within(r))
        .map(|r| r.line() + "\n")
        .collect();
    (measures, keep)
}

/// Both measures unread for `why`.
fn unread_both(why: &str) -> [Measure; 2] {
    [
        measure(WORN, WORN_SAYS, why),
        measure(WRITTEN, WRITTEN_SAYS, why),
    ]
}

/// The most worn drive's share used, each drive behind it.
fn worn(drives: &[Drive]) -> Measure {
    let most = drives.iter().map(|d| d.worn).fold(0.0, f64::max);
    Measure {
        behind: drives
            .iter()
            .map(|d| {
                format!(
                    "{}: {:.0}% used, {:.1} TB written in all",
                    d.serial,
                    d.worn,
                    terabytes(d.written)
                )
            })
            .collect(),
        now: most,
        target: Some(WORN_TARGET),
        ..measure(WORN, WORN_SAYS, "")
    }
}

/// The terabytes written in the day to `now`, from the reading closest to
/// a day old, or unread where none is 23 to 25 hours old, a drive is new
/// since, or a total went down, as a drive replaced would.
fn written(drives: &[Drive], readings: &[Reading], now: i64) -> Measure {
    let then = readings
        .iter()
        .filter(|r| now - r.at >= DAY_FROM && now - r.at <= DAY_TO)
        .min_by_key(|r| (now - r.at - 24 * 3600).abs());
    let Some(then) = then else {
        let why = "no reading 23 to 25 hours old, as on the first day, after a missed read \
                   or a kept file set aside";
        return measure(WRITTEN, WRITTEN_SAYS, why);
    };
    let mut bytes = 0;
    for d in drives {
        let Some(before) = then.written.get(&d.serial) else {
            return measure(
                WRITTEN,
                WRITTEN_SAYS,
                &format!("{} unread a day ago", d.serial),
            );
        };
        let Some(day) = d.written.checked_sub(*before) else {
            let why = format!("{} says less written than a day ago", d.serial);
            return measure(WRITTEN, WRITTEN_SAYS, &why);
        };
        bytes += day;
    }
    // Judged readings are 23 to 25 hours apart, well inside an i32.
    let hours = f64::from(i32::try_from(now - then.at).unwrap_or(i32::MAX)) / 3600.0;
    Measure {
        behind: vec![format!(
            "{:.1} TB in the {hours:.1} hours since",
            terabytes(bytes)
        )],
        now: terabytes(bytes) * 24.0 / hours,
        target: Some(WRITTEN_TARGET),
        ..measure(WRITTEN, WRITTEN_SAYS, "")
    }
}

/// A measure of `key` saying `says`, unread for `why`, or read and so far
/// unjudged where `why` is empty, for its reader to fill in.
fn measure(key: &str, says: &str, why: &str) -> Measure {
    let m = Measure {
        key: key.to_owned(),
        class: Class::Functional,
        says: says.to_owned(),
        now: 0.0,
        target: None,
        owner: OWNER.to_owned(),
        behind: Vec::new(),
    };
    if why.is_empty() { m } else { unread(m, why) }
}

/// Whether a measure of `key` unjudged was unread, so the card says why
/// rather than a figure of nought.
#[must_use]
pub fn unread_alone(key: &str) -> bool {
    key == WORN || key == WRITTEN
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a drive's bytes, to a tenth of a TB"
)]
fn terabytes(bytes: u64) -> f64 {
    bytes as f64 / 1e12
}

/// One hour's reading: when, and each drive's bytes written by serial.
#[derive(Debug, PartialEq)]
struct Reading {
    at: i64,
    written: BTreeMap<String, u64>,
}

impl Reading {
    fn from_line(line: &str) -> Option<Self> {
        let said: Value = serde_json::from_str(line).ok()?;
        let written = said["written"]
            .as_object()?
            .iter()
            .map(|(serial, n)| Some((serial.clone(), n.as_u64()?)))
            .collect::<Option<_>>()?;
        Some(Self {
            at: said["at"].as_i64()?,
            written,
        })
    }

    fn line(&self) -> String {
        json!({"at": self.at, "written": self.written}).to_string()
    }
}

#[cfg(test)]
mod tests;
