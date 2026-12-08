//! A room that reads over, or with no room left, while sessions under
//! the lead work on it: what slows them is the machine, not their own
//! work. Read from how the node says each machine carries its work
//! (`mycelium balance -o json`), joined with where each session sits.
//!
//! One read over says nothing: a room is over for a minute whenever a
//! build starts. Two running is a spell, said once to each session
//! that leads a working session there, once to the rooms' owner in
//! fields its own program reads, and to the lead of them all only
//! where three or more of its working sessions sit there. A room that
//! reads not ready is another matter, and away.rs's.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::led::Session;
use super::{COSTS_THE_LEAD_AT, Line, Look, seconds, tail};

pub mod away;

/// How many reads running a room reads over before it is said.
const READS_RUNNING: u32 = 2;
/// Facts about a machine older than this many seconds place nothing:
/// neither over nor not.
const TOO_OLD: f64 = 600.0;

/// A machine as the balance says it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Machine {
    pub name: String,
    ready: bool,
    /// What its way in said where that says it is stopped, which may
    /// be nothing more than that.
    stopped: Option<String>,
    /// How old its facts are, in seconds.
    age: f64,
    over: bool,
    room: bool,
    load: Option<f64>,
    memory: Option<f64>,
    processor: Option<f64>,
    stall: Option<f64>,
    busy: Option<u64>,
    idle: Option<u64>,
    /// What it is past: `cpu`, `memory` and the like.
    past: Vec<String>,
}

/// A room's spell of reading over: how many reads running, since
/// when, and whether it was said.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Spell {
    #[serde(default)]
    reads: u32,
    #[serde(default)]
    since: Value,
    #[serde(default)]
    said: bool,
}

/// The machines the balance names, from its newest line.
///
/// # Errors
///
/// When the balance says nothing, isn't JSON or names no machines.
pub fn machines(balance: &str) -> Result<Vec<Machine>, String> {
    let line = balance
        .lines()
        .rfind(|line| !line.trim().is_empty())
        .ok_or("the balance said nothing")?;
    let read: Value =
        serde_json::from_str(line).map_err(|err| format!("the balance isn't JSON: {err}"))?;
    let listed = read["machines"]
        .as_array()
        .ok_or("the balance names no machines")?;
    Ok(listed.iter().filter_map(machine).collect())
}

fn machine(said: &Value) -> Option<Machine> {
    Some(Machine {
        name: said["machine"].as_str()?.to_owned(),
        ready: said["ready"].as_bool().unwrap_or(false),
        stopped: said["stopped"].as_str().map(str::to_owned),
        age: said["age"].as_f64().unwrap_or(0.0),
        over: said["over"].as_bool().unwrap_or(false),
        room: said["room"].as_bool().unwrap_or(true),
        load: said["load"].as_f64(),
        memory: said["memory"].as_f64(),
        processor: said["processor"].as_f64(),
        stall: said["stall"].as_f64(),
        busy: said["busy"].as_u64(),
        idle: said["idle"].as_u64(),
        past: said["past"]
            .as_array()
            .map(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
    })
}

impl Machine {
    /// Whether it is over or has no room; nothing where its facts place
    /// nothing, being too old or the machine not ready.
    fn crowded(&self) -> Option<bool> {
        (self.ready && self.age <= TOO_OLD).then_some(self.over || !self.room)
    }
}

/// The machines among `machines` that are rooms, by name: one the
/// settings name as no room is left out.
fn rooms_of<'a>(look: &Look, machines: &'a [Machine]) -> Vec<&'a Machine> {
    let mut by_name: Vec<&Machine> = machines
        .iter()
        .filter(|machine| !look.who.no_room.contains(&machine.name))
        .collect();
    by_name.sort_by(|one, other| one.name.cmp(&other.name));
    by_name
}

/// How many sessions each lead in `led_by` leads there, as a line
/// says them: the lead, a space, the count.
fn each_of(led_by: &BTreeMap<&str, Vec<&str>>) -> Vec<String> {
    led_by
        .iter()
        .map(|(hub, names)| format!("{hub} {}", names.len()))
        .collect()
}

/// What is due of the rooms this read, with each room's spell moved
/// on. A `show` speaks on the first read over, since it keeps nothing
/// to count a second by.
pub fn lines(
    look: &Look,
    machines: &[Machine],
    spells: &mut BTreeMap<String, Spell>,
    show: bool,
) -> Vec<Line> {
    let mut due = Vec::new();
    for machine in rooms_of(look, machines) {
        let Some(crowded) = machine.crowded() else {
            // Facts that place nothing break a run of reads: a spell
            // not yet said starts over, and one said stays said.
            if spells.get(&machine.name).is_some_and(|spell| !spell.said) {
                spells.remove(&machine.name);
            }
            continue;
        };
        if !crowded {
            spells.remove(&machine.name);
            continue;
        }
        let spell = spells.entry(machine.name.clone()).or_insert_with(|| Spell {
            reads: 0,
            since: Value::from(look.now),
            said: false,
        });
        spell.reads += 1;
        let there: Vec<&Session> = look
            .cells
            .iter()
            .filter(|cell| cell.machine.as_deref() == Some(machine.name.as_str()))
            .filter(|cell| look.leads.contains_key(&cell.name))
            .collect();
        let working: Vec<&Session> = there
            .iter()
            .copied()
            .filter(|cell| cell.working())
            .collect();
        let early = spell.reads < READS_RUNNING && !show;
        if working.is_empty() || spell.said || early {
            continue;
        }
        spell.said = true;
        due.extend(said(look, machine, spell, there.len(), &working));
    }
    // A machine gone from the balance ends its spell with it.
    spells.retain(|name, _| machines.iter().any(|machine| &machine.name == name));
    due
}

/// A share as a percentage, or `?` where the balance gave none.
fn percent(share: Option<f64>) -> String {
    share.map_or_else(|| "?".to_owned(), |share| format!("{:.0}%", 100.0 * share))
}

/// A count, or `?` where the balance gave none.
fn count(sessions: Option<u64>) -> String {
    sessions.map_or_else(|| "?".to_owned(), |sessions| sessions.to_string())
}

/// The whole minutes from a spell's kept `since` to `now`, as a line
/// says them. A kept time is whatever the state's file holds: one
/// that doesn't read, is yet to come as a clock set back leaves one,
/// or is at or before the epoch's start says no minutes, since none
/// it could say would be true.
fn lasted(since: &Value, now: i64) -> i64 {
    seconds(since)
        .filter(|kept| (1..=now).contains(kept))
        .map_or(0, |kept| (now - kept) / 60)
}

/// The lines one room's spell is said by: to each session leading a
/// working session there, to the rooms' owner, and to the lead of
/// them all where it costs three or more.
fn said(
    look: &Look,
    machine: &Machine,
    spell: &Spell,
    seated: usize,
    working: &[&Session],
) -> Vec<Line> {
    let lead = look.who.lead.as_str();
    let minutes = lasted(&spell.since, look.now);
    let past = if machine.past.is_empty() {
        "nothing named".to_owned()
    } else {
        machine.past.join(", ")
    };
    let short = format!("…{}", tail(&machine.name));
    let reads_as = if machine.over { "over" } else { "no room" };
    let what = format!(
        "{} ({short}) has read {reads_as} for {} reads running ({minutes} min): load {} (memory \
         {}, processors {}, stall {}; past: {past}), with {} busy and {} idle sessions",
        machine.name,
        spell.reads,
        percent(machine.load),
        percent(machine.memory),
        percent(machine.processor),
        percent(machine.stall),
        count(machine.busy),
        count(machine.idle),
    );
    let cure = format!(
        "Cheapest cure: seat nothing more on {short} until it reads room again; the rooms' owner \
         is told by this same signal."
    );
    let mut led_by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for cell in working {
        let hub = look.leads.get(&cell.name).map_or(lead, String::as_str);
        led_by.entry(hub).or_default().push(&cell.name);
    }
    let costs_the_lead = working.len() >= COSTS_THE_LEAD_AT;
    let mut due = Vec::new();
    for (hub, names) in &mut led_by {
        if *hub == lead && costs_the_lead {
            continue;
        }
        names.sort_unstable();
        due.push(Line::new(
            hub,
            format!(
                "Cadence signal: {what}. {} of the sessions you lead work there ({}). {cure} Said \
                 once for this spell.",
                names.len(),
                names.join(", ")
            ),
        ));
    }
    let each = each_of(&led_by);
    // One line a spell for the room, whoever leads the sessions there.
    due.push(Line::new(
        &look.who.rooms_owner,
        format!(
            "Cadence signal for the rooms' owner: room={} reads={} running={} minutes={minutes} \
             load={} memory={} processors={} stall={} past={} busy={} idle={} \
             working-under-{lead}={} seated-under-{lead}={seated} by-lead={}. Its leads are told \
             to seat nothing more there until it reads room again. Said once for this spell.",
            machine.name,
            reads_as.replace(' ', "-"),
            spell.reads,
            percent(machine.load),
            percent(machine.memory),
            percent(machine.processor),
            percent(machine.stall),
            past.replace(", ", "+").replace(' ', "-"),
            count(machine.busy),
            count(machine.idle),
            working.len(),
            each.join("+").replace(' ', ":"),
        ),
    ));
    if costs_the_lead {
        due.push(Line::new(
            lead,
            format!(
                "Cadence signal: {what}. {} working sessions under you sit there of {seated} \
                 seated (by lead: {}). {cure} Said once for this spell.",
                working.len(),
                each.join(", ")
            ),
        ));
    }
    due
}
