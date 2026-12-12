//! Who holds the trees a broker cut, as an account reads it: every
//! record and roster or none of them said, so a tree whose holder went
//! unread is never taken for one nobody holds.

use super::{Record, Roster};
use crate::parks::Parks;
use serde::de::DeserializeOwned;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The trees someone holds, and what of the files that say so went
/// unread.
#[derive(Debug, Default)]
pub struct Holds {
    /// Each tree a record names a holder of that still runs, or a
    /// session of that a host holds or a marker parks.
    pub held: Vec<PathBuf>,
    /// Each folder that is there and wouldn't list, and each file in
    /// one that wouldn't read as what it holds, quoted, with why: a
    /// tree it named a holder of reads as held by nobody.
    pub unread: Vec<String>,
}

/// The trees the broker's records in `records` name a holder of that
/// is still `running`, or a session of that a host's roster in
/// `rosters` holds or `parks` says is parked, as `held_trees` reads
/// them for the guard; and each record and roster that wouldn't read.
/// The guard leaves a torn one out, which keeps what it would clear;
/// an account that did would say a tree had ended whose holder it
/// never read.
pub fn holds(
    records: &Path,
    (rosters, parks): (Option<&Path>, &Parks),
    running: impl Fn(u32, f64) -> bool,
) -> Holds {
    let mut unread = Vec::new();
    let mut resting: HashSet<String> = parks.sessions.iter().cloned().collect();
    if let Some(rosters) = rosters {
        let hosted = each::<Roster>(rosters, &mut unread)
            .into_iter()
            .flat_map(|roster| roster.sessions)
            .filter_map(|hosted| hosted.session);
        resting.extend(hosted);
    }
    let held = each::<Record>(records, &mut unread)
        .into_iter()
        .filter(|record| record.held(&running, &resting))
        .map(|record| record.path)
        .collect();
    Holds { held, unread }
}

/// What each file named `.json` in `folder` holds, with into `unread`
/// the folder where it is there and won't list, and each such file
/// that won't read as one. Only those names, as the harness reads its
/// own: it stages each write beside them under another name, and a
/// host keeps its lock there, so a file half written is never one of
/// them.
fn each<T: DeserializeOwned>(folder: &Path, unread: &mut Vec<String>) -> Vec<T> {
    let mut failed = |path: &Path, why: &dyn std::fmt::Display| {
        unread.push(format!("{}: {why}", crate::quoted(path)));
    };
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        // No folder holds no file, as where no broker ever cut a tree
        // and no host runs.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            failed(folder, &error);
            return Vec::new();
        }
    };
    let mut read = Vec::new();
    for entry in entries {
        let path = match entry {
            Ok(entry) => entry.path(),
            // A listing that fails part way told of fewer files than
            // there are.
            Err(error) => {
                failed(folder, &error);
                break;
            }
        };
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let text = match fs::read(&path) {
            Ok(text) => text,
            // One gone since it was listed is a tree let go, or a host
            // that ended: it names no holder now.
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                failed(&path, &error);
                continue;
            }
        };
        match serde_json::from_slice(&text) {
            Ok(one) => read.push(one),
            Err(error) => failed(&path, &error),
        }
    }
    read
}
