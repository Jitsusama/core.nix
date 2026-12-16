//! Asking a provider's program to stop a machine it made, which
//! keeps its disks, and to start again one it stopped: the two acts
//! a provider has beside its make and its release. The start is
//! moved here as it stood; the stop is a stand-in, its body left to
//! do.

use std::process::Stdio;
use std::time::Duration;

use super::ASKER;

/// How long a program has to start a machine it stopped: on 1 December
/// a provider's first answer came 116 to 148 seconds after it was asked
/// (PUR3W9 dddf411b).
const STARTED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// How long a program has to stop a machine.
pub const STOPPED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// Asks `program` to start again the machine at `place`, which it
/// stopped and still keeps, for `asker`, as [`ASKER`] says it.
///
/// # Errors
///
/// When it can't be run, or ends with a failure or not within
/// [`STARTED_WITHIN`], saying which, in the program's own words where
/// it refused: a provider starts one only for whom it serves.
pub async fn start_again(program: &str, place: &str, asker: &str) -> Result<(), String> {
    let mut command = tokio::process::Command::new(program);
    command
        .args(["start", place])
        .env(ASKER, asker)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let ran = tokio::time::timeout(STARTED_WITHIN, command.output())
        .await
        .map_err(|_| {
            format!(
                "{program} start {place} said nothing within {}s",
                STARTED_WITHIN.as_secs()
            )
        })?
        .map_err(|error| format!("{program} start couldn't run: {error}"))?;
    if ran.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    Err(format!(
        "{program} start {place} ended {}: {}",
        ran.status,
        said.trim()
    ))
}

/// Asks `program` to stop the machine at `place`, which it made and
/// keeps with its disks, for `asker`, as [`ASKER`] says it.
///
/// # Errors
///
/// When it can't be run, or ends with a failure or not within
/// [`STOPPED_WITHIN`], saying which, in the program's own words where
/// it refused.
pub async fn stop(program: &str, place: &str, asker: &str) -> Result<(), String> {
    todo!()
}
