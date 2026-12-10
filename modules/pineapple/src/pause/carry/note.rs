//! What is noted of each stop given to other machines, one file for
//! each stop under the state folder's `carried/`: what each machine
//! holds of it, and when the latest copy of it says it was sent.
//!
//! A machine's node orders the copies of one stop by when each says it
//! was sent (`node.rs`), and this machine is the only one that sends a
//! stop it heard, so the order a node needs is the order the copies
//! were put in here. The clock gives that only while it never steps
//! back. So each copy is stamped no sooner than now and later than the
//! last one put for its stop, and that stamp is noted before the copy
//! is put, beside each machine it is put to that the note didn't name:
//! a restart while the give runs finds each owed whatever follows, and
//! the next copy stamped later than one that may still land. A clock
//! stepped back between a lot's put and a restart inside the same give
//! is the one way left to stamp a copy sooner than one put before it,
//! the note holding the first lot's stamp until the give answers; and
//! a note lost leaves the clock alone to order by, as does one
//! forgotten once every machine took its stop's end, for a stop said
//! again under that name. The note is put in place unsynced, so that
//! a stop's way to each machine waits on no disk, which is slowest
//! when agents write hardest: a power loss may put back the note from
//! before a give, with its older stamp, as well as none, and the
//! clock, which a power loss may leave behind too, then orders alone
//! until it passes what a node holds.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::super::reach::Reached;
use super::{CARRIED, Carried, Gift};

/// What is noted of one stop.
#[derive(Clone, Debug, Default)]
pub(super) struct Note {
    /// What each machine holds of it: the record as it was last given,
    /// or null for one that may hold it or not, its give having failed
    /// or not yet answered.
    pub(super) machines: Vec<(Reached, Value)>,
    /// When the latest copy of it put to a node says it was sent, in
    /// milliseconds; nought where none was put.
    pub(super) sent: u64,
}

impl Note {
    /// What is noted under `state` of the stop `name`; nothing where no
    /// note is kept or it can't be read.
    pub(super) fn read(state: &Path, name: &str) -> Self {
        // No note there says the stop was given to no machine. One
        // that can't be read, or is torn, is taken the same way, the
        // cautious reading while its stop stands, since each machine
        // listed is then given it again; a resume or an end finds no
        // machine to go to, and the copies given stand, until the
        // note reads again or its stop is given afresh.
        let kept = fs::read_to_string(state.join(CARRIED).join(format!("{name}.json")))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        let Some(kept) = kept else {
            return Self::default();
        };
        Self {
            machines: kept["machines"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|one| Some((Reached::from_kept(one)?, one.get("holds")?.clone())))
                .collect(),
            sent: kept["sent"].as_u64().unwrap_or_default(),
        }
    }

    /// Notes this of the stop `name` under `state`, written whole and
    /// renamed into place.
    pub(super) fn keep(&self, state: &Path, name: &str) -> io::Result<()> {
        let folder = state.join(CARRIED);
        fs::create_dir_all(&folder)?;
        let machines: Vec<Value> = self
            .machines
            .iter()
            .map(|(reached, holds)| {
                let mut one = reached.kept();
                one["holds"] = holds.clone();
                one
            })
            .collect();
        let path = folder.join(format!("{name}.json"));
        let written = path.with_extension("new");
        let note = json!({ "machines": machines, "sent": self.sent });
        fs::write(&written, format!("{note:#}\n"))?;
        fs::rename(&written, &path)
    }

    /// What `machine` is noted as holding, null for one that may hold
    /// the stop or not; nothing for one the note doesn't name.
    pub(super) fn holds(&self, machine: &str) -> Option<&Value> {
        self.machines
            .iter()
            .find(|(reached, _)| reached.machine == machine)
            .map(|(_, holds)| holds)
    }
}

/// Forgets what is noted of the stop `name`, once no machine holds it.
pub(super) fn forget(state: &Path, name: &str) -> io::Result<()> {
    match fs::remove_file(state.join(CARRIED).join(format!("{name}.json"))) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Each machine that couldn't take the stop kept here under `name` when
/// last given it, or hasn't yet answered a give that is running, by
/// name, so Joel's row can say his agents there may not have stopped;
/// none once each has taken it.
#[must_use]
pub fn unreached(state: &Path, name: &str) -> Vec<String> {
    let mut machines: Vec<String> = Note::read(state, name)
        .machines
        .into_iter()
        .filter(|(_, holds)| holds.is_null())
        .map(|(reached, _)| reached.machine)
        .collect();
    machines.sort();
    machines.dedup();
    machines
}

/// What a give answers when what each machine was given couldn't be noted:
/// it is kept in memory in the note's place, and written at each look
/// until it can be.
pub(super) fn unnoted(name: &str, gift: Gift, error: &io::Error) -> Carried {
    Carried {
        name: name.to_owned(),
        machine: String::new(),
        gift,
        failed: Some(format!(
            "couldn't note what was given under the state folder's {CARRIED}/, so it is \
             kept in mind until that takes a write, and a restart before then may leave a \
             resume or an end ungiven: {error}"
        )),
    }
}
