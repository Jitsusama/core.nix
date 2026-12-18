//! A machine's facts said once in a day, and what a placement's line
//! says of each machine in their place.
//!
//! What a machine is made of and declares moves at an update, and a
//! few of its figures move between two placements. Said whole in
//! every line, the facts of a realm's machines are nearly all of a
//! line's bytes. So a day's facts are kept among its placements, in
//! the day's own file: a machine's facts are a line there before the
//! first placement that weighs it that day, and again once more of
//! them moved than a placement's line says ([`MOVED_MOST`]) or as
//! many lines have named them as one line of facts may answer for
//! ([`NAMED_MOST`]). A placement's line then names that line by its
//! hash and says what moved since, as a JSON merge patch over it.
//!
//! A line says of a machine only what read back gives the very facts
//! placing read: what moved is laid over the facts it names and read
//! as a machine before the line is written, and facts that don't
//! come back the same are said anew.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::Record;
use crate::facts::Machine;
use crate::placement::{Decision, Loads, Miss, Work};

/// How many bytes of what moved a placement's line says of a machine
/// before its facts are said anew: under a fifth of what a machine's
/// facts run to, and over what the figures a machine measures of
/// itself come to.
const MOVED_MOST: usize = 1024;

/// How many placements' lines name a machine's facts before they are
/// said anew: a line of facts a torn write lost costs that machine's
/// placements no further than this.
const NAMED_MOST: usize = 1000;

/// A machine's facts, as a line of a day's facts.
#[derive(Debug, Serialize, Deserialize)]
pub(super) struct Facts {
    /// What a placement's line names these facts by ([`hash_of`]).
    pub(super) hash: String,
    /// The machine's facts, as placing read them.
    #[serde(deserialize_with = "crate::heard::word")]
    pub(super) facts: Value,
}

/// What a placement's line says of one machine: the hash of the facts
/// its day says of it, and what moved in them since, as a JSON merge
/// patch over them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Moved(
    String,
    #[serde(deserialize_with = "crate::heard::word")] Value,
);

/// A placement as its line says it: [`Record`], but each machine by
/// the facts its day says of it, and none whole.
#[derive(Debug, Serialize)]
pub(super) struct Keeping<'a> {
    at: &'a str,
    start: bool,
    work: &'a Work,
    machines: [&'a Machine; 0],
    moved: &'a [Moved],
    loads: &'a Loads,
    #[serde(skip_serializing_if = "<[Miss]>::is_empty")]
    refused: &'a [Miss],
    decision: &'a Decision,
}

impl<'a> Keeping<'a> {
    /// `record` with `moved` in place of its machines' facts.
    pub(super) fn of(record: &'a Record, moved: &'a [Moved]) -> Self {
        Self {
            at: &record.at,
            start: record.start,
            work: &record.work,
            machines: [],
            moved,
            loads: &record.loads,
            refused: &record.refused,
            decision: &record.decision,
        }
    }
}

/// A placement's line as it is read: one that says each machine by
/// its day's facts, or one that says each machine's facts whole, as
/// a line kept by an older node does.
#[derive(Debug, Deserialize)]
struct Kept {
    at: String,
    start: bool,
    work: Work,
    #[serde(default)]
    machines: Vec<Machine>,
    #[serde(default)]
    moved: Vec<Moved>,
    loads: Loads,
    #[serde(default)]
    refused: Vec<Miss>,
    decision: Decision,
}

/// A day's file that holds placements naming facts it doesn't say
/// before them, each passed over as it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lacking {
    /// The day's file.
    pub file: PathBuf,
    /// How many of its lines were passed over so.
    pub lines: usize,
    /// The hashes those lines named that the file doesn't say.
    pub facts: BTreeSet<String>,
}

/// How many of the hashes a file lacks its line says.
const LACKING_SAID: usize = 4;

impl fmt::Display for Lacking {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let said: Vec<&str> = (self.facts.iter())
            .take(LACKING_SAID)
            .map(String::as_str)
            .collect();
        write!(
            f,
            "{}: lines passed over, each naming facts of a machine the file doesn't say: {} ({}",
            self.file.display(),
            self.lines,
            said.join(", ")
        )?;
        match self.facts.len() - said.len() {
            0 => f.write_str(")"),
            more => write!(f, " and {more} more)"),
        }
    }
}

/// The placements `text` keeps, the day's file `file`: each line that
/// reads, its machines read against the facts said before it, and what
/// the file lacks where a line names facts it doesn't say.
pub(super) fn day(file: &Path, text: &str) -> (Vec<Record>, Option<Lacking>) {
    let mut facts = BTreeMap::new();
    let mut records = Vec::new();
    let mut lines = 0;
    let mut unsaid = BTreeSet::new();
    for line in text.lines() {
        // A facts line opens with its hash, as it is written.
        if line.starts_with(r#"{"hash":"#) {
            if let Ok(said) = serde_json::from_str::<Facts>(line) {
                facts.insert(said.hash, said.facts);
            }
            continue;
        }
        let Ok(kept) = serde_json::from_str::<Kept>(line) else {
            continue;
        };
        let named = kept.moved.iter().map(|Moved(hash, _)| hash);
        let lacks: Vec<&String> = named.filter(|hash| !facts.contains_key(*hash)).collect();
        if !lacks.is_empty() {
            lines += 1;
            unsaid.extend(lacks.into_iter().cloned());
            continue;
        }
        let Some(said) = read(&kept.moved, &facts) else {
            continue;
        };
        let mut machines = kept.machines;
        machines.extend(said);
        records.push(Record {
            at: kept.at,
            start: kept.start,
            work: kept.work,
            machines,
            loads: kept.loads,
            refused: kept.refused,
            decision: kept.decision,
        });
    }
    let lacking = (lines > 0).then(|| Lacking {
        file: file.to_owned(),
        lines,
        facts: unsaid,
    });
    (records, lacking)
}

/// The facts a node has said this day, by machine: what its
/// placements' lines say what moved against.
#[derive(Debug, Default)]
pub(super) struct Said {
    day: Option<jiff::civil::Date>,
    by_machine: BTreeMap<String, Standing>,
}

/// A machine's facts as a day's file last says them, and how many
/// placements' lines have named them.
#[derive(Debug)]
struct Standing {
    said: Facts,
    named: usize,
}

impl Said {
    /// What a line of `day` says of each of `machines`, in their
    /// order, and the facts to say first, each a line to add to that
    /// day's facts. A day's first line says every machine's, since a
    /// day's facts are read from its own file alone.
    ///
    /// # Errors
    ///
    /// When a machine's facts can't be said as JSON.
    pub(super) fn tell(
        &mut self,
        machines: &[Machine],
        day: jiff::civil::Date,
    ) -> serde_json::Result<(Vec<Moved>, Vec<u8>)> {
        if self.day != Some(day) {
            self.day = Some(day);
            self.by_machine.clear();
        }
        let mut moved = Vec::with_capacity(machines.len());
        let mut anew = Vec::new();
        for machine in machines {
            let now = serde_json::to_value(machine)?;
            let standing = (self.by_machine.get_mut(&machine.name))
                .filter(|standing| standing.named < NAMED_MOST);
            let stands = standing.and_then(|standing| {
                let Facts { hash, facts } = &standing.said;
                let patch = patch_of(facts, &now);
                let small = serde_json::to_vec(&patch).is_ok_and(|said| said.len() <= MOVED_MOST);
                (small && reads_as(facts, &patch, machine)).then(|| {
                    standing.named += 1;
                    Moved(hash.clone(), patch)
                })
            });
            if let Some(line) = stands {
                moved.push(line);
                continue;
            }
            let facts = Facts {
                hash: hash_of(&now)?,
                facts: now,
            };
            serde_json::to_writer(&mut anew, &facts)?;
            anew.push(b'\n');
            moved.push(Moved(facts.hash.clone(), Value::Object(Map::new())));
            let standing = Standing {
                said: facts,
                named: 1,
            };
            self.by_machine.insert(machine.name.clone(), standing);
        }
        Ok((moved, anew))
    }

    /// Forgets what this day's facts say, so each machine's are said
    /// anew: for facts that couldn't be written.
    pub(super) fn forget(&mut self) {
        self.by_machine.clear();
    }
}

/// The machines `moved` says, in its order, read against `facts`, a
/// day's facts by their hashes: none where a hash names no facts there,
/// or where what a line says reads as no machine.
fn read(moved: &[Moved], facts: &BTreeMap<String, Value>) -> Option<Vec<Machine>> {
    (moved.iter())
        .map(|Moved(hash, patch)| {
            let mut machine = facts.get(hash)?.clone();
            merge(&mut machine, patch);
            serde_json::from_value(machine).ok()
        })
        .collect()
}

/// Whether `patch` laid over `facts` reads as `machine`, to its last
/// figure.
fn reads_as(facts: &Value, patch: &Value, machine: &Machine) -> bool {
    let mut read = facts.clone();
    merge(&mut read, patch);
    serde_json::from_value::<Machine>(read).is_ok_and(|read| read == *machine)
}

/// What names `facts` in a placement's line: the first sixteen
/// letters of the SHA-256 of them as JSON, in hex.
fn hash_of(facts: &Value) -> serde_json::Result<String> {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    let digest = sha2::Sha256::digest(serde_json::to_vec(facts)?);
    let mut said = String::new();
    for byte in digest.iter().take(8) {
        let _ = write!(said, "{byte:02x}");
    }
    Ok(said)
}

/// The JSON merge patch that makes `now` of `before`: of two objects,
/// each member of `now` that `before` lacks or holds otherwise, and
/// null for each that `now` lacks; of anything else, `now`.
fn patch_of(before: &Value, now: &Value) -> Value {
    let (Value::Object(before), Value::Object(now)) = (before, now) else {
        return now.clone();
    };
    let mut patch = Map::new();
    for (key, value) in now {
        match before.get(key) {
            Some(stood) if stood == value => {}
            Some(stood) => drop(patch.insert(key.clone(), patch_of(stood, value))),
            None => drop(patch.insert(key.clone(), value.clone())),
        }
    }
    for key in before.keys() {
        if !now.contains_key(key) {
            patch.insert(key.clone(), Value::Null);
        }
    }
    Value::Object(patch)
}

/// Lays the JSON merge patch `patch` over `facts`: a member said null
/// goes, an object is laid member by member, and anything else takes
/// the place of what stood.
fn merge(facts: &mut Value, patch: &Value) {
    let Value::Object(patch) = patch else {
        *facts = patch.clone();
        return;
    };
    if !facts.is_object() {
        *facts = Value::Object(Map::new());
    }
    let Value::Object(stands) = facts else {
        return;
    };
    for (key, value) in patch {
        if value.is_null() {
            stands.remove(key);
        } else {
            merge(stands.entry(key.clone()).or_insert(Value::Null), value);
        }
    }
}
