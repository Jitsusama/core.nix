//! What of the stops kept here the carrier gives: each that is live,
//! and each noted as given whose record is kept here no longer.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::CARRIED;

/// The ids Joel's stop on everything goes by (src/pause/mod.rs), which
/// reaches the other machines itself, or says that it asked none where
/// it couldn't note them (src/pause/beyond.rs) or what it pauses here
/// (`stood`, src/pause/mod.rs): nothing here asks them.
const STOP_ALL: &str = "stop-all-";

/// Each live stop kept in `stops`, by its file name, beside its record:
/// none in shadow, none of Joel's stops on everything, none carried in
/// from another machine, none under a name no reader keeps one under, and
/// none that can't be read, as wherever stops are acted on. Each is without
/// the mark of Joel's press where it stood, which is weighed here alone.
pub(super) fn live(stops: &Path) -> Vec<(String, Value)> {
    let mut found: Vec<(String, Value)> = names(stops)
        .into_iter()
        .filter_map(|name| {
            let mut record = record(stops, &name).ok()??;
            record.as_object_mut()?.remove("pressed");
            Some((name, record))
        })
        .filter(|(name, record)| {
            record["shadow"] == false
                && record.get("carried_from").is_none()
                && !name.starts_with(STOP_ALL)
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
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

/// Whether no record is kept in `stops` under `name` any longer: none
/// is there, or what is there is no record, torn or no text, as a
/// power loss can leave one placed before it was synced. That stands
/// for no stop here (src/resume.rs), so the copies other machines
/// were given of it must not stand on either. What is there and
/// can't be read says nothing of whether its stop stands, and is
/// kept: its copies are left as they are.
pub(super) fn kept_no_longer(stops: &Path, name: &str) -> bool {
    matches!(record(stops, name), Ok(None))
}

/// The record kept in `stops` under `name`: none where none is there
/// or what is there is no record, and why where it couldn't be read.
fn record(stops: &Path, name: &str) -> io::Result<Option<Value>> {
    match fs::read(stops.join(format!("{name}.json"))) {
        Ok(read) => Ok(serde_json::from_slice::<Value>(&read).ok()),
        Err(why) if why.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(why) => Err(why),
    }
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
pub(super) fn stands(record: &Value) -> bool {
    record.get("resumed").is_none_or(Value::is_null)
}
