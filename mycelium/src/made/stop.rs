//! Asking a provider's program to stop a machine it made, which
//! keeps its disks, and to start again one it stopped: the two acts
//! a provider has beside its make and its release, each told who
//! asks and each answered in the program's own words where it
//! refuses.

use std::process::Stdio;
use std::time::Duration;

use super::ASKER;

/// How long a program has to start a machine it stopped: on 1 December
/// a provider's first answer came 116 to 148 seconds after it was asked
/// (PUR3W9 dddf411b).
const STARTED_WITHIN: Duration = Duration::from_secs(5 * 60);

/// How long a program has to stop a machine: on 16 December a provider
/// said its stop reads the machine's system first, a minute at the
/// most, and then takes 30 to 90 seconds (9R6RA6 15f68820), so twice
/// the longest of those.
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
    asked(program, "start", place, asker, STARTED_WITHIN).await
}

/// Asks `program` to stop the machine at `place`, which it made and
/// keeps with its disks, for `asker`, as [`ASKER`] says it. Nothing
/// is judged here of what the machine holds: whoever asks has.
///
/// # Errors
///
/// When it can't be run, or ends with a failure or not within
/// [`STOPPED_WITHIN`], saying which, in the program's own words where
/// it refused: a provider stops one only for whom it serves. A
/// program given up on is ended with its asking, and may have
/// stopped the machine all the same.
pub async fn stop(program: &str, place: &str, asker: &str) -> Result<(), String> {
    asked(program, "stop", place, asker, STOPPED_WITHIN).await
}

/// Runs `program act place` for `asker`, its end waited on for
/// `within`.
async fn asked(
    program: &str,
    act: &str,
    place: &str,
    asker: &str,
    within: Duration,
) -> Result<(), String> {
    let mut command = tokio::process::Command::new(program);
    command
        .args([act, place])
        .env(ASKER, asker)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let ran = tokio::time::timeout(within, command.output())
        .await
        .map_err(|_| {
            format!(
                "{program} {act} {place} said nothing within {}s",
                within.as_secs()
            )
        })?
        .map_err(|error| format!("{program} {act} couldn't run: {error}"))?;
    if ran.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    Err(format!(
        "{program} {act} {place} ended {}: {}",
        ran.status,
        said.trim()
    ))
}
