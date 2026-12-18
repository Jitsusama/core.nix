//! What moved in the tray since it was last written whole, appended
//! beside its file as a line a rest.
//!
//! A home node's file of a day of changes, 742 KB, was written whole
//! each minute for the one unit that moved in it. So past a whole
//! write a rest appends a line holding only each unit and record whose
//! text moved, by the key a later line replaces it by, with the units
//! and records gone since; a node that starts again reads the whole
//! file and then each line over it ([`replayed`]). The whole file is
//! written again once the lines pass it in size, an hour on, and as
//! the node stops ([`super::resting`]), and the lines go then.
//!
//! A record the node holds rests at the node's count, which moves at
//! each move of any unit, so a line holding each record whose count
//! alone moved held every record at every move: a hundred records, 39
//! KB, each minute. So a line holds a record only where more than that
//! count moved, and names those that rested before this node and wait
//! to be taken up (`again`); each other record in the file is laid at
//! the line's count as it is read. A line with no such names, as an
//! older node's, lays no count but on the records it holds.
//!
//! The whole file is marked `on` as it is written and each line with
//! the mark it was appended beside, so lines left by a node that fell
//! over between writing the whole file and taking them away are passed
//! over. A line torn by a fall is passed over too: each is begun on a
//! line of its own, so one torn keeps none after it from being read.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use rustix::fs::{AtFlags, Mode, OFlags};
use rustix::io::Errno;
use serde_json::{Map, Value, json};

use super::rest::{Part, Rests};
use crate::receptor;

/// The name of the file moves are appended to, beside the tray's.
const MOVES: &str = "sensed.moves";

/// Where the moves beside the tray's `file` are appended.
pub(super) fn at(file: &Path) -> PathBuf {
    file.with_file_name(MOVES)
}

/// What a rest writes.
pub(super) enum Rest {
    /// Nothing: only when units were last said moved.
    Nothing,
    /// The file whole.
    Whole,
    /// A line of what moved, appended beside it.
    Moves(String),
}

/// What a tray last wrote, whole and appended, by each part's key and
/// mark, so a rest knows what moved since.
pub(super) struct Written {
    /// The mark the whole file was written with.
    on: String,
    seq: u64,
    lanes: bool,
    units: BTreeMap<String, u64>,
    records: BTreeMap<String, u64>,
    /// The key of each record that rested before this node, as
    /// [`Rests::again`] said them.
    again: Vec<String>,
    /// The bytes of the whole file, and of what was appended since.
    whole: usize,
    appended: usize,
}

/// Each part's mark, by its key.
fn marks(parts: &[Part]) -> BTreeMap<String, u64> {
    parts
        .iter()
        .map(|part| (part.key.clone(), part.alike))
        .collect()
}

impl Written {
    /// What `rests` wrote whole as, `whole` bytes of it, marked `on`.
    pub(super) fn whole(rests: &Rests, on: String, whole: usize) -> Self {
        Self {
            on,
            seq: rests.seq,
            lanes: rests.lanes,
            units: marks(&rests.units),
            records: marks(&rests.records),
            again: rests.again.clone(),
            whole,
            appended: 0,
        }
    }

    /// What a rest of `rests` writes: the line of what moved since it
    /// was last written, where the lines appended stay under the whole
    /// file in size, else the file whole; nothing where nothing moved
    /// but when units were last said.
    pub(super) fn moves(&self, rests: &Rests) -> Rest {
        let moved = |parts: &[Part], marks: &BTreeMap<String, u64>| -> Vec<String> {
            let parts = parts
                .iter()
                .filter(|part| marks.get(&part.key) != Some(&part.alike));
            parts.map(|part| part.text.clone()).collect()
        };
        let gone = |parts: &[Part], marks: &BTreeMap<String, u64>| -> Vec<String> {
            let kept: BTreeSet<&str> = parts.iter().map(|part| part.key.as_str()).collect();
            let keys = marks.keys().filter(|key| !kept.contains(key.as_str()));
            keys.cloned().collect()
        };
        let units: Vec<&Part> = rests
            .units
            .iter()
            .filter(|unit| self.units.get(&unit.key) != Some(&unit.alike))
            .collect();
        let records = moved(&rests.records, &self.records);
        let (gone, dropped) = (
            gone(&rests.units, &self.units),
            gone(&rests.records, &self.records),
        );
        let still = units.is_empty() && records.is_empty() && gone.is_empty() && dropped.is_empty();
        if still && (rests.seq, rests.lanes, &rests.again) == (self.seq, self.lanes, &self.again) {
            return Rest::Nothing;
        }
        let counts: Map<String, Value> = units
            .iter()
            .filter_map(|unit| Some((unit.key.clone(), rests.moved.get(&unit.key)?.clone())))
            .collect();
        let texts: Vec<&str> = units.iter().map(|unit| unit.text.as_str()).collect();
        let line = format!(
            "{{\"on\":{},\"seq\":{},\"lanes\":{},\"moved\":{},\"units\":[{}],\"gone\":{},\"records\":[{}],\"dropped\":[{}],\"again\":[{}]}}",
            Value::from(self.on.as_str()),
            rests.seq,
            rests.lanes,
            Value::Object(counts),
            texts.join(","),
            json!(gone),
            records.join(","),
            dropped.join(","),
            rests.again.join(","),
        );
        if self.appended + line.len() + 2 > self.whole {
            return Rest::Whole;
        }
        Rest::Moves(line)
    }

    /// Holds `rests` as written, with `line` appended beside the whole.
    pub(super) fn appended(&mut self, rests: &Rests, line: &str) {
        self.seq = rests.seq;
        self.lanes = rests.lanes;
        self.units = marks(&rests.units);
        self.records = marks(&rests.records);
        self.again.clone_from(&rests.again);
        self.appended += line.len() + 2;
    }
}

/// Appends `line` to the moves beside the tray's `file`, for this
/// account alone, as the whole file is written: through a handle on
/// the folder, never through a link or a pipe planted at the name.
pub(super) fn append(file: &Path, line: &str) -> io::Result<()> {
    let Some(folder) = file.parent() else {
        return Err(io::Error::other("a tray rests in a folder"));
    };
    let opened = receptor::owned(folder)?;
    let flags = OFlags::WRONLY
        | OFlags::APPEND
        | OFlags::CREATE
        | OFlags::NOFOLLOW
        | OFlags::NONBLOCK
        | OFlags::CLOEXEC;
    let moves = rustix::fs::openat(&opened, Path::new(MOVES), flags, Mode::from_raw_mode(0o600))?;
    let mut moves = fs::File::from(moves);
    if !moves.metadata()?.is_file() {
        return Err(io::Error::other(
            "what moves are appended to is no file of its own",
        ));
    }
    moves.write_all(format!("\n{line}\n").as_bytes())?;
    moves.sync_data()
}

/// Takes away the moves beside the tray's `file`, once it is written
/// whole again: none there is none to take.
pub(super) fn cleared(file: &Path) -> io::Result<()> {
    let Some(folder) = file.parent() else {
        return Ok(());
    };
    let opened = receptor::owned(folder)?;
    match rustix::fs::unlinkat(&opened, Path::new(MOVES), AtFlags::empty()) {
        Err(Errno::NOENT) | Ok(()) => Ok(()),
        Err(error) => Err(error.into()),
    }
}

/// Lays each line of `moves` appended beside `rested`, the whole file,
/// over it in turn: a unit or record by its key, those gone taken out,
/// the count, the lanes and each moved unit's count as the line says,
/// and the line's count as each record's node's where the line names
/// those that rested before the node and the record isn't one
/// ([`counted_live`]). A line marked other than the whole file is, or
/// torn, is passed over, as are all where the whole file bears no
/// mark.
pub(super) fn replayed(rested: &mut Value, moves: &[u8]) {
    let Some(on) = rested.get("on").cloned().filter(Value::is_string) else {
        return;
    };
    let lines = moves
        .split(|byte| *byte == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .filter(|line| line.get("on") == Some(&on));
    for line in lines {
        laid(rested, &line);
    }
}

/// The key a unit rests by.
fn unit_key(unit: &Value) -> Option<String> {
    Some(unit.get("unit")?.as_str()?.to_owned())
}

/// The key a record rests by: its session and want.
fn record_key(record: &Value) -> Option<String> {
    Some(json!([record.get("session")?, record.get("want")?]).to_string())
}

/// Lays one `line` of moves over `rested`.
fn laid(rested: &mut Value, line: &Value) {
    let keys = |key: &str| -> BTreeSet<String> {
        let each = line
            .get(key)
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        each.map(|key| key.as_str().map_or_else(|| key.to_string(), str::to_owned))
            .collect()
    };
    let (gone, dropped) = (keys("gone"), keys("dropped"));
    if let Some(seq) = line.get("seq").filter(|seq| seq.is_u64()) {
        rested["seq"] = seq.clone();
    }
    if let Some(lanes) = line.get("lanes").filter(|lanes| lanes.is_boolean()) {
        rested["lanes"] = lanes.clone();
    }
    replaced(rested, "units", line, &gone, unit_key);
    replaced(rested, "records", line, &dropped, record_key);
    counted_live(rested, line);
    if let Some(moved) = rested.get_mut("moved").and_then(Value::as_object_mut) {
        moved.retain(|unit, _| !gone.contains(unit));
        let counts = line
            .get("moved")
            .and_then(Value::as_object)
            .into_iter()
            .flatten();
        moved.extend(counts.map(|(unit, count)| (unit.clone(), count.clone())));
    }
}

/// Lays `line`'s count as the count each record of `rested` rests at
/// that its node held (`as`): each but those `line` names as having
/// rested before that node. A line that names none, as one a node
/// built before these names appended, lays nothing, since each record
/// whose count moved was in it whole.
fn counted_live(rested: &mut Value, line: &Value) {
    let (Some(seq), Some(again)) = (
        line.get("seq").filter(|seq| seq.is_u64()),
        line.get("again").and_then(Value::as_array),
    ) else {
        return;
    };
    let again: BTreeSet<String> = again.iter().map(Value::to_string).collect();
    let records = rested.get_mut("records").and_then(Value::as_array_mut);
    for record in records.into_iter().flatten() {
        let held_here = record_key(record).is_some_and(|key| !again.contains(&key));
        if held_here && record.is_object() {
            record["as"] = seq.clone();
        }
    }
}

/// Replaces each of `rested`'s `list` by `line`'s of the same key,
/// adding those it lacks, and takes out each keyed in `gone`.
fn replaced(
    rested: &mut Value,
    list: &str,
    line: &Value,
    gone: &BTreeSet<String>,
    key: fn(&Value) -> Option<String>,
) {
    let Some(held) = rested.get_mut(list).and_then(Value::as_array_mut) else {
        return;
    };
    let mut anew: BTreeMap<String, Value> = BTreeMap::new();
    for part in line
        .get(list)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if let Some(at) = key(part) {
            anew.insert(at, part.clone());
        }
    }
    held.retain_mut(|part| match key(part) {
        Some(at) if gone.contains(&at) => false,
        Some(at) => {
            if let Some(newer) = anew.remove(&at) {
                *part = newer;
            }
            true
        }
        None => true,
    });
    held.extend(anew.into_values());
}
