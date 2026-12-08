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
//! again, to the leads its spell was said to and are sessions still,
//! who were told to seat nothing more there until it did: who was told
//! is kept with the spell, and the lead of them all, told of three or
//! more, hears of them again whichever of their leads ended since. A
//! room read ready from facts too old is neither: it may be back or
//! frozen, so what is held of it stands, where a room that reads over
//! starts its count again.
//!
//! A room that starts again reads ready with fewer sessions on it:
//! most come back within minutes, and one that doesn't is a session
//! nowhere, as one that ended is. Those that sat there, and are still
//! sessions nowhere at the room's next ready read after, are said
//! once to each session that led one and to the lead of them all at
//! three or more, whether or not the room read not ready again in
//! between: one that goes on stopping would else never have its lost
//! said. A room the balance left out for a read or two is held as it
//! was, and counts as one that read not ready until it next reads
//! ready from facts new enough. A balance that names no room at all,
//! while rooms are held, is a read that failed and not every room
//! gone at once: all is held as it was, and no room is counted out.
//! Held so for ever, the signal would say nothing of any room with no
//! one told: the read is counted as one of the balance unread, the
//! keeper is asked at the third running as of any record, and after a
//! day of them it is asked a last time, in words that say so. The
//! read after that question has gone lets go what is held, rooms
//! deleted together being rooms no more: let go unasked, the signal
//! would fall silent on every room with only stderr told.
//!
//! Sessions gone from a room that never read not ready are sessions
//! that ended, however many went together: a lead ends its workers
//! three at a time, and the node says nothing of a room that started
//! again inside one gap between reads to tell the two apart. That one
//! case is left unsaid, where saying it told leads to start again
//! work they had ended.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Machine, READS_RUNNING, TOO_OLD, each_of, lasted, rooms_of};
use crate::card::quoted;
use crate::fan_out::{COSTS_THE_LEAD_AT, Line, Look, State, tail};

/// The most of what a room's way in said of its being stopped that a
/// line says.
const STOPPED_AT_MOST: usize = 80;

/// At how many reads of a room missing from the balance what was held
/// of it is let go: one that starts again may be left out of a read
/// or two, and one deleted stays out. A read that finds it ready from
/// facts new enough ends the count. One that lists it any other way
/// keeps at most a single read of the count and forgets the rest: so
/// a room that was out and is then listed is let go at the second
/// read it is missing from after, and one never out at the third.
const ABSENT_AT_MOST: u32 = 3;

/// What the run's own line, and a question to the keeper, call the
/// balance where it tells nothing of the rooms held.
pub const BALANCE: &str = "the rooms' balance";

/// At how many reads running of a balance that names no room the
/// keeper is asked a last time, what is held of every room being let
/// go at the read after that question has gone: a day of reads ten
/// minutes apart. The keeper has been asked six times by then, and
/// rooms deleted together would else be held, and asked of, for ever.
const UNNAMED_FOR: u32 = 144;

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
    /// How many reads it read not ready before those were lost.
    #[serde(default)]
    down: u32,
    /// Each session its spell was said to, with those named to it.
    #[serde(default)]
    told: BTreeMap<String, Vec<String>>,
    /// How many reads the balance has left it out since it last read
    /// ready from facts new enough: a read that lists it some other
    /// way keeps one of them, so it still counts as having been out.
    #[serde(default)]
    absent: u32,
    /// Each session that sat there a ready read ago and is a session
    /// nowhere at the last: ended, unless the room reads not ready
    /// next, the node dropping a room's sessions before the room.
    #[serde(default)]
    left: BTreeMap<String, String>,
}

impl Sat {
    /// Every session held as having sat there at its last ready read
    /// or the one before, with who led each. Those lost at an earlier
    /// spell were gone by then, and are said as lost in their turn.
    fn all(&self) -> BTreeMap<String, String> {
        let held = [&self.sessions, &self.left];
        held.into_iter()
            .flatten()
            .map(|(name, hub)| (name.clone(), hub.clone()))
            .collect()
    }
}

/// What is due of the rooms not ready at this read ([`lines`]), with
/// why its balance told nothing of the rooms held, where it named
/// none, left in the state for the records' reads to count with the
/// records unread. It is read before those records are: they count
/// on from what the state holds of the read before.
pub fn due(look: &Look, machines: &[Machine], state: &mut State, show: bool) -> Vec<Line> {
    let due = lines(look, machines, &mut state.away, show);
    state.unnamed = unnamed(look, machines, state);
    due
}

/// `count` rooms, as a sentence counts them.
fn rooms_held(count: usize) -> String {
    if count == 1 {
        "1 room".to_owned()
    } else {
        format!("{count} rooms")
    }
}

/// Why this read's balance told nothing of the rooms held, or nothing
/// where it told of them or none is held: it names no room, which a
/// balance that failed to read them and every room deleted at once
/// both look like. [`lines`] holds all as it was at such a read, so
/// the read is counted as one of the balance unread, on from the
/// count the state holds, and the keeper is asked of it as of any
/// record unread. From the [`UNNAMED_FOR`]th running the keeper is
/// asked at each read, whatever count it was last asked at, in words
/// that say it is the last: a question that didn't go puts back the
/// count it was asked at before, so it is asked until it goes. The
/// read after it has gone lets go what is held, and says so on the
/// run's own line: the next then holds nothing, and counts nothing.
fn unnamed(look: &Look, machines: &[Machine], state: &mut State) -> Option<String> {
    if state.away.is_empty() || !rooms_of(look, machines).is_empty() {
        return None;
    }
    let held = rooms_held(state.away.len());
    let before = state.blind.get(BALANCE).copied().unwrap_or(0);
    let running = before.saturating_add(1);
    if running < UNNAMED_FOR {
        return Some(format!(
            "it named no room, with {held} held from the reads before; after {UNNAMED_FOR} \
             such reads running the keeper is asked a last time, and what is held is then \
             let go"
        ));
    }
    let asked_at = state.asked.get(BALANCE).copied().unwrap_or(0);
    if asked_at >= UNNAMED_FOR {
        state.away.clear();
        return Some(format!(
            "it named no room for {running} reads running, so what was held of {held} is let go"
        ));
    }
    state.asked.remove(BALANCE);
    Some(format!(
        "it named no room for {running} reads running, so what is held of {held} is let go at \
         the next read that names none, and this is asked no more"
    ))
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
    let rooms = rooms_of(look, machines);
    // No room named while rooms are held is a balance that failed to
    // read them, not every room gone between two reads: counting it
    // would say as lost the sessions their leads ended meanwhile. The
    // read itself is counted, as the balance unread (`unnamed`).
    if rooms.is_empty() && !sat.is_empty() {
        return due;
    }
    for machine in rooms {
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
        spell.told = heard_by(look, &there)
            .into_iter()
            .map(|(hears, names)| {
                let names = names.into_iter().map(str::to_owned).collect();
                (hears.to_owned(), names)
            })
            .collect();
        due.extend(said(look, machine, spell, &there));
    }
    // A machine gone from the balance takes what was held of it, once
    // it has been gone ABSENT_AT_MOST reads. A room read ready just
    // now is held anew, out for no read; one listed not ready, or
    // ready from facts too old, was still out before.
    sat.retain(|name, held| {
        if machines.iter().any(|machine| &machine.name == name) {
            held.absent = held.absent.min(1);
            return true;
        }
        held.absent = held.absent.saturating_add(1);
        held.absent < ABSENT_AT_MOST
    });
    due
}

/// A room read ready: who sits there now, held anew, with those that
/// sat there before and are sessions nowhere now, and what is due of
/// them. They are held as lost only after a read not ready, or one
/// the balance left the room out of: gone from a room that read ready
/// throughout, they are sessions ending as they do, held one read as
/// having left. Those held as lost at a ready read before, and still
/// nowhere at this one, are said once and let go, since a room that
/// starts again brings most of its sessions back within minutes; those
/// lost at this one wait for the next. A `show` speaks of both at
/// once, keeping nothing to count a second by. A room whose spell was
/// said is said as ready again, here.
fn ready_again(look: &Look, machine: &Machine, before: &Sat, show: bool) -> (Sat, Vec<Line>) {
    let gone = |held: &BTreeMap<String, String>| -> BTreeMap<String, String> {
        held.iter()
            .filter(|(name, _)| !look.cells.iter().any(|cell| cell.name == **name))
            .map(|(name, hub)| (name.clone(), hub.clone()))
            .collect()
    };
    let mut carried = gone(&before.lost);
    let went = gone(&before.sessions);
    let was_down = before.reads > 0 || before.absent > 0;
    let mut held = Sat {
        ready_at: Value::from(look.now),
        sessions: seated(look, &machine.name),
        ..Sat::default()
    };
    let mut fresh = BTreeMap::new();
    if was_down {
        fresh.extend(gone(&before.left));
        fresh.extend(went);
    } else {
        held.left = went;
    }
    let mut due = Vec::new();
    if before.said {
        due.extend(back_said(look, machine, before));
    }
    let mut down = before.down;
    if show && !fresh.is_empty() {
        carried.append(&mut fresh);
        down = before.reads;
    }
    if !carried.is_empty() {
        due.extend(lost_said(look, machine, &carried, down));
    }
    held.lost = fresh;
    held.down = before.reads;
    (held, due)
}

/// The lines a room whose spell was said is said by once it reads
/// ready again: to each session its spell was said to that is a
/// session still, of those named to it then, and to the lead of them
/// all where they were three or more, whichever of their leads ended
/// since: it was told to seat nothing more there too. A spell said
/// before who was told was kept is said back as it would be said now.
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
    let lead = look.who.lead.as_str();
    let runs = |name: &str| name == lead || look.cells.iter().any(|cell| cell.name == name);
    let heard: BTreeMap<&str, Vec<&str>> = if before.told.is_empty() {
        hearing(look, &sat_there)
    } else {
        before
            .told
            .iter()
            .map(|(hears, names)| {
                let names = names.iter().map(String::as_str).collect();
                (hears.as_str(), names)
            })
            .collect()
    };
    let (ones, top) = to_leads(
        look,
        &heard,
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
    // One the spell was said to that ended since is told nothing.
    let mut due: Vec<Line> = ones
        .into_iter()
        .filter(|line| runs(line.to.as_str()))
        .collect();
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
        0 => "is in the node's balance again after being left out of it".to_owned(),
        1 => "reads ready again after one read not ready".to_owned(),
        more => format!("reads ready again after {more} reads not ready"),
    };
    let what = format!("{} ({short}) {how}", machine.name);
    let cure = "The node doesn't tell one that ended from one lost when its room stopped. \
                Cheapest cure: unless you ended it yourself, take what each was doing as \
                unfinished, and start again whichever you still need. Said once.";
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
