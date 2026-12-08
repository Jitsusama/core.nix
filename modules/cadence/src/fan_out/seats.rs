//! Seats asked for and not seated ten minutes on, from the record the
//! rooms' owner's queue writes whole every few seconds: each ask with
//! who asked, when, and where it stands.
//!
//! An ask is said once while it waits, whichever waiting state it
//! passes through, and once more if it fails: only a failed one asks
//! anything of its asker. The rooms' owner hears the lot in one fielded
//! line, and the lead of them all while three or more wait.
//!
//! The queue seats for whoever asks, so an asker is told, and its ask
//! counted for the lead, only where it is the lead or a session under
//! it. An ask by anyone else, or by a session that runs no more, is
//! the rooms' owner's alone, whose line counts every one.
//!
//! On 7 December, the first night it ran, forty-five asks stood ten
//! minutes on and no room was short: the node lets one cell start so
//! many sessions an hour and the queue had reached that. So where the
//! record shows that many seated in the last hour, the cure said is
//! a second cell starting seats, and no word about rooms.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde_json::Value;

use super::{COSTS_THE_LEAD_AT, Line, Look, State, WAITED, seconds, tail};

/// A record written longer ago than this many seconds is unread: its
/// writer has stopped, and what it says of each ask is stale.
const TOO_OLD: i64 = 600;
/// The state of an ask whose quest the rooms' owner's runner has yet
/// to lay: no asker owes anything for it, by that owner's word.
const RUNNER_LAYS: &str = "waits-on-its-quest";
/// How long an ask may stand in that state, in seconds, before it is
/// a fault of the runner, said to its owner.
const RUNNER_BEHIND: i64 = 120;
/// The most sessions the node lets one cell start in an hour, as the
/// rooms' owner read it in the node's source on 7 December.
const CELL_AN_HOUR: usize = 32;
/// How many waiting asks the lead's line names before it says "and
/// more": the line is read by a session, not kept.
const NAMED_AT_MOST: usize = 12;

/// A seat asked for, as the record says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    id: String,
    /// The session that asked for it.
    by: Option<String>,
    asked_at: Option<i64>,
    state: String,
    room: Option<String>,
    seated_at: Option<i64>,
    /// Whether the record says it seated, by its state or a time.
    seated: bool,
}

/// The asks in the record at `path`, or nothing where no record is
/// there yet.
///
/// # Errors
///
/// When the record can't be read, isn't JSON, names no time it was
/// written, or names one more than [`TOO_OLD`] seconds before `now`
/// or after it: a record timed that far ahead would else read as
/// fresh for as long as its writer had stopped.
pub fn record(path: &Path, now: i64) -> Result<Option<Vec<Ask>>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.to_string()),
    };
    let read: Value = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    let Some(written) = timed(&read["at"]) else {
        return Err("it names no time it was written".to_owned());
    };
    if now - written > TOO_OLD {
        return Err(format!("it is {} min old", (now - written) / 60));
    }
    if written - now > TOO_OLD {
        let ahead = (written - now) / 60;
        return Err(format!("it says it was written {ahead} min from now"));
    }
    Ok(Some(asks(&read)))
}

/// A time the record gives, in seconds: nothing where it gives none,
/// or one at or before the epoch's start. No seat was asked for then,
/// and an age taken from a time that far off is past counting.
fn timed(at: &Value) -> Option<i64> {
    seconds(at).filter(|seconds| *seconds > 0)
}

/// The asks a record names; one with no id is passed over.
pub fn asks(record: &Value) -> Vec<Ask> {
    let listed = record["asks"].as_array().map_or(&[][..], Vec::as_slice);
    listed
        .iter()
        .filter_map(|ask| {
            let state = ask["state"].as_str().unwrap_or("in no state said");
            Some(Ask {
                id: ask["id"].as_str()?.to_owned(),
                by: ask["by"].as_str().map(str::to_owned),
                asked_at: timed(&ask["asked_at"]),
                state: state.to_owned(),
                room: ask["room"].as_str().map(str::to_owned),
                seated_at: timed(&ask["seated_at"]),
                seated: state == "seated" || !ask["seated_at"].is_null(),
            })
        })
        .collect()
}

impl Ask {
    /// How long ago it was asked, in seconds, where the record says
    /// when; one that seated has no age that matters.
    fn waited(&self, now: i64) -> Option<i64> {
        self.asked_at
            .filter(|_| !self.seated)
            .map(|asked| now - asked)
    }

    /// What it is kept by once said: its id while it waits, and its
    /// id marked failed once it fails, so that is said once more.
    fn key(&self) -> String {
        if self.state == "failed" {
            format!("{}:failed", self.id)
        } else {
            self.id.clone()
        }
    }

    /// Whether it was asked by the lead or a session under it.
    fn under(&self, look: &Look) -> bool {
        self.by.as_deref().is_some_and(|by| look.under(by))
    }

    /// The ask as a line names it: its id, state, room and minutes.
    fn named(&self, now: i64) -> String {
        let room = self
            .room
            .as_deref()
            .map(|room| format!(" for {}", tail(room)))
            .unwrap_or_default();
        let minutes = self.waited(now).unwrap_or(0) / 60;
        format!("{} {}{room} {minutes} min", self.id, self.state)
    }
}

/// The cure a line names: another cell starting seats where the pace
/// of starts bounds them, else that the rooms' owner has them.
fn cure(look: &Look, asks: &[Ask]) -> (usize, String) {
    let hour_ago = look.now - 3600;
    let seated = asks
        .iter()
        .filter(|ask| ask.seated_at.is_some_and(|at| at > hour_ago))
        .count();
    let words = if seated >= CELL_AN_HOUR {
        format!(
            "the record shows {seated} seated in the last hour, and the node lets one cell start \
             {CELL_AN_HOUR} an hour, so the pace of starts bounds these and no room does: a \
             second cell starting seats from the queue"
        )
    } else {
        format!(
            "one that waits on a room or on its quest is the rooms' owner's, told by this same \
             signal; one that failed is asked again once {}'s record says why",
            look.who.rooms_owner
        )
    };
    (seated, words)
}

/// What is due of the seats this read, and `state` moved on.
pub fn lines(look: &Look, asks: &[Ask], state: &mut State) -> Vec<Line> {
    let waiting: Vec<&Ask> = asks
        .iter()
        .filter(|ask| ask.waited(look.now).is_some_and(|age| age >= WAITED))
        .collect();
    state
        .asks
        .retain(|key, _| waiting.iter().any(|ask| &ask.key() == key));
    let fresh: Vec<&Ask> = waiting
        .iter()
        .copied()
        .filter(|ask| !state.asks.contains_key(&ask.key()))
        .collect();
    for ask in &fresh {
        state.asks.insert(ask.key(), Value::from(look.now));
    }
    let (seated, cure) = cure(look, asks);
    let mut due = behind(look, asks, state);
    let mut by_asker: BTreeMap<&str, Vec<&Ask>> = BTreeMap::new();
    for ask in fresh.iter().copied().filter(|ask| ask.under(look)) {
        let Some(by) = ask.by.as_deref() else {
            continue;
        };
        by_asker.entry(by).or_default().push(ask);
    }
    for (asker, theirs) in &by_asker {
        let each: Vec<String> = theirs.iter().map(|ask| ask.named(look.now)).collect();
        due.push(Line::new(
            asker,
            format!(
                "Cadence signal: {} of the seats you asked for aren't seated ten minutes on: {}. \
                 Cheapest cure: {cure}. Said once for each.",
                theirs.len(),
                each.join("; ")
            ),
        ));
    }
    if !fresh.is_empty() {
        due.push(owner_line(look, &waiting, &fresh, seated));
    }
    let under: Vec<&Ask> = waiting
        .iter()
        .copied()
        .filter(|ask| ask.under(look))
        .collect();
    let many = under.len() >= COSTS_THE_LEAD_AT;
    if many && !state.many_asks {
        let each: Vec<String> = under
            .iter()
            .take(NAMED_AT_MOST)
            .map(|ask| ask.named(look.now))
            .collect();
        let more = if under.len() > NAMED_AT_MOST {
            " and more"
        } else {
            ""
        };
        due.push(Line::new(
            &look.who.lead,
            format!(
                "Cadence signal: {} seats asked for under you aren't seated ten minutes on: \
                 {}{more}. Cheapest cure: {cure}. Said once while three or more wait.",
                under.len(),
                each.join("; ")
            ),
        ));
    }
    state.many_asks = many;
    due
}

/// The rooms' owner's one line of the asks waiting, in fields its own
/// program reads: how many, the oldest, how many in each state, how
/// many seated in the last hour, and which are new this read.
fn owner_line(look: &Look, waiting: &[&Ask], fresh: &[&Ask], seated: usize) -> Line {
    let mut states: BTreeMap<&str, usize> = BTreeMap::new();
    for ask in waiting {
        *states.entry(ask.state.as_str()).or_default() += 1;
    }
    let by_state: Vec<String> = states
        .iter()
        .map(|(state, count)| format!("{state}:{count}"))
        .collect();
    let oldest = waiting
        .iter()
        .filter_map(|ask| ask.waited(look.now))
        .max()
        .unwrap_or(0)
        / 60;
    let new: Vec<&str> = fresh.iter().map(|ask| ask.id.as_str()).collect();
    Line::new(
        &look.who.rooms_owner,
        format!(
            "Cadence signal for the rooms' owner: seat-asks-waiting={} oldest-minutes={oldest} \
             by-state={} seated-last-hour={seated} new-this-read={}. Each asker is told its own, \
             once.",
            waiting.len(),
            by_state.join("+"),
            new.join("+")
        ),
    )
}

/// The rooms' owner's line of its runner behind: asks whose quest it
/// has yet to lay [`RUNNER_BEHIND`] seconds on, said once while any
/// stands so.
fn behind(look: &Look, asks: &[Ask], state: &mut State) -> Vec<Line> {
    let late: Vec<(&Ask, i64)> = asks
        .iter()
        .filter(|ask| ask.state == RUNNER_LAYS)
        .filter_map(|ask| Some((ask, ask.waited(look.now)?)))
        .filter(|(_, age)| *age >= RUNNER_BEHIND)
        .collect();
    let was = std::mem::replace(&mut state.runner_behind, !late.is_empty());
    if late.is_empty() || was {
        return Vec::new();
    }
    let oldest = late.iter().map(|(_, age)| *age).max().unwrap_or(0);
    let ids: Vec<&str> = late
        .iter()
        .take(40)
        .map(|(ask, _)| ask.id.as_str())
        .collect();
    vec![Line::new(
        &look.who.rooms_owner,
        format!(
            "Cadence signal for the rooms' owner: runner-behind={} oldest-seconds={oldest} \
             state={RUNNER_LAYS} asks={}. Said once while any stands so.",
            late.len(),
            ids.join("+")
        ),
    )]
}
