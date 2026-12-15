//! The rent kept: what the samples file has gained is taken in each
//! pass, priced span by span (rent.rs) and added to each clock hour's
//! sum for each machine, so the file may be cut short behind the watch
//! and a month is summed from hours rather than read again from samples.
//! From those hours comes what the collection says of rent: what the
//! machines cost an hour now, today and this month, the last twenty
//! hours, and each machine's own.

use crate::history::{History, sql};
use crate::money::{dollars, maybe_about};
use crate::rent::{Renting, Sample, UNSEEN, hours};
use crate::report::Period;
use crate::time::{Zone, hour_of, hour_start, parse, rfc3339};
use rusqlite::params;
use rustix::fs::{Mode, OFlags};
use rustix::io::{Errno, retry_on_intr};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Seek, SeekFrom};

mod place;
mod rows;

pub use rows::Rented;

/// Each clock hour's rent for each machine, the loose disks' under no
/// name: what it cost to run and what its disks cost.
const HOURS: &str = "CREATE TABLE IF NOT EXISTS rent_hours \
                     (hour INTEGER NOT NULL, machine TEXT NOT NULL, ran REAL NOT NULL, \
                     disks REAL NOT NULL, PRIMARY KEY (hour, machine)) WITHOUT ROWID";

/// The seconds of each clock hour that lay between two samples counted.
const SEEN: &str = "CREATE TABLE IF NOT EXISTS rent_seen \
                    (hour INTEGER PRIMARY KEY, seconds REAL NOT NULL)";

/// The keys kept beside them: the last sample counted, as its line; how
/// far into the file was read, in bytes; where the last line read
/// begins, and how it opens; how many lines didn't read; how long the
/// file was as its last reading from its start began; and the stamp of
/// the last sample with what the clock read at the pass that first met
/// it ahead, a space between, kept only while it is.
const LAST: &str = "rent_last";
const READ: &str = "rent_read";
const ANEW: &str = "rent_read_anew";
const LINE_AT: &str = "rent_read_line_at";
const LINE: &str = "rent_read_line";
/// The count of the samples' lines that didn't read: nothing to do
/// with rent unread, which is `Rent`'s mark and kept nowhere.
const LINES_UNREAD: &str = "rent_unread";
const MET: &str = "rent_ahead_met";

/// How many bytes of the last line's opening are kept, as hex, which
/// hold when it was read, to tell the file read from one cut short or
/// written anew since.
const OPENING: usize = 48;

/// The most of the file one pass takes in, a month of samples and more;
/// what's left waits for the next pass, so a file grown huge is never
/// held whole in memory.
const MOST: u64 = 8 * 1024 * 1024;

/// How far ahead of the clock a sample may be stamped and still be
/// taken. One stamped further ahead is passed over as a line that
/// didn't read: taken, it would be the last counted, and every true
/// sample after it would be passed over until the clock caught up. It
/// is held against the clock as each pass begins, so a pass whose clock
/// is wrong loses the samples it reads then; the sampler and the watch
/// share one machine's clock.
const AHEAD: f64 = 300.0;

/// Whether a sample stamped `at` is further ahead of the clock than one
/// may be: the one judgement the taking, the saying and the keeping of
/// when it was met share, so none holds a bound of its own.
fn is_ahead(at: f64, now: f64) -> bool {
    at > now + AHEAD
}

/// How many clock hours of rent are kept: this month's and the month
/// before's, and no row older.
const KEPT: i64 = 62 * 24;

/// How many names of things the table doesn't price are said, and how
/// many characters of each: they come from the file as it was written.
const NAMED: usize = 8;
const NAME: usize = 40;

/// How many characters of why are said, its last ones. Why the samples
/// weren't taken in ends with the reason, after the path the config
/// names; why the hours didn't sum is the history's own words, which
/// open with the reason and are short of this.
const WHY: usize = 200;

/// How many of the latest clock hours are said one by one.
const SAID_HOURS: i64 = 20;

/// What the collection says of rent. Every figure is in dollars, priced
/// by the config's table and so about.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rent {
    /// Whether rent couldn't be read: the config rents and its hours
    /// weren't summed, so no figure here is one counted, each zero is
    /// nothing known, and `notes` says why. Left out where rent is read,
    /// a zero then being a zero counted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unread: bool,
    /// An hour, as the last sample lists things; none once that sample is
    /// too old to say what runs.
    pub rate: Option<f64>,
    /// Whether the last sample holds a shape or a kind of disk the
    /// table has no rate for, or a disk dropped for a size out of
    /// bounds, a loose disk too, so `rate`, `loose` and `said.rate`
    /// are short of it, as `notes` say. Said `false` where the table
    /// prices all the sample lists and no disk is dropped for its
    /// size, and where no sample speaks of now. It speaks of the
    /// table and of sizes alone: a machine in a state other than
    /// running pays nothing for its shape and marks nothing. Left out
    /// where it is `false`, it couldn't be told from
    /// a build that never wrote it, which says nothing of a rate
    /// being whole (round 000463, F11, F19). Left out of rent unread
    /// alone, so the key itself says a build that asks the rule
    /// wrote the rent, and each row's `unpriced` with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unpriced: Option<bool>,
    /// Since local midnight.
    pub today: f64,
    /// Since the month's first day, or the first sample where that's
    /// later.
    pub month: f64,
    /// Each of the last twenty clock hours, oldest first, this hour
    /// last; none where rent is unread.
    pub hours: Vec<f64>,
    /// Each machine the last sample lists, by its name.
    pub machines: BTreeMap<String, Rented>,
    /// An hour for the disks no machine uses, which `rate` holds too.
    pub loose: f64,
    /// When the last sample was read, and when the first span counted
    /// began.
    pub seen: String,
    pub from: String,
    /// The figures in words, and what they leave out.
    pub said: Said,
    pub notes: Vec<String>,
}

/// Rent's figures as a person reads them, none where there's none.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Said {
    pub rate: String,
    pub today: String,
    pub month: String,
}

/// A pass's rent: what the samples gained taken in, and what the hours
/// then say. Best effort, as every reading beside the bill is: samples
/// that aren't taken in, unread or unkept, are said in the journal,
/// whether or not the hours then sum, and in the notes, with the end of
/// why, where the reason is, and the hours kept before still say their
/// rent. Hours that can't be summed say rent unread, with the end of
/// why and, where the samples weren't taken in either, that as well:
/// no rent at all read as an account that rents nothing.
pub fn pass(history: &History, renting: Option<&Renting>, zone: &Zone, now: f64) -> Option<Rent> {
    let mut journal = |said: String| eprintln!("{said}");
    Some(passed(history, renting?, zone, now, &mut journal))
}

/// [`pass`] where the config rents, each line it tells the journal
/// told to `say` in the order a reader of the journal meets them: what
/// became of the samples file's place first, then that the pass
/// failed.
fn passed(
    history: &History,
    renting: &Renting,
    zone: &Zone,
    now: f64,
    say: &mut dyn FnMut(String),
) -> Rent {
    let failed = took(history, renting, now, MOST, say).err();
    if let Some(error) = &failed {
        say(format!("{FAILED}{error}"));
    }
    if let Err(error) = met_ahead(history, now) {
        say(format!(
            "keeping when the last sample was met ahead of the clock: {error}"
        ));
    }
    let untaken = failed.map(|error| {
        format!(
            "The samples weren't taken in this pass, so nothing new is counted: {}.",
            ending(&error)
        )
    });
    let mut rent = match rent(history, renting, zone, now) {
        Ok(rent) => rent,
        Err(error) => {
            say(format!("summing the machines' rent: {error}"));
            let unsummed = format!(
                "The machines' rent couldn't be summed this pass, so none is said: {}.",
                ending(&error)
            );
            return none_read(std::iter::once(unsummed).chain(untaken).collect());
        }
    };
    rent.notes.extend(untaken);
    rent
}

/// The last of why, as a note says it. Cut at its front it opens with
/// a mark, so the end of a path isn't read as a whole one.
fn ending(error: &str) -> String {
    let past = error.chars().count().saturating_sub(WHY);
    let cut = if past > 0 { "…" } else { "" };
    let why: String = error.chars().skip(past).collect();
    format!("{cut}{why}")
}

/// Rent where the config rents and none can be said: marked unread,
/// with no figure, no hour, no sample seen, and why in `notes`. The
/// mark tells it from rent before a first sample, whose zeros are
/// counted and whose hours are twenty, where no rent at all is an
/// account that rents nothing. The agents daemon's reader takes the
/// mark, or no hours, for rent unread.
fn none_read(notes: Vec<String>) -> Rent {
    Rent {
        unread: true,
        rate: None,
        unpriced: None,
        today: 0.0,
        month: 0.0,
        hours: Vec::new(),
        machines: BTreeMap::new(),
        loose: 0.0,
        seen: String::new(),
        from: String::new(),
        said: Said {
            rate: String::new(),
            today: String::new(),
            month: String::new(),
        },
        notes,
    }
}

/// What a watch on hold says of rent: unread where the config rents,
/// since the newer watch that keeps the history keeps its hours too,
/// and nothing where it doesn't.
pub fn held(renting: Option<&Renting>) -> Option<Rent> {
    renting.map(|_| {
        none_read(vec![
            "spend-watch is on hold while a newer one keeps its history, so the machines' rent \
             isn't read."
                .to_owned(),
        ])
    })
}

/// Keeps what the clock reads, with the sample's stamp, where the last
/// sample kept is ahead of it and no reading is kept for that sample,
/// and forgets the reading once no sample is ahead. The notes say the
/// kept reading and never the pass's own clock, so they hold still
/// while a clock stays wrong; it writes only what isn't so yet, so it
/// writes once for as long as that lasts.
fn met_ahead(history: &History, now: f64) -> Result<(), String> {
    let last = history
        .meta(LAST)
        .and_then(|line| serde_json::from_str::<Sample>(&line).ok());
    let ahead = last
        .and_then(|last| parse(&last.at))
        .filter(|at| is_ahead(*at, now));
    let kept = history.meta(MET);
    match ahead {
        Some(at) if met_of(kept.as_deref(), at).is_none() => {
            let met = format!("{} {}", rfc3339(at.floor()), rfc3339(now.floor()));
            history.set_meta(MET, &met)
        }
        None if kept.is_some() => history
            .db
            .execute("DELETE FROM meta WHERE key = ?1", [MET])
            .map(|_| ())
            .map_err(sql),
        _ => Ok(()),
    }
}

/// What the clock read when the sample stamped `at` was first met ahead
/// of it, as `kept` under [`MET`] says: none where nothing is kept,
/// where what is kept is another sample's, as a pass ended before it
/// could forget one leaves, where it doesn't read, or where it reads as
/// a time the sample wasn't ahead of, which no pass keeps. So a reading
/// is said only of the sample it was kept for, to the second by its
/// stamp, and through the clock's own form, never as the text kept.
fn met_of(kept: Option<&str>, at: f64) -> Option<f64> {
    let (stamp, read) = kept?.split_once(' ')?;
    parse(read).filter(|met| stamp == rfc3339(at.floor()) && is_ahead(at, *met))
}

/// The two tables, made where they aren't there.
fn tables(history: &History) -> Result<(), String> {
    history.db.execute_batch(HOURS).map_err(sql)?;
    history.db.execute_batch(SEEN).map_err(sql)
}

/// Takes in what the samples file has gained since it was last read, at
/// most `most` bytes of it, and says how many spans it counted. A file
/// that no longer holds, where reading stopped, what was read there was
/// cut or written anew, so it is read from its start, its lines that
/// don't read counted anew, as they are for a file that's gone, and a
/// sample no later than the last one counted is passed over. A last
/// sample kept from a pass whose clock was wrong, ahead of the clock
/// now, is let go where the reading goes on from where it stopped, so
/// the true ones after it are counted; where the file is read from its
/// start it stands whatever the clock says, as the one mark of what was
/// counted, or a clock gone back would count the file's spans again.
/// It stands so through every pass such a reading takes, to the length
/// the file had as the reading began and no further: it is let go for
/// the first line that ends past that length, whichever pass reads it,
/// and what the file gains after is read as any other. A file found
/// shorter than the length kept, as one cut at its tail while it was
/// read again, is held to the length it has, since under the old one
/// what it gains would be passed over until it grew back past that.
/// A file met part-written and grown since can't be told from one that
/// gained
/// samples, so under a clock gone back what it grew by is counted
/// again; so too one met short part-way through such a reading, as one
/// written again in place or cut at its tail, that grows back to what
/// it held. Only a pass that meets the file short lowers the length,
/// and says so where the reading goes on (`place::met_short`):
/// one cut and grown past it between two passes is held to the old
/// one, and what it gained inside that is passed over.
/// Every byte read counts toward the length, a blank line's too, and a
/// line's end for a piece that fills a pass with none, since its end,
/// when it comes, lies past it. A kept last sample whose stamp doesn't
/// read is no mark: the first sample read takes its place, so what a
/// file read from its start under it still holds is counted again.
/// `take` makes none such, though it writes one back as it found it;
/// it comes of a history written by other hands, and the notes say it.
/// A pass let take no byte takes nothing and keeps nothing of where a
/// reading stopped.
/// A file read before that the history no longer knows is read again
/// from its start, and `say` is told so once the forgetting is kept,
/// as it is of one emptied or gone, with what of the last sample
/// stands to pass over what was counted (`place.rs`). That line claims
/// no count; a first sample taken with no last sample in hand, none
/// kept that reads or one stamped ahead let go, is said as it is
/// taken, with where, since what was counted before may then be
/// counted again.
/// Only a plain file is read: the path is opened without waiting and
/// what was opened is asked what it is, so a pipe there, which would
/// wait for its writer and with it the whole watch, is never waited on;
/// a writer waiting on such a pipe is let through and finds no reader.
/// A terminal there isn't made the watch's own, which would let whoever
/// holds its other end signal the watch, and an opening a signal broke
/// off is made again.
/// A line that doesn't read, as one that's no
/// text or no sample or is stamped ahead of the clock, is counted and
/// passed over; one not yet ended waits for the next pass, unless it
/// fills all a pass takes, which is passed over as a line that didn't
/// read so that no line however long stops the reading for good.
///
/// # Errors
///
/// When the file is there and is no plain file or can't be read, or the
/// history can't be written.
fn took(
    history: &History,
    renting: &Renting,
    now: f64,
    most: u64,
    say: &mut dyn FnMut(String),
) -> Result<usize, String> {
    let fail = |error: std::io::Error| format!("{}: {error}", renting.samples.display());
    tables(history)?;
    let unwaiting = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let opened = retry_on_intr(|| rustix::fs::open(&renting.samples, unwaiting, Mode::empty()));
    let mut file = match opened {
        Ok(opened) => std::fs::File::from(opened),
        Err(Errno::NOENT) => {
            place::forget(history, place::Left::Gone, (&renting.samples, now), say)?;
            return Ok(0);
        }
        Err(error) => return Err(fail(error.into())),
    };
    let found = file.metadata().map_err(fail)?;
    if !found.is_file() {
        return Err(format!("{} isn't a plain file", renting.samples.display()));
    }
    let length = found.len();
    let kept = |key: &str| {
        history
            .meta(key)
            .and_then(|value| value.parse::<u64>().ok())
    };
    let mut last: Option<Sample> = history
        .meta(LAST)
        .and_then(|line| serde_json::from_str::<Sample>(&line).ok());
    let read = place::resumed(history, &mut file, length, (&renting.samples, now), say)?;
    place::met_short(history, (&renting.samples, now), (length, read), say)?;
    if read == length {
        return Ok(0);
    }
    file.seek(SeekFrom::Start(read)).map_err(fail)?;
    let mut gained = Vec::new();
    file.take(most).read_to_end(&mut gained).map_err(fail)?;
    let full = u64::try_from(gained.len()).is_ok_and(|length| length >= most);
    let whole = match gained.iter().rposition(|byte| *byte == b'\n') {
        Some(end) => end + 1,
        None if full && !gained.is_empty() => gained.len(),
        None => return Ok(0),
    };
    let mut unmarked = place::unmarked(history, now);
    // A reading from the file's start goes on, over as many passes as it
    // takes, until the length the file had as it began is passed.
    let held = if read == 0 { Some(length) } else { kept(ANEW) };
    let until = held.unwrap_or(0);
    // A last sample ahead of the clock stands only as that reading's
    // mark, and is let go for the first line that ends past the length.
    // It stays the last through the hold: nothing the clock allows is
    // later than it.
    let ahead = |last: &Sample| parse(&last.at).is_some_and(|at| is_ahead(at, now));
    let mut marks = last.as_ref().is_some_and(ahead);
    let mut passed = kept(LINES_UNREAD).unwrap_or(0);
    history.within(|| {
        let (mut counted, mut ends) = (0, read);
        for line in gained[..whole].split(|byte| *byte == b'\n') {
            let begins = ends;
            ends += u64::try_from(line.len()).unwrap_or(0) + 1;
            if line.trim_ascii().is_empty() {
                continue;
            }
            if marks && ends > until {
                (last, marks, unmarked) = (None, false, Some(place::Unmarked::LetGo));
            }
            let sample = serde_json::from_slice::<Sample>(line).ok();
            let timed = sample.and_then(|sample| Some((parse(&sample.at)?, sample)));
            let Some((at, sample)) = timed.filter(|(at, _)| !is_ahead(*at, now)) else {
                passed = passed.saturating_add(1);
                continue;
            };
            let sample = renting.of_ours(sample);
            let before = last
                .as_ref()
                .and_then(|last| Some((parse(&last.at)?, last)));
            if let Some(why) = unmarked.filter(|_| before.is_none()) {
                let lies = place::Lies::of(held, begins);
                say(place::first_taken(&renting.samples, (begins, lies), why));
            }
            match before {
                Some((then, _)) if at <= then => continue,
                Some((then, before)) if at - then <= UNSEEN => {
                    keep(history, renting, (then, before), (at, &sample))?;
                    counted += 1;
                }
                _ => {}
            }
            last = Some(sample);
        }
        if let Some(last) = &last {
            let line = serde_json::to_string(last).map_err(|error| error.to_string())?;
            history.set_meta(LAST, &line)?;
        }
        history.set_meta(LINES_UNREAD, &passed.to_string())?;
        if read == 0 {
            history.set_meta(ANEW, &length.to_string())?;
        }
        place::stopped(history, &gained[..whole], read)?;
        let oldest = hour_of(now) - KEPT;
        for table in ["rent_hours", "rent_seen"] {
            let gone = format!("DELETE FROM {table} WHERE hour < ?1");
            history.db.execute(&gone, [oldest]).map_err(sql)?;
        }
        Ok(counted)
    })
}

/// How the journal's line of a pass that failed to take the samples in
/// opens. A line of the file's place forgotten opens otherwise
/// ([`place::OPENS`]), neither holding the other.
const FAILED: &str = "taking in the machines' samples: ";

/// Adds the span between two samples to the hours it lies in, by the
/// seconds of it in each.
fn keep(
    history: &History,
    renting: &Renting,
    (then, before): (f64, &Sample),
    (at, after): (f64, &Sample),
) -> Result<(), String> {
    let costs = renting.between(before, after, at - then);
    for (hour, seconds) in hours(then, at) {
        let part = seconds / (at - then);
        history
            .db
            .execute(
                "INSERT INTO rent_seen VALUES (?1, ?2) \
                 ON CONFLICT (hour) DO UPDATE SET seconds = seconds + excluded.seconds",
                params![hour, seconds],
            )
            .map_err(sql)?;
        for cost in &costs {
            history
                .db
                .execute(
                    "INSERT INTO rent_hours VALUES (?1, ?2, ?3, ?4) \
                     ON CONFLICT (hour, machine) DO UPDATE SET ran = ran + excluded.ran, \
                     disks = disks + excluded.disks",
                    params![hour, cost.machine, cost.ran * part, cost.disks * part],
                )
                .map_err(sql)?;
        }
    }
    Ok(())
}

/// What the hours kept say of rent at `now`. Before a first sample it
/// says nothing spent and no rate, and its notes say why, so a config
/// that names a file nobody writes isn't taken for machines that cost
/// nothing. A last sample kept ahead of the clock says nothing of now,
/// and the notes say its stamp, not that no sample was read; so too
/// one kept whose stamp doesn't read, which the notes say as that.
///
/// # Errors
///
/// When the history can't be read.
pub fn rent(history: &History, renting: &Renting, zone: &Zone, now: f64) -> Result<Rent, String> {
    tables(history)?;
    let kept = history
        .meta(LAST)
        .and_then(|line| serde_json::from_str::<Sample>(&line).ok())
        .and_then(|last| Some((parse(&last.at)?, last)));
    let ahead = kept.as_ref().map(|(seen, _)| *seen);
    let ahead = ahead.filter(|seen| is_ahead(*seen, now));
    let last = kept.filter(|(seen, _)| !is_ahead(*seen, now));
    let (spent, by_hour) = sums(history, zone, now)?;
    let (spent_today, spent_month) = spent
        .values()
        .fold((0.0, 0.0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
    let loose = last.as_ref().map_or(0.0, |(_, last)| renting.loose(last));
    // The rows are of the last sample whatever its age; only the rate
    // asks that it be within the hour.
    let of_last = last.as_ref().map_or(&[][..], |(_, last)| &last.machines);
    let machines = rows::rows(renting, of_last, &spent);
    // What the table has no rate for, asked once: the top's key and
    // the note that names them are of this one set, so neither says a
    // rate whole that the other says short (round 000463, F6, F14).
    let unpriced = last.as_ref().map(|(_, last)| renting.unpriced(last));
    let unpriced = unpriced.unwrap_or_default();
    let dropped = last.as_ref().map_or(0, |(_, last)| last.out_of_bounds());
    let listed = last.as_ref().filter(|(seen, _)| now - seen <= UNSEEN);
    let rate = listed.map(|_| loose + machines.values().map(|one| one.rate).sum::<f64>());
    let first: Option<i64> = history
        .db
        .query_row("SELECT MIN(hour) FROM rent_seen", [], |row| row.get(0))
        .map_err(sql)?;
    let about = |spent: f64| {
        if spent < 0.005 {
            String::new()
        } else {
            maybe_about(dollars(spent), true)
        }
    };
    let said = Said {
        rate: rate
            .map(about)
            .filter(|said| !said.is_empty())
            .map(|said| format!("{said} an hour"))
            .unwrap_or_default(),
        today: about(spent_today),
        month: about(spent_month),
    };
    let hours = first.is_some();
    let of_now = (last.as_ref(), ahead, hours);
    let notes = notes(history, renting, of_now, (&unpriced, dropped), zone, now);
    Ok(Rent {
        unread: false,
        rate,
        unpriced: Some(!unpriced.is_empty() || dropped > 0),
        today: spent_today,
        month: spent_month,
        hours: by_hour,
        machines,
        loose,
        seen: last
            .as_ref()
            .map(|(seen, _)| rfc3339(*seen))
            .unwrap_or_default(),
        from: first
            .map(|hour| rfc3339(hour_start(hour)))
            .unwrap_or_default(),
        said,
        notes,
    })
}

/// Each name's rent today and this month, the loose disks' under no
/// name.
type Spent = BTreeMap<String, (f64, f64)>;

/// Each name's rent, and the last twenty clock hours' rent in all,
/// oldest first.
fn sums(history: &History, zone: &Zone, now: f64) -> Result<(Spent, Vec<f64>), String> {
    let today = hour_of(zone.day_start(zone.day(now)));
    let month = hour_of(zone.day_start(Period::ThisMonth.days(zone, now).0));
    let oldest = hour_of(now) - SAID_HOURS + 1;
    let mut spent = Spent::new();
    let mut by_hour = vec![0.0; usize::try_from(SAID_HOURS).unwrap_or(0)];
    let mut statement = history
        .db
        .prepare("SELECT hour, machine, ran + disks FROM rent_hours WHERE hour >= ?1")
        .map_err(sql)?;
    let rows = statement
        .query_map([month.min(oldest)], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, f64>(2)?,
            ))
        })
        .map_err(sql)?;
    for row in rows {
        let (hour, machine, cost) = row.map_err(sql)?;
        let entry = spent.entry(machine).or_default();
        entry.0 += if hour >= today { cost } else { 0.0 };
        entry.1 += if hour >= month { cost } else { 0.0 };
        let slot = usize::try_from(hour - oldest).ok();
        if let Some(slot) = slot.and_then(|at| by_hour.get_mut(at)) {
            *slot += cost;
        }
    }
    Ok((spent, by_hour))
}

/// Why no last sample speaks of `now`: none is `kept`, or the one kept
/// is stamped `ahead` of the clock, or it doesn't read. One ahead is
/// said with its stamp and what the clock read when a pass first `met`
/// it so ([`met_ahead`]), both to the second and in UTC, so how far
/// apart they are shows; which of the two is wrong isn't known. The
/// pass's own clock is never said: the collection is written only when
/// its text differs, and a note that moved with the clock had it
/// written again every pass for as long as a clock stayed wrong.
/// Before a pass has met it, the stamp is said alone.
fn unlisted(kept: bool, ahead: Option<f64>, met: Option<f64>) -> String {
    match ahead {
        Some(at) => {
            let read = met.map_or_else(String::new, |met| {
                format!(
                    ", which read {} when that was first seen",
                    rfc3339(met.floor())
                )
            });
            format!(
                "The last sample counted is stamped {}, ahead of the clock{read}: nothing is \
                 said of now, and a reading from the file's start passes over every line the \
                 file has held whole since that reading began while the stamp stays ahead.",
                rfc3339(at.floor())
            )
        }
        None if kept => "The last sample kept doesn't read, so nothing is said of now: the \
                         next sample read takes its place, and a file read from its start \
                         is counted again."
            .to_owned(),
        None => "No sample has been read yet, so nothing is counted.".to_owned(),
    }
}

/// What the notes say where no last sample is kept and hours counted
/// are, as only other hands leave a history: not that no sample was
/// read.
const HOURS_ALONE: &str = "No last sample is kept, though hours counted are, so nothing is said \
                           of now: the next sample read takes its place, and a file read from \
                           its start is counted again.";

/// What the figures leave out or rest on, a sentence each, of the last
/// sample counted, or where none speaks of now, why ([`unlisted`]).
/// Whether `hours` counted are kept is the summing's own answer,
/// handed in: asked again here, an arm for hours that couldn't be
/// asked stood that no pass reached, since the summing fails on them
/// first (round 000435, F4, F10). That answer and the journal's own
/// (`place.rs`) are one under the watch's table, whose hour is never
/// null; a table of another shape, left by other hands, may part them
/// (round 000440, F11). What of the last sample is `unpriced`, and
/// how many of its disks are `dropped` for a size out of bounds, are
/// handed in too, the two rent's own key is said by.
fn notes(
    history: &History,
    renting: &Renting,
    (last, ahead, hours): (Option<&(f64, Sample)>, Option<f64>, bool),
    (unpriced, dropped): (&BTreeSet<String>, usize),
    zone: &Zone,
    now: f64,
) -> Vec<String> {
    let mut notes = vec![
        "Priced by a table of rates and not read from a bill, so every figure is about.".to_owned(),
        "A machine that started or stopped between two samples counts half that span.".to_owned(),
    ];
    let found = std::fs::metadata(&renting.samples);
    if found.is_err_and(|error| error.kind() == std::io::ErrorKind::NotFound) {
        notes.push("The samples file isn't there, so nothing new is counted.".to_owned());
    }
    let passed = history
        .meta(LINES_UNREAD)
        .and_then(|count| count.parse::<u64>().ok());
    if let Some(passed) = passed.filter(|passed| *passed > 0) {
        notes.push(format!(
            "Lines of the samples as they stand that didn't read, or were stamped ahead of \
             the clock: {passed}."
        ));
    }
    let Some((seen, _)) = last else {
        let kept = history.meta(LAST).is_some();
        let met = ahead.and_then(|at| met_of(history.meta(MET).as_deref(), at));
        // The hours speak only where no last sample is kept.
        notes.push(if hours && !kept {
            HOURS_ALONE.to_owned()
        } else {
            unlisted(kept, ahead, met)
        });
        return notes;
    };
    let seen = *seen;
    if now - seen > UNSEEN {
        notes.push(format!(
            "The machines were last listed at {}, so what they cost an hour now isn't said.",
            zone.clock(seen, now)
        ));
    }
    let today = zone.day_start(zone.day(now));
    let seconds: f64 = history
        .db
        .query_row(
            "SELECT COALESCE(SUM(seconds), 0) FROM rent_seen WHERE hour >= ?1",
            [hour_of(today)],
            |row| row.get(0),
        )
        .unwrap_or(0.0);
    let unseen = ((seen.min(now) - today - seconds) / 60.0).round();
    if unseen >= 1.0 {
        notes.push(format!(
            "Of today up to the last listing, {unseen} minutes lay between no two samples \
             and count nothing."
        ));
    }
    let named: Vec<String> = unpriced
        .iter()
        .take(NAMED)
        .map(|name| name.chars().take(NAME).collect())
        .collect();
    if !named.is_empty() {
        let more = match unpriced.len() - named.len() {
            0 => String::new(),
            more => format!(" and {more} more"),
        };
        notes.push(format!(
            "The table has no rate for {}{more}, which counts as nothing.",
            named.join(", ")
        ));
    }
    if dropped > 0 {
        notes.push(format!(
            "Disks listed at a size below nothing or over a million GB, which count as \
             nothing: {dropped}."
        ));
    }
    notes
}

#[cfg(test)]
#[path = "rent_kept_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "rent_kept_odd_tests.rs"]
mod odd_tests;

#[cfg(test)]
#[path = "rent_kept_edge_tests.rs"]
mod edge_tests;

#[cfg(test)]
#[path = "rent_kept_said_tests.rs"]
mod said_tests;

#[cfg(test)]
#[path = "rent_kept_short_tests.rs"]
mod short_tests;

#[cfg(test)]
#[path = "rent_kept_unpriced_tests.rs"]
mod unpriced_tests;
