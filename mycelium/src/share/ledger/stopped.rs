//! What this machine keeps of a quest's README as it stops sharing
//! the quest: what a copy another machine still names live is held
//! against, and what a quest shared from here again starts its README
//! from.

use std::collections::BTreeMap;
use std::fs;
use std::io;

use super::{Entry, Ledger, Ledgers, README, State, Stopped, is_quest};

impl Ledgers {
    /// Keeps what `ledger` holds of `quest`'s README as sharing stops
    /// ([`Stopped`]), written aside and renamed so none reads half of it.
    /// A quest whose README is gone keeps nothing, and nothing kept
    /// before. One whose ledger names no README, as a record that waits
    /// for another machine's copy names none, leaves what was kept
    /// before as it is: nothing was read of the README it stopped at.
    /// One whose README is as an earlier stop kept it, as a quest shared
    /// again and stopped unchanged is, keeps who held it then as well.
    pub(super) fn keep_stopped(&self, quest: &str, ledger: &Ledger) -> io::Result<()> {
        let stopped = self.folder.join(format!("{quest}.stopped"));
        let Some(readme) = ledger.files.get(README) else {
            return Ok(());
        };
        if readme.hash.is_none() {
            return match fs::remove_file(stopped) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        let holds = |files: &BTreeMap<String, State>| {
            let theirs = files.get(README);
            theirs.is_some_and(|theirs| theirs.hash == readme.hash)
        };
        let held = ledger.theirs.iter().filter(|(_, files)| holds(files));
        let before = self.stopped_at(quest);
        let before = before.filter(|before| before.readme.hash == readme.hash);
        let kept = Stopped {
            readme: readme.state(),
            held: held
                .map(|(machine, _)| machine.clone())
                .chain(before.into_iter().flat_map(|before| before.held))
                .collect(),
        };
        let staged = stopped.with_extension("stopped.mycelium.tmp");
        fs::write(
            &staged,
            serde_json::to_vec(&kept).map_err(io::Error::other)?,
        )?;
        fs::rename(staged, stopped)
    }

    /// What `quest`'s README stood at as this machine last stopped
    /// sharing it, if it has since that was kept: what a copy of an ended
    /// quest another machine still names live is held against, so one
    /// with no change this machine's lacked brings nothing back, and
    /// what a quest shared from here again starts its README from. One
    /// kept that can't be read is said, and counts as none. Read only
    /// for a quest shared here no longer; one shared again and stopped
    /// again is kept anew.
    #[must_use]
    pub fn stopped_at(&self, quest: &str) -> Option<Stopped> {
        if !is_quest(quest) {
            return None;
        }
        let kept = self.folder.join(format!("{quest}.stopped"));
        let read = fs::read(&kept)
            .map_err(|error| (error.kind() != io::ErrorKind::NotFound).then_some(error))
            .and_then(|text| serde_json::from_slice(&text).map_err(|error| Some(error.into())));
        match read {
            Ok(stopped) => Some(stopped),
            Err(None) => None,
            Err(Some(error)) => {
                said!(
                    "what {quest}'s README stood at as it stopped being shared can't be read, \
                     so it is judged as if none were kept: {error}"
                );
                None
            }
        }
    }

    /// Starts the README of `ledger`, `quest`'s, from what it stood at
    /// as this machine last stopped sharing it ([`Self::stopped_at`]),
    /// where the ledger names none yet: a quest shared again, on its own
    /// or for one under it, whose README begun at nothing would stand
    /// older than its end at every machine that kept it. One that was
    /// there as the share stopped and is `here` no longer was taken
    /// away while the quest wasn't shared, and is left out: entered, the
    /// next look would say it deleted to every machine sharing the quest.
    pub fn start_from_stopped(&self, quest: &str, ledger: &mut Ledger, here: bool) {
        if ledger.files.contains_key(README) {
            return;
        }
        if let Some(stopped) = self.stopped_at(quest) {
            let State { hash, version } = stopped.readme;
            if hash.is_some() && !here {
                return;
            }
            let readme = Entry {
                hash,
                version,
                seen: None,
            };
            ledger.files.insert(README.to_owned(), readme);
        }
    }
}
