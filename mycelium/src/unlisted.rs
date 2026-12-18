//! What a provider rents against what the node's book names, read once
//! an hour on the machine that asks its providers: each machine a
//! provider's program lists as running that the book names on no list,
//! each it lists as running that the node holds no link with, and each
//! the node holds as running that the program says is not.
//!
//! A machine started by a hand outside the node takes no work and is
//! paid for all the same, and nothing a node keeps says so: on 15
//! December 2026 one stood so for fourteen hours. So a provider's
//! program is asked `PROGRAM list`, which says every machine rented
//! through it whoever made it, a JSON line each, and what it says is
//! laid against the three lists a node keeps: the makes its book
//! holds that no release let go, of every realm's node on the machine,
//! the machines named for agents beside that book, and the machines the
//! node lists. A machine on none of them is on no list.
//!
//! This only says: it stops no machine and releases none. What it
//! found is kept whole in the balance folder ([`FILE`]), so a read of
//! the balance says it between the hours with no provider asked again.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt as _;

use crate::declared::controls_escaped;
use crate::facts::{Readiness, Stopped};
use crate::node::demand::{MOST_NAME_BYTES, names_a_machine};

mod marked;
pub use marked::{Marked, marked};

#[cfg(test)]
mod tests;

/// How long a program has to list what it rents: it asks its provider
/// once, and one that ends that read at twenty seconds and kills it
/// five on has ended by half this.
const LISTED_WITHIN: Duration = Duration::from_secs(60);

/// The most bytes a program's list may be: four mebibytes, some ten
/// thousand machines at the few hundred bytes a line of one is. What
/// it writes is held in memory as it is read, and a program gone wrong
/// writes without end.
const LISTED_AT_MOST: u64 = 4 * 1024 * 1024;

/// The most bytes kept of what a program wrote on its error output:
/// why, of one that failed.
const WHY_AT_MOST: u64 = 4096;

/// The most characters said of a line that doesn't read.
const LINE_SAID: usize = 120;

/// The file in the balance folder holding what was last found, whole.
pub const FILE: &str = "unlisted.json";

/// How long a machine runs on no list before it is a finding, told
/// once, beside the hour's line that names it each hour.
pub const FINDING_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_hours(2);

/// How old what was last found may be before it is said as old: an
/// hour and a half, so one read missed, as a unit that rests on
/// battery misses them, is said.
pub const OLD_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(90);

/// How many machines of one kind a sentence names before it counts
/// the rest: the record keeps every name.
const NAMED_AT_MOST: usize = 4;

/// One machine a provider's program lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rented {
    /// Its name, as its node says it for itself.
    pub machine: String,
    /// Whether it rents its cores: every state but `stopped`, since a
    /// machine being made or on its way down is paid for as one that
    /// runs.
    pub runs: bool,
    /// Who asked for it, where the program says.
    pub asker: Option<String>,
}

/// One line of what a program lists: the keys read here, among
/// whatever else the program says of a machine in its own words.
#[derive(Deserialize)]
struct Said {
    machine: String,
    state: String,
    #[serde(default)]
    asker: Option<String>,
}

/// The state a program says of a machine that rents its disks and no
/// cores.
const STOPPED: &str = "stopped";

/// Asks `program` which machines it rents.
///
/// # Errors
///
/// When it can't be run, ends with a failure or not within
/// [`LISTED_WITHIN`], writes more than [`LISTED_AT_MOST`], or says
/// something that isn't a list of machines, saying which: a list cut
/// short would read as machines gone, so none is taken from one that
/// failed.
pub async fn asked(program: &str) -> Result<Vec<Rented>, String> {
    let (listed, _beside) = tokio::time::timeout(LISTED_WITHIN, written(program, &[], None))
        .await
        .map_err(|_| {
            format!(
                "{program} list said nothing within {}s",
                LISTED_WITHIN.as_secs()
            )
        })??;
    read(program, &String::from_utf8_lossy(&listed))
}

/// What `program` wrote when asked its list and ended well, read no
/// further than [`LISTED_AT_MOST`]: a program that writes more is
/// killed as this returns, and beside it the opening of what it
/// wrote on its error output, [`WHY_AT_MOST`] of it. It is asked
/// `list` and the words `more` after it, told who asks only where
/// an `asker` is given.
async fn written(
    program: &str,
    more: &[&str],
    asker: Option<&str>,
) -> Result<(Vec<u8>, Vec<u8>), String> {
    let unrun = |error: io::Error| format!("{program} list couldn't run: {error}");
    let mut command = tokio::process::Command::new(program);
    if let Some(asker) = asker {
        command.env(crate::made::ASKER, asker);
    }
    let mut child = command
        .arg("list")
        .args(more)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(unrun)?;
    let (Some(out), Some(err)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(format!(
            "{program} list couldn't run: it was given no pipes"
        ));
    };
    let mut listed = Vec::new();
    let mut why = Vec::new();
    // A list past the most ends the read at once, the program still
    // writing, which is killed as this returns.
    let list = async {
        let mut out = out.take(LISTED_AT_MOST + 1);
        out.read_to_end(&mut listed).await.map_err(unrun)?;
        if u64::try_from(listed.len()).is_ok_and(|bytes| bytes > LISTED_AT_MOST) {
            return Err(format!(
                "{program} list wrote more than {LISTED_AT_MOST} bytes, which is read as no list"
            ));
        }
        Ok(())
    };
    // Why it failed is read beside its list and on past what is kept
    // of it, so a program that writes much of either waits on neither.
    let reasons = async {
        let mut err = err;
        (&mut err)
            .take(WHY_AT_MOST)
            .read_to_end(&mut why)
            .await
            .map_err(unrun)?;
        tokio::io::copy(&mut err, &mut tokio::io::sink())
            .await
            .map_err(unrun)?;
        Ok(())
    };
    tokio::try_join!(list, reasons)?;
    let status = child.wait().await.map_err(unrun)?;
    if !status.success() {
        let said = String::from_utf8_lossy(&why);
        return Err(format!(
            "{program} list ended {status}: {}",
            controls_escaped(said.trim())
        ));
    }
    Ok((listed, why))
}

/// The machines `program` wrote as `text`, a JSON line each, one of a
/// name: a name listed twice, as one standing in two places is, runs
/// where either does.
///
/// # Errors
///
/// When a line isn't a machine with a name and a state, saying which
/// by the line's opening, or names a machine by what is no machine's
/// name ([`names_a_machine`]), saying how long the name is and none of
/// it: a name is whatever its cloud holds, written by whoever may make
/// a machine there.
pub fn read(program: &str, text: &str) -> Result<Vec<Rented>, String> {
    let mut rented: BTreeMap<String, Rented> = BTreeMap::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let opening = || controls_escaped(&line.chars().take(LINE_SAID).collect::<String>());
        let said: Said = serde_json::from_str(line).map_err(|error| {
            format!(
                "{program} listed {}, which isn't a machine it rents: {error}",
                opening()
            )
        })?;
        if said.machine.trim().is_empty() {
            return Err(format!(
                "{program} listed {}, which names no machine",
                opening()
            ));
        }
        if !names_a_machine(&said.machine) {
            return Err(format!(
                "{program} listed a machine whose name of {} bytes is no machine's name: \
                 letters, digits, dashes, dots and underscores, {MOST_NAME_BYTES} at most",
                said.machine.len()
            ));
        }
        let runs = said.state != STOPPED;
        let one = rented.entry(said.machine.clone()).or_insert(Rented {
            machine: said.machine,
            runs,
            asker: None,
        });
        one.runs |= runs;
        one.asker = one.asker.take().or_else(|| said.asker.map(cut));
    }
    Ok(rented.into_values().collect())
}

/// `asker` as it is kept and said: whole where it is no longer than a
/// machine's name may be, else its opening of that many bytes and a
/// mark that it was cut. It is a label whoever made the machine wrote.
fn cut(asker: String) -> String {
    if asker.len() <= MOST_NAME_BYTES {
        return asker;
    }
    let kept = (0..=MOST_NAME_BYTES)
        .rev()
        .find(|&at| asker.is_char_boundary(at))
        .unwrap_or(0);
    format!("{}…", &asker[..kept])
}

/// How the node holds a machine it lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linked {
    /// It runs: it takes work, holds the node off for a while or had
    /// its link let rest, each of which a running machine does.
    Running,
    /// Its way in said it is stopped.
    Stopped,
    /// No link reaches it, and nothing says why.
    Unreachable,
}

impl Linked {
    /// How a node holds a machine whose facts say `state`, and
    /// `stopped` where it reads stopped.
    #[must_use]
    pub fn of(state: Readiness, stopped: Option<&Stopped>) -> Self {
        match state {
            Readiness::Ready => Self::Running,
            Readiness::Unreachable => Self::Unreachable,
            Readiness::Stopped if stopped.is_some_and(Stopped::runs_still) => Self::Running,
            Readiness::Stopped => Self::Stopped,
        }
    }
}

/// The machines a node's book names: those it made, those named for
/// agents beside the book, and those it lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    /// The machines a make in the book holds and no release let go.
    pub made: BTreeSet<String>,
    /// The machines named for agents to share, in the lists beside the
    /// book.
    pub declared: BTreeSet<String>,
    /// The machines the node lists, each as it holds it.
    pub listed: BTreeMap<String, Linked>,
}

impl Names {
    /// Whether any list names `machine`.
    fn names(&self, machine: &str) -> bool {
        self.made.contains(machine)
            || self.declared.contains(machine)
            || self.listed.contains_key(machine)
    }

    /// Whether the node holds `machine` as running.
    fn running(&self, machine: &str) -> bool {
        self.listed.get(machine) == Some(&Linked::Running)
    }
}

/// A line of the book of makes, as far as this reads it.
#[derive(Deserialize)]
struct Line {
    #[serde(default)]
    made: Option<Stood>,
    #[serde(default)]
    released: Option<Stood>,
}

/// The machine a line of the book makes or releases, and where.
#[derive(Deserialize)]
struct Stood {
    machine: String,
    place: String,
}

/// The machines the makes in `book` hold that no release let go since,
/// whichever realm's node on the machine made them: every realm's
/// keeps the one book, and a provider lists what each made. A line
/// that doesn't read is passed over, so a make cut short by a crash is
/// read as none and its machine said as on no list, never hidden.
#[must_use]
pub fn standing(book: &str) -> BTreeSet<String> {
    let mut stands: BTreeSet<(String, String)> = BTreeSet::new();
    for line in book.lines() {
        let Ok(line) = serde_json::from_str::<Line>(line) else {
            continue;
        };
        if let Some(made) = line.made {
            stands.insert((made.machine, made.place));
        } else if let Some(released) = line.released {
            stands.remove(&(released.machine, released.place));
        }
    }
    stands.into_iter().map(|(machine, _)| machine).collect()
}

/// A machine that runs at its provider and is on no list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stray {
    /// The machine.
    pub machine: String,
    /// Since when it was read so, hour after hour, as an RFC 3339
    /// time: the first read that found it so with none since that
    /// didn't.
    pub since: String,
    /// Who asked for it, where its provider's program says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
}

/// What one read of the providers found against the book.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unlisted {
    /// When the providers were read, as an RFC 3339 time.
    pub at: String,
    /// How many machines the providers' programs list as running.
    pub provider_running: usize,
    /// How many of the machines a provider lists, or a make in the
    /// book holds, the node holds as running.
    pub book_running: usize,
    /// Each machine that runs and is on no list: the money.
    pub running_on_no_list: Vec<Stray>,
    /// Each machine that runs and a list names, which the node holds
    /// stopped or out of reach, or doesn't list.
    pub running_unlinked: Vec<String>,
    /// Each machine that is stopped and on no list, which rents its
    /// disks.
    pub stopped_on_no_list: Vec<String>,
    /// Each machine the node holds as running that a provider lists as
    /// stopped, or that a make in the book holds and no provider lists.
    pub listed_not_running: Vec<String>,
}

impl Unlisted {
    /// Whether it found a machine that runs where the book doesn't say
    /// so, or the other way: what is worth an hour's line of its own.
    #[must_use]
    pub fn differs(&self) -> bool {
        !(self.running_on_no_list.is_empty()
            && self.running_unlinked.is_empty()
            && self.listed_not_running.is_empty())
    }

    /// The time it was read at, where it says one.
    fn read_at(&self) -> Option<jiff::Timestamp> {
        self.at.parse().ok()
    }

    /// Whether it was read longer before `now` than [`OLD_AFTER`], or
    /// says no time it was read at.
    #[must_use]
    pub fn old(&self, now: jiff::Timestamp) -> bool {
        self.read_at()
            .is_none_or(|at| now.duration_since(at) > OLD_AFTER)
    }
}

/// What `rented`, all the providers' programs list, says against
/// `names` at `now`. A machine that ran on no list at the read
/// `before` keeps the time it was first read so.
#[must_use]
pub fn compare(
    rented: &[Rented],
    names: &Names,
    before: Option<&Unlisted>,
    now: jiff::Timestamp,
) -> Unlisted {
    let since = |machine: &str| {
        before
            .and_then(|before| {
                before
                    .running_on_no_list
                    .iter()
                    .find(|stray| stray.machine == machine)
            })
            .map_or_else(|| now.to_string(), |stray| stray.since.clone())
    };
    let mut found = Unlisted {
        at: now.to_string(),
        ..Unlisted::default()
    };
    // One of a name, though two programs list it: it runs where either
    // says so.
    let mut provided: BTreeMap<&str, (bool, Option<&String>)> = BTreeMap::new();
    for one in rented {
        let (runs, asker) = provided.entry(one.machine.as_str()).or_default();
        *runs |= one.runs;
        *asker = asker.or(one.asker.as_ref());
    }
    for (&machine, &(runs, asker)) in &provided {
        found.provider_running += usize::from(runs);
        match (runs, names.names(machine)) {
            (true, false) => found.running_on_no_list.push(Stray {
                machine: machine.to_owned(),
                since: since(machine),
                asker: asker.cloned(),
            }),
            (true, true) if !names.running(machine) => {
                found.running_unlinked.push(machine.to_owned());
            }
            (false, false) => found.stopped_on_no_list.push(machine.to_owned()),
            _ => {}
        }
    }
    // The machines a provider is known to rent, by its own word or by a
    // make's: the node lists machines no provider rents too, and those
    // are no provider's to say anything of.
    let theirs: BTreeSet<&str> = provided
        .keys()
        .copied()
        .chain(names.made.iter().map(String::as_str))
        .collect();
    for machine in theirs {
        if !names.running(machine) {
            continue;
        }
        found.book_running += 1;
        if !provided.get(machine).is_some_and(|&(runs, _)| runs) {
            found.listed_not_running.push(machine.to_owned());
        }
    }
    found
}

/// `machines` as a sentence says them: the first [`NAMED_AT_MOST`],
/// each through `worded`, and how many more there are.
fn listed<T>(machines: &[T], worded: impl Fn(&T) -> String) -> String {
    let mut said: Vec<String> = machines.iter().take(NAMED_AT_MOST).map(worded).collect();
    if machines.len() > NAMED_AT_MOST {
        said.push(format!("{} more", machines.len() - NAMED_AT_MOST));
    }
    said.join(", ")
}

/// The time `at` as a line says it, by the clock every machine shares:
/// to the minute, with its day where that is another than `now`'s.
fn clock(at: &str, now: jiff::Timestamp) -> String {
    let Ok(at) = at.parse::<jiff::Timestamp>() else {
        return controls_escaped(at);
    };
    let day = |at: jiff::Timestamp| at.strftime("%Y-%m-%d").to_string();
    if day(at) == day(now) {
        at.strftime("%H:%MZ").to_string()
    } else {
        at.strftime("%Y-%m-%d %H:%MZ").to_string()
    }
}

/// `found` as the hour's line says it at `now`: how many machines the
/// providers read as running and how many the book names so, then each
/// kind that differs with its machines, one on no list with who asked
/// for it or that its provider names no asker. One read longer ago than
/// [`OLD_AFTER`] says when it was read, since what it says may no
/// longer hold.
#[must_use]
pub fn said(found: &Unlisted, now: jiff::Timestamp) -> String {
    let plain = |machine: &String| controls_escaped(machine);
    let read = if found.old(now) {
        format!(
            "the provider's list was last read at {}, when it read {} running",
            clock(&found.at, now),
            found.provider_running
        )
    } else {
        format!("the provider reads {} running", found.provider_running)
    };
    let mut line = vec![format!("{read}, the book names {}", found.book_running)];
    let stray = |stray: &Stray| {
        let asker = stray.asker.as_ref().map_or_else(
            || "no asker said".to_owned(),
            |asker| format!("asked by {}", controls_escaped(asker)),
        );
        format!(
            "{} ({asker}, since {})",
            controls_escaped(&stray.machine),
            clock(&stray.since, now)
        )
    };
    let kinds = [
        (
            "running on no list",
            listed(&found.running_on_no_list, stray),
        ),
        (
            "running but not linked",
            listed(&found.running_unlinked, plain),
        ),
        (
            "stopped on no list",
            listed(&found.stopped_on_no_list, plain),
        ),
        (
            "listed but not running",
            listed(&found.listed_not_running, plain),
        ),
    ];
    for (kind, machines) in kinds {
        if !machines.is_empty() {
            line.push(format!("{kind}: {machines}"));
        }
    }
    line.join("; ")
}

/// A machine that has run on no list for [`FINDING_AFTER`], and the
/// finding that says so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// The machine.
    pub machine: String,
    /// The finding, in a line.
    pub said: String,
}

/// The finding of each machine of `found` that has run on no list of
/// `realm`'s node for [`FINDING_AFTER`] by `now`. Whoever sends one
/// keeps that it did, so each is told once.
#[must_use]
pub fn findings(found: &Unlisted, realm: &str, now: jiff::Timestamp) -> Vec<Finding> {
    let due = |stray: &&Stray| {
        stray
            .since
            .parse::<jiff::Timestamp>()
            .is_ok_and(|since| now.duration_since(since) >= FINDING_AFTER)
    };
    found
        .running_on_no_list
        .iter()
        .filter(due)
        .map(|stray| {
            let machine = controls_escaped(&stray.machine);
            let asker = stray.asker.as_ref().map_or_else(
                || "which names no asker for it".to_owned(),
                |asker| format!("asked for by {}", controls_escaped(asker)),
            );
            Finding {
                machine: stray.machine.clone(),
                said: format!(
                    "{machine} runs at its provider, {asker}, and is on no list of the {realm} \
                     realm's node, read so each hour since {}: the node made no machine of \
                     that name that it hasn't released, none of its lists of agents' \
                     machines names it, and it lists no such machine, so it takes no work \
                     of this node's and is paid for. Nothing stops it by this: whoever \
                     started it stops or releases it, or the node is given it",
                    clock(&stray.since, now)
                ),
            }
        })
        .collect()
}

/// What was found as a read prints it: the record, the sentence that
/// says it and each finding due.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown {
    /// What was found.
    #[serde(flatten)]
    pub found: Unlisted,
    /// Whether what was found is old ([`Unlisted::old`]).
    pub old: bool,
    /// Whether it found a difference worth a line of its own
    /// ([`Unlisted::differs`]).
    pub differs: bool,
    /// The sentence that says it ([`said`]).
    pub said: String,
    /// Each machine that has run on no list long enough to be a
    /// finding ([`findings`]).
    pub findings: Vec<Finding>,
}

impl Shown {
    /// `found` as a read of `realm` prints it at `now`.
    #[must_use]
    pub fn of(found: Unlisted, realm: &str, now: jiff::Timestamp) -> Self {
        Self {
            old: found.old(now),
            differs: found.differs(),
            said: said(&found, now),
            findings: findings(&found, realm, now),
            found,
        }
    }
}

/// Something a read prints, and beside it what was last found against
/// the book, where anything was.
#[derive(Debug, Serialize)]
pub struct With<'a, T: Serialize> {
    /// What the read prints.
    #[serde(flatten)]
    pub read: &'a T,
    /// What was last found.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unlisted: Option<&'a Shown>,
}

/// Keeps `found` whole in `folder`'s [`FILE`], as
/// [`crate::kept::latest`] keeps any latest.
///
/// # Errors
///
/// When it can't be written; nothing is left beside it then.
pub fn keep(folder: &Path, found: &Unlisted) -> io::Result<()> {
    crate::kept::latest(folder, FILE, found)
}

/// What `folder`'s [`FILE`] keeps, where it keeps anything that reads:
/// none on a machine that asks no provider.
#[must_use]
pub fn kept(folder: &Path) -> Option<Unlisted> {
    // A machine that asks no provider never wrote the file, and one that
    // does writes it whole or not at all, so none there is nothing found.
    let bytes = std::fs::read(folder.join(FILE)).ok()?;
    serde_json::from_slice(&bytes).ok()
}
