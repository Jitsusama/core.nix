//! What is noted of each stop given to other machines, one file for
//! each stop under the state folder's `carried/`: what each machine
//! holds of it, and the stamp the next copy of it is sent after.
//!
//! A machine's node orders the copies of one stop by when each says it
//! was sent (`node.rs`), and this machine is the only one that sends a
//! stop it heard, so the order a node needs is the order the copies
//! were put in here. The clock gives that only while it never steps
//! back. So the copies of one give are stamped no sooner than now and
//! later than the last put for their stop before it, and that stamp
//! is noted before the first is put, beside each machine it is put to
//! that the note didn't name:
//! a restart while the give runs finds each owed whatever follows, and
//! the next copy stamped later than one that may still land. Until
//! its give answers, a machine the note didn't name is noted as
//! asked, which says only that it may hold the stop: nothing has
//! failed there, so no row names it as lacking the stop. A give cut
//! off leaves it so, and the look after gives it the stop again, or,
//! where it waits untried after another stop failed there, notes it
//! as lacking this one as any waiting machine is.
//!
//! Three things can still have a copy stamped sooner than one put
//! before it, each only where the clock has stepped back as well. A
//! restart inside a give of more lots than one, after a later lot's
//! put: the note holds the first lot's stamp until the give answers.
//! A note that couldn't be written before the put, which goes ahead
//! all the same, a stop waiting on no disk: the stamp is then in this
//! daemon's memory alone, and a restart reads the older one. And a
//! note lost, which leaves the clock alone to order by, as does one
//! forgotten once every machine took its stop's end, for a stop said
//! again under that name. The note is put in place unsynced, for the
//! same reason, a disk being slowest when agents write hardest: so a
//! power loss may put back the note from before a give, with its
//! older stamp, as well as none. In each a keep is refused until it
//! is stamped no sooner than the copy the node holds, which each
//! minute's try raises by one, or by as much as the clock has moved.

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
    /// null for one that may hold it or not, its give having failed
    /// or the machine waiting untried, or [`asking`] for one whose
    /// give hasn't answered.
    pub(super) machines: Vec<(Reached, Value)>,
    /// The stamp its next copy is sent after, in milliseconds: when
    /// the latest copy put to a node says it was sent, or later, a
    /// stamp being noted before its put, whether or not that lands.
    /// Nought where none is noted, as in a note from before copies
    /// were ordered so. The file's header says how it can fall behind
    /// a copy.
    pub(super) sent: u64,
}

impl Note {
    /// What is noted under `state` of the stop `name`; nothing where no
    /// note is kept or it can't be read.
    pub(super) fn read(state: &Path, name: &str) -> Self {
        // No note there says the stop was given to no machine. One
        // that can't be read, or is torn, is taken the same way, the
        // cautious reading while its stop stands, since each machine
        // listed is then given it again, and noted afresh, so what
        // the unread note held is lost with it: its stamp, and each
        // machine it named that is listed no longer. A resume or an
        // end finds no machine to go to, and the copies given stand,
        // until the note reads again.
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

    /// What `machine` is noted as holding, null or [`asking`] for one
    /// that may hold the stop or not; nothing for one the note doesn't
    /// name.
    pub(super) fn holds(&self, machine: &str) -> Option<&Value> {
        self.machines
            .iter()
            .find(|(reached, _)| reached.machine == machine)
            .map(|(_, holds)| holds)
    }
}

/// What a machine is noted as holding from before a stop is put to it
/// until its give answers: nothing any record equals, so it is given
/// the stop again, and whatever follows, should the give be cut off,
/// and not null, since nothing has failed there for a row to tell.
/// One left so by a give that was cut off, and waiting untried since,
/// is noted as null in its place (`give_each`).
pub(super) fn asking() -> Value {
    json!("asking")
}

/// Forgets what is noted of the stop `name`, once no machine holds it.
pub(super) fn forget(state: &Path, name: &str) -> io::Result<()> {
    match fs::remove_file(state.join(CARRIED).join(format!("{name}.json"))) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Each machine that couldn't take the stop kept here under `name` when
/// last given it, by name, so Joel's row can say his agents there may
/// not have stopped; none once each has taken it, and none whose give
/// is still running, or was cut off and is tried again at the next
/// look, where nothing has failed.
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
/// until it can be. A restart before then reads the note as it was, so
/// a machine given the stop since isn't named in it, and the next copy
/// may say it was sent before the last.
pub(super) fn unnoted(name: &str, gift: Gift, error: &io::Error) -> Carried {
    Carried {
        name: name.to_owned(),
        machine: String::new(),
        gift,
        failed: Some(format!(
            "couldn't note what was given under the state folder's {CARRIED}/, so it is \
             kept in mind until that takes a write, and a restart before then may leave a \
             resume or an end ungiven, or a copy refused as sent before the last: {error}"
        )),
    }
}
