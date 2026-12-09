//! What of the stops kept here the carrier gives: each that is live,
//! and each noted as given whose record is kept here no longer.

use std::fs;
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
            // One that can't be read, or is no record, is given
            // nowhere, as the stops' keeper reads it (src/record.rs).
            let mut record = crate::record::in_place(stops, &name).ok()??;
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
pub(super) fn stands(record: &Value) -> bool {
    record.get("resumed").is_none_or(Value::is_null)
}
