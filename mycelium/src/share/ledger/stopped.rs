//! What this machine keeps of a quest as it stops sharing the quest:
//! what its README stood at, which a copy another machine still names
//! live is held against, and the state of every other file of its
//! record. A quest shared from here again starts each from it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::super::moved::recalled;
use super::super::tree::Place;
use super::part::Column;
use super::{Entry, Held, Ledger, Ledgers, README, State, is_quest, shared_of};

/// What is kept of a quest as this machine stops sharing it
/// ([`Ledgers::stop`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stopped {
    /// The state its README stood at.
    #[serde(flatten)]
    pub readme: State,
    /// The machines that had said they held the README so: one of them
    /// holding another since changed it after the end.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub held: BTreeSet<String>,
}

impl Ledgers {
    /// Whether the mark of a person's stop of `quest` is there for
    /// sure, for the look that asks it of every quest it serves
    /// ([`Ledgers::end_stopped`]): answered from what the table of
    /// what moved under this state remembers, where it may be
    /// ([`recalled`]), and else by the disk, which whoever then
    /// holds the quest's ledger asks again.
    pub(super) fn stop_recalled(&self, quest: &str) -> bool {
        let marked = || self.unshared_mark(quest).try_exists();
        let state = self.folder.parent().unwrap_or(&self.folder);
        let kept = recalled(
            state,
            |marks| marks.stopped(quest),
            || marked().ok(),
            |marks, marked| marks.keep_stopped(quest, marked),
        );
        kept.unwrap_or_else(|| matches!(marked(), Ok(true)))
    }
}

/// The other files of a quest's record, as they are kept beside what
/// its README stood at ([`Stopped`]): each by the name a ledger gives
/// it, at the entry the ledger held of it.
#[derive(Deserialize)]
struct Others {
    /// The state of each, none where its sharing stopped on a build
    /// that kept the README's alone.
    #[serde(default)]
    files: BTreeMap<String, Entry>,
}

/// Whether a ledger's `key` names a file of a quest's record other
/// than its README.
fn other_file(key: &str) -> bool {
    key != README && shared_of(key).is_some_and(|shared| shared.place == Place::Record)
}

/// What is written of a quest as its sharing stops: `kept`, and under
/// `files` the state of each of `files`, left out where there is
/// none, so what is kept of a quest whose ledger named its README
/// alone is written as it was before any other file was kept.
fn written(kept: &Stopped, files: &BTreeMap<String, Entry>) -> io::Result<Vec<u8>> {
    if files.is_empty() {
        return serde_json::to_vec(kept).map_err(io::Error::other);
    }
    let mut whole = serde_json::to_value(kept).map_err(io::Error::other)?;
    if let Some(whole) = whole.as_object_mut() {
        let files = serde_json::to_value(files).map_err(io::Error::other)?;
        whole.insert("files".to_owned(), files);
    }
    serde_json::to_vec(&whole).map_err(io::Error::other)
}

impl Ledgers {
    /// Stops sharing `quest` as [`Self::end`] does, for one that
    /// holds its ledger, `held`, and holds it on after: what it
    /// judged of the ledger stands as the ledger goes, and nothing
    /// takes the quest up before it is done.
    ///
    /// # Errors
    ///
    /// As [`Self::end`].
    pub fn end_held_still(&self, quest: &str, held: &Held) -> io::Result<()> {
        self.end_held(quest, held)
    }

    /// Keeps what `ledger` holds of `quest` as sharing stops: its
    /// README's state ([`Stopped`]) and, beside it, the state of every
    /// other file of its record, deletions among them, written aside
    /// and renamed so none reads half of it. A file the ledger doesn't
    /// name keeps what an earlier stop kept of it, as a ledger that
    /// names its README alone, shared for the quests under it or
    /// never walked, has read nothing of the others; so what is kept
    /// holds as many states as the quest's ledgers here have named
    /// files of its record.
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
        let holds = |files: &Column<State>| {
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
        let mut files = self.others_kept(quest);
        let named = ledger.files.iter().filter(|(key, _)| other_file(key));
        files.extend(named.map(|(key, entry)| (key.clone(), entry.clone())));
        let staged = stopped.with_extension("stopped.mycelium.tmp");
        fs::write(&staged, written(&kept, &files)?)?;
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
        self.kept(quest, "README")
    }

    /// The state of every file of `quest`'s record but its README, as
    /// this machine last stopped sharing the quest: none where nothing
    /// was kept, or where what was kept can't be read, which is said.
    fn others_kept(&self, quest: &str) -> BTreeMap<String, Entry> {
        let kept: Option<Others> = self.kept(quest, "other files");
        let mut files = kept.map(|kept| kept.files).unwrap_or_default();
        files.retain(|key, _| other_file(key));
        files
    }

    /// Reads, as `T`, what was kept of `quest` as this machine last
    /// stopped sharing it, `of` naming what `T` holds of it to the
    /// log where it can't be read.
    fn kept<T: DeserializeOwned>(&self, quest: &str, of: &str) -> Option<T> {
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
                    "what {quest}'s {of} stood at as it stopped being shared can't be read, \
                     so it is judged as if none were kept: {error}"
                );
                None
            }
        }
    }

    /// The machine `quest`, ended here and shared here again, is
    /// shared for ([`Ledger::ends_for`]), where it is and its ledger
    /// can be looked at: a quest shared for none, shared no longer,
    /// or whose ledger can't be read is owed to none, and stops as
    /// any ended quest does.
    #[must_use]
    pub fn owes_end(&self, quest: &str) -> Option<String> {
        if !self.shares(quest) {
            return None;
        }
        // One that can't be looked at is owed to none here: the look
        // that stops it holds it, fails at it and says so.
        self.look(quest).ok()?.ends_for.clone()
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

    /// Starts every other file of `quest`'s record in `ledger` from
    /// the state kept of it as this machine last stopped sharing the
    /// quest, where the ledger names none yet. The next look reads
    /// each: one changed here since is this machine's change past
    /// what every machine held of it, where begun at nothing it would
    /// stand no newer than another machine's copy of what it was, and
    /// that copy would be written over it. A deletion kept is entered
    /// as one. A file that was there as the share stopped and that
    /// `here` says is gone was taken away while the quest wasn't
    /// shared, and is left out, as the README is; so is one the
    /// ledger let go of since, forgotten as deleted or taken away
    /// with its folder, which it starts again as it kept it. A quest
    /// whose sharing stopped on a build that kept its README's state
    /// alone starts every other file at nothing.
    pub fn start_others_from_stopped(
        &self,
        quest: &str,
        ledger: &mut Ledger,
        here: impl Fn(&str) -> bool,
    ) {
        for (key, kept) in self.others_kept(quest) {
            let let_go = ledger.forgotten.contains_key(&key) || ledger.away.contains_key(&key);
            let named = ledger.files.contains_key(&key);
            if !named && !let_go && (kept.hash.is_none() || here(&key)) {
                ledger.files.insert(key, Entry { seen: None, ..kept });
            }
        }
    }
}
