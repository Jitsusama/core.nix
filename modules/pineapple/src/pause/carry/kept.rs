//! What of the stops kept here the carrier gives: each that is live,
//! Joel's own on everything among them (`every.rs`), and each noted as
//! given whose record is kept here no longer; and what a look reads of
//! them as it begins, before it gives anything ([`Carrier::begin`]).

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::super::reach::Reached;
use super::note::{self, Note};
use super::{CARRIED, Carrier};
use crate::pause::Plan;

/// What a look read as it began, before it gave anything
/// ([`Carrier::begin`]).
pub(super) struct Seen {
    /// Each live stop kept here, beside its record.
    pub(super) stops: Vec<(String, Value)>,
    /// Each stop noted as given that is kept here no longer.
    pub(super) gone: Vec<String>,
    /// What of its notes the look can't go by (`unseen.rs`).
    pub(super) unseen: Vec<String>,
}

impl Carrier {
    /// What a look at `at` reads under `state` before it gives
    /// anything: the stops it gives and those it ends, and what of
    /// its notes it can't go by under `plan`, for the journal to be
    /// told ahead of a give that writes afresh a note that read as
    /// none.
    pub(super) fn begin(&mut self, plan: &Plan, state: &Path, at: u64) -> Seen {
        // Read ahead of what the daemon takes as begun, and handed to
        // it, so no stop is given by a look that hasn't taken it in,
        // though the folder list in part alone.
        let stops = live(&state.join("stops"));
        let read = stops.iter().map(|(name, _)| name.as_str());
        self.begun.look(state, read, &self.unwritten);
        // Before anything ends the look, so a stop kept here no longer
        // is forgotten though it was the last.
        self.ask_again(&state.join("stops"), at);
        self.passed_still(&state.join("stops"), &stops);
        let mut gone = gone(state);
        // A stop whose note couldn't be written is taken away as one
        // noted is, once it is kept here no longer.
        let unwritten: Vec<String> = self
            .unwritten
            .keys()
            .filter(|name| !gone.contains(name) && kept_no_longer(&state.join("stops"), name))
            .cloned()
            .collect();
        gone.extend(unwritten);
        gone.sort();
        let unseen = self.cant_go_by(plan.mycelium.is_some(), state, &stops, &gone);
        Seen {
            stops,
            gone,
            unseen,
        }
    }
}

/// Each live stop kept in `stops`, by its file name, beside its record:
/// none in shadow, none carried in
/// from another machine, none under a name no reader keeps one under, and
/// none that can't be read, as wherever stops are acted on. Each is without
/// the mark of Joel's press where it stood, which is weighed here alone.
pub(super) fn live(stops: &Path) -> Vec<(String, Value)> {
    let mut found: Vec<(String, Value)> = names(stops)
        .into_iter()
        .filter_map(|name| {
            // One that can't be read, or is no record, is given
            // nowhere, as the stops' keeper reads it (src/record.rs).
            let mut record = crate::record::in_place(stops, &name).ok()??;
            record.as_object_mut()?.remove("pressed");
            Some((name, record))
        })
        .filter(|(_, record)| record["shadow"] == false && record.get("carried_from").is_none())
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Each machine noted under `state` as holding, or as one that may
/// hold, a copy that stands of a stop whose record here is resumed,
/// with the realm it is noted in, in order of name and then of
/// realm: the daemon gives each the resume, at a look where the
/// machine doesn't wait to be tried again, and nothing else
/// does, so a resume Joel types names them as still to be given it
/// (src/pause/typed.rs). None noted as lacking the stop, and none of
/// a stop whose record here stands or is gone. A daemon started
/// since takes no note's word that a machine lacks a stop and gives
/// it the resume, so until its first look has noted that, a resume
/// typed names one machine too few. And a note the daemon holds in
/// mind alone, where it took no write, is read by nothing here,
/// whatever it names: the journal said so when the write failed.
///
/// Beside them, what went unread by its path, the first by name,
/// where a machine may hold a stop that nothing here names it by.
/// That is a note that is there and reads as none, whatever its
/// stop's record, since the daemon finds in it no machine to give a
/// resume or an end; the notes' folder where it can't be listed
/// whole; and the record of a stop that is there and reads as none,
/// being not to be opened, no JSON, or JSON that is no object,
/// beside a note of a machine holding it, which is given neither
/// while the record reads so (src/placed.rs).
#[must_use]
pub fn resume_owed(state: &Path) -> (Vec<Reached>, Option<String>) {
    let stops = state.join("stops");
    let folder = state.join(CARRIED);
    let Ok(mut noted) = listed(&folder) else {
        return (Vec::new(), Some(folder.display().to_string()));
    };
    noted.sort();
    let mut machines = Vec::new();
    let mut unread = None;
    for name in noted {
        let file = format!("{name}.json");
        let unsaid = match crate::record::in_place(&stops, &name) {
            _ if note::unread(state, &name).is_some() => Some(folder.join(&file)),
            Ok(Some(kept)) if stands(&kept) => None,
            Ok(Some(_)) => {
                machines.extend(holding(state, &name));
                None
            }
            _ if kept_no_longer(&stops, &name) || holding(state, &name).is_empty() => None,
            _ => Some(stops.join(&file)),
        };
        unread = unread.or(unsaid.map(|path| path.display().to_string()));
    }
    (in_order(machines), unread)
}

/// Each machine noted under `state` as holding, or as one that may
/// hold, a copy that stands of a stop whose record is kept here no
/// longer, with the realm it is noted in, in order of name and then
/// of realm, once for each such stop, since what says them names
/// each once (src/pause/typed.rs): the daemon ends the stop there, at a look where
/// the machine doesn't wait to be tried again, and until it has,
/// agents there may stay stopped by a stop nothing here lists. None
/// noted as lacking the stop, and none noted as holding its copy
/// resumed, which a note says only until the daemon asks that
/// machine the end: asked, or left unknown where the end may have
/// landed or was refused, the note says no longer that the copy was
/// resumed, so the machine is named. As with
/// [`resume_owed`], a daemon started since takes no note's word that
/// a machine lacks a stop, and a note that reads as none names no
/// machine: that one is said there, by its path.
#[must_use]
pub fn end_owed(state: &Path) -> Vec<Reached> {
    let gone = gone(state);
    in_order(gone.iter().flat_map(|name| holding(state, name)).collect())
}

/// `machines` in order of name and then of realm, one in no realm
/// first, so what names them says them the same way each time.
fn in_order(mut machines: Vec<Reached>) -> Vec<Reached> {
    machines.sort_by(|one, other| (&one.machine, &one.realm).cmp(&(&other.machine, &other.realm)));
    machines
}

/// Each machine noted under `state` as holding, or as one that may
/// hold, a copy that stands of the stop kept under `name`.
fn holding(state: &Path, name: &str) -> Vec<Reached> {
    let lacks = note::lacking();
    Note::read(state, name)
        .machines
        .into_iter()
        .filter(|(_, holds)| *holds != lacks && stands(holds))
        .map(|(reached, _)| reached)
        .collect()
}

/// Why what was opened and read, and holds bytes that are no UTF-8
/// text, can't be read as anything: the machine says such a file
/// was read, so it isn't said as one not to be read.
const NO_TEXT: &str = "no UTF-8 text";

/// Why what is kept at `path` can't be read as what `reads` takes,
/// in words a journal line gives for it: there and not to be read,
/// by the machine's own word of it; read, and no text; no JSON; or
/// JSON that `reads` doesn't take, by its word. None where it
/// reads, or nothing is there.
pub(super) fn unread_as(path: &Path, reads: impl Fn(&Value) -> Option<String>) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(kept) => match serde_json::from_str::<Value>(&kept) {
            Ok(kept) => reads(&kept),
            Err(_) => Some("no JSON".to_owned()),
        },
        Err(why) if why.kind() == io::ErrorKind::NotFound => None,
        Err(why) if why.kind() == io::ErrorKind::InvalidData => Some(NO_TEXT.to_owned()),
        Err(why) => Some(format!("not read: {why}")),
    }
}

/// Each stop noted as given whose record is kept here no longer
/// ([`kept_no_longer`]).
pub(super) fn gone(state: &Path) -> Vec<String> {
    let stops = state.join("stops");
    let mut found: Vec<String> = names(&state.join(CARRIED))
        .into_iter()
        .filter(|name| kept_no_longer(&stops, name))
        .collect();
    found.sort();
    found
}

/// Whether no record is kept in `stops` under `name` any longer,
/// which only the machine saying nothing is there shows. What is
/// there keeps its copies, whatever it reads as: one torn or no
/// text, as a power loss can leave a record placed before it was
/// synced, stands for no stop here, but nobody resumed it, so the
/// copies other machines were given stand on (src/placed.rs) until
/// it is kept again and resumed, or taken away here. And where the
/// machine can't say, the stops' folder being one it can't search or
/// a file in its place, nothing is known to be gone and every copy
/// is left: a look that couldn't see the stops ends none of them.
/// With no stops' folder there at all the machine does say, of each
/// name, that nothing is there, so each is gone.
pub(super) fn kept_no_longer(stops: &Path, name: &str) -> bool {
    let record = stops.join(format!("{name}.json"));
    matches!(record.try_exists(), Ok(false))
}

/// The name of each `.json` file in `folder`, without it, that a record
/// is kept under (src/record.rs), so it stands in a script as it is.
fn names(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| named(&entry))
        .collect()
}

/// The name `entry` keeps a record under, where it is a `.json` file
/// named as one is.
fn named(entry: &fs::DirEntry) -> Option<String> {
    let path = entry.path();
    let name = path.file_stem()?.to_string_lossy().into_owned();
    (path.extension().is_some_and(|kind| kind == "json") && plain(&name)).then_some(name)
}

/// The name of each record in `folder`, of stops or of notes, read
/// or not, where the machine says what is there: none with no folder
/// there at all, and why not where the folder can't be listed whole,
/// which says of no name that it isn't kept.
pub(super) fn listed(folder: &Path) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let entries: Vec<fs::DirEntry> = entries.collect::<io::Result<_>>()?;
    Ok(entries.iter().filter_map(named).collect())
}

/// Whether `name` is one a record is kept under (src/record.rs), so it
/// names one file in the stops folder, and never a path, where a
/// machine's script puts it in one (`copies`); a file named otherwise
/// wasn't kept by a reader.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
}

/// Whether a stop's record stands: not resumed.
pub(in crate::pause) fn stands(record: &Value) -> bool {
    record.get("resumed").is_none_or(Value::is_null)
}
