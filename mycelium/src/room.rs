//! The room a machine has for more work, as its own queue says it. The
//! harness's machine queue starts every build and VM test by the memory
//! free and the pressure on the machine, and publishes what it starts
//! by. A node passes that on rather than judging room itself, so work is
//! placed on a machine by the measure that machine admits it by, and the
//! share its person's slices keep is never ours to set. A session, mostly
//! memory and a little processor, is judged by the memory free and the
//! pressure; what the queue would start now says only whether a build
//! or VM test sent there would start at once. A machine with no queue's
//! record at all, so on which no harness runs, as a room made in the
//! cloud, says the room its kernel feels instead, [`felt`]; one whose
//! record went stale, or whose kernel can't say it, as a Mac's, has no
//! room known.
//!
//! Long because a queue's room and a room felt are one reading, and their
//! tests share its fixtures.
//!
//! A record another account keeps, which a node is told of, as a room's
//! worker keeps the queue there, is a session's word and not the node's
//! own: from it only what the queue would start now, the heavy runs
//! it has in hand, the one run it lent the room whole to and what a
//! session started there would lack are
//! passed on, beside the room its kernel feels. Its
//! memory free, its pressure and the limits it says it is past are never
//! read, and nothing that places a session or eases a machine reads the
//! runs in hand (a run's need of cores reads them; no start does), so a
//! file a session can write draws no work to a machine. Of what a
//! node eases its machine by it changes one thing: a room it says is
//! lent whole ([`Room::lent`]) takes no eased session for as long
//! as the record goes on saying so, an end over a day ahead being
//! read as no lending at all, as the look of the node easing itself
//! reads it; no start and no asked carry reads that.
//!
//! What a room lacks ([`Room::lacks`]) is the one part of such a record
//! a start is placed by, and it only keeps sessions off the machine the
//! record is written on: a room that says it lacks a thing takes no
//! new session, started, carried or eased there, until it says
//! otherwise, and no record draws work to a machine or keeps it off
//! another. A run is kept off by none of it. The worker's account
//! alone can see whether its tokens are there, so nobody else could
//! say it, and a session that says it falsely costs its own room the
//! starts it would have taken, as a count of runs in hand too high
//! does. One step on, a start refused everywhere it could go is what
//! has a stopped machine started or one made where the start may
//! cost, as any refusal is: rooms that say they lack a thing, truly or
//! not, can so cause a machine to be made for a start that names them.
//!
//! The runs in hand ([`InHand`]) are the harness's own count of what the
//! machine carries and is asked to, said as written for whatever sends a
//! heavy run to the machine with cores free. That sender is turned away
//! or taken by the machine's own queue either way: a count too low costs
//! it a try, and one too high sends it elsewhere for as long as the
//! record says so, which is what the record's writer can do to the
//! machine it writes on and to no other.
//!
//! Only the record's `v`, `at`, `heartbeat`, `machine` and `room` are
//! read, which the harness keeps as a contract: a change to any of them
//! changes `v`, and a field added to them doesn't.
//!
//! Whether the machine is under pressure, for placing work there, is the
//! queue's own verdict, the limits it is past by name, never the queue's
//! numbers judged again here, which would drift from the queue's own
//! rules. Placement's
//! saturation is a different question, asked of sessions rather than of
//! the queue's builds: whether so much waits on the processors that a
//! session started there is slow, which no queue rule answers. The
//! machine's own node judges it across its measures and says it in its
//! room as `saturated`, which a queue's record never carries.
//!
//! A node easing its own machine asks a different question again: not
//! whether work would start there, but whether to carry a session off.
//! A queue's record is a file any session can write, so that verdict
//! comes only from the kernel's own readings, [`felt`], judged by
//! [`crate::balance`]'s copy of the queue's lines. Should the queue's
//! lines move, its copy moves with them by hand. Memory pressure past
//! its line counts only on a machine short of memory, since the kernel's
//! machine-wide pressure counts a lane stalled at its own memory cap
//! too, with most of the machine's memory free.
//!
//! [`Room`] and [`Limit`] say a queue's room; a room felt says the same
//! fields, judged by the node.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path};

use serde::{Deserialize, Serialize};

/// The room a machine has, as its queue last said it, or as its node
/// felt it ([`felt`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Room {
    /// When its queue said it, as an RFC 3339 time.
    pub said_at: String,
    /// The memory free for more work, in bytes: what the kernel says is
    /// available.
    pub memory_available: u64,
    /// How hard the machine works for what it has.
    pub pressure: Pressure,
    /// How many more of each kind of work its queue would start now.
    pub takes: Takes,
    /// The queue's limits the machine is at or past now, none when it is
    /// under none, or unknown from a queue too old to say. A limit this
    /// build doesn't know is left out of what is read
    /// ([`limits_known_here`]).
    #[serde(default, deserialize_with = "limits_known_here")]
    pub over: Option<Vec<Limit>>,
    /// Whether the machine's own node judges its processors saturated,
    /// over time rather than by this pressure alone (placement's
    /// `Saturation`): unknown from a queue's record as read, or from a
    /// node too old to judge, when placement judges the pressure itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saturated: Option<bool>,
    /// The share of the last minute in which some work waited on a
    /// processor, machine-wide, in percent, as the machine's own kernel
    /// says it ([`cpu_minute`]): steadier than the ten seconds of
    /// [`Pressure::cpu`], for a ceiling a burst shouldn't cross. Unknown
    /// from a queue's record as read, from a kernel that says none, as a
    /// Mac's, or from a node too old to say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_minute: Option<f64>,
    /// The share of the last minute in which all work at once waited on
    /// memory, machine-wide, in percent, as the machine's own kernel says
    /// it ([`memory_full_minute`]): the stall in which nothing on the
    /// machine moves. Unknown as [`Room::cpu_minute`] is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_full_minute: Option<f64>,
    /// The share of the last minute in which all work at once waited on
    /// its disks, in percent: machine-wide, as the machine's own kernel
    /// says it ([`io_full_minute`]), or, where its ceiling has a disk part,
    /// the worst of the control groups it names ([`io_full_minutes_of`]),
    /// and of the machine too where one of them says none. Unknown as
    /// [`Room::cpu_minute`] is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_full_minute: Option<f64>,
    /// The heavy runs its queue has in hand, as its harness's record
    /// says them: unknown from a harness too old to say them, from a
    /// machine with no queue's record read, or from a node too old to
    /// pass them on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_hand: Option<InHand>,
    /// Who holds the room whole and until when, where its queue lent it
    /// to one run that must be alone, as its harness's record says it:
    /// left out of a room nobody borrowed, and unknown as
    /// [`Room::in_hand`] is. Such a queue turns every other run away
    /// until then and says every core as held, so a run that names
    /// cores is placed elsewhere by those; this says whom to ask.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lent_heard"
    )]
    pub lent: Option<Lent>,
    /// How old, in seconds, the newest commit of the main line is that
    /// the room's store of sources holds, as its harness's record says
    /// it: a tree cut from a store long behind waits on all that came
    /// since. Left out where the harness read none, and unknown as
    /// [`Room::in_hand`] is. Said as written and judged by nothing here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store_main_age: Option<u64>,
    /// What a session started there would lack in its first minute,
    /// by name, as its harness's record says it, such as a token its
    /// account doesn't hold: none of them where it says it lacks
    /// nothing, and unknown as [`Room::in_hand`] is. A machine whose
    /// room lacks anything takes no start, carry or eased session but
    /// what tolerates each, and every run still
    /// ([`crate::placement::LACKS`]).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lacks_heard"
    )]
    pub lacks: Option<Vec<String>>,
    /// Why the room says none of what a session started there would
    /// lack, where its node is told of a queue's record, or finds one,
    /// that doesn't say: it isn't there, as after a boot until its
    /// keeper first writes it, it can't be read as one, or nobody kept
    /// it within two minutes ([`lacks_unsaid`]). One line of
    /// [`LACKS_UNSAID_AT_MOST`] characters at most that opens `its
    /// queue's record`, which holds no age
    /// and no time, so the same fault says the same word at every
    /// look. Left out where the room says what it lacks, where its
    /// record is kept and leaves that out, as an older harness's does,
    /// and where its node is told of no record and finds none. A
    /// machine whose room says it would rather not take a start,
    /// carry or eased session, and takes one still where no other
    /// will ([`crate::placement::ROOM_UNSAID`]).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "lacks_unsaid_heard"
    )]
    pub lacks_unsaid: Option<String>,
}

/// Who holds a room whole, and until when: a run that must be alone
/// borrows the room through its queue, which lets no other run in
/// meanwhile. The queue's word, said for whoever would ask the room of
/// its borrower: nothing binds a run to it but the queue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lent {
    /// Who borrowed it, as they named themselves to the queue: letters,
    /// digits, `.`, `_` and `-`, forty at most.
    pub to: String,
    /// When the borrowing ends, as an RFC 3339 time.
    pub until: String,
}

impl Lent {
    /// The borrowing that `to` and `until` say and the second it ends
    /// at, where the name is plain letters, digits, `.`, `_` and `-`
    /// from a letter or digit on, [`BORROWER_AT_MOST`] at most, and
    /// the end is a time: none otherwise. The one place a borrowing is
    /// made, whether read from a queue's record or heard from another
    /// node, since its name is a session's word shown to people. The
    /// end is said as this node writes a time, whatever offset it was
    /// written by.
    fn formed(to: String, until: &str) -> Option<(Self, i64)> {
        let plain =
            |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '.' | '_' | '-');
        let named = to.len() <= BORROWER_AT_MOST
            && to.starts_with(|first: char| first.is_ascii_alphanumeric())
            && to.chars().all(plain);
        let ends = until.parse::<jiff::Timestamp>().ok()?;
        named.then(|| {
            let until = ends.to_string();
            (Self { to, until }, ends.as_second())
        })
    }
}

/// A room's `lent` as another node said it: none where what it names
/// isn't a borrowing's form, as [`Lent::formed`] holds it, so no node
/// passes on a name or an end that no queue's record could have said.
/// The end isn't held to this node's clock: the fact is as old as its
/// room's word, and only the node that reads the record judges it
/// standing.
fn lent_heard<'de, D>(heard: D) -> Result<Option<Lent>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    struct Heard {
        to: String,
        until: String,
    }
    let heard = Option::<Heard>::deserialize(heard)?;
    Ok(heard
        .and_then(|Heard { to, until }| Lent::formed(to, &until))
        .map(|(lent, _)| lent))
}

/// What a room said it lacks, as heard from another node: held to the
/// names a queue's record is read by ([`lacks_misformed`]), so no node
/// passes on a name no record could have said, and none of them where
/// any is not one. What is no list of texts, as a later build might
/// say it, is none said too, so it costs only itself and never the
/// room it is said of. The log is told of what was said and not read
/// ([`lacks_unread`]).
fn lacks_heard<'de, D>(heard: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let heard = serde_json::Value::deserialize(heard)?;
    if heard.is_null() {
        return Ok(None);
    }
    let how = match serde_json::from_value::<Vec<String>>(heard) {
        Ok(names) => match lacks_misformed(&names) {
            None => return Ok(Some(names)),
            Some(how) => how,
        },
        Err(_) => UNREAD_HEARD[0],
    };
    lacks_unread("heard from another node", how);
    Ok(None)
}

/// Tells the log that what a room lacks was `said` in a way, `how`,
/// that isn't read, so that none of it is said: unread, it lays no
/// taint, and the room takes sessions as one whose harness says none
/// of it, which a harness that wrote it would not know. The line says
/// the way alone ([`crate::facts::unread`]).
fn lacks_unread(said: &str, how: &str) {
    let reads = "so none is said and the room takes work as one that says none of it";
    crate::facts::unread("what a room lacks", &format!("was {said} as {how}"), reads);
}

/// The most characters of why a room says none of what a session
/// started there would lack ([`Room::lacks_unsaid`]): the longest the
/// node says of itself is ninety-one, and a fault of the system's own
/// words is cut here.
pub const LACKS_UNSAID_AT_MOST: usize = 160;

/// What every word of why a room says none of what it lacks opens
/// with ([`lacks_unsaid`]). A node hears no word that opens otherwise
/// ([`lacks_unsaid_heard`]), so a word that opens as no node's does
/// is never passed on; a word said by a later build must open so
/// too, or a node of this build reads the room without it. Known
/// wrong: past its opening a word is held to its length and its
/// letters alone, so one that opens so and says what no node would
/// is heard still.
const LACKS_UNSAID_OPENS: &str = "its queue's record ";

/// What a room says of a queue's record nobody kept within
/// [`UNKEPT_SECONDS`] ([`lacks_unsaid`]): never how long ago, which
/// would be another word at each look.
const LACKS_UNSAID_UNKEPT: &str = "its queue's record wasn't kept within two minutes";

/// Whether `letter` would part a line, steer a terminal or turn the
/// way a line reads: a control, one of Unicode's own line and
/// paragraph separators, or one of its embeddings, overrides and
/// isolates (U+202A to U+202E, U+2066 to U+2069), by which what a
/// terminal shows could read in another order than it was said in.
fn parts_a_line(letter: char) -> bool {
    letter.is_control()
        || matches!(letter, '\u{2028}' | '\u{2029}')
        || matches!(letter, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Why the room read from the queue's record at `queue`, as `told`
/// read it ([`told`]), says none of what a session started there would
/// lack ([`Room::lacks_unsaid`]): nothing where the record is kept,
/// whether or not it says what is lacked; that nobody kept it within
/// two minutes; or its fault, the path left out, since every node that
/// hears the room is told the word and the path is its own machine's
/// to know. One line of [`LACKS_UNSAID_AT_MOST`] characters at most
/// that opens as every such word does ([`LACKS_UNSAID_OPENS`]): what
/// would part a line or turn the way it reads is left out and the
/// rest is cut there.
#[must_use]
pub fn lacks_unsaid(queue: &Path, told: &Result<Option<Told>, String>) -> Option<String> {
    let why = match told {
        Ok(Some(_)) => return None,
        Ok(None) => LACKS_UNSAID_UNKEPT.to_owned(),
        Err(fault) => {
            let at = format!("{} ", queue.display());
            let fault = fault.strip_prefix(&at).unwrap_or(fault);
            format!("{LACKS_UNSAID_OPENS}{fault}")
        }
    };
    let line = why.chars().filter(|&letter| !parts_a_line(letter));
    Some(line.take(LACKS_UNSAID_AT_MOST).collect())
}

/// Why a room says none of what it lacks, as heard from another node:
/// held to the one line a node says it by ([`lacks_unsaid`]) in its
/// opening, its length and its letters, and no further. What is no
/// text, is
/// longer, opens otherwise than a node's word does
/// ([`LACKS_UNSAID_OPENS`]) or would part a line or turn the way it
/// reads is none said, so it costs only itself and never the room it
/// is said of: the room then reads as one that says none of it, as it
/// did to a node older than the word.
fn lacks_unsaid_heard<'de, D>(heard: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let heard = serde_json::Value::deserialize(heard)?;
    let serde_json::Value::String(why) = heard else {
        return Ok(None);
    };
    let formed = why.starts_with(LACKS_UNSAID_OPENS)
        && why.chars().count() <= LACKS_UNSAID_AT_MOST
        && !why.chars().any(parts_a_line);
    Ok(formed.then_some(why))
}

/// The heavy runs a queue has in hand, as its harness's record says
/// them: what the machine carries and is asked to, which what it would
/// start now doesn't say. A harness's own count, passed on as it is
/// said and judged by nothing here: a run's need of cores reads it
/// where the run is placed, and no start does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InHand {
    /// The heavy runs running now, of every kind.
    pub running: u32,
    /// Those asked and not yet started.
    pub waiting: u32,
    /// The cores the runs running said they use.
    pub cores: Cores,
    /// The cores the runs waiting said they will, where its harness
    /// says them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_cores: Option<Cores>,
    /// The runs it turned away of late for want of cores, left out
    /// while there is none or its harness turns none away.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turned_away: Option<TurnedAway>,
    /// The memory the runs running said they take, where its harness
    /// says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory: Option<Memory>,
    /// The memory the runs waiting said they will, where its harness
    /// says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_memory: Option<Memory>,
}

/// The memory some runs said they take, summed, and how many of those
/// runs said none: the sum is all of theirs only where none said none,
/// and what a run that said none takes shows only in what its machine
/// uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Memory {
    /// The sum of what was said, in bytes.
    pub said: u64,
    /// How many runs said none.
    pub unsaid: u32,
}

/// The cores some runs said they use, summed, and how many of those
/// runs said none: the sum is all of theirs only where none said none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cores {
    /// The sum of what was said.
    pub said: u32,
    /// How many runs said none.
    pub unsaid: u32,
}

/// The runs a queue turned away of late rather than hold in line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnedAway {
    /// How many.
    pub runs: u32,
    /// The cores they asked, summed.
    pub cores: u32,
}

/// What is read of a queue's record another account keeps ([`told`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// What its queue would start now.
    pub takes: Takes,
    /// The heavy runs it has in hand, where it says them.
    pub in_hand: Option<InHand>,
    /// Who holds the room whole and until when, where it says one does.
    pub lent: Option<Lent>,
    /// How old its store's newest main is, in seconds, where it says.
    pub store_main_age: Option<u64>,
    /// What a session started there would lack, where it says.
    pub lacks: Option<Vec<String>>,
}

/// A limit of the queue's that a machine can be past.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Limit {
    /// So much waits on memory that the queue starts no work.
    Memory,
    /// So much waits on a processor that the queue starts no build beside
    /// a VM test.
    Cpu,
}

/// The limits a room is past as another machine says them, those this
/// build knows. One it doesn't is left out, as it is from a queue's
/// own record ([`said`]), so the room reads as under it until the
/// reader is a build that knows it: read strictly it cost a reader
/// the machine and every other in the answer. The log is told
/// ([`crate::facts::passed_over`]).
fn limits_known_here<'de, D>(from: D) -> Result<Option<Vec<Limit>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said = Option::<Vec<serde_json::Value>>::deserialize(from)?;
    let known = |limit: &serde_json::Value| {
        let known = Limit::deserialize(limit).ok();
        if known.is_none() {
            let reads = "is left out, so the room reads as under it";
            crate::facts::passed_over("a limit a room is past", limit, reads);
        }
        known
    };
    Ok(said.map(|said| said.iter().filter_map(known).collect()))
}

/// The share of the last ten seconds in which some work waited on each,
/// in percent, as the kernel's pressure stall information says.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pressure {
    /// Waiting on a processor.
    pub cpu: f64,
    /// Waiting on memory.
    pub memory: f64,
    /// Waiting on disks.
    pub io: f64,
}

/// How many more of each kind of heavy work a queue would start now. None
/// means more would wait its turn, as it does while a VM test runs, not
/// that the machine is full.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Takes {
    /// Builds.
    pub builds: u32,
    /// Tests that run a virtual machine.
    pub vm_tests: u32,
}

/// How long a queue goes unwritten before nobody keeps it: the harness
/// writes it at least every 30 seconds, and gives it up after this.
const UNKEPT_SECONDS: i64 = 120;

/// The shape of the queue's record this reads.
const SHAPE: u64 = 1;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

/// The room the queue whose record is `queue` says this machine has, if
/// someone keeps it, as of `now` in epoch seconds.
#[must_use]
pub fn read(queue: &Path, now: i64) -> Option<Room> {
    said(&fs::read(queue).ok()?, now)
}

/// The most of a record another account keeps that is read: what a
/// harness writes for a reader outside it is a few hundred bytes.
const TOLD_AT_MOST: u64 = 64 * 1024;

/// What the queue whose record another account keeps at `queue` would
/// start now, as of `now` in epoch seconds; none where nobody has kept
/// it within two minutes either way, so one
/// dated ahead lapses as one behind does and no single write outlives
/// its keeper. Only its shape, its heartbeat, what it would start, the
/// runs it has in hand, who holds its room whole, how old its store's
/// main is and what a session started there would lack are parsed: the
/// record is a session's word, so what it says of the machine is never
/// read.
///
/// # Errors
///
/// Why the record can't be read, in a line for the node's log: it isn't
/// there, which is a queue nobody keeps yet or a file told wrong; it is
/// no plain file, a link, larger than 64 KiB, behind a fault of its
/// folder's, no record, or of a shape this doesn't read. The node can't
/// tell any of these from a queue nobody keeps by what the room takes.
/// The line says where in the record it stopped reading and never what
/// it read there, which is a session's to write.
pub fn told(queue: &Path, now: i64) -> Result<Option<Told>, String> {
    #[derive(Deserialize)]
    struct Shape {
        v: u64,
    }
    #[derive(Deserialize)]
    struct Queue {
        heartbeat: Option<i64>,
        room: Option<Left>,
    }

    let at = queue.display();
    let record = match small(queue) {
        Ok(record) => record,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(format!(
                "{at} isn't there: no queue keeps it yet, or this node was told the wrong file"
            ));
        }
        Err(error) => return Err(format!("{at} can't be read: {error}")),
    };
    // Serde's own words quote the text it stopped at.
    let unread = |error: &serde_json::Error| {
        format!(
            "{at} is no queue's record: it stops reading as one at line {}, column {}",
            error.line(),
            error.column()
        )
    };
    // Its shape first, so one whose parts have changed is said as newer.
    let shape: Shape = serde_json::from_slice(&record).map_err(|error| unread(&error))?;
    if shape.v != SHAPE {
        return Err(format!(
            "{at} is of shape {}, and this node reads shape {SHAPE}",
            shape.v
        ));
    }
    let said: Queue = serde_json::from_slice(&record).map_err(|error| unread(&error))?;
    let (Some(heartbeat), Some(room)) = (said.heartbeat, said.room) else {
        return Err(format!(
            "{at} is no queue's record: it says no heartbeat or no room"
        ));
    };
    if now.saturating_sub(heartbeat).saturating_abs() >= UNKEPT_SECONDS {
        return Ok(None);
    }
    Ok(Some(Told {
        takes: room.takes(),
        in_hand: in_hand(&record),
        lent: lent(&record, now),
        store_main_age: store_main_age(&record),
        lacks: lacks(&record),
    }))
}

/// A record's `room`, as far as what its queue would start now.
#[derive(Deserialize)]
struct Left {
    vms: u32,
    builds: u32,
}

impl Left {
    /// What the queue would start now.
    fn takes(&self) -> Takes {
        Takes {
            builds: self.builds,
            vm_tests: self.vms,
        }
    }
}

/// One part of the `room` of a queue's record, read by itself from the
/// record's bytes with the rest passed over unjudged: none where the
/// part is missing, named twice, a list or not of the shape asked.
macro_rules! room_part {
    ($record:expr, $name:literal) => {{
        #[derive(Deserialize)]
        struct Queue {
            room: Part,
        }
        #[derive(Deserialize)]
        struct Part {
            #[serde(rename = $name)]
            written: Box<serde_json::value::RawValue>,
        }
        serde_json::from_slice::<Queue>($record)
            .ok()
            .and_then(|queue| unlisted(&queue.room.written))
    }};
}

/// What `written`, one part of a record, says, where it is no list: a
/// list of a part's counts in order would otherwise read as the part.
fn unlisted<T: serde::de::DeserializeOwned>(written: &serde_json::value::RawValue) -> Option<T> {
    let written = written.get();
    if written.starts_with('[') {
        return None;
    }
    serde_json::from_str(written).ok()
}

/// The longest a borrowing is believed to stand ahead, a day: the most
/// a room's queue lends itself for, so a record that says longer is one
/// its queue didn't write.
const LENT_AT_MOST: i64 = 24 * 60 * 60;

/// The most letters a borrower's name is read with.
const BORROWER_AT_MOST: usize = 40;

/// Who holds the room whole and until when, as `record`, a queue's,
/// says in its `room` as `lent`, a `to` and an `until`: none where it
/// says none, where the name isn't plain letters, digits, `.`, `_` and
/// `-` from a letter or digit on, forty at most, since it is a
/// session's word shown to people, and where the end is no time, isn't
/// ahead of `now` in epoch seconds or is over a day ahead. The end is
/// said as this node writes a time, whatever offset it was written by.
fn lent(record: &[u8], now: i64) -> Option<Lent> {
    #[derive(Deserialize)]
    struct Written {
        to: String,
        until: String,
    }
    let Written { to, until } = room_part!(record, "lent")?;
    let (lent, ends) = Lent::formed(to, &until)?;
    let ahead = ends.saturating_sub(now);
    (ahead > 0 && ahead <= LENT_AT_MOST).then_some(lent)
}

/// How old the newest main is that the room's store holds, in seconds,
/// as `record`, a queue's, says in its `room` as `storeMainAge`: none
/// where it says none or what it says is no whole count.
fn store_main_age(record: &[u8]) -> Option<u64> {
    room_part!(record, "storeMainAge")
}

/// The most things a room is read to lack.
const LACKS_AT_MOST: usize = 8;

/// The most letters a thing lacked is named with.
const LACK_AT_MOST: usize = 24;

/// The names no room may say it lacks: each would make a key the node
/// lays for a reason of its own
/// ([`crate::placement::LACKS_FOLDER`]), and one key would then mean
/// two things.
const LACKS_THE_NODES_OWN: [&str; 1] = ["folder"];

/// Each way names aren't what a room lacks, as the log is told it
/// ([`lacks_misformed`]), in the order they are looked for.
const MISFORMED: [&str; 5] = [
    "more than eight names",
    "names that aren't plain",
    "a name of more than twenty-four letters",
    "a name kept for a key of the node's own",
    "a name twice",
];

/// Each way a queue's record says what a room lacks that is no text
/// of names, as the log is told it: a part that doesn't read as one,
/// and the shapes that are no text, as [`crate::facts::shown`] names
/// them.
const UNREAD_SAID: [&str; 5] = [
    "a part that doesn't read",
    "a list",
    "a number",
    "a yes or no",
    "a map",
];

/// The one way another node says it that is no list of names.
const UNREAD_HEARD: [&str; 1] = ["what is no list of names"];

/// How many ways there are that what a room lacks is said and not
/// read: names that aren't formed, said or heard, and each way that
/// is no names at all. The log keeps a line for each
/// ([`crate::facts::unread`]), counted here from the ways themselves
/// so that a way added has its line: a list sized by hand was eight
/// where the ways were sixteen, and the ninth told went unsaid.
pub(crate) const LACKS_UNREAD_WAYS: usize =
    2 * MISFORMED.len() + UNREAD_SAID.len() + UNREAD_HEARD.len();

/// How `names` aren't what a room lacks, or nothing where they are:
/// each lowercase letters, digits and `-` from a letter or digit on,
/// twenty-four at most, eight of them at most, none said twice and
/// none the node's own ([`LACKS_THE_NODES_OWN`]), since a name is a
/// session's word shown to people and said in a refusal. It is how the
/// log is told it, the first of these that holds: too many, letters
/// that aren't plain, a name too long, one the node keeps, one said
/// twice. Each is told apart, so whoever wrote a harness that says
/// them isn't sent looking for a letter where the names were too many.
fn lacks_misformed(names: &[String]) -> Option<&'static str> {
    let [many, unplain, long, kept, twice] = MISFORMED;
    let lowercase = |letter: &u8| letter.is_ascii_lowercase() || letter.is_ascii_digit();
    let plain = |name: &String| {
        name.as_bytes().first().is_some_and(lowercase)
            && name
                .bytes()
                .all(|letter| lowercase(&letter) || letter == b'-')
    };
    if names.len() > LACKS_AT_MOST {
        Some(many)
    } else if !names.iter().all(plain) {
        Some(unplain)
    } else if names.iter().any(|name| name.len() > LACK_AT_MOST) {
        Some(long)
    } else if (names.iter()).any(|name| LACKS_THE_NODES_OWN.contains(&name.as_str())) {
        Some(kept)
    } else if names.iter().collect::<BTreeSet<_>>().len() != names.len() {
        Some(twice)
    } else {
        None
    }
}

/// What a session started on the room would lack, as `record`, a
/// queue's, says in its `room` as `lacks`, the names in one text with a
/// space between each (a list is never a part): none of them where the
/// text is empty, and nothing said where it says none, where what it
/// says is no text or where the names aren't formed
/// ([`lacks_misformed`]). The log is told of what is said and not read
/// ([`lacks_unread`]).
fn lacks(record: &[u8]) -> Option<Vec<String>> {
    #[derive(Deserialize)]
    struct Queue {
        room: Option<Part>,
    }
    #[derive(Deserialize)]
    struct Part {
        lacks: Option<serde_json::Value>,
    }
    let Ok(queue) = serde_json::from_slice::<Queue>(record) else {
        // The record read as a queue's before this was asked of it, so
        // what doesn't read is this part: one said twice.
        lacks_unread("said", UNREAD_SAID[0]);
        return None;
    };
    let written = queue.room?.lacks?;
    let how = match &written {
        serde_json::Value::String(names) if names.is_empty() => return Some(Vec::new()),
        serde_json::Value::String(names) => {
            let names: Vec<String> = names.split(' ').map(str::to_owned).collect();
            match lacks_misformed(&names) {
                None => return Some(names),
                Some(how) => how.to_owned(),
            }
        }
        other => crate::facts::shown(other),
    };
    lacks_unread("said", &how);
    None
}

/// The heavy runs in hand that `record`, a queue's, says in its `room`,
/// where it says how many run, by kind, how many wait and the cores
/// those running said: a count of runs with no cores beside it is none
/// to pack by. The kinds are summed, to the most a count holds. The
/// cores of those waiting, what was turned away and the memory those
/// running and those waiting said are each said where they read.
///
/// Each part is read from the record by itself, the rest passed over
/// unjudged, so one that is no count, or named twice, leaves out what it
/// says and never the room nor another part. A list is never a part,
/// though a list of its counts in order would otherwise read as one.
fn in_hand(record: &[u8]) -> Option<InHand> {
    macro_rules! part {
        ($name:literal) => {
            room_part!(record, $name)
        };
    }
    let Summed(running) = part!("running")?;
    Some(InHand {
        running,
        waiting: part!("waiting")?,
        cores: part!("runningCores")?,
        waiting_cores: part!("waitingCores"),
        turned_away: part!("turnedAway"),
        memory: part!("runningMemory"),
        waiting_memory: part!("waitingMemory"),
    })
}

/// The runs of every kind in a record's `running`, summed, as many as
/// a count holds at most. A kind named twice is no sum: a map would
/// keep the last of them, and which was meant nobody can tell.
struct Summed(u32);

impl<'de> Deserialize<'de> for Summed {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Kinds;

        impl<'de> serde::de::Visitor<'de> for Kinds {
            type Value = Summed;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a count of runs for each kind, each kind named once")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut kinds: A,
            ) -> Result<Summed, A::Error> {
                let mut seen = BTreeSet::new();
                let mut sum = 0_u32;
                while let Some((kind, runs)) = kinds.next_entry::<String, u32>()? {
                    if !seen.insert(kind) {
                        return Err(serde::de::Error::custom("a kind of run named twice"));
                    }
                    sum = sum.saturating_add(runs);
                }
                Ok(Summed(sum))
            }
        }

        deserializer.deserialize_map(Kinds)
    }
}

/// The whole of the plain file at `path`, where it is one of
/// [`TOLD_AT_MOST`] or less: opened without following a link or waiting
/// on a pipe, since the path is one another account writes, and read on
/// the node's one thread.
fn small(path: &Path) -> io::Result<Vec<u8>> {
    use rustix::fs::{Mode, OFlags};

    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let file = rustix::fs::open(path, flags, Mode::empty()).map_err(|errno| {
        if errno == rustix::io::Errno::LOOP {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "it is a link, which is never followed",
            )
        } else {
            io::Error::from(errno)
        }
    })?;
    let file = fs::File::from(file);
    let kind = file.metadata()?;
    if !kind.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it is no plain file",
        ));
    }
    if kind.len() > TOLD_AT_MOST {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "it is larger than 64 KiB",
        ));
    }
    let mut record = Vec::new();
    file.take(TOLD_AT_MOST).read_to_end(&mut record)?;
    Ok(record)
}

/// The sessions with work in the queue kept at `queue`, waiting its turn
/// or running, as of `now`, in seconds since the epoch. None, where the
/// queue isn't kept: a record nobody keeps names work that may be long
/// gone.
#[must_use]
pub fn queued_by(queue: &Path, now: i64) -> BTreeSet<String> {
    fs::read(queue)
        .ok()
        .map(|record| owners(&record, now))
        .unwrap_or_default()
}

/// The sessions a queue's record says own work in it.
fn owners(record: &[u8], now: i64) -> BTreeSet<String> {
    #[derive(Deserialize)]
    struct Queue {
        v: u64,
        heartbeat: i64,
        #[serde(default)]
        jobs: Vec<Job>,
    }
    #[derive(Deserialize)]
    struct Job {
        owner: Owner,
    }
    #[derive(Deserialize)]
    struct Owner {
        session: String,
    }

    let Ok(queue) = serde_json::from_slice::<Queue>(record) else {
        return BTreeSet::new();
    };
    if queue.v != SHAPE || now.saturating_sub(queue.heartbeat) >= UNKEPT_SECONDS {
        return BTreeSet::new();
    }
    queue
        .jobs
        .into_iter()
        .map(|job| job.owner.session)
        .collect()
}

/// The room a queue's record says, unless it isn't one this reads or
/// nobody has kept it lately.
fn said(record: &[u8], now: i64) -> Option<Room> {
    #[derive(Deserialize)]
    struct Queue {
        v: u64,
        at: String,
        heartbeat: i64,
        machine: Machine,
        room: Left,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Machine {
        available_gib: f64,
        pressure: Pressure,
        over: Option<Vec<String>>,
    }

    let queue: Queue = serde_json::from_slice(record).ok()?;
    if queue.v != SHAPE || now.saturating_sub(queue.heartbeat) >= UNKEPT_SECONDS {
        return None;
    }
    let available = queue.machine.available_gib * GIB;
    Some(Room {
        said_at: queue.at,
        // A count of bytes, which a queue's few decimals of GiB can't
        // carry past; never negative.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole, non-negative count of bytes"
        )]
        memory_available: available.max(0.0).round() as u64,
        pressure: queue.machine.pressure,
        takes: queue.room.takes(),
        // A limit a later queue names that this build doesn't know is
        // left out, rather than losing the rest of the room.
        over: queue.machine.over.map(|over| {
            over.iter()
                .filter_map(|limit| serde_json::from_value(limit.as_str().into()).ok())
                .collect()
        }),
        saturated: None,
        cpu_minute: None,
        memory_full_minute: None,
        io_full_minute: None,
        in_hand: in_hand(record),
        lent: lent(record, now),
        store_main_age: store_main_age(record),
        lacks: lacks(record),
        lacks_unsaid: None,
    })
}

/// The share of the last minute in which some task waited on a processor,
/// machine-wide, as `procs`' `pressure/cpu` says it (Linux's `/proc`, or a
/// stand-in for it), or none where it says none, as on a Mac.
#[must_use]
pub fn cpu_minute(procs: &Path) -> Option<f64> {
    stalled_over(
        &fs::read_to_string(procs.join("pressure/cpu")).ok()?,
        "avg60=",
    )
}

/// The share of the last minute in which every task at once waited on
/// memory, machine-wide, as `procs`' `pressure/memory` says it, or none
/// where it says none, as on a Mac.
#[must_use]
pub fn memory_full_minute(procs: &Path) -> Option<f64> {
    stalled_all_over(
        &fs::read_to_string(procs.join("pressure/memory")).ok()?,
        "avg60=",
    )
}

/// The share of the last minute in which every task at once waited on
/// its disks, machine-wide, as `procs`' `pressure/io` says it, or none
/// where it says none, as on a Mac.
#[must_use]
pub fn io_full_minute(procs: &Path) -> Option<f64> {
    stalled_all_over(
        &fs::read_to_string(procs.join("pressure/io")).ok()?,
        "avg60=",
    )
}

/// The share of the last minute in which every task at once of each of
/// `groups` waited on its disks, in order, each a control group named by
/// its path below `cgroups` (Linux's `/sys/fs/cgroup`, or a stand-in for
/// it), as its `io.pressure` says it; none for one that says none. A path
/// that would climb out of `cgroups`, or names it alone, says none.
#[must_use]
pub fn io_full_minutes_of(cgroups: &Path, groups: &[String]) -> Vec<Option<f64>> {
    groups
        .iter()
        .map(|group| {
            let group = Path::new(group);
            is_below_the_root(group)
                .then(|| fs::read_to_string(cgroups.join(group).join("io.pressure")).ok())
                .flatten()
                .and_then(|pressure| stalled_all_over(&pressure, "avg60="))
        })
        .collect()
}

/// Whether `group` is a path below the root of control groups: neither
/// that root alone, nor one written from `/`, nor one climbing out of it.
#[must_use]
pub fn is_below_the_root(group: &Path) -> bool {
    group.components().next().is_some()
        && group
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

/// This machine's room as its own kernel says it, read from `procs`
/// (Linux's `/proc`, or a stand-in for it) and said `at`: the pressure
/// from `pressure/cpu`, `pressure/memory` and `pressure/io`, the memory
/// free from `meminfo`, and the limits it is past judged here by
/// [`crate::balance`]'s lines. It is what a node eases its machine by,
/// since a queue's record is a file any session can write, and none of
/// it is. A machine whose kernel says none of it, as a Mac's, has no room
/// felt, so its node never judges it over. It takes nothing, since a
/// session carried by it is no build or VM test.
#[must_use]
pub fn felt(procs: &Path, at: &str) -> Option<Room> {
    let read = |name: &str| fs::read_to_string(procs.join(name)).ok();
    felt_from(
        &read("pressure/cpu")?,
        &read("pressure/memory")?,
        &read("pressure/io")?,
        &read("meminfo")?,
        at,
    )
}

/// The room the kernel's `cpu`, `memory` and `io` pressure and its
/// `meminfo` say, `at`, or none where any can't be read. Memory pressure
/// past the line is over the machine's memory only where the machine is
/// short of it, with under a fifth of it free, past the
/// [`crate::balance::ROOM_MEMORY`] a machine with room may use: a lane
/// held at its own memory cap stalls there with most of the machine free,
/// even every task of the machine at once where it is all that runs, and
/// isn't the machine crowded. One whose total can't be read is judged by
/// its pressure alone.
fn felt_from(cpu: &str, memory: &str, io: &str, meminfo: &str, at: &str) -> Option<Room> {
    let pressure = Pressure {
        cpu: stalled(cpu)?,
        memory: stalled(memory)?,
        io: stalled(io)?,
    };
    let read = |name: &str| {
        meminfo.lines().find_map(|line| {
            let kib = line.strip_prefix(name)?.trim().strip_suffix("kB")?;
            kib.trim().parse::<u64>().ok()?.checked_mul(1024)
        })
    };
    let memory_available = read("MemAvailable:")?;
    let short = read("MemTotal:").is_none_or(|total| memory_available.saturating_mul(5) < total);
    let mut over = Vec::new();
    if pressure.memory >= crate::balance::OVER_MEMORY_PRESSURE && short {
        over.push(Limit::Memory);
    }
    if pressure.cpu >= crate::balance::OVER_CPU_PRESSURE {
        over.push(Limit::Cpu);
    }
    Some(Room {
        said_at: at.to_owned(),
        memory_available,
        pressure,
        takes: Takes {
            builds: 0,
            vm_tests: 0,
        },
        over: Some(over),
        saturated: None,
        cpu_minute: stalled_over(cpu, "avg60="),
        memory_full_minute: stalled_all_over(memory, "avg60="),
        io_full_minute: stalled_all_over(io, "avg60="),
        in_hand: None,
        lent: None,
        store_main_age: None,
        lacks: None,
        lacks_unsaid: None,
    })
}

/// The share of the last ten seconds in which some task stalled, in
/// percent, as a pressure file's `some` line says it.
fn stalled(pressure: &str) -> Option<f64> {
    stalled_over(pressure, "avg10=")
}

/// The share in which some task stalled, in percent, over the window a
/// pressure file's `some` line names by `average` (`avg10=` or `avg60=`).
fn stalled_over(pressure: &str, average: &str) -> Option<f64> {
    stalled_on(pressure, "some ", average)
}

/// The share in which every task at once stalled, in percent, over the
/// window a pressure file's `full` line names by `average`.
fn stalled_all_over(pressure: &str, average: &str) -> Option<f64> {
    stalled_on(pressure, "full ", average)
}

/// The share a pressure file's line opening `kind` says, over the window
/// it names by `average`, or none where it says none or no number.
fn stalled_on(pressure: &str, kind: &str, average: &str) -> Option<f64> {
    pressure
        .lines()
        .find_map(|line| line.strip_prefix(kind))?
        .split_whitespace()
        .find_map(|field| field.strip_prefix(average))?
        .parse::<f64>()
        .ok()
        .filter(|share| share.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    mod idle_cores;

    const KEPT_AT: i64 = 1_793_248_698;

    fn record(v: u64, heartbeat: i64) -> Vec<u8> {
        let mut record = older(v, heartbeat);
        record["machine"]["over"] = serde_json::json!(["memory", "swap"]);
        record.to_string().into_bytes()
    }

    /// As a queue wrote it before it said which limits it was past.
    fn older(v: u64, heartbeat: i64) -> serde_json::Value {
        serde_json::json!({
            "v": v,
            "at": "2026-10-29T04:38:18.818Z",
            "heartbeat": heartbeat,
            "machine": {
                "cores": 16,
                "availableGib": 23.5,
                "pressure": {"cpu": 44.37, "memory": 3.92, "io": 51.53},
                "vms": 7
            },
            "room": {"vms": 1, "builds": 8},
            "quiet": null,
            "jobs": [],
            "wasted": {"today": 0, "day": "2026-10-29", "minute": "2026-10-29T04:38"}
        })
    }

    #[test]
    fn a_kept_queue_says_whose_work_it_holds() {
        let mut kept = older(1, KEPT_AT);
        kept["jobs"] = serde_json::json!([
            {"id": "a", "state": "running", "owner": {"session": "busy-one", "pid": 1}},
            {"id": "b", "state": "waiting", "owner": {"session": "waiting-one", "pid": 2}}
        ]);
        let kept = kept.to_string().into_bytes();
        assert_eq!(
            owners(&kept, KEPT_AT + 30),
            BTreeSet::from(["busy-one".to_owned(), "waiting-one".to_owned()]),
            "a job running and one waiting its turn each name their session"
        );
        assert!(
            owners(&kept, KEPT_AT + UNKEPT_SECONDS).is_empty(),
            "a queue nobody keeps names no work"
        );
    }

    // A node too old to say which limits its machine is past says no
    // `over`, and its room still reads.
    #[test]
    fn a_room_that_says_no_limits_it_is_past_reads_them_as_untold() {
        let room = said(&record(1, KEPT_AT), KEPT_AT + 30).expect("a room");
        assert_eq!(room.over, Some(vec![Limit::Memory]), "its queue's own");
        let mut unsaid = serde_json::to_value(&room).expect("a room is json");
        (unsaid.as_object_mut().expect("a map")).remove("over");
        let older: Room = serde_json::from_value(unsaid.clone()).expect("an older room reads");
        assert_eq!(older.over, None, "none said reads as untold");
        unsaid["over"] = serde_json::Value::Null;
        let older: Room = serde_json::from_value(unsaid).expect("a room saying nothing reads");
        assert_eq!(older.over, None, "as does nothing said in its place");
    }

    // A later queue may name a limit this build doesn't know, and read
    // strictly in another machine's word that cost a reader the
    // machine, and with it every machine in the answer.
    #[test]
    fn a_limit_unknown_here_in_a_room_said_is_left_out_and_the_rest_read() {
        let room = said(&record(1, KEPT_AT), KEPT_AT + 30).expect("a room");
        let mut later = serde_json::to_value(&room).expect("a room is json");
        later["over"] = serde_json::json!(["disk", "cpu", 7, "disk"]);
        let read = serde_json::from_value::<Room>(later)
            .map(|room| room.over)
            .map_err(|refused| refused.to_string());
        assert_eq!(
            read,
            Ok(Some(vec![Limit::Cpu])),
            "the limit known here is kept"
        );
        let told: Vec<String> = (crate::lines::said().into_iter())
            .filter(|line| line.contains("a limit a room is past"))
            .collect();
        assert_eq!(
            told,
            [
                "a limit a room is past was said as `disk`, which this build doesn't know and \
                 is left out, so the room reads as under it",
                "a limit a room is past was said as a number, which this build doesn't know \
                 and is left out, so the room reads as under it",
            ],
            "and each left out is said once"
        );
    }

    #[test]
    fn a_machines_verdict_on_saturation_crosses_the_wire_only_when_said() {
        let mut room = said(&record(1, KEPT_AT), KEPT_AT + 30).expect("a room");
        let unsaid = serde_json::to_value(&room).expect("a room is json");
        assert!(
            unsaid.get("saturated").is_none(),
            "a room with no verdict says none, as an older node's does"
        );
        let older: Room = serde_json::from_value(unsaid).expect("an older room reads");
        assert_eq!(older.saturated, None, "and reads back as none");
        room.saturated = Some(true);
        let said_on = serde_json::to_string(&room).expect("a room is json");
        let heard: Room = serde_json::from_str(&said_on).expect("a room reads");
        assert_eq!(heard.saturated, Some(true), "a verdict said is heard");
    }

    #[test]
    fn a_machines_minute_crosses_the_wire_only_when_said() {
        let mut room = said(&record(1, KEPT_AT), KEPT_AT + 30).expect("a room");
        let unsaid = serde_json::to_value(&room).expect("a room is json");
        assert!(
            unsaid.get("cpu_minute").is_none(),
            "a room with no minute says none, as an older node's does"
        );
        assert!(
            unsaid.get("memory_full_minute").is_none(),
            "nor a minute of memory stalls"
        );
        assert!(
            unsaid.get("io_full_minute").is_none(),
            "nor a minute of disk stalls"
        );
        let older: Room = serde_json::from_value(unsaid).expect("an older room reads");
        assert_eq!(older.cpu_minute, None, "and reads back as none");
        room.cpu_minute = Some(31.5);
        let said_on = serde_json::to_string(&room).expect("a room is json");
        let heard: Room = serde_json::from_str(&said_on).expect("a room reads");
        assert_eq!(heard.cpu_minute, Some(31.5), "a minute said is heard");
        room.memory_full_minute = Some(3.25);
        let said_on = serde_json::to_string(&room).expect("a room is json");
        let heard: Room = serde_json::from_str(&said_on).expect("a room reads");
        assert_eq!(
            heard.memory_full_minute,
            Some(3.25),
            "a minute of memory stalls said is heard"
        );
        room.io_full_minute = Some(1.75);
        let said_on = serde_json::to_string(&room).expect("a room is json");
        let heard: Room = serde_json::from_str(&said_on).expect("a room reads");
        assert_eq!(
            heard.io_full_minute,
            Some(1.75),
            "a minute of disk stalls said is heard"
        );
    }

    #[test]
    fn a_kept_queue_says_the_room_it_starts_work_by() {
        assert_eq!(
            said(&record(1, KEPT_AT), KEPT_AT + 30),
            Some(Room {
                said_at: "2026-10-29T04:38:18.818Z".to_owned(),
                memory_available: 25_232_932_864,
                pressure: Pressure {
                    cpu: 44.37,
                    memory: 3.92,
                    io: 51.53,
                },
                takes: Takes {
                    builds: 8,
                    vm_tests: 1,
                },
                over: Some(vec![Limit::Memory]),
                saturated: None,
                cpu_minute: None,
                memory_full_minute: None,
                io_full_minute: None,
                in_hand: None,
                lent: None,
                store_main_age: None,
                lacks: None,
                lacks_unsaid: None,
            }),
            "its free memory in bytes, its pressure, what it would start, and \
             the limits it is past that this build knows"
        );
        let older = older(1, KEPT_AT).to_string().into_bytes();
        assert_eq!(
            said(&older, KEPT_AT).and_then(|room| room.over),
            None,
            "a queue that doesn't say its limits leaves them unknown"
        );
    }

    /// A record as a harness that counts its runs writes it: two builds
    /// and a VM test running, two runs waiting and three turned away.
    fn counting(heartbeat: i64) -> serde_json::Value {
        let mut record = older(1, heartbeat);
        record["room"] = serde_json::json!({
            "vms": 1,
            "builds": 8,
            "running": {"build": 2, "vm-test": 1},
            "waiting": 2,
            "runningCores": {"said": 26, "unsaid": 1},
            "waitingCores": {"said": 8, "unsaid": 1},
            "turnedAway": {"runs": 3, "cores": 72}
        });
        record
    }

    /// What [`counting`] says of its runs.
    const COUNTED: InHand = InHand {
        running: 3,
        waiting: 2,
        cores: Cores {
            said: 26,
            unsaid: 1,
        },
        waiting_cores: Some(Cores { said: 8, unsaid: 1 }),
        turned_away: Some(TurnedAway { runs: 3, cores: 72 }),
        memory: None,
        waiting_memory: None,
    };

    #[test]
    fn a_kept_queue_says_the_heavy_runs_it_has_in_hand() {
        let kept = counting(KEPT_AT).to_string().into_bytes();
        let room = said(&kept, KEPT_AT + 30).expect("a room");
        assert_eq!(
            room.in_hand,
            Some(COUNTED),
            "its runs of every kind summed, those waiting, the cores each lot \
             said and what it turned away"
        );
        let on_the_wire = serde_json::to_value(&room).expect("a room is json");
        assert_eq!(
            on_the_wire["in_hand"],
            serde_json::json!({
                "running": 3,
                "waiting": 2,
                "cores": {"said": 26, "unsaid": 1},
                "waiting_cores": {"said": 8, "unsaid": 1},
                "turned_away": {"runs": 3, "cores": 72}
            }),
            "said to another node by these names"
        );
        let heard: Room = serde_json::from_value(on_the_wire).expect("a room reads");
        assert_eq!(heard.in_hand, Some(COUNTED), "and heard as said");
    }

    #[test]
    fn a_queue_says_the_memory_its_runs_in_hand_said() {
        let in_hand = |memory: serde_json::Value| {
            let mut record = counting(KEPT_AT);
            for (part, written) in memory.as_object().expect("parts by name") {
                record["room"][part] = written.clone();
            }
            let record = record.to_string().into_bytes();
            let room = said(&record, KEPT_AT).expect("a room");
            let wire = serde_json::to_value(&room).expect("a room is json");
            let heard: Room = serde_json::from_value(wire.clone()).expect("a room reads");
            assert_eq!(heard.in_hand, room.in_hand, "heard as said");
            (room.in_hand.expect("runs in hand"), wire)
        };
        let (both, wire) = in_hand(serde_json::json!({
            "runningMemory": {"said": 68_719_476_736_u64, "unsaid": 2},
            "waitingMemory": {"said": 0, "unsaid": 0}
        }));
        assert_eq!(
            (both.memory, both.waiting_memory),
            (
                Some(Memory {
                    said: 64 << 30,
                    unsaid: 2
                }),
                Some(Memory { said: 0, unsaid: 0 })
            ),
            "the bytes those running said, how many said none, and the same of those waiting"
        );
        assert_eq!(
            (
                &wire["in_hand"]["memory"],
                &wire["in_hand"]["waiting_memory"]
            ),
            (
                &serde_json::json!({"said": 68_719_476_736_u64, "unsaid": 2}),
                &serde_json::json!({"said": 0, "unsaid": 0})
            ),
            "said to another node by these names"
        );
        assert_eq!(
            InHand {
                memory: None,
                waiting_memory: None,
                ..both
            },
            COUNTED,
            "beside the runs and cores it says, which read as before"
        );
        let (running, wire) = in_hand(serde_json::json!({
            "runningMemory": {"said": 1, "unsaid": 0}
        }));
        assert_eq!(
            (running.memory, running.waiting_memory),
            (Some(Memory { said: 1, unsaid: 0 }), None),
            "a harness that says none of those waiting leaves that out"
        );
        assert_eq!(
            wire["in_hand"].get("waiting_memory"),
            None,
            "and it is named to no other node"
        );
        for written in [
            serde_json::json!([1, 0]),
            serde_json::json!({"said": -1, "unsaid": 0}),
            serde_json::json!({"said": 1}),
            serde_json::json!("64 GiB"),
        ] {
            let (misread, _) = in_hand(serde_json::json!({
                "runningMemory": written,
                "waitingMemory": {"said": 2, "unsaid": 0}
            }));
            assert_eq!(
                misread,
                InHand {
                    waiting_memory: Some(Memory { said: 2, unsaid: 0 }),
                    ..COUNTED
                },
                "{written} is no memory said, so it is left out alone"
            );
        }
    }

    #[test]
    fn a_queue_says_only_the_runs_in_hand_its_harness_counts() {
        let in_hand = |room: serde_json::Value| {
            let mut record = counting(KEPT_AT);
            record["room"] = room;
            said(&record.to_string().into_bytes(), KEPT_AT).and_then(|room| room.in_hand)
        };
        assert_eq!(
            in_hand(serde_json::json!({
                "vms": 1, "builds": 8,
                "running": {}, "waiting": 0,
                "runningCores": {"said": 0, "unsaid": 0}
            })),
            Some(InHand {
                running: 0,
                waiting: 0,
                cores: Cores { said: 0, unsaid: 0 },
                waiting_cores: None,
                turned_away: None,
                memory: None,
                waiting_memory: None,
            }),
            "an idle machine says none in hand, and a harness that says no cores \
             waiting and turns nothing away leaves those out"
        );
        let room = said(&older(1, KEPT_AT).to_string().into_bytes(), KEPT_AT);
        assert_eq!(
            room.map(|room| (room.takes.builds, room.in_hand)),
            Some((8, None)),
            "a harness too old to count its runs says nothing of them, which is \
             not none, and its room is read as before"
        );
        let wire = |room: serde_json::Value| {
            let mut record = counting(KEPT_AT);
            record["room"] = room;
            let room = said(&record.to_string().into_bytes(), KEPT_AT).expect("a room");
            serde_json::to_value(&room).expect("a room is json")
        };
        let old = wire(serde_json::json!({"vms": 1, "builds": 8}));
        assert_eq!(
            old.get("in_hand"),
            None,
            "so its room is said to another node by no more names than before"
        );
        let heard: Room = serde_json::from_value(old).expect("an older node's room reads");
        assert_eq!(heard.in_hand, None, "and one said so is heard to say none");
        let idle = wire(serde_json::json!({
            "vms": 1, "builds": 8,
            "running": {}, "waiting": 0,
            "runningCores": {"said": 0, "unsaid": 0}
        }));
        assert_eq!(
            idle["in_hand"],
            serde_json::json!({
                "running": 0, "waiting": 0, "cores": {"said": 0, "unsaid": 0}
            }),
            "and the parts a harness leaves out are named to no other node"
        );
        assert_eq!(
            in_hand(serde_json::json!({
                "vms": 1, "builds": 8,
                "running": {"build": 2}, "waiting": 2
            })),
            None,
            "nor is a count of runs with no cores beside it one to pack by"
        );
    }

    /// The room a record says with `part` of its room swapped for
    /// `written`, as text: what a record may hold that no value built
    /// here can, as a part named twice or a number past any count.
    fn room_with(part: &str, written: &str) -> Option<Room> {
        let mut record = counting(KEPT_AT);
        record["room"][part] = serde_json::json!("swapped");
        let record = record.to_string();
        let swapped = record.replace(&format!(r#""{part}":"swapped""#), written);
        assert_ne!(swapped, record, "the {part} is swapped");
        said(&swapped.into_bytes(), KEPT_AT)
    }

    #[test]
    fn runs_in_hand_that_are_no_counts_are_left_out_and_the_room_still_read() {
        for (part, written) in [
            ("running", r#""running":{"build":-1}"#),
            ("running", r#""running":"many""#),
            ("running", r#""running":{"build":2},"running":{"build":2}"#),
            ("waiting", r#""waiting":2.5"#),
            ("waiting", r#""waiting":1e999"#),
            ("waiting", r#""waiting":2,"waiting":2"#),
            ("runningCores", r#""runningCores":{"said":1e99,"unsaid":0}"#),
            ("runningCores", r#""runningCores":{"said":26}"#),
            ("runningCores", r#""runningCores":[26,1]"#),
        ] {
            let room = room_with(part, written).expect("a room still");
            assert_eq!(
                (room.takes, room.in_hand),
                (
                    Takes {
                        builds: 8,
                        vm_tests: 1
                    },
                    None
                ),
                "{written} is no count, so no runs in hand are said, and the room is"
            );
        }
        let without_those_waiting = InHand {
            waiting_cores: None,
            ..COUNTED
        };
        let without_those_turned_away = InHand {
            turned_away: None,
            ..COUNTED
        };
        for (part, written, left) in [
            (
                "waitingCores",
                r#""waitingCores":{"said":"8"}"#,
                without_those_waiting,
            ),
            (
                "waitingCores",
                r#""waitingCores":{"said":8}"#,
                without_those_waiting,
            ),
            (
                "waitingCores",
                r#""waitingCores":1e999"#,
                without_those_waiting,
            ),
            (
                "waitingCores",
                r#""waitingCores":{"said":8,"unsaid":1},"waitingCores":{"said":8,"unsaid":1}"#,
                without_those_waiting,
            ),
            (
                "turnedAway",
                r#""turnedAway":[3,72]"#,
                without_those_turned_away,
            ),
            (
                "turnedAway",
                r#""turnedAway":{"runs":3}"#,
                without_those_turned_away,
            ),
            (
                "turnedAway",
                r#""turnedAway":{"runs":3,"cores":-72}"#,
                without_those_turned_away,
            ),
        ] {
            assert_eq!(
                room_with(part, written).and_then(|room| room.in_hand),
                Some(left),
                "{written} is left out alone, and the rest said"
            );
        }
        let mut most = counting(KEPT_AT);
        most["room"]["running"] = serde_json::json!({"build": u32::MAX, "vm-test": 7});
        assert_eq!(
            said(&most.to_string().into_bytes(), KEPT_AT)
                .and_then(|room| room.in_hand)
                .map(|in_hand| in_hand.running),
            Some(u32::MAX),
            "kinds that sum past what a count holds say the most it holds"
        );
    }

    #[test]
    fn a_kind_of_run_named_twice_says_no_runs_in_hand_and_the_room_is_still_read() {
        let takes = Takes {
            builds: 8,
            vm_tests: 1,
        };
        for written in [
            r#""running":{"build":2,"build":1}"#,
            r#""running":{"build":2,"vm-test":1,"build":2}"#,
            r#""running":{"build":0,"build":0}"#,
            // One kind spelt two ways is one kind still.
            r#""running":{"\u0062uild":2,"build":1}"#,
        ] {
            let room = room_with("running", written).expect("a room still");
            assert_eq!(
                (room.takes, room.in_hand),
                (takes, None),
                "{written} counts one kind twice or not at all, and which nobody can \
                 tell, so no runs in hand are said, and the room is"
            );
        }
        // Summed as they are read, the kinds are held to what a map of
        // them was: each a count, in a record's own braces.
        for written in [
            r#""running":{"build":4294967296}"#,
            r#""running":{"build":"2"}"#,
            r#""running":{"build":1.5}"#,
            r#""running":{"build":null}"#,
            r#""running":{"build":{"runs":2}}"#,
            r#""running":2"#,
            r#""running":[2]"#,
            r#""running":[["build",2]]"#,
        ] {
            let room = room_with("running", written).expect("a room still");
            assert_eq!(
                (room.takes, room.in_hand),
                (takes, None),
                "{written} is no count of each kind, so no runs in hand are said"
            );
        }
        let apart = room_with("running", r#""running":{"build":2,"Build":1,"":4}"#)
            .and_then(|room| room.in_hand)
            .map(|in_hand| in_hand.running);
        assert_eq!(
            apart,
            Some(7),
            "kinds that differ by a letter's case, or one with no name, are each a kind"
        );
    }

    #[test]
    fn a_record_another_account_keeps_says_its_runs_in_hand_too() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let file = home.path().join("queue.json");
        fs::write(&file, counting(KEPT_AT).to_string()).expect("kept");
        assert_eq!(
            told(&file, KEPT_AT + 30),
            Ok(Some(Told {
                takes: Takes {
                    builds: 8,
                    vm_tests: 1,
                },
                in_hand: Some(COUNTED),
                lent: None,
                store_main_age: None,
                lacks: None,
            })),
            "what its queue would start now, and the runs it has in hand"
        );
        let mut half = counting(KEPT_AT);
        half["room"]["waiting"] = serde_json::json!("two");
        fs::write(&file, half.to_string()).expect("kept");
        assert_eq!(
            told(&file, KEPT_AT + 30),
            Ok(Some(Told {
                takes: Takes {
                    builds: 8,
                    vm_tests: 1,
                },
                in_hand: None,
                lent: None,
                store_main_age: None,
                lacks: None,
            })),
            "and one whose runs are no counts still says what it would start"
        );
        fs::write(&file, counting(KEPT_AT).to_string()).expect("kept");
        assert_eq!(
            told(&file, KEPT_AT + UNKEPT_SECONDS),
            Ok(None),
            "and neither from one nobody keeps"
        );
    }

    #[test]
    fn no_room_is_known_from_a_queue_nobody_keeps() {
        assert_eq!(
            said(&record(1, KEPT_AT), KEPT_AT + UNKEPT_SECONDS),
            None,
            "a record unwritten past its keeping says what was, not what is"
        );
        assert_eq!(
            said(&record(2, KEPT_AT), KEPT_AT),
            None,
            "a shape this doesn't read is unknown, not guessed at"
        );
        assert_eq!(said(b"{", KEPT_AT), None, "nor is a torn record");
    }

    const FELT_AT: &str = "2026-11-17T23:50:00Z";

    /// A pressure file as Linux writes it, `some` at `avg10` and its minute
    /// at half that, so each file of a kernel says a minute of its own.
    fn psi(avg10: f64) -> String {
        let avg60 = avg10 / 2.0;
        format!(
            "some avg10={avg10:.2} avg60={avg60:.2} avg300=0.50 total=123456\n\
             full avg10=0.00 avg60=0.00 avg300=0.00 total=0\n"
        )
    }

    const MEMINFO: &str = "MemTotal:       65536000 kB\n\
                           MemFree:         1000000 kB\n\
                           MemAvailable:   41943040 kB\n";

    /// A machine with a tenth of its memory free, short of it.
    const SHORT_MEMINFO: &str = "MemTotal:       65536000 kB\n\
                                 MemAvailable:    6553600 kB\n";

    #[test]
    fn a_machine_its_own_kernel_says_is_pressed_is_over_its_processors() {
        let room =
            felt_from(&psi(86.0), &psi(1.5), &psi(40.0), MEMINFO, FELT_AT).expect("room felt");
        assert_eq!(room.over, Some(vec![Limit::Cpu]));
        assert_eq!(
            room.pressure,
            Pressure {
                cpu: 86.0,
                memory: 1.5,
                io: 40.0
            }
        );
        assert_eq!(room.memory_available, 41_943_040 * 1024);
        assert_eq!(room.said_at, FELT_AT);
        assert_eq!(
            room.takes,
            Takes {
                builds: 0,
                vm_tests: 0
            },
            "a session carried is no build"
        );
        assert_eq!(room.saturated, None, "saturation is placement's to judge");
        assert_eq!(
            room.cpu_minute,
            Some(43.0),
            "and its minute is the kernel's, of its processors alone"
        );
    }

    // On a machine short of memory, as a capped lane never makes one.
    #[test]
    fn memory_stalled_past_the_line_is_over_memory() {
        let room = felt_from(&psi(90.0), &psi(12.0), &psi(0.0), SHORT_MEMINFO, FELT_AT)
            .expect("room felt");
        assert_eq!(room.over, Some(vec![Limit::Memory, Limit::Cpu]));
    }

    #[test]
    fn over_starts_at_the_lines_themselves() {
        let over = |cpu: f64, memory: f64| {
            felt_from(&psi(cpu), &psi(memory), &psi(0.0), SHORT_MEMINFO, FELT_AT)
                .and_then(|room| room.over)
                .expect("room felt")
        };
        assert_eq!(over(70.0, 0.0), vec![Limit::Cpu], "at the processor line");
        assert_eq!(over(69.99, 0.0), Vec::new(), "just under it");
        assert_eq!(over(0.0, 10.0), vec![Limit::Memory], "at the memory line");
        assert_eq!(over(0.0, 9.99), Vec::new(), "just under it");
        let free = |kib: u64| {
            let meminfo = format!("MemTotal: 1000000 kB\nMemAvailable: {kib} kB\n");
            felt_from(&psi(0.0), &psi(10.0), &psi(0.0), &meminfo, FELT_AT)
                .and_then(|room| room.over)
                .expect("room felt")
        };
        assert_eq!(free(199_999), vec![Limit::Memory], "short of memory");
        assert_eq!(free(200_000), Vec::new(), "a fifth of it free");
        assert!(
            (1.0 - crate::balance::ROOM_MEMORY - 0.2).abs() < 1e-9,
            "a fifth free is past what a machine with room may use"
        );
        let untold = felt_from(
            &psi(0.0),
            &psi(10.0),
            &psi(0.0),
            "MemAvailable: 41943040 kB\n",
            FELT_AT,
        );
        assert_eq!(
            untold.and_then(|room| room.over),
            Some(vec![Limit::Memory]),
            "a machine whose total can't be read is judged by its pressure alone"
        );
    }

    // cadence hour:crowded (13:58 Thu, 6d7031b2): a room whose one lane
    // stalled at its own memory cap, a 28 GiB `memory.high`, was judged
    // over its memory machine-wide, though most of its memory was free,
    // so it counted as crowded while another machine had room. Pressure
    // with most of the memory free is one capped part of the machine, not
    // the machine, even where that part is all that runs.
    #[test]
    fn a_lane_stalled_at_its_own_cap_leaves_its_machine_under_memory() {
        let capped = "some avg10=35.00 avg60=30.00 avg300=20.00 total=123456\n\
                      full avg10=2.00 avg60=1.50 avg300=1.00 total=1234\n";
        let room = felt_from(&psi(4.6), capped, &psi(0.0), MEMINFO, FELT_AT).expect("room felt");
        assert_eq!(room.over, Some(Vec::new()), "most of its memory free");
        let room =
            felt_from(&psi(4.6), capped, &psi(0.0), SHORT_MEMINFO, FELT_AT).expect("room felt");
        assert_eq!(
            room.over,
            Some(vec![Limit::Memory]),
            "a machine short of memory is over it"
        );
        let whole = "some avg10=35.00 avg60=30.00 avg300=20.00 total=123456\n\
                     full avg10=12.00 avg60=9.00 avg300=5.00 total=1234\n";
        let room = felt_from(&psi(4.6), whole, &psi(0.0), MEMINFO, FELT_AT).expect("room felt");
        assert_eq!(
            room.over,
            Some(Vec::new()),
            "nor every task at once, where the capped lane is all that runs"
        );
    }

    #[test]
    fn a_calm_machine_is_over_nothing() {
        let room = felt_from(&psi(4.6), &psi(0.0), &psi(2.0), MEMINFO, FELT_AT).expect("room felt");
        assert_eq!(room.over, Some(Vec::new()));
    }

    #[test]
    fn what_the_kernel_doesnt_say_is_no_room() {
        assert_eq!(
            felt_from("", &psi(0.0), &psi(0.0), MEMINFO, FELT_AT),
            None,
            "no processor pressure"
        );
        assert_eq!(
            felt_from(&psi(1.0), &psi(0.0), &psi(0.0), "MemTotal: 1 kB\n", FELT_AT),
            None,
            "no memory free"
        );
        assert_eq!(
            felt_from(&psi(1.0), "", &psi(0.0), MEMINFO, FELT_AT),
            None,
            "no memory pressure"
        );
        assert_eq!(
            felt_from(&psi(1.0), &psi(0.0), "", MEMINFO, FELT_AT),
            None,
            "no I/O pressure"
        );
        for said in ["some avg10=high\n", "some avg10=nan\n", "some avg10=inf\n"] {
            assert_eq!(
                felt_from(said, &psi(0.0), &psi(0.0), MEMINFO, FELT_AT),
                None,
                "no number in {said:?}"
            );
        }
        assert_eq!(
            felt(Path::new("/nowhere/proc"), FELT_AT),
            None,
            "no kernel's files at all, as on a Mac"
        );
        assert_eq!(
            cpu_minute(Path::new("/nowhere/proc")),
            None,
            "nor its minute"
        );
        assert_eq!(
            memory_full_minute(Path::new("/nowhere/proc")),
            None,
            "nor its memory's"
        );
        assert_eq!(
            io_full_minute(Path::new("/nowhere/proc")),
            None,
            "nor its disks'"
        );
        assert_eq!(
            stalled_over("some avg10=1.00 avg60=nan\n", "avg60="),
            None,
            "a minute that is no number is none"
        );
    }

    #[test]
    fn room_is_felt_from_the_kernels_own_files() {
        let procs = tempfile::tempdir().expect("a folder");
        fs::create_dir(procs.path().join("pressure")).expect("its pressure");
        for (name, avg10) in [("cpu", 86.0), ("memory", 0.0), ("io", 3.0)] {
            fs::write(procs.path().join("pressure").join(name), psi(avg10)).expect("written");
        }
        fs::write(procs.path().join("meminfo"), MEMINFO).expect("written");
        let room = felt(procs.path(), FELT_AT).expect("room felt");
        assert_eq!(room.over, Some(vec![Limit::Cpu]));
        assert_eq!(
            cpu_minute(procs.path()),
            Some(43.0),
            "the minute is read from the kernel's own file of its processors"
        );
        assert_eq!(
            room.memory_full_minute,
            Some(0.0),
            "and its memory's, from the kernel's full line"
        );
        fs::write(
            procs.path().join("pressure").join("memory"),
            "some avg10=9.00 avg60=7.00 avg300=2.00 total=1\n\
             full avg10=4.00 avg60=3.20 avg300=1.00 total=1\n",
        )
        .expect("written");
        assert_eq!(
            memory_full_minute(procs.path()),
            Some(3.2),
            "the minute in which all work waited on memory, not some"
        );
        assert_eq!(
            felt(procs.path(), FELT_AT).and_then(|room| room.memory_full_minute),
            Some(3.2),
            "and a room felt says it"
        );
        fs::write(
            procs.path().join("pressure").join("io"),
            "some avg10=30.00 avg60=20.00 avg300=9.00 total=1\n\
             full avg10=12.00 avg60=8.70 avg300=4.00 total=1\n",
        )
        .expect("written");
        assert_eq!(
            io_full_minute(procs.path()),
            Some(8.7),
            "the minute in which all work waited on its disks, not some"
        );
        assert_eq!(
            felt(procs.path(), FELT_AT).and_then(|room| room.io_full_minute),
            Some(8.7),
            "and a room felt says it"
        );
        fs::remove_file(procs.path().join("pressure").join("io")).expect("removed");
        assert_eq!(
            felt(procs.path(), FELT_AT),
            None,
            "a kernel that says only some of it says none"
        );
    }

    #[test]
    fn disk_pressure_is_read_of_each_group_named_and_none_of_one_saying_none() {
        let cgroups = tempfile::tempdir().expect("a temporary folder");
        for (group, full) in [("agents.slice", "2.20"), ("work/jobs.slice", "4.50")] {
            let folder = cgroups.path().join(group);
            fs::create_dir_all(&folder).expect("its group");
            fs::write(
                folder.join("io.pressure"),
                format!(
                    "some avg10=9.00 avg60=7.00 avg300=2.00 total=1\n\
                     full avg10=3.00 avg60={full} avg300=1.00 total=1\n"
                ),
            )
            .expect("written");
        }
        // A capped survey of the disks, stalled alone, in a group not named.
        fs::create_dir_all(cgroups.path().join("guard.service")).expect("its group");
        fs::write(
            cgroups.path().join("guard.service").join("io.pressure"),
            "full avg10=9.00 avg60=9.40 avg300=9.00 total=1\n",
        )
        .expect("written");
        let of = |groups: &[&str]| {
            let groups: Vec<String> = groups.iter().map(ToString::to_string).collect();
            io_full_minutes_of(cgroups.path(), &groups)
        };
        assert_eq!(
            of(&["agents.slice", "work/jobs.slice"]),
            [Some(2.2), Some(4.5)],
            "each group named, in order, never one not named"
        );
        assert_eq!(
            of(&["agents.slice", "gone.slice"]),
            [Some(2.2), None],
            "and none for a group saying none, so its reader knows which"
        );
        assert_eq!(of(&[]), [], "and nothing of no group named");
        fs::create_dir_all(cgroups.path().join("agents.slice").join("inner"))
            .expect("a group within");
        assert_eq!(
            of(&[
                "agents.slice/inner/../../guard.service",
                "/guard.service",
                "",
                "."
            ]),
            [None, None, None, None],
            "a path climbing out, rooted elsewhere, empty or the root's own says none"
        );
    }

    /// The time `seconds` after [`KEPT_AT`], as a queue writes one.
    fn after(seconds: i64) -> String {
        jiff::Timestamp::from_second(KEPT_AT + seconds)
            .expect("a time")
            .to_string()
    }

    /// [`counting`]'s record of a room lent whole to `to` until `until`,
    /// whose store's newest main is 94 minutes old.
    fn lent_to(to: &str, until: &str) -> Vec<u8> {
        let mut record = counting(KEPT_AT);
        record["room"]["lent"] = serde_json::json!({"to": to, "until": until});
        record["room"]["storeMainAge"] = serde_json::json!(5640);
        record.to_string().into_bytes()
    }

    #[test]
    fn a_kept_queue_says_who_holds_its_room_whole_and_until_when() {
        let until = after(1800);
        let room = said(&lent_to("osprey", &until), KEPT_AT + 30).expect("a room");
        assert_eq!(
            room.lent,
            Some(Lent {
                to: "osprey".to_owned(),
                until: until.clone(),
            }),
            "who borrowed it, and when the borrowing ends"
        );
        assert_eq!(
            room.in_hand,
            Some(COUNTED),
            "beside the runs it has in hand"
        );
        let on_the_wire = serde_json::to_value(&room).expect("a room is json");
        assert_eq!(
            on_the_wire["lent"],
            serde_json::json!({"to": "osprey", "until": until}),
            "said to another node by these names"
        );
        let unlent = counting(KEPT_AT).to_string().into_bytes();
        let unlent = said(&unlent, KEPT_AT + 30).expect("a room");
        assert_eq!(unlent.lent, None, "a room nobody borrowed says none");
        let on_the_wire = serde_json::to_value(&unlent).expect("a room is json");
        assert_eq!(on_the_wire.get("lent"), None, "and leaves it unwritten");
        // KEPT_AT is 04:38:18Z, so half an hour on is 06:08:18 an hour east.
        let east = lent_to("osprey", "2026-10-29T06:08:18+01:00");
        assert_eq!(
            said(&east, KEPT_AT + 30)
                .and_then(|room| room.lent)
                .map(|lent| lent.until),
            Some(until),
            "an end written by another offset is said as this node writes a time"
        );
    }

    #[test]
    fn a_borrowing_is_read_only_while_it_stands_and_plainly_named() {
        const DAY: i64 = 24 * 60 * 60;
        let now = KEPT_AT + 30;
        let lent = |to: &str, until: &str| {
            let room = said(&lent_to(to, until), now).expect("a room still");
            assert_eq!(room.in_hand, Some(COUNTED), "its runs in hand stand");
            room.lent.map(|lent| lent.to)
        };
        let osprey = Some("osprey".to_owned());
        assert_eq!(
            lent("osprey", &after(31)),
            osprey,
            "one that ends ahead stands"
        );
        assert_eq!(lent("osprey", &after(30)), None, "one ending now is past");
        assert_eq!(
            lent("osprey", &after(-600)),
            None,
            "and so is one that ended"
        );
        assert_eq!(
            lent("osprey", &after(30 + DAY)),
            osprey,
            "a day ahead is the most a queue lends its room for"
        );
        assert_eq!(
            lent("osprey", &after(31 + DAY)),
            None,
            "so one that ends later isn't a queue's own"
        );
        assert_eq!(
            lent("osprey", "soon"),
            None,
            "an end that is no time is none"
        );
        let long = "o".repeat(41);
        for name in ["", "-osprey", "os prey", "osprey\n", "ospr\u{e9}y", &long] {
            assert_eq!(
                lent(name, &after(1800)),
                None,
                "{name:?} is no borrower's name, which is shown to people"
            );
        }
        assert_eq!(
            lent(&long[1..], &after(1800)),
            Some("o".repeat(40)),
            "forty letters are one"
        );
        assert_eq!(
            lent("9R6.a_b-c", &after(1800)),
            Some("9R6.a_b-c".to_owned()),
            "and so are letters, digits, `.`, `_` and `-` from a digit on"
        );
        let whole = format!(r#""lent":{{"to":"osprey","until":"{}"}}"#, after(1800));
        assert_eq!(
            room_with("lent", &whole).and_then(|room| room.lent),
            Some(Lent {
                to: "osprey".to_owned(),
                until: after(1800),
            }),
            "written whole, it reads"
        );
        for written in [
            r#""lent":"osprey""#.to_owned(),
            r#""lent":["osprey","2026-10-29T05:08:18Z"]"#.to_owned(),
            r#""lent":{"to":"osprey"}"#.to_owned(),
            r#""lent":{"to":7,"until":"2026-10-29T05:08:18Z"}"#.to_owned(),
            format!("{whole},{whole}"),
        ] {
            let room = room_with("lent", &written).expect("a room still");
            assert_eq!(
                (room.lent, room.in_hand),
                (None, Some(COUNTED)),
                "{written} names no borrower and an end, so none is said and the rest stands"
            );
        }
    }

    #[test]
    fn a_borrowing_heard_from_another_node_is_held_to_a_plain_name_and_a_time() {
        let room = said(&lent_to("osprey", &after(1800)), KEPT_AT + 30).expect("a room");
        let heard = |to: &str, until: &str| {
            let mut told = serde_json::to_value(&room).expect("a room says itself");
            told["lent"] = serde_json::json!({"to": to, "until": until});
            let heard: Room = serde_json::from_value(told).expect("a room still");
            assert_eq!(heard.in_hand, Some(COUNTED), "its runs in hand stand");
            heard.lent
        };
        let stands = |until: &str| {
            Some(Lent {
                to: "osprey".to_owned(),
                until: until.to_owned(),
            })
        };
        assert_eq!(
            heard("osprey", &after(1800)),
            stands(&after(1800)),
            "a plain name and a time are heard as said"
        );
        let long = "o".repeat(41);
        for name in [
            "",
            "-osprey",
            "os prey",
            "osprey\n",
            "osprey\u{1b}[31m",
            "ospr\u{e9}y",
            &long,
        ] {
            assert_eq!(
                heard(name, &after(1800)),
                None,
                "{name:?} is no borrower's name, whichever node said it"
            );
        }
        assert_eq!(
            heard("osprey", "soon"),
            None,
            "an end that is no time is none, whichever node said it"
        );
        assert_eq!(
            heard("osprey", "2026-10-29T07:08:18+02:00"),
            stands("2026-10-29T05:08:18Z"),
            "the end is said as this node writes a time"
        );
        assert_eq!(
            heard("osprey", &after(-600)),
            stands(&after(-600)),
            "an end behind is heard as said: the fact is as old as its room's word, \
             and only the node that reads the record holds it to its clock"
        );
    }

    #[test]
    fn a_kept_queue_says_how_old_its_store_s_newest_main_is() {
        let room = said(&lent_to("osprey", &after(1800)), KEPT_AT + 30).expect("a room");
        assert_eq!(room.store_main_age, Some(5640), "in seconds, as written");
        let on_the_wire = serde_json::to_value(&room).expect("a room is json");
        assert_eq!(
            on_the_wire["store_main_age"],
            serde_json::json!(5640),
            "said to another node by this name"
        );
        let unread = counting(KEPT_AT).to_string().into_bytes();
        let unread = said(&unread, KEPT_AT + 30).expect("a room");
        assert_eq!(
            unread.store_main_age, None,
            "a harness that read none says none"
        );
        let on_the_wire = serde_json::to_value(&unread).expect("a room is json");
        assert_eq!(
            on_the_wire.get("store_main_age"),
            None,
            "and leaves it unwritten"
        );
        assert_eq!(
            room_with("storeMainAge", r#""storeMainAge":0"#).map(|room| room.store_main_age),
            Some(Some(0)),
            "a store that holds main's newest is none behind"
        );
        for written in [
            r#""storeMainAge":"5640""#,
            r#""storeMainAge":-1"#,
            r#""storeMainAge":56.4"#,
            r#""storeMainAge":[5640]"#,
            r#""storeMainAge":5640,"storeMainAge":5640"#,
        ] {
            let room = room_with("storeMainAge", written).expect("a room still");
            assert_eq!(
                (room.store_main_age, room.in_hand),
                (None, Some(COUNTED)),
                "{written} is no whole count of seconds, so none is said and the rest stands"
            );
        }
    }

    #[test]
    fn a_record_another_account_keeps_says_its_borrower_and_its_store_s_age_too() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let file = home.path().join("queue.json");
        fs::write(&file, lent_to("osprey", &after(60))).expect("kept");
        let takes = Takes {
            builds: 8,
            vm_tests: 1,
        };
        assert_eq!(
            told(&file, KEPT_AT + 30),
            Ok(Some(Told {
                takes,
                in_hand: Some(COUNTED),
                lent: Some(Lent {
                    to: "osprey".to_owned(),
                    until: after(60),
                }),
                store_main_age: Some(5640),
                lacks: None,
            })),
            "who holds its room whole and how old its store's main is, beside the rest"
        );
        assert_eq!(
            told(&file, KEPT_AT + 60),
            Ok(Some(Told {
                takes,
                in_hand: Some(COUNTED),
                lent: None,
                store_main_age: Some(5640),
                lacks: None,
            })),
            "and a borrowing past by the node's clock is said no longer, the record still kept"
        );
    }

    /// [`counting`]'s record of a room that says what a session started
    /// there would lack, as `written`.
    fn lacking(written: &str) -> Vec<u8> {
        let mut record = counting(KEPT_AT);
        record["room"]["lacks"] = serde_json::json!(written);
        record.to_string().into_bytes()
    }

    /// The names `named`, as a room says what it lacks.
    fn names(named: &[&str]) -> Vec<String> {
        named.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn a_kept_queue_says_what_a_session_started_there_would_lack() {
        let room = said(&lacking("tool-gateway delta"), KEPT_AT + 30).expect("a room");
        assert_eq!(
            room.lacks,
            Some(names(&["tool-gateway", "delta"])),
            "each by its name, in the order written"
        );
        assert_eq!(
            room.in_hand,
            Some(COUNTED),
            "beside the runs it has in hand"
        );
        let on_the_wire = serde_json::to_value(&room).expect("a room is json");
        assert_eq!(
            on_the_wire["lacks"],
            serde_json::json!(["tool-gateway", "delta"]),
            "said to another node as a list of names"
        );
        let fed = said(&lacking(""), KEPT_AT + 30).expect("a room");
        assert_eq!(
            fed.lacks,
            Some(names(&[])),
            "a room that says it lacks nothing lacks nothing"
        );
        assert_eq!(
            serde_json::to_value(&fed).expect("a room is json")["lacks"],
            serde_json::json!([]),
            "which it says, so it is told apart from one that says none"
        );
        let unread = counting(KEPT_AT).to_string().into_bytes();
        let unread = said(&unread, KEPT_AT + 30).expect("a room");
        assert_eq!(unread.lacks, None, "a harness too old to say it says none");
        assert_eq!(
            serde_json::to_value(&unread)
                .expect("a room is json")
                .get("lacks"),
            None,
            "and leaves it unwritten"
        );
    }

    #[test]
    fn what_a_room_lacks_is_read_only_as_plain_names() {
        let long = format!(r#""lacks":"{}""#, "d".repeat(25));
        let many = r#""lacks":"a b c d e f g h i""#;
        for written in [
            r#""lacks":["delta"]"#,
            r#""lacks":7"#,
            r#""lacks":null"#,
            r#""lacks":{"delta":true}"#,
            r#""lacks":"Delta""#,
            r#""lacks":"-delta""#,
            r#""lacks":" delta""#,
            r#""lacks":"delta ""#,
            r#""lacks":"delta  github""#,
            r#""lacks":"delta\tgithub""#,
            r#""lacks":"delta\u001b[31m""#,
            r#""lacks":"d\u00e9lta""#,
            r#""lacks":"delta delta""#,
            r#""lacks":"delta","lacks":"delta""#,
            r#""lacks":"del.ta""#,
            r#""lacks":"del_ta""#,
            r#""lacks":"del/ta""#,
            r#""lacks":"del,ta""#,
            r#""lacks":"del:ta""#,
            r#""lacks":"del=ta""#,
            r#""lacks":"deLta""#,
            r#""lacks":"github folder""#,
            long.as_str(),
            many,
        ] {
            let room = room_with("lacks", written).expect("a room still");
            assert_eq!(
                (room.lacks, room.in_hand),
                (None, Some(COUNTED)),
                "{written} is no list of plain names, so none is said and the rest stands"
            );
        }
        assert_eq!(
            room_with("lacks", r#""lacks":"a-b-""#).and_then(|room| room.lacks),
            Some(names(&["a-b-"])),
            "a `-` may end a name as it may sit within one"
        );
        let most = format!(r#""lacks":"{} b c d e f g 8""#, "a".repeat(24));
        assert_eq!(
            room_with("lacks", &most).and_then(|room| room.lacks.map(|lacks| lacks.len())),
            Some(8),
            "eight names of twenty-four letters, digits and `-` at most are read"
        );
    }

    #[test]
    fn what_a_room_lacks_heard_from_another_node_is_held_to_plain_names() {
        let room = said(&lacking("tool-gateway delta"), KEPT_AT + 30).expect("a room");
        let heard = |lacks: serde_json::Value| {
            let mut told = serde_json::to_value(&room).expect("a room says itself");
            told["lacks"] = lacks;
            let heard: Room = serde_json::from_value(told).expect("a room still");
            assert_eq!(heard.in_hand, Some(COUNTED), "its runs in hand stand");
            heard.lacks
        };
        assert_eq!(
            heard(serde_json::json!(["tool-gateway", "delta"])),
            Some(names(&["tool-gateway", "delta"])),
            "plain names are heard as said"
        );
        assert_eq!(
            heard(serde_json::json!([])),
            Some(names(&[])),
            "and none of them as none"
        );
        assert_eq!(
            heard(serde_json::Value::Null),
            None,
            "a room that says none is heard to say none"
        );
        let long = "d".repeat(25);
        for name in [
            "",
            "-delta",
            "Delta",
            "del ta",
            "delta\n",
            "delta\u{1b}[31m",
            "del.ta",
            "del_ta",
            "del/ta",
            "del,ta",
            "deLta",
            "folder",
            long.as_str(),
        ] {
            assert_eq!(
                heard(serde_json::json!(["github", name])),
                None,
                "{name:?} is no name of a thing lacked, whichever node said it"
            );
        }
        assert_eq!(
            heard(serde_json::json!(["delta", "delta"])),
            None,
            "nor is a name said twice"
        );
        assert_eq!(
            heard(serde_json::json!([
                "a", "b", "c", "d", "e", "f", "g", "h", "i"
            ])),
            None,
            "nor are more than eight"
        );
    }

    #[test]
    fn a_lacks_heard_in_a_shape_unread_says_none_and_keeps_the_rest() {
        let room = said(&lacking("tool-gateway delta"), KEPT_AT + 30).expect("a room");
        for odd in [
            serde_json::json!("tool-gateway delta"),
            serde_json::json!(7),
            serde_json::json!({"names": ["delta"]}),
            serde_json::json!(["delta", 7]),
        ] {
            let mut told = serde_json::to_value(&room).expect("a room says itself");
            told["lacks"] = odd.clone();
            let heard: Room = serde_json::from_value(told)
                .unwrap_or_else(|why| panic!("{odd} cost the room's whole record: {why}"));
            assert_eq!(
                heard.lacks, None,
                "{odd} is no list of names, so none is said"
            );
            assert_eq!(heard.in_hand, Some(COUNTED), "and its runs in hand stand");
        }
    }

    #[test]
    fn no_name_a_room_may_lack_makes_a_key_the_node_lays_itself() {
        use crate::placement::{LACKS, LACKS_FOLDER};
        let folder = LACKS_FOLDER
            .strip_prefix(LACKS)
            .expect("a key of the family");
        assert_eq!(
            lacks_misformed(&names(&[folder])),
            Some("a name kept for a key of the node's own"),
            "a room that says it lacks `{folder}` says none, since `{LACKS_FOLDER}` is \
             the refusal of a machine without a start's folder"
        );
    }

    /// The lines this thread's log holds of what a room lacks.
    fn lines_of_what_a_room_lacks() -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.contains("what a room lacks"))
            .collect()
    }

    /// How the log says what a room lacks was `said` and not read.
    fn unread_as(said: &str) -> String {
        format!(
            "what a room lacks was {said}, which this build doesn't read, so none is said \
             and the room takes work as one that says none of it"
        )
    }

    // Unread, a `lacks` lays no taint, so the room takes sessions as
    // one whose harness says none of it: a harness that wrote a list,
    // or `tool_gateway`, would believe it had said so. Each way it is
    // unread is told once and by its way alone, and the way says what
    // was wrong: too many, one twice, one too long and one the node
    // keeps are told apart from letters that aren't plain, so a
    // harness's author isn't sent looking for punctuation.
    #[test]
    fn a_lacks_said_and_not_read_is_told_to_the_log_by_its_shape_alone() {
        // What reads tells nothing, and neither does a record that
        // says none: asked first, so a line they said wrongly could
        // hide behind none already said.
        for fine in [r#""lacks":"""#, r#""lacks":"delta""#, r#""lacks":null"#] {
            let _ = room_with("lacks", fine);
        }
        let _ = said(&counting(KEPT_AT).to_string().into_bytes(), KEPT_AT + 30);
        assert_eq!(
            lines_of_what_a_room_lacks(),
            Vec::<String>::new(),
            "what reads, and a record that says none, tell nothing"
        );
        let long = format!(r#""lacks":"{}""#, "d".repeat(25));
        let mut told = Vec::new();
        for (written, how) in [
            (r#""lacks":"tool_gateway""#, "names that aren't plain"),
            (r#""lacks":["delta"]"#, "a list"),
            (r#""lacks":7"#, "a number"),
            (r#""lacks":true"#, "a yes or no"),
            (r#""lacks":{"names":"delta"}"#, "a map"),
            (r#""lacks":"delta delta""#, "a name twice"),
            (r#""lacks":"a b c d e f g h i""#, "more than eight names"),
            (long.as_str(), "a name of more than twenty-four letters"),
            (
                r#""lacks":"github folder""#,
                "a name kept for a key of the node's own",
            ),
            (
                r#""lacks":"delta","lacks":"delta""#,
                "a part that doesn't read",
            ),
        ] {
            assert_eq!(
                room_with("lacks", written).and_then(|room| room.lacks),
                None
            );
            told.push(unread_as(&format!("said as {how}")));
            assert_eq!(
                lines_of_what_a_room_lacks(),
                told,
                "{written} is told as {how}, and never the words, which are a session's \
                 to write"
            );
        }
        // Each way is said once, whatever the words: the same again,
        // and other words unread the same way, add no line.
        for again in [
            r#""lacks":"tool_gateway""#,
            r#""lacks":"Git Hub""#,
            r#""lacks":["github", "delta"]"#,
        ] {
            let _ = room_with("lacks", again);
        }
        assert_eq!(
            lines_of_what_a_room_lacks(),
            told,
            "a way already told is told no more"
        );
    }

    // Our council on what a room lacks (2026-12-07): telling each way
    // apart made sixteen of them, ten of a record and six heard, over
    // one list of eight lines an hour, so the ninth told in an hour
    // was dropped unsaid, and an unread `lacks` has no other sign.
    // Each has its line, whatever was told before it.
    #[test]
    fn every_way_a_lacks_goes_unread_has_its_line_in_the_one_hour() {
        let room = said(&lacking("delta"), KEPT_AT + 30).expect("a room");
        let hears = |lacks: serde_json::Value| {
            let mut told = serde_json::to_value(&room).expect("a room says itself");
            told["lacks"] = lacks;
            let heard: Room = serde_json::from_value(told).expect("a room still");
            heard.lacks
        };
        let long = "d".repeat(25);
        let mut told = Vec::new();
        let (mut heard_as, mut said_as) = (Vec::new(), Vec::new());
        for (heard, how) in [
            (
                serde_json::json!(["delta", "Git Hub"]),
                "names that aren't plain",
            ),
            (serde_json::json!(7), "what is no list of names"),
            (serde_json::json!(["delta", "delta"]), "a name twice"),
            (
                serde_json::json!(["a", "b", "c", "d", "e", "f", "g", "h", "i"]),
                "more than eight names",
            ),
            (
                serde_json::json!([long]),
                "a name of more than twenty-four letters",
            ),
            (
                serde_json::json!(["folder"]),
                "a name kept for a key of the node's own",
            ),
        ] {
            assert_eq!(hears(heard), None);
            told.push(unread_as(&format!("heard from another node as {how}")));
            heard_as.push(how);
        }
        let long = format!(r#""lacks":"{long}""#);
        for (written, how) in [
            (r#""lacks":"tool_gateway""#, "names that aren't plain"),
            (r#""lacks":["delta"]"#, "a list"),
            (r#""lacks":7"#, "a number"),
            (r#""lacks":true"#, "a yes or no"),
            (r#""lacks":{"names":"delta"}"#, "a map"),
            (r#""lacks":"delta delta""#, "a name twice"),
            (r#""lacks":"a b c d e f g h i""#, "more than eight names"),
            (long.as_str(), "a name of more than twenty-four letters"),
            (
                r#""lacks":"github folder""#,
                "a name kept for a key of the node's own",
            ),
            (
                r#""lacks":"delta","lacks":"delta""#,
                "a part that doesn't read",
            ),
        ] {
            assert_eq!(
                room_with("lacks", written).and_then(|room| room.lacks),
                None
            );
            told.push(unread_as(&format!("said as {how}")));
            said_as.push(how);
        }
        assert_eq!(told.len(), LACKS_UNREAD_WAYS, "the ways there are");
        // And the ways tried are the ways the build keeps, each once,
        // so a way added there with no case here fails this.
        let kept = |alone: &[&'static str]| {
            let mut ways: Vec<&str> = MISFORMED.iter().chain(alone).copied().collect();
            ways.sort_unstable();
            ways
        };
        heard_as.sort_unstable();
        said_as.sort_unstable();
        assert_eq!(heard_as, kept(&UNREAD_HEARD), "each way heard is tried");
        assert_eq!(said_as, kept(&UNREAD_SAID), "each way said is tried");
        assert_eq!(
            lines_of_what_a_room_lacks(),
            told,
            "each way is told, the sixteenth as the first"
        );
    }

    #[test]
    fn a_lacks_heard_and_not_read_is_told_to_the_log_by_its_shape_alone() {
        let room = said(&lacking("delta"), KEPT_AT + 30).expect("a room");
        let hears = |lacks: serde_json::Value| {
            let mut told = serde_json::to_value(&room).expect("a room says itself");
            told["lacks"] = lacks;
            let heard: Room = serde_json::from_value(told).expect("a room still");
            heard.lacks
        };
        assert_eq!(hears(serde_json::Value::Null), None);
        assert_eq!(hears(serde_json::json!(["delta"])), Some(names(&["delta"])));
        assert_eq!(hears(serde_json::json!([])), Some(names(&[])));
        assert_eq!(
            lines_of_what_a_room_lacks(),
            Vec::<String>::new(),
            "a room heard to say none, and names that read, tell nothing"
        );
        let mut told = Vec::new();
        for (heard, how) in [
            (
                serde_json::json!(["delta", "Git Hub"]),
                "names that aren't plain",
            ),
            (serde_json::json!(7), "what is no list of names"),
            (serde_json::json!(["delta", "delta"]), "a name twice"),
        ] {
            assert_eq!(hears(heard.clone()), None);
            told.push(unread_as(&format!("heard from another node as {how}")));
            assert_eq!(
                lines_of_what_a_room_lacks(),
                told,
                "{heard} is told as {how}"
            );
        }
        assert_eq!(hears(serde_json::json!(["delta", 7])), None);
        assert_eq!(hears(serde_json::json!("delta")), None);
        assert_eq!(
            lines_of_what_a_room_lacks(),
            told,
            "what is no list of names is told once, whatever it is"
        );
    }

    #[test]
    fn a_record_another_account_keeps_says_what_a_session_there_would_lack_too() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let file = home.path().join("queue.json");
        fs::write(&file, lacking("github")).expect("kept");
        assert_eq!(
            told(&file, KEPT_AT + 30).map(|told| told.and_then(|told| told.lacks)),
            Ok(Some(names(&["github"]))),
            "what a session there would lack, beside the rest"
        );
    }

    // The last hole in placement's order of work (2026-12-11): a room
    // whose node is told of a queue's record that isn't there, can't
    // be read or wasn't kept said none of what a session started there
    // would lack, as a room whose harness says none of it does, and
    // nothing a node heard told the two apart.
    #[test]
    fn why_a_room_leaves_its_lacks_unsaid_is_heard_only_as_one_plain_line() {
        let room = said(&lacking("delta"), KEPT_AT + 30).expect("a room");
        let heard = |unsaid: serde_json::Value| {
            let mut told = serde_json::to_value(&room).expect("a room says itself");
            told["lacks_unsaid"] = unsaid.clone();
            let heard: Room = serde_json::from_value(told)
                .unwrap_or_else(|why| panic!("{unsaid} cost the room's whole record: {why}"));
            assert_eq!(heard.in_hand, Some(COUNTED), "its runs in hand stand");
            let passed_on = serde_json::to_value(&heard).expect("a room says itself");
            passed_on["lacks_unsaid"].clone()
        };
        let word = "its queue's record isn't there: no queue keeps it yet";
        assert_eq!(
            heard(serde_json::json!(word)),
            serde_json::json!(word),
            "one plain line is heard as said, and passed on so"
        );
        let longest = format!("its queue's record {}", "\u{e9}".repeat(141));
        assert_eq!(longest.chars().count(), 160, "the bound itself");
        assert_eq!(
            heard(serde_json::json!(longest)),
            serde_json::json!(longest),
            "a hundred and sixty characters are, whatever bytes they take"
        );
        for odd in [
            serde_json::json!(""),
            serde_json::json!("\u{e9}".repeat(161)),
            serde_json::json!("two\nlines"),
            serde_json::json!("a return\rover it"),
            serde_json::json!("a bell\u{7}"),
            serde_json::json!("\u{1b}[31mred"),
            serde_json::json!("a line\u{2028}parted"),
            serde_json::json!("a paragraph\u{2029}parted"),
            serde_json::json!(7),
            serde_json::json!(true),
            serde_json::json!(["its queue's record isn't there"]),
            serde_json::json!({"why": "its queue's record isn't there"}),
            serde_json::Value::Null,
        ] {
            assert_eq!(
                heard(odd.clone()),
                serde_json::Value::Null,
                "{odd} is no one line of a hundred and sixty characters, so none is \
                 said, whichever node said it"
            );
        }
    }

    /// The marks that turn the way a line reads: Unicode's embeddings,
    /// overrides and isolates, with what ends each.
    const TURNS: [char; 9] = [
        '\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}',
        '\u{2068}', '\u{2069}',
    ];

    /// What a node that heard `unsaid` as a room's `lacks_unsaid`
    /// passes on as that room's, the rest of the room standing.
    fn passed_on(unsaid: &str) -> serde_json::Value {
        let room = said(&lacking("delta"), KEPT_AT + 30).expect("a room");
        let mut told = serde_json::to_value(&room).expect("a room says itself");
        told["lacks_unsaid"] = serde_json::json!(unsaid);
        let heard: Room = serde_json::from_value(told)
            .unwrap_or_else(|why| panic!("{unsaid:?} cost the room's whole record: {why}"));
        assert_eq!(heard.in_hand, Some(COUNTED), "its runs in hand stand");
        serde_json::to_value(&heard).expect("a room says itself")["lacks_unsaid"].clone()
    }

    // A node heard any one line of a hundred and sixty characters as
    // a room's own word and passed it on (2026-12-11), so a room could
    // be said to say what no node says of one; and a mark that turns
    // the way a line reads went through, so what a terminal showed of
    // it could read in another order than it was said in.
    #[test]
    fn a_why_no_node_says_of_a_room_is_none_said_where_it_is_heard() {
        for odd in [
            "the harness here says none of it".to_owned(),
            "Its queue's record isn't there".to_owned(),
            " its queue's record isn't there".to_owned(),
            "its queue's record".to_owned(),
            "its queues record isn't there".to_owned(),
            "\u{e9}".repeat(160),
        ] {
            assert_eq!(
                passed_on(&odd),
                serde_json::Value::Null,
                "{odd:?} opens as no word a node says of a room, so none is said"
            );
        }
        for turn in TURNS {
            let turned = format!("its queue's record isn't {turn}there");
            assert_eq!(
                passed_on(&turned),
                serde_json::Value::Null,
                "{turned:?} holds a mark that turns the way its line reads, so none is said"
            );
        }
    }

    // A fault's words are its reader's and the system's, and may name
    // a folder: a mark in one that turns the way a line reads was said
    // on as part of the room's word (2026-12-11). A node that hears no
    // such word must say none, or what it said would go unheard.
    #[test]
    fn a_fault_is_said_without_a_mark_that_turns_the_way_its_line_reads() {
        let queue = Path::new("/run/queue/told.json");
        for turn in TURNS {
            let fault = format!("/run/queue/told.json can't be read: {turn}dab{turn} at line 1");
            assert_eq!(
                lacks_unsaid(queue, &Err(fault)).as_deref(),
                Some("its queue's record can't be read: dab at line 1"),
                "{turn:?} is left out and the rest of the fault is said"
            );
        }
    }

    // What a node says of its room every node must hear: each word of
    // why its lacks go unsaid, as the record's reader words it, and a
    // fault past the bound cut there.
    #[test]
    fn every_why_a_node_says_of_its_room_is_one_a_node_hears() {
        let home = tempfile::tempdir().expect("a temporary folder");
        let queue = home.path().join("told.json");
        let at = queue.display();
        let missing = told(&queue, KEPT_AT).expect_err("no record is there");
        assert!(
            missing.contains("isn't there"),
            "as its reader says it: {missing}"
        );
        for read in [
            Ok(None),
            Err(missing),
            Err(format!("{at} can't be read: it is no plain file")),
            Err(format!(
                "{at} is no queue's record: it stops reading as one at line 1, column 1"
            )),
            Err(format!("{at} is of shape 9, and this node reads shape 1")),
            Err(format!("{at} can't be read: {}", "x".repeat(400))),
            Err("y".repeat(400)),
        ] {
            let word = lacks_unsaid(&queue, &read).expect("a record that says nothing has a why");
            assert!(
                word.chars().count() <= 160 && !word.contains("told.json"),
                "{word:?} is cut at the bound and leaves the record's path out"
            );
            assert_eq!(
                passed_on(&word),
                serde_json::json!(word),
                "what a node says of its room is heard as said"
            );
        }
        assert_eq!(
            lacks_unsaid(&queue, &Err("y".repeat(400))),
            Some(format!("its queue's record {}", "y".repeat(141))),
            "a fault past the bound is cut at a hundred and sixty characters"
        );
    }

    // What a node holds a heard word to is its opening, its length
    // and its letters, and no more. So a word that opens as a node's
    // does and says what no node would is heard still, the opening
    // alone is a why, and the lone marks that lean a line's order
    // without turning a run of it (U+200E, U+200F, U+061C) pass, said
    // and heard. Each is known and pinned, so a change to any is seen.
    #[test]
    fn a_heard_why_is_held_to_its_opening_its_length_and_its_letters_alone() {
        for word in [
            "its queue's record is whole and its room lacks nothing",
            "its queue's record ",
            "its queue's record isn't \u{200e}there",
            "its queue's record isn't \u{200f}there",
            "its queue's record isn't \u{61c}there",
        ] {
            assert_eq!(
                passed_on(word),
                serde_json::json!(word),
                "{word:?} opens as a node's word does, so it is heard as said"
            );
        }
        let queue = Path::new("/run/queue/told.json");
        let fault = "/run/queue/told.json can't be read: \u{200e}dab\u{200f}\u{61c} at line 1";
        assert_eq!(
            lacks_unsaid(queue, &Err(fault.to_owned())).as_deref(),
            Some("its queue's record can't be read: \u{200e}dab\u{200f}\u{61c} at line 1"),
            "a fault's lone marks are said on with it"
        );
    }

    // A node older than the word hears it from one that says it, and
    // a later build may say it otherwise: what this build doesn't
    // read of it must cost the room nothing else.
    #[test]
    fn a_word_of_lacks_unsaid_this_build_may_not_read_costs_the_room_nothing_else() {
        let room = said(&lacking("delta"), KEPT_AT + 30).expect("a room");
        for word in [
            serde_json::json!("its queue's record isn't there"),
            serde_json::json!("x".repeat(100_000)),
            serde_json::json!("two\nlines"),
            serde_json::json!(7),
            serde_json::json!(["its queue's record isn't there"]),
            serde_json::json!({"why": "its queue's record isn't there"}),
            serde_json::Value::Null,
        ] {
            let mut told = serde_json::to_value(&room).expect("a room says itself");
            told["lacks_unsaid"] = word.clone();
            let heard: Room = serde_json::from_value(told)
                .unwrap_or_else(|why| panic!("{word} cost the room's whole record: {why}"));
            assert_eq!(
                (heard.in_hand, heard.lacks, heard.takes, heard.said_at),
                (
                    Some(COUNTED),
                    Some(names(&["delta"])),
                    room.takes,
                    room.said_at.clone()
                ),
                "the rest of the room is read as said, whatever {word} is to this build"
            );
        }
    }
}
