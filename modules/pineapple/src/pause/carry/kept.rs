//! What of the stops kept here the carrier gives: each that is live,
//! Joel's own on everything among them (`every.rs`), and each noted as
//! given whose record is kept here no longer.

use std::fs;
use std::io;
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
/// owed no resume where the daemon that noted it runs still, and
/// none of a stop whose record here stands, is gone or can't be
/// read. A daemon started since takes no note's word that a machine
/// lacks a stop and gives it the resume, so until its first look
/// has noted that, a resume typed names one machine too few. Beside
/// them, whether what is noted of such a stop went unread: a note
/// that is there and can't be read names no machine, though one may
/// hold the stop, and the daemon finds none to give the resume until
/// it reads again (`Note::read`); and notes that can't be listed
/// whole say of no machine that it holds nothing.
#[must_use]
pub fn resume_owed(state: &Path) -> (Vec<String>, bool) {
    let stops = state.join("stops");
    let resumed = |name: &String| {
        let kept = crate::record::in_place(&stops, name);
        matches!(kept, Ok(Some(record)) if !stands(&record))
    };
    let lacks = note::lacking();
    let folder = state.join(CARRIED);
    let listed = listed(&folder);
    let noted: Vec<&String> = listed
        .iter()
        .flatten()
        .filter(|name| resumed(name))
        .collect();
    let torn = |name: &&String| unread_there(&folder.join(format!("{name}.json")));
    let unread = listed.is_none() || noted.iter().any(torn);
    let mut machines: Vec<String> = noted
        .iter()
        .flat_map(|name| Note::read(state, name).machines)
        .filter(|(_, holds)| *holds != lacks && stands(holds))
        .map(|(reached, _)| reached.machine)
        .collect();
    machines.sort();
    machines.dedup();
    (machines, unread)
}

/// Whether something is kept at `path` that can't be read as a
/// record: there and not to be opened, or no JSON. Nothing there
/// isn't unread, the machine itself saying nothing is.
pub(in crate::pause) fn unread_there(path: &Path) -> bool {
    match fs::read_to_string(path) {
        Ok(kept) => serde_json::from_str::<Value>(&kept).is_err(),
        Err(why) => why.kind() != io::ErrorKind::NotFound,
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
/// there at all, and nothing where the folder can't be listed whole,
/// which says of no name that it isn't kept.
pub(super) fn listed(folder: &Path) -> Option<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let entries: Vec<fs::DirEntry> = entries.collect::<io::Result<_>>().ok()?;
    Some(entries.iter().filter_map(named).collect())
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
