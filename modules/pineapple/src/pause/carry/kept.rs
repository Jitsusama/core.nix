//! What of the stops kept here the carrier gives: each that is live,
//! Joel's own on everything among them (`every.rs`), and each noted as
//! given whose record is kept here no longer.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::CARRIED;
use super::note::{self, Note};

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
/// by name: the daemon gives each the resume, at a look where the
/// machine doesn't wait to be tried again, and nothing else
/// does, so a resume Joel types names them as still to be given it
/// (src/pause/typed.rs). None noted as lacking the stop, which is
/// owed no resume, and none of a stop whose record here stands, is
/// gone or can't be read.
#[must_use]
pub fn resume_owed(state: &Path) -> Vec<String> {
    let stops = state.join("stops");
    let resumed = |name: &String| {
        let kept = crate::record::in_place(&stops, name);
        matches!(kept, Ok(Some(record)) if !stands(&record))
    };
    let lacks = note::lacking();
    let mut machines: Vec<String> = names(&state.join(CARRIED))
        .into_iter()
        .filter(resumed)
        .flat_map(|name| Note::read(state, &name).machines)
        .filter(|(_, holds)| *holds != lacks && stands(holds))
        .map(|(reached, _)| reached.machine)
        .collect();
    machines.sort();
    machines.dedup();
    machines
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
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
        .filter_map(|path| Some(path.file_stem()?.to_string_lossy().into_owned()))
        .filter(|name| plain(name))
        .collect()
}

/// Whether `name` is one a record is kept under (src/record.rs), so it
/// stands in the script as it is; a file named otherwise wasn't kept by a
/// reader.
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
