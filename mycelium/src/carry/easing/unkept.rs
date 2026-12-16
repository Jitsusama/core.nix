//! How a node keeps the line of a look, and how often its log is
//! told that one wasn't kept: once in ten minutes, since a folder
//! that can't be written fails each look alike, a machine told to
//! empty gives a line each look, and a log told each time holds
//! little else.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::time::{Duration, Instant};

use jiff::Timestamp;
use serde_json::Value;

use super::DAY_HOLDS;
use crate::carry::ease::empties;
use crate::carry::kept;

/// How long after the log is told that a line wasn't kept before
/// it is told so again. A line that isn't kept meanwhile is
/// counted for the next told, and why it wasn't is said of none
/// but the line that is told.
const BETWEEN: Duration = Duration::from_secs(600);

/// Keeps `line`, said `at`, in `folder`'s file for its day, the folder
/// and file each its owner's alone; let go, answering false, where the
/// day's file would hold more than `holds` bytes with it, unless the
/// line carries a session, which a restart counts by
/// ([`super::eased_lately`]): a carry, but one refused before it was
/// kept, which counts for none. A line kept after one cut short starts
/// a line of its own. A new day's file lets go of the days a fortnight
/// before it. What a line says of emptying is kept apart first, whole
/// ([`empties::kept`]), and a line that says nothing else is let go.
/// Where that can't be kept the line is kept or let go all the same,
/// and the error answered after.
///
/// # Errors
///
/// Where the folder can't be made, or the line or what it says of
/// emptying can't be written.
pub fn keep(folder: &Path, at: Timestamp, line: &Value, holds: u64) -> io::Result<bool> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
    let said = empties::kept(folder, line);
    let day = at.to_zoned(jiff::tz::TimeZone::UTC).date();
    let file = folder.join(format!("{day}.jsonl"));
    if !file.exists() {
        crate::placements::let_go_before(folder, day);
    }
    let mut text = serde_json::to_string(line)?;
    text.push('\n');
    let had = fs::metadata(&file).map_or(0, |meta| meta.len());
    // A carry refused before it was kept was no carry, and a restart
    // that never reads its line only asks its session sooner.
    let counted = line["choice"] == "carry" && !super::unkept(line);
    if empties::alone(line) || (!counted && had.saturating_add(text.len() as u64) > holds) {
        return said.map(|()| false);
    }
    let mut kept = OpenOptions::new()
        .create(true)
        .read(true)
        .append(true)
        .mode(0o600)
        .open(&file)?;
    if kept::cut_short(&mut kept)? {
        text.insert(0, '\n');
    }
    kept.write_all(text.as_bytes())?;
    said.map(|()| true)
}

/// When a node's log was last told that a line of its looks wasn't
/// kept, and how many weren't kept since and went untold. It is
/// kept in the node's memory, so a node started again tells the
/// first anew.
#[derive(Debug, Default)]
pub struct Unkept {
    told: Option<Instant>,
    untold: u64,
}

impl Unkept {
    /// Keeps `line`, said `now`, in `folder` ([`keep`]), telling the
    /// log where it can't what [`Self::told`] gives of it.
    pub async fn keep(&mut self, folder: &Path, now: Timestamp, line: Value) {
        let folder = folder.to_owned();
        let kept = tokio::task::spawn_blocking(move || keep(&folder, now, &line, DAY_HOLDS))
            .await
            .map_err(|error| error.to_string())
            .and_then(|kept| kept.map_err(|error| error.to_string()));
        let told = kept
            .err()
            .and_then(|error| self.told(&error, Instant::now()));
        if let Some(told) = told {
            said!("{told}");
        }
    }

    /// What the log is told of `error`, why a line wasn't kept
    /// `at` a time, with how many went untold since it was last
    /// told of one; or nothing sooner than [`BETWEEN`] after that,
    /// the line counted as untold.
    pub(super) fn told(&mut self, error: &str, at: Instant) -> Option<String> {
        if (self.told).is_some_and(|told| at.duration_since(told) < BETWEEN) {
            self.untold += 1;
            return None;
        }
        self.told = Some(at);
        let untold = match std::mem::take(&mut self.untold) {
            0 => String::new(),
            untold => format!(
                "; lines that weren't kept since the log was last told of one, and went untold: \
                 {untold}"
            ),
        };
        Some(format!(
            "what this machine would do to ease itself isn't kept: {error}{untold}"
        ))
    }
}
