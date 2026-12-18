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
//!
//! Where spend-watch says rent (rent.rs), the headline says the realm's
//! rate in spend-watch's own words, each machine's row says its own
//! last, where it gives way first, and Idle says what its machines that
//! still run cost an hour: the most that stopping them could save,
//! since a stopped machine's disks are paid for still.
//!
//! Long because the list, its two folds and each row's rent are one
//! order and one row, and their cases stand beside them: two fifths of
//! the file is the cases.

use ready_rows::time::{Form, at};
use serde_json::{Value, json};

use crate::page::{self, Glance, Row, hued, kept, said};
use crate::ready::{self, Made};
use crate::rent;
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
    let idle = if all.idle.is_empty() {
        none(spoken)
    } else {
        idle_said(survey, &all.idle)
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

/// What Idle's fold says of its machines: how many, their processors,
/// and what those of them that still run cost an hour where spend-watch
/// says, which is kept longest, since it bounds what stopping them saves.
/// A sum short of a machine is not said as the whole's: the amount's
/// place says unread, so a sum withheld isn't taken for none to say,
/// and that mark is shed first, where the amount is shed last, since
/// alone on a short row it would read as the fold itself unread.
/// Where there is no sum to say (`idle_rate`), or it comes to nothing,
/// nothing stands there.
fn idle_said(survey: &Survey, idle: &[Stood]) -> Vec<Value> {
    let spoken = survey.spoken;
    let cores: u64 = idle.iter().map(|one| survey::cores(one.machine)).sum();
    let rate = idle_rate(survey, idle);
    let [count, held, cost] = if rate == IdleRate::Short {
        [2, 1, 0]
    } else {
        [1, 0, 2]
    };
    let amount = match rate {
        IdleRate::Summed(sum) => rent::an_hour(spoken, sum),
        IdleRate::Short => Some(spoken.unread().clone()),
        IdleRate::Unsaid => None,
    };
    let mut side = vec![
        kept(spoken.count("machines", idle.len()), count),
        kept(cores_said(spoken, cores), held),
    ];
    side.extend(amount.map(|amount| kept(amount, cost)));
    side
}

/// What the machines of Idle's fold that still run cost an hour.
#[derive(Debug, Clone, Copy, PartialEq)]
enum IdleRate {
    /// Their rates, summed.
    Summed(f64),
    /// A sum that would be short of a machine, and so is not said.
    Short,
    /// No sum to say at all.
    Unsaid,
}

/// What the machines of Idle's fold that still run cost an hour. A lent
/// machine rent doesn't
/// list leaves the sum short of it. So does any machine it lists as
/// stopped, or with figures that don't read, lent by the node's word
/// or not: no machine here is one the node says is out of reach or
/// stopped, so of that one the node and the last sample disagree, and
/// one listed is rented whatever the node's record says of it. Where
/// rent is held and is no reading of now, the cost of a lent machine,
/// or of one that rent last listed, can't be said either; where no
/// rent is held, or none there is lent or listed, there is none to
/// say.
fn idle_rate(survey: &Survey, idle: &[Stood]) -> IdleRate {
    let lent = |one: &Stood| survey::lent(one.machine);
    let Some(rent) = survey.rent else {
        // A watch on hold, or one whose hours don't sum, writes rent
        // that says nothing of which machines are rented: none of these
        // is then ruled out (survey.rs's `rentable`). Rent that summed
        // and listed none, gone stale, still rules out his own.
        let rented = |one: &Stood| survey.rentable(one.machine);
        let unread = survey.rent_lapsed.is_some() && idle.iter().any(rented);
        return if unread {
            IdleRate::Short
        } else {
            IdleRate::Unsaid
        };
    };
    let rate = |one: &Stood| {
        let name = survey::name_of(one.machine);
        match rent.machine(name) {
            // A rate that leaves something out would make the sum a
            // floor: it is withheld, as for any machine it can't price.
            // So is one too small to say, which no running machine
            // costs: its own row and page say its rate unread, and the
            // sum would count it as free.
            Some(rent) if rent.running && !rent.unpriced && !rent.unsaid() => Some(rent.rate),
            Some(_) => None,
            None if lent(one) || rent.lists(name) => None,
            None => Some(0.0),
        }
    };
    let rates: Option<Vec<f64>> = idle.iter().map(rate).collect();
    rates.map_or(IdleRate::Short, |rates| {
        IdleRate::Summed(rates.iter().sum())
    })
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
    let mut side = vec![kept(spoken.count("hold", holding), 2), kept(of, 1)];
    // The realm's rate in spend-watch's own words, the first to give way.
    // Rent held that is no reading of now has a rate that exists and
    // can't be said, which is marked so, as Idle's sum is over it: with
    // nothing there the headline read as an account that rents nothing
    // (B3QV1X, 6515077e).
    let rate = match survey.rent {
        Some(rent) => rent.rate_said(spoken),
        None => survey.rent_lapsed.as_ref().map(|_| spoken.unread()),
    };
    side.extend(rate.map(|rate| kept(rate, 0)));
    Glance {
        side,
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
    // Said as its node calls it, a cloud machine by its short name;
    // its key, its thing, its place and what it holds keep the whole
    // one, which typing still finds it by.
    Row::new(
        place,
        &format!("machine:{name}"),
        "machine",
        survey.called(name),
    )
    .with("thing", format!("machine:{name}"))
    .with_some("keywords", survey.found_by(name).map(Value::from))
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
/// many cells it holds and how busy it is, and last what it costs an
/// hour where spend-watch lists it, one out of reach or stopped too,
/// since its disks are paid for either way.
fn side(survey: &Survey, stood: &Stood) -> Vec<Value> {
    let spoken = survey.spoken;
    let machine = stood.machine;
    let cells = (stood.holds() > 0).then(|| kept(spoken.count("cells", stood.holds()), 2));
    let rent = survey
        .rent
        .and_then(|rent| rent.machine(survey::name_of(machine)));
    let rent = if let Some(rent) = rent {
        rent.an_hour(spoken, rent::node_runs(survey, machine))
    } else {
        // One rent says no figure of that may still be rented, a lent
        // one it doesn't list or any it last listed once it is no
        // reading of now, has a rate that can't be said: unread, where
        // any rent is held, by the rule Idle's sum and its own page
        // read (survey.rs's `rentable`), so the three say one thing.
        let held = survey.rent.is_some() || survey.rent_lapsed.is_some();
        (held && survey.rentable(machine)).then(|| spoken.unread())
    };
    let rent = rent.map(|rate| kept(rate, 0));
    if !stood.reached() {
        let hue = if stood.holds() > 0 { "alert" } else { "muted" };
        // One stopped on purpose is said as one out of reach, as the
        // shell's Machines has always said it: neither answers.
        let state = spoken.word("machines/unreachable");
        let since = lost_at(survey, machine).map(|lost| at(lost, Form::Lasted));
        return [Some(hued(state, hue, Some(3))), since, cells, rent]
            .into_iter()
            .flatten()
            .collect();
    }
    let short = short(spoken, machine).map(|short| hued(short, "warning", Some(3)));
    // Only a cell that needs him is said here; one stuck is its page's.
    let needing = stood.tally.count(Standing::Needs);
    let needs = (needing > 0).then(|| hued(spoken.count("needs", needing), "alert", Some(3)));
    [
        short,
        needs,
        cells,
        busy_said(spoken, machine, Some(1)),
        rent,
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rent::Rent;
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
                {"said": "about $0.04 an hour", "keep": 0},
            ]),
            "it says since when, holding no cell it is no alert, and its disks cost all the same"
        );
        assert_eq!(away.rows[0]["hue"], json!("muted"));
        assert!(away.rows[0].get("graph").is_none(), "nothing measures it");
        assert_eq!(names(&holding(&survey)), Vec::<String>::new());
    }

    /// What the row `key` of Machines says at its right.
    fn said_by(survey: &Survey, key: &str) -> Value {
        let rows = place(survey).rows;
        let row = rows.iter().find(|row| row["key"] == key);
        row.unwrap_or_else(|| panic!("Machines has no row {key}"))["side"].clone()
    }

    #[test]
    fn a_machine_says_what_it_costs_an_hour_last_where_rent_lists_it() {
        let read = Read::new();
        let survey = read.survey();
        assert_eq!(
            said_by(&survey, "row:machines:machine:heron"),
            json!([
                {"said": "3 cells", "keep": 2},
                {"said": "100% of 96 cores", "hue": "warning", "keep": 1},
                {"said": "about $2.05 an hour", "keep": 0},
            ]),
            "its own rate comes last and gives way first"
        );
        assert_eq!(
            said_by(&survey, "row:machines:machine:harbour"),
            json!([
                {"said": "1 needs you", "hue": "alert", "keep": 3},
                {"said": "5 cells", "keep": 2},
                {"said": "19% of 16 cores", "keep": 1},
            ]),
            "a machine rent doesn't list, as his own, says no rate and never a zero"
        );
    }

    // Spend-watch marks a rate that leaves out what its table can't
    // price: said bare, a short figure would read as the whole.
    #[test]
    fn a_rate_that_leaves_something_out_is_said_as_a_floor_and_never_summed() {
        let read = Read::new();
        let mut spend = read.spend().clone();
        spend["rent"]["unpriced"] = json!(true);
        spend["rent"]["machines"]["heron"]["unpriced"] = json!(true);
        spend["rent"]["machines"]["lighthouse"]["unpriced"] = json!(true);
        let short = Survey {
            rent: Rent::read(Some(&spend), fixture::NOW),
            ..read.survey()
        };
        let whole = read.survey();
        let last = |survey: &Survey, key: &str| {
            let side = said_by(survey, key);
            side.as_array().and_then(|side| side.last().cloned())
        };
        let (heron, idle) = ("row:machines:machine:heron", "row:machines:fold:idle");
        assert_eq!(
            [last(&whole, heron), last(&short, heron)],
            [
                Some(json!({"said": "about $2.05 an hour", "keep": 0})),
                Some(json!({"said": "about $2.05+ an hour", "keep": 0})),
            ],
            "a machine's own rate wears the plus where its row is marked"
        );
        assert_eq!(
            [last(&whole, idle), last(&short, idle)],
            [
                Some(json!({"said": "about $2.05 an hour", "keep": 2})),
                Some(json!({"said": "\u{2026}", "keep": 0})),
            ],
            "Idle's sum over a machine whose rate is short is withheld, as over any \
             it can't price"
        );
        let head = |survey: &Survey| glance(survey).side.last().cloned();
        let said = |head: Option<Value>| head.map(|head| head["said"].clone());
        let (whole, short) = (said(head(&whole)), said(head(&short)));
        assert_eq!(
            whole
                .as_ref()
                .and_then(Value::as_str)
                .map(|said| said.replace(" an", "+ an")),
            short.as_ref().and_then(Value::as_str).map(str::to_owned),
            "the headline's rate is the same figure with the plus: {whole:?} {short:?}"
        );
        assert!(short.is_some(), "and it is said");
    }

    #[test]
    fn idle_says_what_its_machines_that_still_run_cost_an_hour() {
        let read = Read::new();
        let survey = read.survey();
        assert_eq!(
            said_by(&survey, "row:machines:fold:idle"),
            json!([
                {"said": "1 machine", "keep": 1},
                {"said": "96 cores", "keep": 0},
                {"said": "about $2.05 an hour", "keep": 2},
            ]),
            "what the idle that still run cost is kept longest"
        );
    }

    #[test]
    fn idle_sums_its_running_machines_and_says_no_sum_short_of_one() {
        let read = Read::new();
        let lent = |name: &str| {
            json!({"name": name, "state": "ready", "worker": true,
                "cpu": {"cores": 8, "busy": 0.0}})
        };
        let (petrel, gannet) = (lent("petrel"), lent("gannet"));
        let own = json!({"name": "kestrel", "state": "ready", "cpu": {"cores": 8, "busy": 0.0}});
        let mut spend = read.spend().clone();
        let listed = &mut spend["rent"]["machines"];
        listed["petrel"] = json!({"rate": 1.5, "today": 9.0, "running": true});
        listed["gannet"] = json!({"rate": 0.03, "today": 0.4, "running": false});
        listed["shag"] = json!({"rate": 0.02, "today": 0.3, "running": false});
        listed["scoter"] = json!({"rate": null, "today": 0.3, "running": true});
        listed["teal"] = json!({"rate": 0.004, "today": 0.0, "running": true});
        let whole = |more: &[&Value]| {
            let survey = read.survey();
            let machines = survey.machines.iter().copied().chain(more.iter().copied());
            let survey = Survey {
                machines: machines.collect(),
                rent: Rent::read(Some(&spend), fixture::NOW),
                ..read.survey()
            };
            said_by(&survey, "row:machines:fold:idle")
        };
        let keeps = |side: Value| [0, 1, 2].map(|item| side[item]["keep"].clone());
        let with = |more: &[&Value]| whole(more)[2].clone();
        assert_eq!(
            with(&[&petrel, &own]),
            json!({"said": "about $3.55 an hour", "keep": 2}),
            "the two that run summed; one of his own adds nothing"
        );
        let unlisted = lent("fulmar");
        // Listed as stopped, and nothing in the node's record says it is lent.
        let unflagged = json!({"name": "shag", "state": "ready", "cpu": {"cores": 8, "busy": 0.0}});
        // Listed with a rate that doesn't read, and not flagged lent either.
        let unpriced =
            json!({"name": "scoter", "state": "ready", "cpu": {"cores": 8, "busy": 0.0}});
        let unread = json!({"said": "\u{2026}", "keep": 0});
        // Listed as running at a rate too small to say.
        let free = lent("teal");
        assert_eq!(
            [&unlisted, &gannet, &unflagged, &unpriced, &free].map(|short| with(&[&petrel, short])),
            [(); 5].map(|()| unread.clone()),
            "a sum short of a machine is not said as the whole's, beside one that runs: a lent \
             one rent doesn't list, one the last sample listed as stopped that the node \
             doesn't say is, lent by its record or not, one listed whose rate doesn't \
             read and one running at a rate too small to say; the amount's place says \
             unread, so a sum withheld isn't taken for none to say, and that mark is \
             the first shed"
        );
        assert_eq!(
            [
                keeps(whole(&[&petrel, &own])),
                keeps(whole(&[&petrel, &unlisted]))
            ],
            [[1, 0, 2].map(Value::from), [2, 1, 0].map(Value::from)],
            "a sum outlasts the count and the cores; withheld, the count outlasts the \
             cores and the mark goes first"
        );
        let amount_of = |machines: Vec<&Value>, rent: Option<Rent>| {
            let survey = Survey {
                machines,
                rent,
                ..read.survey()
            };
            said_by(&survey, "row:machines:fold:idle")[2].clone()
        };
        let rent = Rent::read(Some(&spend), fixture::NOW);
        assert_eq!(
            [
                amount_of(vec![&own], rent),
                amount_of(vec![&petrel, &unlisted], None)
            ],
            [Value::Null, Value::Null],
            "where nothing there is rented, and where no rent is held at all, nothing \
             stands in the amount's place"
        );
    }

    #[test]
    fn idle_says_no_sum_over_a_lent_or_listed_machine_once_rent_is_no_reading_of_now() {
        let read = Read::new();
        let ready = |name: &str, worker: bool| {
            json!({"name": name, "state": "ready", "worker": worker,
                "cpu": {"cores": 8, "busy": 0.0}})
        };
        let (unlisted, own) = (ready("fulmar", true), ready("kestrel", false));
        let unflagged = ready("shag", false);
        // Rent held and gone stale, listing one the node doesn't flag.
        let mut aged = read.spend().clone();
        aged["rent"]["machines"]["shag"] = json!({"rate": 0.02, "today": 0.3, "running": true});
        aged["rent"]["seen"] = json!("2026-12-14T10:59:00Z");
        let unread = json!({"said": "\u{2026}", "keep": 0});
        let lapsed = |machines: Vec<&Value>| {
            let survey = Survey {
                machines,
                rent: Rent::read(Some(&aged), fixture::NOW),
                rent_lapsed: Rent::lapsed(Some(&aged), fixture::NOW),
                rent_listed: rent::listed(Some(&aged)),
                ..read.survey()
            };
            let lapsed = survey.rent.is_none() && survey.rent_lapsed.is_some();
            (
                lapsed,
                said_by(&survey, "row:machines:fold:idle")[2].clone(),
            )
        };
        assert_eq!(
            [
                lapsed(vec![&unlisted, &own]),
                lapsed(vec![&unflagged, &own]),
                lapsed(vec![&own])
            ],
            [(true, unread.clone()), (true, unread), (true, Value::Null)],
            "rent that can't be read leaves unread the cost of a lent machine, and of one \
             it last listed that the node doesn't flag, not none to say; of his own alone \
             there is none"
        );
        // As a watch on hold writes it: unread, and no machine listed.
        let mut held = read.spend().clone();
        held["rent"] = json!({"unread": true, "machines": {}, "seen": "",
            "notes": ["spend-watch is on hold, so the machines' rent isn't read."]});
        let on_hold = Survey {
            machines: vec![&unflagged, &own],
            rent: Rent::read(Some(&held), fixture::NOW),
            rent_lapsed: Rent::lapsed(Some(&held), fixture::NOW),
            rent_listed: rent::listed(Some(&held)),
            ..read.survey()
        };
        assert_eq!(
            (
                on_hold.rent.is_none() && on_hold.rent_lapsed.is_some(),
                on_hold.rent_listed.clone(),
                said_by(&on_hold, "row:machines:fold:idle")[2].clone(),
            ),
            (true, None, json!({"said": "\u{2026}", "keep": 0})),
            "rent unread that lists no machine rules none of them out: the amount is \
             unread over any of them, his own too"
        );
        // Rent that summed its hours and truly listed no machine, gone
        // stale: a list of none, which still rules out his own.
        let mut emptied = read.spend().clone();
        emptied["rent"]["machines"] = json!({});
        emptied["rent"]["seen"] = json!("2026-12-14T10:59:00Z");
        // As a watch yet to sample writes it, or one whose last sample
        // is ahead of the clock: twenty hours of nothing summed, no
        // machine, and no moment it was sampled. No list at all.
        let mut unsampled = emptied.clone();
        unsampled["rent"]["seen"] = json!("");
        let listing = |spend: &Value, machines: Vec<&Value>| {
            let survey = Survey {
                machines,
                rent: Rent::read(Some(spend), fixture::NOW),
                rent_lapsed: Rent::lapsed(Some(spend), fixture::NOW),
                rent_listed: rent::listed(Some(spend)),
                ..read.survey()
            };
            let stale = survey.rent.is_none() && survey.rent_lapsed.is_some();
            let amount = said_by(&survey, "row:machines:fold:idle")[2].clone();
            let listed = survey.rent_listed.as_ref().map(Vec::len);
            (stale, listed, amount)
        };
        let unread = json!({"said": "\u{2026}", "keep": 0});
        assert_eq!(
            [
                listing(&emptied, vec![&unflagged, &own]),
                listing(&emptied, vec![&unlisted, &own]),
                listing(&unsampled, vec![&unflagged, &own])
            ],
            [
                (true, Some(0), Value::Null),
                (true, Some(0), unread.clone()),
                (true, None, unread)
            ],
            "a stale list of none is no placeholder: of machines the node doesn't flag \
             there is none to say, and a lent one is unread as ever; rent that says no \
             moment it was sampled lists nothing, so his own is not ruled out"
        );
    }

    #[test]
    fn rent_last_sampled_over_an_hour_ago_is_marked_wherever_a_rate_would_stand() {
        let read = Read::new();
        let mut spend = read.spend().clone();
        spend["rent"]["seen"] = json!("2026-12-14T10:59:00Z");
        let stale = Survey {
            rent: Rent::read(Some(&spend), fixture::NOW),
            rent_lapsed: Rent::lapsed(Some(&spend), fixture::NOW),
            ..read.survey()
        };
        let made = place(&stale);
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("5 hold cells \u{b7} 37% of 400 cores \u{b7} \u{2026}"),
            "a rate spend-watch no longer stands by is not the realm's now, and one it \
             stood by an hour ago still exists: the mark stands in its place"
        );
        let costly = |row: &&Value| row["side"].to_string().contains("an hour");
        let keys: Vec<&Value> = made
            .rows
            .iter()
            .filter(costly)
            .map(|row| &row["key"])
            .collect();
        assert_eq!(keys, Vec::<&Value>::new(), "and no row says a rate either");
        let marked = |row: &&Value| {
            let last = row["side"].as_array().and_then(|side| side.last());
            last == Some(&json!({"said": "\u{2026}", "keep": 0}))
        };
        let marked: Vec<&str> = (made.rows.iter().filter(marked))
            .filter_map(|row| row["key"].as_str())
            .filter_map(|key| key.strip_prefix("row:machines:machine:"))
            .collect();
        assert_eq!(
            marked,
            vec!["osprey", "dory", "heron", "tern"],
            "each machine rent last listed, and each lent one, says its rate unread last, \
             as Idle's sum does over it; his own, which rent never listed, says nothing"
        );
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
        // Each is lent and rent lists none of them: their sum is withheld.
        assert_eq!(
            said(&made.rows[0]),
            ["50 machines", "4,800 cores", "\u{2026}"]
        );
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
            rent: None,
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
