//! A room that reads not ready while sessions under the lead sat on
//! it. Frozen, stopped or cut off, its sessions can't be reached, and
//! the node then says them as no cells at all, so nothing else the
//! signal reads names them: who sat there is held from the last read
//! that found the room ready. On 7 December 2026 two rooms froze under
//! a memory bound they shared, one with twenty sessions on it, and no
//! session that leads any of them was told.
//!
//! One read not ready says nothing: a link drops for a moment. Two
//! running is a spell, said once to each session that leads one that
//! sat there, once to the rooms' owner in fields its own program
//! reads, and to the lead of them all where three or more sat there.
//! A session that ended in the minutes between the room's last ready
//! read and its first not ready one isn't told from one cut off, and
//! each line says so.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Machine, READS_RUNNING, TOO_OLD, lasted};
use crate::card::quoted;
use crate::fan_out::{COSTS_THE_LEAD_AT, Line, Look, tail};

/// The most of what a room's way in said of its being stopped that a
/// line says.
const STOPPED_AT_MOST: usize = 80;

/// Who sat on a room at the last read that found it ready, and its
/// spell of reading not ready since.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Sat {
    /// When it was last read ready.
    #[serde(default)]
    ready_at: Value,
    /// Each session under the lead that sat there then and wasn't
    /// parked, with the session that leads it.
    #[serde(default)]
    sessions: BTreeMap<String, String>,
    /// How many reads running it has read not ready since.
    #[serde(default)]
    reads: u32,
    #[serde(default)]
    said: bool,
}

/// What is due of the rooms not ready at this read, with who sat on
/// each ready room kept anew. A `show` speaks on the first read not
/// ready, since it keeps nothing to count a second by.
pub fn lines(
    look: &Look,
    machines: &[Machine],
    sat: &mut BTreeMap<String, Sat>,
    show: bool,
) -> Vec<Line> {
    let mut by_name: Vec<&Machine> = machines
        .iter()
        .filter(|machine| !look.who.no_room.contains(&machine.name))
        .collect();
    by_name.sort_by(|one, other| one.name.cmp(&other.name));
    let mut due = Vec::new();
    for machine in by_name {
        if machine.ready {
            // Facts too old say nothing of who sits there now: what
            // was held of it stays as it was.
            if machine.age <= TOO_OLD {
                let now_there = Sat {
                    ready_at: Value::from(look.now),
                    sessions: seated(look, &machine.name),
                    reads: 0,
                    said: false,
                };
                sat.insert(machine.name.clone(), now_there);
            }
            continue;
        }
        // A room never read ready is one nobody is known to sit on.
        let Some(spell) = sat.get_mut(&machine.name) else {
            continue;
        };
        spell.reads = spell.reads.saturating_add(1);
        let there = still_there(look, &machine.name, &spell.sessions);
        let early = spell.reads < READS_RUNNING && !show;
        if there.is_empty() || spell.said || early {
            continue;
        }
        spell.said = true;
        due.extend(said(look, machine, spell, &there));
    }
    // A machine gone from the balance takes what was held of it.
    sat.retain(|name, _| machines.iter().any(|machine| &machine.name == name));
    due
}

/// Each session under the lead that sits on `room` and isn't parked,
/// with the session that leads it.
fn seated(look: &Look, room: &str) -> BTreeMap<String, String> {
    look.cells
        .iter()
        .filter(|cell| cell.machine.as_deref() == Some(room) && !cell.parked())
        .filter_map(|cell| {
            let hub = look.leads.get(&cell.name)?;
            Some((cell.name.clone(), hub.clone()))
        })
        .collect()
}

/// The sessions that `sat` on `room`, each with the session that led
/// it, less any the node now says as a cell somewhere else: that one
/// was moved off and runs.
fn still_there<'a>(
    look: &Look,
    room: &str,
    sat: &'a BTreeMap<String, String>,
) -> Vec<(&'a str, &'a str)> {
    let elsewhere = |name: &str| {
        look.cells
            .iter()
            .any(|cell| cell.name == name && cell.machine.as_deref() != Some(room))
    };
    sat.iter()
        .filter(|(name, _)| !elsewhere(name))
        .map(|(name, hub)| (name.as_str(), hub.as_str()))
        .collect()
}

/// The lines one room's spell is said by: to each session leading one
/// that sat there, to the rooms' owner, and to the lead of them all
/// where it costs three or more. A session whose lead is no cell now,
/// as one that sat on the same room isn't, is the lead of them all's.
fn said(look: &Look, machine: &Machine, spell: &Sat, there: &[(&str, &str)]) -> Vec<Line> {
    let lead = look.who.lead.as_str();
    let minutes = lasted(&spell.ready_at, look.now);
    let short = format!("…{}", tail(&machine.name));
    let stopped = machine.stopped.as_deref().map_or_else(String::new, |by| {
        let by = quoted(by, STOPPED_AT_MOST);
        if by.is_empty() {
            "; its way in says it is stopped".to_owned()
        } else {
            format!("; its way in says it is stopped (\"{by}\")")
        }
    });
    let what = format!(
        "{} ({short}) has read not ready for {} reads running, and last read ready {minutes} min \
         ago{stopped}. The node tells a room frozen, stopped or cut off alike: its sessions can't \
         be reached from here, and may not be running",
        machine.name, spell.reads
    );
    let cure = format!(
        "A session that ended since isn't told from one cut off. Cheapest cure: wait on nothing \
         from them and seat nothing more on {short} until it reads ready; the rooms' owner is \
         told by this same signal."
    );
    let mut led_by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for &(one, hub) in there {
        let runs = look.cells.iter().any(|cell| cell.name == hub);
        let hears = if runs { hub } else { lead };
        led_by.entry(hears).or_default().push(one);
    }
    let costs_the_lead = there.len() >= COSTS_THE_LEAD_AT;
    let mut due = Vec::new();
    for (hub, names) in &led_by {
        if *hub == lead && costs_the_lead {
            continue;
        }
        due.push(Line::new(
            hub,
            format!(
                "Cadence signal: {what}. {} of the sessions you lead sat there when it last \
                 read ready ({}). {cure} Said once for this spell.",
                names.len(),
                names.join(", ")
            ),
        ));
    }
    let each: Vec<String> = led_by
        .iter()
        .map(|(hub, names)| format!("{hub} {}", names.len()))
        .collect();
    // One line a spell for the room, whoever leads the sessions there.
    due.push(Line::new(
        &look.who.rooms_owner,
        format!(
            "Cadence signal for the rooms' owner: room={} reads=not-ready running={} \
             minutes={minutes} stopped={} sat-under-{lead}={} by-lead={}. Its leads are told to \
             seat nothing more there until it reads ready. Said once for this spell.",
            machine.name,
            spell.reads,
            if machine.stopped.is_some() {
                "yes"
            } else {
                "no"
            },
            there.len(),
            each.join("+").replace(' ', ":"),
        ),
    ));
    if costs_the_lead {
        due.push(Line::new(
            lead,
            format!(
                "Cadence signal: {what}. {} sessions under you sat there when it last read \
                 ready (by lead: {}). {cure} Said once for this spell.",
                there.len(),
                each.join(", ")
            ),
        ));
    }
    due
}
