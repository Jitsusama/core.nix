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

/// One disk: a machine's, or a loose one by its name.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Disk {
    #[serde(default)]
    pub name: String,
    pub kind: String,
    pub gb: f64,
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
        if machine.state == RUNNING {
            self.shapes.get(&machine.shape).copied().unwrap_or(0.0)
        } else {
            0.0
        }
    }

    /// Dollars an hour `disks` cost; nothing for none, where a sum of no
    /// numbers would say a zero below nothing.
    fn held_at(&self, disks: &[Disk]) -> f64 {
        let price = |disk: &Disk| self.disks.get(&disk.kind).copied().unwrap_or(0.0);
        let held: f64 = disks.iter().map(|disk| disk.gb * price(disk) / MONTH).sum();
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

    /// The shapes of running machines and the kinds of disks in `sample`
    /// the table has no rate for, which count as nothing.
    pub fn unpriced(&self, sample: &Sample) -> BTreeSet<String> {
        let shapes = sample
            .machines
            .iter()
            .filter(|machine| machine.state == RUNNING)
            .map(|machine| &machine.shape)
            .filter(|shape| !self.shapes.contains_key(*shape));
        let disks = sample.machines.iter().flat_map(|machine| &machine.disks);
        let kinds = disks
            .chain(&sample.unattached)
            .map(|disk| &disk.kind)
            .filter(|kind| !self.disks.contains_key(*kind));
        shapes.chain(kinds).cloned().collect()
    }

    /// What each thing cost over the `seconds` between two samples. A
    /// machine running in both ran the whole span, and one running in one
    /// of the two half of it, since nothing says when it changed; every
    /// disk listed in either pays for the whole.
    pub fn between(&self, before: &Sample, after: &Sample, seconds: f64) -> Vec<Cost> {
        let hours = seconds / HOUR;
        let by_name = |sample: &'_ Sample| -> BTreeMap<String, Machine> {
            let machines = sample.machines.iter().cloned();
            machines
                .map(|machine| (machine.name.clone(), machine))
                .collect()
        };
        let (was, is) = (by_name(before), by_name(after));
        let names: BTreeSet<&String> = was.keys().chain(is.keys()).collect();
        let mut costs: Vec<Cost> = names
            .into_iter()
            .filter_map(|name| {
                let listed = is.get(name).or_else(|| was.get(name))?;
                let ran: f64 = [was.get(name), is.get(name)]
                    .into_iter()
                    .flatten()
                    .map(|machine| self.runs_at(machine) / 2.0)
                    .sum();
                Some(Cost {
                    machine: name.clone(),
                    ran: ran * hours,
                    disks: self.held_at(&listed.disks) * hours,
                })
            })
            .collect();
        let mut loose: BTreeMap<&str, &Disk> = BTreeMap::new();
        for disk in before.unattached.iter().chain(&after.unattached) {
            loose.insert(&disk.name, disk);
        }
        let loose: Vec<Disk> = loose.into_values().cloned().collect();
        costs.push(Cost {
            machine: String::new(),
            ran: 0.0,
            disks: self.held_at(&loose) * hours,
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
