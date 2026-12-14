//! Asking a provider's program to make a machine: the one line it
//! says of what it made, the name a person can say for it among it,
//! and the make as the book keeps it.

use std::process::Stdio;
use std::time::Duration;

use serde::Deserialize;

use super::{ASKER, MADE_WITHIN, Made, Marks};
use crate::offer::Offer;

/// What a program says it made.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Said {
    place: String,
    machine: String,
    until: jiff::Timestamp,
    /// A name a person can say for it, where it has one.
    #[serde(default)]
    called: Option<serde_json::Value>,
}

/// What `said` calls the machine it made, where that is a name a
/// person can say. One that isn't is left out and the log told, by
/// the machine: the machine is made by then, so the line is kept
/// with all else it says.
fn called(program: &str, said: &Said) -> Option<String> {
    let called = said.called.as_ref().filter(|called| !called.is_null())?;
    crate::declared::for_a_person::called_read(called)
        .inspect_err(|why| {
            said!(
                "{program} made {} and called it what is left out, since {why}: the \
                 machine is kept as made, with no name a person can say",
                crate::declared::controls_escaped(&said.machine)
            );
        })
        .ok()
}

/// Asks `offer`'s program to make a machine of its shape, to live
/// `lasting`, for `asker`, as [`ASKER`] says it.
///
/// # Errors
///
/// When it can't be run, ends with a failure or not within
/// [`MADE_WITHIN`], or says something other than what it made, saying
/// which.
pub async fn make(offer: &Offer, lasting: Duration, asker: &str) -> Result<Made, String> {
    let program = &offer.provider;
    let mut command = tokio::process::Command::new(program);
    command
        .args(["make", &offer.shape, "--lasting"])
        .arg(lasting.as_secs().to_string())
        .env(ASKER, asker)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let ran = tokio::time::timeout(MADE_WITHIN, command.output())
        .await
        .map_err(|_| {
            format!(
                "{program} make {} said nothing within {}s",
                offer.shape,
                MADE_WITHIN.as_secs()
            )
        })?
        .map_err(|error| format!("{program} make couldn't run: {error}"))?;
    if !ran.status.success() {
        let said = String::from_utf8_lossy(&ran.stderr);
        return Err(format!(
            "{program} make {} ended {}: {}",
            offer.shape,
            ran.status,
            said.trim()
        ));
    }
    let text = String::from_utf8_lossy(&ran.stdout);
    let said: Said = serde_json::from_str(text.trim()).map_err(|error| {
        format!(
            "{program} make {} said {}, which isn't what it made: {error}",
            offer.shape,
            text.trim()
        )
    })?;
    Ok(Made {
        called: called(program, &said),
        provider: program.clone(),
        shape: offer.shape.clone(),
        place: said.place,
        machine: said.machine,
        until: said.until,
        costs: offer.costs.clone(),
        asker: Some(asker.to_owned()),
        sessions_at_most: offer
            .facts
            .declared
            .as_ref()
            .and_then(|declared| declared.sessions_at_most),
        marks: offer.facts.declared.as_ref().map(|declared| Marks {
            reach: declared.reach.clone(),
            taints: declared.taints.clone(),
        }),
    })
}
