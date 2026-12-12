//! What a machine's own configuration says of it: what can't be measured
//! from the machine, such as the networks work there reaches, what it
//! refuses, how many processors it is given where it shows more, or when
//! it leaves. Only the machine's built configuration declares it, as a
//! file it writes where every end of a link on the machine finds it;
//! nothing said at run time changes it, but the one line a file beside
//! it says ([`CARRY_TAKES`]). A machine whose configuration says
//! nothing, or says it in a shape this build doesn't read, declares
//! nothing known, never a guess.
//!
//! A refusal is a taint, as a cluster scheduler's are: work goes where
//! no taint it doesn't tolerate applies, and the machine itself enforces
//! it, since what is said here only saves work a trip.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::guarded::Guarded;
use crate::hold::start::Kit;
use crate::placement::Need;

#[cfg(test)]
mod keeper;

/// Whether a machine is kept: never software's to drain or stop. Said
/// as `true`; nothing is said of one that isn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kept {
    /// It isn't, as one that says nothing of it.
    #[default]
    No,
    /// It is.
    Yes,
}

impl Kept {
    /// Whether it isn't, as one that says nothing of it, so nothing is
    /// said of it.
    #[must_use]
    pub fn is_unkept(&self) -> bool {
        *self == Self::No
    }
}

impl Serialize for Kept {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bool(*self == Self::Yes)
    }
}

/// Kept in every shape but `false` and nothing at all: a word this
/// build doesn't read, as a later build may write, keeps a machine no
/// less, since read as unkept it is a machine drained that was to stay.
impl<'de> Deserialize<'de> for Kept {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        Ok(match said {
            serde_json::Value::Bool(false) | serde_json::Value::Null => Self::No,
            _ => Self::Yes,
        })
    }
}

/// Whether a carried session starts on a machine a provider's link
/// lent. Said as `true`; nothing is said of one where none does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartsCarried {
    /// None does, as on one that says nothing of it.
    #[default]
    No,
    /// One does: its launcher makes a carry's arrival a session.
    Yes,
}

impl StartsCarried {
    /// Whether none does, as on one that says nothing of it, so
    /// nothing is said of it.
    #[must_use]
    pub fn is_none(&self) -> bool {
        *self == Self::No
    }
}

impl Serialize for StartsCarried {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bool(*self == Self::Yes)
    }
}

/// Started in no shape but `true`: a word this build doesn't read, as
/// a later build may write, starts none, since read as starting it is
/// a session carried to where it ends and starts nowhere.
impl<'de> Deserialize<'de> for StartsCarried {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        Ok(match said {
            serde_json::Value::Bool(true) => Self::Yes,
            _ => Self::No,
        })
    }
}

/// Whether the launcher a room declares for its fence makes a
/// carry's arrival a session where a room beside asks it. Said as
/// `true`; nothing is said of one where it doesn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArrivesFenced {
    /// It doesn't, as on one that says nothing of it.
    #[default]
    No,
    /// It does.
    Yes,
}

impl ArrivesFenced {
    /// Whether it doesn't, as on one that says nothing of it, so
    /// nothing is said of it.
    #[must_use]
    pub fn is_none(&self) -> bool {
        *self == Self::No
    }
}

impl Serialize for ArrivesFenced {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_bool(*self == Self::Yes)
    }
}

/// Said in no shape but `true`: a word this build doesn't read, as a
/// later build may write, says none, since read as said it is a seat
/// carried to where it ends and starts nowhere; and all else the
/// machine declares is still read.
impl<'de> Deserialize<'de> for ArrivesFenced {
    fn deserialize<D: serde::Deserializer<'de>>(said: D) -> Result<Self, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        Ok(match said {
            serde_json::Value::Bool(true) => Self::Yes,
            _ => Self::No,
        })
    }
}

/// What a machine's configuration says of it. Tests alone have a
/// default, declaring nothing at all: no reach, no taints, no fence,
/// which as a real machine's word would read as looser ground.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(Default))]
pub struct Declared {
    /// The networks work there always reaches, such as `internet`.
    pub reach: Vec<String>,
    /// The networks work there reaches only some of the time, such as a
    /// laptop's `home`, each reached while its probe answers.
    /// A probe of a kind this build doesn't know is kept as it was said
    /// ([`Probe::Other`]), so its network keeps its name.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "probes_as_said"
    )]
    pub probes: BTreeMap<String, Probe>,
    /// What a session held there outlives. A word this build doesn't
    /// know is left out of what is read ([`outlives_known_here`]).
    #[serde(deserialize_with = "outlives_known_here")]
    pub outlives: Vec<Outlives>,
    /// Whether work there costs money.
    pub costs_money: bool,
    /// What it refuses, or would rather not take.
    pub taints: Vec<Taint>,
    /// How many processors work there may use, where the machine shows more
    /// than it is given, as a virtual machine held to a share of its host
    /// does; the processors it lists where it says nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cores: Option<u32>,
    /// How many sessions it holds at most, where its room would run short
    /// before its pressure showed it, as a small virtual machine with one
    /// worker home: a machine holding as many takes no more starts. Any
    /// number where it says none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions_at_most: Option<u32>,
    /// The command an agent session starts with there, by realm, such as
    /// `pi` in one and `pi-claude` in another, for whatever starts one.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub agents: BTreeMap<String, String>,
    /// When it leaves the realm, as a machine lent for a while does: it
    /// takes no work that would outlast it, and once it has left, it is
    /// no longer one of the realm's machines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaves_at: Option<jiff::Timestamp>,
    /// The machine it runs within, as a virtual machine runs in its host,
    /// whose power and room it has as its own (`within`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<Within>,
    /// The machines that run within it, each told its power and room.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hosts: Vec<Within>,
    /// The fences an agent session runs in there, by kind, each with the
    /// doors it opens; unknown where it says none, or says it in a shape
    /// this build doesn't read, so a carry ordered there is refused.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "fence_or_none"
    )]
    pub fence: Option<BTreeMap<Kind, Doors>>,
    /// Whether pi there lays its own fence round each command it runs,
    /// as a Mac's pi can once it lays a sandbox profile round each, so a
    /// held start leaves pi to fence itself rather than starting it
    /// within the launcher, where it can't reach its own state.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pi_fences_itself: bool,
    /// Whether, as a worker, it takes carried sessions: a machine made to
    /// take load off the person's own, whose configuration lets a carry
    /// bring a session there with its quest. A worker saying nothing takes
    /// none, and one of the person's own machines takes them either way.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub takes_carries: bool,
    /// Whether, where a provider's link lent it, a carried session
    /// starts there: its launcher makes a carry's arrival a session, as
    /// a room's does once it reads one. A lent machine saying nothing is
    /// carried none, since a session carried there would end where it
    /// ran and start nowhere.
    #[serde(default, skip_serializing_if = "StartsCarried::is_none")]
    pub starts_carried: StartsCarried,
    /// Whether the launcher it declares for a fence makes a carry's
    /// arrival a session where a room beside asks it, as an agent's
    /// start in that fence: said by whoever sets what the machine
    /// declares, only together with a launcher that does. A room
    /// saying nothing is carried no seat from a room beside, since
    /// one whose launcher ran the arrival as any fenced command
    /// ended its session where it ran and started none (10 December
    /// 2026).
    #[serde(default, skip_serializing_if = "ArrivesFenced::is_none")]
    pub arrives_fenced: ArrivesFenced,
    /// Whether it is kept: never software's to drain or stop, as the
    /// machine a realm's builds are signed on, or one holding work no
    /// other machine can take.
    #[serde(default, skip_serializing_if = "Kept::is_unkept")]
    pub kept: Kept,
    /// The basin it is one of, as each cell a basin makes says it, so a
    /// map can draw the basin once rather than every cell in it; none
    /// where it is no basin's, or says it in any shape but a name. It is
    /// the cell's own word, so it is only ever drawn, never weighed.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "basin_or_none"
    )]
    pub basin: Option<String>,
    /// How lightly it is kept loaded, where it is a machine the person
    /// works at that the realm's other machines take new work from first:
    /// it ranks after every other machine heard lately with room, and past
    /// its ceiling after every machine heard lately. None where it is
    /// ranked as any machine is; a ceiling in another shape than this
    /// build reads holds it no less, as [`Lively`] reads one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept_lively: Option<Lively>,
    /// What work begun here needs wherever placement sends it, by where
    /// it begins or what it names, as work in a checkout only some
    /// machines can work in needs a network only they reach. A rule not
    /// in the shape this build reads is left out, never the others or the
    /// rest of what's declared, so a link's end reading another machine's
    /// facts keeps the link.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "rules_read"
    )]
    pub needs_in: Vec<NeedsIn>,
    /// What work begun here would rather a machine were, and where it
    /// then begins, by where it begins or what it names, as new work on a
    /// shared repository goes before all to the machines that can bear
    /// it, beginning where each has that repository rather than in a tree
    /// only this machine holds. A rule is only a preference: work no such
    /// machine takes goes where placement chooses, as any work does. One
    /// not in the shape this build reads is left out, as with `needs_in`.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "preferences_read"
    )]
    pub prefers_in: Vec<PrefersIn>,
    /// How a start here cuts a tree of its own for the zone it carries
    /// ([`crate::wire::Start::zone`]); none where it cuts none, and where
    /// it says so in a shape this build doesn't read.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "trees_or_none"
    )]
    pub trees: Option<Trees>,
    /// What the program that lays a carried session's work down there
    /// says it takes, the one line it printed, as whoever laid that
    /// program wrote it: in a file named [`CARRY_TAKES`] beside the
    /// configuration, which stands over a word here, so it may be
    /// written again as that program changes with nothing else touched.
    /// A node that orders a carry there copies it to the session it
    /// tells, whose harness judges by it whether its tree is taken
    /// there before it leaves. None where neither says a line as
    /// [`carry_takes_read`] reads one, and where a file stands beside
    /// it that says none, which spoils only it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "carry_takes_or_none"
    )]
    pub carry_takes: Option<String>,
}

/// The name of the file beside a machine's configuration that says
/// what the program laying a carried session's work down there takes
/// ([`Declared::carry_takes`]).
pub const CARRY_TAKES: &str = "takes";

/// The longest line read as what such a program takes, the most the
/// harness that judges by it reads.
pub const CARRY_TAKES_LONGEST: usize = 400;

/// `said` as what such a program takes: one line, its ends trimmed,
/// with something in it, [`CARRY_TAKES_LONGEST`] bytes at most and no
/// character that ends a line or steers how one shows ([`escaped`]);
/// none otherwise.
#[must_use]
pub fn carry_takes_read(said: &str) -> Option<String> {
    carry_takes_line(said).ok()
}

/// `said` as [`carry_takes_read`] reads it, or why it is no such
/// line, as the log says it of a file that holds it.
fn carry_takes_line(said: &str) -> Result<String, String> {
    let line = said.trim();
    if line.is_empty() {
        return Err("holds no line".to_owned());
    }
    if line.contains('\n') {
        return Err("holds more than one line".to_owned());
    }
    if line.len() > CARRY_TAKES_LONGEST {
        return Err(format!("holds a line past {CARRY_TAKES_LONGEST} bytes"));
    }
    if line.chars().any(escaped) {
        return Err("holds a character that ends a line or steers how one shows".to_owned());
    }
    Ok(line.to_owned())
}

/// What such a program takes as declared, or none where it is no line
/// as [`carry_takes_read`] reads one, which spoils only it, never the
/// rest of what's declared.
fn carry_takes_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<String>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|takes| takes.as_str().and_then(carry_takes_read)))
}

/// The most bytes the file named [`CARRY_TAKES`] holds: a line of the
/// most and its end, as a line feed alone or after a carriage return.
const CARRY_TAKES_FILE_MOST: usize = CARRY_TAKES_LONGEST + 2;

/// What the file `beside`, named [`CARRY_TAKES`] beside a
/// configuration, says: none where no file stands there, its line
/// where it holds one as [`carry_takes_read`] reads it, and otherwise
/// why it says none. It is opened without following a link or waiting
/// on a pipe, and read one byte past the most it may hold and no
/// further, since the node reads it at each measuring: a longer file
/// is no line whatever its opening reads as.
fn carry_takes_beside(beside: &Path) -> Option<Result<String, String>> {
    use rustix::fs::{Mode, OFlags};

    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    match rustix::fs::open(beside, flags, Mode::empty()) {
        Ok(opened) => Some(carry_takes_within(fs::File::from(opened))),
        Err(rustix::io::Errno::NOENT) => None,
        // What a link named last is opened as, where none is followed.
        Err(rustix::io::Errno::LOOP | rustix::io::Errno::MLINK) => {
            Some(Err("is a link, which is never followed".to_owned()))
        }
        Err(error) => Some(Err(format!(
            "can't be opened as a file of its own: {}",
            io::Error::from(error)
        ))),
    }
}

/// The line `opened` holds, the file [`carry_takes_beside`] opened, or
/// why it holds none.
fn carry_takes_within(opened: fs::File) -> Result<String, String> {
    use std::io::Read as _;

    if !opened.metadata().is_ok_and(|kind| kind.is_file()) {
        return Err("is no plain file".to_owned());
    }
    let mut said = Vec::new();
    let past = u64::try_from(CARRY_TAKES_FILE_MOST + 1).unwrap_or(u64::MAX);
    opened
        .take(past)
        .read_to_end(&mut said)
        .map_err(|error| format!("can't be read: {error}"))?;
    if said.len() > CARRY_TAKES_FILE_MOST {
        return Err(format!(
            "runs past the {CARRY_TAKES_FILE_MOST} bytes a line of it may"
        ));
    }
    let said =
        std::str::from_utf8(&said).map_err(|_| "holds bytes that are no UTF-8".to_owned())?;
    carry_takes_line(said)
}

/// How long a file named [`CARRY_TAKES`] that goes on saying no
/// line for the one reason is left unsaid before the log is told of
/// it again. A node reads the file several times a minute and its
/// log is kept only so long, so one line at the fault's start is in
/// time gone from it while the fault stands, and a line lost while
/// the log couldn't be written was never said at all; an hour
/// leaves a day's log two dozen of them at most.
const TAKES_FAULT_SAID_EVERY: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// What this process last told the log of a file named
/// [`CARRY_TAKES`] that says no line ([`takes_fault_told`]).
struct TakesFault {
    /// The file.
    beside: PathBuf,
    /// What the log was told of it, word for word.
    fault: String,
    /// When it was last told.
    said: tokio::time::Instant,
    /// How many readings found the same since and said nothing.
    unsaid: u64,
}

#[cfg(not(test))]
static TAKES_FAULT: std::sync::Mutex<Option<TakesFault>> = std::sync::Mutex::new(None);

#[cfg(test)]
thread_local! {
    /// As a process's, kept by a test's thread for itself, as it keeps
    /// its lines, so no test spends what another counts on.
    static TAKES_FAULT: std::cell::RefCell<Option<TakesFault>> =
        const { std::cell::RefCell::new(None) };
}

/// What `look` makes of what this process last told the log of such
/// a file, held for as long as it looks: a reading reads the file and
/// says its word of it as one step, so none says a fault after a
/// later reading found it mended.
fn takes_fault_kept<R>(look: impl FnOnce(&mut Option<TakesFault>) -> R) -> R {
    #[cfg(not(test))]
    return look(
        &mut TAKES_FAULT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    #[cfg(test)]
    TAKES_FAULT.with_borrow_mut(look)
}

/// What the log is to be told of the file `beside`, named
/// [`CARRY_TAKES`], which this reading at `now` found to say `read`
/// ([`carry_takes_beside`]), by what was `kept` of the last telling.
/// A fault is told where the reading before said no such thing or
/// another; while it stands for the one reason, again once
/// [`TAKES_FAULT_SAID_EVERY`] has passed since it was told, with how
/// many readings found it between; and its end is told once, as a
/// line read again or as no file standing. It keeps one
/// configuration's, as a process reads one: what another's file
/// reads as ends nothing kept of this one.
fn takes_fault_told(
    kept: &mut Option<TakesFault>,
    beside: &Path,
    read: Option<&Result<String, String>>,
    now: tokio::time::Instant,
) -> Option<String> {
    let Some(Err(why)) = read else {
        kept.take_if(|told| told.beside == beside)?;
        return Some(match read {
            Some(_) => format!("{} reads as a line again", beside.display()),
            None => format!(
                "{} no longer stands, so nothing of it is read",
                beside.display()
            ),
        });
    };
    let fault = format!(
        "{} {why}, so this machine says nothing of what a carry's program takes here",
        beside.display()
    );
    match kept {
        Some(told) if told.fault == fault => {
            if now.saturating_duration_since(told.said) < TAKES_FAULT_SAID_EVERY {
                told.unsaid = told.unsaid.saturating_add(1);
                return None;
            }
            let readings = if told.unsaid == 1 {
                "reading"
            } else {
                "readings"
            };
            let again = format!(
                "{fault}, as {} {readings} since this was last said found too",
                told.unsaid
            );
            told.said = now;
            told.unsaid = 0;
            Some(again)
        }
        _ => {
            *kept = Some(TakesFault {
                beside: beside.to_owned(),
                fault: fault.clone(),
                said: now,
                unsaid: 0,
            });
            Some(fault)
        }
    }
}

/// How a start cuts a tree of its own here ([`Declared::trees`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trees {
    /// The program that cuts one, a whole path: run as `CUT NAME ZONE`
    /// as the session's account, within its launcher, in the folder the
    /// start begins in, it cuts a tree called `NAME` with `ZONE` checked
    /// out and prints the folder to begin in alone; or ends non-zero,
    /// saying why, and the start begins where it would have, but for
    /// a strict one left in its sessions' home, which runs no command.
    pub cut: PathBuf,
    /// The program that makes a sprout's own folder, a whole path,
    /// where this machine's launcher runs its sessions as another
    /// account than the node's, whose home the node can't write: run
    /// as `OWN NAME` as the session's account, within its launcher, it
    /// makes the folder `NAME` under that account's
    /// [`crate::sprout::OWN_ROOT`], closed to every other account,
    /// and prints the whole folder alone; or ends non-zero, saying
    /// why, and the start begins in that account's home, as it does
    /// where none is declared. One that is no whole path is left out,
    /// and spoils nothing else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own: Option<PathBuf>,
}

/// The ceiling a machine kept lively ([`Declared::kept_lively`]) holds its
/// load to: past any part, it counts as past its room, so work goes to
/// any other machine heard lately before it. Each part is read on its
/// own, and one not in the shape this build reads is read as strictly as
/// it can bear, said on the node's log with why, so a misshapen part
/// holds the machine to more, never to less, and never spoils another:
/// a number not whole is rounded the strict way, and anything else, as a
/// number out of range or words, is read as strictly as that part can
/// be. A ceiling that isn't a map of its parts is held whole that way.
#[derive(Debug, Clone, Eq, Serialize, Deserialize)]
#[serde(from = "serde_json::Value")]
pub struct Lively {
    /// The processor pressure it stays at or under, in percent of the
    /// last minute in which some work waited on a processor, machine-wide
    /// (its room's `cpu_minute`), or of the last ten seconds where its
    /// room says no minute; 0, the strictest, where it names none.
    pub cpu: u32,
    /// The memory it keeps available at least, in bytes; none where it
    /// keeps no more than any machine does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_available: Option<u64>,
    /// The memory pressure it stays at or under, in percent of the last
    /// minute in which all work at once waited on memory, machine-wide
    /// (its room's `memory_full_minute`), as a whole percent; none where
    /// it holds to no such ceiling. A room that says no such minute is
    /// never past it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory_full: Option<u32>,
    /// The disk pressure it stays at or under, in percent of the last
    /// minute in which all work at once waited on its disks, machine-wide
    /// or in the groups of `io_full_from` (its room's `io_full_minute`),
    /// as a whole percent; none where it holds to no such ceiling. A room
    /// that says no such minute is never past it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub io_full: Option<u32>,
    /// The control groups, each a path below the kernel's root of them,
    /// as `agents.slice`, whose disk pressure its node reads in place of
    /// the machine's, the worst of them over the last minute; none where
    /// it reads the machine's. Machine-wide, a task held back by a cap of
    /// its own counts as waiting on the disks, so a machine whose capped
    /// survey of its disks stalls alone reads past a ceiling its work
    /// never feels. A list in another shape is none, so the machine's is
    /// read, and a group in it that isn't a name is read as naming none;
    /// for each group that says no minute its node reads the machine's
    /// beside the rest, so a misspelt group never turns the part off.
    /// They're read only for a ceiling with `io_full`, the part they
    /// matter to; one with none reads the machine's.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub io_full_from: Vec<String>,
    /// Each part of it not in the shape this build reads, with how it was
    /// read, for what declared it to say ([`read`]): a ceiling heard from
    /// another machine is that machine's node's to say, so it is read
    /// here without a word. Never sent on.
    #[serde(skip)]
    pub misshapen: Vec<String>,
}

/// The same ceiling however it was written, so one read strictly is the
/// one it says it is.
impl PartialEq for Lively {
    fn eq(&self, other: &Self) -> bool {
        (
            self.cpu,
            self.memory_available,
            self.memory_full,
            self.io_full,
            &self.io_full_from,
        ) == (
            other.cpu,
            other.memory_available,
            other.memory_full,
            other.io_full,
            &other.io_full_from,
        )
    }
}

/// The parts of a ceiling this build reads; any other holds nothing.
const PARTS: [&str; 5] = [
    "cpu",
    "memory_available",
    "memory_full",
    "io_full",
    "io_full_from",
];

impl From<serde_json::Value> for Lively {
    fn from(declared: serde_json::Value) -> Self {
        let mut misshapen = Vec::new();
        let serde_json::Value::Object(parts) = declared else {
            misshapen.push(format!(
                "a ceiling isn't a map of its parts, so it's held as strictly as it can be: {}",
                quoted(&declared)
            ));
            return Self {
                cpu: 0,
                memory_available: Some(u64::MAX),
                memory_full: Some(0),
                io_full: Some(0),
                io_full_from: Vec::new(),
                misshapen,
            };
        };
        let percent = |key, misshapen: &mut Vec<String>| {
            let within = |part: &u32| *part <= 100;
            part_read(
                &parts,
                key,
                ("a whole percent", percent_under, within, 0),
                misshapen,
            )
        };
        let cpu = percent("cpu", &mut misshapen).unwrap_or_else(|| {
            misshapen.push("a ceiling names no cpu, so it's read as 0, the strictest".to_owned());
            0
        });
        let memory_full = percent("memory_full", &mut misshapen);
        let io_full = percent("io_full", &mut misshapen);
        let memory_available = part_read(
            &parts,
            "memory_available",
            ("a whole count of bytes", f64::ceil, |_| true, u64::MAX),
            &mut misshapen,
        );
        // Its groups matter only to a disk part, so a ceiling with none
        // says nothing of them.
        let mut groups_said = Vec::new();
        let io_full_from = groups_read(parts.get("io_full_from"), &mut groups_said);
        if io_full.is_some() {
            misshapen.append(&mut groups_said);
        }
        let unknown: serde_json::Map<String, serde_json::Value> = parts
            .iter()
            .filter(|(key, _)| !PARTS.contains(&key.as_str()))
            .map(|(key, said)| (key.clone(), said.clone()))
            .collect();
        if !unknown.is_empty() {
            misshapen.push(format!(
                "a ceiling holds {} that aren't parts this build reads, so they hold \
                 nothing: {}",
                unknown.len(),
                quoted(&serde_json::Value::Object(unknown))
            ));
        }
        Self {
            cpu,
            memory_available,
            memory_full,
            io_full,
            io_full_from,
            misshapen,
        }
    }
}

/// What work begun here would rather a machine were, where it begins in
/// one of `folders` or its words name one of `words`, as [`NeedsIn`]
/// judges them; where it then begins; and what its session is told of
/// that.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrefersIn {
    /// The folders, each within home or whole, as [`NeedsIn::folders`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folders: Vec<PathBuf>,
    /// The words, as [`NeedsIn::words`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<String>,
    /// What such work would rather a machine were, most wanted first; at
    /// least one, since a rule preferring nothing would still move where
    /// work begins while saying nothing of where it would go.
    #[serde(deserialize_with = "some_preferred")]
    pub prefers: Vec<Need>,
    /// The folder such work begins in instead, within home or whole,
    /// where one is named: one every machine it would rather go to has,
    /// since its start there is strict about its folder. It goes down
    /// from home or the root alone ([`downward`]).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "downward"
    )]
    pub begins_in: Option<PathBuf>,
    /// What its session is told after its first words, as how to cut a
    /// tree of its own there and keep its work. Joined with the rest it
    /// is told past the 4000 UTF-16 units a seed holds, it leaves the
    /// seed out, its id with it, and the node's log says so of each
    /// sprout it starts so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told: Option<String>,
}

/// What work begun here needs, wherever placement sends it, where it
/// begins in one of `folders` or its words name one of `words`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NeedsIn {
    /// The folders, each within home, as `src/rows` names `~/src/rows`,
    /// or whole; work begun in one or anywhere below it needs `needs`.
    /// Each is judged through its links, as the sprout's own folder is.
    #[serde(default)]
    pub folders: Vec<PathBuf>,
    /// The words, as a link's host, found in any case in what the work
    /// says, each standing on its own rather than inside a longer word.
    #[serde(default)]
    pub words: Vec<String>,
    /// What such work needs, no cores or memory among it
    /// ([`without_a_runs_needs`]).
    pub needs: Vec<Need>,
}

/// The fence an agent session runs in, as the harness names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// None: the session runs as its account does.
    None,
    /// The agent fence, open through the doors it names.
    Fence,
    /// The strict fence, shut but for the doors it names.
    Strict,
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Kind::None => "unfenced",
            Kind::Fence => "fenced",
            Kind::Strict => "strictly fenced",
        })
    }
}

/// What a fence lets a session reach: each by the name the machine's
/// configuration gives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Doors {
    /// The machines it may build on.
    pub builders: BTreeSet<String>,
    /// The forges it may push to and fetch from.
    pub forges: BTreeSet<String>,
    /// The secrets it may be released.
    pub secrets: BTreeSet<String>,
    /// The words a command is put after to run in this fence there, the
    /// first a program the Nix store holds; none where nothing runs in it
    /// for another machine or a command line, which refuses an agent's
    /// run (`launcher`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<String>,
    /// The words a command a room beside asked is put after to run in
    /// this fence there, held to all `runs` is, so its launcher is
    /// told what it runs and refuses what no room beside starts; none
    /// where such a run goes through `runs` as every other does
    /// (`launcher_beside`). Words given as none at all are words, and
    /// unfit ones.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runs_beside: Option<Vec<String>>,
    /// The doors another machine, by its name, may open beyond these for
    /// a session in this fence carried from here, or run or started there
    /// by an agent here, each allowed by the person; none where every door
    /// there must be no wider than here.
    /// The machine there still declares each door it opens, so what is
    /// allowed is said, never hidden by a narrower declaration.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub accepts: BTreeMap<String, Accepted>,
    /// Whether no session of the realm's agent starts in this fence
    /// there, though a command runs in it, as on a machine whose
    /// sessions have no sandbox so tight: its node refuses the agent's
    /// held start in it before anything begins, where its launcher
    /// would only refuse it in a window nobody reads.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub holds_no_agent: bool,
}

/// The doors of each kind a session in this fence, carried from here or run
/// or started there by an agent here, may gain there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Accepted {
    /// The machines it may build on.
    #[serde(default)]
    pub builders: BTreeSet<String>,
    /// The forges it may push to and fetch from.
    #[serde(default)]
    pub forges: BTreeSet<String>,
    /// The secrets it may reach.
    #[serde(default)]
    pub secrets: BTreeSet<String>,
}

/// A fence as declared, or none where it isn't in the shape this build
/// reads, which spoils only the fence, never the rest of what's declared.
fn fence_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<BTreeMap<Kind, Doors>>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|fence| serde_json::from_value(fence).ok()))
}

/// How [`part_read`] reads a part: what it is, how a number is rounded
/// the strict way, what is within range, and the strictest reading.
type PartShape<'a, T> = (&'a str, fn(f64) -> f64, fn(&T) -> bool, T);

/// The part `key` of a ceiling's `parts`, none where it isn't declared.
/// One that isn't `what` this build reads is read the strict way, kept in
/// `misshapen` with why: a number `rounded` to a whole one where that
/// is in range and `within`, as 28.5 percent to 28, and `strictest`
/// otherwise, as for a negative number, words, or a percent past 100,
/// which would turn its part off. A whole number written with a
/// fraction, as 28.0, reads as itself without a word.
fn part_read<T>(
    parts: &serde_json::Map<String, serde_json::Value>,
    key: &str,
    (what, rounded, within, strictest): PartShape<'_, T>,
    misshapen: &mut Vec<String>,
) -> Option<T>
where
    T: serde::de::DeserializeOwned + std::str::FromStr + std::fmt::Display,
{
    let said = parts.get(key).filter(|said| !said.is_null())?;
    if let Ok(part) = T::deserialize(said)
        && within(&part)
    {
        return Some(part);
    }
    let near = said.as_f64().map(rounded);
    let read = near
        .and_then(|near| format!("{near:.0}").parse().ok())
        .filter(within);
    if read.is_some() && near == said.as_f64() {
        return read;
    }
    let read = read.unwrap_or(strictest);
    misshapen.push(format!(
        "a ceiling's {key} isn't {what}, so it's read as {read}, the stricter: {}",
        quoted(said)
    ));
    Some(read)
}

/// How a start cuts a tree here as declared, or none where it isn't in
/// the shape this build reads, or its program isn't a whole path, which
/// spoils only it; with it the program that makes a sprout's own
/// folder, left out alone where it is no whole path.
fn trees_or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<Trees>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|mut trees| {
            // A program for a sprout's own folder that isn't a whole
            // path spoils only itself, never the way to cut a tree.
            let whole =
                |own: &serde_json::Value| own.as_str().is_some_and(|own| own.starts_with('/'));
            if trees.get("own").is_some_and(|own| !whole(own)) {
                trees.as_object_mut()?.remove("own");
            }
            serde_json::from_value::<Trees>(trees).ok()
        })
        .filter(|trees| trees.cut.is_absolute()))
}

/// The whole percent under `said`, the strict way to read a pressure
/// ceiling, where it is one; past 100 none is, so it reads as the
/// strictest rather than as 100, which would turn its part off.
fn percent_under(said: f64) -> f64 {
    if said > 100.0 {
        f64::INFINITY
    } else {
        said.floor()
    }
}

/// How much of what was declared a line of the node's log quotes, so a
/// misshapen part, however long, never floods it.
const QUOTED: usize = 120;

/// `said` as the node's log quotes it, its controls escaped
/// ([`controls_escaped`]): whole where that's short, otherwise as many of
/// its first characters as fit in [`QUOTED`] once escaped, marked as cut,
/// so the cut never falls within an escape.
pub(crate) fn quoted(said: &impl std::fmt::Display) -> String {
    let mut kept = String::new();
    let mut count = 0;
    for c in said.to_string().chars() {
        let piece = controls_escaped(&c.to_string());
        count += piece.chars().count();
        if count > QUOTED {
            kept.push('…');
            return kept;
        }
        kept.push_str(&piece);
    }
    kept
}

/// The groups a ceiling reads its disks from as declared, none where
/// there's no list. A list in another shape is none, so its disks are
/// read machine-wide, and a group in it that isn't a name is read as one
/// naming none, so the machine's are read beside the rest, as an empty
/// name is; each is kept in `misshapen` with why, those that aren't names
/// in one line however many there are.
fn groups_read(declared: Option<&serde_json::Value>, misshapen: &mut Vec<String>) -> Vec<String> {
    match declared {
        None | Some(serde_json::Value::Null) => Vec::new(),
        Some(serde_json::Value::Array(groups)) => {
            let unnamed: Vec<&serde_json::Value> = groups
                .iter()
                .filter(|group| group.as_str().is_none_or(str::is_empty))
                .collect();
            if !unnamed.is_empty() {
                misshapen.push(format!(
                    "a ceiling's io_full_from holds {} that aren't names, \
                     so the machine's disks are read beside the rest: {}",
                    unnamed.len(),
                    quoted(&serde_json::Value::from(
                        unnamed.into_iter().cloned().collect::<Vec<_>>()
                    ))
                ));
            }
            groups
                .iter()
                .map(|group| group.as_str().unwrap_or_default().to_owned())
                .collect()
        }
        Some(other) => {
            misshapen.push(format!(
                "the groups a ceiling reads its disks from aren't a list, \
                 so its disks are read machine-wide: {}",
                quoted(other)
            ));
            Vec::new()
        }
    }
}

/// The rules of what work needs as declared, each one not in the shape
/// this build reads left out, which spoils only that rule, never the
/// others or the rest of what's declared. Each left out is said on the
/// node's log with why, so a misspelt rule, whose work would be placed
/// where it can't be done, is seen rather than dropped without a word.
fn rules_read<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Vec<NeedsIn>, D::Error> {
    listed(said, "needs_in")
}

/// The rules of what work would rather as declared, each read as
/// [`rules_read`] reads one of what work needs.
fn preferences_read<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Vec<PrefersIn>, D::Error> {
    listed(said, "prefers_in")
}

/// What a rule of what work would rather prefers, read only where it
/// prefers something, which cores or memory left out of it
/// ([`without_a_runs_needs`]) are not.
fn some_preferred<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Vec<Need>, D::Error> {
    let prefers = Vec::<Need>::deserialize(said)?;
    if prefers.is_empty() {
        return Err(serde::de::Error::custom(
            "a rule preferring nothing is no preference",
        ));
    }
    Ok(prefers)
}

/// Where a rule of what work would rather begins it, read only as a
/// folder going down from home or the root: one that's empty, the root
/// alone, `.`, climbs with `..` or is written from `~`, which only a
/// shell reads as home, would begin work somewhere the rule never meant.
fn downward<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<PathBuf>, D::Error> {
    let Some(folder) = Option::<PathBuf>::deserialize(said)? else {
        return Ok(None);
    };
    let parts: Vec<Component<'_>> = folder
        .components()
        .filter(|part| *part != Component::RootDir)
        .collect();
    let goes_down = !parts.is_empty()
        && parts
            .iter()
            .all(|part| matches!(part, Component::Normal(_)))
        && folder.as_os_str().as_encoded_bytes().first() != Some(&b'~');
    if !goes_down {
        return Err(serde::de::Error::custom(format!(
            "begins_in {} doesn't go down from home or the root",
            folder.display()
        )));
    }
    Ok(Some(folder))
}

/// A rule declared as `key`, the one at `at`, without the cores and
/// the memory it names among what its work needs or would rather, said
/// on the node's log where it names either. Each is a run's need, and
/// a rule is of work that starts a session, which is refused wherever
/// it names one (PROTOCOL.md, "Placement"): read whole, the rule would
/// have every sprout it matches refused at its start in words naming
/// neither the rule nor its folder. Only they go, so what else the
/// rule needs still holds its work, where leaving the rule out would
/// place that work with none of it.
fn without_a_runs_needs(mut rule: serde_json::Value, key: &str, at: usize) -> serde_json::Value {
    let named = rule
        .get_mut(key.trim_end_matches("_in"))
        .and_then(serde_json::Value::as_array_mut);
    if let Some(named) = named {
        let all = named.len();
        named.retain(|need| need.get("cores").is_none());
        if named.len() < all {
            said!(
                "{key} rule {at} names cores, and cores are a run's need, never a start's, \
                 so they're left out of it and the rest of it stands"
            );
        }
        let all = named.len();
        named.retain(|need| need.get("memory").is_none());
        if named.len() < all {
            said!(
                "{key} rule {at} names memory, and memory is a run's need, never a start's, \
                 so it's left out of it and the rest of it stands"
            );
        }
    }
    rule
}

/// The rules declared as `key`, each one not in the shape this build
/// reads left out with why on the node's log, and each read without the
/// cores and the memory it names ([`without_a_runs_needs`]).
fn listed<'de, D, R>(said: D, key: &str) -> Result<Vec<R>, D::Error>
where
    D: serde::Deserializer<'de>,
    R: serde::de::DeserializeOwned,
{
    let rules = match serde_json::Value::deserialize(said)? {
        serde_json::Value::Array(rules) => rules,
        serde_json::Value::Null => Vec::new(),
        other => {
            said!("what's declared of {key} isn't a list, so it's left out: {other}");
            Vec::new()
        }
    };
    Ok(rules
        .into_iter()
        .enumerate()
        .filter_map(|(at, rule)| {
            serde_json::from_value(without_a_runs_needs(rule, key, at))
                .inspect_err(|error| {
                    said!("{key} rule {at} isn't read, so it's left out: {error}");
                })
                .ok()
        })
        .collect())
}

/// The longest name a basin is read by, a DNS label's.
const BASIN_LONGEST: usize = 63;

/// A basin as declared, or none where it isn't a name as a DNS label is
/// one, lower-case letters, digits and hyphens, at most 63 of them,
/// starting and ending with no hyphen, which spoils only the basin, never
/// the rest of what's declared.
fn basin_or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|basin| basin.as_str().map(str::to_owned))
        .filter(|name| {
            (1..=BASIN_LONGEST).contains(&name.len())
                && !name.starts_with('-')
                && !name.ends_with('-')
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        }))
}

/// One machine within another, as either declares it: the other machine,
/// and the file, shared between the two, in which the host says its power
/// and room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Within {
    /// The other machine's name.
    pub machine: String,
    /// The file the host says them in, as this machine reaches it.
    pub file: PathBuf,
}

impl Declared {
    /// What it declares as `realm` hears it: the command its agent
    /// sessions start with in that realm only, so no realm learns what
    /// another starts, or that the machine belongs to another.
    #[must_use]
    pub fn in_realm(mut self, realm: &str) -> Self {
        self.agents.retain(|named, _| named == realm);
        self
    }

    /// Whether it says no session of the realm's agent starts in the
    /// fence `kind` there ([`Doors::holds_no_agent`]); not where it
    /// declares no such fence.
    #[must_use]
    pub fn holds_no_agent(&self, kind: Kind) -> bool {
        self.fence
            .as_ref()
            .and_then(|fences| fences.get(&kind))
            .is_some_and(|doors| doors.holds_no_agent)
    }

    /// Whether it is a worker: a machine lent or paid for, which work goes
    /// to but which isn't one of the person's own lasting machines, so
    /// nothing but the work is carried there. One that reaches a
    /// network the judge's node guards is one too, as `guarded` says.
    #[must_use]
    pub fn is_worker(&self, guarded: &Guarded) -> bool {
        self.costs_money
            || self.leaves_at.is_some()
            || self.reach.iter().any(|network| guarded.holds(network))
    }

    /// The rules a sprout begun here is judged by: what work like it
    /// needs, and what it would rather, but none of the latter on a
    /// worker, which keeps the work it takes as placement pins it there,
    /// so a preference would only move that work out of its tree.
    #[must_use]
    pub fn sprouts_ruled_by(&self, guarded: &Guarded) -> (&[NeedsIn], &[PrefersIn]) {
        let prefers: &[PrefersIn] = if self.is_worker(guarded) {
            &[]
        } else {
            &self.prefers_in
        };
        (&self.needs_in, prefers)
    }

    /// Whether it has left by `now`.
    #[must_use]
    pub fn has_left(&self, now: jiff::Timestamp) -> bool {
        self.leaves_at.is_some_and(|leaves| leaves <= now)
    }
}

/// How a network is found reached, as the machine's configuration knows
/// best: by an address only that network serves, or by a test of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Probe {
    /// A connection that opens to this `host:port`.
    Connect(String),
    /// A program and its words, run with no shell, that exits 0. It suits
    /// a network no address tells apart, such as one known by its Wi-Fi
    /// or a tunnel's link, which only the machine itself can say.
    Run(Vec<String>),
    /// One this build doesn't read, of a kind a later build knows, kept
    /// as it was said: its network keeps its name, which is what tells a
    /// network the person's own machines reach and a machine reaching
    /// one lent, and it is written on unchanged. Nothing here runs it: a
    /// machine's own file holding one declares nothing ([`read`]), and
    /// another machine's probes are never run, only what it says it
    /// reached is read.
    #[serde(untagged)]
    Other(serde_json::Value),
}

/// Something a held session can outlive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outlives {
    /// The window it shows in closing.
    WindowClose,
    /// Its node restarting.
    NodeRestart,
    /// The machine sleeping.
    Sleep,
    /// The machine restarting.
    Reboot,
}

/// A refusal, by a key work tolerates it by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Taint {
    /// What work names to tolerate it, such as `person-works`.
    pub key: String,
    /// How hard it refuses: never, where it is said in a word this
    /// build doesn't know ([`effect_or_never`]).
    #[serde(deserialize_with = "effect_or_never")]
    pub effect: Effect,
    /// Why, for a person reading where work went.
    pub why: String,
}

/// How hard a taint refuses work that doesn't tolerate it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    /// The work never goes there.
    Never,
    /// The work goes there only when nowhere else will do.
    PreferNot,
}

/// What a machine is said to outlive, each word this build knows. One
/// it doesn't is left out, so the machine reads as not outliving it,
/// which claims less of it: read strictly it cost a reader the machine
/// and every other in the answer. The log is told
/// ([`crate::facts::passed_over`]).
fn outlives_known_here<'de, D>(said: D) -> Result<Vec<Outlives>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said = Vec::<serde_json::Value>::deserialize(said)?;
    let known = |word: &serde_json::Value| {
        let known = Outlives::deserialize(word).ok();
        if known.is_none() {
            let reads = "is left out, so it reads as not outliving it";
            pass_over("what a machine outlives", word, reads);
        }
        known
    };
    Ok(said.iter().filter_map(known).collect())
}

/// How hard a taint refuses: never, where it is said in a word this
/// build doesn't know, so a refusal a later build softens or sharpens
/// is never read as softer than it is, and is said on so. Left out, as
/// other unknown words are, it would open the machine to work it
/// refuses. The log is told ([`crate::facts::passed_over`]).
fn effect_or_never<'de, D>(said: D) -> Result<Effect, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said = serde_json::Value::deserialize(said)?;
    Ok(Effect::deserialize(&said).unwrap_or_else(|_| {
        pass_over("how hard a taint refuses", &said, "reads as never");
        Effect::Never
    }))
}

/// The probes a machine is said to have. One this build doesn't read,
/// of a kind a later build knows or of a kind known here in a shape
/// that isn't, is kept as said ([`Probe::Other`]), so its network reads
/// as its machine says it reached, and the log is told by the probe's
/// kind ([`crate::facts::passed_over`]).
fn probes_as_said<'de, D>(said: D) -> Result<BTreeMap<String, Probe>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let said = BTreeMap::<String, Probe>::deserialize(said)?;
    for probe in said.values() {
        if let Probe::Other(probe) = probe {
            let reads = "is kept as said, so its network reads as its machine says it reached";
            pass_over("a network's probe", &kind_of(probe), reads);
        }
    }
    Ok(said)
}

/// The kind `probe` is said as: its first key, or the whole of it
/// where it is no map.
fn kind_of(probe: &serde_json::Value) -> serde_json::Value {
    (probe.as_object())
        .and_then(|kinds| kinds.keys().next())
        .map_or_else(|| probe.clone(), |kind| kind.as_str().into())
}

/// Whether the read under way on this thread is one made whole
/// ([`whole`]), and the first word it came to that a reader elsewhere
/// passes over.
#[derive(Default)]
enum Whole {
    /// It isn't: such a word is passed over.
    #[default]
    Not,
    /// It is, and has come to no such word.
    Clean,
    /// It is, and came to this, said in this word.
    Came(&'static str, serde_json::Value),
}

thread_local! {
    /// What the read under way on this thread is.
    static WHOLE: std::cell::RefCell<Whole> = const { std::cell::RefCell::new(Whole::Not) };
}

/// Reads with `read` what is this machine's own to say, whole or not
/// at all: its configuration file, a word of its person's, what a
/// provider's program offers. A word of what a machine declares that
/// a reader of another machine's passes over (something it outlives,
/// how hard a taint refuses, a network's probe) refuses the read
/// here, since whoever wrote it can mend it once told which word, and
/// a machine that half reads its own configuration runs on what
/// nobody wrote. It is the one read asked, so no shape the read takes
/// is missed by it.
///
/// # Errors
///
/// When `read` fails, saying why, or came to such a word, naming it.
pub fn whole<T, E: std::fmt::Display>(read: impl FnOnce() -> Result<T, E>) -> Result<T, String> {
    /// Puts back what was under way before, however the read ends.
    struct Before(Whole);
    impl Drop for Before {
        fn drop(&mut self) {
            WHOLE.with(|whole| *whole.borrow_mut() = std::mem::take(&mut self.0));
        }
    }
    let before = Before(WHOLE.with(|whole| whole.replace(Whole::Clean)));
    let answer = read();
    let came = WHOLE.with(std::cell::RefCell::take);
    drop(before);
    match came {
        Whole::Came(what, word) => Err(format!(
            "this build doesn't read {what} said as {}",
            crate::facts::shown(&word)
        )),
        Whole::Not | Whole::Clean => answer.map_err(|error| error.to_string()),
    }
}

/// Passes over `word`, said for `what`, which this build doesn't know
/// and `reads` so: told to the whole read under way on this thread,
/// which it refuses ([`whole`]), and to the log otherwise
/// ([`crate::facts::passed_over`]).
fn pass_over(what: &'static str, word: &serde_json::Value, reads: &str) {
    let whole = WHOLE.with(|whole| {
        let mut whole = whole.borrow_mut();
        if matches!(*whole, Whole::Clean) {
            *whole = Whole::Came(what, word.clone());
        }
        !matches!(*whole, Whole::Not)
    });
    if !whole {
        crate::facts::passed_over(what, word, reads);
    }
}

/// What the configuration at `file` declares, or nothing known where it
/// declares nothing. A file in a shape this build doesn't read is told
/// of, since its configuration meant to say something, as is each part
/// of its ceiling that isn't ([`Lively::misshapen`]), naming the file.
/// A word a reader elsewhere passes over is such a shape here
/// ([`whole`]): a machine's own file is read whole or not at all, and
/// a pipe in its place is never waited on (`crate::plain_file::read`).
#[must_use]
pub fn read(file: &Path) -> Option<Declared> {
    let text = crate::plain_file::read(file)
        .inspect_err(|error| {
            if error.kind() != io::ErrorKind::NotFound {
                said!("what {} declares can't be read: {error}", file.display());
            }
        })
        .ok()?;
    let mut declared: Declared = whole(|| serde_json::from_slice(&text))
        .inspect_err(|why| {
            said!("what {} declares isn't read: {why}", file.display());
        })
        .ok()?;
    // The file beside it stands over its own word, so whoever lays
    // the program it speaks of says it anew with nothing else touched:
    // one that stands and says no line leaves no older word standing.
    let beside = file.with_file_name(CARRY_TAKES);
    let takes = takes_fault_kept(|kept| {
        let takes = carry_takes_beside(&beside);
        let now = tokio::time::Instant::now();
        if let Some(told) = takes_fault_told(kept, &beside, takes.as_ref(), now) {
            said!("{told}");
        }
        takes
    });
    if let Some(takes) = takes {
        declared.carry_takes = takes.ok();
    }
    for line in declared
        .kept_lively
        .iter()
        .flat_map(|lively| &lively.misshapen)
    {
        said!("{}: {line}", file.display());
    }
    let unread = |said: serde_json::Value| {
        let kept = said.get("kept");
        kept.is_some_and(|kept| !kept.is_boolean() && !kept.is_null())
    };
    if serde_json::from_slice(&text).is_ok_and(unread) {
        said!(
            "{}: `kept` isn't said as true or false, so the machine is kept",
            file.display()
        );
    }
    if declared.kept == Kept::Yes && declared.within.is_some() {
        said!(
            "{}: `kept` keeps nothing of a machine that runs within another: say it of its host",
            file.display()
        );
    }
    Some(declared)
}

/// Where Nix keeps what it builds, which only Nix writes.
const STORE: &str = "/nix/store";

/// pi-fence's word for a run in a work tree shared to its asker.
const SHARED_TREE: &str = "--shared-tree";

/// The words that run a command in this machine's fence `kind`, as the
/// configuration at `file` declares them. They are taken only from a file
/// the agents can't write, since they say what the fence is: one in the
/// Nix store, or one that only `declarers` own, with nothing on its way
/// down from the root another may write. The first word must be a
/// program in the store too, so no agent can put another in its place.
/// They end with `--`, so nothing an ask says after them is read as the
/// launcher's own options, so long as the launcher reads `--` so. They
/// never say `--shared-tree`, nor a shortening of it longer than `--s`,
/// as a word of its own, which would spare every run a work tree pi-fence otherwise
/// refuses: the node asks that only of a run it found in a tree shared
/// with its asker ([`sparing`]). A word is all it sees: a wrapper or a
/// script word saying it out of sight is the sealed declaration's to
/// keep out.
///
/// # Errors
///
/// When the file isn't sealed so, declares no words for `kind`, names a
/// program outside the store, doesn't end with `--`, or says
/// `--shared-tree`.
pub fn launcher(file: &Path, kind: Kind, declarers: &[u32]) -> Result<Vec<String>, String> {
    launcher_of(file, kind, declarers, |doors| doors.runs)
}

/// The words a command a room beside asked is put after to run in the
/// `kind` fence here: its `runs_beside` where `file` declares any,
/// read and held as [`launcher`] holds `runs`, and never `runs` in
/// their place where they are unfit, since they tell the launcher what
/// it is to refuse; `runs` where it declares none, as a machine from
/// before a launcher took the word does.
///
/// # Errors
///
/// As [`launcher`], of the words it reads, naming `runs_beside` where
/// those were the ones.
pub fn launcher_beside(file: &Path, kind: Kind, declarers: &[u32]) -> Result<Vec<String>, String> {
    let mut beside = false;
    let words = launcher_of(file, kind, declarers, |doors| {
        beside = doors.runs_beside.is_some();
        doors.runs_beside.unwrap_or(doors.runs)
    });
    words.map_err(|why| {
        if beside {
            format!(
                "{why} (these are its `runs_beside`, the words a room beside's run goes through)"
            )
        } else {
            why
        }
    })
}

/// The words `of` picks of what the `kind` fence declares in `file`,
/// held as [`launcher`] says.
fn launcher_of(
    file: &Path,
    kind: Kind,
    declarers: &[u32],
    of: impl FnOnce(Doors) -> Vec<String>,
) -> Result<Vec<String>, String> {
    sealed(file, declarers).map_err(|why| {
        format!(
            "what {} declares can't say how a {kind} command runs: {why}",
            file.display()
        )
    })?;
    let runs = read(file)
        .and_then(|declared| declared.fence)
        .and_then(|mut fences| fences.remove(&kind))
        .map(of)
        .unwrap_or_default();
    let declares_none =
        || format!("this machine declares no way to run a command as its {kind} sessions run");
    let Some(program) = runs.first() else {
        return Err(declares_none());
    };
    let found = fs::canonicalize(program)
        .map_err(|error| format!("its {kind} sessions' launcher {program} isn't there: {error}"))?;
    if !found.starts_with(STORE) {
        return Err(format!(
            "its {kind} sessions' launcher {program} isn't in the Nix store, so it isn't \
             trusted to fence"
        ));
    }
    match unrunnable(&runs) {
        Some(Unrunnable::SparesATree(spare)) => Err(format!(
            "its {kind} sessions' launcher in {} says {spare}, which spares a tree shared \
             to the asker; only the node asks that, of a run it found in such a tree: take \
             it out of the declaration",
            file.display()
        )),
        Some(Unrunnable::Unended) => Err(format!(
            "its {kind} sessions' launcher in {} doesn't end with --, so what an ask says \
             after it could be read as the launcher's own options",
            file.display()
        )),
        // Words that run nothing never pass, though the guard above
        // already refuses them, since an empty launcher runs a command
        // unfenced.
        Some(Unrunnable::Nothing) => Err(declares_none()),
        None => Ok(runs),
    }
}

/// Why a fence's declared `runs` runs no agent's command, as its words
/// alone tell, so another machine can judge it from what that one said of
/// itself. Whether its program is in the Nix store only the machine itself
/// can tell ([`launcher`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unrunnable {
    /// It names no words at all.
    Nothing,
    /// A word of it, this one, asks the launcher to spare a shared tree.
    SparesATree(String),
    /// It doesn't end with `--`.
    Unended,
}

/// Why `runs`, as a fence declares it, runs no agent's command, or none
/// where its words would run one.
#[must_use]
pub fn unrunnable(runs: &[String]) -> Option<Unrunnable> {
    if runs.is_empty() {
        return Some(Unrunnable::Nothing);
    }
    if let Some(spare) = runs.iter().find(|word| spares_a_tree(word)) {
        return Some(Unrunnable::SparesATree(spare.clone()));
    }
    (runs.last().map(String::as_str) != Some("--")).then_some(Unrunnable::Unended)
}

/// Whether `word` asks a launcher to spare a shared tree: `--shared-tree`,
/// with a value or without, or a shortening of it past `--s` that a
/// parser taking unique prefixes would read as it.
fn spares_a_tree(word: &str) -> bool {
    let name = word.split('=').next().unwrap_or(word);
    word.starts_with(SHARED_TREE) || (name.len() > "--s".len() && SHARED_TREE.starts_with(name))
}

/// `launcher`, words [`launcher`] gave, asking the fence to spare the work
/// tree its run stands in: `--shared-tree` before the `--` that ends them.
/// The node asks it only of a run it found, itself, in a tree of a quest
/// shared with the machine that asks. The `--` that ends them is the
/// fence's where the fence's program comes last, as every launcher core
/// declares; where another follows it, that one is told the option, and
/// either refuses it, running nothing, or spares nothing. Words with no
/// `--` are left as they are, sparing nothing, though [`launcher`] gives
/// none such.
#[must_use]
pub fn sparing(mut launcher: Vec<String>) -> Vec<String> {
    if let Some(end) = launcher.iter().rposition(|word| word == "--") {
        launcher.insert(end, SHARED_TREE.to_owned());
    }
    launcher
}

/// What a node says as it starts: the file it reads this machine's
/// declaration from, and how each fence's agents run here, so a changed
/// file or launcher shows in its journal as well as in a restart.
#[must_use]
pub fn said_at_start(file: &Path, declarers: &[u32]) -> String {
    let runs = [Kind::Fence, Kind::Strict].map(|kind| match launcher(file, kind, declarers) {
        Ok(runs) => format!("{kind} agents run through {}", runs.join(" ")),
        Err(why) => format!("{kind} agents run nothing: {why}"),
    });
    format!(
        "reads what this machine declares from {}; {}",
        file.display(),
        runs.join("; ")
    )
}

/// The realm's kit given in `kit`, as a node may carry it: carried, at the
/// folder it resolves to now, only where no account but `declarers` can
/// change the way to it, its `bin` or anything in that, and refused
/// otherwise, or where its `bin` can't be read. A kit goes first on the
/// path of every session and fenced run the node starts, other machines'
/// asks among them, so a tool an agent could replace would run as
/// everything that asks for it; refusing leaves each the path its login
/// profile gives. The folder carried is the one checked, so a link
/// repointed since changes nothing until the node starts again.
#[must_use]
pub fn kit_checked(kit: &Path, declarers: &[u32]) -> Kit {
    let refused = |why: String| Kit::Refused {
        given: kit.to_owned(),
        why,
    };
    let folder = match fs::canonicalize(kit) {
        Ok(folder) => folder,
        Err(error) => return refused(format!("it can't be resolved ({error})")),
    };
    // The way as given, link by link, since a link an agent may repoint
    // chooses the kit, even where it leads into the store.
    if let Err(why) = sealed(kit, declarers) {
        return refused(format!("an agent could change which kit it is: {why}"));
    }
    // A path splits at a colon, into folders nothing here checked.
    if folder.as_os_str().as_encoded_bytes().contains(&b':') {
        return refused(format!(
            "it resolves to {}, which holds a colon",
            folder.display()
        ));
    }
    let bin = folder.join("bin");
    let entries = match fs::read_dir(&bin).and_then(Iterator::collect::<io::Result<Vec<_>>>) {
        Ok(entries) => entries,
        Err(error) => return refused(format!("its bin can't be listed ({error})")),
    };
    // The folder and every entry in it, those the record leaves out among
    // them, since a listed tool may run a hidden one beside it, and a tool
    // that is a link is only as sealed as where it leads.
    match sealed(&bin, declarers).and_then(|()| {
        entries
            .iter()
            .try_for_each(|entry| sealed(&entry.path(), declarers))
    }) {
        Ok(()) => Kit::Carried(folder),
        Err(why) => refused(format!("an agent could change what its tools are: {why}")),
    }
}

/// What a node says as it starts of the realm's `kit`: what it holds,
/// which every session and run it starts finds first on its path, or that
/// it is left off the path of all it starts, why, and how it mends. Each
/// tool and why are said escaped, so no name can pass for the verdict.
#[must_use]
pub fn kit_said_at_start(kit: &Kit) -> String {
    match kit {
        Kit::Refused { given, why } => format!(
            "leaves the realm's kit at {} off the path of everything it starts, since {}; \
             it is checked as the node starts, so start it again once that is mended",
            given.display().to_string().escape_debug(),
            controls_escaped(why)
        ),
        Kit::Carried(folder) => {
            let tools: Vec<String> = crate::facts::kit(folder)
                .map(|listed| listed.tools)
                .unwrap_or_default()
                .iter()
                .map(|tool| tool.escape_debug().to_string())
                .collect();
            format!(
                "puts the realm's kit at {} first on each path, only its declarers able to \
                 change its tools; {} tools: {}",
                folder.display().to_string().escape_debug(),
                tools.len(),
                tools.join(" ")
            )
        }
    }
}

/// `text` with each control character and line or paragraph separator
/// escaped, so a name within it can't start a line of its own, and each
/// format character too, so it can't turn the direction the rest of the
/// line reads in; the rest, such as its apostrophes, as is.
#[must_use]
pub fn controls_escaped(text: &str) -> String {
    text.chars()
        .map(|c| {
            if escaped(c) {
                c.escape_debug().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// Whether [`controls_escaped`] escapes `c`: a control, a line or
/// paragraph separator, or a format character.
pub(crate) fn escaped(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') || formatting(c)
}

/// Whether `c` is a format character, Unicode's category Cf: unseen, it
/// steers how what is around it shows, such as the marks that turn or
/// isolate a run's direction. The standard library doesn't say, so the
/// ranges are Unicode 16's.
fn formatting(c: char) -> bool {
    matches!(
        c,
        '\u{ad}'
            | '\u{600}'..='\u{605}'
            | '\u{61c}'
            | '\u{6dd}'
            | '\u{70f}'
            | '\u{890}'..='\u{891}'
            | '\u{8e2}'
            | '\u{180e}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{206f}'
            | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}'
            | '\u{110bd}'
            | '\u{110cd}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0001}'
            | '\u{e0020}'..='\u{e007f}'
    )
}

/// How many links a path may pass through before it is taken as a loop,
/// as Linux counts them.
const HOPS: usize = 40;

/// Whether no account but `declarers` can change what `file` names. The
/// path is walked as given, link by link, since a link is only as sealed as
/// what holds it: one an agent may repoint seals nothing, even where it
/// points into the store. Each folder on the way down from the root and
/// each link passed through belongs to one of them and lets no other
/// write, but for a sticky folder, where nobody else may move what isn't
/// theirs. Within the Nix store nothing changes, so nothing there is asked.
pub(crate) fn sealed(file: &Path, declarers: &[u32]) -> Result<(), String> {
    let given = std::path::absolute(file).map_err(|error| format!("it isn't there: {error}"))?;
    let mut at = PathBuf::from("/");
    trusted(
        &at,
        &fs::symlink_metadata(&at).map_err(|e| e.to_string())?,
        declarers,
    )?;
    let mut ahead = parts(&given);
    let mut hops = 0;
    while let Some(part) = ahead.pop() {
        if part == ".." {
            at.pop();
            continue;
        }
        let next = at.join(&part);
        let said = fs::symlink_metadata(&next)
            .map_err(|error| format!("{} can't be looked at: {error}", next.display()))?;
        if !(next.starts_with(STORE) && next != Path::new(STORE)) {
            trusted(&next, &said, declarers)?;
        }
        if said.file_type().is_symlink() {
            hops += 1;
            if hops > HOPS {
                return Err(format!("it passes through more than {HOPS} links"));
            }
            let target = fs::read_link(&next)
                .map_err(|error| format!("{} can't be read: {error}", next.display()))?;
            if target.is_absolute() {
                at = PathBuf::from("/");
            }
            ahead.extend(parts(&target));
        } else {
            at = next;
        }
    }
    Ok(())
}

/// The names `path` walks through, last first, so the next is popped.
fn parts(path: &Path) -> Vec<std::ffi::OsString> {
    use std::path::Component;

    path.components()
        .rev()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_owned()),
            Component::ParentDir => Some("..".into()),
            Component::RootDir | Component::CurDir | Component::Prefix(_) => None,
        })
        .collect()
}

/// Whether `entry`, as `said` describes it, belongs to one of `declarers`
/// and lets no other write it. A link's own mode is never used, so only
/// its owner is asked.
pub(crate) fn trusted(entry: &Path, said: &fs::Metadata, declarers: &[u32]) -> Result<(), String> {
    use std::os::unix::fs::MetadataExt;

    if !declarers.contains(&said.uid()) {
        return Err(format!(
            "{} belongs to account {}, which isn't trusted to declare it",
            entry.display(),
            said.uid()
        ));
    }
    let sticky = said.is_dir() && said.mode() & 0o1000 != 0;
    if !said.file_type().is_symlink() && said.mode() & 0o022 != 0 && !sticky {
        return Err(format!(
            "{} may be written by others than its owner",
            entry.display()
        ));
    }
    Ok(())
}

/// The ceiling `said` reads as from a declaration of its own, and each
/// line its read said naming that declaration, so a test reads only the
/// lines about that ceiling, whatever others run beside it.
#[cfg(test)]
pub(crate) fn ceiling_read(said: &str) -> (Option<Lively>, Vec<String>) {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let file = folder.path().join("declared.json");
    fs::write(
        &file,
        format!(
            r#"{{"reach": ["internet"], "outlives": [], "costs_money": false,
                "taints": [], "kept_lively": {said}}}"#
        ),
    )
    .expect("written");
    let before = crate::lines::said().len();
    let declared = read(&file).expect("a ceiling spoils nothing else");
    assert_eq!(declared.reach, ["internet"], "the rest of it stands");
    let named = file.display().to_string();
    let lines = crate::lines::said()[before..]
        .iter()
        .filter(|line| line.contains(&named))
        .cloned()
        .collect();
    (declared.kept_lively, lines)
}

#[cfg(test)]
mod tests {
    mod on_no_pipe;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_format_character_is_escaped_and_any_other_kept_as_is() {
        assert_eq!(
            controls_escaped("a\u{ad}b\u{feff}c\u{e0041}"),
            "a\\u{ad}b\\u{feff}c\\u{e0041}",
            "a soft hyphen, a byte-order mark and a tag, from the table's ends"
        );
        assert_eq!(
            controls_escaped("cafe\u{301}\u{a0}l'\u{e9}t\u{e9}"),
            "cafe\u{301}\u{a0}l'\u{e9}t\u{e9}",
            "while an accent, a no-break space and an apostrophe show as they are"
        );
    }

    // Our Mac round on #600 (F46): a log reader may break a line at a line
    // or paragraph separator, so a name holding one could start a line.
    #[test]
    fn a_line_or_paragraph_separator_is_escaped() {
        assert_eq!(
            controls_escaped("a\u{2028}b\u{2029}c"),
            "a\\u{2028}b\\u{2029}c"
        );
    }

    /// The accounts a test trusts to declare: root, its own, and the one a
    /// build's sandbox shows root as.
    fn declarers() -> Vec<u32> {
        vec![0, 65534, rustix::process::getuid().as_raw()]
    }

    /// Where `name` is found on the path, as the store holds it.
    fn stored(name: &str) -> PathBuf {
        std::env::split_paths(&std::env::var_os("PATH").expect("a path"))
            .map(|folder| folder.join(name))
            .find(|program| program.exists())
            .expect("the program is on the path")
    }

    /// A configuration whose `kind` fence runs a command after `runs`.
    fn runs_through(file: &Path, runs: &[&str]) {
        let declared = serde_json::json!({
            "reach": [], "outlives": [], "costs_money": false, "taints": [],
            "fence": {"strict": {"builders": [], "forges": [], "secrets": [],
                                  "runs": runs}}
        });
        fs::write(file, declared.to_string()).expect("the configuration is written");
    }

    #[test]
    fn a_node_says_as_it_starts_where_it_reads_and_how_each_fence_runs() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let env = stored("env");
        let env = env.to_str().expect("a path in words");
        runs_through(&file, &[env, "FENCED=1", "--"]);
        assert_eq!(
            said_at_start(&file, &declarers()),
            format!(
                "reads what this machine declares from {}; fenced agents run nothing: this \
                 machine declares no way to run a command as its fenced sessions run; \
                 strictly fenced agents run through {env} FENCED=1 --",
                file.display()
            )
        );
        let own = rustix::process::getuid().as_raw();
        let refused = said_at_start(&file, &[0, 65534]);
        assert!(
            refused.contains(&format!(
                "; strictly fenced agents run nothing: what {} declares can't say how a \
                 strictly fenced command runs: ",
                file.display()
            )) && refused.ends_with(&format!(
                "belongs to account {own}, which isn't trusted to declare it"
            )),
            "and why one runs nothing: {refused}"
        );
    }

    #[test]
    fn a_fence_runs_a_command_only_as_a_sealed_file_says() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let env = stored("env");
        let env = env.to_str().expect("a path in words");
        runs_through(&file, &[env, "FENCED=1", "--"]);
        assert_eq!(
            launcher(&file, Kind::Strict, &declarers()),
            Ok(vec![env.to_owned(), "FENCED=1".to_owned(), "--".to_owned()]),
            "a file only trusted accounts write says it"
        );
        assert_eq!(
            launcher(&file, Kind::Fence, &declarers()),
            Err(
                "this machine declares no way to run a command as its fenced sessions run"
                    .to_owned()
            ),
            "a fence it doesn't declare runs nothing"
        );
        let own = rustix::process::getuid().as_raw();
        let refused = launcher(&file, Kind::Strict, &[0, 65534]);
        assert!(
            refused.as_ref().is_err_and(|why| why.ends_with(&format!(
                "belongs to account {own}, which isn't trusted to declare it"
            ))),
            "a file the agents' own account writes says nothing: {refused:?}"
        );
        let shared = folder.path().join("shared");
        fs::create_dir(&shared).expect("a folder is made");
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o775)).expect("it is shared");
        let file = shared.join("declared.json");
        runs_through(&file, &[env]);
        let refused = launcher(&file, Kind::Strict, &declarers());
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.ends_with("may be written by others than its owner")),
            "a file in a folder others write says nothing: {refused:?}"
        );
    }

    #[test]
    fn a_link_another_account_may_repoint_seals_nothing_even_into_the_store() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let in_store = fs::canonicalize(stored("env")).expect("the store holds it");
        let link = folder.path().join("declared.json");
        std::os::unix::fs::symlink(&in_store, &link).expect("the link is made");
        let own = rustix::process::getuid().as_raw();
        let refused = sealed(&link, &[0, 65534]);
        assert!(
            refused.as_ref().is_err_and(|why| why.ends_with(&format!(
                "belongs to account {own}, which isn't trusted to declare it"
            ))),
            "a store file reached through a folder the agents' account owns says nothing: \
             {refused:?}"
        );
        assert_eq!(
            sealed(&link, &declarers()),
            Ok(()),
            "the same link where only trusted accounts write says it"
        );
        assert_eq!(
            sealed(&in_store, &[0, 65534]),
            Ok(()),
            "a store file named as itself says it"
        );
    }

    #[test]
    fn every_hop_of_a_link_is_sealed_not_only_its_end() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let shared = folder.path().join("shared");
        fs::create_dir(&shared).expect("a folder is made");
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o775)).expect("it is shared");
        let in_store = fs::canonicalize(stored("env")).expect("the store holds it");
        let middle = shared.join("middle");
        std::os::unix::fs::symlink(&in_store, &middle).expect("the middle link is made");
        let link = folder.path().join("declared.json");
        std::os::unix::fs::symlink("shared/middle", &link).expect("the first link is made");
        let refused = sealed(&link, &declarers());
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.ends_with("may be written by others than its owner")),
            "a link through a folder others write says nothing: {refused:?}"
        );
        let looping = folder.path().join("looping");
        std::os::unix::fs::symlink("looping", &looping).expect("the loop is made");
        assert!(
            sealed(&looping, &declarers()).is_err(),
            "a link to itself says nothing"
        );
    }

    /// A kit in `folder` of three tools only their owner writes, one of
    /// them oddly named, and the folder it resolves to.
    fn kit_of_three(folder: &Path) -> (PathBuf, PathBuf) {
        let kit = folder.join("kit");
        let bin = kit.join("bin");
        fs::create_dir_all(&bin).expect("its bin");
        for tool in ["gh", "gcloud", "say\nit"] {
            fs::write(bin.join(tool), "").expect("a tool");
            fs::set_permissions(bin.join(tool), fs::Permissions::from_mode(0o755))
                .expect("a tool only its owner writes");
        }
        let resolved = fs::canonicalize(&kit).expect("the kit resolves");
        (kit, resolved)
    }

    #[test]
    fn a_node_refuses_a_kit_it_cant_find_or_an_agent_could_point_elsewhere() {
        let temporary = tempfile::tempdir().expect("a temporary folder");
        let folder = temporary.path();
        let kit = folder.join("kit");
        let missing = kit_checked(&kit, &declarers());
        assert!(
            matches!(&missing, Kit::Refused { given, why }
                if *given == kit && why.starts_with("it can't be resolved (")),
            "a kit that isn't there is refused, and why: {missing:?}"
        );
        fs::create_dir(&kit).expect("a kit with no bin");
        let unlisted = kit_checked(&kit, &declarers());
        assert!(
            matches!(&unlisted, Kit::Refused { given, why }
                if *given == kit && why.starts_with("its bin can't be listed (")),
            "a kit with no bin to list is refused, and why: {unlisted:?}"
        );
        assert_eq!(
            kit_said_at_start(&unlisted),
            format!(
                "leaves the realm's kit at {} off the path of everything it starts, since its \
                 bin can't be listed ({}); it is checked as the node starts, so start it again \
                 once that is mended",
                kit.display(),
                fs::read_dir(kit.join("bin")).expect_err("no bin")
            ),
            "and says so as it starts, and how it mends"
        );
        fs::remove_dir(&kit).expect("the bare kit is taken away");
        let (kit, resolved) = kit_of_three(folder);
        // Given through a link, as a profile is.
        let profile = folder.join("profile");
        std::os::unix::fs::symlink(&kit, &profile).expect("a link to the kit");
        let carried = kit_checked(&profile, &declarers());
        assert_eq!(
            carried,
            Kit::Carried(resolved.clone()),
            "a kit only its declarers write is carried at the folder it was checked as"
        );
        // A link in a folder anyone writes may be repointed by an agent, at
        // a kit of its own choosing.
        let open = folder.join("open");
        fs::create_dir(&open).expect("a folder anyone writes");
        fs::set_permissions(&open, fs::Permissions::from_mode(0o777)).expect("open to all");
        let repointable = open.join("profile");
        std::os::unix::fs::symlink(&kit, &repointable).expect("a link there to the kit");
        assert_eq!(
            kit_checked(&repointable, &declarers()),
            Kit::Refused {
                given: repointable.clone(),
                why: format!(
                    "an agent could change which kit it is: {} may be written by others than \
                     its owner",
                    // The check names the folder as it resolves, which
                    // differs where the temporary folder is reached
                    // through a link.
                    fs::canonicalize(&open)
                        .expect("the open folder resolves")
                        .display()
                ),
            },
            "a kit reached through a link an agent could repoint is refused"
        );
        // A colon where the kit resolves would split the path into folders
        // nothing checked.
        let coloned = folder.join("a:b");
        fs::create_dir_all(coloned.join("bin")).expect("a kit whose folder holds a colon");
        let linked = folder.join("coloned");
        std::os::unix::fs::symlink(&coloned, &linked).expect("a link to it");
        assert!(
            matches!(kit_checked(&linked, &declarers()), Kit::Refused { why, .. }
                if why.ends_with("which holds a colon")),
            "a kit resolving to a folder with a colon is refused"
        );
    }

    #[test]
    fn a_node_carries_a_kit_only_while_its_declarers_alone_write_each_tool() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let (kit, resolved) = kit_of_three(folder.path());
        let bin = kit.join("bin");
        let carried = kit_checked(&kit, &declarers());
        assert_eq!(
            carried,
            Kit::Carried(resolved.clone()),
            "a kit whose tools only its declarers write is carried"
        );
        assert_eq!(
            kit_said_at_start(&carried),
            format!(
                "puts the realm's kit at {} first on each path, only its declarers able to \
                 change its tools; 3 tools: gcloud gh say\\nit",
                resolved.display()
            ),
            "it is said as it is, a tool's odd name escaped"
        );
        // A hidden entry, which the record leaves out, still sits on the
        // path, and a listed tool may run it.
        fs::write(bin.join(".gh-wrapped"), "").expect("a hidden tool");
        fs::set_permissions(bin.join(".gh-wrapped"), fs::Permissions::from_mode(0o666))
            .expect("one anyone writes");
        assert!(
            matches!(kit_checked(&kit, &declarers()), Kit::Refused { why, .. }
                if why.contains(".gh-wrapped may be written by others")),
            "a hidden tool anyone writes refuses the kit too"
        );
        fs::remove_file(bin.join(".gh-wrapped")).expect("it is taken away");
        fs::set_permissions(bin.join("gh"), fs::Permissions::from_mode(0o666))
            .expect("a tool anyone writes");
        let why = format!(
            "an agent could change what its tools are: {} may be written by others than its \
             owner",
            // Named as the walk reaches it, from the folder it resolves to.
            resolved.join("bin").join("gh").display()
        );
        assert_eq!(
            kit_checked(&kit, &declarers()),
            Kit::Refused {
                given: kit.clone(),
                why: why.clone(),
            },
            "a tool anyone writes, in a bin only its declarers write, refuses the kit"
        );
        assert_eq!(
            kit_said_at_start(&kit_checked(&kit, &declarers())),
            format!(
                "leaves the realm's kit at {} off the path of everything it starts, since \
                 {why}; it is checked as the node starts, so start it again once that is \
                 mended",
                kit.display()
            ),
            "and the node says why as it starts"
        );
        // Why names what it found, so an odd name in it is escaped too.
        fs::set_permissions(bin.join("gh"), fs::Permissions::from_mode(0o755)).expect("gh mended");
        fs::set_permissions(bin.join("say\nit"), fs::Permissions::from_mode(0o666))
            .expect("an oddly named tool anyone writes");
        let said = kit_said_at_start(&kit_checked(&kit, &declarers()));
        assert!(
            !said.contains('\n') && said.contains("say\\nit may be written"),
            "no name in why can start a line of its own: {said}"
        );
    }

    #[test]
    fn a_fence_never_spares_a_shared_tree_on_its_declarations_word() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let env = stored("env");
        let env = env.to_str().expect("a path in words");
        for spare in [
            "--shared-tree",
            "--shared-tree=yes",
            "--shared",
            "--share=yes",
            "--sh",
        ] {
            runs_through(&file, &[env, spare, "--"]);
            assert_eq!(
                launcher(&file, Kind::Strict, &declarers()),
                Err(format!(
                    "its strictly fenced sessions' launcher in {} says {spare}, which spares \
                     a tree shared to the asker; only the node asks that, of a run it found \
                     in such a tree: take it out of the declaration",
                    file.display()
                )),
                "{spare} is refused"
            );
        }
        for kept in ["--kind", "--folder", "--s", "--shard"] {
            runs_through(&file, &[env, kept, "--"]);
            assert!(
                launcher(&file, Kind::Strict, &declarers()).is_ok(),
                "{kept} spares nothing"
            );
        }
    }

    #[test]
    fn a_spare_is_asked_among_the_launchers_own_options_or_not_at_all() {
        let words = |words: &[&str]| {
            words
                .iter()
                .map(|&word| word.to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            sparing(words(&["/nix/store/pi-fence", "--kind", "strict", "--"])),
            words(&[
                "/nix/store/pi-fence",
                "--kind",
                "strict",
                "--shared-tree",
                "--"
            ])
        );
        assert_eq!(
            sparing(words(&[
                "/nix/store/env",
                "--",
                "/nix/store/pi-fence",
                "--kind",
                "strict",
                "--"
            ])),
            words(&[
                "/nix/store/env",
                "--",
                "/nix/store/pi-fence",
                "--kind",
                "strict",
                "--shared-tree",
                "--"
            ]),
            "the -- ending the launcher is pi-fence's, last as core declares it"
        );
        assert_eq!(
            sparing(words(&["/nix/store/pi-fence", "--kind", "strict"])),
            words(&["/nix/store/pi-fence", "--kind", "strict"]),
            "with no -- to end its options, nothing is the launcher's own"
        );
    }

    #[test]
    fn a_fence_ends_its_options_before_an_ask_begins() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let env = stored("env");
        let env = env.to_str().expect("a path in words");
        for runs in [&[env, "FENCED=1"][..], &[env, "--", "FENCED=1"]] {
            runs_through(&file, runs);
            assert_eq!(
                launcher(&file, Kind::Strict, &declarers()),
                Err(format!(
                    "its strictly fenced sessions' launcher in {} doesn't end with --, so \
                     what an ask says after it could be read as the launcher's own options",
                    file.display()
                )),
                "{runs:?} is refused"
            );
        }
    }

    #[test]
    fn a_fence_runs_a_command_only_through_a_program_the_store_holds() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let program = folder.path().join("fence");
        fs::write(&program, "#!/bin/sh\nexec \"$@\"\n").expect("the program is written");
        let program = program.to_str().expect("a path in words");
        runs_through(&file, &[program]);
        assert_eq!(
            launcher(&file, Kind::Strict, &declarers()),
            Err(format!(
                "its strictly fenced sessions' launcher {program} isn't in the Nix store, so \
                 it isn't trusted to fence"
            ))
        );
    }

    #[test]
    fn a_configuration_declares_what_cant_be_measured() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": ["home", "internet"],
                "outlives": ["window_close", "node_restart"],
                "costs_money": false,
                "taints": [{"key": "person-works", "effect": "prefer_not",
                            "why": "its person works here"}]}"#,
        )
        .expect("the configuration is written");
        assert_eq!(
            read(&file),
            Some(Declared {
                pi_fences_itself: false,
                takes_carries: false,
                starts_carried: StartsCarried::No,
                arrives_fenced: ArrivesFenced::No,
                kept: Kept::No,
                reach: vec!["home".to_owned(), "internet".to_owned()],
                probes: BTreeMap::new(),
                outlives: vec![Outlives::WindowClose, Outlives::NodeRestart],
                costs_money: false,
                taints: vec![Taint {
                    key: "person-works".to_owned(),
                    effect: Effect::PreferNot,
                    why: "its person works here".to_owned(),
                }],
                cores: None,
                agents: BTreeMap::new(),
                leaves_at: None,
                within: None,
                hosts: Vec::new(),
                fence: None,
                basin: None,
                sessions_at_most: None,
                kept_lively: None,
                needs_in: Vec::new(),
                prefers_in: Vec::new(),
                trees: None,
                carry_takes: None,
            }),
            "it reads as declared"
        );
    }

    /// A configuration at `file` saying nothing but `also`'s words.
    fn configured(file: &Path, also: &serde_json::Value) {
        let mut said = serde_json::json!({"reach": [], "outlives": [], "costs_money": false,
                                          "taints": []});
        if let (Some(said), Some(also)) = (said.as_object_mut(), also.as_object()) {
            said.extend(also.clone());
        }
        fs::write(file, said.to_string()).expect("the configuration is written");
    }

    /// What the configuration at `file` reads as saying the program
    /// that lays a carried session's work down takes, as the word
    /// crosses the wire: null where it reads as saying none.
    fn carry_takes_at(file: &Path) -> serde_json::Value {
        let read = read(file).expect("the configuration reads");
        serde_json::to_value(read).expect("it is written")["carry_takes"].clone()
    }

    #[test]
    fn a_line_beside_the_configuration_says_what_a_carry_takes() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        let line = r#"{"takes":1,"roomTrees":true}"#;

        fs::write(&beside, format!("{line}\n")).expect("written");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::json!(line),
            "the file's one line, its end trimmed"
        );
        fs::write(&beside, "x".repeat(400)).expect("written");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::json!("x".repeat(400)),
            "a line of the most is read"
        );
        for (no_line, what) in [
            (String::new(), "an empty file"),
            (" \n".to_owned(), "a blank line"),
            ("x".repeat(401), "a line one byte past the most"),
            ("x".repeat(4096), "a line far past the most"),
            (format!("{line}\n{line}\n"), "two lines"),
            ("it takes\u{7}trees".to_owned(), "a control character"),
        ] {
            fs::write(&beside, no_line).expect("written");
            assert_eq!(
                carry_takes_at(&file),
                serde_json::Value::Null,
                "{what} says no line, and spoils nothing else"
            );
        }
        // A link is never followed, whatever it leads to.
        let elsewhere = folder.path().join("elsewhere");
        fs::write(&elsewhere, line).expect("written");
        fs::remove_file(&beside).expect("removed");
        std::os::unix::fs::symlink(&elsewhere, &beside).expect("linked");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::Value::Null,
            "a link says no line"
        );
    }

    #[test]
    fn a_line_beside_stands_over_the_configurations_own_word() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({"carry_takes": " its own word "}));
        assert_eq!(
            carry_takes_at(&file),
            serde_json::json!("its own word"),
            "with no file beside it, its own word is read, as a line is"
        );
        fs::write(folder.path().join("takes"), "the line beside\n").expect("written");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::json!("the line beside"),
            "the file beside it stands over its own word"
        );
        fs::write(folder.path().join("takes"), "").expect("written");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::Value::Null,
            "and a file beside it saying no line stands over it all the same"
        );
    }

    #[test]
    fn a_file_past_a_lines_length_is_no_line_however_it_is_padded() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        // Each opens, once its ends are trimmed, as a line that fits.
        for (no_line, what) in [
            (
                format!("  {}", "x".repeat(401)),
                "a longer line behind two spaces",
            ),
            (
                format!("\n\n\n{}", "x".repeat(500)),
                "one far longer behind blank lines",
            ),
            (
                format!("\n{}\nmore", "x".repeat(400)),
                "a second line past a whole first",
            ),
            (
                format!("short{}\nmore", " ".repeat(400)),
                "a second line past padding",
            ),
        ] {
            fs::write(&beside, no_line).expect("written");
            assert_eq!(
                carry_takes_at(&file),
                serde_json::Value::Null,
                "{what} is no line, and never read as its opening"
            );
        }
        fs::write(&beside, format!("{}\r\n", "x".repeat(400))).expect("written");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::json!("x".repeat(400)),
            "a line of the most with its end is read whole"
        );
    }

    #[test]
    fn a_file_beside_that_is_no_line_leaves_nothing_said_of_what_a_carry_takes() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({"carry_takes": "its own word"}));
        let beside = folder.path().join("takes");
        for (no_line, what) in [
            (String::new(), "an empty file"),
            ("one\ntwo\n".to_owned(), "two lines"),
            ("x".repeat(401), "a line past the most"),
        ] {
            fs::write(&beside, no_line).expect("written");
            let before = crate::lines::said().len();
            assert_eq!(
                carry_takes_at(&file),
                serde_json::Value::Null,
                "{what} stands over the configuration's word and says none"
            );
            let said = crate::lines::said()[before..].join("\n");
            assert!(
                said.contains(&beside.display().to_string()),
                "and the log names the file that says no line: {said}"
            );
        }
        // A link is never followed, and a pipe never waited on.
        let elsewhere = folder.path().join("elsewhere");
        fs::write(&elsewhere, "a line elsewhere").expect("written");
        fs::remove_file(&beside).expect("removed");
        std::os::unix::fs::symlink(&elsewhere, &beside).expect("linked");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::Value::Null,
            "a link stands there too, and says none"
        );
        fs::remove_file(&beside).expect("removed");
        let made = std::process::Command::new("mkfifo")
            .arg(&beside)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        let (read, reading) = (file.clone(), std::sync::mpsc::channel());
        std::thread::spawn(move || reading.0.send(carry_takes_at(&read)));
        assert_eq!(
            reading.1.recv_timeout(std::time::Duration::from_secs(30)),
            Ok(serde_json::Value::Null),
            "a pipe is read at once as saying none, with nobody writing it"
        );
        fs::remove_file(&beside).expect("removed");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::json!("its own word"),
            "with no file beside it, its own word is read again"
        );
    }

    // Our council's round on the stricter reading (9 December 2026)
    // found the log told of such a file at each reading, and a node
    // reads its configuration at each measuring and each start: it is
    // told once while the file says none for the one reason.
    #[test]
    fn a_file_that_says_no_line_is_said_once_while_its_reason_stands() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        let named = beside.display().to_string();
        let said_of_it = || {
            crate::lines::said()
                .iter()
                .filter(|line| line.contains(&named) && line.contains("says nothing of what"))
                .count()
        };
        let reads_none = |times: usize| {
            for _ in 0..times {
                assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
            }
        };
        fs::write(&beside, "").expect("written");
        reads_none(3);
        assert_eq!(said_of_it(), 1, "three readings of one reason say it once");
        fs::write(&beside, "one\ntwo\n").expect("written");
        reads_none(2);
        assert_eq!(said_of_it(), 2, "another reason is said, and once too");
        fs::write(&beside, "a line\n").expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::json!("a line"));
        assert_eq!(said_of_it(), 2, "a line that reads has nothing said of it");
        fs::write(&beside, "one\ntwo\n").expect("written");
        reads_none(2);
        assert_eq!(said_of_it(), 3, "the reason come back is said again, once");
        fs::remove_file(&beside).expect("removed");
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        fs::write(&beside, "one\ntwo\n").expect("written");
        reads_none(2);
        assert_eq!(said_of_it(), 4, "as it is after no file stood there");
    }

    // The same round: one sentence stood for five causes, two of them
    // unseen in the file, and a link was told of as too many of them.
    #[test]
    fn the_log_says_why_a_file_says_no_line() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        let says = |why: &str, what: &str| {
            let before = crate::lines::said().len();
            assert_eq!(carry_takes_at(&file), serde_json::Value::Null, "{what}");
            let said = crate::lines::said()[before..].to_vec();
            let line = format!(
                "{} {why}, so this machine says nothing of what a carry's program takes here",
                beside.display()
            );
            assert!(
                said.iter().any(|one| one.contains(&line)),
                "{what} is told of as it is: {said:?}"
            );
        };
        for (no_line, why, what) in [
            (Vec::new(), "holds no line", "an empty file"),
            (
                b"one\ntwo\n".to_vec(),
                "holds more than one line",
                "two lines",
            ),
            (
                vec![b'x'; 401],
                "holds a line past 400 bytes",
                "a line past the most",
            ),
            (
                b"\xff\xfe".to_vec(),
                "holds bytes that are no UTF-8",
                "bytes that are no text",
            ),
            (
                "\u{feff}a line".as_bytes().to_vec(),
                "holds a character that ends a line or steers how one shows",
                "a line behind a byte-order mark",
            ),
        ] {
            fs::write(&beside, no_line).expect("written");
            says(why, what);
        }
        let elsewhere = folder.path().join("elsewhere");
        fs::write(&elsewhere, "a line elsewhere").expect("written");
        fs::remove_file(&beside).expect("removed");
        std::os::unix::fs::symlink(&elsewhere, &beside).expect("linked");
        says("is a link, which is never followed", "a link");
    }

    // Our council's round on the line said once (10 December 2026):
    // once said, silence read as mended and as still wrong alike, so
    // whoever mended the file had no word that it took. The end of a
    // fault is said, once, as a line read again or as no file.
    #[test]
    fn a_fault_that_ends_is_said_once_to_have_ended() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        let named = beside.display().to_string();
        let said_of_its_end = |how: &str| {
            let line = format!("{named} {how}");
            crate::lines::said()
                .iter()
                .filter(|one| one.contains(&line))
                .count()
        };
        fs::write(&beside, "a line\n").expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::json!("a line"));
        fs::write(&beside, "another line\n").expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::json!("another line"));
        fs::remove_file(&beside).expect("removed");
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        assert!(
            !crate::lines::said().iter().any(|one| one.contains(&named)),
            "nothing is said of a file that never said none"
        );

        fs::write(&beside, "").expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        fs::write(&beside, "a line\n").expect("written");
        for _ in 0..3 {
            assert_eq!(carry_takes_at(&file), serde_json::json!("a line"));
        }
        assert_eq!(
            said_of_its_end("reads as a line again"),
            1,
            "the mend is said once: {:?}",
            crate::lines::said()
        );

        fs::write(&beside, "one\ntwo\n").expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        fs::remove_file(&beside).expect("removed");
        for _ in 0..3 {
            assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        }
        assert_eq!(
            said_of_its_end("no longer stands, so nothing of it is read"),
            1,
            "a file taken away is said once: {:?}",
            crate::lines::said()
        );
        assert_eq!(
            said_of_its_end("reads as a line again"),
            1,
            "and is no mend"
        );
    }

    // The same round: the one line lands in a node's first minute, so
    // a node up for weeks loses it from its journal while the fault
    // stands, and a line lost while the journal was away was never
    // said again. A fault that stands is said again each hour, with
    // how many readings found it between.
    #[tokio::test(start_paused = true)]
    async fn a_fault_that_stands_is_said_again_each_hour_with_what_found_it() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        let fault = format!(
            "{} holds no line, so this machine says nothing of what a carry's program takes here",
            beside.display()
        );
        let said_of_it = || -> Vec<String> {
            crate::lines::said()
                .into_iter()
                .filter(|line| line.contains(&fault))
                .collect()
        };
        let minutes = |most: u64| tokio::time::advance(std::time::Duration::from_secs(most * 60));
        fs::write(&beside, "").expect("written");
        for _ in 0..3 {
            assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        }
        minutes(59).await;
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        assert_eq!(said_of_it().len(), 1, "within the hour it is said once");
        minutes(1).await;
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        let said = said_of_it();
        assert_eq!(said.len(), 2, "the hour over, it is said again: {said:?}");
        assert!(
            said[1].ends_with(", as 3 readings since this was last said found too"),
            "with the readings between: {said:?}"
        );
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        assert_eq!(said_of_it().len(), 2, "and not before another is over");
        minutes(60).await;
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        let said = said_of_it();
        assert_eq!(said.len(), 3, "each hour: {said:?}");
        assert!(
            said[2].ends_with(", as 1 reading since this was last said found too"),
            "counted anew: {said:?}"
        );
    }

    // What our council found proved by no test: a folder, a socket and
    // a file nobody may read each stand there and say none, so the
    // configuration's own word stands no longer, and the log names
    // the file.
    #[test]
    fn what_stands_beside_and_is_no_file_to_read_says_none() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({"carry_takes": "its own word"}));
        let beside = folder.path().join("takes");
        // Each says its own why, which the path alone never showed: a
        // socket told of as a link would have passed.
        let says_none = |what: &str, why: &str| {
            let before = crate::lines::said().len();
            assert_eq!(
                carry_takes_at(&file),
                serde_json::Value::Null,
                "{what} stands over the configuration's word and says none"
            );
            let said = crate::lines::said()[before..].join("\n");
            assert!(
                said.contains(&format!("{} {why}", beside.display())),
                "and the log says of {what} that it {why}: {said}"
            );
        };
        fs::create_dir(&beside).expect("a folder is made");
        says_none("a folder", "is no plain file");
        fs::remove_dir(&beside).expect("removed");
        let bound = std::os::unix::net::UnixListener::bind(&beside).expect("a socket is bound");
        says_none("a socket", "can't be opened as a file of its own: ");
        drop(bound);
        fs::remove_file(&beside).expect("removed");
        fs::write(&beside, "a line nobody may read").expect("written");
        fs::set_permissions(&beside, fs::Permissions::from_mode(0o000)).expect("closed");
        // Whoever reads every file all the same, as root does, reads
        // its line, which is no case of this.
        if fs::read(&beside).is_err() {
            says_none(
                "a file nobody may read",
                "can't be opened as a file of its own: ",
            );
        }
    }

    // The same round found no test of what is kept across a reading
    // cut short: a configuration gone or misshapen ends the reading
    // before the file beside it is looked at, so what was said of
    // that file stands, and its fault isn't said anew once the
    // configuration reads again.
    #[test]
    fn a_reading_cut_short_leaves_what_was_said_of_the_file_standing() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        let named = beside.display().to_string();
        let said_of_it = || {
            crate::lines::said()
                .iter()
                .filter(|line| line.contains(&named))
                .count()
        };
        fs::write(&beside, "").expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        assert_eq!(said_of_it(), 1, "the fault is said");
        fs::remove_file(&file).expect("removed");
        assert_eq!(read(&file), None, "no configuration, no reading");
        fs::write(&file, "{").expect("written");
        assert_eq!(read(&file), None, "nor of one misshapen");
        configured(&file, &serde_json::json!({}));
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        assert_eq!(
            said_of_it(),
            1,
            "and the fault that stood through is not said anew"
        );
    }

    // And every case of a line's length was of one byte a character,
    // so nothing told the most apart as bytes: 200 characters of two
    // bytes are a line and 201 are none.
    #[test]
    fn the_most_a_line_holds_is_counted_in_bytes() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        let most = "\u{e9}".repeat(200);
        fs::write(&beside, &most).expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::json!(most));
        fs::write(&beside, "\u{e9}".repeat(201)).expect("written");
        assert_eq!(carry_takes_at(&file), serde_json::Value::Null);
        let said = crate::lines::said();
        assert!(
            said.iter()
                .any(|line| line
                    .contains(&format!("{} holds a line past 400 bytes", beside.display()))),
            "201 characters of two bytes are past the most: {said:?}"
        );
    }

    // And nothing held the most a file holds from above: a line of
    // the most takes two bytes of ending, and a third makes it no
    // line, though its ends trimmed it would read as one.
    #[test]
    fn a_line_of_the_most_takes_two_bytes_of_ending_and_no_third() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        configured(&file, &serde_json::json!({}));
        let beside = folder.path().join("takes");
        fs::write(&beside, format!("{}\n\n", "x".repeat(400))).expect("written");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::json!("x".repeat(400)),
            "two bytes of ending leave the line whole"
        );
        fs::write(&beside, format!("{}\n\n\n", "x".repeat(400))).expect("written");
        assert_eq!(
            carry_takes_at(&file),
            serde_json::Value::Null,
            "a third is past the most the file holds"
        );
    }

    #[test]
    fn a_line_holds_no_separator_and_no_character_that_steers_how_it_shows() {
        assert_eq!(
            carry_takes_read(" it takes trees \n").as_deref(),
            Some("it takes trees"),
            "a plain line is read"
        );
        for (unseen, what) in [
            ('\u{2028}', "a line separator"),
            ('\u{2029}', "a paragraph separator"),
            ('\u{202e}', "a mark that turns the line's direction"),
            ('\u{200b}', "a space of no width"),
        ] {
            assert_eq!(
                carry_takes_read(&format!("it takes{unseen}trees")),
                None,
                "{what} within it makes it no line"
            );
        }
    }

    #[test]
    fn a_word_of_what_a_carry_takes_that_is_no_line_spoils_only_itself() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        // Read first as a line, so the word is one this build reads.
        configured(&file, &serde_json::json!({"carry_takes": "a line"}));
        assert_eq!(carry_takes_at(&file), serde_json::json!("a line"));
        for no_line in [
            serde_json::json!(7),
            serde_json::json!({"takes": 1}),
            serde_json::json!("x".repeat(401)),
            serde_json::json!("two\nlines"),
            serde_json::json!(""),
        ] {
            configured(&file, &serde_json::json!({"carry_takes": no_line}));
            assert_eq!(
                carry_takes_at(&file),
                serde_json::Value::Null,
                "{no_line} is no line, and the rest still reads"
            );
        }
    }

    #[test]
    fn a_machine_that_costs_money_leaves_or_reaches_a_guarded_network_is_a_worker() {
        let lasting = Declared {
            pi_fences_itself: false,
            takes_carries: false,
            starts_carried: StartsCarried::No,
            arrives_fenced: ArrivesFenced::No,
            kept: Kept::No,
            reach: vec!["home".to_owned(), "internet".to_owned()],
            probes: BTreeMap::new(),
            outlives: Vec::new(),
            costs_money: false,
            taints: Vec::new(),
            cores: None,
            agents: BTreeMap::new(),
            leaves_at: None,
            within: None,
            hosts: Vec::new(),
            fence: None,
            basin: None,
            sessions_at_most: None,
            kept_lively: None,
            needs_in: Vec::new(),
            prefers_in: Vec::new(),
            trees: None,
            carry_takes: None,
        };
        assert!(
            !lasting.is_worker(&Guarded::of(&["cove"])),
            "a machine of the person's own is none"
        );
        for (one, why) in [
            (
                Declared {
                    costs_money: true,
                    ..lasting.clone()
                },
                "it costs money",
            ),
            (
                Declared {
                    leaves_at: Some(jiff::Timestamp::UNIX_EPOCH),
                    ..lasting.clone()
                },
                "it leaves",
            ),
            (
                Declared {
                    reach: vec!["internet".to_owned(), "cove".to_owned()],
                    ..lasting.clone()
                },
                "it reaches a network its judge's node guards",
            ),
        ] {
            assert!(one.is_worker(&Guarded::of(&["cove"])), "a worker, as {why}");
        }
    }

    #[test]
    fn a_fence_reads_by_kind_and_one_misshapen_is_unknown() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": [], "outlives": [], "costs_money": false, "taints": [],
                "fence": {"strict": {"builders": ["remote"], "forges": [],
                                      "secrets": []}}}"#,
        )
        .expect("the configuration is written");
        let strict = Doors {
            builders: BTreeSet::from(["remote".to_owned()]),
            forges: BTreeSet::new(),
            secrets: BTreeSet::new(),
            runs: Vec::new(),
            runs_beside: None,
            accepts: BTreeMap::new(),
            holds_no_agent: false,
        };
        assert_eq!(
            read(&file).and_then(|declared| declared.fence),
            Some(BTreeMap::from([(Kind::Strict, strict)])),
            "each kind it runs reads with its doors"
        );
        fs::write(
            &file,
            r#"{"reach": ["internet"], "outlives": [], "costs_money": false,
                "taints": [], "fence": {"strict": {"builders": ["remote"]}}}"#,
        )
        .expect("the configuration is written");
        let declared = read(&file).expect("the rest still reads");
        assert_eq!(
            (declared.fence, declared.reach),
            (None, vec!["internet".to_owned()]),
            "a fence missing a door is unknown, and spoils nothing else"
        );
    }

    #[test]
    fn a_realm_hears_only_what_its_own_agent_sessions_start_with() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": [], "outlives": [], "costs_money": false, "taints": [],
                "agents": {"work": "pi", "personal": "pi-claude"}}"#,
        )
        .expect("the configuration is written");
        let declared = read(&file).expect("it reads");
        assert_eq!(
            declared.clone().in_realm("personal").agents,
            BTreeMap::from([("personal".to_owned(), "pi-claude".to_owned())]),
            "the personal realm hears its own command and nothing of work"
        );
        assert!(
            declared.in_realm("elsewhere").agents.is_empty(),
            "a realm the machine starts no agent in hears none"
        );
    }

    #[test]
    fn nothing_is_known_where_nothing_is_declared_as_this_build_reads_it() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        assert_eq!(read(&file), None, "no configuration declares nothing");
        fs::write(&file, r#"{"reach": ["home"]}"#).expect("written");
        assert_eq!(read(&file), None, "a part left out is never guessed");
        fs::write(
            &file,
            r#"{"reach": [], "outlives": ["moving"], "costs_money": false, "taints": []}"#,
        )
        .expect("written");
        assert_eq!(read(&file), None, "nor is a word this build doesn't know");
    }

    /// Each line said on this thread that holds `words`.
    fn lines_with(words: &str) -> Vec<String> {
        (crate::lines::said().into_iter())
            .filter(|line| line.contains(words))
            .collect()
    }

    // A machine's own file is read whole or not at all, whatever a
    // reader elsewhere makes of a word it doesn't know.
    #[test]
    fn a_file_saying_an_effect_or_a_probe_unknown_here_declares_nothing_known() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        for said in [
            r#"{"reach": [], "outlives": [], "costs_money": false, "taints":
                [{"key": "person-works", "effect": "mostly", "why": "a person works here"}]}"#,
            r#"{"reach": [], "probes": {"home": {"ping": "192.0.2.1"}}, "outlives": [],
                "costs_money": false, "taints": []}"#,
            r#"{"reach": [], "outlives": ["sleep", "moving"], "costs_money": false,
                "taints": []}"#,
            // A taint, or the whole of it, said as a list reads as one
            // said by its fields does, so it is asked the same.
            r#"{"reach": [], "outlives": [], "costs_money": false, "taints":
                [["person-works", "mostly", "a person works here"]]}"#,
            r#"[[], {"home": {"ping": "192.0.2.1"}}, ["moving"], false, []]"#,
        ] {
            fs::write(&file, said).expect("written");
            let before = lines_with("declares isn't read").len();
            assert_eq!(read(&file), None, "{said}");
            assert_eq!(
                lines_with("declares isn't read").len(),
                before + 1,
                "and the log is told once: {said}"
            );
            assert_eq!(
                lines_with("which this build doesn't know"),
                [""; 0],
                "in no words of a machine heard from elsewhere: {said}"
            );
        }
    }

    /// What a machine elsewhere declares, as a reader hears it: the
    /// least a machine says, and `with` over it.
    fn heard(with: &serde_json::Value) -> Result<Declared, String> {
        let mut said = serde_json::json!({
            "reach": [], "outlives": [], "costs_money": false, "taints": [],
        });
        for (key, value) in with.as_object().expect("a map") {
            said[key] = value.clone();
        }
        serde_json::from_value(said).map_err(|refused| refused.to_string())
    }

    // A part in no shape a machine says it in is refused, word or no.
    #[test]
    fn what_a_machine_declares_is_still_refused_where_a_part_is_in_no_shape() {
        for said in [
            serde_json::json!({"outlives": "sleep"}),
            serde_json::json!({"taints": [{"key": "costs", "why": "it costs money"}]}),
            serde_json::json!({"probes": ["home"]}),
        ] {
            assert!(heard(&said).is_err(), "a shape, not a word: {said}");
        }
    }

    #[test]
    fn a_file_not_read_for_a_word_unknown_here_says_which_word() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        for (said, which) in [
            (
                r#"{"reach": [], "outlives": ["sleep", "moving"], "costs_money": false,
                    "taints": []}"#,
                "what a machine outlives said as `moving`",
            ),
            (
                r#"{"reach": [], "outlives": [], "costs_money": false, "taints":
                    [{"key": "person-works", "effect": "mostly", "why": "a person works"}]}"#,
                "how hard a taint refuses said as `mostly`",
            ),
            (
                r#"{"reach": [], "probes": {"home": {"ping": "192.0.2.1"}}, "outlives": [],
                    "costs_money": false, "taints": []}"#,
                "a network's probe said as `ping`",
            ),
            // One of a kind known here in a shape that isn't is named by
            // its kind too, as one this build doesn't read.
            (
                r#"{"reach": [], "probes": {"home": {"connect": 22}}, "outlives": [],
                    "costs_money": false, "taints": []}"#,
                "a network's probe said as `connect`",
            ),
        ] {
            fs::write(&file, said).expect("written");
            assert_eq!(read(&file), None, "{said}");
            let line = format!(
                "what {} declares isn't read: this build doesn't read {which}",
                file.display()
            );
            assert_eq!(lines_with(which), [line], "the log names the word");
        }
    }

    // The council on #1474: these three were the words of a machine's
    // `declared` still read strictly, each costing a reader a build
    // behind every machine in the answer.
    #[test]
    fn something_a_machine_outlives_in_a_word_unknown_here_is_left_out() {
        let said = serde_json::json!({"outlives": ["sleep", "moving", "reboot", 3]});
        assert_eq!(
            heard(&said).map(|declared| declared.outlives),
            Ok(vec![Outlives::Sleep, Outlives::Reboot]),
            "those known here are kept, in their order"
        );
        assert_eq!(
            lines_with("outlives"),
            [
                "what a machine outlives was said as `moving`, which this build doesn't know \
                 and is left out, so it reads as not outliving it",
                "what a machine outlives was said as a number, which this build doesn't know \
                 and is left out, so it reads as not outliving it",
            ],
            "and each left out is said"
        );
    }

    #[test]
    fn a_taint_that_refuses_in_a_word_unknown_here_reads_as_never() {
        let taint = |key: &str, effect: serde_json::Value| serde_json::json!({"key": key, "effect": effect, "why": "as its machine says"});
        let said = serde_json::json!({"taints": [
            taint("person-works", "mostly".into()),
            taint("costs", "prefer_not".into()),
            taint("quiet", serde_json::Value::Null),
        ]});
        let read = heard(&said).expect("it reads");
        let effects: Vec<Effect> = read.taints.iter().map(|taint| taint.effect).collect();
        assert_eq!(
            effects,
            [Effect::Never, Effect::PreferNot, Effect::Never],
            "an unknown effect refuses as hard as any does, never softer"
        );
        assert_eq!(
            serde_json::to_value(&read.taints[0]).expect("it writes")["effect"],
            "never",
            "and is said on as it was read"
        );
        assert_eq!(
            lines_with("a taint refuses"),
            [
                "how hard a taint refuses was said as `mostly`, which this build doesn't know \
                 and reads as never",
                "how hard a taint refuses was said as nothing, which this build doesn't know \
                 and reads as never",
            ],
            "and each is said"
        );
    }

    // A probe's name is what keeps its network the person's own, and a
    // room reaching a guarded one a worker, so one of a later build's kind
    // keeps its name and is written on as it was said.
    #[test]
    fn a_probe_of_a_kind_unknown_here_is_kept_as_it_was_said() {
        let said = serde_json::json!({"probes": {
            "home": {"ping": "192.0.2.1"},
            "lab": {"connect": "192.0.2.2:22"},
            "office": {"connect": 22},
            "yard": "always",
        }});
        let probes = heard(&said).map(|declared| declared.probes);
        assert_eq!(
            probes.as_ref().map(|probes| probes.get("lab")),
            Ok(Some(&Probe::Connect("192.0.2.2:22".to_owned()))),
            "the one known here reads as it did"
        );
        assert_eq!(
            probes.map(|probes| serde_json::json!({ "probes": probes })),
            Ok(said),
            "and each this build doesn't know keeps its network, written on as said"
        );
        let line = |kind: &str| {
            format!(
                "a network's probe was said as `{kind}`, which this build doesn't know and is \
                 kept as said, so its network reads as its machine says it reached"
            )
        };
        assert_eq!(
            lines_with("probe"),
            [line("ping"), line("connect"), line("always")],
            "and each kept so is said by its kind"
        );
    }

    #[test]
    fn a_probe_connects_or_runs_a_command() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": ["internet"],
                "probes": {"home": {"connect": "192.0.2.1:53"},
                           "office": {"run": ["test", "-e", "/run/office"]}},
                "outlives": [], "costs_money": false, "taints": []}"#,
        )
        .expect("the configuration is written");
        let probes = read(&file).map(|declared| declared.probes);
        assert_eq!(
            probes,
            Some(BTreeMap::from([
                ("home".to_owned(), Probe::Connect("192.0.2.1:53".to_owned())),
                (
                    "office".to_owned(),
                    Probe::Run(vec![
                        "test".to_owned(),
                        "-e".to_owned(),
                        "/run/office".to_owned()
                    ])
                ),
            ])),
            "each probe reads as the kind it names"
        );
    }

    #[test]
    fn a_machine_given_a_share_of_its_host_says_how_many_processors() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": [], "outlives": [], "costs_money": true, "taints": [],
                "cores": 4}"#,
        )
        .expect("the configuration is written");
        assert_eq!(
            read(&file).and_then(|declared| declared.cores),
            Some(4),
            "the processors it is given read as declared"
        );
    }

    #[test]
    fn a_machine_lent_for_a_while_says_when_it_leaves() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": [], "outlives": [], "costs_money": true, "taints": [],
                "leaves_at": "2026-10-30T02:18:25Z"}"#,
        )
        .expect("the configuration is written");
        let declared = read(&file).expect("it reads");
        let leaves: jiff::Timestamp = "2026-10-30T02:18:25Z".parse().expect("a time");
        assert_eq!(declared.leaves_at, Some(leaves), "it reads as declared");
        assert!(
            !declared.has_left(leaves - jiff::SignedDuration::from_secs(1)),
            "it is still here a moment before"
        );
        assert!(
            declared.has_left(leaves),
            "and has left once its time comes"
        );

        fs::write(
            &file,
            r#"{"reach": [], "outlives": [], "costs_money": true, "taints": [],
                "leaves_at": "soon"}"#,
        )
        .expect("written");
        assert_eq!(
            read(&file),
            None,
            "a time this build can't read is never guessed"
        );
    }

    #[test]
    fn a_machine_kept_lively_reads_its_ceiling_and_a_misshapen_one_holds_it_no_less() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let with = |lively: &str| {
            format!(
                r#"{{"reach": ["internet"], "outlives": [], "costs_money": false,
                    "taints": [], "kept_lively": {lively}}}"#
            )
        };
        // As core.nix writes it, with and without the memory it keeps and
        // the memory and disk pressure it holds to, and where it reads the
        // disks'.
        let (none, from): (&[&str], &[&str]) = (&[], &["agents.slice", "jobs.slice"]);
        for (said, memory_available, memory_full, io_full, io_full_from) in [
            (
                r#"{"cpu": 28, "memory_available": 25769803776}"#,
                Some(24 << 30),
                None,
                None,
                none,
            ),
            (r#"{"cpu": 28}"#, None, None, None, none),
            (
                r#"{"cpu": 28, "memory_available": 25769803776, "memory_full": 3}"#,
                Some(24 << 30),
                Some(3),
                None,
                none,
            ),
            (r#"{"cpu": 28, "io_full": 1}"#, None, None, Some(1), none),
            (
                r#"{"cpu": 28, "io_full": 1, "io_full_from": ["agents.slice", "jobs.slice"]}"#,
                None,
                None,
                Some(1),
                from,
            ),
        ] {
            fs::write(&file, with(said)).expect("written");
            let declared = read(&file).expect("it reads");
            assert_eq!(
                declared.kept_lively,
                Some(Lively {
                    cpu: 28,
                    memory_available,
                    memory_full,
                    io_full,
                    io_full_from: io_full_from.iter().map(ToString::to_string).collect(),
                    misshapen: Vec::new(),
                }),
                "{said} reads as declared"
            );
            assert_eq!(
                serde_json::to_value(&declared).expect("it says itself")["kept_lively"],
                serde_json::from_str::<serde_json::Value>(said).expect("json"),
                "and is said again as it was"
            );
            assert!(
                ceiling_read(said).1.is_empty(),
                "and {said} is said on no line"
            );
        }
        // A misshapen part reads the strict way and is said on the log,
        // never spoiling the rest of the ceiling or the declaration.
        let strictest = Lively {
            memory_full: Some(0),
            io_full: Some(0),
            ..kept(0, Some(u64::MAX))
        };
        for (misshapen, read_as) in [
            ("28", strictest),
            (r#"{"cpu": 28.5}"#, kept(28, None)),
            (r#"{"cpu": 0.28}"#, kept(0, None)),
            (r#"{"cpu": "28"}"#, kept(0, None)),
            (r#"{"cpu": -1}"#, kept(0, None)),
            (
                r#"{"cpu": 28, "memory_available": "16G"}"#,
                kept(28, Some(u64::MAX)),
            ),
            (r#"{"cpu": 28, "memory_available": 1.5}"#, kept(28, Some(2))),
            (
                r#"{"cpu": 28, "memory_available": -1}"#,
                kept(28, Some(u64::MAX)),
            ),
            (
                r#"{"cpu": 28, "memory_available": -0.5}"#,
                kept(28, Some(u64::MAX)),
            ),
            (r#"{"memory_available": 1024}"#, kept(0, Some(1024))),
        ] {
            let (lively, said) = ceiling_read(misshapen);
            assert_eq!(
                lively,
                Some(read_as),
                "{misshapen} holds it no less, the rest of the declaration standing"
            );
            assert!(
                said.len() == 1 && said[0].contains("ceiling"),
                "and {misshapen} is said on the log, naming what declared it: {said:?}"
            );
        }
        assert_eq!(
            ceiling_read("null"),
            (None, Vec::new()),
            "a ceiling of null keeps none, without a word"
        );
    }

    /// A ceiling of `cpu` and the memory it keeps available alone.
    fn kept(cpu: u32, memory_available: Option<u64>) -> Lively {
        Lively {
            cpu,
            memory_available,
            memory_full: None,
            io_full: None,
            io_full_from: Vec::new(),
            misshapen: Vec::new(),
        }
    }

    // Another machine's ceiling is its node's to say, so one heard is read
    // without a word: the strict reading a node sends on, and one in a
    // shape this build doesn't read.
    #[test]
    fn a_ceiling_heard_from_another_machine_is_read_without_a_word() {
        let lively = |said: serde_json::Value| -> Lively {
            serde_json::from_value(said).expect("a ceiling reads")
        };
        let before = crate::lines::said().len();
        let heard =
            lively(serde_json::json!({"cpu": "zq-heard-9", "io_full_from": ["zq-heard-9", 1]}));
        assert_eq!(heard.cpu, 0, "held no less");
        assert!(
            !crate::lines::said()[before..]
                .iter()
                .any(|line| line.contains("zq-heard-9")),
            "and said on no line here"
        );
        for misshapen in [
            serde_json::json!(28),
            serde_json::json!({"cpu": 28.5, "memory_available": "16G", "memory_full": -1,
                "io_full": 3.5, "io_full_from": ["agents.slice", 1]}),
        ] {
            let strict = lively(misshapen);
            let again = lively(serde_json::to_value(&strict).expect("it says itself"));
            assert_eq!(again, strict, "the strict reading reads as itself");
        }
    }

    // A part this build doesn't read holds nothing, as one older than a
    // part does, so it is said, since a misspelt part loosens the ceiling.
    #[test]
    fn a_part_this_build_does_not_read_is_said() {
        let (lively, said) = ceiling_read(r#"{"cpu": 28, "memory_ful": 3}"#);
        assert_eq!(
            lively.map(|lively| (lively.cpu, lively.memory_full)),
            Some((28, None))
        );
        assert!(
            said.len() == 1 && said[0].contains("memory_ful"),
            "it is said by name: {said:?}"
        );
        // However many parts it doesn't read, a read says them in one line.
        let (_, said) = ceiling_read(r#"{"cpu": 28, "memory_ful": 3, "io_ful": 4, "cpus": 5}"#);
        assert!(
            said.len() == 1
                && ["memory_ful", "io_ful", "cpus"]
                    .iter()
                    .all(|part| said[0].contains(part)),
            "each is named in one line: {said:?}"
        );
    }

    // A quote is cut after it is escaped, so the most it quotes holds
    // whatever characters the part is written in.
    #[test]
    fn a_quote_is_short_however_it_is_escaped() {
        let said = quoted(&"\u{202e}".repeat(200));
        assert!(
            said.len() <= QUOTED + "…".len() && !said.contains('\u{202e}'),
            "{} bytes: {said}",
            said.len()
        );
        // An escape the cut would fall within is left out whole.
        let cut = quoted(&format!(
            "{}\u{202e}{}",
            "a".repeat(QUOTED - 5),
            "b".repeat(9)
        ));
        assert_eq!(
            cut,
            format!("{}…", "a".repeat(QUOTED - 5)),
            "never half an escape"
        );
    }

    // A percent past 100 turns its part off as surely as no part does, so
    // it reads as the strictest, as any number out of range does; and
    // what a misshapen part is quoted as on the log is kept short.
    #[test]
    fn a_ceiling_part_past_its_range_reads_strict_and_is_quoted_short() {
        let lively = |said: serde_json::Value| {
            let (lively, said) = ceiling_read(&said.to_string());
            (lively.expect("kept lively"), said)
        };
        for part in ["cpu", "memory_full", "io_full"] {
            let (read, said) = lively(serde_json::json!({"cpu": 28, part: 100}));
            assert_eq!(said, Vec::<String>::new(), "100 is a percent");
            let (read_past, said_past) = lively(serde_json::json!({"cpu": 28, part: 150}));
            let (read_just_past, said_just_past) =
                lively(serde_json::json!({"cpu": 28, part: 100.5}));
            let of = |lively: &Lively| match part {
                "cpu" => Some(lively.cpu),
                "memory_full" => lively.memory_full,
                _ => lively.io_full,
            };
            assert_eq!(
                (of(&read), of(&read_past), of(&read_just_past)),
                (Some(100), Some(0), Some(0)),
                "a {part} of 150 or 100.5 reads as 0, the strictest"
            );
            assert!(
                [said_past, said_just_past]
                    .iter()
                    .all(|said| said.len() == 1 && said[0].contains(&format!("ceiling's {part} "))),
                "each said on the log by name"
            );
        }
        let long = "w".repeat(10_000);
        let (read, said) = lively(serde_json::json!({ "cpu": long }));
        assert_eq!(read.cpu, 0);
        assert!(
            said.len() == 1 && said[0].len() < 600,
            "a long part is quoted short: {:?}",
            said.iter().map(String::len).collect::<Vec<_>>()
        );
    }

    #[test]
    fn groups_to_read_disk_pressure_from_in_another_shape_read_the_machines_too() {
        let (list, names) = ("aren't a list", "that aren't names");
        for (groups, read_as, said) in [
            (r#""agents.slice""#, &[][..], Some(list)),
            ("[1]", &[""][..], Some(names)),
            (
                r#"["agents.slice", {"agents": 1}]"#,
                &["agents.slice", ""][..],
                Some(names),
            ),
            (
                r#"["agents.slice", ""]"#,
                &["agents.slice", ""][..],
                Some(names),
            ),
            (r#"{"agents": 1}"#, &[][..], Some(list)),
            ("null", &[][..], None),
        ] {
            let (lively, lines) = ceiling_read(&format!(
                r#"{{"cpu": 28, "io_full": 1, "io_full_from": {groups}}}"#
            ));
            let lively = lively.expect("still kept lively");
            // A group naming none is one its node reads the machine's
            // disks beside, and no list at all reads only the machine's.
            assert_eq!(
                (lively.cpu, lively.io_full, lively.io_full_from),
                (
                    28,
                    Some(1),
                    read_as.iter().map(ToString::to_string).collect()
                ),
                "groups of {groups} read its disks with the machine's, the rest standing"
            );
            assert_eq!(
                lines.len(),
                usize::from(said.is_some()),
                "groups of {groups} are said on the log as ones that {said:?}: {lines:?}"
            );
            assert!(
                said.is_none_or(|said| lines[0].contains(said)),
                "groups of {groups} are said on the log as ones that {said:?}: {lines:?}"
            );
        }
        // However many groups aren't names, a read says them in one line.
        let (_, said) = ceiling_read(
            r#"{"cpu": 28, "io_full": 1, "io_full_from": [{"g": "zq7"}, {"g": "zq7"}, 7]}"#,
        );
        assert!(
            said.len() == 1 && said[0].contains("zq7"),
            "one line: {said:?}"
        );
        // A ceiling with no disk part says nothing of its groups, in any
        // shape, since they matter to no part.
        for groups in [r#"[1, ""]"#, r#""agents.slice""#] {
            let (_, said) = ceiling_read(&format!(r#"{{"cpu": 28, "io_full_from": {groups}}}"#));
            assert!(said.is_empty(), "groups of {groups} say nothing: {said:?}");
        }
    }

    #[test]
    fn a_pressure_ceiling_in_another_shape_reads_as_a_stricter_whole_percent() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let lively_of = |said: &str| {
            fs::write(
                &file,
                format!(
                    r#"{{"reach": ["internet"], "outlives": [], "costs_money": false,
                        "taints": [], "kept_lively": {said}}}"#
                ),
            )
            .expect("written");
            read(&file)
                .expect("it reads")
                .kept_lively
                .expect("still kept lively")
        };
        for (name, kept) in [("memory_full", "io_full"), ("io_full", "memory_full")] {
            for (part, read_as) in [
                ("0.5", Some(0)),
                ("3.5", Some(3)),
                (r#""3""#, Some(0)),
                ("-1", Some(0)),
                ("280", Some(0)),
                ("100.5", Some(0)),
                ("null", None),
            ] {
                let lively = lively_of(&format!(
                    r#"{{"cpu": 28, "memory_available": 1024, "{kept}": 2, "{name}": {part}}}"#
                ));
                let (read, other) = if name == "memory_full" {
                    (lively.memory_full, lively.io_full)
                } else {
                    (lively.io_full, lively.memory_full)
                };
                assert_eq!(
                    (lively.cpu, lively.memory_available, read, other),
                    (28, Some(1024), read_as, Some(2)),
                    "a {name} of {part} holds it no less, the rest of its ceiling standing"
                );
            }
        }
        assert_eq!(
            ceiling_read(r#"{"cpu": 28.0, "memory_available": 8e9, "io_full": 1.0}"#),
            (
                Some(Lively {
                    cpu: 28,
                    memory_available: Some(8_000_000_000),
                    memory_full: None,
                    io_full: Some(1),
                    io_full_from: Vec::new(),
                    misshapen: Vec::new(),
                }),
                Vec::new()
            ),
            "a whole number written with a fraction reads as itself, without a word"
        );
    }

    #[test]
    fn what_work_would_rather_reads_as_written_and_a_misshapen_rule_spoils_only_it() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let with = |rules: &str| {
            format!(
                r#"{{"reach": ["internet"], "outlives": [], "costs_money": false,
                    "taints": [], "basin": "pond", "prefers_in": {rules}}}"#
            )
        };
        let rule = r#"{"folders": ["repo"], "words": ["forge.example/repo"],
            "prefers": [{"machine": "tern"}, "cloud"], "begins_in": "repo/trees",
            "told": "Cut a tree of your own."}"#;
        let bare = r#"{"words": ["forge.example/repo"], "prefers": ["cloud"]}"#;
        let read_as = vec![
            PrefersIn {
                folders: vec![PathBuf::from("repo")],
                words: vec!["forge.example/repo".to_owned()],
                prefers: vec![Need::Machine("tern".to_owned()), Need::Cloud],
                begins_in: Some(PathBuf::from("repo/trees")),
                told: Some("Cut a tree of your own.".to_owned()),
            },
            PrefersIn {
                folders: Vec::new(),
                words: vec!["forge.example/repo".to_owned()],
                prefers: vec![Need::Cloud],
                begins_in: None,
                told: None,
            },
        ];
        // As core.nix writes it, and said again as it was.
        fs::write(&file, with(&format!("[{rule}, {bare}]"))).expect("written");
        let declared = read(&file).expect("it reads");
        assert_eq!(declared.prefers_in, read_as, "it reads as declared");
        assert!(declared.needs_in.is_empty(), "and needs nothing");
        assert_eq!(
            serde_json::to_value(&declared).expect("it says itself")["prefers_in"],
            serde_json::from_str::<serde_json::Value>(&format!("[{rule}, {bare}]")).expect("json"),
            "and is said again as it was"
        );
        // Beside one this build can't read, which alone is left out.
        for misshapen in [
            r#"{"folders": ["repo"], "prefers": [{"colour": "blue"}]}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "begins_in": 7}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "told": ["cut"]}"#,
            r#"{"folders": ["repo"]}"#,
            r#"{"folders": ["repo"], "prefers": [], "begins_in": "repo/trees"}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "begins_in": ""}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "begins_in": "."}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "begins_in": "/"}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "begins_in": "~/repo/trees"}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "begins_in": "repo/../.."}"#,
            r#"{"folders": ["repo"], "prefers": ["cloud"], "begins_in": "/srv/../home"}"#,
        ] {
            fs::write(&file, with(&format!("[{misshapen}, {rule}, {bare}]"))).expect("written");
            let spoiled = read(&file).expect("a misshapen rule spoils only itself");
            assert_eq!(
                spoiled.prefers_in, read_as,
                "{misshapen} is left out and the rules beside it kept"
            );
            assert_eq!(spoiled.basin.as_deref(), Some("pond"));
        }
        // Told more than a sprout's seed holds, it is read whole, and said
        // only of each sprout it unseeds, never on reading, since a
        // declaration is read again each round and from other machines.
        let long = "t".repeat(4001);
        let rule = format!(r#"{{"folders": ["repo"], "prefers": ["cloud"], "told": "{long}"}}"#);
        fs::write(&file, with(&format!("[{rule}]"))).expect("written");
        let before = crate::lines::said().len();
        let told = read(&file).expect("it reads").prefers_in[0].told.clone();
        assert_eq!(told, Some(long), "a rule told long is read whole");
        let said = crate::lines::said();
        assert!(
            !said[before..].iter().any(|line| line.contains("UTF-16")),
            "and nothing said of its length: {said:?}"
        );
        fs::write(&file, with(r#""repo""#)).expect("written");
        let spoiled = read(&file).expect("rules not in a list spoil only themselves");
        assert!(spoiled.prefers_in.is_empty() && spoiled.reach == ["internet"]);
    }

    // KP0L6A, reading #1051: a rule naming cores read, and every sprout
    // it matched was then refused at its start, naming neither the rule
    // nor its folder. Its council: left out whole, the rule's other
    // needs went with its cores, and its work was placed with none.
    #[test]
    fn cores_are_left_out_of_a_rule_as_it_is_read_and_the_rest_of_it_stands() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let declared = r#"{"reach": [], "outlives": [], "costs_money": false, "taints": [],
            "needs_in": [
                {"folders": ["build"], "needs": [{"reach": "inner"}, {"cores": 12}]},
                {"folders": ["repo"], "needs": [{"system": "linux"}]}],
            "prefers_in": [
                {"folders": ["build"], "prefers": [{"cores": 12}]},
                {"folders": ["repo"], "prefers": [{"cores": 4}, "cloud"]}]}"#;
        fs::write(&file, declared).expect("written");
        let before = crate::lines::said().len();
        let read = read(&file).expect("a rule naming cores spoils nothing beside them");
        let needs: Vec<_> = read.needs_in.iter().map(|rule| &rule.needs).collect();
        assert_eq!(
            needs,
            [
                &vec![Need::Reach("inner".to_owned())],
                &vec![Need::System("linux".to_owned())]
            ],
            "a rule needing cores keeps what else it needs, so its work is still held to it"
        );
        let prefers: Vec<_> = read.prefers_in.iter().map(|rule| &rule.prefers).collect();
        assert_eq!(
            prefers,
            [&vec![Need::Cloud]],
            "a rule preferring cores prefers what else it names, and one naming them \
             alone prefers nothing, so it is left out as such a rule is"
        );
        let said = crate::lines::said();
        let why = |rule: &str| {
            said[before..]
                .iter()
                .filter(|line| line.contains(rule) && line.contains("cores are a run's need"))
                .count()
        };
        assert_eq!(
            (
                why("needs_in rule 0"),
                why("prefers_in rule 0"),
                why("prefers_in rule 1")
            ),
            (1, 1, 1),
            "each is said once with its place in the list and why: {said:?}"
        );
    }

    // Memory is a run's need as cores are, so a rule naming it would
    // have every sprout it matches refused the same way.
    #[test]
    fn memory_is_left_out_of_a_rule_as_it_is_read_and_the_rest_of_it_stands() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let declared = r#"{"reach": [], "outlives": [], "costs_money": false, "taints": [],
            "needs_in": [
                {"folders": ["build"], "needs": [{"memory": 64}, {"reach": "inner"}, {"cores": 12}]},
                {"folders": ["repo"], "needs": [{"system": "linux"}]}],
            "prefers_in": [
                {"folders": ["build"], "prefers": [{"memory": 64}]},
                {"folders": ["repo"], "prefers": ["cloud", {"memory": 8}]}]}"#;
        fs::write(&file, declared).expect("written");
        let before = crate::lines::said().len();
        let read = read(&file).expect("a rule naming memory spoils nothing beside it");
        let needs: Vec<_> = read.needs_in.iter().map(|rule| &rule.needs).collect();
        assert_eq!(
            needs,
            [
                &vec![Need::Reach("inner".to_owned())],
                &vec![Need::System("linux".to_owned())]
            ],
            "a rule needing memory keeps what else it needs, its cores left out besides"
        );
        let prefers: Vec<_> = read.prefers_in.iter().map(|rule| &rule.prefers).collect();
        assert_eq!(
            prefers,
            [&vec![Need::Cloud]],
            "a rule preferring memory prefers what else it names, and one naming it \
             alone prefers nothing, so it is left out as such a rule is"
        );
        let said = crate::lines::said();
        let why = |rule: &str, words: &str| {
            said[before..]
                .iter()
                .filter(|line| line.contains(rule) && line.contains(words))
                .count()
        };
        let memory = "names memory, and memory is a run's need, never a start's";
        assert_eq!(
            (
                why("needs_in rule 0", memory),
                why("prefers_in rule 0", memory),
                why("prefers_in rule 1", memory),
                why("needs_in rule 0", "cores are a run's need")
            ),
            (1, 1, 1, 1),
            "each is said once with its place in the list and why: {said:?}"
        );
    }

    #[test]
    fn what_work_needs_reads_as_written_and_a_misshapen_rule_spoils_only_it() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let with = |rules: &str| {
            format!(
                r#"{{"reach": ["internet"], "outlives": [], "costs_money": false,
                    "taints": [], "basin": "pond", "needs_in": {rules}}}"#
            )
        };
        let rule = r#"{"folders": ["zone"], "words": ["forge.example"],
            "needs": [{"reach": "inner"}, "cloud"]}"#;
        let read_as = vec![NeedsIn {
            folders: vec![PathBuf::from("zone")],
            words: vec!["forge.example".to_owned()],
            needs: vec![Need::Reach("inner".to_owned()), Need::Cloud],
        }];
        // As core.nix writes it, and said again as it was.
        fs::write(&file, with(&format!("[{rule}]"))).expect("written");
        let declared = read(&file).expect("it reads");
        assert_eq!(declared.needs_in, read_as, "it reads as declared");
        assert_eq!(
            serde_json::to_value(&declared).expect("it says itself")["needs_in"],
            serde_json::from_str::<serde_json::Value>(&format!("[{rule}]")).expect("json"),
            "and is said again as it was"
        );
        // Beside one this build can't read, which alone is left out.
        for misshapen in [
            r#"{"folders": ["zone"], "needs": [{"colour": "blue"}]}"#,
            r#"{"folders": ["zone"], "needs": "cloud"}"#,
            r#"{"folders": "zone", "needs": ["cloud"]}"#,
            r#"{"folders": ["zone"]}"#,
            r#""zone""#,
        ] {
            fs::write(&file, with(&format!("[{misshapen}, {rule}]"))).expect("written");
            let spoiled = read(&file).expect("a misshapen rule spoils only itself");
            assert_eq!(
                spoiled.needs_in, read_as,
                "{misshapen} is left out and the rule beside it kept"
            );
            assert_eq!(
                spoiled.basin.as_deref(),
                Some("pond"),
                "{misshapen} leaves the rest of the declaration standing"
            );
        }
        // Rules not in a list are none, the rest standing.
        for misshapen in [r#""zone""#, "7", "null", rule] {
            fs::write(&file, with(misshapen)).expect("written");
            let spoiled = read(&file).expect("misshapen rules spoil only themselves");
            assert!(spoiled.needs_in.is_empty(), "{misshapen} reads as no rule");
            assert_eq!(
                spoiled.reach,
                ["internet"],
                "{misshapen} leaves the rest standing"
            );
        }
    }

    #[test]
    fn a_machine_declares_how_a_start_cuts_a_tree_and_a_misshapen_way_spoils_only_it() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let saying = |trees: &str| {
            fs::write(
                &file,
                format!(
                    r#"{{"reach": ["internet"], "outlives": [], "costs_money": true,
                        "taints": []{trees}}}"#
                ),
            )
            .expect("the configuration is written");
            read(&file).expect("it reads")
        };
        let declared = saying(r#", "trees": {"cut": "/nix/store/cut/bin/cut"}"#);
        assert_eq!(
            declared.trees,
            Some(Trees {
                cut: PathBuf::from("/nix/store/cut/bin/cut"),
                own: None,
            }),
            "the way to cut one reads as declared"
        );
        let said = serde_json::to_value(&declared).expect("it says itself");
        assert_eq!(
            said["trees"]["cut"], "/nix/store/cut/bin/cut",
            "and is said again when the declaration is written out"
        );
        let none = saying("");
        assert_eq!(none.trees, None, "a machine saying none cuts none");
        assert!(
            !serde_json::to_string(&none)
                .expect("it says itself")
                .contains("trees"),
            "and says nothing of it"
        );
        for misshapen in [
            "7",
            r#""/nix/store/cut/bin/cut""#,
            r#"{"cut": 7}"#,
            r#"{"cut": "cut"}"#,
            r#"{"cut": ""}"#,
            "{}",
        ] {
            let spoiled = saying(&format!(r#", "trees": {misshapen}"#));
            assert_eq!(spoiled.trees, None, "{misshapen} names no way to cut one");
            assert!(
                spoiled.costs_money && spoiled.reach == ["internet"],
                "{misshapen} leaves the rest of the declaration standing"
            );
        }
    }

    // A room's sessions run as another account than its node's, whose
    // home the node can't write, so a lane asked for with no repository
    // had no folder of its own there (a trial of 11 December 2026). The
    // machine declares the program that makes one beside its cut.
    #[test]
    fn a_machine_declares_what_makes_a_sprouts_own_folder_beside_its_cut() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": ["internet"], "outlives": [], "costs_money": true, "taints": [],
                "trees": {"cut": "/nix/store/cut/bin/cut", "own": "/nix/store/own/bin/own"}}"#,
        )
        .expect("the configuration is written");
        let said = serde_json::to_value(read(&file).expect("it reads")).expect("it says itself");
        assert_eq!(
            said["trees"]["own"], "/nix/store/own/bin/own",
            "the program reads as declared, and is said again when written out"
        );
        assert_eq!(
            said["trees"]["cut"], "/nix/store/cut/bin/cut",
            "beside the way to cut a tree"
        );
    }

    // A build from before the word reads none, and a later one may be
    // told one it can't run: either way the machine cuts its trees
    // still, and names no program for a folder of a sprout's own.
    #[test]
    fn what_makes_an_own_folder_misshapen_or_unsaid_leaves_the_cut_standing() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        for own in [
            "",
            r#", "own": 7"#,
            r#", "own": null"#,
            r#", "own": """#,
            r#", "own": "own""#,
            r#", "own": "bin/own""#,
            r#", "own": ["/nix/store/own/bin/own"]"#,
            r#", "own": {"program": "/nix/store/own/bin/own"}"#,
        ] {
            fs::write(
                &file,
                format!(
                    r#"{{"reach": ["internet"], "outlives": [], "costs_money": true,
                        "taints": [], "trees": {{"cut": "/nix/store/cut/bin/cut"{own}}}}}"#
                ),
            )
            .expect("the configuration is written");
            let said =
                serde_json::to_value(read(&file).expect("it reads")).expect("it says itself");
            assert_eq!(
                said["trees"]["cut"], "/nix/store/cut/bin/cut",
                "the way to cut a tree stands beside{own}"
            );
            assert!(
                said["trees"].get("own").is_none(),
                "and no program is named by{own}"
            );
            assert_eq!(
                said["reach"][0], "internet",
                "nor is the rest spoiled by{own}"
            );
        }
    }

    // Whatever packs the machines that cost money drains the emptiest,
    // and no machine could say it must stay: the one a realm's builds
    // are signed on, or one holding work no other machine can take.
    #[test]
    fn a_machine_declares_itself_kept_and_one_saying_nothing_isnt() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let written = |kept: &str| {
            let said = format!(
                r#"{{"reach": [], "outlives": [], "costs_money": true, "taints": []{kept}}}"#
            );
            fs::write(&file, said).expect("written");
            read(&file).expect("it reads")
        };
        let kept = written(r#", "kept": true"#);
        assert_eq!(kept.kept, Kept::Yes, "a machine that says it is kept is");
        assert_eq!(
            serde_json::to_value(&kept).expect("it says itself")["kept"],
            true,
            "and says so again when the declaration is written out"
        );
        for unsaid in ["", r#", "kept": false"#, r#", "kept": null"#] {
            let declared = written(unsaid);
            let said = serde_json::to_value(&declared).expect("it says itself");
            assert_eq!(
                (declared.kept, said.get("kept")),
                (Kept::No, None),
                "one that says nothing, or that it isn't, isn't, and says nothing of it"
            );
        }
        for misshapen in [
            r#", "kept": "for good""#,
            r#", "kept": {"until": 4}"#,
            r#", "kept": "false""#,
            r#", "kept": """#,
            r#", "kept": 0"#,
            r#", "kept": []"#,
            r#", "kept": {}"#,
        ] {
            assert_eq!(
                written(misshapen).kept,
                Kept::Yes,
                "a word in a shape this build doesn't read keeps it no less"
            );
        }
    }

    // A word meant as "not kept" but written as `0` or `"false"` kept
    // the machine for good and nothing anywhere said why it never went.
    #[test]
    fn a_kept_in_a_shape_unread_is_told_of_and_a_plain_one_isnt() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        let told = |kept: &str| {
            let said = format!(
                r#"{{"reach": [], "outlives": [], "costs_money": true, "taints": []{kept}}}"#
            );
            fs::write(&file, said).expect("written");
            let before = crate::lines::said().len();
            read(&file).expect("it reads");
            let named = file.display().to_string();
            crate::lines::said()[before..]
                .iter()
                .filter(|line| line.contains(&named) && line.contains("kept"))
                .count()
        };
        for plain in [
            "",
            r#", "kept": true"#,
            r#", "kept": false"#,
            r#", "kept": null"#,
        ] {
            assert_eq!(told(plain), 0, "nothing is told of {plain:?}, read as said");
        }
        for misshapen in [r#", "kept": "false""#, r#", "kept": 0"#, r#", "kept": []"#] {
            assert_eq!(
                told(misshapen),
                1,
                "{misshapen} keeps the machine, and its node's log says so once a read"
            );
        }
        // A machine within another isn't weighed, so its word keeps
        // nothing, and said nothing of that either.
        let guest = r#", "kept": true, "within": {"machine": "osprey", "file": "/run/host"}"#;
        assert_eq!(
            told(guest),
            1,
            "a guest's word keeps nothing, and its node's log says to say it of its host"
        );
    }

    #[test]
    fn a_cell_names_the_basin_it_is_one_of() {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let file = folder.path().join("declared.json");
        fs::write(
            &file,
            r#"{"reach": ["internet", "moorage"], "outlives": [],
                "costs_money": true, "taints": [], "basin": "shoal"}"#,
        )
        .expect("the configuration is written");
        let declared = read(&file).expect("it reads");
        assert_eq!(
            declared.basin.as_deref(),
            Some("shoal"),
            "the basin reads as declared"
        );
        let longest = format!("b{}", "-1".repeat(31));
        for named in ["basin-1", "9", longest.as_str()] {
            fs::write(
                &file,
                format!(
                    r#"{{"reach": [], "outlives": [], "costs_money": false, "taints": [],
                        "basin": "{named}"}}"#
                ),
            )
            .expect("written");
            assert_eq!(
                read(&file).expect("it reads").basin.as_deref(),
                Some(named),
                "{named} is a basin's name"
            );
        }
        let said = serde_json::to_value(&declared).expect("it says itself");
        assert_eq!(
            said["basin"], "shoal",
            "and is said again when the declaration is written out"
        );
        for misshapen in [
            "7",
            r#"{"name": "shoal"}"#,
            r#""""#,
            r#""Shoal Basin""#,
            r#""Shoal""#,
            r#""shoal<script>""#,
            r#""-""#,
            r#""-shoal""#,
            r#""shoal-""#,
        ] {
            fs::write(
                &file,
                format!(
                    r#"{{"reach": ["internet"], "outlives": [], "costs_money": true,
                        "taints": [], "basin": {misshapen}}}"#
                ),
            )
            .expect("written");
            let spoiled = read(&file).expect("a misshapen basin spoils only itself");
            assert_eq!(spoiled.basin, None, "{misshapen} names no basin");
            assert!(
                spoiled.costs_money,
                "{misshapen} leaves the rest of the declaration standing"
            );
        }
        fs::write(
            &file,
            format!(
                r#"{{"reach": [], "outlives": [], "costs_money": false, "taints": [],
                    "basin": "{}"}}"#,
                "b".repeat(64)
            ),
        )
        .expect("written");
        assert_eq!(
            read(&file).expect("it reads").basin,
            None,
            "a basin's name past 63 characters names none"
        );
        fs::write(
            &file,
            r#"{"reach": [], "outlives": [], "costs_money": false, "taints": []}"#,
        )
        .expect("written");
        let lasting = read(&file).expect("it reads");
        assert_eq!(lasting.basin, None, "a machine of no basin names none");
        assert_eq!(lasting.kept_lively, None, "nor is it kept lively");
        assert!(
            serde_json::to_value(&lasting)
                .expect("it says itself")
                .get("basin")
                .is_none(),
            "and says nothing of one"
        );
    }
}
