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
//!
//! A room whose spell was said is said once more when it reads ready
//! again, to the same leads, who were told to seat nothing more there
//! until it did. A room read ready from facts too old is neither: it
//! may be back or frozen, so what is held of it stands, where a room
//! that reads over starts its count again.
//!
//! A room that starts again reads ready with fewer sessions on it:
//! most come back within minutes, and one that doesn't is a session
//! nowhere, as one that ended is. Those that sat there, and are still
//! sessions nowhere at the room's second ready read after, are said
//! once to each session that led one and to the lead of them all at
//! three or more. A room that started again inside one gap between
//! reads never read not ready: there it takes three or more that sat
//! there, and half of them or more, gone between two reads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Machine, READS_RUNNING, TOO_OLD, each_of, lasted, rooms_of};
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
    /// Each session that sat there and has been a session nowhere
    /// since the room read ready again, with the session that led it.
    #[serde(default)]
    lost: BTreeMap<String, String>,
    /// How many ready reads running those have been sessions nowhere.
    #[serde(default)]
    lost_reads: u32,
    /// How many reads it read not ready before those were lost.
    #[serde(default)]
    down: u32,
    /// Each session that sat there a ready read ago and is a session
    /// nowhere at the last: ended, unless the room reads not ready
    /// next, the node dropping a room's sessions before the room.
    #[serde(default)]
    left: BTreeMap<String, String>,
}

impl Sat {
    /// Every session held as having sat there, with who led each.
    fn all(&self) -> BTreeMap<String, String> {
        let held = [&self.sessions, &self.lost, &self.left];
        held.into_iter()
            .flatten()
            .map(|(name, hub)| (name.clone(), hub.clone()))
            .collect()
    }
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
    let mut due = Vec::new();
    for machine in rooms_of(look, machines) {
        if machine.ready {
            // Facts too old say nothing of who sits there now: what
            // was held of it stays as it was.
            if machine.age <= TOO_OLD {
                let before = sat.remove(&machine.name).unwrap_or_default();
                let (now_there, lost) = ready_again(look, machine, &before, show);
                due.extend(lost);
                sat.insert(machine.name.clone(), now_there);
            }
            continue;
        }
        // A room never read ready is one nobody is known to sit on.
        let Some(spell) = sat.get_mut(&machine.name) else {
            continue;
        };
        spell.reads = spell.reads.saturating_add(1);
        let sat_there = spell.all();
        let there = still_there(look, &machine.name, &sat_there);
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

/// A room read ready: who sits there now, held anew, with those that
/// sat there before and are sessions nowhere now, and what is due of
/// them. They are held as lost only after a read not ready, or where
/// three or more that sat there, and half of them or more, went
/// between two reads: fewer are sessions ending as they do, held one
/// read as having left. Still nowhere at the second ready read, those
/// lost are said once and let go, since a room that starts again
/// brings most of its sessions back within minutes. A `show` speaks at
/// the first, keeping nothing to count a second by. A room whose
/// spell was said is said as ready again, here.
fn ready_again(look: &Look, machine: &Machine, before: &Sat, show: bool) -> (Sat, Vec<Line>) {
    let gone = |held: &BTreeMap<String, String>| -> BTreeMap<String, String> {
        held.iter()
            .filter(|(name, _)| !look.cells.iter().any(|cell| cell.name == **name))
            .map(|(name, hub)| (name.clone(), hub.clone()))
            .collect()
    };
    let mut lost = gone(&before.lost);
    let went = gone(&before.sessions);
    let emptied = went.len() >= COSTS_THE_LEAD_AT && went.len() * 2 >= before.sessions.len();
    let was_down = before.reads > 0;
    let anew = was_down || emptied;
    let mut held = Sat {
        ready_at: Value::from(look.now),
        sessions: seated(look, &machine.name),
        ..Sat::default()
    };
    if was_down {
        lost.extend(gone(&before.left));
    }
    if anew {
        lost.extend(went);
    } else {
        held.left = went;
    }
    let mut due = Vec::new();
    if before.said {
        due.extend(back_said(look, machine, before));
    }
    if lost.is_empty() {
        return (held, due);
    }
    let reads = if anew {
        1
    } else {
        before.lost_reads.saturating_add(1)
    };
    let down = if was_down { before.reads } else { before.down };
    if reads >= READS_RUNNING || show {
        due.extend(lost_said(look, machine, &lost, down));
    } else {
        held.lost = lost;
        held.lost_reads = reads;
        held.down = down;
    }
    (held, due)
}

/// The lines a room whose spell was said is said by once it reads
/// ready again: to each session that led one that sat there, and to
/// the lead of them all where they were three or more.
fn back_said(look: &Look, machine: &Machine, before: &Sat) -> Vec<Line> {
    let what = format!(
        "{} (…{}) reads ready again after {} reads not ready, so work may be seated there \
         again",
        machine.name,
        tail(&machine.name),
        before.reads
    );
    let then = "any still a session nowhere at the next read is named to you then. Said once.";
    let sat_there = before.all();
    let (mut due, top) = to_leads(
        look,
        &hearing(look, &sat_there),
        |names| {
            format!(
                "Cadence signal: {what}. {} of the sessions you lead sat there ({}); {then}",
                names.len(),
                names.join(", ")
            )
        },
        |all, each| {
            format!(
                "Cadence signal: {what}. {all} sessions under you sat there (by lead: {each}); \
                 {then}"
            )
        },
    );
    due.extend(top);
    due
}

/// The lines those lost with a room are said by: to each session that
/// led one, and to the lead of them all where they are three or more.
fn lost_said(
    look: &Look,
    machine: &Machine,
    lost: &BTreeMap<String, String>,
    down: u32,
) -> Vec<Line> {
    let short = format!("…{}", tail(&machine.name));
    let how = match down {
        0 => "reads ready, and sessions that sat on it went together between two reads".to_owned(),
        1 => "reads ready again after one read not ready".to_owned(),
        more => format!("reads ready again after {more} reads not ready"),
    };
    let what = format!("{} ({short}) {how}", machine.name);
    let cure = "The node doesn't tell one that ended from one lost when its room stopped. \
                Cheapest cure: take what each was doing as unfinished, and start again \
                whichever you still need. Said once.";
    let (mut due, top) = to_leads(
        look,
        &hearing(look, lost),
        |names| {
            format!(
                "Cadence signal: {what}. {} of the sessions you lead that sat there are no \
                 longer sessions anywhere ({}). {cure}",
                names.len(),
                names.join(", ")
            )
        },
        |all, each| {
            format!(
                "Cadence signal: {what}. {all} sessions under you that sat there are no \
                 longer sessions anywhere (by lead: {each}). {cure}"
            )
        },
    );
    due.extend(top);
    due
}

/// Those `held`, each with the session that led it, by the session
/// that hears of each, as [`heard_by`] has it.
fn hearing<'a>(
    look: &'a Look,
    held: &'a BTreeMap<String, String>,
) -> BTreeMap<&'a str, Vec<&'a str>> {
    let there: Vec<(&str, &str)> = held
        .iter()
        .map(|(name, hub)| (name.as_str(), hub.as_str()))
        .collect();
    heard_by(look, &there)
}

/// Those `there`, by the session that hears of each: the one that led
/// it where that is a cell now, else the lead of them all, as a lead
/// that sat on the same room is no cell while it is out of reach.
fn heard_by<'a>(look: &'a Look, there: &[(&'a str, &'a str)]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut led_by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for &(one, hub) in there {
        let runs = look.cells.iter().any(|cell| cell.name == hub);
        let hears = if runs { hub } else { look.who.lead.as_str() };
        led_by.entry(hears).or_default().push(one);
    }
    led_by
}

/// A line to each session in `led_by`, of those it hears of, and one
/// to the lead of them all where they are three or more, who then
/// gets none as a session's own lead: its one line names those it
/// leads itself after the count by lead.
fn to_leads(
    look: &Look,
    led_by: &BTreeMap<&str, Vec<&str>>,
    to_one: impl Fn(&[&str]) -> String,
    to_lead: impl Fn(usize, &str) -> String,
) -> (Vec<Line>, Option<Line>) {
    let lead = look.who.lead.as_str();
    let all: usize = led_by.values().map(Vec::len).sum();
    let costs_the_lead = all >= COSTS_THE_LEAD_AT;
    let ones = led_by
        .iter()
        .filter(|(hub, _)| !(**hub == lead && costs_the_lead))
        .map(|(hub, names)| Line::new(hub, to_one(names)))
        .collect();
    let top = costs_the_lead.then(|| {
        let each = each_of(led_by).join(", ");
        let each = match led_by.get(lead) {
            Some(own) => format!("{each}; led by you: {}", own.join(", ")),
            None => each,
        };
        Line::new(lead, to_lead(all, &each))
    });
    (ones, top)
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
/// where it costs three or more.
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
    let led_by = heard_by(look, there);
    let (mut due, top) = to_leads(
        look,
        &led_by,
        |names| {
            format!(
                "Cadence signal: {what}. {} of the sessions you lead sat there when it last \
                 read ready ({}). {cure} Said once for this spell.",
                names.len(),
                names.join(", ")
            )
        },
        |all, each| {
            format!(
                "Cadence signal: {what}. {all} sessions under you sat there when it last read \
                 ready (by lead: {each}). {cure} Said once for this spell."
            )
        },
    );
    let each = each_of(&led_by);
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
    due.extend(top);
    due
}
