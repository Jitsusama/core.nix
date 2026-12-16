//! What the machines rented for the work cost, beside what the models
//! do: on 14 December the fifty-two machines running cost, by one
//! estimate, about as much a day as the models' bill, and nothing said
//! so. No bill of theirs is read here. The cloud's own list of machines
//! is sampled a few times an hour into a file, by whoever may ask the
//! cloud, and each span between two samples is priced by a table of
//! rates the config holds: a running machine by its shape, a disk by its
//! kind and size, running or not. Every figure is therefore about, and
//! none reaches back before the first sample.

use crate::time::{HOUR, hour_of, hour_start};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// The hours the cloud bills a month of a disk as.
const MONTH: f64 = 730.0;

/// The longest two samples may be apart for the span between them to be
/// counted: past it nothing says what ran, so the span counts nothing
/// and is said as time unseen.
pub const UNSEEN: f64 = HOUR;

/// The state the cloud says of a machine that runs and so pays for its
/// shape; in any other it pays for its disks alone.
const RUNNING: &str = "RUNNING";

/// The most GB one disk is taken to hold, some fifteen times the
/// largest the cloud rents: a size past it, below nothing or no number
/// is a line gone wrong, and counts nothing rather than a month's rent.
const MOST_GB: f64 = 1_000_000.0;

/// Where the samples are and what each thing in them costs, as the
/// config says.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Renting {
    /// The samples of the cloud's list, a JSON line each.
    pub samples: PathBuf,
    /// What begins the name of a machine or a loose disk that's rented
    /// for the work; the list holds others' too. None named takes all.
    #[serde(default)]
    pub named: Vec<String>,
    /// Dollars an hour a running machine of each shape costs.
    #[serde(default)]
    pub shapes: BTreeMap<String, f64>,
    /// Dollars a month a GB of each kind of disk costs.
    #[serde(default)]
    pub disks: BTreeMap<String, f64>,
}

/// The cloud's list as it was read at one instant.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Sample {
    /// When the list was read, RFC 3339.
    pub at: String,
    #[serde(default)]
    pub machines: Vec<Machine>,
    /// The disks no machine uses, which pay all the same.
    #[serde(default)]
    pub unattached: Vec<Disk>,
}

/// What a rate leaves out: what the table has no rate for, and the
/// disks the price drops for their size. The one answer a machine's
/// row, rent's top and the notes are each said by. The row asked one
/// rule and the top another, the same two things written twice, and
/// only the cases held them to each other (round 000472, F4).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Short {
    /// The shapes of running machines and the kinds of disks the
    /// table has no rate for, which count as nothing.
    pub unpriced: BTreeSet<String>,
    /// What holds the disks of a size out of bounds
    /// ([`Disk::out_of_bounds`]), dropped whatever their kind, and
    /// how many of its disks are, as the list has them: a machine
    /// once by its name however many, and each loose disk as loose
    /// by its own. So what is kept is no more than the line read: a
    /// name for every dropped disk was a machine's name times its
    /// disks (round 000486, F12).
    pub dropped: Vec<(String, usize)>,
}

impl Short {
    /// Whether the rate leaves anything out.
    pub fn any(&self) -> bool {
        !self.unpriced.is_empty() || !self.dropped.is_empty()
    }

    /// How many disks are dropped for a size out of bounds.
    pub fn disks_dropped(&self) -> usize {
        self.dropped.iter().map(|(_, disks)| disks).sum()
    }

    /// This with what `other` leaves out after it.
    fn and(mut self, other: Self) -> Self {
        self.unpriced.extend(other.unpriced);
        self.dropped.extend(other.dropped);
        self
    }
}

/// One machine of the list. What else the list says of it is passed over.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Machine {
    pub name: String,
    pub state: String,
    pub shape: String,
    /// When it was made, as the cloud writes it.
    #[serde(default)]
    pub made: String,
    #[serde(default)]
    pub disks: Vec<Disk>,
}

impl Machine {
    /// Whether the cloud says it runs, and so pays for its shape.
    pub fn runs(&self) -> bool {
        self.state == RUNNING
    }
}

/// One disk: a machine's, or a loose one by its name.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Disk {
    #[serde(default)]
    pub name: String,
    pub kind: String,
    pub gb: f64,
}

impl Disk {
    /// Whether its size is one the price counts: above nothing and no
    /// more than [`MOST_GB`].
    fn counts(&self) -> bool {
        self.gb > 0.0 && self.gb <= MOST_GB
    }

    /// Whether its size is below nothing, over [`MOST_GB`] or no
    /// number: a line gone wrong, which the price drops over a disk
    /// somebody pays for, so a rate is short of it whatever its kind.
    /// A disk of no GB is neither this nor counted: it takes nothing
    /// from a rate at any price, so no rate is short of it. The two
    /// were one answer, and a rate short of a disk out of bounds was
    /// said whole (round 000469, F1, F12, F14). It is asked as what
    /// isn't within the bounds: asked as below or over, a size that
    /// is no number was neither, and nothing said it was dropped
    /// (round 000472, F14).
    fn out_of_bounds(&self) -> bool {
        !(0.0..=MOST_GB).contains(&self.gb)
    }
}

/// What one thing cost over a span, in dollars: a machine by its name,
/// or the loose disks together under no name.
#[derive(Debug, Clone, PartialEq)]
pub struct Cost {
    pub machine: String,
    /// For running, by its shape.
    pub ran: f64,
    /// For its disks, running or not.
    pub disks: f64,
}

impl Renting {
    /// Whether `name` is of a thing rented for the work.
    fn ours(&self, name: &str) -> bool {
        self.named.is_empty()
            || self
                .named
                .iter()
                .any(|mark| name.starts_with(mark.as_str()))
    }

    /// `sample` with only what's rented for the work in it.
    pub fn of_ours(&self, mut sample: Sample) -> Sample {
        sample.machines.retain(|machine| self.ours(&machine.name));
        sample.unattached.retain(|disk| self.ours(&disk.name));
        sample
    }

    /// Dollars an hour `machine` costs while it runs, beyond its disks.
    fn runs_at(&self, machine: &Machine) -> f64 {
        if machine.runs() {
            self.shapes.get(&machine.shape).copied().unwrap_or(0.0)
        } else {
            0.0
        }
    }

    /// Dollars an hour `disks` cost; nothing for none, where a sum of no
    /// numbers would say a zero below nothing.
    fn held_at(&self, disks: &[Disk]) -> f64 {
        let price = |disk: &Disk| self.disks.get(&disk.kind).copied().unwrap_or(0.0);
        let sized = disks.iter().filter(|disk| disk.counts());
        let held: f64 = sized.map(|disk| disk.gb * price(disk) / MONTH).sum();
        if held > 0.0 { held } else { 0.0 }
    }

    /// Dollars an hour `machine` costs as it's listed: its shape while it
    /// runs, and its disks.
    pub fn rate(&self, machine: &Machine) -> f64 {
        self.runs_at(machine) + self.held_at(&machine.disks)
    }

    /// Dollars an hour the loose disks of `sample` cost.
    pub fn loose(&self, sample: &Sample) -> f64 {
        self.held_at(&sample.unattached)
    }

    /// The kinds the table has no rate for among those of `disks` of
    /// any size but none. A disk of no GB takes nothing from a rate
    /// whatever its kind: asked of its kind alone, it said a rate
    /// short that was whole (round 000463, F1, F8, F12, F17). One out
    /// of bounds is still named, as a disk the rate is short of.
    fn kinds_unpriced<'a>(&'a self, disks: &'a [Disk]) -> impl Iterator<Item = &'a String> {
        let sized = disks
            .iter()
            .filter(|disk| disk.counts() || disk.out_of_bounds());
        let kinds = sized.map(|disk| &disk.kind);
        kinds.filter(|kind| !self.disks.contains_key(*kind))
    }

    /// What `machine`'s rate leaves out: its shape while it runs,
    /// where the table has no rate for it, the kinds of its disks the
    /// table has no rate for, and its disks dropped for a size out of
    /// bounds, of a kind with a rate or without, running or not.
    pub fn short_of(&self, machine: &Machine) -> Short {
        let mut unpriced: BTreeSet<_> = self.kinds_unpriced(&machine.disks).cloned().collect();
        if machine.runs() && !self.shapes.contains_key(&machine.shape) {
            unpriced.insert(machine.shape.clone());
        }
        let out = machine.disks.iter().filter(|disk| disk.out_of_bounds());
        let holder = || match machine.name.as_str() {
            "" => "a machine with no name".to_owned(),
            name => name.to_owned(),
        };
        let dropped = Some(out.count()).filter(|disks| *disks > 0);
        Short {
            unpriced,
            dropped: dropped.map(|disks| (holder(), disks)).into_iter().collect(),
        }
    }

    /// What a rate of all `sample` lists leaves out: each machine's
    /// and the loose disks' together.
    pub fn short(&self, sample: &Sample) -> Short {
        let machines = sample.machines.iter();
        let theirs = machines.map(|machine| self.short_of(machine));
        let out = sample.unattached.iter().filter(|disk| disk.out_of_bounds());
        let held = |disk: &Disk| match disk.name.as_str() {
            "" => "a loose disk".to_owned(),
            name => format!("loose {name}"),
        };
        let loose = Short {
            unpriced: self.kinds_unpriced(&sample.unattached).cloned().collect(),
            dropped: out.map(|disk| (held(disk), 1)).collect(),
        };
        theirs.fold(Short::default(), Short::and).and(loose)
    }

    /// What each thing cost over the `seconds` between two samples: half
    /// the span at what it costs an hour as the one sample lists it, and
    /// half as the other does, since nothing says when it changed. So a
    /// machine running in both ran the whole span and one running in one
    /// of the two half of it, and a disk both list pays the whole and one
    /// only one lists half, on a machine or loose: a disk that moved
    /// between a machine and the loose list, as one left loose by a
    /// machine deleted, pays once. The loose disks are summed and not
    /// told apart, so two of one name are each counted, as two machines
    /// of one name are under it.
    pub fn between(&self, before: &Sample, after: &Sample, seconds: f64) -> Vec<Cost> {
        let half = seconds / HOUR / 2.0;
        let mut machines: BTreeMap<&str, Cost> = BTreeMap::new();
        for machine in before.machines.iter().chain(&after.machines) {
            let cost = machines.entry(&machine.name).or_insert_with(|| Cost {
                machine: machine.name.clone(),
                ran: 0.0,
                disks: 0.0,
            });
            cost.ran += self.runs_at(machine) * half;
            cost.disks += self.held_at(&machine.disks) * half;
        }
        let mut costs: Vec<Cost> = machines.into_values().collect();
        costs.push(Cost {
            machine: String::new(),
            ran: 0.0,
            disks: (self.loose(before) + self.loose(after)) * half,
        });
        costs
    }

    /// Who asked for a machine, where its name says: the word after the
    /// mark its name begins with, when a number follows it, as
    /// `<mark><asker>-<when made>` names one.
    pub fn asker(&self, name: &str) -> String {
        let marks = self
            .named
            .iter()
            .filter(|mark| name.starts_with(mark.as_str()));
        let rest = marks
            .max_by_key(|mark| mark.len())
            .map_or(name, |mark| &name[mark.len()..]);
        match rest.split_once('-') {
            Some((asker, made)) if !asker.is_empty() && made.parse::<u64>().is_ok() => {
                asker.to_uppercase()
            }
            _ => String::new(),
        }
    }
}

/// The clock hours a span from `from` to `to` lies in, each with the
/// seconds of the span in it.
pub fn hours(from: f64, to: f64) -> Vec<(i64, f64)> {
    (hour_of(from)..=hour_of(to))
        .map(|hour| {
            let (start, end) = (hour_start(hour), hour_start(hour + 1));
            (hour, to.min(end) - from.max(start))
        })
        .filter(|(_, seconds)| *seconds > 0.0)
        .collect()
}

#[cfg(test)]
#[path = "rent_tests.rs"]
pub(crate) mod tests;
