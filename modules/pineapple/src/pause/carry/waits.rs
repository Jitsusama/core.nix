//! How long each machine that couldn't take what it was given waits, and
//! the file in the state folder that keeps it through a restart, so a
//! switch restarting pineapple doesn't begin each wait again from a
//! minute.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::{AGAIN_MOST_MS, AGAIN_MS, Carrier};

/// The file under the state folder where how long each machine waits is
/// kept, so a restart takes each wait up where it stood.
pub const WAITS: &str = "carry-waits.json";

/// A machine that couldn't take what it was given, waiting to be tried
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Waiting {
    /// When it last failed anything, in milliseconds: nothing is tried
    /// there within a minute of it, and a standing stop no later.
    pub(super) failed_at: u64,
    /// When it last failed a resume or an end, in milliseconds, which
    /// the wait for those it has failed counts from.
    pub(super) backed_from: u64,
    /// How long those wait from then, in milliseconds, doubled each time
    /// one it failed before never runs there again. A stop the machine
    /// failed, a minute apart, leaves it as it is; a record its node
    /// refused, a stop's as any, cuts it back to the minute.
    pub(super) wait: u64,
    /// The stops whose resume or end it has failed, by name, which share
    /// the wait; one not among them waits only the minute.
    pub(super) tried: BTreeSet<String>,
}

impl Waiting {
    /// The wait as the state folder keeps it, or none where it can't be
    /// read whole.
    fn read(kept: &Value) -> Option<Self> {
        Some(Self {
            failed_at: kept["failed_at"].as_u64()?,
            backed_from: kept["backed_from"].as_u64()?,
            wait: kept["wait"].as_u64()?.clamp(AGAIN_MS, AGAIN_MOST_MS),
            tried: kept["tried"]
                .as_array()?
                .iter()
                .filter_map(|name| name.as_str().map(str::to_owned))
                .collect(),
        })
    }

    /// The wait as the state folder keeps it.
    fn kept(&self) -> Value {
        json!({
            "failed_at": self.failed_at,
            "backed_from": self.backed_from,
            "wait": self.wait,
            "tried": self.tried,
        })
    }
}

impl Carrier {
    /// A carrier taking up the waits [`Carrier::keep`] left under `state`,
    /// so a restart doesn't try every machine gone at once and begin its
    /// wait again from a minute. A machine whose wait can't be read whole
    /// waits on nothing, as it would with nothing kept, and one whose last
    /// failure reads later than `at`, as after the clock stepped back, is
    /// read as failing at `at`, keeping how long its wait had grown.
    ///
    /// # Errors
    ///
    /// When the file is there but can't be read, or isn't JSON.
    pub fn kept(state: &Path, at: u64) -> io::Result<Self> {
        let text = match fs::read_to_string(state.join(WAITS)) {
            Ok(text) => text,
            // None kept yet, as before any machine first failed, is none
            // waiting.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };
        let kept: Value = serde_json::from_str(&text).map_err(io::Error::other)?;
        let again: BTreeMap<String, Waiting> = kept["machines"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(machine, waiting)| Some((machine.clone(), Waiting::read(waiting)?)))
            .collect();
        let mut carrier = Self {
            on_disk: again.clone(),
            again,
            ..Self::default()
        };
        carrier.read_as_now(at);
        Ok(carrier)
    }

    /// Keeps how long each machine waits under `state`, for
    /// [`Carrier::kept`] to take up after a restart, when it has changed
    /// since it was last kept.
    ///
    /// # Errors
    ///
    /// When the file can't be written; it's tried again at the next call.
    pub fn keep(&mut self, state: &Path) -> io::Result<()> {
        if self.again == self.on_disk {
            return Ok(());
        }
        let machines: serde_json::Map<String, Value> = self
            .again
            .iter()
            .map(|(machine, waiting)| (machine.clone(), waiting.kept()))
            .collect();
        let path = state.join(WAITS);
        let written = path.with_extension("new");
        fs::write(&written, format!("{:#}\n", json!({ "machines": machines })))?;
        fs::rename(&written, &path)?;
        self.on_disk = self.again.clone();
        Ok(())
    }
}
