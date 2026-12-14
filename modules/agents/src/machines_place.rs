//! Machines, as Agents' third part lists them (the place `machines`):
//! this machine, then those holding cells, one with a cell that needs
//! Joel first, then one out of reach that holds a cell, in alert, then
//! the busiest; then two folds, Idle and Out of Reach, each a place of
//! its own (`machines/idle`, `machines/away`), so a hundred machines at
//! rest ride no answer until stepped in to. A machine out of reach that
//! holds a cell stays in the list, since that is ill health and its fold
//! is not.
//!
//! Each row is made from the node's `machine` record and the cells the
//! daemon's one judgement says it holds; a figure the node didn't say is
//! left out rather than made up, as Machines has always done
//! (RealmMachines.js).

use ready_rows::time::{Form, at};
use serde_json::{Value, json};

use crate::page::{self, Glance, Row, hued, kept, said};
use crate::ready::{self, Made};
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::survey::{self, Cell, Survey};
use crate::tally::Tally;

/// The place Machines is.
pub const PLACE: &str = "machines";

/// The most machines holding cells its list shows after this one; the
/// rest fold into a place of their own.
const MOST_HOLDING: usize = 12;

/// The thing of the vocabulary that names and marks Machines.
const THING: &str = "agents:machines";

/// One machine with the cells it holds.
struct Stood<'a> {
    machine: &'a Value,
    tally: Tally,
}

impl<'a> Stood<'a> {
    fn of(survey: &Survey<'a>, machine: &'a Value) -> Self {
        let cells: Vec<&Cell> = survey.held_by(survey::name_of(machine));
        Self {
            machine,
            tally: survey::tally(&cells),
        }
    }

    fn here(&self) -> bool {
        self.machine["here"] == true
    }

    fn holds(&self) -> usize {
        self.tally.live()
    }

    fn reached(&self) -> bool {
        survey::reached(self.machine)
    }

    /// Where it stands among those holding cells: one with a cell that
    /// needs Joel, then one out of reach, then the rest.
    fn rank(&self) -> u8 {
        if self.tally.count(Standing::Needs) > 0 {
            0
        } else if self.reached() {
            2
        } else {
            1
        }
    }
}

/// Every machine but this one, sorted as its group is listed.
struct Sorted<'a> {
    here: Option<Stood<'a>>,
    holding: Vec<Stood<'a>>,
    idle: Vec<Stood<'a>>,
    away: Vec<Stood<'a>>,
}

fn sorted<'a>(survey: &Survey<'a>) -> Sorted<'a> {
    let mut all = Sorted {
        here: None,
        holding: Vec::new(),
        idle: Vec::new(),
        away: Vec::new(),
    };
    for machine in &survey.machines {
        let stood = Stood::of(survey, machine);
        if stood.here() && all.here.is_none() {
            all.here = Some(stood);
        } else if stood.holds() > 0 {
            all.holding.push(stood);
        } else if stood.reached() {
            all.idle.push(stood);
        } else {
            all.away.push(stood);
        }
    }
    let name = |stood: &Stood<'a>| survey::name_of(stood.machine);
    let busy = |stood: &Stood| survey::busy(stood.machine).unwrap_or(0.0);
    all.holding.sort_by(|one, other| {
        (one.rank(), busy(other), name(one))
            .partial_cmp(&(other.rank(), busy(one), name(other)))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    all.idle.sort_by(|one, other| name(one).cmp(name(other)));
    // The one lost last comes first, since it is the likeliest to matter.
    all.away.sort_by(|one, other| {
        let lost = |stood: &Stood| lost_at(survey, stood.machine).unwrap_or(0);
        (lost(other), name(one)).cmp(&(lost(one), name(other)))
    });
    all
}

/// Machines: its headline and its rows.
#[must_use]
pub fn place(survey: &Survey) -> Made {
    let all = sorted(survey);
    let mut rows: Vec<Value> = all
        .here
        .iter()
        .chain(all.holding.iter().take(MOST_HOLDING))
        .map(|stood| row(survey, PLACE, stood).made())
        .collect();
    let spoken = survey.spoken;
    if all.holding.len() > MOST_HOLDING {
        let rest = &all.holding[MOST_HOLDING..];
        let cells: usize = rest.iter().map(Stood::holds).sum();
        let side = vec![
            said(spoken.count("machines", rest.len())),
            said(spoken.count("cells", cells)),
        ];
        let more = spoken.count("more", rest.len());
        rows.push(fold("fold:holding", &more, side, "holding", spoken).made());
    }
    let cores: u64 = all.idle.iter().map(|one| survey::cores(one.machine)).sum();
    let idle = vec![
        said(spoken.count("machines", all.idle.len())),
        said(cores_said(spoken, cores)),
    ];
    let idle = if all.idle.is_empty() {
        none(spoken)
    } else {
        idle
    };
    let name = spoken.name("agents:machines:idle");
    rows.push(
        fold("fold:idle", &name, idle, "idle", spoken)
            .after_a_gap()
            .made(),
    );
    let away = if all.away.is_empty() {
        none(spoken)
    } else {
        vec![said(spoken.count("machines", all.away.len()))]
    };
    let name = spoken.name("agents:machines:unreachable");
    rows.push(fold("fold:away", &name, away, "away", spoken).made());
    page::headed(PLACE, &glance_of(survey, &all), rows)
}

/// What a fold holding nothing says.
fn none(spoken: &Spoken) -> Vec<Value> {
    vec![said(spoken.word("agents/none"))]
}

/// The mark a machine wears.
fn mark(spoken: &Spoken) -> &str {
    spoken.glyph(THING).unwrap_or_default()
}

/// The busy share of processors as Machines says it: "37% of 400 cores".
fn share_said(spoken: &Spoken, share: f64, cores: u64) -> String {
    let count = usize::try_from(cores).unwrap_or(usize::MAX);
    let parts = [
        ("share", spoken.hundred(share)),
        ("cores", spoken.whole(count)),
    ];
    let parts = parts
        .each_ref()
        .map(|(part, value)| (*part, value.as_str()));
    spoken.say("agents:machines/coresOf", &parts)
}

/// One of Machines' folds, stepping in to its own place.
fn fold(id: &str, name: &str, side: Vec<Value>, to: &str, spoken: &Spoken) -> Row {
    let to = ready::named(&[PLACE, to]);
    page::fold(PLACE, id, name, mark(spoken), &to).side(side)
}

/// Machines at a glance, as Agents' top says it: how many hold cells,
/// and the busy share of the reached machines' processors, with its bar.
#[must_use]
pub fn glance(survey: &Survey) -> Glance {
    glance_of(survey, &sorted(survey))
}

fn glance_of(survey: &Survey, all: &Sorted) -> Glance {
    let spoken = survey.spoken;
    let holding = all.holding.len() + usize::from(all.here.iter().any(|here| here.holds() > 0));
    // Unread, with no bar, while a machine the node reaches is
    // unmeasured, as Footprint says the same sum.
    let busy = survey.cores_busy();
    let of = busy.map_or_else(
        || spoken.unread(),
        |(_, share, cores)| share_said(spoken, share, cores),
    );
    Glance {
        side: vec![kept(spoken.count("hold", holding), 2), kept(of, 1)],
        graph: busy.map(|(_, share, _)| page::bar(share)),
        hue: None,
    }
}

/// The machines holding no cell that the node reaches, each a row
/// (`machines/idle`).
#[must_use]
pub fn idle(survey: &Survey) -> Made {
    folded(survey, "idle", &sorted(survey).idle)
}

/// The machines out of reach that hold no cell (`machines/away`).
#[must_use]
pub fn away(survey: &Survey) -> Made {
    folded(survey, "away", &sorted(survey).away)
}

/// The machines holding cells that Machines' list had no room for
/// (`machines/holding`).
#[must_use]
pub fn holding(survey: &Survey) -> Made {
    let all = sorted(survey);
    let rest = all.holding.get(MOST_HOLDING..).unwrap_or_default();
    folded(survey, "holding", rest)
}

/// The machines going by `names`, each a row in `place`, in the order
/// Machines lists them: this one, those holding cells, those at rest and
/// last those out of reach. A name the node lists no machine by is left
/// out.
#[must_use]
pub fn listed(survey: &Survey, place: &str, names: &[&str]) -> Vec<Value> {
    let all = sorted(survey);
    let groups = [&all.holding, &all.idle, &all.away];
    let rows = all
        .here
        .iter()
        .chain(groups.into_iter().flatten())
        .filter(|stood| names.contains(&survey::name_of(stood.machine)))
        .map(|stood| row(survey, place, stood).made())
        .collect();
    page::bounded(place, rows, survey.spoken)
}

/// A fold's own place: its machines, and past what one answer holds, a
/// last row saying how many more.
fn folded(survey: &Survey, fold: &str, machines: &[Stood]) -> Made {
    let place = ready::named(&[PLACE, fold]);
    let rows = machines
        .iter()
        .map(|stood| row(survey, &place, stood).made())
        .collect();
    Made {
        rows: page::bounded(&place, rows, survey.spoken),
        beside: Vec::new(),
    }
}

/// How many processors, as Machines says them: "96 cores".
#[must_use]
pub fn cores_said(spoken: &Spoken, cores: u64) -> String {
    let count = usize::try_from(cores).unwrap_or(usize::MAX);
    spoken.say("machines/cores", &[("count", &spoken.whole(count))])
}

/// What a machine is, in words: its maker's name for its kind, else a
/// Linux machine's maker and product, else that a provider made it, else
/// a laptop where it says a battery's charge, else its system's kind
/// (RealmMachines.js's `kindOf`).
fn kind(spoken: &Spoken, machine: &Value) -> String {
    let text = |field: &str| machine[field].as_str().unwrap_or_default();
    if !text("model_name").is_empty() {
        return text("model_name").to_owned();
    }
    if text("system") == "linux" && !text("model").is_empty() {
        return text("model").to_owned();
    }
    if survey::lent(machine) {
        return spoken.word("agents:machines/made");
    }
    if !machine["power"]["charge"].is_null() {
        return spoken.word("agents:machines/laptop");
    }
    let system = match text("system") {
        system @ ("macos" | "linux") => system,
        _ => "machine",
    };
    spoken.name(&format!("machines:kind:{system}"))
}

/// When the node lost a machine: when it says so, else when it last
/// measured it, and never past now, since a node's clock may run ahead.
fn lost_at(survey: &Survey, machine: &Value) -> Option<i64> {
    let since = crate::clock::ms_of(&machine["unreachable_since"]);
    since
        .or_else(|| survey::measured(machine))
        .map(|at| at.min(survey.now))
}

/// What a machine is short of, in warning, as its queue says it is past
/// a limit and its disk's guard that it is nearly full: "short of memory
/// and disk".
#[must_use]
pub fn short(spoken: &Spoken, machine: &Value) -> Option<String> {
    let mut each: Vec<String> = survey::short_of(machine)
        .into_iter()
        .map(|limit| spoken.word(&format!("machines/{limit}")))
        .filter(|said| !said.is_empty())
        .collect();
    if matches!(
        machine["disk_band"].as_str(),
        Some("nearly-full" | "critically-full")
    ) {
        each.push(spoken.name("machines:disk").to_lowercase());
    }
    let last = each.pop()?;
    let what = if each.is_empty() {
        last
    } else {
        spoken.say(
            "machines/and",
            &[("first", &each.join(", ")), ("last", &last)],
        )
    };
    Some(spoken.say("machines/short", &[("what", &what)]))
}

/// The busy share of a machine's processors, as its row says it, "19% of
/// 16 cores", in warning from 95%; none where its node says no share.
#[must_use]
pub fn busy_said(spoken: &Spoken, machine: &Value, keep: Option<u8>) -> Option<Value> {
    let share = survey::busy(machine)?;
    let of = share_said(spoken, share, survey::cores(machine));
    let mut item = if share >= page::BAR_WARNS_AT {
        hued(of, "warning", None)
    } else {
        said(of)
    };
    if let Some(keep) = keep {
        item["keep"] = json!(keep);
    }
    Some(item)
}

/// A machine's row in `place`.
fn row(survey: &Survey, place: &str, stood: &Stood) -> Row {
    let spoken = survey.spoken;
    let machine = stood.machine;
    let name = survey::name_of(machine);
    let reached = stood.reached();
    let (first, second) = if stood.here() {
        (spoken.word("machines/here"), kind(spoken, machine))
    } else {
        (
            kind(spoken, machine),
            cores_said(spoken, survey::cores(machine)),
        )
    };
    let note = spoken.say(
        "agents:machines/what",
        &[("first", &first), ("second", &second)],
    );
    let mut held = json!({"name": name, "here": stood.here(), "cells": stood.holds()});
    let hue = if reached {
        page::MACHINE
    } else {
        held["state"] = json!(spoken.word("machines/unreachable"));
        if stood.holds() > 0 { "alert" } else { "muted" }
    };
    let to = ready::named(&["machine", name]);
    Row::new(place, &format!("machine:{name}"), "machine", name)
        .with("thing", format!("machine:{name}"))
        .with("note", vec![said(note)])
        .side(side(survey, stood))
        .with_some(
            "graph",
            reached
                .then(|| survey::busy(machine))
                .flatten()
                .map(page::bar),
        )
        .marked(mark(spoken), hue)
        .acts(vec![page::step_to(&to), page::peek()])
        .with("drawer", format!("drawer:machine:{name}"))
        .with("held", held)
}

/// What the row of `machine` says at its right, for its page's headline.
#[must_use]
pub fn side_of<'a>(survey: &Survey<'a>, machine: &'a Value) -> Vec<Value> {
    side(survey, &Stood::of(survey, machine))
}

/// What a machine's row says at its right: what is wrong first, then how
/// many cells it holds and how busy it is.
fn side(survey: &Survey, stood: &Stood) -> Vec<Value> {
    let spoken = survey.spoken;
    let machine = stood.machine;
    let cells = (stood.holds() > 0).then(|| kept(spoken.count("cells", stood.holds()), 2));
    if !stood.reached() {
        let hue = if stood.holds() > 0 { "alert" } else { "muted" };
        // One stopped on purpose is said as one out of reach, as the
        // shell's Machines has always said it: neither answers.
        let state = spoken.word("machines/unreachable");
        let since = lost_at(survey, machine).map(|lost| at(lost, Form::Lasted));
        return [Some(hued(state, hue, Some(3))), since, cells]
            .into_iter()
            .flatten()
            .collect();
    }
    let short = short(spoken, machine).map(|short| hued(short, "warning", Some(3)));
    // Only a cell that needs him is said here; one stuck is its page's.
    let needing = stood.tally.count(Standing::Needs);
    let needs = (needing > 0).then(|| hued(spoken.count("needs", needing), "alert", Some(3)));
    [short, needs, cells, busy_said(spoken, machine, Some(1))]
        .into_iter()
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survey::fixture::{self, Read};

    #[test]
    fn a_fold_is_a_place_of_its_own_listing_its_machines() {
        let read = Read::new();
        let survey = read.survey();
        let names = |place: &Made| -> Vec<String> {
            place
                .rows
                .iter()
                .map(|row| row["name"].as_str().unwrap_or_default().to_owned())
                .collect()
        };
        let idle = idle(&survey);
        assert_eq!(names(&idle), ["lighthouse"], "ready and holding no cell");
        assert_eq!(
            idle.rows[0]["held"],
            json!({"name": "lighthouse", "here": false, "cells": 0}),
            "it says it holds none as a number, which no reader need word"
        );
        assert_eq!(idle.rows[0]["place"], json!("machines/idle"));
        assert_eq!(
            idle.rows[0]["key"],
            json!("row:machines/idle:machine:lighthouse")
        );
        let away = away(&survey);
        assert_eq!(names(&away), ["skiff"], "out of reach and holding no cell");
        assert_eq!(
            away.rows[0]["side"],
            json!([
                {"said": "out of reach", "hue": "muted", "keep": 3},
                {"as": "lasted", "at": 1_797_127_200_000_i64},
            ]),
            "it says since when, and holding no cell it is no alert"
        );
        assert_eq!(away.rows[0]["hue"], json!("muted"));
        assert!(away.rows[0].get("graph").is_none(), "nothing measures it");
        assert_eq!(names(&holding(&survey)), Vec::<String>::new());
    }

    /// A realm of made machines, each as the node says one.
    fn made(count: u32, each: impl Fn(u32) -> Value) -> Vec<Value> {
        (0..count)
            .map(|at| {
                let mut machine = json!({
                    "name": format!("v2s-saltmarsh-17964{at:05}"),
                    "state": "ready", "worker": true,
                    "cpu": {"cores": 96, "busy": 0.5},
                });
                let more = each(at);
                for (field, value) in more.as_object().into_iter().flatten() {
                    machine[field.as_str()] = value.clone();
                }
                machine
            })
            .collect()
    }

    #[test]
    fn a_hundred_machines_at_rest_ride_no_answer_but_their_folds() {
        let read = Read::new();
        let machines = made(103, |at| {
            if at < 53 {
                json!({"state": "unreachable", "measured_at": "2026-12-13T00:00:00Z"})
            } else {
                json!({})
            }
        });
        let survey = Survey {
            machines: machines.iter().collect(),
            cells: &[],
            ..read.survey()
        };
        let made = place(&survey);
        let said = |row: &Value| -> Vec<String> {
            row["side"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| item["said"].as_str().map(str::to_owned))
                .collect()
        };
        assert_eq!(
            made.rows.len(),
            2,
            "no machine holds a cell, so only the folds"
        );
        assert_eq!(said(&made.rows[0]), ["50 machines", "4,800 cores"]);
        assert_eq!(said(&made.rows[1]), ["53 machines"]);
        let away = away(&survey);
        assert_eq!(
            away.rows.len(),
            page::MOST_FOLDED,
            "no answer holds more than 50 rows"
        );
        let last = away.rows.last().expect("its last row");
        let more = json!("4 more \u{b7} type to find");
        assert_eq!(last["name"], more, "49 shown of 53");
        assert_eq!(idle(&survey).rows.len(), 50, "50 fit whole");
    }

    #[test]
    fn past_twelve_machines_holding_cells_the_rest_fold() {
        let read = Read::new();
        let machines = made(
            20,
            |at| json!({"cpu": {"cores": 96, "busy": f64::from(at) / 20.0}}),
        );
        let names: Vec<String> = machines
            .iter()
            .map(|machine| survey::name_of(machine).to_owned())
            .collect();
        let cells: Vec<Cell> = names
            .iter()
            .map(|machine| Cell {
                machine,
                standing: Standing::Moving,
                ..survey::fixture::CELLS[0]
            })
            .collect();
        let survey = Survey {
            machines: machines.iter().collect(),
            cells: &cells,
            ..read.survey()
        };
        let made = place(&survey);
        assert_eq!(made.rows.len(), 12 + 3, "twelve, then the three folds");
        assert_eq!(
            made.rows[0]["name"],
            json!("v2s-saltmarsh-1796400019"),
            "the busiest first"
        );
        assert_eq!(made.rows[12]["name"], json!("8 more"));
        assert_eq!(
            made.rows[12]["side"],
            json!([{"said": "8 machines"}, {"said": "8 cells"}])
        );
        assert_eq!(
            holding(&survey).rows.len(),
            8,
            "the rest, in their own place"
        );
    }

    #[test]
    fn a_machine_short_of_something_says_so_first() {
        let read = Read::new();
        let machine = json!({
            "name": "heron", "state": "ready", "cpu": {"cores": 96, "busy": 0.2},
            "disk_band": "nearly-full", "room": {"over": ["memory", "cpu"]},
        });
        let survey = Survey {
            machines: vec![&machine],
            ..read.survey()
        };
        let made = place(&survey);
        assert_eq!(
            made.rows[0]["side"][0],
            json!({"said": "short of memory, processors and disk", "hue": "warning", "keep": 3})
        );
    }

    #[test]
    fn the_headline_says_no_share_while_a_machine_the_node_reaches_is_unmeasured() {
        let read = Read::new();
        let survey = read.survey();
        let mut tern = survey.machine("tern").expect("tern is listed").clone();
        tern["cpu"]["busy"] = Value::Null;
        let machines = survey.machines.iter();
        let machines = machines.map(|one| if one["name"] == "tern" { &tern } else { *one });
        let unmeasured = Survey {
            machines: machines.collect(),
            ..read.survey()
        };
        assert_eq!(
            place(&unmeasured).beside[0]["head"],
            json!({"said": "5 hold cells \u{b7} \u{2026}"}),
            "a share short of a machine is not said as the whole's, and draws no bar"
        );
    }

    #[test]
    fn a_machine_lost_by_a_clock_running_ahead_is_lost_no_later_than_now() {
        let read = Read::new();
        let machine = json!({
            "name": "skiff", "state": "unreachable",
            "unreachable_since": "2026-12-14T20:00:00Z",
        });
        let survey = Survey {
            machines: vec![&machine],
            cells: &[],
            ..read.survey()
        };
        assert_eq!(
            away(&survey).rows[0]["side"][1],
            json!({"as": "lasted", "at": fixture::NOW}),
            "eight hours ahead of the clock reads as now, never a span below nothing"
        );
    }
}
