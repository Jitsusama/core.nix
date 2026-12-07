//! `cadence fan-out`, run by a timer each ten minutes: tells a lead when
//! something outside its sessions slows the sessions fanned out under
//! it. On 7 December Joel asked for "something to let them know if their
//! fan outs start to slow them down at any point due to conflicts with
//! external resources, merge queues" or anything else, of the sessions
//! one lead had fanned out over forty cloud rooms.
//!
//! It reads records and asks no session anything: those sessions are
//! busy, and a question to each would itself slow them. Each record is
//! read apart, so one unread says so on stderr and leaves the rest
//! standing, and one unread three reads running is asked of cadence's
//! keeper, and again each time that many have doubled, in one question
//! for all a read then asks of (keeper.rs):
//!
//! - how each room carries its work and where each session sits, from
//!   the node (rooms.rs, led.rs), and a room gone not ready with
//!   sessions on it (rooms/away.rs);
//! - the seats asked for and not yet seated, from the record the rooms'
//!   owner's queue keeps (seats.rs);
//! - the questions put to a session outside the lead's own and left
//!   unanswered, from the node (waits.rs);
//! - three records kept on rooms and copied here by the rooms' owner:
//!   the bookings of shared machines, the heads handed to a reader, and
//!   the changes that share files (copies.rs);
//! - the merge requests of the lead's changes, from a table a reader
//!   on this machine lays (merges.rs);
//! - the runs asked of a run road, from the table its placer keeps on
//!   this machine (runs.rs).
//!
//! A line goes to the session that leads the one slowed, and to the
//! lead of them all only where one thing costs three or more: that
//! lead's own word, since below three a hub cures it sooner than the
//! lead reads of it. Each is said once for its spell, kept in
//! `fan-out-signal.json` in cadence's folder. Nothing is said while
//! nothing slows them. A read of the node failing three reads running is
//! asked of cadence's keeper, and again each time that many have
//! doubled, so its silence isn't read as all being well. A read that
//! names no session at all is such a failure:
//! taken as good, it would let go of every spell said.
//!
//! A line is told only to the lead or a session under it, to the
//! rooms' owner, to a record's keeper as the settings name one, or to
//! cadence's keeper of a read of the signal's own that fails: the
//! copied records are written on rooms by whoever keeps them, and a
//! name in one is no reason to tell it. The merge requests' table
//! names no session, so each goes by the hub the heads' record names
//! for its change. Where every line of a read
//! goes unsent, what was said stays as it was before that read, so
//! each is due again at the next: the mesh's folder mostly takes all
//! or none. Where it takes some, each line unsent is kept and tried
//! again at every read until it goes, since the read kept it as said
//! and no later one would find it due; unsent at three more reads it
//! is given up, as its words say what cost a session then (owed.rs).
//! A question to the keeper is never kept so: unsent, what it asked
//! of is asked of anew at the next read, with the counts of then.
//!
//! A line's words hold what records say, and some are written on
//! rooms by whoever keeps them: each line is cleaned of control
//! characters and of marks that break a line, turn text round or draw
//! as nothing, so none reaches the session that reads it.
//!
//! `cadence fan-out --show` says what it would send now, a line owed
//! from an earlier read among them, sends nothing and keeps nothing.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use terminal_kit::Failure;

use crate::hour::measures::ruled::clean;
use crate::mesh::Mesh;
use crate::whole::{read_kept, write_whole};
use crate::{KEEPER, command, failed, folders, message, now_ms, wrongly};

mod copies;
mod keeper;
mod led;
mod merges;
mod owed;
mod rooms;
mod runs;
mod seats;
#[cfg(test)]
mod tests;
mod waits;

use keeper::{Blind, asked_of, failing, last_asked_at, last_words};
use led::Session;
use owed::{Owed, sends};
use rooms::away;

/// How many of its sessions, seats, heads or changes one thing costs
/// before the lead of them all hears of it, by that lead's own word.
const COSTS_THE_LEAD_AT: usize = 3;
/// How long a seat asked for, or an answer waited on, costs its asker
/// nothing worth a line: one look of this signal, in seconds.
const WAITED: i64 = 600;
/// How long a spell said to the lead is held by rows unread alone, in
/// seconds, from the first read that left it to them.
const UNPROVEN: i64 = 86_400;
/// The state's file in cadence's folder, named as the first cut kept
/// it, so what that one said isn't said again by this.
const KEPT: &str = "fan-out-signal.json";

/// A line due: whom it goes to, its words, and whether it asks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    pub to: String,
    pub text: String,
    /// Whether it goes as a question, which starts the turn of a
    /// session doing nothing, and not as word one reads with its next
    /// turn: only what the signal says of its own reads asks, since a
    /// keeper told so with nothing else to do would never read it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asks: bool,
}

impl Line {
    /// A line to `address`. Its words hold what records say, written
    /// by whoever keeps each, some on rooms: no control character
    /// reaches the session that reads it, nor any mark that breaks a
    /// line, turns text round or draws as nothing ([`clean`]).
    fn new(address: &str, text: String) -> Self {
        let cleaned = clean(&text);
        Self {
            to: address.to_owned(),
            // Most lines hold nothing to clean, and go as they came.
            text: if cleaned == text { text } else { cleaned },
            asks: false,
        }
    }

    /// A line to `address` that asks, cleaned as every line is.
    fn asking(address: &str, text: String) -> Self {
        Self {
            asks: true,
            ..Self::new(address, text)
        }
    }
}

/// Whom the signal tells, as its flags name them.
#[derive(Debug, Clone, Default)]
pub struct Who {
    /// The session that leads every session the signal reads of.
    pub lead: String,
    /// The session that keeps the rooms and the queue of seats.
    pub rooms_owner: String,
    /// Who keeps each record, by the record's name: `bookings`,
    /// `heads` or `shares`, copied from a room, `merges` or `runs`.
    pub keepers: BTreeMap<String, String>,
    /// The machines that are no room, which the signal passes over.
    pub no_room: Vec<String>,
}

impl Who {
    /// A record's keeper as a line names it: `what`, with its address
    /// where one was given.
    fn keeper(&self, record: &str, what: &str) -> String {
        self.keepers
            .get(record)
            .map_or_else(|| what.to_owned(), |address| format!("{what} ({address})"))
    }
}

/// What one read holds for every part: whom to tell, each session, the
/// session that leads each one under the lead, and the moment.
pub struct Look<'a> {
    pub who: &'a Who,
    pub cells: &'a [Session],
    pub leads: &'a BTreeMap<String, String>,
    pub now: i64,
}

impl Look<'_> {
    /// Whether `address` is the lead or a session under it: the only
    /// sessions a name in a record has told.
    fn under(&self, address: &str) -> bool {
        address == self.who.lead || self.leads.contains_key(address)
    }
}

/// What was said and not yet let go, so each spell is said once. Its
/// stamps are kept as they were written, the first cut's being
/// fractions of a second.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    failed: u32,
    /// At how many reads of the node failed running the keeper was
    /// last asked of them, in a question that went: one the mesh's
    /// folder wouldn't take leaves this behind, and the next read that
    /// fails asks with the count as it then stands.
    #[serde(default)]
    node_asked: u32,
    #[serde(default)]
    machines: BTreeMap<String, rooms::Spell>,
    /// Who sat on each room when it last read ready, and its spell of
    /// reading not ready since.
    #[serde(default)]
    away: BTreeMap<String, away::Sat>,
    #[serde(default)]
    asks: BTreeMap<String, Value>,
    #[serde(default)]
    many_asks: bool,
    #[serde(default)]
    runner_behind: bool,
    #[serde(default)]
    questions: BTreeMap<String, Value>,
    #[serde(default)]
    waited_on: BTreeMap<String, Value>,
    #[serde(default)]
    bookings: BTreeMap<String, Value>,
    #[serde(default)]
    many_bookings: bool,
    #[serde(default)]
    heads: BTreeMap<String, Value>,
    #[serde(default)]
    readers: BTreeMap<String, Value>,
    #[serde(default)]
    shares: BTreeMap<String, Value>,
    #[serde(default)]
    merges: BTreeMap<String, Value>,
    /// Each row naming no change, by the parts of it that stay, with
    /// when it was first and last found: it holds every request said.
    #[serde(default)]
    merges_unnamed: BTreeMap<String, Value>,
    /// When the queue's own slowness was said, while its spell lasts.
    #[serde(default)]
    queue_stood: Option<Value>,
    /// Since when rows unread alone have held the queue's spell.
    #[serde(default)]
    queue_unproven: Option<Value>,
    #[serde(default)]
    runs: BTreeMap<String, Value>,
    /// Each row naming no ask, by the parts of it that stay, with when
    /// it was first and last found: it holds every run said.
    #[serde(default)]
    runs_unnamed: BTreeMap<String, Value>,
    /// When three or more runs waiting at once were said, while they do.
    #[serde(default)]
    runs_waited: Option<Value>,
    /// Since when rows unread alone have held that spell.
    #[serde(default)]
    runs_unproven: Option<Value>,
    /// Each why said to the lead as refusing three sessions' runs, with
    /// when an ask was last found refused for it.
    #[serde(default)]
    runs_refused_for: BTreeMap<String, Value>,
    /// The lines of earlier reads that went unsent where another went,
    /// oldest first: each is tried again at every read until it goes,
    /// or until what it says is too old to send ([`owed::OWED_FOR`]).
    #[serde(default, deserialize_with = "owed::owed_lines")]
    unsent: Vec<Owed>,
    /// How many reads running each record beyond the node has gone
    /// unread, by what the run's own line calls it: one that reads,
    /// or isn't there, is no longer among them.
    #[serde(default)]
    blind: BTreeMap<String, u32>,
    /// At how many reads running the keeper was last asked of each
    /// record still unread, in a question that went.
    #[serde(default)]
    asked: BTreeMap<String, u32>,
    /// What this read's rows unread held or let go, for the run's own
    /// line: never kept, and taken from here once the records are read.
    #[serde(skip)]
    noted: Vec<String>,
}

impl State {
    /// The node answered: its count of reads failed ends, and with it
    /// what the keeper was asked of them, so a later outage is asked
    /// of anew and none that ended is.
    fn node_read(&mut self) {
        self.failed = 0;
        self.node_asked = 0;
    }
}

/// What `cadence fan-out` was asked.
#[derive(Debug, Default)]
struct Asked {
    who: Who,
    realm: Option<String>,
    seats: Option<PathBuf>,
    copies: Option<PathBuf>,
    merges: Option<PathBuf>,
    runs: Option<PathBuf>,
    show: bool,
}

/// Reads what `cadence fan-out` was asked.
fn asking(mut args: impl Iterator<Item = String>) -> Result<Asked, String> {
    let mut asked = Asked::default();
    while let Some(flag) = args.next() {
        if flag == "--show" {
            asked.show = true;
            continue;
        }
        let Some(value) = args.next() else {
            return Err(format!("{flag} has no value"));
        };
        match flag.as_str() {
            // Each kept trimmed, as a keeper's address is: a lead padded
            // with a space would else be taken and match no session, and
            // a machine or a realm so padded would match none either.
            "--lead" => value.trim().clone_into(&mut asked.who.lead),
            "--rooms-owner" => value.trim().clone_into(&mut asked.who.rooms_owner),
            "--no-room" | "--realm" if value.trim().is_empty() => {
                return Err(format!("{flag} names nothing"));
            }
            "--no-room" => asked.who.no_room.push(value.trim().to_owned()),
            "--realm" => asked.realm = Some(value.trim().to_owned()),
            "--seats" => asked.seats = Some(PathBuf::from(value)),
            "--copies" => asked.copies = Some(PathBuf::from(value)),
            "--merges" => asked.merges = Some(PathBuf::from(value)),
            "--runs" => asked.runs = Some(PathBuf::from(value)),
            "--keeper" => {
                // Kept trimmed, as it is checked: a record padded with a
                // space would else be taken and name no one.
                let named = value
                    .split_once('=')
                    .map(|(record, address)| (record.trim(), address.trim()))
                    .filter(|(record, address)| !record.is_empty() && !address.is_empty());
                let Some((record, address)) = named else {
                    return Err(format!("--keeper takes RECORD=ADDRESS, not {value}"));
                };
                asked
                    .who
                    .keepers
                    .insert(record.to_owned(), address.to_owned());
            }
            _ => return Err(format!("{flag} isn't a flag it takes")),
        }
    }
    if asked.who.lead.is_empty() || asked.who.rooms_owner.is_empty() {
        return Err("it needs both --lead and --rooms-owner".to_owned());
    }
    Ok(asked)
}

/// A record's time in seconds since the epoch, written as a number of
/// seconds or as a time of day in UTC, to its second or its minute;
/// nothing where it is neither.
fn seconds(at: &Value) -> Option<i64> {
    match at {
        Value::Number(number) => number.as_i64().or_else(|| {
            let fraction = number.as_f64()?;
            format!("{fraction:.0}").parse().ok()
        }),
        Value::String(text) => stamped(text),
        _ => None,
    }
}

/// What rows unread did to a spell said to the lead, for the run's
/// own line: a spell that stays said with fewer than three known to
/// cost, or one that ends with three still possible, would else read
/// as the signal's own fault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unproven {
    /// They hold it, under a day since they first did alone.
    Holds,
    /// They held it a day alone, so it ended.
    Outlasted,
}

impl Unproven {
    /// It, said of the spell `what` names.
    fn note(self, what: &str) -> String {
        let did = match self {
            Self::Holds => "is held by rows with a part unread",
            Self::Outlasted => "ended, rows with a part unread alone having held it a day",
        };
        format!("the spell of {what} said to the lead {did}")
    }
}

/// Ends a `spell` said to the lead while fewer than three are `known`
/// to cost, unless it is held: three could cost with the `may` whose
/// rows went unread, and rows unread have held it under [`UNPROVEN`]
/// since the first read that left it to them, kept in `unproven`. A
/// row that never reads would else hold it open for as long as the row
/// stays, and counting from when the spell began would end one over a
/// day old on a single read gone blind, to be said again at the next.
/// What rows unread did to a spell that was said is given back.
fn lapse(
    spell: &mut Option<Value>,
    unproven: &mut Option<Value>,
    (known, may): (usize, usize),
    now: i64,
) -> Option<Unproven> {
    let since = began(unproven.as_ref(), now);
    let could = spell.is_some() && known + may >= COSTS_THE_LEAD_AT;
    if could && elapsed(now, since) < UNPROVEN {
        *unproven = Some(Value::from(since));
        return Some(Unproven::Holds);
    }
    *spell = None;
    *unproven = None;
    could.then_some(Unproven::Outlasted)
}

/// When a hold by rows unread began, as `kept`: this read where none
/// is kept, where the kept one doesn't read, or where it is a time yet
/// to come, as a clock set back leaves one, which would else hold for
/// as long as the clock had been ahead and a day more.
fn began(kept: Option<&Value>, now: i64) -> i64 {
    kept.and_then(seconds).map_or(now, |since| since.min(now))
}

/// The seconds from a `kept` time to `now`. A kept time is whatever
/// the state's file holds: one too far off to count from is the
/// longest ago there is, which holds nothing.
fn elapsed(now: i64, kept: i64) -> i64 {
    now.saturating_sub(kept)
}

/// Whether rows that name nothing hold everything said of their table
/// at this read. Each is given as its `unnamed` words, the parts of it
/// that stay as they are, and holds under [`UNPROVEN`] since the first
/// read that found those words, kept in `found` with the last read
/// that did. Such a row may be any of what was said, but one that
/// never names anything would else keep every key for as long as it
/// stays in the table; and were the day the table's and not each
/// row's, one such row would use it up for every row that went
/// nameless after it. Words unfound for a day, or kept as no time that
/// reads, are forgotten before any is looked up, so a row that comes
/// and goes keeps the day it began with, one back after a day begins
/// anew, and what is kept is no more than a day's rows. Rows with the
/// same words share a day. With it comes how many rows' days ran out
/// at this read where none holds any longer, which is when what they
/// held may be said again. What they hold is bounded by [`holdable`].
fn holds_all(
    found: &mut BTreeMap<String, Value>,
    unnamed: impl Iterator<Item = String>,
    now: i64,
) -> (bool, usize) {
    found.retain(|_, kept| {
        let last = kept.get(1).and_then(seconds);
        last.is_some_and(|last| elapsed(now, last.min(now)) < UNPROVEN)
    });
    let (mut holds, mut ran_out) = (false, 0);
    for words in unnamed {
        let (first, last) = found.get(&words).map_or((now, now), |kept| met(kept, now));
        if elapsed(now, first) < UNPROVEN {
            holds = true;
        } else if elapsed(last, first) < UNPROVEN {
            ran_out += 1;
        }
        found.insert(words, Value::from(vec![first, now]));
    }
    (holds, if holds { 0 } else { ran_out })
}

/// How long after a key was said a row that names nothing may still
/// hold it, in seconds.
const HELD_AT_MOST: i64 = 7 * UNPROVEN;

/// Whether a key `said` when its kept time tells is one a row naming
/// nothing may hold at `now`: one said under a week ago. Each such row
/// holds a day of its own, so a table that gains a new one each day
/// would else hold every key ever said, for good. A key whose time
/// doesn't read is held by its own row alone.
fn holdable(said: &Value, now: i64) -> bool {
    seconds(said).is_some_and(|said| elapsed(now, said) < HELD_AT_MOST)
}

/// Makes a kept time yet to come this read's, as a clock set back
/// leaves one: it would else pass as fresh for as long as the clock
/// had been ahead, past the bound what it is kept for is held to
/// ([`began`]).
fn not_ahead(kept: &mut Value, now: i64) {
    if seconds(kept).is_some_and(|at| at > now) {
        *kept = Value::from(now);
    }
}

/// The run's own note of `rows` whose day of holding everything said
/// of the `table` ran out at this read, or nothing where none did.
fn let_go(rows: usize, table: &str) -> Option<String> {
    (rows > 0).then(|| {
        format!(
            "a day on, {rows} of the rows naming nothing let go of what was said of the {table}"
        )
    })
}

/// When words kept by [`holds_all`] were first and last found: this
/// read for either that doesn't read or is yet to come ([`began`]).
fn met(kept: &Value, now: i64) -> (i64, i64) {
    (began(kept.get(0), now), began(kept.get(1), now))
}

/// A count for a read's own line, as `, 2 <what>`, or nothing where
/// it is none.
fn counted(count: usize, what: &str) -> String {
    if count == 0 {
        String::new()
    } else {
        format!(", {count} {what}")
    }
}

/// The seconds of a time written as `2026-12-07T05:43:42Z`, or to its
/// minute as a table kept by hand has it.
fn stamped(text: &str) -> Option<i64> {
    let whole = text.parse::<Timestamp>().ok().or_else(|| {
        let minute = text.strip_suffix('Z')?;
        format!("{minute}:00Z").parse().ok()
    })?;
    Some(whole.as_second())
}

/// The last six characters of a room's name, which is how its owner
/// and the leads say one.
fn tail(name: &str) -> String {
    let count = name.chars().count();
    name.chars().skip(count.saturating_sub(6)).collect()
}

/// Runs `cadence fan-out`: one read, what is due sent and the state
/// kept, or with `--show` said and nothing kept.
pub fn run(args: impl Iterator<Item = String>) -> Result<(), Failure> {
    let asked = asking(args).map_err(|why| wrongly("fan-out", why))?;
    let (_, state_home, folder) = folders().map_err(failed)?;
    let kept_at = folder.join(KEPT);
    let mut state = kept(&kept_at, asked.show)?;
    let now = now_ms() / 1000;
    let mesh = Mesh {
        root: state_home.join("pi/agentic-harness.pi"),
    };
    let node = |words: &[&str]| {
        let realm = asked.realm.as_deref();
        let all: Vec<&str> = realm
            .map(|realm| vec!["--realm", realm])
            .unwrap_or_default()
            .into_iter()
            .chain(words.iter().copied())
            .collect();
        command("mycelium", &all).map_err(|err| err.to_string())
    };
    let read = node(&["balance", "-o", "json"])
        .and_then(|balance| rooms::machines(&balance))
        .and_then(|machines| node(&["cells", "--all", "--json"]).map(|cells| (machines, cells)));
    let (machines, cells) = match read {
        Ok((machines, cells)) => (machines, led::sessions(&cells)),
        Err(why) => return unread(&asked, &mut state, &kept_at, &mesh, &why),
    };
    if cells.is_empty() {
        let why = "the node named no session";
        return unread(&asked, &mut state, &kept_at, &mesh, why);
    }
    state.node_read();
    let before = state.clone();
    let leads = led::led(&cells, &asked.who.lead);
    let look = Look {
        who: &asked.who,
        cells: &cells,
        leads: &leads,
        now,
    };
    let mut due = rooms::lines(&look, &machines, &mut state.machines, asked.show);
    due.extend(away::lines(&look, &machines, &mut state.away, asked.show));
    let unanswered = node(&["unanswered", "-o", "json"]);
    let unanswered = unanswered.as_deref().map_err(String::as_str);
    let (more, read_as) = further(&asked, &look, &mut state, unanswered);
    due.extend(more);
    let rooms = machines
        .iter()
        .filter(|machine| !asked.who.no_room.contains(&machine.name))
        .count();
    eprintln!(
        "cadence fan-out: {rooms} rooms read, {} sessions under {}, {} rooms over or with no \
         room, {}; {} lines due",
        leads.len(),
        asked.who.lead,
        state.machines.len(),
        read_as.join("; "),
        due.len()
    );
    if asked.show {
        for owed in state.unsent.iter().filter(|owed| owed.fresh(now)) {
            let line = &owed.line;
            println!("to {}, unsent at an earlier read: {}", line.to, line.text);
        }
        for line in &due {
            println!("to {}: {}", line.to, line.text);
        }
        return Ok(());
    }
    keep(&kept_at, &sends(&mesh, before, state, &due, now))
}

/// What was said and not yet let go, as last kept. A file that reads
/// and isn't JSON of its shape is set aside beside itself, said on
/// stderr, and the signal starts anew: each standing spell is then
/// said once more, which costs less than a signal that fails at every
/// run and tells no one. With `show`, which keeps nothing, the file is
/// left where it is and read as nothing said.
///
/// # Errors
///
/// When the file is there and can't be read, which a later run may
/// read: it is kept as it is, and nothing is said twice for one fault
/// of the disk.
fn kept(kept_at: &Path, show: bool) -> Result<State, Failure> {
    let why = match read_kept(kept_at) {
        Ok(state) => return Ok(state),
        Err(err) if err.kind() == io::ErrorKind::InvalidData => err,
        Err(err) => return Err(failed(err)),
    };
    let moved = if show {
        "left where it is, as --show keeps nothing".to_owned()
    } else {
        let aside = kept_at.with_extension("json.unread");
        match fs::rename(kept_at, &aside) {
            Ok(()) => format!("set aside as {}", aside.display()),
            Err(err) => format!("and it couldn't be set aside: {err}"),
        }
    };
    eprintln!("cadence fan-out: what it had said went unread, {moved}; it starts anew: {why}");
    Ok(State::default())
}

/// What the reads of the records beyond the node gather: the lines
/// due, how each read went for the run's one line on stderr, how many
/// reads running each record had gone unread before this one, and the
/// records the keeper is asked of at this one.
struct Gathered {
    due: Vec<Line>,
    read_as: Vec<String>,
    was_blind: BTreeMap<String, u32>,
    blind: Vec<Blind>,
}

impl Gathered {
    /// A record, `what` as the run's own line calls it, that went
    /// unread at this read for `why`: said on that line, and counted
    /// on from the reads running it had gone unread before. Once it
    /// is past a count the keeper is asked at and wasn't yet asked of
    /// it at ([`last_asked_at`]), cadence's keeper is asked
    /// of it, in the read's one question ([`asked_of`]): the signal
    /// says nothing that record would have it say, and its silence
    /// would else read as all being well. A record that reads is
    /// counted no more, so a later spell of it unread is asked of
    /// anew. The count is of reads the node answered at: a run whose
    /// read of the node fails reaches no record, and neither adds to
    /// it nor ends it.
    fn went_unread(&mut self, state: &mut State, what: &str, why: &str) {
        self.read_as.push(format!("{what} went unread: {why}"));
        let before = self.was_blind.get(what).copied().unwrap_or(0);
        let running = before.saturating_add(1);
        state.blind.insert(what.to_owned(), running);
        if last_asked_at(running) > state.asked.get(what).copied().unwrap_or(0) {
            state.asked.insert(what.to_owned(), running);
            self.blind.push(Blind {
                what: what.to_owned(),
                running,
                last: last_words(why),
            });
        }
    }
}

/// What the records beyond the rooms give: the lines due, and how each
/// read went, for the run's one line on stderr. Each record unread at
/// this read is counted anew from what the state held of it before,
/// and what the keeper was asked of a record is let go once it reads.
/// A question to the keeper kept as owed by an earlier form of this
/// is let go: each record is asked of by its own count, at this read
/// where it is due.
fn further(
    asked: &Asked,
    look: &Look,
    state: &mut State,
    unanswered: Result<&str, &str>,
) -> (Vec<Line>, Vec<String>) {
    let mut got = Gathered {
        due: Vec::new(),
        read_as: Vec::new(),
        was_blind: std::mem::take(&mut state.blind),
        blind: Vec::new(),
    };
    match asked
        .seats
        .as_deref()
        .map(|path| seats::record(path, look.now))
    {
        None | Some(Ok(None)) => got.read_as.push("no seats' record".to_owned()),
        Some(Ok(Some(asks))) => {
            got.read_as.push(format!("{} seat asks read", asks.len()));
            got.due.extend(seats::lines(look, &asks, state));
        }
        Some(Err(why)) => got.went_unread(state, "the seats' record", &why),
    }
    match unanswered {
        Ok(text) => {
            let questions = waits::questions(text);
            let read = format!("{} unanswered questions read", questions.len());
            got.read_as.push(read);
            got.due.extend(waits::lines(look, &questions, state));
        }
        Err(why) => got.went_unread(state, "the unanswered", why),
    }
    let folder = asked.copies.as_deref();
    if let Some(folder) = folder {
        for copy in copies::ALL {
            match copies::copied(folder, copy.file, copy.first, look.now) {
                Ok(None) => got.read_as.push(format!("no copy of the {}", copy.what)),
                Ok(Some(rows)) => {
                    let read = format!("{} {} read", rows.len(), copy.what);
                    got.read_as.push(read);
                    got.due.extend((copy.lines)(look, &rows, state));
                }
                Err(why) => got.went_unread(state, &format!("the {}", copy.what), &why),
            }
        }
    }
    if let Some(path) = asked.merges.as_deref() {
        let hubs = folder.map_or_else(BTreeMap::new, |folder| copies::hubs(folder, look.now));
        match merges::record(path, look.now) {
            Ok(None) => got.read_as.push("no merge requests' table".to_owned()),
            Ok(Some(rows)) => {
                let unjudged = counted(merges::unjudged_of(&rows), "of them with a part unread");
                let read = format!("{} merge requests read{unjudged}", rows.len());
                got.read_as.push(read);
                got.due.extend(merges::lines(look, &rows, &hubs, state));
            }
            Err(why) => got.went_unread(state, "the merge requests", &why),
        }
    }
    if let Some(path) = asked.runs.as_deref() {
        match runs::record(path) {
            Ok(None) => got.read_as.push("no table of runs asked for".to_owned()),
            Ok(Some(rows)) => {
                let unjudged = counted(runs::unjudged_of(&rows), "of them with a part unread");
                let unknown = counted(runs::unknown_of(&rows), "in a state it doesn't know");
                let read = format!("{} runs asked for read{unjudged}{unknown}", rows.len());
                got.read_as.push(read);
                got.due.extend(runs::lines(look, &rows, state));
            }
            Err(why) => got.went_unread(state, "the runs asked for", &why),
        }
    }
    state.unsent.retain(|owed| !owed.line.asks);
    state.asked.retain(|what, _| state.blind.contains_key(what));
    got.due.extend(asked_of(&got.blind));
    got.read_as.append(&mut state.noted);
    (got.due, got.read_as)
}

/// A read of the node that failed: said on stderr, counted, and the
/// keeper asked ([`failing`]) once the count is past one it is asked
/// at and wasn't yet ([`last_asked_at`]). A question that doesn't go
/// leaves it unasked, and the next read that fails asks with the
/// count as it then stands: unasked till the next doubling, the
/// keeper would not hear of an outage whose third read found the
/// mesh's folder shut until its sixth, and with that failure left
/// uncounted every later question would say an outage shorter than
/// it was.
fn unread(
    asked: &Asked,
    state: &mut State,
    kept_at: &Path,
    mesh: &Mesh,
    why: &str,
) -> Result<(), Failure> {
    eprintln!("cadence fan-out: this read failed: {why}");
    if asked.show {
        return Err(failed(why));
    }
    state.failed = state.failed.saturating_add(1);
    if last_asked_at(state.failed) > state.node_asked {
        let question = message(KEEPER, "question", failing(state.failed, why));
        match mesh.send(&question) {
            Ok(()) => state.node_asked = state.failed,
            Err(unsent) => {
                eprintln!("cadence fan-out: its keeper wasn't asked, and is at the next: {unsent}");
            }
        }
    }
    keep(kept_at, state)?;
    Err(failed(why))
}

/// Keeps the state whole.
fn keep(kept_at: &Path, state: &State) -> Result<(), Failure> {
    let text = serde_json::to_string(state).map_err(failed)?;
    write_whole(kept_at, &text).map_err(failed)
}
