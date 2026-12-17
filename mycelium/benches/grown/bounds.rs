//! What was measured, each beside the bound a person or a cell would
//! feel it by, and the table and file a run ends in.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use crate::day::Day;
use crate::home::MACHINE_PART;

/// What a run of a realm alone on a person's machine leaves out
/// beside [`LEFT`].
const LEFT_ALONE: [&str; 2] = [
    "links between machines: every cell is on one machine's node, where 15,000 would be \
     spread over many, each node holding the others' sessions by a link",
    "the worker socket: cells here are a harness's files and watches on a person's \
     machine, not a worker machine's sessions, which say their presence to their node",
];

/// What a run of a realm spread over workers leaves out beside
/// [`LEFT`].
const LEFT_SPREAD: [&str; 4] = [
    "machines apart: every node runs on the one machine, each link a pipe between two \
     processes there, so no network's delay or loss is in any figure, and of its cost \
     only the bytes each node says it sent",
    "cells beside the person: every cell is on a worker, none on the person's machine",
    "a worker's hold of its sessions: each cell is a connection of this one process, \
     with no account, fence or process of its own",
    "what a node holds as it starts: no message lies in any store and no quest is laid",
];

/// What a run of one part of a realm run as parts leaves out, in
/// place of the first of [`LEFT_SPREAD`].
const LEFT_PARTS: &str = "machines apart: the nodes run on as many machines as the realm has parts, each \
     link between two of them dialled as `ssh` is; a link between two workers of one \
     part is still a pipe, a message's time from written to heard on another part's \
     machine is read off two machines' clocks and is as true as they agree, and this \
     table counts this part's cells alone, so the realm's count is every part's together";

/// The shape of the realm a run held.
#[derive(Clone, Copy)]
pub struct Shape {
    /// How many cells each worker's machine holds, where it is spread.
    pub a_machine: Option<usize>,
    /// Which part this run is and of how many, where the realm is run
    /// as parts.
    pub part: Option<(usize, usize)>,
    /// The second since the epoch the hold every part shares began,
    /// once this part was told it: what says its result is of one run
    /// with the others'.
    pub begin: Option<u64>,
}

/// What every run leaves out, whichever shape its realm has, said
/// with every result so no count is read as more than it is.
const LEFT: [&str; 6] = [
    "the harness: no session's own work on each message, presence or minute is run, so \
     what a pi process pays to hear is not in any figure",
    "need routing in the harness: the three lists a need is routed by are timed, the \
     routing itself and its census of presences are not run",
    "receptors: no cell says a sense and no receptor feeds, so the tray is empty",
    "shared quests: quests are indexed and listed on one machine and shared with none",
    "the launcher's daemon, the map and the terminal: the words each asks of the node \
     are timed, the programs are not run",
    "parks, wakes, holds, carries and starts: every cell runs for the whole of a run",
];

/// The bound a measure is held to.
#[derive(Clone)]
pub struct Bound {
    /// The most it may be.
    most: f64,
    /// What is felt past it, and where the figure is from.
    why: &'static str,
}

/// One thing measured.
#[derive(Clone)]
pub struct Measure {
    /// The part of the mycelium it is of.
    part: &'static str,
    /// What was measured.
    name: String,
    /// What it came to.
    value: f64,
    /// What it is counted in.
    unit: &'static str,
    /// The bound it is held to, where it has one.
    bound: Option<Bound>,
    /// What else is to be said of it.
    note: Option<String>,
}

impl Measure {
    /// A measure with no bound.
    pub fn said(
        part: &'static str,
        name: impl Into<String>,
        value: f64,
        unit: &'static str,
    ) -> Self {
        Self {
            part,
            name: name.into(),
            value,
            unit,
            bound: None,
            note: None,
        }
    }

    /// This held to `most`, for `why`.
    pub fn within(mut self, most: f64, why: &'static str) -> Self {
        self.bound = Some(Bound { most, why });
        self
    }

    /// This with `note` said beside it.
    pub fn noted(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// How many times its bound it came to, where it is past it.
    fn past(&self) -> Option<f64> {
        let bound = self.bound.as_ref()?;
        (self.value > bound.most).then(|| {
            if bound.most > 0.0 {
                self.value / bound.most
            } else {
                f64::INFINITY
            }
        })
    }

    /// This as the result file holds it.
    fn written(&self) -> Value {
        let mut written = json!({
            "part": self.part,
            "name": self.name,
            "value": self.value,
            "unit": self.unit,
        });
        if let Some(bound) = &self.bound {
            written["bound"] = json!(bound.most);
            written["why"] = json!(bound.why);
            written["past"] = json!(self.past().is_some());
        }
        if let Some(note) = &self.note {
            written["note"] = json!(note);
        }
        written
    }
}

/// One realm's measures.
pub struct Step {
    /// How many cells it held.
    pub cells: usize,
    /// What was measured of it.
    pub measures: Vec<Measure>,
}

impl Step {
    /// Whether any measure of it is past its bound.
    pub fn failed(&self) -> bool {
        !self.failing().is_empty()
    }

    /// Whether the machine it ran on had no processor to spare, so
    /// what else is past its bound may be the machine's.
    fn on_a_full_machine(&self) -> bool {
        self.failing()
            .iter()
            .any(|measure| measure.part == MACHINE_PART)
    }

    /// The measures past their bounds, the furthest past first.
    fn failing(&self) -> Vec<&Measure> {
        let mut failing: Vec<(&Measure, f64)> = self
            .measures
            .iter()
            .filter_map(|measure| Some((measure, measure.past()?)))
            .collect();
        failing.sort_by(|one, other| other.1.total_cmp(&one.1));
        failing.into_iter().map(|(measure, _)| measure).collect()
    }

    /// Prints every measure, raw, and then what is past its bound.
    pub fn print(&self) {
        println!(
            "{:>6}  {:<9} {:<44} {:>12} {:<10} {:>10}",
            "cells", "part", "measure", "value", "unit", "bound"
        );
        for measure in &self.measures {
            println!(
                "{:>6}  {:<9} {:<44} {:>12.1} {:<10} {:>10}  {}{}",
                self.cells,
                measure.part,
                measure.name,
                measure.value,
                measure.unit,
                measure
                    .bound
                    .as_ref()
                    .map_or_else(|| "-".to_owned(), |bound| format!("{:.1}", bound.most)),
                if measure.past().is_some() { "PAST" } else { "" },
                measure
                    .note
                    .as_ref()
                    .map_or_else(String::new, |note| format!(" ({note})")),
            );
        }
        let failing = self.failing();
        if failing.is_empty() {
            println!("{} cells: every measure is inside its bound", self.cells);
        }
        for measure in failing {
            println!(
                "{} cells, PAST ITS BOUND: {}, {}: {:.1} {} against {:.1}: {}",
                self.cells,
                measure.part,
                measure.name,
                measure.value,
                measure.unit,
                measure.bound.as_ref().map_or(0.0, |bound| bound.most),
                measure.bound.as_ref().map_or("", |bound| bound.why),
            );
        }
    }
}

/// The count a run is for: the most cells held with every measure
/// inside its bound, and the part furthest past its bound above that,
/// with whether the machine was full there.
fn count(steps: &[Step]) -> (usize, Option<(usize, &Measure, bool)>) {
    let mut held = 0;
    for step in steps {
        if let Some(first) = step.failing().first() {
            return (held, Some((step.cells, first, step.on_a_full_machine())));
        }
        held = step.cells;
    }
    (held, None)
}

/// What a run leaves out: of a realm spread over workers, as one part
/// of several or whole, or of one alone on a person's machine.
fn left(shape: Shape) -> Vec<&'static str> {
    let of_shape: Vec<&str> = match (shape.a_machine, shape.part) {
        (None, _) => LEFT_ALONE.to_vec(),
        (Some(_), None) => LEFT_SPREAD.to_vec(),
        (Some(_), Some(_)) => std::iter::once(LEFT_PARTS)
            .chain(LEFT_SPREAD.iter().skip(1).copied())
            .collect(),
    };
    of_shape.into_iter().chain(LEFT).collect()
}

/// Prints the count, and what a run here leaves out.
pub fn print_count(steps: &[Step], seconds: u64, shape: Shape) {
    let (held, failed) = count(steps);
    if let Some((part, of)) = shape.part {
        println!(
            "PART {part} OF {of}: the count below is this part's alone; the realm held a \
             size only where every part did"
        );
    }
    println!("THE COUNT: {held} cells held for {seconds} s with every measure inside its bound");
    if let Some((cells, measure, full)) = failed {
        println!(
            "furthest past its bound at {cells} cells: {}, {}",
            measure.part, measure.name
        );
        if full {
            println!(
                "at {cells} cells THE MACHINE WAS FULL: what is past its bound there may be \
                 the machine's, not the mycelium's, until a run with processors to spare \
                 says the same"
            );
        }
    }
    println!("not exercised by this run:");
    for left in left(shape) {
        println!("  - {left}");
    }
}

/// Writes the whole result to `out` as JSON.
pub fn write(
    out: &Path,
    mycelium: &Path,
    day: &Day,
    seconds: u64,
    shape: Shape,
    steps: &[Step],
) -> io::Result<()> {
    let (held, failed) = count(steps);
    let result = json!({
        "at": jiff::Timestamp::now().to_string(),
        "load": load(),
        "mycelium": mycelium,
        "hold_seconds": seconds,
        "cells_a_machine": shape.a_machine,
        "part": shape.part.map(|(part, of)| json!({"part": part, "of": of, "begin": shape.begin})),
        "day": day.written(),
        "count": {
            "cells_held": held,
            "failed_first": failed.map(|(cells, measure, full)| json!({
                "cells": cells,
                "measure": measure.written(),
                "machine_full": full,
            })),
        },
        "steps": steps.iter().map(|step| json!({
            "cells": step.cells,
            "measures": step.measures.iter().map(Measure::written).collect::<Vec<_>>(),
            "past_bound": step.failing().iter().map(|measure| measure.written()).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "not_exercised": left(shape),
    });
    fs::write(out, format!("{result:#}\n"))
}

/// The machine's load as a step starts, since a figure is only as
/// quiet as the machine was.
pub fn load() -> String {
    // A machine that can't say its load is printed as that, never as
    // a quiet one.
    fs::read_to_string("/proc/loadavg").map_or_else(
        |_| "load: unknown".to_owned(),
        |load| format!("load: {}", load.trim()),
    )
}

/// The value `per_mille` of the way along `sorted`, or nothing of
/// none.
pub fn at(sorted: &[f64], per_mille: usize) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[(sorted.len() - 1) * per_mille / 1000]
}
