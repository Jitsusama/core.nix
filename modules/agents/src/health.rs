//! Health (the place `health`): ten checks in one order always (Cells,
//! Machines, Links, Queue, Receptors, Starts, Carried, Budgets, Spec,
//! Asked For), each good, worth a look or bad, each stepping in to
//! the place that holds what it judges, then Pause All Agents.
//!
//! Machines and Links are judged by `system status`'s own code (the
//! `system` crate's parts), handed the node's records in the form its
//! owners answer in, so the two can't disagree; over it stands the
//! contract's one rule: a machine out of reach that holds no cell is not
//! ill health, and one that holds a cell is bad. A link to a machine out
//! of reach is that machine's ill, said once, by Machines.
//!
//! A check whose source the daemon doesn't hear yet says "…" and holds
//! its place; its reading is handed in once something reads it
//! ([`Signs`]).
//!
//! Long because ten checks are judged here, each by its own source and
//! in its own words, and their cases are over a third of it: the rule of
//! a machine out of reach alone takes three of them.

use serde_json::{Value, json};
use system::parts::{machines as judged_machines, mycelium as judged_links};
use system::record::{Health, Thing};

use crate::clock;
use crate::machine_page::heavy;
use crate::machines_place;
use crate::page::{self, Glance, Row, hued, said};
use crate::ready::{self, Made};
use crate::spoken::Spoken;
use crate::standing::Standing;
use crate::survey::{self, Survey};

/// The place Health is.
pub const PLACE: &str = "health";

/// The thing of the vocabulary that names and marks Health.
const THING: &str = "agents:health";

/// The ten checks, in their order, each with the thing of the
/// vocabulary that names it: a check goes by the name of the place it
/// opens.
const CHECKS: [(&str, &str); 10] = [
    ("cells", "agents:health:cells"),
    ("machines", "agents:health:machines"),
    ("links", "agents:health:links"),
    ("queue", "agents:health:queue"),
    ("receptors", "agents:health:receptors"),
    ("starts", "agents:health:starts"),
    ("carries", "agents:health:carried"),
    ("budgets", "agents:health:budgets"),
    ("spec", "agents:health:spec"),
    ("asked", "agents:health:asked-for"),
];

/// What `system status` says at the side of a machine it can't reach
/// (the `system` crate's parts/machines.rs).
const OUT_OF_REACH: &str = "out of reach";

/// How long a carry may be on its way before it is worth a look.
const CARRY_LATE_MS: i64 = 10 * 60 * 1000;

/// How one check reads, as its source judged it: how it stands, what its
/// row says, and the place it steps in to where that isn't its usual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub health: Health,
    pub said: String,
    pub to: Option<String>,
}

impl Reading {
    /// A reading stepping in to its check's usual place.
    #[must_use]
    pub fn new(health: Health, said: impl Into<String>) -> Self {
        Self {
            health,
            said: said.into(),
            to: None,
        }
    }
}

/// What the checks that aren't the realm's own records read from, each
/// none until something reads it.
#[derive(Debug, Default, Clone)]
pub struct Signs<'a> {
    /// Whether the node's watch of its machines is away, so what is
    /// held of them is what it last said and no reading of now.
    pub node_away: bool,
    /// This machine's links as its node's health says them, each
    /// `{machine, state}`, the state `up`, `down` or `stopped`.
    pub links: Option<&'a [Value]>,
    /// Whether Joel has stopped agents starting sessions.
    pub starts_stopped: Option<bool>,
    /// The node's `carry` records of the last day.
    pub carries: Option<&'a [Value]>,
    /// How the receptors read, by their owner's judgement.
    pub receptors: Option<Reading>,
    /// How the budgets read, by spend-watch's.
    pub budgets: Option<Reading>,
    /// How the cadence's spec reads, by its daemon's.
    pub spec: Option<Reading>,
    /// How what was asked for reads, by its daemon's.
    pub asked: Option<Reading>,
}

/// No check's reading in hand yet: every one of them says "…".
pub static UNREAD_SIGNS: Signs<'static> = Signs {
    node_away: false,
    links: None,
    starts_stopped: None,
    carries: None,
    receptors: None,
    budgets: None,
    spec: None,
    asked: None,
};

/// One check: its id, where it steps in to, and how it reads, none while
/// nothing has read it.
struct Check {
    id: &'static str,
    to: Option<String>,
    reading: Option<Reading>,
    /// What the headline says of it where that is shorter than its row.
    brief: Option<String>,
}

impl Check {
    fn of(id: &'static str, to: &str, reading: Option<Reading>) -> Self {
        let own = reading.as_ref().and_then(|reading| reading.to.clone());
        Self {
            id,
            to: own.or_else(|| Some(to.to_owned())),
            reading,
            brief: None,
        }
    }

    fn health(&self) -> Health {
        self.reading
            .as_ref()
            .map_or(Health::Unread, |reading| reading.health)
    }

    /// Whether it is worth a look or bad.
    fn ill(&self) -> bool {
        matches!(self.health(), Health::Watch | Health::Bad)
    }
}

/// The ten checks, in their order.
fn checks(survey: &Survey) -> Vec<Check> {
    let signs = survey.signs;
    let spoken = survey.spoken;
    let (machines, brief) = machines(survey);
    let stuck = ready::named(&["lens", "standing", Standing::Stuck.id()]);
    let links = ready::named(&[PLACE, "links"]);
    vec![
        Check::of("cells", &stuck, Some(cells(survey))),
        Check {
            brief,
            ..Check::of("machines", machines_place::PLACE, machines)
        },
        Check::of(
            "links",
            &links,
            signs.links.map(|links| linked(survey, links)),
        ),
        Check::of("queue", "queue", queue(survey)),
        Check::of("receptors", "receptors", signs.receptors.clone()),
        Check {
            to: None,
            ..Check::of(
                "starts",
                "",
                signs.starts_stopped.map(|stopped| starts(spoken, stopped)),
            )
        },
        Check::of(
            "carries",
            "carried",
            signs.carries.map(|carries| carried(survey, carries)),
        ),
        Check::of("budgets", "spend", signs.budgets.clone()),
        Check::of("spec", "spec", signs.spec.clone()),
        Check::of("asked", "asked", signs.asked.clone()),
    ]
}

/// Health: its headline and its rows.
#[must_use]
pub fn place(survey: &Survey) -> Made {
    let spoken = survey.spoken;
    let checks = checks(survey);
    let mut rows: Vec<Value> = checks
        .iter()
        .map(|check| row(spoken, check).made())
        .collect();
    // The safe word's daemon is asked it, as the shell asks it today.
    let asked = json!({"ask": {"ask": "pause", "scope": "all"}});
    let pause = page::act(spoken, PLACE, "pause-all", ("agents:pause-all", asked));
    rows.push(pause.after_a_gap().with("sure", true).made());
    let glance = glance_of(spoken, &checks);
    page::headed(PLACE, &glance, rows)
}

/// Health at a glance, as Agents' top says it: "all well", else the two
/// worst checks and how many more, each in its hue, with a strip of the
/// ten, a stroke a check by how it reads.
#[must_use]
pub fn glance(survey: &Survey) -> Glance {
    glance_of(survey.spoken, &checks(survey))
}

/// How high the strip draws a check: bad the tallest, one worth a look
/// under it, a good one low and one not read not at all.
fn stroke(health: Health) -> f64 {
    match health {
        Health::Bad => 1.0,
        Health::Watch => 0.7,
        Health::Good => 0.1,
        Health::Unread => 0.0,
    }
}

fn glance_of(spoken: &Spoken, checks: &[Check]) -> Glance {
    let mut ill: Vec<&Check> = checks.iter().filter(|check| check.ill()).collect();
    // The worst first; checks alike keep their order.
    ill.sort_by_key(|check| std::cmp::Reverse(check.health()));
    let Some(worst) = ill.first() else {
        // With the node away, or before it has said a machine, its
        // machines are unread, and an ill among them is not ruled out:
        // nothing ill is then not well. The five checks no daemon reads
        // yet are unread always, and hold nothing back.
        let machines_unread = checks
            .iter()
            .any(|check| check.id == "machines" && check.health() == Health::Unread);
        let well = if machines_unread {
            spoken.unread()
        } else {
            spoken.word("agents:health/allWell")
        };
        return Glance {
            side: vec![said(well)],
            ..Glance::default()
        };
    };
    let hue = |health: Health| {
        if health == Health::Bad {
            "alert"
        } else {
            "warning"
        }
    };
    let mut side: Vec<Value> = ill
        .iter()
        .take(2)
        .zip([3, 2])
        .map(|(check, keep)| {
            let reading = check.reading.as_ref();
            let brief = check.brief.clone();
            let brief = brief.or_else(|| reading.map(|reading| reading.said.clone()));
            let parts = [
                ("check", name(spoken, check.id)),
                ("said", brief.unwrap_or_default()),
            ];
            let parts = parts
                .each_ref()
                .map(|(part, value)| (*part, value.as_str()));
            let words = spoken.say("agents:health/worst", &parts);
            hued(words, hue(check.health()), Some(keep))
        })
        .collect();
    if ill.len() > 2 {
        side.push(page::kept(spoken.count("more", ill.len() - 2), 1));
    }
    let strokes: Vec<f64> = checks.iter().map(|check| stroke(check.health())).collect();
    let warn = worst.health() == Health::Bad;
    Glance {
        side,
        graph: Some(json!({"shape": "strip", "values": strokes, "warn": warn})),
        hue: Some(hue(worst.health())),
    }
}

fn name(spoken: &Spoken, id: &str) -> String {
    let known = CHECKS.iter().find(|(check, _)| *check == id);
    known.map_or_else(String::new, |(_, thing)| spoken.name(thing))
}

/// A check's row.
fn row(spoken: &Spoken, check: &Check) -> Row {
    let health = check.health();
    let (hue, side_hue) = match health {
        Health::Good => (page::PROGRAM, None),
        Health::Watch => ("warning", Some("warning")),
        Health::Bad => ("alert", Some("alert")),
        Health::Unread => ("muted", None),
    };
    let reading = check.reading.as_ref();
    let words = reading.map_or_else(|| spoken.unread(), |reading| reading.said.clone());
    let mark = if check.ill() {
        page::CAUTION
    } else {
        spoken.glyph(THING).unwrap_or_default()
    };
    let side = match side_hue {
        Some(hue) => hued(words, hue, None),
        None => said(words),
    };
    let step = check.to.as_deref().map_or_else(page::step, page::step_to);
    let held = match health {
        Health::Unread => "unread",
        read => read.word(),
    };
    Row::new(PLACE, check.id, "check", &name(spoken, check.id))
        .marked(mark, hue)
        .side(vec![side])
        .acts(vec![step])
        .with("held", json!({"health": held}))
}

/// Cells: worth a look while one is stuck.
fn cells(survey: &Survey) -> Reading {
    let spoken = survey.spoken;
    let stuck = survey
        .cells
        .iter()
        .filter(|cell| cell.standing == Standing::Stuck)
        .count();
    if stuck > 0 {
        Reading::new(Health::Watch, spoken.count("stuck", stuck))
    } else {
        Reading::new(Health::Good, spoken.word("agents:health:cells/good"))
    }
}

/// The node's machines in the form `mycelium machines` answers in, this
/// machine first, as `system status` reads them.
fn answered(survey: &Survey) -> Value {
    let here = |machine: &&&Value| machine["here"] == true;
    let first = survey.machines.iter().filter(here);
    let rest = survey.machines.iter().filter(|machine| !here(machine));
    let list: Vec<&Value> = first.chain(rest).copied().collect();
    json!({"Ok": {"Machines": list}})
}

/// The node's name for a machine `system status` judged.
fn own(thing: &Thing) -> &str {
    thing.own.as_deref().unwrap_or(&thing.name)
}

/// Machines, by `system status`'s judgement of each, under the
/// contract's rule for one out of reach; and what the headline says of
/// it where that is shorter.
fn machines(survey: &Survey) -> (Option<Reading>, Option<String>) {
    let spoken = survey.spoken;
    let part = judged_machines(&Ok(answered(survey)), &Err(String::new()), None, None, None);
    // A node away, or one that has said no machine yet, is not read, as
    // `system status` says of it: its last word is no reading of now.
    if survey.signs.node_away || part.health == Health::Unread {
        return (None, None);
    }
    let machines = part.things.iter().filter(|thing| thing.kind == "machine");
    let mut away_holding = 0;
    let mut ill: Vec<(Health, String)> = Vec::new();
    for thing in machines {
        // One stopped is said as one out of reach wherever a machine is
        // said, so it is judged as one here.
        let lost = thing.looks.iter().any(|look| look.side == OUT_OF_REACH);
        let away = lost || !survey.machine(own(thing)).is_none_or(survey::reached);
        if away {
            // One out of reach is judged by whether it holds a cell, and
            // by nothing its last measure said.
            away_holding += usize::from(!survey.held_by(own(thing)).is_empty());
            continue;
        }
        if let Some(look) = thing
            .looks
            .first()
            .filter(|look| look.health > Health::Good)
        {
            let called = survey
                .machine(own(thing))
                .map_or_else(|| thing.name.clone(), |one| survey::name_of(one).to_owned());
            ill.push((look.health, format!("{called} {}", look.side)));
        }
    }
    if away_holding > 0 {
        let brief = spoken.count("away", away_holding);
        let said = if away_holding == 1 {
            spoken.word("agents:health:machines/holding")
        } else {
            let count = spoken.whole(away_holding);
            spoken.say("agents:health:machines/holdingMany", &[("count", &count)])
        };
        return (Some(Reading::new(Health::Bad, said)), Some(brief));
    }
    ill.sort_by_key(|(health, _)| std::cmp::Reverse(*health));
    if let Some((health, worst)) = ill.first() {
        let more = (ill.len() > 1).then(|| spoken.count("more", ill.len() - 1));
        let said = Spoken::dotted(&[worst.clone(), more.unwrap_or_default()]);
        return (Some(Reading::new(*health, said)), None);
    }
    let said = spoken.word("agents:health:machines/good");
    (Some(Reading::new(Health::Good, said)), None)
}

/// The links whose machine the node reaches: a link to one out of reach
/// is that machine's ill, which Machines judges.
fn judged<'a>(survey: &Survey, links: &'a [Value]) -> Vec<&'a Value> {
    links
        .iter()
        .filter(|link| {
            let machine = link["machine"].as_str().unwrap_or_default();
            survey.machine(machine).is_none_or(survey::reached)
        })
        .collect()
}

/// Links, by `system status`'s judgement of the mycelium's.
fn linked(survey: &Survey, links: &[Value]) -> Reading {
    let part = judged_links(&Ok(json!({"links": judged(survey, links)})));
    match part.side.first() {
        Some(down) if part.health > Health::Good => Reading::new(part.health, down.clone()),
        _ => Reading::new(part.health, survey.spoken.word("agents:health:links/good")),
    }
}

/// What Links steps in to (`health/links`): each link of this machine,
/// those down first, and one to a machine out of reach muted, since it
/// is no ill of the link's.
#[must_use]
pub fn links(survey: &Survey) -> Made {
    let spoken = survey.spoken;
    let place = ready::named(&[PLACE, "links"]);
    let mut rows: Vec<(u8, String, Row)> = survey
        .signs
        .links
        .unwrap_or_default()
        .iter()
        .filter_map(|link| {
            let name = link["machine"].as_str()?;
            let machine = survey.machine(name);
            let away = !machine.is_none_or(survey::reached);
            let state = link["state"].as_str().unwrap_or_default();
            let (rank, side) = match (away, state) {
                (true, _) => (2, hued(spoken.word("machines/unreachable"), "muted", None)),
                (false, "up") => (3, said(spoken.word("machines/reaches"))),
                (false, "stopped") => (1, hued(spoken.word("machines/unreachable"), "muted", None)),
                (false, _) => (0, hued(spoken.word("machines/unreaches"), "alert", None)),
            };
            let called = machine.map_or_else(
                || name.to_owned(),
                |machine| survey::name_of(machine).to_owned(),
            );
            let to = ready::named(&["machine", name]);
            let row = Row::new(&place, &format!("link:{name}"), "machine", &called)
                .with("thing", format!("machine:{name}"))
                .marked(
                    spoken.glyph("agents:machines").unwrap_or_default(),
                    if rank == 0 { "alert" } else { page::MACHINE },
                )
                .side(vec![side])
                .acts(vec![page::step_to(&to)]);
            Some((rank, name.to_owned(), row))
        })
        .collect();
    rows.sort_by(|one, other| (one.0, &one.1).cmp(&(other.0, &other.1)));
    let rows = rows.into_iter().map(|(_, _, row)| row.made()).collect();
    Made {
        rows: page::bounded(&place, rows, spoken),
        beside: Vec::new(),
    }
}

/// Queue: the heavy work the machines the node reaches have in hand,
/// worth a look while one with work waiting is short of memory; not
/// read while the node is away, has said no machine or read no queue.
fn queue(survey: &Survey) -> Option<Reading> {
    if survey.signs.node_away || survey.machines.is_empty() {
        return None;
    }
    let reached = || {
        survey
            .machines
            .iter()
            .filter(|machine| survey::reached(machine))
    };
    // None read, none judged: no queue's record is not no work.
    let in_hand = survey::in_hand_among(survey.machines.iter().copied())?;
    let starved = reached().any(|machine| {
        let waits = survey::in_hand(machine).is_some_and(|(_, waiting)| waiting > 0);
        waits && survey::short_of(machine).contains(&"memory")
    });
    let said = heavy(survey.spoken, in_hand);
    if starved {
        let spoken = survey.spoken;
        let memory = spoken.word("machines/memory");
        let short = spoken.say("machines/short", &[("what", &memory)]);
        Some(Reading::new(Health::Watch, Spoken::dotted(&[said, short])))
    } else {
        Some(Reading::new(Health::Good, said))
    }
}

/// Starts: worth a look while Joel has stopped them.
fn starts(spoken: &Spoken, stopped: bool) -> Reading {
    if stopped {
        Reading::new(Health::Watch, spoken.word("agents:health:starts/stopped"))
    } else {
        Reading::new(Health::Good, spoken.word("agents:health:starts/good"))
    }
}

/// Carries, from the node's `carry` records of the last day: bad while
/// one is refused or stuck, worth a look while one has been on its way
/// more than ten minutes.
fn carried(survey: &Survey, carries: &[Value]) -> Reading {
    let spoken = survey.spoken;
    let state = |carry: &Value, word: &str| carry["state"] == word;
    // Carried's own words count each: "1 refused", "2 stuck".
    let counted = |word: &str, count: usize| {
        let one = if count == 1 { "One" } else { "" };
        let said = spoken.say(
            &format!("agents:carried/{word}Count{one}"),
            &[("count", &spoken.whole(count))],
        );
        (count > 0).then_some(said)
    };
    let count = |word: &str| carries.iter().filter(|carry| state(carry, word)).count();
    let failed = [
        counted("refused", count("refused")),
        counted("stuck", count("stuck")),
    ];
    let failed: Vec<String> = failed.into_iter().flatten().collect();
    if !failed.is_empty() {
        return Reading::new(Health::Bad, Spoken::dotted(&failed));
    }
    let late = carries
        .iter()
        .filter(|carry| state(carry, "ordered") || state(carry, "carrying"))
        .filter(|carry| {
            let ordered = clock::ms_of(&carry["at"]);
            ordered.is_some_and(|at| survey.now.saturating_sub(at) > CARRY_LATE_MS)
        })
        .count();
    if late > 0 {
        let said = counted("underWay", late).unwrap_or_default();
        return Reading::new(Health::Watch, said);
    }
    if carries.is_empty() {
        Reading::new(Health::Good, spoken.word("agents:health:carried/good"))
    } else {
        let count = spoken.whole(carries.len());
        Reading::new(
            Health::Good,
            spoken.say("agents/todayCount", &[("count", &count)]),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survey::fixture::Read;

    /// The readings the contract's realm gives the checks whose sources
    /// are other daemons'.
    fn signs(links: &[Value]) -> Signs<'_> {
        let good = |said: &str| Some(Reading::new(Health::Good, said));
        Signs {
            node_away: false,
            links: Some(links),
            starts_stopped: Some(false),
            carries: Some(&[]),
            receptors: good("all taking in"),
            budgets: Some(Reading {
                to: Some("budget/proxy".to_owned()),
                ..Reading::new(Health::Watch, "week 84%")
            }),
            spec: good("all in spec"),
            asked: good("all with someone on it"),
        }
    }

    fn check<'a>(place: &'a Made, id: &str) -> &'a Value {
        let key = format!("row:health:{id}");
        let found = place.rows.iter().find(|row| row["key"] == key.as_str());
        found.unwrap_or_else(|| panic!("Health holds {key}"))
    }

    #[test]
    fn a_check_another_daemon_reads_says_what_that_one_judged() {
        let read = Read::new();
        let links = read.links();
        let signs = signs(&links);
        let survey = Survey {
            signs: &signs,
            ..read.survey()
        };
        let made = place(&survey);
        let budgets = check(&made, "budgets");
        assert_eq!(
            budgets["side"],
            json!([{"said": "week 84%", "hue": "warning"}]),
            "its own words, in the hue of how it stands"
        );
        assert_eq!(budgets["held"], json!({"health": "watch"}));
        assert_eq!(
            budgets["acts"][0]["to"],
            json!("budget/proxy"),
            "it steps in to the place its reading names"
        );
        let receptors = check(&made, "receptors");
        assert_eq!(receptors["side"], json!([{"said": "all taking in"}]));
        assert_eq!(
            receptors["hue"],
            json!("program"),
            "a check that is well has no role"
        );
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("Machines 1 out of reach \u{b7} Cells 1 stuck \u{b7} 1 more"),
            "the two worst are named and the rest counted"
        );
    }

    #[test]
    fn a_check_nothing_reads_yet_holds_its_place_and_is_no_ill() {
        let read = Read::new();
        let made = place(&read.survey());
        let ids: Vec<&str> = made
            .rows
            .iter()
            .filter(|row| row["kind"] == "check")
            .filter_map(|row| row["key"].as_str()?.rsplit(':').next())
            .collect();
        assert_eq!(
            ids,
            [
                "cells",
                "machines",
                "links",
                "queue",
                "receptors",
                "starts",
                "carries",
                "budgets",
                "spec",
                "asked"
            ],
            "ten checks, in the one order, whatever reads"
        );
        let spec = check(&made, "spec");
        assert_eq!(spec["side"], json!([{"said": "\u{2026}"}]));
        assert_eq!(spec["held"], json!({"health": "unread"}));
        assert_eq!(spec["hue"], json!("muted"));
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("Machines 1 out of reach \u{b7} Cells 1 stuck"),
            "a check not read is not among the ill"
        );
    }

    #[test]
    fn a_machine_out_of_reach_holding_no_cell_is_not_ill_health() {
        let read = Read::new();
        let survey = read.survey();
        let cells: Vec<_> = survey
            .cells
            .iter()
            .filter(|cell| cell.machine != "dory")
            .copied()
            .collect();
        let survey = Survey {
            cells: &cells,
            ..read.survey()
        };
        let made = place(&survey);
        let machines = check(&made, "machines");
        assert_eq!(
            machines["side"],
            json!([{"said": "all in reach"}]),
            "skiff and dory are out of reach and hold nothing"
        );
        assert_eq!(machines["held"], json!({"health": "good"}));
        assert_eq!(machines["hue"], json!("program"));
    }

    #[test]
    fn a_machine_stopped_that_holds_a_cell_is_bad_as_one_out_of_reach_is() {
        let read = Read::new();
        let survey = read.survey();
        let mut dory = survey.machine("dory").expect("dory is listed").clone();
        dory["state"] = json!("stopped");
        let machines = survey.machines.iter();
        let machines = machines.map(|one| if one["name"] == "dory" { &dory } else { *one });
        let survey = Survey {
            machines: machines.collect(),
            ..read.survey()
        };
        let made = place(&survey);
        let machines = check(&made, "machines");
        assert_eq!(
            machines["held"],
            json!({"health": "bad"}),
            "Machines and its own page say it out of reach in alert, so Health does: {machines}"
        );
    }

    #[test]
    fn machines_a_node_away_last_said_or_never_said_are_not_read() {
        let read = Read::new();
        let unread = |made: &Made, id: &str| {
            let check = check(made, id);
            assert_eq!(
                check["side"],
                json!([{"said": "\u{2026}"}]),
                "{id}: {check}"
            );
            assert_eq!(check["held"], json!({"health": "unread"}), "{id}: {check}");
        };
        let none = Survey {
            machines: Vec::new(),
            ..read.survey()
        };
        let made = place(&none);
        unread(&made, "machines");
        unread(&made, "queue");
        let unsaid = Survey {
            machines: Vec::new(),
            cells: &[],
            ..read.survey()
        };
        assert_eq!(
            glance(&unsaid).head(),
            json!({"said": "\u{2026}"}),
            "a node yet to say a machine has ruled no ill out"
        );
        let mut queueless: Vec<Value> = read.survey().machines.into_iter().cloned().collect();
        for machine in &mut queueless {
            if let Some(room) = machine["room"].as_object_mut() {
                room.remove("in_hand");
            }
        }
        let unqueued = Survey {
            machines: queueless.iter().collect(),
            ..read.survey()
        };
        let made = place(&unqueued);
        unread(&made, "queue");
        assert_eq!(
            check(&made, "machines")["held"]["health"],
            json!("bad"),
            "machines whose queues are unread are judged all the same"
        );
        let signs = Signs {
            node_away: true,
            ..Signs::default()
        };
        let away = Survey {
            signs: &signs,
            ..read.survey()
        };
        let made = place(&away);
        unread(&made, "machines");
        unread(&made, "queue");
        assert_eq!(
            made.beside[0]["head"]["said"],
            json!("Cells 1 stuck"),
            "what a node away last said of its machines is no ill"
        );
        let well = Survey {
            cells: &[],
            signs: &signs,
            ..read.survey()
        };
        let glance = glance(&well);
        assert_eq!(
            (glance.head(), glance.hue),
            (json!({"said": "\u{2026}"}), None),
            "with its machines unread nothing ill is not all well"
        );
    }

    #[test]
    fn machines_are_judged_as_system_status_judges_them() {
        let read = Read::new();
        let survey = read.survey();
        let mut tern = survey.machine("tern").expect("tern is listed").clone();
        tern["disk_band"] = json!("nearly-full");
        tern["disk_free"] = json!(3_000_000_000_u64);
        let machines: Vec<&Value> = survey
            .machines
            .iter()
            .map(|machine| {
                if machine["name"] == "tern" {
                    &tern
                } else {
                    *machine
                }
            })
            .collect();
        let cells: Vec<_> = survey
            .cells
            .iter()
            .filter(|cell| cell.machine != "dory")
            .copied()
            .collect();
        let survey = Survey {
            machines,
            cells: &cells,
            ..read.survey()
        };
        let made = place(&survey);
        let machines = check(&made, "machines");
        assert_eq!(
            machines["side"],
            json!([{"said": "tern nearly full disk, 3 GB free", "hue": "alert"}]),
            "in system status's own words for it"
        );
        assert_eq!(machines["held"], json!({"health": "bad"}));
    }

    #[test]
    fn a_link_down_to_a_machine_in_reach_is_bad_and_one_to_a_lost_machine_is_machines_ill() {
        let read = Read::new();
        let mut links = read.links();
        let survey = Survey { ..read.survey() };
        assert_eq!(
            linked(&survey, &links),
            Reading::new(Health::Good, "all up"),
            "the links to skiff and dory are down, and both machines are out of reach"
        );
        for link in &mut links {
            if link["machine"] == "tern" {
                link["state"] = json!("down");
            }
        }
        assert_eq!(
            linked(&survey, &links),
            Reading::new(Health::Bad, "link to tern down"),
            "in system status's own words for it"
        );
        let signs = Signs {
            links: Some(&links),
            ..Signs::default()
        };
        let survey = Survey {
            signs: &signs,
            ..read.survey()
        };
        let listed = super::links(&survey);
        let said: Vec<(&str, &str)> = listed
            .rows
            .iter()
            .map(|row| {
                let name = row["name"].as_str().unwrap_or_default();
                (name, row["side"][0]["said"].as_str().unwrap_or_default())
            })
            .collect();
        assert_eq!(
            said,
            [
                ("tern", "not reached"),
                ("dory", "out of reach"),
                ("skiff", "out of reach"),
                ("heron", "reached"),
                ("lighthouse", "reached"),
                ("osprey", "reached"),
            ],
            "the one down first"
        );
        assert_eq!(listed.rows[0]["key"], json!("row:health/links:link:tern"));
    }

    #[test]
    fn carries_and_starts_read_from_what_the_node_says() {
        let read = Read::new();
        let survey = read.survey();
        let carry = |state: &str, at: &str| json!({"state": state, "at": at});
        assert_eq!(
            carried(&survey, &[carry("arrived", "2026-12-14T11:10:00Z")]),
            Reading::new(Health::Good, "1 today")
        );
        assert_eq!(
            carried(&survey, &[carry("carrying", "2026-12-14T11:55:00Z")]),
            Reading::new(Health::Good, "1 today"),
            "five minutes on its way is no look yet"
        );
        assert_eq!(
            carried(&survey, &[carry("carrying", "2026-12-14T11:40:00Z")]),
            Reading::new(Health::Watch, "1 on its way")
        );
        assert_eq!(
            carried(
                &survey,
                &[
                    carry("stuck", "2026-12-14T11:40:00Z"),
                    carry("refused", "2026-12-13T20:00:00Z")
                ]
            ),
            Reading::new(Health::Bad, "1 refused \u{b7} 1 stuck")
        );
        assert_eq!(
            starts(survey.spoken, true),
            Reading::new(Health::Watch, "stopped")
        );
    }

    #[test]
    fn heavy_work_waiting_on_a_machine_short_of_memory_is_worth_a_look() {
        let read = Read::new();
        let survey = read.survey();
        let mut harbour = survey
            .machine("harbour")
            .expect("harbour is listed")
            .clone();
        harbour["room"]["over"] = json!(["memory"]);
        let machines: Vec<&Value> = survey
            .machines
            .iter()
            .map(|machine| {
                if machine["here"] == true {
                    &harbour
                } else {
                    *machine
                }
            })
            .collect();
        let survey = Survey {
            machines,
            ..read.survey()
        };
        assert_eq!(
            queue(&survey),
            Some(Reading::new(
                Health::Watch,
                "1 running \u{b7} 1 waiting \u{b7} short of memory"
            ))
        );
    }

    #[test]
    fn all_well_is_said_when_no_check_is_ill() {
        let read = Read::new();
        let survey = read.survey();
        let machines: Vec<&Value> = vec![survey.machine("lighthouse").expect("it is listed")];
        let survey = Survey {
            machines,
            cells: &[],
            ..read.survey()
        };
        let glance = glance(&survey);
        assert_eq!(
            glance.head(),
            json!({"said": "all well"}),
            "and no strip to draw"
        );
        assert_eq!(glance.hue, None);
    }
}
