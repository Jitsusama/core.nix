//! The drive's wear, from each NVMe drive's own health log as UDisks2
//! reads it: how much of its rated life the drive says it has used, and
//! how much was written to it in the last day. On 1 December one laptop's
//! 1 TB drive said 10% used at 164 TB written, about 16 TB a percent, and
//! took 155 GB in a busy hour, so its writes, not its age, are what spend
//! it. The day's writes are on the card the day a writer starts, where at
//! that rate the share used moves a percent only every four days or so.
//!
//! A day's writes need the total a day before, so each hour keeps its
//! reading in cadence's folder and judges against the one 23 to 25 hours
//! old. With none, as on the first day or after a missed read, or with a
//! drive the old reading doesn't have, the day is unread, never nought.
//! A reading is dated when UDisks2 last read the drive's log, which it
//! keeps between reads, and one whose log is an hour old is unread too.
//!
//! A day's writes say who made them as well: each reading keeps the
//! kernel's count of the bytes each slice wrote, as `slices` reads it,
//! and the day's lines name the share charged to no slice and the slices
//! that wrote most. Before those, a day judged names who dirtied most of
//! the pages written, from the count a workstation leaves each hour, as
//! `dirtiers` reads it, since the kernel charges most bytes to no slice.
//! The card names all four of those lines, each being of its own kind.

mod dirtiers;
mod slices;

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
/// what spends a 1 TB drive's rated life in about five years, at the 16 TB a
/// percent one read on 1 December. It is one drive's budget, as each
/// laptop has one NVMe drive built in; a second would share it. A drive
/// plugged in, as a Thunderbolt enclosure is, isn't the machine's and is
/// left out of both measures.
pub const WRITTEN_TARGET: f64 = 0.9;

/// The most lines a day's writes hold behind its figure, which the card
/// names in full: its total, who dirtied its pages, the share the kernel
/// charged to no slice, and the slices that wrote most.
pub const SAID: usize = 4;

/// Who keeps the machine's drive, and moves its writers.
const OWNER: &str = "16V6F4";

/// The readings kept from one hour to the next, in cadence's folder.
pub const KEPT: &str = "drive-written.jsonl";

/// Where a kept file that isn't text, or holds a line that doesn't read
/// as a reading, is set aside, with the hour it was
/// found after a dot, so the day's readings start again rather than
/// staying unread for good, and a second such file keeps the first.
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
const BLOCK: &str = "org.freedesktop.UDisks2.Block";
const PARTITION: &str = "org.freedesktop.UDisks2.Partition";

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
/// look by hand keeps nothing. A day judged says who dirtied its pages,
/// from the count this machine last left.
#[must_use]
pub fn hour(folder: &Path, now: i64, keeps: bool) -> [Measure; 2] {
    with_dirtiers(
        hour_of(folder, now, keeps, read),
        Path::new(dirtiers::LEFT),
        now,
    )
}

/// The hour's two `measures`, the day's writes saying who dirtied its
/// pages from the count left at `left`, and the share used as it was.
fn with_dirtiers(mut measures: [Measure; 2], left: &Path, now: i64) -> [Measure; 2] {
    dirtiers::say(&mut measures[1], left, now);
    measures
}

/// `hour`, with the drives as `drives` reads them.
fn hour_of(
    folder: &Path,
    now: i64,
    keeps: bool,
    drives: impl FnOnce() -> Option<Found>,
) -> [Measure; 2] {
    let file = folder.join(KEPT);
    // Why the day can't be read when the kept file is in the way, so the
    // card says that rather than blaming a missed read.
    let mut blocked = None;
    let (kept, keeps) = match fs::read_to_string(&file) {
        Ok(kept) => (kept, keeps),
        // None kept yet, as in the first hour: the day reads unread. Where
        // this look keeps nothing, as a look by hand or a machine whose
        // hours file nowhere, none ever will, so the day says that.
        Err(e) if e.kind() == ErrorKind::NotFound => {
            if !keeps {
                blocked = Some("nothing here keeps a reading, as only an hour that files does");
            }
            (String::new(), keeps)
        }
        // Kept but not text: set aside, not written over, and judged as
        // a first hour is, so a day on the readings read again.
        Err(e) if keeps && e.kind() == ErrorKind::InvalidData => {
            match fs::rename(&file, folder.join(format!("{SET_ASIDE}.{now}"))) {
                Ok(()) => {
                    eprintln!("cadence: the drives' kept reading isn't text, so set aside: {e}");
                    (String::new(), true)
                }
                Err(moved) => {
                    eprintln!(
                        "cadence: the drives' kept reading isn't text ({e}) and didn't move: {moved}"
                    );
                    blocked = Some("its kept file isn't text and didn't move aside");
                    (String::new(), false)
                }
            }
        }
        // Any other error may pass, so the file is left as it is, unwritten.
        Err(e) => {
            eprintln!("cadence: reading the drives' kept reading: {e}");
            blocked = Some("its kept file didn't read");
            (String::new(), false)
        }
    };
    let torn = kept
        .lines()
        .filter(|l| !l.trim().is_empty() && Reading::from_line(l).is_none())
        .count();
    // Text that won't read came from something else than these hours, as
    // a cadence keeping another shape, so it is set aside as well rather
    // than written over, and judged as a first hour is.
    let (kept, keeps) = if torn > 0 && keeps {
        match fs::rename(&file, folder.join(format!("{SET_ASIDE}.{now}"))) {
            Ok(()) => {
                eprintln!("cadence: {torn} of the drives' kept lines didn't read, so set aside");
                (String::new(), true)
            }
            Err(moved) => {
                eprintln!(
                    "cadence: {torn} of the drives' kept lines didn't read, and didn't move: {moved}"
                );
                blocked = Some("its kept file holds lines that don't read and didn't move aside");
                (String::new(), false)
            }
        }
    } else {
        (kept, keeps)
    };
    let found = drives();
    // The kept file's reason stands only where the drives all read whole,
    // as a drive unread is the more basic reason, and the share says it.
    let read_whole = found
        .as_ref()
        .is_some_and(|f| whole(&f.drives, &f.missed, now));
    let (mut measures, keep) = match &found {
        Some(found) => judged_missing(
            Some(&found.drives),
            &found.missed,
            &kept,
            now,
            found.from.as_ref(),
        ),
        None => judged(None, &kept, now),
    };
    if let Some(why) = blocked
        && read_whole
        && measures[1].target.is_none()
    {
        measures[1] = measure(WRITTEN, WRITTEN_SAYS, why);
    }
    if !keeps {
        return measures;
    }
    if let Err(e) = write_whole(&file, &keep) {
        eprintln!("cadence: keeping the drives' reading: {e}");
        // Hours that can't keep a reading never start a day, so the day
        // unread says why rather than waiting on a first day.
        if read_whole && measures[1].target.is_none() {
            measures[1] = measure(WRITTEN, WRITTEN_SAYS, "its kept file didn't write");
        }
    }
    measures
}

/// Whether the hour read every drive whole, so its day can be judged:
/// some drive, none missed, each log read in the last hour, and each
/// saying what was written.
fn whole(drives: &[Drive], missed: &[String], now: i64) -> bool {
    !drives.is_empty()
        && missed.is_empty()
        && drives
            .iter()
            .all(|d| d.updated > now - FRESH_WITHIN && d.written > 0)
}

/// The NVMe drives UDisks2 holds: those whose health log read, and the
/// path of each whose log didn't, so the card can name it. With them,
/// the kernel's count of who wrote, where it read.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    pub drives: Vec<Drive>,
    pub missed: Vec<String>,
    pub from: Option<slices::Slices>,
}

/// Each NVMe drive UDisks2 holds, as busctl reads them, with the
/// kernel's count of who wrote to them.
fn read() -> Option<Found> {
    let mut found = read_with(busctl)?;
    found.from = slices::read();
    Some(found)
}

/// Each NVMe drive UDisks2 holds, with each call to UDisks2 answered by
/// `call`, or none when UDisks2 can't say which drives it holds.
fn read_with(call: impl Fn(&[&str]) -> Option<String>) -> Option<Found> {
    let objects = call(&[
        "/org/freedesktop/UDisks2",
        "org.freedesktop.DBus.ObjectManager",
        "GetManagedObjects",
    ])?;
    let mut found = Found::default();
    let Some(found_here) = controllers(&objects) else {
        eprintln!("cadence: UDisks2's managed objects didn't read as busctl's json");
        return None;
    };
    for (path, serial, updated) in found_here {
        let drive = call(&smart_call(&path)).and_then(|said| health(&said, serial, updated));
        if let Some(drive) = drive {
            found.drives.push(drive);
        } else {
            eprintln!(
                "cadence: {path}'s health log didn't read, or gave no share used or bytes written"
            );
            found.missed.push(path);
        }
    }
    Some(found)
}

/// The call that hands back the health log of the controller at `path`,
/// saying UDisks2 may not ask anyone, so a call polkit would ask about
/// fails and the drives read as unread.
fn smart_call(path: &str) -> [&str; 8] {
    [
        path,
        CONTROLLER,
        "SmartGetAttributes",
        "a{sv}",
        "1",
        "auth.no_user_interaction",
        "b",
        "true",
    ]
}

/// busctl's words for `call` to UDisks2 on the system bus, answered as
/// json, with no prompt on the screen for its authorization either.
fn busctl_args<'a>(call: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec![
        "--system",
        "--json=short",
        "--allow-interactive-authorization=no",
        "call",
        UDISKS,
    ];
    args.extend_from_slice(call);
    args
}

/// What busctl prints for a call to UDisks2, or none when it fails or
/// takes past `READ_WITHIN`.
fn busctl(call: &[&str]) -> Option<String> {
    crate::watch::down::answer("busctl", &busctl_args(call), READ_WITHIN)
        .inspect_err(|e| eprintln!("cadence: UDisks2's drives: {e}"))
        .ok()
}

/// A drive's serial as its firmware says it, which NVMe holds to ASCII:
/// what prints of it kept, and anything else a space, so it reads as one
/// plain line on the card with no mark that draws as nothing.
fn plain(serial: &str) -> String {
    serial
        .chars()
        .map(|c| if c.is_ascii_graphic() { c } else { ' ' })
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Each object with an NVMe controller in UDisks2's managed objects, but
/// for a drive plugged in, by its path, with its drive's serial on one
/// line, or its path where the serial is unsaid, blank or another drive's
/// too, so two drives aren't kept as one, and when its log was last read,
/// 0 where it doesn't say; or none when the answer isn't busctl's json of
/// the objects, so the card says UDisks2 didn't say rather than that it
/// holds no drive.
#[must_use]
pub fn controllers(objects: &str) -> Option<Vec<(String, String, i64)>> {
    controllers_in(objects, Path::new("/sys"))
}

/// [`controllers`], with the kernel's devices read under `sys`.
#[must_use]
pub fn controllers_in(objects: &str, sys: &Path) -> Option<Vec<(String, String, i64)>> {
    let said = serde_json::from_str::<Value>(objects).ok()?;
    let objects = said["data"][0].as_object()?;
    let devices = block_devices(objects);
    let found: Vec<_> = objects
        .iter()
        .filter(|(path, faces)| {
            faces.get(CONTROLLER).is_some()
                && !plugged_in(&faces[DRIVE])
                && !devices
                    .get(path.as_str())
                    .is_some_and(|device| behind_a_removable_port(sys, device))
        })
        .map(|(path, faces)| {
            let serial = faces[DRIVE]["Serial"]["data"]
                .as_str()
                .map(plain)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| path.clone());
            let updated = faces[CONTROLLER]["SmartUpdated"]["data"].as_i64();
            // Unsaid reads as never updated, so the drives read as unread.
            (path.clone(), serial, updated.unwrap_or(0))
        })
        .collect();
    let shared = |serial: &str| found.iter().filter(|(_, s, _)| s == serial).count() > 1;
    Some(
        found
            .iter()
            .map(|(path, serial, updated)| {
                let key = if shared(serial) { path } else { serial };
                (path.clone(), plain(key), *updated)
            })
            .collect(),
    )
}

/// Each drive's block device by the drive's path, as its Block object
/// names it: `nvme0n1` for `/dev/nvme0n1`. A partition's Block names its
/// drive too, but sits below the whole device, away from the controllers
/// a multipath namespace's folder links to, so only the whole device's
/// counts.
fn block_devices(objects: &serde_json::Map<String, Value>) -> BTreeMap<&str, String> {
    objects
        .values()
        .filter(|faces| faces.get(PARTITION).is_none())
        .filter_map(|faces| {
            let block = faces.get(BLOCK)?;
            let drive = block["Drive"]["data"].as_str().filter(|d| *d != "/")?;
            let bytes: Vec<u8> = block["Device"]["data"]
                .as_array()?
                .iter()
                .map_while(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()))
                .take_while(|b| *b != 0)
                .collect();
            let device = String::from_utf8(bytes).ok()?;
            let name = device.strip_prefix("/dev/")?;
            Some((drive, name.to_owned()))
        })
        .collect()
}

/// Whether the kernel says a device above `device`'s is behind a port a
/// device can be plugged into and taken from, as it does for a Thunderbolt
/// enclosure's PCI Express: such a device's `removable` reads `removable`. UDisks2
/// reads one as built in, and the machine's own drive has none above it.
/// Under NVMe's own multipath a namespace can sit in its subsystem's
/// virtual folder, beside links to its controllers, so the walk goes up
/// from each controller there too.
fn behind_a_removable_port(sys: &Path, device: &str) -> bool {
    let (Ok(sys), Ok(at)) = (
        fs::canonicalize(sys),
        fs::canonicalize(sys.join("class/block").join(device)),
    ) else {
        return false;
    };
    // A folder that can't be listed has no controllers beside the namespace
    // to walk from, as one under its own controller has none either.
    let beside = at.parent().and_then(|folder| fs::read_dir(folder).ok());
    let controllers = beside
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .and_then(|name| name.strip_prefix("nvme"))
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        })
        // A link to a controller that has gone leads nowhere to walk from.
        .filter_map(|entry| fs::canonicalize(entry.path()).ok());
    std::iter::once(at).chain(controllers).any(|start| {
        start
            .ancestors()
            .take_while(|dir| dir.starts_with(&sys) && *dir != sys)
            .any(|dir| {
                // Most folders on the way up carry no removable file: the
                // kernel writes one only for a device it can say it of, so
                // none is a port it doesn't call removable.
                fs::read_to_string(dir.join("removable"))
                    .is_ok_and(|said| said.trim() == "removable")
            })
    })
}

/// Whether UDisks2 says a drive can be taken away, or sits on a bus
/// other than the machine's own, as a USB, Firewire or card reader's
/// does: the built-in drive says neither.
fn plugged_in(drive: &Value) -> bool {
    drive["Removable"]["data"].as_bool() == Some(true)
        || drive["ConnectionBus"]["data"]
            .as_str()
            .is_some_and(|bus| !bus.is_empty())
}

/// One drive's health from its log's attributes as busctl prints them,
/// read at `updated`, or none when either figure is missing. Bytes
/// written of 0 are kept as said, as NVMe's log uses 0 for a count it
/// doesn't report: the day reads unread for it, and the share stands.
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

/// `judged_missing` with no drive's log missed.
#[must_use]
pub fn judged(drives: Option<&[Drive]>, kept: &str, now: i64) -> ([Measure; 2], String) {
    judged_missing(drives, &[], kept, now, None)
}

/// The two measures from `drives`, with `missed` the drives whose logs
/// didn't read, and what to keep: the readings in `kept` a later hour may
/// still judge a day against, at most `KEPT_FOR` old now, with this
/// hour's after them, dated when its oldest log was read, holding `from`,
/// the kernel's count of who wrote, which the day's lines are said from.
///
/// With a drive's log missed or an hour old, the share used is judged
/// only when the drives whose logs ever read are already past the target,
/// each one left out named behind it, as the share used only rises, so
/// the most worn of those read, an hour old or not, is still at least
/// what the most worn drive has used. Within the target they can't vouch
/// for the drive left out, so the share reads unread, naming it, rather
/// than a tick the card would print with no word of it. The day's writes
/// are all or nothing, as a drive left out would count as nothing
/// written, so a drive missed, stale or saying 0 written leaves them
/// unread, and named.
#[must_use]
pub fn judged_missing(
    drives: Option<&[Drive]>,
    missed: &[String],
    kept: &str,
    now: i64,
    from: Option<&slices::Slices>,
) -> ([Measure; 2], String) {
    let within = |r: &Reading| r.at >= now - KEPT_FOR;
    let mut readings: Vec<Reading> = kept
        .lines()
        .filter_map(Reading::from_line)
        .filter(|r| within(r) && r.at < now)
        .collect();
    let measures = match drives {
        None => unread_both("UDisks2 didn't say which drives it holds"),
        Some([]) if missed.is_empty() => unread_both("UDisks2 holds no NVMe drive"),
        Some(drives) => {
            let (fresh, stale): (Vec<Drive>, Vec<Drive>) = drives
                .iter()
                .cloned()
                .partition(|d| d.updated > now - FRESH_WITHIN);
            let unseen: Vec<String> = missed
                .iter()
                .map(|path| format!("{path}'s health log didn't read"))
                .chain(stale.iter().map(|d| {
                    if d.updated > 0 {
                        format!("{}'s health log not read again in the last hour", d.serial)
                    } else {
                        format!("{}'s health log never read by UDisks2", d.serial)
                    }
                }))
                .collect();
            // A log never read has no share to say; one an hour old does.
            let ever: Vec<Drive> = drives.iter().filter(|d| d.updated > 0).cloned().collect();
            let mut worn = worn(&ever);
            if !unseen.is_empty() {
                if ever.is_empty() || worn.past().is_none() {
                    worn = measure(WORN, WORN_SAYS, &unseen.join("; "));
                } else {
                    worn.behind.extend(
                        unseen
                            .iter()
                            .map(|why| format!("{why}, so the most used may be more")),
                    );
                }
            }
            if whole(drives, missed, now) {
                let at = fresh.iter().map(|d| d.updated).min().unwrap_or(now);
                let written = written(&fresh, &readings, at, from);
                // A log read once and judged in two hours is kept once.
                if !readings.iter().any(|r| r.at == at) {
                    readings.push(Reading {
                        at,
                        written: fresh
                            .iter()
                            .map(|d| (d.serial.clone(), d.written))
                            .collect(),
                        from: from.cloned(),
                    });
                }
                [worn, written]
            } else {
                let unsaid = fresh.iter().filter(|d| d.written == 0).map(|d| {
                    format!(
                        "{}'s log says 0 written, a count it doesn't report",
                        d.serial
                    )
                });
                let why: Vec<String> = unseen.iter().cloned().chain(unsaid).collect();
                [worn, measure(WRITTEN, WRITTEN_SAYS, &why.join("; "))]
            }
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
/// since, or a total went down, as a drive replaced would. With `from`,
/// the kernel's count of who wrote read this hour, the day's lines go on
/// to say who wrote it, against the count that reading kept.
fn written(
    drives: &[Drive],
    readings: &[Reading],
    now: i64,
    from: Option<&slices::Slices>,
) -> Measure {
    let then = readings
        .iter()
        .filter(|r| now - r.at >= DAY_FROM && now - r.at <= DAY_TO)
        .min_by_key(|r| (now - r.at - 24 * 3600).abs());
    let Some(then) = then else {
        let why = "no reading 23 to 25 hours old, as on the first day, or a day after a \
                   missed or late hour or a kept file set aside";
        return measure(WRITTEN, WRITTEN_SAYS, why);
    };
    let mut bytes: u64 = 0;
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
        // Firmware says the totals, so a sum past what a u64 holds reads
        // unread rather than wrapping or ending the hour.
        let Some(sum) = bytes.checked_add(day) else {
            return measure(
                WRITTEN,
                WRITTEN_SAYS,
                "the drives' day sums past what's countable",
            );
        };
        bytes = sum;
    }
    // Judged readings are 23 to 25 hours apart, well inside an i32.
    let hours = f64::from(i32::try_from(now - then.at).unwrap_or(i32::MAX)) / 3600.0;
    let mut behind = vec![format!(
        "{:.1} TB in the {hours:.1} hours since",
        terabytes(bytes)
    )];
    if let Some(from) = from {
        behind.extend(slices::day(from, then.from.as_ref()));
    }
    Measure {
        behind,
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

/// A drive's bytes in TB, to the gigabyte, which a tenth of a TB shows.
fn terabytes(bytes: u64) -> f64 {
    // Whole gigabytes fit a u32 to past four exabytes, far past any drive.
    f64::from(u32::try_from(bytes / 1_000_000_000).unwrap_or(u32::MAX)) / 1e3
}

/// One hour's reading: when, each drive's bytes written by serial, and
/// the kernel's count of who wrote them, where it read. A line kept
/// before the count was, or holding another shape there, reads with none.
#[derive(Debug, PartialEq)]
struct Reading {
    at: i64,
    written: BTreeMap<String, u64>,
    from: Option<slices::Slices>,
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
            from: said.get("from").and_then(slices::Slices::from_kept),
        })
    }

    fn line(&self) -> String {
        let mut said = json!({"at": self.at, "written": self.written});
        if let Some(from) = &self.from {
            said["from"] = from.kept();
        }
        said.to_string()
    }
}

#[cfg(test)]
mod tests;
