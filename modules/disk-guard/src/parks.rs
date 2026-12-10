//! The sessions the harness parked, read from the markers they left, and
//! what each still holds: its quest's scratch, its quest's trees and the
//! trees cut for it.

use crate::clock::Awake;
use crate::config::{Config, Source};
use crate::workspaces::QUEST_ID;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// How long a park holds what its session worked on, in seconds awake:
/// a session parked and never woken ages out, and its quest's scratch
/// with it. Awake, as every window of the guard's is: a machine asleep
/// through the week wakes with its sessions as parked as it left them.
const HOLDS: f64 = 7.0 * 86_400.0;

/// How far ahead of the clock a marker may be dated and still tell all
/// it should. One dated further never ages, so it's counted among those
/// that told less; it still holds, since a clock set back dates every
/// marker ahead.
const AHEAD: f64 = 3600.0;

/// The most of a marker that's read. The harness writes a few hundred
/// bytes; a larger one is nothing it wrote, and holds by its name alone.
const READ: u64 = 64 * 1024;

/// How long what a marker held is held past the marker's going, in
/// seconds: a session woken clears its own marker as it starts, and its
/// record names its new process only a moment later, so between the two
/// nothing else says it goes on.
const LINGERS: f64 = 300.0;

/// The sessions parked now and the quests they had loaded, as the
/// harness's markers say.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parks {
    pub sessions: HashSet<String>,
    /// The quests there's a README of, so that can be held.
    pub quests: HashSet<String>,
    /// The markers that told less than one should: those that couldn't be
    /// read or were too large to be, the folder of them where that can't
    /// be, those naming a quest there's no README of, and those dated
    /// over an hour ahead. Each keeps no less than a guard that read no
    /// marker kept, and a survey's line counts them and names the first.
    pub untold: Vec<PathBuf>,
}

/// What the markers in `parked` say is parked now, each a JSON file
/// named for its session. On 10 December a guard took 2,511 entries a
/// quest had left beside its `tmp/` while its session was parked: a
/// parked session runs no process, and no host's roster need hold it, so
/// its quest read as nobody's. A marker holds from the boot it was
/// written in, as the harness reads one, since what would wake its
/// session goes with the machine; and for a week awake from its writing,
/// by `awake`, so a session parked and forgotten still ages out. A Mac's
/// boot is its clock's zero, so there the week alone ends one, as for
/// the harness, which a Mac tells of no boot either. A link is no
/// marker. The session is the one the file is named for, whatever it
/// holds, and the quest the one it says in `quest`, read whatever else
/// it says. `quests` is where each quest's README is; `booted` and `now`
/// are wall seconds.
pub fn read(parked: &Path, quests: &Path, (booted, now): (f64, f64), awake: &Awake) -> Parks {
    let mut found = Parks::default();
    let entries = match fs::read_dir(parked) {
        Ok(entries) => entries,
        // No folder holds no marker, as on a machine whose sessions never
        // park.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return found,
        Err(_) => {
            found.untold.push(parked.to_path_buf());
            return found;
        }
    };
    for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        // One gone since it was listed is a session woken, which its
        // record or its host's roster now says.
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        let written = metadata
            .modified()
            .ok()
            .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
            .map(|since| since.as_secs_f64());
        let holds =
            written.is_some_and(|at| at >= booted && awake.since(at.min(now), now) <= HOLDS);
        if !metadata.is_file() || !holds {
            continue;
        }
        let mut told = written.is_some_and(|at| at - now <= AHEAD);
        match path.file_stem().and_then(|name| name.to_str()) {
            Some(session) => {
                found.sessions.insert(session.to_owned());
            }
            None => told = false,
        }
        // A marker that can't be read names no quest, so keeps of its
        // quest's what a guard that read none kept, and is counted.
        let said = (metadata.len() <= READ)
            .then(|| fs::read(&path).ok())
            .flatten()
            .and_then(|text| serde_json::from_slice::<serde_json::Value>(&text).ok());
        match said.as_ref().map(|said| &said["quest"]) {
            // A session parks with no quest loaded too.
            Some(serde_json::Value::Null) => {}
            Some(serde_json::Value::String(quest))
                if QUEST_ID.is_match(quest) && quests.join(quest).join("README.md").is_file() =>
            {
                found.quests.insert(quest.clone());
            }
            _ => told = false,
        }
        if !told {
            found.untold.push(path);
        }
    }
    found.untold.sort();
    found
}

/// What each workspaces source of `config` that names markers reads of
/// them, by the source's name: read once, as a survey or a look at the
/// trees begins, so the scratch and the trees are judged by one reading
/// taken beside the one of the processes. A session woken as a survey
/// walked was otherwise read as neither parked nor running.
pub fn read_each(config: &Config, clock: (f64, f64), awake: &Awake) -> BTreeMap<String, Parks> {
    config
        .sources
        .iter()
        .filter_map(|(name, source)| match source {
            Source::Workspaces {
                quests,
                parked: Some(parked),
                ..
            } => Some((name.clone(), read(parked, quests, clock, awake))),
            _ => None,
        })
        .collect()
}

/// What markers held lately, by its source and its name, against when a
/// reading last held it, in monotonic seconds.
#[derive(Debug, Default)]
pub struct Lingering {
    sessions: HashMap<(String, String), f64>,
    quests: HashMap<(String, String), f64>,
}

impl Lingering {
    /// Notes what `read` holds at `now`, in monotonic seconds, and adds
    /// to it what a reading held within the last five minutes: a daemon
    /// reads the markers each minute, so what one held stays held until
    /// its session's record can say it runs. Kept in memory alone: a
    /// guard that starts reads what the markers say then.
    pub fn hold(&mut self, read: &mut BTreeMap<String, Parks>, now: f64) {
        for (source, parks) in read.iter() {
            for session in &parks.sessions {
                self.sessions.insert((source.clone(), session.clone()), now);
            }
            for quest in &parks.quests {
                self.quests.insert((source.clone(), quest.clone()), now);
            }
        }
        let lately = |seen: &f64| (0.0..=LINGERS).contains(&(now - seen));
        self.sessions.retain(|_, seen| lately(seen));
        self.quests.retain(|_, seen| lately(seen));
        for (source, session) in self.sessions.keys() {
            if let Some(parks) = read.get_mut(source) {
                parks.sessions.insert(session.clone());
            }
        }
        for (source, quest) in self.quests.keys() {
            if let Some(parks) = read.get_mut(source) {
                parks.quests.insert(quest.clone());
            }
        }
    }
}
