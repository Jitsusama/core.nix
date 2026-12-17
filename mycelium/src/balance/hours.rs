//! What the machines that cost money carried over a stretch of the
//! readings kept each minute: the mean of what each reading said of
//! them, the share of their cores busy over the whole stretch, and the
//! reading with the most cores busy. An hour of it is the figure a unit
//! sends; a day of it says what size the realm should be.
//!
//! Some machines that cost money refuse work, and no reading starts or
//! stops one, so a stretch says apart what those a verdict is said of
//! carried ([`Weighed`]): a count of machines the work needed is of
//! them.
//!
//! Only readings that say what paid machines carry count, so a minute
//! the node missed, or one kept before readings said it, neither lowers
//! a mean nor counts as an idle one. With none that says it there is
//! nothing to say, and the asker is told so rather than shown zeroes.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use super::pack::unplaced::Unplaced;
use super::{MEASURES, Pack, Paid, Reading};

/// What the machines that cost money carried over a stretch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stretch {
    /// The name of the readings' definitions.
    pub measures: String,
    /// How many hours back were read.
    pub hours: u16,
    /// How many readings of them said what paid machines carry.
    pub readings: usize,
    /// When the first of those was read.
    pub from: String,
    /// When the last of those was read.
    pub to: String,
    /// The mean of what each said.
    pub mean: Mean,
    /// How many of them had a machine that took work and didn't say how
    /// many sessions it held: with any, `mean.sessions` is a least. It is
    /// counted, since over a long stretch one such reading moves a mean
    /// by less than the hundredth it is said to.
    #[serde(default)]
    pub short: usize,
    /// The share of the cores that took work that was busy, over the
    /// whole stretch: every reading's busy cores over every reading's
    /// cores. None where no reading had cores to say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used: Option<f64>,
    /// The reading with the most cores busy.
    pub busiest: Busiest,
    /// The reading that needed the most cores, where one says what
    /// its machines weighed carry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needed: Option<Needed>,
    /// What the machines weighed carried, where a reading says their
    /// sums.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weighed: Option<Weighed>,
}

/// The mean over a stretch of what each reading's [`Paid`] said, each to
/// a hundredth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mean {
    /// Machines that cost money.
    pub machines: f64,
    /// Those of them that took work.
    pub ready: f64,
    /// Those of them stopped.
    pub stopped: f64,
    /// Those that took work and said then how busy their cores were: the
    /// machines the cores are summed over.
    pub measured: f64,
    /// The cores of those.
    pub cores: f64,
    /// How many of those cores were busy.
    pub cores_busy: f64,
    /// Those that took work and said then how many sessions they held:
    /// with fewer than `ready`, `sessions` is a least.
    pub holding: f64,
    /// The sessions held on those that took work.
    pub sessions: f64,
}

/// The reading of a stretch with the most cores busy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Busiest {
    /// When it was read.
    pub at: String,
    /// The cores that took work then.
    pub cores: u32,
    /// How many of them were busy.
    pub cores_busy: f64,
}

/// The reading of a stretch that needed the most cores: those its
/// machines weighed had taken and those of the runs machines held
/// unplaced, as its verdict counted them together.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Needed {
    /// When it was read.
    pub at: String,
    /// The cores needed then.
    pub cores: f64,
    /// How many of them were of runs held unplaced.
    pub unplaced: u32,
}

impl Needed {
    /// What `reading` needed, or none where its pack says no cores
    /// taken.
    fn of(reading: &Reading) -> Option<Self> {
        let pack = reading.pack.as_deref()?;
        let unplaced = pack.unplaced.as_ref().map_or(0, |held| held.cores);
        Some(Self {
            at: reading.at.clone(),
            cores: pack.cores_taken? + f64::from(unplaced),
            unplaced,
        })
    }
}

/// What the machines weighed carried over a stretch: the stretch's
/// figures of the machines a reading's verdict is said of, by the
/// readings whose packs say their sums, and not the list of them a
/// pack names so.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weighed {
    /// How many readings said their sums: no other is counted here.
    pub readings: usize,
    /// The mean of how many were weighed, to a hundredth.
    pub machines: f64,
    /// The mean of how many of those said their figures: the cores
    /// are theirs.
    pub saying: f64,
    /// The mean of the cores work may use on those.
    pub cores: f64,
    /// The reading in which they had taken the most with the cores
    /// held unplaced that asked for one more beside them, as its
    /// verdict counted those ([`Unplaced::asking`]): the later of two
    /// that tie, so a stretch read again says the same.
    pub asked: Needed,
    /// The reading in which a run had been held unplaced longest,
    /// the later of two that tie: none where none said one held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waited: Option<Waited>,
}

/// The reading of a stretch in which a run had been held unplaced
/// longest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waited {
    /// When it was read.
    pub at: String,
    /// How long the run held longest had waited then, in seconds.
    pub seconds: u64,
    /// The cores of every run held then.
    pub cores: u32,
}

impl Weighed {
    /// What the packs of `readings` that say their sums carried, or
    /// none where none says them.
    fn over<'a>(readings: impl Iterator<Item = &'a Reading>) -> Option<Self> {
        let sums = |reading: &'a Reading| {
            let pack = reading.pack.as_deref()?;
            Some((reading, pack, pack.cores?, pack.cores_taken?))
        };
        let said: Vec<(&Reading, &Pack, u32, f64)> = readings.filter_map(sums).collect();
        let whole = |count: usize| f64::from(u32::try_from(count).unwrap_or(u32::MAX));
        let mean = |of: &dyn Fn(&Pack, u32) -> f64| {
            let sum: f64 = said
                .iter()
                .map(|(_, pack, cores, _)| of(pack, *cores))
                .sum();
            (sum / whole(said.len()) * 100.0).round() / 100.0
        };
        let asked = said.iter().map(|(reading, pack, _, taken)| {
            let asks = |held: &&Unplaced| Unplaced::asking(Some(*held)) > 0.0;
            let unplaced = pack.unplaced.as_ref().filter(asks);
            let unplaced = unplaced.map_or(0, |held| held.cores);
            Needed {
                at: reading.at.clone(),
                cores: taken + f64::from(unplaced),
                unplaced,
            }
        });
        let waited = said.iter().filter_map(|(reading, pack, ..)| {
            let held = pack.unplaced.as_ref()?;
            Some(Waited {
                at: reading.at.clone(),
                seconds: held.longest_seconds,
                cores: held.cores,
            })
        });
        Some(Self {
            asked: asked.max_by(|one, other| one.cores.total_cmp(&other.cores))?,
            waited: waited.max_by_key(|one| one.seconds),
            readings: said.len(),
            machines: mean(&|pack, _| whole(pack.machines)),
            saying: mean(&|pack, _| whole(pack.saying().len())),
            cores: mean(&|_, cores| f64::from(cores)),
        })
    }
}

/// Which of `readings` were read in the `hours` from `since` on, under
/// today's definitions. One stamped past their end is no part of them:
/// counted, it would sit in every stretch asked until its time came.
#[must_use]
pub fn within(readings: &[Reading], since: jiff::Timestamp, hours: u16) -> Vec<&Reading> {
    let until = since
        .checked_add(jiff::SignedDuration::from_hours(i64::from(hours)))
        .ok();
    readings
        .iter()
        .filter(|reading| reading.measures == MEASURES)
        .filter(|reading| {
            reading.at.parse().is_ok_and(|at: jiff::Timestamp| {
                at >= since && until.is_none_or(|until| at <= until)
            })
        })
        .collect()
}

/// What the machines that cost money carried over the `hours` since
/// `since`, by the `readings` kept in them that say it, or nothing where
/// none does.
#[must_use]
pub fn over(readings: &[Reading], since: jiff::Timestamp, hours: u16) -> Option<Stretch> {
    let said: Vec<(&Reading, &Paid)> = within(readings, since, hours)
        .into_iter()
        .filter_map(|reading| Some((reading, reading.paid.as_deref()?)))
        .collect();
    let (first, _) = said.first()?;
    let (last, _) = said.last()?;
    let (busiest, most) = said
        .iter()
        .max_by(|(_, one), (_, other)| one.cores_busy.total_cmp(&other.cores_busy))?;
    // A count past what 32 bits hold is no count of machines, sessions
    // or kept readings, so it is held there rather than cast inexactly.
    let whole = |count: usize| f64::from(u32::try_from(count).unwrap_or(u32::MAX));
    let count = whole(said.len());
    let mean = |of: &dyn Fn(&Paid) -> f64| {
        let sum: f64 = said.iter().map(|(_, paid)| of(paid)).sum();
        (sum / count * 100.0).round() / 100.0
    };
    let cores: f64 = said.iter().map(|(_, paid)| f64::from(paid.cores)).sum();
    let busy: f64 = said.iter().map(|(_, paid)| paid.cores_busy).sum();
    let needed = said.iter().filter_map(|(reading, _)| Needed::of(reading));
    Some(Stretch {
        measures: MEASURES.to_owned(),
        hours,
        readings: said.len(),
        from: first.at.clone(),
        to: last.at.clone(),
        mean: Mean {
            machines: mean(&|paid| whole(paid.machines)),
            ready: mean(&|paid| whole(paid.ready)),
            stopped: mean(&|paid| whole(paid.stopped)),
            measured: mean(&|paid| whole(paid.measured)),
            cores: mean(&|paid| f64::from(paid.cores)),
            cores_busy: mean(&|paid| paid.cores_busy),
            holding: mean(&|paid| whole(paid.holding)),
            sessions: mean(&|paid| whole(paid.sessions)),
        },
        short: said
            .iter()
            .filter(|(_, paid)| paid.holding < paid.ready)
            .count(),
        used: (cores > 0.0).then(|| (busy / cores * 1000.0).round() / 1000.0),
        busiest: Busiest {
            at: busiest.at.clone(),
            cores: most.cores,
            cores_busy: most.cores_busy,
        },
        needed: needed.max_by(|one, other| one.cores.total_cmp(&other.cores)),
        weighed: Weighed::over(said.iter().map(|(reading, _)| *reading)),
    })
}

/// A stretch as a person reads it, in a line, for `realm`.
#[must_use]
pub fn stretch_said(stretch: &Stretch, realm: &str) -> String {
    let Stretch {
        hours,
        readings,
        mean,
        short,
        used,
        busiest,
        needed,
        ..
    } = stretch;
    let last = if *hours == 1 {
        "the last hour".to_owned()
    } else {
        format!("the last {hours} hours")
    };
    let counted = if *readings == 1 {
        "reading"
    } else {
        "readings"
    };
    let machines = tidy(mean.machines);
    let cost = if machines == "1" {
        "machine costs"
    } else {
        "machines cost"
    };
    let mut said = format!(
        "{realm} · {last}, {readings} {counted}: {machines} {cost} money, {} ready",
        tidy(mean.ready)
    );
    // A mean under a twentieth of a machine reads as none.
    let stopped = tidy(mean.stopped);
    if stopped != "0" {
        let _ = write!(said, ", {stopped} stopped");
    }
    // Past a day a time alone names two readings, so its day is said.
    let clock = if *hours > 24 {
        "%-d %b %H:%MZ"
    } else {
        "%H:%MZ"
    };
    let when = |at: &String| {
        at.parse().map_or_else(
            |_| at.clone(),
            |at: jiff::Timestamp| at.strftime(clock).to_string(),
        )
    };
    if let Some(used) = used {
        let at = when(&busiest.at);
        let _ = write!(
            said,
            "; {:.0} of {:.0} cores busy ({:.0}%)",
            mean.cores_busy,
            mean.cores,
            used * 100.0
        );
        // Fewer said their cores than took work, so the cores are fewer
        // than the ready machines': said, or it reads as a smaller realm.
        let (measured, ready) = (tidy(mean.measured), tidy(mean.ready));
        if measured != ready {
            let say = if measured == "1" { "says" } else { "say" };
            let _ = write!(said, " on the {measured} that {say}");
        }
        let _ = write!(
            said,
            ", at most {:.0} of {} at {at}",
            busiest.cores_busy, busiest.cores
        );
    }
    if let Some(needed) = needed {
        let at = when(&needed.at);
        let _ = write!(said, "; at most {:.0} cores needed at {at}", needed.cores);
        if needed.unplaced > 0 {
            let _ = write!(said, ", {} of them held unplaced", needed.unplaced);
        }
    }
    // One that took work didn't say how many it held, so it added only
    // those the mesh knew: a least, said as one.
    let floor = if *short > 0 { "at least " } else { "" };
    let sessions = tidy(mean.sessions);
    let held = if sessions == "1" {
        "session"
    } else {
        "sessions"
    };
    let _ = write!(said, "; {floor}{sessions} {held}");
    said
}

/// A mean as a person reads it: whole where it is, else to a tenth.
fn tidy(mean: f64) -> String {
    if (mean - mean.round()).abs() < 0.05 {
        format!("{mean:.0}")
    } else {
        format!("{mean:.1}")
    }
}
