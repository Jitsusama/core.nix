//! What this machine knows of a shared quest's files: each one's content
//! and version, as it last saw them, kept in mycelium's own folder.
//!
//! A machine adds one to its own count in a file's version when it sees the
//! file's content change on its disk, so the ledger is how it tells a
//! change it made from one it took: a file it took is entered as taken, and
//! a scan then finds nothing new in it. Each file's size and modification
//! time are kept too, so a scan hashes only what may have changed, once
//! they can be trusted: a file's clock ticks coarsely, so one changed
//! again within a tick of being hashed keeps its time, and a size and time
//! that recent are hashed again rather than kept, as git does.
//!
//! A file deleted is kept as deleted only until every other machine sharing
//! the quest is known to hold it deleted too, then forgotten, so a scratch
//! whose files come and go doesn't leave a ledger of tombstones
//! ([`super::forget`]).
//!
//! Long because its tests, over half of it, walk how a ledger is kept, read
//! back and shared between holds.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{self, Read as _};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rustix::fs::FlockOperation;
use serde::{Deserialize, Serialize};

use super::clones::Clone;
use super::landed::Landed;
use super::settle::State;
use super::tree::{Met, Quest, Shared};
use super::version::Version;

mod apart;
mod stamp;

use stamp::Stamp;

/// One file as this machine last saw it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// Its content's hash, or `None` once deleted.
    pub hash: Option<String>,
    /// Which machines' changes it has seen.
    pub version: Version,
    /// Its size and modification time on this disk when last hashed, so
    /// an unchanged file isn't hashed again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<Seen>,
}

/// A file's size and modification time on this disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    /// Its length in bytes.
    pub len: u64,
    /// When it was last modified, in nanoseconds since the epoch.
    pub modified: u128,
}

impl Entry {
    /// The state another machine is told of.
    #[must_use]
    pub fn state(&self) -> State {
        State {
            hash: self.hash.clone(),
            version: self.version.clone(),
        }
    }
}

/// What this machine knows of one shared quest.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    /// Each file, by its key ([`key_of`]).
    pub files: BTreeMap<String, Entry>,
    /// The journey both ends last held, which a merge of two journeys
    /// written apart is taken against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journey: Option<String>,
    /// The file beside the ledger that its journey and its forgotten
    /// deletions stand in, where a build wrote them apart
    /// ([`apart`]): none once read, and written by this build never.
    #[serde(default, deserialize_with = "apart::named", skip_serializing)]
    pub apart: Option<u64>,
    /// The folders of the quest's scratch that are shared, by name.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub scratch: BTreeSet<String>,
    /// The git clones in those folders, by their paths in the scratch, as
    /// this machine last found them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub clones: BTreeMap<String, Clone>,
    /// What each other machine last said it holds of the quest's files,
    /// or was seen to take, by machine and key: only those this machine
    /// holds too, and a file this machine holds deleted only while that
    /// machine holds it deleted too, so a file deleted here drops out of
    /// what a machine holding it says. A machine named here has said it
    /// shares the quest, or asked for a file of it, even holding none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub theirs: BTreeMap<String, BTreeMap<String, State>>,
    /// Each file deleted and forgotten, by its key, with every version it
    /// was last known at here and on the other machines, joined: a file
    /// seen here anew starts from its own key's, so one written again
    /// after its deletion was forgotten is newer than that deletion,
    /// wherever it is still kept, and a copy that old or older offered
    /// later is refused ([`Self::forgotten_over`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub forgotten: BTreeMap<String, Version>,
    /// Each file held here no longer since the named scratch folder it
    /// was in was taken away whole, by its key, at the state it was
    /// last held at ([`Self::scan_past`]): neither held nor held
    /// deleted, so none is said and none is found gone. An ask for one
    /// is answered under that hash with no body, as it was while the
    /// file was held; one seen here again is taken up from that state,
    /// so the same file is no change and one written anew is newer
    /// than the copies other machines kept; one entered again, as
    /// one come back from another machine is, is kept here no longer
    /// ([`Self::enter`]); and a copy that has not seen this state
    /// nor holds its content is never taken as the file
    /// ([`Self::kept_unseen`]), so none older comes back over it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub away: BTreeMap<String, State>,
    /// The machines named in `theirs` whose link carries the quest's
    /// README alone, so no deletion of another file waits on them.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub readme_alone: BTreeSet<String>,
    /// What each worker given the quest to read last said it holds of
    /// its files, by machine and key, only those it holds as this machine
    /// does: a worker that spoke and holds none yet is kept, holding
    /// nothing, so a share waiting for it waits for its files rather than
    /// reading it as a machine that never took the quest up.
    /// Kept apart from `theirs`, which takes a machine's writes and lets
    /// its runs into this one's trees: a worker's word only tells a share
    /// waiting for it that the quest arrived ([`super::reached::reach`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub read: BTreeMap<String, BTreeMap<String, State>>,
    /// The hash of this machine's copy of each file each worker given the
    /// quest last said it held, by machine and key, kept when the worker
    /// says it holds another: what a worker's write was built on, judged
    /// by this machine's own record rather than the version the worker
    /// sends ([`Self::built_on`]). Dropped with the worker once it is let
    /// go.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub held_by: BTreeMap<String, BTreeMap<String, String>>,
    /// The hashes of this machine's copies of each file it sent each
    /// worker given the quest, by machine and key, oldest first, since
    /// the one that worker last said it held: at most [`SENT_KEPT`] a
    /// file, dropped with the file once this machine holds it no longer
    /// and with the worker once it is let go. A copy a worker names under
    /// any of them is this machine's own, come back late, and no writing
    /// of the worker's ([`Self::sent_since`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sent: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    /// The bytes each worker given the quest to write has written of
    /// its record, by machine and the path in the record written, a
    /// copy put beside under its own: what a worker's writing of a
    /// quest in all is counted from, since a version it sends counts
    /// only what it cares to say. Kept when the worker is let go, as
    /// the files it wrote are ([`Self::let_go`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub written: BTreeMap<String, BTreeMap<String, u64>>,
    /// Whether the quest is shared only as one above another shared quest,
    /// so it stops once no shared quest is under it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub above: bool,
    /// Whether this machine's own record of the quest, there before it was
    /// taken up from another machine, still waits to move aside until that
    /// machine's copy first comes. Until then it is neither read nor said,
    /// so it is never taken for a change made here, and a link that drops
    /// first leaves it where it was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub aside: bool,
    /// The machine whose copy the record waits for, while it does, so a
    /// share refused meanwhile can name it. Kept apart from `theirs`,
    /// which lets a machine's runs into this one's trees, since nothing
    /// of its copy has come.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits_for: Option<String>,
    /// The worker whose README of the quest, taken here, says it ended,
    /// while one does: a quest ended so stops being shared here with
    /// none of this machine's scratch taken away, since a worker given a
    /// quest to write may end it, never have this machine's files of it
    /// swept at its word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_by: Option<String>,
    /// What each file of the record landed as here that names a place
    /// under this account's home folder by name ([`Landed`]), by its
    /// path in the record: read by it, the file crosses as it came
    /// for as long as its bytes stand as they landed. One whose bytes
    /// have changed since is read as any text, and is kept all the
    /// same, so the same bytes put back read as they crossed again.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub landed: BTreeMap<String, Landed>,
    /// The files of the record weighed once, as held here under
    /// another hash than an end that is no worker held them under
    /// ([`super::landed::Weighed`]), by the key they are held by, each
    /// with the count of this machine's the file was held at as it was
    /// weighed. A file is weighed once for as long as this ledger holds
    /// it or holds it deleted, whatever the weighing found, and through
    /// a person's stop of the quest ([`Self::resume`]). One found to be
    /// a text as it
    /// landed is entered at a lower count of this machine's, and the
    /// next change this machine makes of it counts from above the one
    /// kept here, so no version is said of two texts.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub weighed: BTreeMap<String, u64>,
}

/// A shared file's key in a ledger and on a link: its place and its path.
#[must_use]
pub fn key_of(shared: &Shared) -> String {
    let place = match shared.place {
        super::tree::Place::Record => "record",
        super::tree::Place::Scratch => "scratch",
    };
    format!("{place}/{}", shared.path)
}

/// The named scratch folder the file keyed `key` is in, or none for a
/// file that is in none.
fn named_folder(key: &str) -> Option<&str> {
    key.strip_prefix("scratch/")?.split('/').next()
}

/// The shared file a key names, if it names one.
#[must_use]
pub fn shared_of(key: &str) -> Option<Shared> {
    let (place, path) = key.split_once('/')?;
    let place = match place {
        "record" => super::tree::Place::Record,
        "scratch" => super::tree::Place::Scratch,
        _ => return None,
    };
    Some(Shared {
        place,
        path: path.to_owned(),
    })
}

/// The coarsest a filesystem's clock may tick, FAT's two seconds; Linux's
/// own tick its timer, a few milliseconds.
const GRAIN: Duration = Duration::from_secs(2);

/// How many of this machine's copies of a file a ledger keeps as sent a
/// worker ([`Ledger::sent`]): a file written oftener than this before the
/// worker's word of a copy comes back has that copy read as the worker's
/// writing, as every such copy was before any was kept.
const SENT_KEPT: usize = 8;

/// Now, in nanoseconds since the epoch, as a file's time is kept.
#[must_use]
pub fn clock() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos())
}

/// `seen`, read at `read_at`, if it may stand for the content read then:
/// only once the file was last changed a clock's grain before, since a
/// change within the same tick leaves the same time.
#[must_use]
pub fn lasting(seen: Seen, read_at: u128) -> Option<Seen> {
    (seen.modified + GRAIN.as_nanos() < read_at).then_some(seen)
}

/// A file's size and modification time, if it is there.
pub fn seen(path: &Path) -> io::Result<Option<Seen>> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(Some(Seen {
            len: metadata.len(),
            modified: metadata
                .modified()?
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos()),
        })),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// How a copy that has not seen what this machine last held of a file
/// it holds no longer stands against that ([`Ledger::kept_unseen`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unseen {
    /// Older than what was held, or a deletion made apart from it.
    Behind,
    /// A live copy written apart from what was held.
    Apart,
}

/// What a look at a shared file found, against what this machine last saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sight {
    /// As it was.
    Same,
    /// The same content, its size and time now standing, which the ledger
    /// keeps so the file isn't read again until they change; or the
    /// same content of a file held no longer, taken up again.
    Settled,
    /// Its content changed, or it came or went.
    Changed,
}

impl Sight {
    /// Whether the ledger holds something new of the file, to be kept.
    #[must_use]
    pub fn is_new(self) -> bool {
        self != Self::Same
    }
}

/// What a look at every file of a quest found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scan {
    /// The key of each file whose content changed, or that came or went.
    pub changed: Vec<String>,
    /// Whether the ledger holds something new of any file, to be kept.
    pub is_new: bool,
    /// The key of each file held here no longer, since the named
    /// scratch folder it was in was taken away whole
    /// ([`Ledger::away`]): it is neither held nor held deleted, so
    /// none of them is said.
    pub away: Vec<String>,
    /// The key of each path passed over, since this machine may not
    /// read it: a file whose content had to be read and couldn't be, and
    /// a folder that couldn't be listed, as itself and not as its files
    /// (the record's own folder is `record/`). What the ledger held of
    /// each, and of every file under such a folder, stands as it was.
    pub unread: Vec<String>,
}

/// Whether file `key` lies under the folder `folder` is the key of.
pub(super) fn lies_under(key: &str, folder: &str) -> bool {
    key.strip_prefix(folder)
        .is_some_and(|rest| folder.ends_with('/') || rest.starts_with('/'))
}

impl Ledger {
    /// Looks at every file of `quest` against what this machine last saw,
    /// adding one to `machine`'s count for each whose content changed,
    /// came or went. Only a file `quest` carries is found gone, so a quest
    /// walking some of its folders finds nothing gone from the rest.
    ///
    /// # Errors
    ///
    /// Where a file or folder may not be read, naming the first where
    /// it is: whoever asks this must have looked at all of the quest, as
    /// one telling what of it reached a machine does, and what was last
    /// held of a path isn't what is there. A link's look passes over
    /// instead ([`Self::scan_past`]).
    pub fn scan(&mut self, quest: &Quest, machine: &str) -> io::Result<Scan> {
        let scan = self.scan_past(quest, machine)?;
        let Some(key) = scan.unread.iter().min() else {
            return Ok(scan);
        };
        let path = shared_of(key)
            .and_then(|shared| quest.path_of(&shared).ok())
            .map_or_else(|| key.clone(), |path| path.display().to_string());
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("this machine may not read {path}, so not all of the quest is looked at"),
        ))
    }

    /// Looks at every file of `quest` as [`Self::scan`] does, for a
    /// link's look, which goes on past what it may not read: a file or
    /// folder this machine may not read, as one a seat made for itself
    /// alone, is passed over and told of ([`Scan::unread`]), so it costs
    /// the scan only itself. What was last held of such a file stands,
    /// one never held is not entered, and no file under a folder that
    /// couldn't be listed is found gone, since whether it is there
    /// can't be told.
    ///
    /// A file of a named scratch folder that is not on the disk at all
    /// is held no longer, and not held deleted ([`Scan::away`]): a
    /// folder taken away whole is no word on another machine's copy.
    /// Kept as held, each was found gone, so said deleted to every
    /// machine, once the folder was there again. The state it was held
    /// at is kept ([`Self::away`]), and it comes back from a machine
    /// that may write it here and holds it, as that machine next says
    /// so, as one taken away while its quest was unshared does
    /// ([`Self::resume`]). Whether a
    /// folder is taken away is asked of the disk once a scan, so its
    /// files are judged alike.
    pub fn scan_past(&mut self, quest: &Quest, machine: &str) -> io::Result<Scan> {
        let mut scan = Scan::default();
        let mut present = HashSet::new();
        let mut shut = Vec::new();
        quest.each_met(&mut |met| {
            let shared = match met {
                Met::File(shared) => shared,
                Met::Shut(folder) => {
                    shut.push(key_of(&folder));
                    return Ok(());
                }
            };
            let key = key_of(&shared);
            present.insert(key.clone());
            let sight = quest.seen_of(&shared).and_then(|seen| {
                seen.map(|now| self.saw(quest, &shared, &key, now, machine))
                    .transpose()
            });
            match sight {
                Ok(Some(sight)) => {
                    scan.is_new |= sight.is_new();
                    if sight == Sight::Changed {
                        scan.changed.push(key);
                    }
                }
                Ok(None) => {}
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                    scan.unread.push(key);
                }
                Err(error) => return Err(error),
            }
            Ok(())
        })?;
        let mut taken: BTreeMap<String, bool> = BTreeMap::new();
        for (key, entry) in &mut self.files {
            if present.contains(key) || shut.iter().any(|folder| lies_under(key, folder)) {
                continue;
            }
            let Some(shared) = shared_of(key).filter(|shared| quest.carries(shared)) else {
                continue;
            };
            let away = named_folder(key).is_some_and(|folder| {
                let taken = taken.entry(folder.to_owned());
                *taken.or_insert_with(|| quest.taken_away(&shared))
            });
            if away {
                if entry.hash.is_some() {
                    scan.away.push(key.clone());
                }
            } else if quest.may_be_removed(&shared) {
                let said = self.weighed.get(key).copied().unwrap_or_default();
                if gone(entry, machine, said) {
                    scan.changed.push(key.clone());
                    scan.is_new = true;
                }
            }
        }
        for key in &scan.away {
            self.holds_no_longer(key);
        }
        scan.is_new |= !scan.away.is_empty();
        scan.unread.extend(shut);
        Ok(scan)
    }

    /// Looks at one file of `quest` against what this machine last saw, as
    /// [`Self::scan`] does.
    pub fn scan_one(&mut self, quest: &Quest, shared: &Shared, machine: &str) -> io::Result<Sight> {
        if !quest.carries(shared) {
            return Ok(Sight::Same);
        }
        let key = key_of(shared);
        let said = self.weighed.get(&key).copied().unwrap_or_default();
        match quest.seen_of(shared)? {
            Some(now) => self.saw(quest, shared, &key, now, machine),
            None if quest.may_be_removed(shared)
                && self
                    .files
                    .get_mut(&key)
                    .is_some_and(|entry| gone(entry, machine, said)) =>
            {
                Ok(Sight::Changed)
            }
            None => Ok(Sight::Same),
        }
    }

    /// Looks at one file of `quest` as [`Self::scan_one`] does, but hashes
    /// it whatever its size and time say: a file replaced by one of its
    /// size under the time it had, as a tar extracts one, is otherwise
    /// entered under the hash it had for ever. A size and time found as
    /// they were are no news.
    pub fn rescan_one(
        &mut self,
        quest: &Quest,
        shared: &Shared,
        machine: &str,
    ) -> io::Result<Sight> {
        let key = key_of(shared);
        let kept = self.files.get_mut(&key).and_then(|entry| entry.seen.take());
        let sight = self.scan_one(quest, shared, machine)?;
        let seen = self.files.get(&key).and_then(|entry| entry.seen);
        Ok(match sight {
            Sight::Settled if seen == kept => Sight::Same,
            sight => sight,
        })
    }

    /// Enters file `key`, seen on disk as `now`, hashing it only if it may
    /// have changed. A size and time that stand are entered beside its
    /// hash, so a file read once isn't read again until they change. It
    /// is read before it is entered, so one that can't be read leaves
    /// what was held of it as it was, and one never held unentered: an
    /// entry with no hash is a file deleted.
    fn saw(
        &mut self,
        quest: &Quest,
        shared: &Shared,
        key: &str,
        now: Seen,
        machine: &str,
    ) -> io::Result<Sight> {
        let held = self.files.get(key);
        if held.is_some_and(|entry| entry.seen == Some(now) && entry.hash.is_some()) {
            return Ok(Sight::Same);
        }
        let read_at = clock();
        let hash = quest.content_of(shared)?.hash;
        let (forgotten, away) = (&mut self.forgotten, &mut self.away);
        // One held no longer since its folder was taken away whole is
        // taken up as it was held, so the same file there again is no
        // change, and one written anew is newer than what it was.
        let taken_up = !self.files.contains_key(key) && away.contains_key(key);
        let entry = self.files.entry(key.to_owned()).or_insert_with(|| {
            match (forgotten.remove(key), away.remove(key)) {
                // One deleted since and forgotten has seen what was
                // kept of it too.
                (Some(version), kept) => Entry {
                    version: kept
                        .iter()
                        .fold(version, |seen, state| seen.joined(&state.version)),
                    ..Entry::default()
                },
                (None, Some(state)) => Entry {
                    hash: state.hash,
                    version: state.version,
                    seen: None,
                },
                (None, None) => Entry::default(),
            }
        });
        let changed = entry.hash.as_deref() != Some(hash.as_str());
        if changed {
            let said = self.weighed.get(key).copied().unwrap_or_default();
            entry.hash = Some(hash);
            entry.version = entry.version.changed_past(machine, said);
        }
        let seen = lasting(now, read_at);
        let settled = entry.seen != seen;
        entry.seen = seen;
        // One taken up again is news to the ledger as it is kept,
        // which holds it no longer, though the file is as it was.
        Ok(if changed {
            Sight::Changed
        } else if settled || taken_up {
            Sight::Settled
        } else {
            Sight::Same
        })
    }

    /// Holds file `key` no longer, keeping the state it was held at
    /// ([`Self::away`]).
    fn holds_no_longer(&mut self, key: &str) {
        if let Some(entry) = self.files.remove(key) {
            self.away.insert(key.to_owned(), entry.state());
        }
    }

    /// Holds no longer each file of the named scratch folder `shared`
    /// is in, where that folder is not on the disk at all, as a scan
    /// that finds it so does ([`Self::scan_past`]), answering their
    /// keys: what looking at one file of it calls for, before a scan
    /// has. A file then written there, whole or beside another,
    /// makes the folder again, and a file still held of it would be
    /// found gone at the next scan and said deleted to every machine.
    pub fn taken_away_with(&mut self, quest: &Quest, shared: &Shared) -> Vec<String> {
        let key = key_of(shared);
        let Some(folder) = named_folder(&key).filter(|_| quest.taken_away(shared)) else {
            return Vec::new();
        };
        let under = format!("scratch/{folder}/");
        let away: Vec<String> = (self.files.range(under.clone()..))
            .take_while(|(key, _)| key.starts_with(&under))
            .filter(|(_, entry)| entry.hash.is_some())
            .map(|(key, _)| key.clone())
            .collect();
        for key in &away {
            self.holds_no_longer(key);
        }
        away
    }

    /// How `theirs`, what another end holds of file `key`, stands
    /// against the state this machine last held the file at before
    /// its folder was taken away ([`Self::away`]), where it has
    /// neither seen that state nor holds its content: behind it,
    /// being older or a deletion made apart from it, or a live copy
    /// written apart from it. Neither is taken as the file: it would
    /// stand for the last write made here, which it never held, and
    /// a machine that still holds that write would take it for
    /// newer. None where the file is held or was never let go, and
    /// where the copy has seen what was kept or holds the very
    /// content kept: that one comes back, entered as having seen
    /// what was kept ([`Self::enter`]).
    #[must_use]
    pub fn kept_unseen(&self, key: &str, theirs: &State) -> Option<Unseen> {
        let held = self.files.contains_key(key);
        let kept = self.away.get(key).filter(|_| !held)?;
        let same = theirs.hash.is_some() && theirs.hash == kept.hash;
        if same || theirs.version.holds(&kept.version) {
            return None;
        }
        let behind = theirs.hash.is_none() || kept.version.holds(&theirs.version);
        Some(if behind {
            Unseen::Behind
        } else {
            Unseen::Apart
        })
    }

    /// Takes up what `kept`, this quest's ledger as a person's stop of
    /// it left it ([`Ledgers::stop`]), held of this machine's own files,
    /// where this ledger names none: each file's hash and version, so one
    /// changed here while the quest was unshared is newer than what any
    /// machine holds of it, where begun at nothing it would stand no
    /// newer and be written over; each deletion; the journey merges are
    /// taken against; and the scratch folders and clones shared, so none
    /// is taken up as new and moved aside; and the state each file of
    /// a folder taken away whole was last held at ([`Self::away`]), so
    /// one written anew while the quest was unshared is newer too. A
    /// file `here` says is gone is
    /// left out, so one taken away while the quest was unshared is no
    /// deletion said to the machines sharing it, and comes back from one
    /// that holds it. What the other machines held isn't taken up: each
    /// says it again. The count a file taken up was weighed at comes
    /// with it ([`Self::weighed`]), so its next change still counts from
    /// above the count said before the stop.
    pub fn resume(&mut self, kept: Self, here: impl Fn(&str) -> bool) {
        for (key, entry) in kept.files {
            if entry.hash.is_none() || here(&key) {
                self.files.entry(key).or_insert(entry);
            }
        }
        for (key, version) in kept.forgotten {
            self.forgotten.entry(key).or_insert(version);
        }
        for (key, state) in kept.away {
            if !self.files.contains_key(&key) {
                self.away.entry(key).or_insert(state);
            }
        }
        for (path, clone) in kept.clones {
            self.clones.entry(path).or_insert(clone);
        }
        self.scratch.extend(kept.scratch);
        if self.journey.is_none() {
            self.journey = kept.journey;
        }
        for (path, landed) in kept.landed {
            self.landed.entry(path).or_insert(landed);
        }
        for (key, said) in kept.weighed {
            if self.files.contains_key(&key) {
                self.weighed.entry(key).or_insert(said);
            }
        }
    }

    /// Keeps what the file at `path` in the record just landed as
    /// ([`Landed`]), or that it landed as any text does, answering
    /// whether it landed naming a place under this home folder by
    /// name with nothing kept for its path before.
    pub fn lands(&mut self, path: &str, landed: Option<Landed>) -> bool {
        let Some(landed) = landed else {
            self.landed.remove(path);
            return false;
        };
        self.landed.insert(path.to_owned(), landed).is_none()
    }

    /// Enters what `machine` said it holds of `files`, answering whether
    /// that changed what the ledger holds of it. A file it holds deleted,
    /// as this machine and every other sharing the quest do, is forgotten
    /// ([`Self::deleted_everywhere`]).
    pub fn heard(&mut self, machine: &str, files: BTreeMap<String, State>) -> bool {
        let before = self.theirs.get(machine).cloned();
        let deleted: Vec<String> = files
            .iter()
            .filter(|(_, state)| state.hash.is_none())
            .map(|(key, _)| key.clone())
            .collect();
        self.theirs
            .entry(machine.to_owned())
            .or_default()
            .extend(files);
        self.bound_theirs();
        let forgot = self.forget_deleted(&deleted);
        forgot || self.theirs.get(machine) != before.as_ref()
    }

    /// Names `machine` as sharing the quest, holding nothing yet if it
    /// wasn't named, as one asking for a file of it does, so a deletion
    /// waits for it even where it drops before saying it took the file.
    /// Answers whether it wasn't named before.
    pub fn asked_by(&mut self, machine: &str) -> bool {
        if self.theirs.contains_key(machine) {
            return false;
        }
        self.theirs.insert(machine.to_owned(), BTreeMap::new());
        true
    }

    /// Whether entering what `worker` said it holds of `files` would
    /// change what the ledger holds ([`Self::read_by`]), told without
    /// changing it, so a ledger most of a worker's words leave as it is
    /// need not be copied to hear them: a worker not named yet, a copy
    /// it names behind the last sent it, or a file it holds otherwise
    /// than the ledger last entered.
    #[must_use]
    pub fn would_read_by(&self, worker: &str, files: &BTreeMap<String, State>) -> bool {
        let Some(read) = self.read.get(worker) else {
            return true;
        };
        let sent = self.sent.get(worker);
        files.iter().any(|(key, state)| {
            let named = |hash: &String| Some(hash) == state.hash.as_ref();
            let behind = sent
                .and_then(|sent| sent.get(key))
                .and_then(|sent| sent.iter().position(named))
                .is_some_and(|held| held >= 1);
            let ours = self
                .files
                .get(key)
                .filter(|ours| ours.hash.is_some() && ours.hash == state.hash);
            behind || read.get(key) != ours.map(Entry::state).as_ref()
        })
    }

    /// Enters what `worker`, given the quest to read, said it holds of
    /// `files`, answering whether that changed what the ledger holds of
    /// it. Only a file it holds as this machine holds it, by its content's
    /// hash, is kept, and kept as this machine's own state: the worker
    /// names nothing this machine doesn't hold, and chooses nothing of
    /// what is written. Any other file it names is dropped, so what is
    /// kept of a worker is bounded by what this machine holds, while the
    /// worker itself is kept holding what is left, even nothing.
    pub fn read_by(&mut self, worker: &str, files: BTreeMap<String, State>) -> bool {
        let before = self.read.get(worker).cloned();
        let mut behind = false;
        let read = self.read.entry(worker.to_owned()).or_default();
        for (key, state) in files {
            // A copy sent it before the one it names is behind what it
            // holds now, so one it names after is its own writing.
            let sent = self
                .sent
                .get_mut(worker)
                .and_then(|sent| sent.get_mut(&key));
            let held = sent.as_ref().and_then(|sent| {
                let named = |hash: &String| Some(hash) == state.hash.as_ref();
                sent.iter().position(named)
            });
            if let (Some(sent), Some(held @ 1..)) = (sent, held) {
                sent.drain(..held);
                behind = true;
            }
            match self.files.get(&key) {
                Some(ours) if ours.hash.is_some() && ours.hash == state.hash => {
                    if let Some(hash) = &ours.hash {
                        self.held_by
                            .entry(worker.to_owned())
                            .or_default()
                            .insert(key.clone(), hash.clone());
                    }
                    read.insert(key, ours.state());
                }
                _ => {
                    read.remove(&key);
                }
            }
        }
        behind || self.read.get(worker) != before.as_ref()
    }

    /// The hash of this machine's copy of file `key` that `worker` last
    /// said it held ([`Self::read_by`]), which is what a write it sends
    /// next was built on: none where it never held one of this machine's.
    #[must_use]
    pub fn built_on(&self, worker: &str, key: &str) -> Option<&str> {
        self.held_by.get(worker)?.get(key).map(String::as_str)
    }

    /// Keeps that `worker` is sent this machine's copy of file `key` as
    /// it stands, answering whether that is new to the ledger: the copies
    /// sent it last, at most [`SENT_KEPT`] a file, the oldest dropped for
    /// a newer. One sent before and sent again is kept once, as the one
    /// sent last, so the copies sent between its two sendings are behind
    /// it once the worker says it holds it ([`Self::read_by`]). A file
    /// this machine doesn't hold is kept as none.
    pub fn sends(&mut self, worker: &str, key: &str) -> bool {
        let Some(hash) = self.files.get(key).and_then(|entry| entry.hash.clone()) else {
            return false;
        };
        self.sent_as(worker, key, hash)
    }

    /// Keeps that `worker` was sent the copy of file `key` whose
    /// content hashes to `hash`, as [`Self::sends`] does of the copy
    /// this machine holds now.
    fn sent_as(&mut self, worker: &str, key: &str, hash: String) -> bool {
        let sent = self.sent.entry(worker.to_owned()).or_default();
        let sent = sent.entry(key.to_owned()).or_default();
        if sent.last() == Some(&hash) {
            return false;
        }
        sent.retain(|sent| *sent != hash);
        sent.push(hash);
        if sent.len() > SENT_KEPT {
            sent.remove(0);
        }
        true
    }

    /// What [`Self::sends`] enters of `worker` and file `key` as this
    /// ledger stands, to be entered again in a ledger kept soon
    /// ([`Held::keep_soon`]).
    pub fn sent_again(&self, worker: &str, key: &str) -> impl Fn(&mut Self) + Send + Sync + use<> {
        let (worker, key) = (worker.to_owned(), key.to_owned());
        let hash = self.files.get(&key).and_then(|entry| entry.hash.clone());
        move |ledger: &mut Self| {
            // Entered only in a ledger that holds the file, as
            // [`Self::sends`] keeps none of a file this machine
            // doesn't hold: another process may have let it go.
            let held = ledger.files.get(&key);
            let held = held.is_some_and(|entry| entry.hash.is_some());
            if let Some(hash) = hash.as_ref().filter(|_| held) {
                ledger.sent_as(&worker, &key, hash.clone());
            }
        }
    }

    /// What [`Self::read_by`] enters of `worker` and `files`, to be
    /// entered again in a ledger kept soon ([`Held::keep_soon`]): of
    /// the files this ledger names alone, which are all `read_by`
    /// keeps anything of, and each by its hash alone, which is all
    /// `read_by` weighs, where that is as long as one this program
    /// makes: any other matches no file's and is kept as none. So
    /// what is kept to enter them again is bounded by what this
    /// machine holds, whatever a worker said.
    pub fn read_again(
        &self,
        worker: &str,
        files: &BTreeMap<String, State>,
    ) -> impl Fn(&mut Self) + Send + Sync + use<> {
        let named = files
            .iter()
            .filter(|(key, _)| self.files.contains_key(*key));
        let named = named.map(|(key, state)| {
            let hash = state.hash.as_ref();
            let hash = hash.filter(|hash| hash.len() == 2 * blake3::OUT_LEN);
            let version = Version::default();
            let hash = hash.cloned();
            (key.clone(), State { hash, version })
        });
        let (worker, files) = (worker.to_owned(), named.collect::<BTreeMap<_, _>>());
        move |ledger: &mut Self| {
            ledger.read_by(&worker, files.clone());
        }
    }

    /// Whether `hash` is that of a copy of file `key` this machine sent
    /// `worker` since the one the worker last said it held, or of that
    /// one ([`Self::sends`], [`Self::read_by`]): the bytes of this
    /// machine's own earlier copy, by its own record alone. Whether the
    /// worker has since written them itself is for its version to say.
    #[must_use]
    pub fn sent_since(&self, worker: &str, key: &str, hash: &str) -> bool {
        let sent = self.sent.get(worker).and_then(|sent| sent.get(key));
        sent.is_some_and(|sent| sent.iter().any(|sent| sent == hash))
    }

    /// Keeps what the other machines hold, and what the workers given the
    /// quest read and were sent, to the files this one holds, answering
    /// whether any dropped out. Of a file this one holds deleted, another
    /// machine's deletion is kept, so it is known when every machine
    /// holds it deleted; so is the count it was weighed at
    /// ([`Self::weighed`]), which goes only with the file's whole entry.
    pub fn bound_theirs(&mut self) -> bool {
        let mut dropped = false;
        for held in self.theirs.values_mut() {
            let before = held.len();
            held.retain(|key, state| {
                self.files
                    .get(key)
                    .is_some_and(|entry| entry.hash.is_some() == state.hash.is_some())
            });
            dropped |= held.len() != before;
        }
        for held in self.read.values_mut() {
            let before = held.len();
            held.retain(|key, state| {
                state.hash.is_some()
                    && self
                        .files
                        .get(key)
                        .is_some_and(|entry| entry.hash.is_some())
            });
            dropped |= held.len() != before;
        }
        for sent in self.sent.values_mut() {
            let before = sent.len();
            sent.retain(|key, _| {
                self.files
                    .get(key)
                    .is_some_and(|entry| entry.hash.is_some())
            });
            dropped |= sent.len() != before;
        }
        self.sent.retain(|_, sent| !sent.is_empty());
        let before = self.weighed.len();
        let files = &self.files;
        self.weighed.retain(|key, _| files.contains_key(key));
        dropped |= self.weighed.len() != before;
        dropped
    }

    /// Every file's state, as the other end is told it.
    #[must_use]
    pub fn states(&self) -> BTreeMap<String, State> {
        self.files
            .iter()
            .map(|(key, entry)| (key.clone(), entry.state()))
            .collect()
    }
}

/// Enters a file as gone from this machine's disk, unless it was already,
/// answering whether it was there before: a change of `machine`'s, which
/// counts from above `said`, the count it said of the file as it was
/// weighed ([`Ledger::weighed`]).
fn gone(entry: &mut Entry, machine: &str, said: u64) -> bool {
    if entry.hash.is_none() {
        return false;
    }
    entry.hash = None;
    entry.seen = None;
    entry.version = entry.version.changed_past(machine, said);
    true
}

/// What letting go of machines did across the ledgers.
#[derive(Debug, Default)]
pub struct LetGo {
    /// The quests whose ledgers named one, and let it go.
    pub quests: Vec<String>,
    /// The quests whose ledgers couldn't be read or kept, with why.
    pub failed: Vec<(String, io::Error)>,
}

/// A quest's README, as a ledger names its files.
const README: &str = "record/README.md";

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

/// Where this machine keeps its ledgers, one a shared quest.
#[derive(Debug, Clone)]
pub struct Ledgers {
    folder: PathBuf,
}

/// A ledger held for changing: nobody else on this machine reads or
/// writes it until it is let go, and it is written back with [`Held::keep`].
pub struct Held {
    /// The ledger.
    pub ledger: Ledger,
    path: PathBuf,
    _lock: fs::File,
}

/// A ledger held as a [`Held`] one is, nobody else on this machine
/// reading or writing it until it is let go, and shared with the copy
/// kept as read: its holder looks at it, and copies it only to change
/// it ([`Self::to_change`]). On 6 December each Holds a worker said was
/// heard under a hold that copied the ledger whole, and nearly every
/// one changed nothing: a third of the time of a node's worker threads,
/// on a machine sharing 309 quests with 25 workers.
pub struct Looked {
    /// The ledger, as it was read.
    pub ledger: Arc<Ledger>,
    path: PathBuf,
    lock: fs::File,
}

impl Looked {
    /// The ledger held still, and copied for changing: the one copy a
    /// holder that changes it makes. One held anew, which nothing else
    /// keeps, is handed over as it is.
    #[must_use]
    pub fn to_change(self) -> Held {
        let ledger = Arc::try_unwrap(self.ledger).unwrap_or_else(|read| copy_of(&read));
        Held {
            ledger,
            path: self.path,
            _lock: self.lock,
        }
    }
}

impl Held {
    /// Writes the ledger back, by rename so no reader sees half of it, and
    /// keeps it as read, so the next hold need not parse what it wrote.
    /// One of a quest a person stopped sharing here ([`Ledgers::stop`])
    /// is written only as a quest above another's, for its README: a link
    /// looks whether a quest is shared before it holds its ledger, so a
    /// stop made between the two would be undone by the keep after it,
    /// and the mark never read again with a ledger there. A look ends
    /// one such a keep left behind ([`Ledgers::end_stopped`]).
    ///
    /// # Errors
    ///
    /// When the ledger can't be written, or whether a person stopped
    /// sharing its quest can't be read, so nothing is written on a guess.
    pub fn keep(&self) -> io::Result<()> {
        if self.stopped()? {
            return Ok(());
        }
        self.keep_anew()
    }

    /// Whether a person stopped sharing this ledger's quest here, so
    /// that it isn't written ([`Self::keep`]): never one shared only
    /// as a quest above another's.
    fn stopped(&self) -> io::Result<bool> {
        if self.ledger.above {
            return Ok(false);
        }
        self.path
            .with_extension("unshared")
            .try_exists()
            .map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "whether a person stopped sharing the quest of {} can't be read, so \
                         it isn't kept: {error}",
                        self.path.display()
                    ),
                )
            })
    }

    /// Writes the ledger back as [`Self::keep`] does, though a person's
    /// stop of its quest is marked: for the share by name, which lifts
    /// the mark only once this is written ([`Ledgers::lift_stop`]), so
    /// a write that fails leaves the mark and the ledger it holds.
    ///
    /// # Errors
    ///
    /// When the ledger can't be written.
    pub(super) fn keep_anew(&self) -> io::Result<()> {
        write_whole(&self.path, Arc::new(self.ledger.clone()))
    }

    /// Keeps the ledger as [`Self::keep`] does, for a change made only
    /// of what a worker was sent or says it holds, which comes once a
    /// file a worker: it is kept as read at once, so this process
    /// reads it from then on, and its file is written soon and not
    /// now. On 7 December a node wrote one quest's ledger of 4.9 MB
    /// whole for each such change, 80 MB a second to a person's disk,
    /// forty rooms each asking for 900 files. It is written by the
    /// next keep of any kind, by whoever holds it once it has stood
    /// unwritten [`UNWRITTEN_FOR`] ([`write_held_back`]), by each
    /// link's look from then on ([`Ledgers::write_due`]), as a link
    /// ends ([`Ledgers::write_as_a_link_ends`]), and as a node stops
    /// ([`Ledgers::write_unwritten`]). A process that dies
    /// between loses what a worker says again only once its link is
    /// made again, and the hash of a copy sent it, without which a
    /// worker's late word of that copy reads as the worker's own
    /// writing. Another process sees it only once written, and where
    /// one writes the file first, each change held back is made
    /// again in the ledger as that process left it, by `again`, and
    /// written at once ([`write_held_back`]): so `again` makes the
    /// change in a ledger given it, and makes nothing more of one
    /// that holds it already. One with no file yet is written now,
    /// since nothing would say it is there, and so is one with
    /// [`HELD_BACK_MOST`] changes held back, so what is kept to make
    /// them again stays small. Where that write fails the change is
    /// held back all the same and the write tried again later, not
    /// at each change after, so a disk that takes no write fails no
    /// worker's word; a change after that one stands in the ledger
    /// kept and is kept to be made again no longer, so only a write
    /// another process makes before this one's loses it, which the
    /// log then says ([`laid_on`]).
    ///
    /// # Errors
    ///
    /// When whether a person stopped its quest can't be read, or the
    /// ledger's file can't be looked at and it can't be written.
    pub fn keep_soon(&self, again: impl Fn(&mut Ledger) + Send + Sync + 'static) -> io::Result<()> {
        if self.stopped()? {
            return Ok(());
        }
        let held_back = (unwritten().get(&self.path)).map(|(since, _, held)| (*since, held.len()));
        let Ok(metadata) = fs::metadata(&self.path) else {
            return self.keep_anew();
        };
        let due = held_back.is_some_and(|(since, held)| {
            since.elapsed() >= unwritten_for() || held == HELD_BACK_MOST
        });
        if due {
            let Err(error) = self.keep_anew() else {
                return Ok(());
            };
            said!(
                "{} isn't written yet, and is tried again: {error}",
                self.path.display()
            );
            tried_later(&self.path);
        }
        let ledger = Arc::new(self.ledger.clone());
        read_before().insert(
            self.path.clone(),
            (Stamp::of(&metadata), Arc::clone(&ledger)),
        );
        let mut held_back = unwritten();
        let (_, kept, changes) = held_back
            .entry(self.path.clone())
            .or_insert_with(|| (Instant::now(), Arc::clone(&ledger), Vec::new()));
        *kept = ledger;
        // One past the most is held only of a write that failed
        // at the most, and tells a change after it that the write
        // was tried: none past it is held.
        if changes.len() <= HELD_BACK_MOST {
            changes.push(Arc::new(again));
        }
        Ok(())
    }
}

/// Writes `ledger` to `path`, whose lock its caller holds, by rename
/// so no reader sees half of it, and keeps it as read, so the next
/// hold need not parse what was written. Nothing of it is held back
/// unwritten after ([`Held::keep_soon`]).
fn write_whole(path: &Path, ledger: Arc<Ledger>) -> io::Result<()> {
    #[cfg(test)]
    KEPT.with(|kept| kept.set(kept.get() + 1));
    let staged = path.with_extension("json.mycelium.tmp");
    let text = serde_json::to_vec(&*ledger).map_err(io::Error::other)?;
    fs::write(&staged, text)?;
    fs::rename(staged, path)?;
    unwritten().remove(path);
    // Read after the rename, which moves a file's change time, and
    // while the ledger is held, so no other writer comes between. The
    // ledger is written by then, so a stamp that can't be read only
    // leaves the next hold to parse it.
    match fs::metadata(path) {
        Ok(metadata) => read_before().insert(path.to_owned(), (Stamp::of(&metadata), ledger)),
        Err(_) => read_before().remove(path),
    };
    Ok(())
}

/// How many changes a ledger holds back to be made again
/// ([`Held::keep_soon`]) before the next is written with them all;
/// one more where that write fails, and none past it.
const HELD_BACK_MOST: usize = 1024;

/// How long a ledger changed only by what a worker was sent or says
/// it holds may stay unwritten ([`Held::keep_soon`]).
const UNWRITTEN_FOR: Duration = Duration::from_secs(2);

/// The ledgers this process changed and has yet to write
/// ([`Held::keep_soon`]), by path: since when, the ledger, which is
/// the one kept as read, and what makes again each change it holds
/// that its file doesn't, up to one past [`HELD_BACK_MOST`].
static UNWRITTEN: LazyLock<Mutex<Unwritten>> = LazyLock::new(Mutex::default);

/// Each ledger held back unwritten, by its path.
type Unwritten = HashMap<PathBuf, (Instant, Arc<Ledger>, Vec<Again>)>;

/// A change kept soon ([`Held::keep_soon`]): what makes it again in
/// a ledger given it.
type Again = Arc<dyn Fn(&mut Ledger) + Send + Sync>;

/// The ledgers held back unwritten, whatever a holder that panicked
/// left: each entry is put whole.
fn unwritten() -> std::sync::MutexGuard<'static, Unwritten> {
    UNWRITTEN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
thread_local! {
    /// How long a test has its own thread leave a ledger unwritten
    /// ([`unwritten_for_here`]).
    static UNWRITTEN_FOR_HERE: std::cell::Cell<Option<Duration>> =
        const { std::cell::Cell::new(None) };
}

/// Has the thread that calls it leave a ledger unwritten for `wait`
/// and no longer, so a test of that wait ends in a moment.
#[cfg(test)]
pub(crate) fn unwritten_for_here(wait: Duration) {
    UNWRITTEN_FOR_HERE.set(Some(wait));
}

/// How long this thread leaves a ledger unwritten: [`UNWRITTEN_FOR`].
#[cfg(not(test))]
const fn unwritten_for() -> Duration {
    UNWRITTEN_FOR
}

/// How long this thread leaves a ledger unwritten: [`UNWRITTEN_FOR`],
/// but what a test asked of its own thread.
#[cfg(test)]
fn unwritten_for() -> Duration {
    UNWRITTEN_FOR_HERE.get().unwrap_or(UNWRITTEN_FOR)
}

/// Writes the ledger at `path`, read as `ledger` by a caller that
/// holds its lock, where this process held it back unwritten
/// ([`Held::keep_soon`]) for as long as it may, or `whenever` it did.
/// One another process wrote meanwhile isn't the one held back:
/// each change held back is made again in it as that process left
/// it, it is written at once, and `ledger` is that from then on, so
/// its holder goes on with nothing lost. On 7 December 2026 such
/// changes were dropped, 54 times in a node's first six minutes on
/// the build that held them back, where share commands wrote
/// ledgers its rooms were taking from: what a room said it held
/// was lost until its link was made again. One taken away meanwhile
/// is let be, since writing it would share its quest again: what
/// was held back of it is let go, and said. One of a quest a person
/// stopped sharing since is left unwritten, as a keep of it is
/// ([`Held::keep`]). One that can't be written stays held back, to
/// be tried again once as long has passed again, another's with the
/// changes made again in it among them ([`laid_on`]).
fn write_held_back(path: &Path, ledger: &mut Arc<Ledger>, whenever: bool) -> io::Result<()> {
    let held_back = unwritten()
        .get(path)
        .map(|(since, kept, _)| (*since, Arc::clone(kept)));
    let Some((since, kept)) = held_back else {
        return Ok(());
    };
    let theirs = !Arc::ptr_eq(&kept, ledger);
    if theirs && !path.exists() {
        unwritten().remove(path);
        said!(
            "what a worker was sent and holds of {}, held back to be written once, is let \
             go: its ledger was taken away meanwhile",
            path.display()
        );
        return Ok(());
    }
    if !theirs && !whenever && since.elapsed() < unwritten_for() {
        return Ok(());
    }
    if !ledger.above && marked(&path.with_extension("unshared")) {
        unwritten().remove(path);
        return Ok(());
    }
    if theirs {
        *ledger = laid_on(path, ledger);
    }
    write_whole(path, Arc::clone(ledger)).inspect_err(|_| tried_later(path))
}

/// The ledger at `path` as another process left it, `theirs`, with
/// each change this process holds back of it made again in it. It
/// is kept as the one held back and as the one read, under the
/// file's stamp as it stands, as a change kept soon is
/// ([`Held::keep_soon`]): so where the write that follows fails,
/// the next hold reads this one and not the other's anew, and the
/// write is tried again later as any held back is. Read as the
/// other's still, it was tried whole at every hold.
fn laid_on(path: &Path, theirs: &Ledger) -> Arc<Ledger> {
    let changes = unwritten().get(path).map(|(_, _, changes)| changes.clone());
    let changes = changes.unwrap_or_default();
    if changes.len() > HELD_BACK_MOST {
        said!(
            "any of what a worker was sent and holds of {} that was held back past the \
             {HELD_BACK_MOST} kept to be made again, while its write failed, is lost to \
             another process's write: a worker says what it holds again once its link is \
             made again",
            path.display()
        );
    }
    let mut laid = copy_of(theirs);
    for change in &changes {
        change(&mut laid);
    }
    let laid = Arc::new(laid);
    if let Some((_, kept, _)) = unwritten().get_mut(path) {
        *kept = Arc::clone(&laid);
    }
    if let Ok(metadata) = fs::metadata(path) {
        read_before().insert(path.to_owned(), (Stamp::of(&metadata), Arc::clone(&laid)));
    }
    laid
}

/// Counts how long the ledger at `path` may stay unwritten from now,
/// as after a write of it that failed, so it is tried again no
/// sooner than a change kept now would be written, and by no look
/// before then.
fn tried_later(path: &Path) {
    if let Some((since, _, _)) = unwritten().get_mut(path) {
        *since = Instant::now();
    }
}

#[cfg(test)]
thread_local! {
    /// How many ledgers this thread has kept, so a test can count writes.
    static KEPT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many ledgers this thread has kept.
#[cfg(test)]
#[must_use]
pub fn kept_here() -> usize {
    KEPT.with(std::cell::Cell::get)
}

#[cfg(test)]
thread_local! {
    /// How many ledgers this thread has copied whole from the one kept
    /// as read, so a test can tell a ledger shared from one copied.
    static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many ledgers this thread has copied whole from the one kept as
/// read.
#[cfg(test)]
#[must_use]
pub fn copied_here() -> usize {
    COPIED.with(std::cell::Cell::get)
}

/// A copy of `ledger`, the one kept as read, whole.
fn copy_of(ledger: &Ledger) -> Ledger {
    #[cfg(test)]
    COPIED.with(|copied| copied.set(copied.get() + 1));
    ledger.clone()
}

/// The ledgers this process last read or wrote, by path, each with the
/// stamp of the file it came from, or of the file it stands unwritten
/// beside ([`Held::keep_soon`]). Each link looks at every shared quest
/// once a second, and parsing all of them each time read 28.7 MB of JSON a
/// second per link on a machine sharing 71 quests, with nothing changed.
/// Each is shared, so the lock is held only to find it, and copied
/// outside it, where looks on several links don't wait on each other.
static READ_BEFORE: LazyLock<Mutex<ReadBefore>> = LazyLock::new(Mutex::default);

/// Each ledger read before, by its path, with the stamp of its file.
type ReadBefore = HashMap<PathBuf, (Stamp, Arc<Ledger>)>;

/// The ledgers read before, whatever a holder that panicked left: each
/// entry is written whole, so none is ever half changed.
fn read_before() -> std::sync::MutexGuard<'static, ReadBefore> {
    READ_BEFORE.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
thread_local! {
    /// How many ledgers this thread has parsed, so a test can tell one
    /// read anew from one served as read before.
    static PARSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The ledger at `path`, parsed only when its file isn't the one read
/// before, or `None` where there is none. The stamp is read from the file
/// opened, so what it stands for is what is read. It is the copy kept as
/// read, shared rather than copied: on 26 November copying and dropping
/// whole ledgers, of up to 7.3 MB, took a third of a node's time, as each
/// link's look took every shared quest's once a second. It answers
/// to read again where the ledger was written under the read of it
/// and of the file it names ([`apart::joined`]).
fn read_once(path: &Path) -> io::Result<ControlFlow<Option<Arc<Ledger>>>> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            read_before().remove(path);
            return Ok(ControlFlow::Break(None));
        }
        Err(error) => return Err(error),
    };
    let stamp = Stamp::of(&file.metadata()?);
    let before = read_before()
        .get(path)
        .filter(|(before, _)| *before == stamp)
        .map(|(_, ledger)| Arc::clone(ledger));
    if before.is_some() {
        return Ok(ControlFlow::Break(before));
    }
    let ledger = parsed(&mut file)?;
    Ok(match apart::joined(path, &file, &stamp, ledger)? {
        Some(ledger) => ControlFlow::Break(Some(read_as(path, stamp, ledger))),
        None => ControlFlow::Continue(()),
    })
}

/// The ledger at `path` as [`read_once`] reads it, read again while
/// it is written under its read ([`apart::read_standing`]).
fn read_ledger(path: &Path) -> io::Result<Option<Arc<Ledger>>> {
    apart::read_standing(path, || read_once(path))
}

/// The ledger `file` holds, read whole.
fn parsed(file: &mut fs::File) -> io::Result<Ledger> {
    let mut text = Vec::new();
    file.read_to_end(&mut text)?;
    let ledger: Ledger = serde_json::from_slice(&text)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    #[cfg(test)]
    PARSED.with(|parsed| parsed.set(parsed.get() + 1));
    #[cfg(test)]
    tests::kept_apart::as_parsed();
    Ok(ledger)
}

/// Keeps `ledger`, parsed from the file at `path` as it stood at
/// `stamp`, as read, and returns the ledger to read the file as.
fn read_as(path: &Path, stamp: Stamp, ledger: Ledger) -> Arc<Ledger> {
    // One kept under this file's stamp while it was parsed here is
    // as new as the file or newer, as one kept soon is: this read
    // holds no lock, so its parse never stands over that.
    let mut read = read_before();
    if let Some((_, kept)) = read.get(path).filter(|(before, _)| *before == stamp) {
        return Arc::clone(kept);
    }
    let ledger = Arc::new(ledger);
    // A file written since this read opened it is older than what
    // is kept as read by now, a change kept soon among it: its
    // parse is handed back and kept as read by none. A reader that
    // holds the ledger's lock finds the file as it opened it.
    if fs::metadata(path).is_ok_and(|now| Stamp::of(&now) == stamp) {
        read.insert(path.to_owned(), (stamp, Arc::clone(&ledger)));
    }
    ledger
}

impl Ledgers {
    /// The ledgers in mycelium's folder `state`.
    #[must_use]
    pub fn in_state(state: &Path) -> Self {
        Self {
            folder: state.join("shared"),
        }
    }

    /// Every quest this machine shares.
    pub fn quests(&self) -> io::Result<Vec<String>> {
        let entries = match fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        let mut quests = Vec::new();
        for entry in entries {
            let name = entry?.file_name();
            if let Some(quest) = name.to_str().and_then(|name| name.strip_suffix(".json"))
                && is_quest(quest)
            {
                quests.push(quest.to_owned());
            }
        }
        quests.sort();
        Ok(quests)
    }

    /// What this machine knows of `quest` as last kept, read without
    /// holding it, since [`Held::keep`] writes it whole by rename, and
    /// shared with the copy kept as read rather than copied, as a look's
    /// is ([`Self::look`]): a reader changes nothing.
    ///
    /// # Errors
    ///
    /// When `quest` isn't a quest's id, or its ledger isn't there or
    /// can't be read.
    pub fn read(&self, quest: &str) -> io::Result<Arc<Ledger>> {
        if !is_quest(quest) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{quest:?} is not a quest's id"),
            ));
        }
        let path = self.folder.join(format!("{quest}.json"));
        read_ledger(&path)?.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("{} isn't there", path.display()),
            )
        })
    }

    /// What this machine knows of `quest` as last kept, an empty ledger
    /// where it has none, read as [`Self::read`] reads it and shared with
    /// the copy kept as read rather than copied, for a reader that
    /// changes nothing. What it holds may be changed by a holder the
    /// moment after, so a reader that would change the ledger holds it
    /// and reads it again.
    ///
    /// # Errors
    ///
    /// When `quest` isn't a quest's id, or its ledger can't be read.
    pub fn look(&self, quest: &str) -> io::Result<Arc<Ledger>> {
        if !is_quest(quest) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{quest:?} is not a quest's id"),
            ));
        }
        let path = self.folder.join(format!("{quest}.json"));
        Ok(read_ledger(&path)?.unwrap_or_default())
    }

    /// Lets go of `machines`, which the realm has let go of for good, in
    /// each ledger naming one, as [`Ledger::let_go`] does, answering the
    /// quests whose ledgers named one, and each quest whose ledger
    /// couldn't be read or kept, with why. A ledger naming none is only
    /// looked at, never held, so a round that finds nothing writes
    /// nothing, and one that fails leaves the rest to be let go.
    ///
    /// # Errors
    ///
    /// When the quests shared can't be listed.
    pub fn let_go(&self, machines: &BTreeSet<String>) -> io::Result<LetGo> {
        let mut let_go = LetGo::default();
        for quest in self.quests()? {
            match self.let_go_of(&quest, machines) {
                Ok(true) => let_go.quests.push(quest),
                Ok(false) => {}
                Err(error) => let_go.failed.push((quest, error)),
            }
        }
        Ok(let_go)
    }

    /// Lets go of `machines` in `quest`'s ledger as [`Self::let_go`]
    /// does, answering whether it named one.
    fn let_go_of(&self, quest: &str, machines: &BTreeSet<String>) -> io::Result<bool> {
        if !self.look(quest)?.names_one_of(machines) {
            return Ok(false);
        }
        // Held anew, so nothing kept since the look is lost; one stopped
        // meanwhile holds an empty ledger, naming none, and is never kept
        // again.
        let mut held = self.hold(quest)?;
        if !held.ledger.let_go(machines) {
            return Ok(false);
        }
        held.keep()?;
        Ok(true)
    }

    /// Whether this machine shares `quest`.
    #[must_use]
    pub fn shares(&self, quest: &str) -> bool {
        self.folder.join(format!("{quest}.json")).exists()
    }

    /// Whether this machine shares `quest`, as [`Self::shares`] says,
    /// for one that must not take a ledger it can't look at for one
    /// that isn't there, as listing them doesn't ([`Self::quests`]).
    /// A ledger's name that is a link to nothing is listed, and is
    /// not shared by this.
    ///
    /// # Errors
    ///
    /// When the disk can't say whether the ledger is there.
    pub fn shares_surely(&self, quest: &str) -> io::Result<bool> {
        self.folder.join(format!("{quest}.json")).try_exists()
    }

    /// Stops sharing `quest` as a person asks, as [`Self::end`] stops
    /// it, and marks it stopped so ([`Self::unshared`]), so another
    /// machine still sharing it doesn't share it here again until it is
    /// shared here by name ([`Self::lift_stop`]). The mark is written
    /// under the ledger's hold and before the ledger goes, so whoever
    /// holds the ledger next finds it, and it holds the ledger as it
    /// stood, which a share by name starts from again
    /// ([`Ledger::resume`]).
    ///
    /// # Errors
    ///
    /// As [`Self::end`], or when the mark can't be written: the quest is
    /// shared no longer all the same, and the error says it may be
    /// shared here again by another machine.
    pub fn stop(&self, quest: &str) -> io::Result<()> {
        let held = self.hold(quest)?;
        let marked = self.mark_stopped(quest, &held);
        self.end_held(quest, &held)?;
        marked.map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "{quest} is shared from here no longer, but that a person stopped it \
                     couldn't be marked, so a machine still sharing it may share it here \
                     again: {error}"
                ),
            )
        })
    }

    /// Ends the share of `quest` that a person's stop of it left a
    /// ledger of, one that is no quest above's: as a stop cut short
    /// between its mark and the ledger's going leaves, or a build before
    /// the mark run over one. Judged holding the ledger, as a share by
    /// name lifts the mark, so one shared again meanwhile is let be.
    /// Says whether it ended one.
    ///
    /// # Errors
    ///
    /// As [`Self::end`].
    pub fn end_stopped(&self, quest: &str) -> io::Result<bool> {
        // Only a mark that is there for sure ends a share: one that
        // can't be told keeps a quest from being taken up, never has a
        // ledger taken away on a guess.
        let marked = || matches!(self.unshared_mark(quest).try_exists(), Ok(true));
        if !is_quest(quest) || !marked() {
            return Ok(false);
        }
        let held = self.hold(quest)?;
        if held.ledger.above || !held.path.exists() || !marked() {
            return Ok(false);
        }
        // The ledger left is the newest there is of the quest, so the
        // mark holds it from here; one that can't be written leaves the
        // mark as it was, the quest stopped all the same.
        if let Err(error) = self.mark_stopped(quest, &held) {
            said!("what {quest}'s ledger held as its share ended isn't kept: {error}");
        }
        self.end_held(quest, &held)?;
        Ok(true)
    }

    /// Writes the mark of a person's stop of `quest`, holding its
    /// ledger, `held`, as it stands, written aside and renamed so none
    /// reads half of it: an empty one where the quest has no ledger. One
    /// marked already and shared no longer, or only as a quest above
    /// another's, keeps the mark it has, which holds what its files
    /// stood at as the person stopped it.
    fn mark_stopped(&self, quest: &str, held: &Held) -> io::Result<()> {
        let mark = self.unshared_mark(quest);
        let shared = held.path.exists();
        if marked(&mark) && (held.ledger.above || !shared) {
            return Ok(());
        }
        let kept = if shared {
            serde_json::to_vec(&held.ledger).map_err(io::Error::other)?
        } else {
            Vec::new()
        };
        let staged = mark.with_extension("unshared.mycelium.tmp");
        fs::write(&staged, kept)?;
        fs::rename(staged, mark)
    }

    /// Whether a person stopped sharing `quest` here ([`Self::stop`])
    /// and it hasn't been shared here by name since.
    #[must_use]
    pub fn unshared(&self, quest: &str) -> bool {
        is_quest(quest) && marked(&self.unshared_mark(quest))
    }

    /// The ledger the mark a person's stop of `quest` left holds
    /// ([`Self::stop`]), if it holds one a ledger can be read from: what
    /// a share by name starts from again. The mark stays until that
    /// share's ledger is kept ([`Held::keep_anew`], [`Self::lift_stop`]).
    ///
    /// # Errors
    ///
    /// When the mark is there and can't be read for now, as a fault of
    /// the disk leaves it: it stays, so the ledger it holds isn't lost
    /// to a fault that passes, and the error names it.
    pub fn kept_by_stop(&self, quest: &str) -> io::Result<Option<Ledger>> {
        if !is_quest(quest) {
            return Ok(None);
        }
        let mark = self.unshared_mark(quest);
        // An empty mark held no ledger. One that holds something no
        // ledger can be read from is said, since the share then starts
        // every file at nothing.
        let unread = |why: &dyn std::fmt::Display| {
            said!(
                "what {quest}'s ledger held as a person stopped sharing it can't be read \
                 ({why}), so its share starts again from nothing: a file changed here \
                 since may be written over by another machine's copy of what it was"
            );
        };
        let kept = match fs::read(&mark) {
            Ok(text) if text.is_empty() => None,
            Ok(text) => serde_json::from_slice(&text)
                .map(|kept| apart::of_mark(quest, kept))
                .map_err(|error| unread(&error))
                .ok(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!(
                        "{quest} isn't shared: the mark of a person's stop of it, {}, \
                         can't be read for now, so it stays, and the share starts from \
                         it once it can be: {error}",
                        mark.display()
                    ),
                ));
            }
        };
        Ok(kept)
    }

    /// Lifts the mark a person's stop of `quest` left ([`Self::stop`]),
    /// as it is shared here by name again: after the ledger started
    /// from it is kept, so the mark is never gone with no ledger
    /// written.
    ///
    /// # Errors
    ///
    /// When the mark can't be taken away: the quest stays stopped here,
    /// a ledger written of it ended at a link's next look
    /// ([`Self::end_stopped`]), and the error names the mark.
    pub fn lift_stop(&self, quest: &str) -> io::Result<()> {
        if !is_quest(quest) {
            return Ok(());
        }
        let mark = self.unshared_mark(quest);
        match fs::remove_file(&mark) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(io::Error::new(
                error.kind(),
                format!(
                    "the mark of a person's stop of {quest}, {}, can't be taken away, \
                     so the quest stays stopped here, and a ledger written of it is \
                     ended at a link's next look: {error}",
                    mark.display()
                ),
            )),
            _ => Ok(()),
        }
    }

    /// The file marking `quest` as one a person stopped sharing here,
    /// beside where its ledger was.
    fn unshared_mark(&self, quest: &str) -> PathBuf {
        self.folder.join(format!("{quest}.unshared"))
    }

    /// Stops sharing `quest` as this machine decides to, ended or spent,
    /// leaving its files as they are and no mark of a person's stop, so
    /// it is shared here again where another machine shares it anew. It
    /// keeps what its README stood at ([`Self::stopped_at`]) beside where
    /// its ledger was, a line a quest once shared. What can't be kept is
    /// said, and the quest stops being shared all the same, with nothing
    /// kept of an earlier stop either, which would read as this one's.
    /// One shared no longer, as a quest two links each stop is, keeps
    /// what it kept.
    pub fn end(&self, quest: &str) -> io::Result<()> {
        let held = self.hold(quest)?;
        self.end_held(quest, &held)
    }

    /// Stops sharing `quest`, whose ledger is `held`, as [`Self::end`]
    /// says.
    fn end_held(&self, quest: &str, held: &Held) -> io::Result<()> {
        if held.path.exists()
            && let Err(error) = self.keep_stopped(quest, &held.ledger)
        {
            said!(
                "what {quest}'s README stood at as it stopped being shared isn't kept, so an \
                 older copy of it may bring it back: {error}"
            );
            let _ = fs::remove_file(self.folder.join(format!("{quest}.stopped")));
        }
        // Kept from here on only while it is shared, so a node up for
        // weeks holds no ledger of every quest it ever shared; and
        // nothing held back of it is written after.
        read_before().remove(&held.path);
        unwritten().remove(&held.path);
        match fs::remove_file(&held.path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => {
                apart::taken_away(&held.path);
                Ok(())
            }
        }
    }

    /// Keeps what `ledger` holds of `quest`'s README as sharing stops
    /// ([`Stopped`]), written aside and renamed so none reads half of it.
    /// A quest with no README keeps nothing, and nothing kept before.
    /// One whose README is as an earlier stop kept it, as a quest shared
    /// again and stopped unchanged is, keeps who held it then as well.
    fn keep_stopped(&self, quest: &str, ledger: &Ledger) -> io::Result<()> {
        let stopped = self.folder.join(format!("{quest}.stopped"));
        let readme = ledger.files.get(README);
        let Some(readme) = readme.filter(|readme| readme.hash.is_some()) else {
            return match fs::remove_file(stopped) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        };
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

    /// Holds `quest`'s ledger for changing, a new one if it has none,
    /// waiting for anyone else on this machine holding it.
    pub fn hold(&self, quest: &str) -> io::Result<Held> {
        Ok(self.hold_to_look(quest)?.to_change())
    }

    /// Holds `quest`'s ledger as [`Self::hold`] does, and as it was
    /// read, with no copy made of it: for a holder that most often
    /// finds nothing to change, which copies it only once it does
    /// ([`Looked::to_change`]).
    ///
    /// # Errors
    ///
    /// When `quest` isn't a quest's id, or its ledger can't be held or
    /// read.
    pub fn hold_to_look(&self, quest: &str) -> io::Result<Looked> {
        if !is_quest(quest) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{quest:?} is not a quest's id"),
            ));
        }
        fs::create_dir_all(&self.folder)?;
        // Opened only to read, and made only when it isn't there: a lock
        // holds nothing, and opening it to write on each hold, as each
        // link's look does once a second for every shared quest, wrote the
        // folder 44 times a second with nothing changed.
        let at = self.folder.join(format!("{quest}.lock"));
        let lock = match fs::File::open(&at) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => fs::File::create(&at)?,
            opened => opened?,
        };
        rustix::fs::flock(&lock, FlockOperation::LockExclusive)?;
        let path = self.folder.join(format!("{quest}.json"));
        let mut ledger = read_ledger(&path)?.unwrap_or_default();
        // What this process held back of it long enough is written by
        // whoever holds it next, and at once where another process
        // wrote the file meanwhile. A write that fails fails no hold:
        // the ledger is read as it was kept, and written when it can
        // be.
        if let Err(error) = write_held_back(&path, &mut ledger, false) {
            said!(
                "{} isn't written yet, and is tried again: {error}",
                path.display()
            );
        }
        Ok(Looked { ledger, path, lock })
    }

    /// Writes each of these ledgers this process holds back unwritten
    /// ([`Held::keep_soon`]), however lately it was changed, as a node
    /// does when it stops. One that can't be written is said and left.
    pub fn write_unwritten(&self) {
        self.write_held(true, true);
    }

    /// Writes each of these ledgers this process holds back unwritten
    /// ([`Held::keep_soon`]), however lately it was changed, as a
    /// link does as it ends: no look of its own comes after, and a
    /// link that is a process of its own takes what it held back
    /// with it. One another holds is left to a later look or to the
    /// node's stop, which the log says. Each is written whole, so it
    /// is for a thread that may block.
    pub fn write_as_a_link_ends(&self) {
        self.write_held(true, false);
    }

    /// Writes each of these ledgers this process has held back
    /// unwritten as long as it may ([`Held::keep_soon`]), as each
    /// link's look does: a look holds no ledger where nothing
    /// changed, so without it the last of what a worker holds would
    /// stay in this process's memory, where no other process reads.
    /// One that can't be written is said, and tried again later. One
    /// another holds is left to the next look: a look waits on no
    /// ledger's lock, so a long hold of one quest stalls no link that
    /// shares nothing of it.
    pub fn write_due(&self) {
        self.write_held(false, false);
    }

    /// Writes each of these ledgers this process holds back
    /// unwritten that is due ([`write_held_back`]), or each
    /// `whenever` it was held back, holding it as any holder does:
    /// it `waits` for one another holds, or leaves that one be.
    fn write_held(&self, whenever: bool, waits: bool) {
        let due = |since: &Instant| whenever || since.elapsed() >= unwritten_for();
        let held_back: Vec<PathBuf> = (unwritten().iter())
            .filter(|(path, (since, _, _))| path.starts_with(&self.folder) && due(since))
            .map(|(path, _)| path.clone())
            .collect();
        let (lock, left) = if waits {
            (FlockOperation::LockExclusive, "is left unwritten")
        } else {
            let left = "isn't written yet, and is tried again";
            (FlockOperation::NonBlockingLockExclusive, left)
        };
        for path in held_back {
            let written = || -> io::Result<()> {
                let file = fs::File::open(path.with_extension("lock"))?;
                let held = rustix::fs::flock(&file, lock);
                // Whoever holds it wrote it if it was due as they
                // took it, and a later look writes it otherwise. A
                // link's end has no later look of its own, so it
                // says what it leaves.
                if held == Err(rustix::io::Errno::WOULDBLOCK) {
                    if whenever {
                        said!(
                            "{} is held by another as a link ends, so what is held back \
                             of it is written by a later look or as the node stops",
                            path.display()
                        );
                    }
                    return Ok(());
                }
                held?;
                let mut ledger = read_ledger(&path)?.unwrap_or_default();
                write_held_back(&path, &mut ledger, whenever)
            };
            if let Err(error) = written() {
                tried_later(&path);
                said!("{} {left}: {error}", path.display());
            }
        }
    }

    /// Holds `quest`'s ledger as [`Self::hold`] does where this machine
    /// shares it, and nothing where it doesn't. Whatever a holder keeps
    /// is a quest shared, so one that only goes on with a share, as the
    /// taking of a file does, holds it so: a quest another link stopped
    /// the moment before is then let be, where a ledger held anew and
    /// kept would share it again with nothing of what the stop took.
    /// Asked with the ledger held, so no stop comes between.
    ///
    /// # Errors
    ///
    /// When the ledger can't be held, or whether it is there can't be
    /// told, which is never read as a quest shared no longer.
    pub fn hold_shared(&self, quest: &str) -> io::Result<Option<Held>> {
        Ok(self.hold_shared_to_look(quest)?.map(Looked::to_change))
    }

    /// Holds `quest`'s ledger as [`Self::hold_shared`] does, and as it
    /// was read, with no copy made of it ([`Self::hold_to_look`]).
    ///
    /// # Errors
    ///
    /// As [`Self::hold_shared`].
    pub fn hold_shared_to_look(&self, quest: &str) -> io::Result<Option<Looked>> {
        let held = self.hold_to_look(quest)?;
        Ok(held.path.try_exists()?.then_some(held))
    }
}

/// Whether the mark of a person's stop at `mark` is there. One that
/// can't be told counts as there, so a quest a person stopped is never
/// shared again for a fault in reading its mark.
fn marked(mark: &Path) -> bool {
    !matches!(mark.try_exists(), Ok(false))
}

/// Whether `id` is a quest's: `QEST-`, a date and six letters or digits.
#[must_use]
pub fn is_quest(id: &str) -> bool {
    let parts: Vec<&str> = id.split('-').collect();
    matches!(
        parts.as_slice(),
        ["QEST", date, short]
            if date.len() == 8
                && date.bytes().all(|byte| byte.is_ascii_digit())
                && short.len() == 6
                && short.bytes().all(|byte| byte.is_ascii_digit() || byte.is_ascii_uppercase())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) mod kept_apart;

    fn quest(dir: &Path) -> Quest {
        Quest::new(dir.join("record"), dir.join("home"))
    }

    fn write(quest: &Quest, path: &str, text: &str) {
        let path = quest.record.join(path);
        fs::create_dir_all(path.parent().expect("a file has a folder")).expect("its folder made");
        fs::write(path, text).expect("the file written");
    }

    // 6 Dec: a room's node, which reads its seats' quests as another
    // user, met one file a seat had made for itself alone, and each look
    // failed whole for as long as it stood, so no quest of the room's
    // reached home. A scan that stopped at such a path would, had it gone
    // on, also have taken every file under a folder it couldn't list as
    // deleted, and said so to every machine.
    #[test]
    fn a_scan_passes_over_what_it_may_not_read_and_takes_none_of_it_as_gone() {
        use super::super::tree::shut::Shut;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = quest(dir.path());
        let mut ledger = Ledger::default();
        for path in [
            "README.md",
            "attachments/open/a.md",
            "attachments/shut/b.md",
            "attachments/c.md",
            "plans/PLAN-20261026-IZH11J.md",
            "own/notes.txt",
        ] {
            write(&quest, path, "one");
        }
        ledger.scan(&quest, "skiff").expect("scanned");
        let held = ledger.files.clone();
        // A seat changes a file and makes a new one, both for itself
        // alone, and keeps a folder to itself; the README changes too.
        write(&quest, "attachments/c.md", "two, and longer");
        write(&quest, "attachments/new.md", "new");
        write(&quest, "README.md", "two, and longer");
        let at = |path: &str| quest.record.join(path);
        let paths = [
            at("attachments/shut"),
            at("attachments/c.md"),
            at("attachments/new.md"),
            at("plans"),
            at("own"),
        ];
        let Some(shut) = paths
            .iter()
            .map(|path| Shut::at(path))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let sorted = |mut keys: Vec<String>| {
            keys.sort();
            keys
        };
        let scan = ledger
            .scan_past(&quest, "skiff")
            .expect("a scan passes over what it may not read");
        assert_eq!(
            scan.changed,
            ["record/README.md"],
            "what it may read is still seen to change, and nothing else is"
        );
        assert_eq!(
            sorted(scan.unread),
            [
                "record/attachments/c.md",
                "record/attachments/new.md",
                "record/attachments/shut",
                "record/plans"
            ],
            "each path passed over is told, a folder as itself and not as its files, and \
             none where nothing in it would cross, as in a folder of the quest's own"
        );
        assert_eq!(
            ledger.files["record/plans/PLAN-20261026-IZH11J.md"],
            held["record/plans/PLAN-20261026-IZH11J.md"],
            "a document under a folder it may not list stands too"
        );
        // By hand: with the files under a folder it couldn't list taken
        // as any not met are, this one is entered as deleted.
        assert_eq!(
            ledger.files["record/attachments/shut/b.md"], held["record/attachments/shut/b.md"],
            "a file under a folder it may not list is never taken as gone"
        );
        assert_eq!(
            ledger.files["record/attachments/c.md"], held["record/attachments/c.md"],
            "what was last held of a file it can't read stands"
        );
        // By hand: entered before it is read, as it was, a file never
        // held is left in the ledger with no hash, which reads as deleted.
        assert!(
            !ledger.files.contains_key("record/attachments/new.md"),
            "a file never held is nothing to the ledger until it can be read"
        );

        // Given their bits again, each is read as any file is.
        drop(shut);
        let scan = ledger.scan(&quest, "skiff").expect("scanned");
        assert_eq!(
            sorted(scan.changed),
            ["record/attachments/c.md", "record/attachments/new.md"],
            "the changed file and the new one are seen once they can be read"
        );
        assert!(scan.unread.is_empty(), "and nothing is passed over");
        // By hand: with every file once under such a folder kept from
        // being taken as gone for good, this deletion is never seen.
        fs::remove_file(at("attachments/shut/b.md")).expect("removed");
        assert_eq!(
            ledger.scan(&quest, "skiff").expect("scanned").changed,
            ["record/attachments/shut/b.md"],
            "a file gone from a folder it may list again is taken as gone"
        );

        // The record's own folder kept from it: the whole of it is one
        // path passed over, and none of its files is gone.
        let before = ledger.files.clone();
        let Some(shut) = Shut::at(&quest.record) else {
            return;
        };
        let scan = ledger.scan_past(&quest, "skiff").expect("scanned");
        assert_eq!(scan.unread, ["record/"], "the record is told as itself");
        assert!(scan.changed.is_empty(), "nothing is seen to change");
        assert_eq!(ledger.files, before, "and every file stands as held");
        drop(shut);
    }

    // A share stopped and shared again by name takes up what the
    // ledger held, so a file written anew meanwhile is newer than the
    // copies other machines kept: and so of a file whose named folder
    // was taken away whole before the stop.
    #[test]
    fn a_file_of_a_folder_taken_away_written_anew_while_unshared_is_newer() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let folders = BTreeSet::from(["notes".to_owned()]);
        let quest = quest(dir.path()).sharing(scratch.clone(), folders);
        write(&quest, "README.md", "one");
        let plan = scratch.join("notes/plan.md");
        let key = "scratch/notes/plan.md";
        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(&plan, "one").expect("written");
        let mut ledger = Ledger::default();
        ledger.scan(&quest, "skiff").expect("scanned");
        fs::write(&plan, "two, and longer").expect("written");
        ledger.scan(&quest, "skiff").expect("scanned");
        let held = ledger.files.get(key).expect("held").state();
        fs::remove_dir_all(scratch.join("notes")).expect("taken away");
        ledger.scan_past(&quest, "skiff").expect("scanned");

        // Stopped, written anew, and shared again by name.
        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(&plan, "three, written while unshared").expect("written");
        let mut again = Ledger::default();
        again.resume(ledger, |_| true);
        again.scan(&quest, "skiff").expect("scanned");
        let now = again.files.get(key).expect("held").state();
        assert!(
            now.version.holds(&held.version) && now.version != held.version,
            "what is written anew is newer than what was held: {now:?} over {held:?}"
        );
    }

    // A named folder in a scratch this machine may not search is
    // passed over, and each file of it stays entered as it was.
    #[test]
    fn a_scan_keeps_each_file_of_a_named_folder_it_cant_tell_is_there() {
        use super::super::tree::shut::Shut;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let folders = BTreeSet::from(["notes".to_owned()]);
        let quest = quest(dir.path()).sharing(scratch.clone(), folders);
        write(&quest, "README.md", "one");
        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(scratch.join("notes/plan.md"), "one").expect("written");
        let mut ledger = Ledger::default();
        ledger.scan(&quest, "skiff").expect("scanned");
        let states = |ledger: &Ledger| -> Vec<(String, State)> {
            let held = ledger.files.iter();
            held.map(|(key, entry)| (key.clone(), entry.state()))
                .collect()
        };
        let held = states(&ledger);
        let Some(_shut) = Shut::at(&scratch) else {
            return;
        };
        let scan = ledger.scan_past(&quest, "skiff").expect("scanned");
        assert_eq!(scan.changed, [""; 0], "nothing is said changed or gone");
        assert_eq!(
            states(&ledger),
            held,
            "and each file stays entered as it was"
        );
    }

    // A named folder taken away whole took nothing from the ledger:
    // each file of it stayed entered as held, and was found gone, and
    // so said deleted to every machine, once the folder was there
    // again.
    #[test]
    fn a_scan_holds_no_file_of_a_named_folder_taken_away_whole() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let folders = BTreeSet::from(["notes".to_owned(), "logs".to_owned()]);
        let quest = quest(dir.path()).sharing(scratch.clone(), folders);
        write(&quest, "README.md", "one");
        for path in [
            "notes/plan.md",
            "notes/old.md",
            "notes/kept.md",
            "logs/run.txt",
        ] {
            let path = scratch.join(path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::write(path, "one").expect("written");
        }
        let mut ledger = Ledger::default();
        ledger.scan(&quest, "skiff").expect("scanned");
        // One goes while its folder is there, and is held deleted.
        fs::remove_file(scratch.join("notes/old.md")).expect("removed");
        ledger.scan(&quest, "skiff").expect("scanned");
        let state = |ledger: &Ledger, key: &str| ledger.files.get(key).map(Entry::state);
        let hash = |ledger: &Ledger, key: &str| state(ledger, key).map(|state| state.hash);
        assert_eq!(
            hash(&ledger, "scratch/notes/old.md"),
            Some(None),
            "held deleted"
        );
        let plan = state(&ledger, "scratch/notes/plan.md").expect("held");

        fs::remove_dir_all(scratch.join("notes")).expect("taken away");
        let scan = ledger.scan_past(&quest, "skiff").expect("scanned");
        assert_eq!(
            hash(&ledger, "scratch/notes/plan.md"),
            None,
            "a file of the folder taken away is held here no longer"
        );
        assert_eq!(scan.changed, [""; 0], "and none is said changed or gone");
        assert!(scan.is_new, "which the ledger is kept for");
        assert_eq!(
            hash(&ledger, "scratch/notes/old.md"),
            Some(None),
            "a deletion entered while the folder was there stays"
        );
        assert!(
            hash(&ledger, "scratch/logs/run.txt").flatten().is_some(),
            "and a folder that is there keeps its files"
        );

        // The folder is there again, holding one of its files as it
        // was, one written anew, and another it never held.
        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(scratch.join("notes/plan.md"), "one").expect("written");
        fs::write(scratch.join("notes/kept.md"), "two").expect("written");
        fs::write(scratch.join("notes/new.md"), "one").expect("written");
        let mut scan = ledger.scan_past(&quest, "skiff").expect("scanned");
        scan.changed.sort();
        assert_eq!(
            scan.changed,
            ["scratch/notes/kept.md", "scratch/notes/new.md"],
            "what was written is said, and none of what the folder held is found gone"
        );
        assert_eq!(
            state(&ledger, "scratch/notes/plan.md"),
            Some(plan),
            "the file there as it was is held as it was"
        );
        let kept = state(&ledger, "scratch/notes/kept.md").expect("held");
        assert_eq!(
            kept.version,
            Version::default().changed_on("skiff").changed_on("skiff"),
            "and the one written anew is newer than what it was held at"
        );
    }

    // A file there again as it was, alone, is held again in the
    // ledger as it is kept: left unkept, its deletion after would be
    // missed, and the file come back from a machine that holds it.
    #[test]
    fn a_file_there_again_as_it_was_is_held_again_and_its_deletion_said() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let folders = BTreeSet::from(["notes".to_owned()]);
        let quest = quest(dir.path()).sharing(scratch.clone(), folders);
        // Each written an hour on by its own clock, so its size and
        // time never stand, whenever a scan comes: only its being
        // taken up again makes the scan that finds it new.
        let tick = SystemTime::now() + Duration::from_secs(3600);
        let aged = |path: &Path| {
            fs::File::options()
                .write(true)
                .open(path)
                .and_then(|file| file.set_modified(tick))
                .expect("its time set");
        };
        write(&quest, "README.md", "one");
        aged(&quest.record.join("README.md"));
        let plan = scratch.join("notes/plan.md");
        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(&plan, "one").expect("written");
        aged(&plan);
        let mut ledger = Ledger::default();
        ledger.scan(&quest, "skiff").expect("scanned");
        fs::remove_dir_all(scratch.join("notes")).expect("taken away");
        ledger.scan_past(&quest, "skiff").expect("scanned");

        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(&plan, "one").expect("written");
        aged(&plan);
        let scan = ledger.scan_past(&quest, "skiff").expect("scanned");
        assert_eq!(scan.changed, [""; 0], "as it was, it is no change to say");
        assert!(scan.is_new, "and the ledger that holds it again is kept");
        fs::remove_file(scratch.join("notes/plan.md")).expect("removed");
        let scan = ledger.scan_past(&quest, "skiff").expect("scanned");
        assert_eq!(
            scan.changed,
            ["scratch/notes/plan.md"],
            "so its deletion, the folder there, is said"
        );
    }

    // Whatever copy is entered of a file held no longer, this machine
    // had seen what it last held of the file: an entry below that
    // count would leave what is written here next no newer than the
    // copies other machines kept.
    #[test]
    fn an_entry_made_of_a_file_held_no_longer_has_seen_what_was_kept() {
        let key = "scratch/notes/plan.md";
        let kept = Version::default().changed_on("skiff").changed_on("skiff");
        let theirs = Version::default().changed_on("kestrel");
        let mut ledger = Ledger::default();
        let state = State {
            hash: Some("one".to_owned()),
            version: kept.clone(),
        };
        ledger.away.insert(key.to_owned(), state);
        let entry = Entry {
            hash: Some("two".to_owned()),
            version: theirs.clone(),
            seen: None,
        };
        ledger.enter(key.to_owned(), entry);
        let held = ledger.files.get(key).map(Entry::state).expect("entered");
        assert!(
            held.version.holds(&kept) && held.version.holds(&theirs),
            "the entry has seen what was kept and what came: {held:?}"
        );
        assert!(
            !ledger.away.contains_key(key),
            "and nothing is kept beside a file held again"
        );
    }

    // What a scan tells of as passed over keeps a leaving machine from
    // saying it has handed over, so a folder is told of only where a
    // file this machine carries could lie under it, and one in the
    // scratch as one in the record is.
    #[test]
    fn a_scan_tells_of_a_folder_it_may_not_list_only_where_a_file_it_carries_could_lie() {
        use super::super::tree::shut::Shut;
        let dir = tempfile::tempdir().expect("a temporary folder");
        let scratch = dir.path().join("scratch");
        let folders = BTreeSet::from(["notes".to_owned()]);
        let quest = quest(dir.path()).sharing(scratch.clone(), folders);
        for path in [
            "README.md",
            "attachments/a.md",
            "plans/drafts/n.md",
            "own/private/o.md",
        ] {
            write(&quest, path, "one");
        }
        for path in ["notes/shut/d.md", "notes/shut-more/e.md", "notes/f.md"] {
            let path = scratch.join(path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::write(path, "one").expect("written");
        }
        let mut ledger = Ledger::default();
        ledger.scan(&quest, "skiff").expect("scanned");
        let held = ledger.files.clone();
        let paths = [
            scratch.join("notes/shut"),
            quest.record.join("attachments"),
            quest.record.join("plans/drafts"),
            quest.record.join("own/private"),
        ];
        let Some(shut) = paths
            .iter()
            .map(|path| Shut::at(path))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };

        // A file goes from the folder beside the one kept from it, whose
        // name begins as that one's does.
        fs::remove_file(scratch.join("notes/shut-more/e.md")).expect("removed");

        // By hand: with no folder of the scratch told of, the file under
        // one is entered as deleted, and this leg fails; as it does with
        // a folder within the quest's documents or its own told of,
        // where nothing this machine carries lies.
        let mut scan = ledger.scan_past(&quest, "skiff").expect("scanned");
        scan.unread.sort();
        assert_eq!(
            scan.unread,
            ["record/attachments", "scratch/notes/shut"],
            "a scratch folder it shares is told of as the record's are, and a folder \
             nothing carried lies under is not"
        );
        // By hand: with a file taken to lie under a folder whose key its
        // own only begins with, this one is never found gone.
        assert_eq!(
            scan.changed,
            ["scratch/notes/shut-more/e.md"],
            "a file gone from the folder beside it is found gone"
        );
        // Council 000010: passing over is the look's alone. By hand: with
        // every scan passing over as a look's does, a reader that asks
        // whether a quest reached a machine reads what was last held of
        // a path as what is there, and this leg fails.
        let refused = ledger
            .clone()
            .scan(&quest, "skiff")
            .expect_err("a path is kept from it");
        let named = quest.record.join("attachments");
        assert!(
            refused.kind() == io::ErrorKind::PermissionDenied
                && refused.to_string().contains(&named.display().to_string()),
            "a scan that isn't a look's fails, naming the first path it may not \
             read: {refused}"
        );
        for key in ["scratch/notes/shut/d.md", "record/attachments/a.md"] {
            assert_eq!(
                ledger.files[key], held[key],
                "and nothing under either is gone"
            );
        }

        // By hand: with a folder told of whatever the quest carries,
        // each of these tells of one, and this leg fails.
        let alone = quest.clone().readme_alone();
        let scan = ledger.scan_past(&alone, "skiff").expect("scanned");
        assert!(
            scan.unread.is_empty(),
            "a quest carrying its README alone tells of no folder beside it: {:?}",
            scan.unread
        );
        let waits = quest.clone().record_waits(true);
        assert_eq!(
            ledger.scan_past(&waits, "skiff").expect("scanned").unread,
            ["scratch/notes/shut"],
            "and one whose record waits to move aside tells of none of its record's"
        );
        drop(shut);
    }

    #[test]
    fn a_change_within_a_tick_of_a_scan_is_seen() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = quest(dir.path());
        let mut ledger = Ledger::default();
        let tick = SystemTime::now();
        let written = |text: &str| {
            write(&quest, "README.md", text);
            // Both writes in one tick of the file's clock.
            fs::File::options()
                .write(true)
                .open(quest.record.join("README.md"))
                .and_then(|file| file.set_modified(tick))
                .expect("its time set");
        };
        written("one");
        ledger.scan(&quest, "skiff").expect("scanned");
        written("two");
        assert_eq!(
            ledger.scan(&quest, "skiff").expect("scanned").changed,
            ["record/README.md"],
            "the same size and time just after a hash are hashed again"
        );
    }

    #[test]
    fn a_size_and_time_stand_once_a_grain_has_passed() {
        let seen = Seen {
            len: 3,
            modified: 10 * GRAIN.as_nanos(),
        };
        assert_eq!(
            lasting(seen, seen.modified + GRAIN.as_nanos() / 2),
            None,
            "within a grain, it may have changed since"
        );
        assert_eq!(
            lasting(seen, seen.modified + 2 * GRAIN.as_nanos()),
            Some(seen),
            "long changed before it was read, it stands"
        );
    }

    #[test]
    fn a_scan_counts_each_change_once() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = quest(dir.path());
        let mut ledger = Ledger::default();
        write(&quest, "README.md", "one");
        assert_eq!(
            ledger.scan(&quest, "skiff").expect("scanned").changed,
            ["record/README.md"],
            "a new file is a change"
        );
        assert!(
            ledger
                .scan(&quest, "skiff")
                .expect("scanned")
                .changed
                .is_empty(),
            "an unchanged file is none"
        );
        write(&quest, "README.md", "two");
        ledger.scan(&quest, "skiff").expect("scanned");
        fs::remove_file(quest.record.join("README.md")).expect("removed");
        ledger.scan(&quest, "skiff").expect("scanned");
        let entry = &ledger.files["record/README.md"];
        assert_eq!(entry.hash, None, "a removed file is entered as deleted");
        assert_eq!(
            entry.version,
            Version::default()
                .changed_on("skiff")
                .changed_on("skiff")
                .changed_on("skiff"),
            "made, changed and removed: three changes"
        );
    }

    #[test]
    fn a_ledger_is_kept_between_holds() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        assert!(!ledgers.shares(quest_id), "nothing shared yet");
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.journey = Some("# Journey\n".to_owned());
        held.keep().expect("kept");
        drop(held);
        assert_eq!(
            ledgers.quests().expect("listed"),
            [quest_id],
            "the quest is shared"
        );
        assert_eq!(
            ledgers
                .hold(quest_id)
                .expect("held again")
                .ledger
                .journey
                .as_deref(),
            Some("# Journey\n"),
            "what was kept is read back"
        );
        assert!(
            ledgers.hold("../etc").is_err(),
            "only a quest's id names a ledger"
        );
    }

    /// `quest`'s ledger as its file under `dir` holds it, read past
    /// what this process keeps as read.
    fn on_disk(dir: &Path, quest: &str) -> Ledger {
        let file = dir.join("shared").join(format!("{quest}.json"));
        serde_json::from_slice(&fs::read(file).expect("its file")).expect("a ledger")
    }

    /// Has `write` write what is held back until `quest`'s file
    /// under `dir` names `folders` of its scratch, or ten seconds
    /// pass. A write that waits on no lock leaves a ledger it finds
    /// held to the next look, and a lock is its open file's, which a
    /// child that any test starts shares from its fork to its exec:
    /// so a lock let go a moment before may read as held still.
    fn written_soon(dir: &Path, quest: &str, folders: usize, write: impl Fn()) {
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            write();
            if on_disk(dir, quest).scratch.len() == folders {
                return;
            }
            assert!(
                Instant::now() < until,
                "{quest}'s ledger wasn't written in ten seconds: either its lock \
                 read as held all that while, or what was held back is lost"
            );
            std::thread::yield_now();
        }
    }

    /// Holds `quest`'s ledger, adds `folder` to it and keeps it soon.
    fn kept_soon(ledgers: &Ledgers, quest: &str, folder: &str) {
        let mut held = ledgers.hold(quest).expect("held");
        let folder = folder.to_owned();
        held.ledger.scratch.insert(folder.clone());
        let again = move |ledger: &mut Ledger| {
            ledger.scratch.insert(folder.clone());
        };
        held.keep_soon(again).expect("kept soon");
    }

    // K205V7's 1b6ef55d, 7 December 2026: a node wrote one quest's
    // ledger of 4.9 MB whole 16 times a second, 80 MB a second to a
    // person's disk, since each file a room asked for and each word
    // of what it held was kept at once, forty rooms over.
    #[test]
    fn a_ledger_kept_soon_is_read_here_at_once_and_written_by_a_later_hold() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        let before = kept_here();
        for n in 0..20 {
            kept_soon(&ledgers, quest_id, &format!("folder-{n}"));
        }
        assert_eq!(
            kept_here() - before,
            0,
            "twenty changes kept soon write nothing yet"
        );
        assert_eq!(
            ledgers.look(quest_id).expect("looked").scratch.len(),
            20,
            "each is read here at once"
        );
        assert!(
            on_disk(dir.path(), quest_id).scratch.is_empty(),
            "while its file holds none of them"
        );
        // Held back as long as it may be, it is written by whoever
        // holds it next, and nothing is left to write after.
        unwritten_for_here(Duration::ZERO);
        drop(ledgers.hold_to_look(quest_id).expect("held"));
        assert_eq!(kept_here() - before, 1, "one write for the twenty");
        assert_eq!(on_disk(dir.path(), quest_id).scratch.len(), 20);
        ledgers.write_unwritten();
        drop(ledgers.hold_to_look(quest_id).expect("held again"));
        assert_eq!(kept_here() - before, 1, "and none after");
    }

    // Council 000052, 7 December 2026: a held-back write that failed
    // failed every hold of its ledger, those that only look among
    // them, and was tried whole again at each.
    #[test]
    fn a_held_back_write_that_fails_fails_no_hold_and_is_tried_again_later() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        kept_soon(&ledgers, quest_id, "one");
        // Nothing can be written where the write is staged.
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        let staged = path.with_extension("json.mycelium.tmp");
        fs::create_dir(&staged).expect("a folder in its way");
        unwritten_for_here(Duration::ZERO);
        let held = ledgers
            .hold_to_look(quest_id)
            .expect("held, though what was held back can't be written");
        assert_eq!(held.ledger.scratch.len(), 1, "and read as it was kept");
        drop(held);
        assert!(
            (crate::lines::said().iter()).any(|line| line.contains("isn't written yet")),
            "which the log says"
        );
        assert!(on_disk(dir.path(), quest_id).scratch.is_empty());
        fs::remove_dir(&staged).expect("out of its way");
        drop(ledgers.hold_to_look(quest_id).expect("held again"));
        assert_eq!(
            on_disk(dir.path(), quest_id).scratch.len(),
            1,
            "it is written once it can be"
        );
    }

    // Council 000053, 7 December 2026: a look waited on the lock of
    // each ledger that was due, so one long hold of one quest stalled
    // the look of every link, those sharing nothing of it among them.
    #[test]
    fn a_look_waits_on_no_ledger_another_holds_and_a_later_look_writes_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        kept_soon(&ledgers, quest_id, "one");
        let held = ledgers.hold_to_look(quest_id).expect("held");
        // Another link's look, on a thread of its own as a link's is.
        let (done, ended) = std::sync::mpsc::channel();
        let state = dir.path().to_owned();
        let looking = std::thread::spawn(move || {
            unwritten_for_here(Duration::ZERO);
            Ledgers::in_state(&state).write_due();
            let _ = done.send(());
        });
        let came = ended.recv_timeout(Duration::from_secs(5));
        let unwritten = on_disk(dir.path(), quest_id).scratch.is_empty();
        drop(held);
        looking.join().expect("the look ends");
        assert!(came.is_ok(), "the look waited on a ledger another held");
        assert!(unwritten, "which it left for a later look");
        unwritten_for_here(Duration::ZERO);
        written_soon(dir.path(), quest_id, 1, || ledgers.write_due());
        assert_eq!(on_disk(dir.path(), quest_id).scratch.len(), 1);
    }

    // The same council: where a node's only link ended within the
    // two seconds no look came after, so what it held back waited
    // for the node's stop, and was lost with a link that was a
    // process of its own.
    #[test]
    fn a_link_that_ends_writes_what_was_held_back_however_lately() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        kept_soon(&ledgers, quest_id, "one");
        written_soon(dir.path(), quest_id, 1, || ledgers.write_as_a_link_ends());
        assert_eq!(on_disk(dir.path(), quest_id).scratch.len(), 1);
    }

    // Council 000055, 7 December 2026: a ledger another held as a
    // link ended was left with no line, so nothing said its marks
    // still waited, for a look or for the node's stop.
    #[test]
    fn a_link_that_ends_says_which_ledger_another_holds_and_waits_on_none() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        kept_soon(&ledgers, quest_id, "one");
        let held = ledgers.hold_to_look(quest_id).expect("held");
        // The lock is another's, so this returns only if it waits on
        // none: a second lock on one file waits even in one process.
        ledgers.write_as_a_link_ends();
        assert!(on_disk(dir.path(), quest_id).scratch.is_empty());
        let said = crate::lines::said();
        assert!(
            said.iter().any(|line| line.ends_with(
                "QEST-20261013-4UHC5Q.json is held by another as a link ends, so what is \
                 held back of it is written by a later look or as the node stops"
            )),
            "the log says what still waits: {said:?}"
        );
        drop(held);
        ledgers.write_due();
        assert!(
            on_disk(dir.path(), quest_id).scratch.is_empty(),
            "and it is no sooner due for that"
        );
        ledgers.write_unwritten();
        assert_eq!(on_disk(dir.path(), quest_id).scratch.len(), 1);
    }

    // The same council: an unlocked read that opened the file before
    // a write put its older parse back as read once the write and a
    // change kept soon had passed, so the next hold read the file
    // anew and dropped the change as if another process had written.
    #[test]
    fn a_read_begun_before_a_write_stands_over_nothing_kept_since() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        // A read opens the file and parses it, holding no lock.
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        let mut file = fs::File::open(&path).expect("opened");
        let stamp = Stamp::of(&file.metadata().expect("its stamp"));
        let older = parsed(&mut file).expect("parsed");
        // Meanwhile the ledger is written, and then changed and kept
        // soon.
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.scratch.insert("written".to_owned());
        held.keep().expect("written");
        drop(held);
        kept_soon(&ledgers, quest_id, "one");
        // Only now does the read keep what it parsed.
        drop(read_as(&path, stamp, older));
        let before = kept_here();
        let held = ledgers.hold_to_look(quest_id).expect("held");
        assert!(
            held.ledger.scratch.contains("one"),
            "what was kept soon is still read"
        );
        assert!(
            !(crate::lines::said().iter()).any(|line| line.contains("is let go")),
            "and nothing is said let go"
        );
        // An older parse kept as read would have the hold take the
        // file for another's, and write what was held back at once.
        drop(held);
        assert_eq!(kept_here(), before, "nor is anything written for it");
    }

    // The same council: a quest ended with a change held back kept
    // its whole ledger in memory, and a later hold said it dropped
    // for another's write, which there was none of.
    #[test]
    fn a_quest_ended_lets_go_what_was_held_back_of_it_and_says_nothing_dropped() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        kept_soon(&ledgers, quest_id, "one");
        ledgers.end(quest_id).expect("ended");
        let before = kept_here();
        drop(ledgers.hold_to_look(quest_id).expect("held"));
        ledgers.write_unwritten();
        assert_eq!(kept_here() - before, 0, "nothing of it is written after");
        assert!(
            !(crate::lines::said().iter()).any(|line| line.contains("is let go")),
            "and nothing is said let go"
        );
    }

    // KP0L6A's 6ff2a98e, the same day: a node stopped cleanly writes
    // what it holds back, and any keep writes it too. And 7 December
    // 2026, a node's first six minutes on that build: where another
    // process wrote the ledger between, what was held back was
    // dropped, 54 times, by share commands run beside the node on
    // quests its rooms were taking, so what a room said it held was
    // lost until its link was made again. It is made again in the
    // ledger as that process left it, and written.
    #[test]
    fn a_ledger_held_back_is_written_as_a_node_stops_and_laid_on_what_another_wrote() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        let before = kept_here();
        kept_soon(&ledgers, quest_id, "one");
        ledgers.write_unwritten();
        assert_eq!(kept_here() - before, 1, "a stop writes what is held back");
        assert_eq!(on_disk(dir.path(), quest_id).scratch.len(), 1);
        // A keep of any other change writes what was held back with it.
        kept_soon(&ledgers, quest_id, "two");
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.journey = Some("# Journey\n".to_owned());
        held.keep().expect("kept");
        drop(held);
        ledgers.write_unwritten();
        assert_eq!(kept_here() - before, 2, "once, and nothing after");
        assert_eq!(on_disk(dir.path(), quest_id).scratch.len(), 2);
        // Another process writes the ledger while a change is held
        // back: it reads the file, changes it and writes it whole.
        kept_soon(&ledgers, quest_id, "three");
        let theirs = Ledger {
            journey: Some("# Theirs\n".to_owned()),
            ..on_disk(dir.path(), quest_id)
        };
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        let staged = path.with_extension("json.theirs");
        fs::write(&staged, serde_json::to_vec(&theirs).expect("a ledger")).expect("written");
        fs::rename(staged, &path).expect("put in its place");
        let held = ledgers.hold(quest_id).expect("held");
        assert_eq!(
            (held.ledger.journey.as_deref(), held.ledger.scratch.len()),
            (Some("# Theirs\n"), 3),
            "theirs is read, with what was held back made again in it"
        );
        drop(held);
        assert_eq!(
            kept_here() - before,
            3,
            "and written by the hold that found it"
        );
        let kept = on_disk(dir.path(), quest_id);
        assert_eq!(
            (kept.journey.as_deref(), kept.scratch.len()),
            (Some("# Theirs\n"), 3),
            "so the file holds both"
        );
        ledgers.write_unwritten();
        assert_eq!(kept_here() - before, 3, "and nothing is left held back");
    }

    // The same day: a ledger taken away while a change was held
    // back, as an unshare run beside the node takes it, must stay
    // away. Written with what was held back, it would share its
    // quest again.
    #[test]
    fn a_ledger_taken_away_with_a_change_held_back_is_not_made_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        kept_soon(&ledgers, quest_id, "one");
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        fs::remove_file(&path).expect("taken away");

        drop(ledgers.hold_to_look(quest_id).expect("held"));
        ledgers.write_unwritten();
        assert!(!path.exists(), "nothing shares its quest again");
        let said = crate::lines::said();
        assert!(
            said.iter().any(|line| line.ends_with(
                "QEST-20261013-4UHC5Q.json, held back to be written once, is let go: its \
                 ledger was taken away meanwhile"
            )),
            "and the log says what was let go: {said:?}"
        );
    }

    // What makes each change again is kept until its ledger is
    // written, so a ledger whose write fails for long, or a worker
    // that says more than a write can keep up with, would grow it
    // without end.
    #[test]
    fn a_ledger_is_written_once_as_many_changes_are_held_back_as_it_keeps() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        let before = kept_here();
        for nth in 0..1024 {
            kept_soon(&ledgers, quest_id, &format!("folder-{nth}"));
        }
        assert_eq!(kept_here() - before, 0, "1,024 changes are held back");

        kept_soon(&ledgers, quest_id, "one-more");
        assert_eq!(kept_here() - before, 1, "and one more writes them all");
        assert_eq!(on_disk(dir.path(), quest_id).scratch.len(), 1025);
    }

    // Council 000061, 7 December 2026: with that many held back and
    // a write that failed, each change after failed its caller, so
    // a worker's ask of a file was refused for as long as the disk
    // took no write, where before the bound it was answered.
    #[test]
    fn a_change_past_the_most_held_back_fails_no_caller_where_the_write_fails() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        for nth in 0..1024 {
            kept_soon(&ledgers, quest_id, &format!("folder-{nth}"));
        }
        // Nothing can be written where the write is staged.
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        let staged = path.with_extension("json.mycelium.tmp");
        fs::create_dir(&staged).expect("a folder in its way");

        kept_soon(&ledgers, quest_id, "one-more");
        kept_soon(&ledgers, quest_id, "and-another");
        kept_soon(&ledgers, quest_id, "and-a-third");
        let held = ledgers.hold_to_look(quest_id).expect("held");
        assert_eq!(held.ledger.scratch.len(), 1027, "each is read as kept");
        drop(held);
        let kept = unwritten().get(&path).map(|(_, _, changes)| changes.len());
        assert_eq!(
            kept,
            Some(1025),
            "one past the most is kept to be made again, and none after it"
        );
        let said = crate::lines::said();
        let tried = said
            .iter()
            .filter(|line| line.contains("isn't written yet"));
        assert_eq!(
            tried.count(),
            1,
            "the write is tried once, which the log says"
        );
        assert!(on_disk(dir.path(), quest_id).scratch.is_empty());
        fs::remove_dir(&staged).expect("out of its way");
        ledgers.write_unwritten();
        assert_eq!(
            on_disk(dir.path(), quest_id).scratch.len(),
            1027,
            "all of it is written once it can be"
        );
    }

    // The same council: where another process had written the ledger
    // and this one's write of what it made again in it failed, the
    // next hold read the other's anew and tried the write whole
    // again, at every hold and not two seconds on.
    #[test]
    fn a_write_over_anothers_that_fails_is_tried_again_later_and_at_no_hold_before() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        unwritten_for_here(Duration::from_secs(3600));
        let first = ledgers.hold(quest_id).expect("held");
        first.keep().expect("kept, so its file is there");
        drop(first);
        kept_soon(&ledgers, quest_id, "one");
        let theirs = Ledger {
            journey: Some("# Theirs\n".to_owned()),
            ..on_disk(dir.path(), quest_id)
        };
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        let put = path.with_extension("json.theirs");
        fs::write(&put, serde_json::to_vec(&theirs).expect("a ledger")).expect("written");
        fs::rename(put, &path).expect("put in its place");
        // Nothing can be written where the write is staged.
        let staged = path.with_extension("json.mycelium.tmp");
        fs::create_dir(&staged).expect("a folder in its way");
        let tries = || {
            let said = crate::lines::said();
            let tried = said
                .iter()
                .filter(|line| line.contains("isn't written yet"));
            tried.count()
        };

        for _ in 0..4 {
            let held = ledgers.hold_to_look(quest_id).expect("held");
            assert_eq!(
                (held.ledger.journey.as_deref(), held.ledger.scratch.len()),
                (Some("# Theirs\n"), 1),
                "theirs is read, with what was held back made again in it"
            );
        }
        assert_eq!(
            tries(),
            1,
            "the write is tried by the hold that found it alone"
        );
        // The other process writes once more before this one can.
        let theirs = Ledger {
            journey: Some("# Theirs, again\n".to_owned()),
            ..on_disk(dir.path(), quest_id)
        };
        let put = path.with_extension("json.theirs");
        fs::write(&put, serde_json::to_vec(&theirs).expect("a ledger")).expect("written");
        fs::rename(put, &path).expect("put in its place");
        let held = ledgers.hold_to_look(quest_id).expect("held");
        assert_eq!(
            (held.ledger.journey.as_deref(), held.ledger.scratch.len()),
            (Some("# Theirs, again\n"), 1),
            "what was held back is made again in that one too"
        );
        drop(held);
        fs::remove_dir(&staged).expect("out of its way");
        unwritten_for_here(Duration::ZERO);
        drop(ledgers.hold_to_look(quest_id).expect("held again"));
        let kept = on_disk(dir.path(), quest_id);
        assert_eq!(
            (kept.journey.as_deref(), kept.scratch.len()),
            (Some("# Theirs, again\n"), 1),
            "and it is written once it can be"
        );
    }

    // The same council: a copy sent was made again in whatever
    // ledger another process left, one that held its file no longer
    // among them, where a copy sent is kept of none but a file held.
    #[test]
    fn a_copy_sent_is_made_again_only_in_a_ledger_that_holds_its_file() {
        const KEY: &str = "record/attachments/notes.md";
        let holding = |hash: Option<&str>| {
            let mut ledger = Ledger::default();
            let entry = Entry {
                hash: hash.map(str::to_owned),
                ..Entry::default()
            };
            ledger.files.insert(KEY.to_owned(), entry);
            ledger
        };
        let mut ours = holding(Some("first"));
        assert!(ours.sends("tern", KEY), "tern is sent this machine's copy");
        let again = ours.sent_again("tern", KEY);

        let mut without = Ledger::default();
        again(&mut without);
        assert!(without.sent.is_empty(), "none of a file it never held");
        let mut deleted = holding(None);
        again(&mut deleted);
        assert!(deleted.sent.is_empty(), "none of a file it holds deleted");
        let mut newer = holding(Some("second"));
        again(&mut newer);
        assert_eq!(
            newer.sent["tern"][KEY],
            ["first"],
            "the copy tern was sent, where the file is held as a newer one"
        );
    }

    #[test]
    fn a_look_shares_the_ledger_kept_and_sees_what_is_kept_next() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        assert_eq!(
            *ledgers.look(quest_id).expect("looked"),
            Ledger::default(),
            "a quest unshared looks empty"
        );
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.journey = Some("# Journey\n".to_owned());
        held.keep().expect("kept");
        drop(held);
        let first = ledgers.look(quest_id).expect("looked");
        assert!(
            Arc::ptr_eq(&first, &ledgers.look(quest_id).expect("looked again")),
            "two looks share one copy"
        );
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.journey = Some("# Journey, on\n".to_owned());
        held.keep().expect("kept");
        drop(held);
        assert_eq!(
            ledgers.look(quest_id).expect("looked").journey.as_deref(),
            Some("# Journey, on\n"),
            "and a look after a keep sees it"
        );
        assert_eq!(
            first.journey.as_deref(),
            Some("# Journey\n"),
            "while an earlier look's stands"
        );
        assert!(
            ledgers.look("../etc").is_err(),
            "only a quest's id names a ledger"
        );
    }

    /// A ledger read before is read again once another process writes it,
    /// by rename as every writer does or in place, and once it is gone.
    #[test]
    fn a_ledger_written_elsewhere_is_read_anew() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.journey = Some("here".to_owned());
        held.keep().expect("kept");
        drop(held);
        let parsed = || PARSED.with(std::cell::Cell::get);
        let before = parsed();
        let journey =
            |ledgers: &Ledgers| ledgers.read(quest_id).ok().and_then(|l| l.journey.clone());
        assert_eq!(journey(&ledgers).as_deref(), Some("here"), "read as kept");
        drop(ledgers.hold(quest_id).expect("held again"));
        assert_eq!(
            parsed(),
            before,
            "what this process kept is read and held again without parsing it"
        );

        // Another process writes it whole and renames it into place.
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        let staged = dir.path().join("staged.json");
        fs::write(&staged, r#"{"files":{},"journey":"elsewhere"}"#).expect("staged");
        fs::rename(&staged, &path).expect("renamed into place");
        assert_eq!(
            journey(&ledgers).as_deref(),
            Some("elsewhere"),
            "a rename is read"
        );
        assert_eq!(
            ledgers
                .hold(quest_id)
                .expect("held")
                .ledger
                .journey
                .as_deref(),
            Some("elsewhere"),
            "and held"
        );
        assert_eq!(parsed(), before + 1, "parsed once, then read as before");

        // Then in place, at another length, keeping its inode.
        fs::write(&path, r#"{"files":{},"journey":"in place"}"#).expect("written");
        assert_eq!(
            journey(&ledgers).as_deref(),
            Some("in place"),
            "an edit in place is read"
        );

        fs::remove_file(&path).expect("removed");
        assert!(ledgers.read(quest_id).is_err(), "a ledger gone is none");
        assert_eq!(
            ledgers.hold(quest_id).expect("held").ledger,
            Ledger::default(),
            "and is held anew"
        );
    }

    // 6 Dec: home's node took a whole core all day. A third of its
    // worker threads' time went to copying whole ledgers and dropping
    // them unchanged, 66.7 MB of them across 309 quests, as each reader
    // of one field was handed a copy of its own.
    #[test]
    fn a_ledger_read_is_the_one_kept_as_read_and_no_copy_of_it() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.journey = Some("here".to_owned());
        held.keep().expect("kept");
        drop(held);
        let before = copied_here();
        for _ in 0..3 {
            let read = ledgers.read(quest_id).expect("read");
            assert_eq!(read.journey.as_deref(), Some("here"), "read as kept");
        }
        assert_eq!(
            copied_here(),
            before,
            "a reader, which changes nothing, is handed the ledger as read"
        );
        // Our council, 6 December (F12): however a copy is made, two
        // readers of a ledger kept unchanged are handed the one.
        let first: &Ledger = &ledgers.read(quest_id).expect("read");
        let again: &Ledger = &ledgers.read(quest_id).expect("read");
        assert!(std::ptr::eq(first, again), "and each reader the same one");
        drop(ledgers.hold(quest_id).expect("held"));
        assert_eq!(
            copied_here(),
            before + 1,
            "and a holder, which may change it, a copy of its own"
        );
    }

    /// A quest no longer shared is no longer kept as read, so it costs the
    /// node nothing, and is shared again as new.
    #[test]
    fn a_ledger_stopped_is_let_go() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        let mut held = ledgers.hold(quest_id).expect("held");
        held.ledger.journey = Some("here".to_owned());
        held.keep().expect("kept");
        drop(held);
        let path = dir.path().join("shared").join(format!("{quest_id}.json"));
        assert!(read_before().contains_key(&path), "kept as read");

        ledgers.stop(quest_id).expect("stopped");
        assert!(!read_before().contains_key(&path), "let go once stopped");
        assert_eq!(
            ledgers.hold(quest_id).expect("held").ledger,
            Ledger::default(),
            "and shared again as new"
        );
    }

    /// Council 000032: a link hearing a quest looks whether it is shared
    /// before it holds the ledger, so a person's stop made between the
    /// two was undone by the keep that followed, the ledger written anew.
    #[test]
    fn a_ledger_kept_after_a_persons_stop_is_not_shared_again() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let ledgers = Ledgers::in_state(dir.path());
        let quest_id = "QEST-20261013-4UHC5Q";
        ledgers
            .hold(quest_id)
            .and_then(|held| held.keep())
            .expect("shared");
        assert!(ledgers.shares(quest_id), "shared at first");

        ledgers.stop(quest_id).expect("a person stops it");
        let mut later = ledgers
            .hold(quest_id)
            .expect("held by one that looked before");
        later.ledger.journey = Some("heard meanwhile".to_owned());
        later.keep().expect("kept, as it thinks");
        drop(later);
        assert!(
            !ledgers.shares(quest_id),
            "a keep after a person's stop shares the quest no more"
        );

        let mut above = ledgers.hold(quest_id).expect("held");
        above.ledger.above = true;
        above.keep().expect("kept");
        drop(above);
        assert!(
            ledgers.shares(quest_id),
            "but for one shared as the quest above another, for its README"
        );
    }

    /// Whether entering what `worker` said it holds of `said` changed
    /// what `ledger` holds, which it told beforehand, changing nothing:
    /// our council on the copy a hold made, 6 December (F10), found
    /// nothing holding the one to the other.
    fn told_then_entered(ledger: &mut Ledger, worker: &str, said: BTreeMap<String, State>) -> bool {
        let told = ledger.would_read_by(worker, &said);
        let entered = ledger.read_by(worker, said);
        assert_eq!(told, entered, "told of {worker} as it then was entered");
        entered
    }

    /// A worker given the quest names only files this machine holds, as
    /// it holds them, and what is kept of each is this machine's own.
    #[test]
    fn a_worker_is_kept_to_the_files_held_here_as_held_here() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = quest(dir.path());
        write(&quest, "README.md", "# Ours\n");
        write(&quest, "notes.md", "notes\n");
        let mut ledger = Ledger::default();
        ledger.scan(&quest, "kestrel").expect("scanned");
        let ours = ledger.states();
        let theirs = |hash: &str| State {
            hash: Some(hash.to_owned()),
            version: Version::default().changed_on("tern").changed_on("tern"),
        };
        let said = BTreeMap::from([
            (
                "record/README.md".to_owned(),
                ours["record/README.md"].clone(),
            ),
            ("record/notes.md".to_owned(), theirs("another")),
            ("record/elsewhere.md".to_owned(), theirs("any")),
        ]);
        assert!(
            told_then_entered(&mut ledger, "tern", said.clone()),
            "what it holds is heard"
        );
        assert_eq!(
            ledger.read["tern"],
            BTreeMap::from([(
                "record/README.md".to_owned(),
                ours["record/README.md"].clone()
            )]),
            "only the file it holds as kestrel does, as kestrel holds it"
        );
        assert!(
            !told_then_entered(&mut ledger, "tern", said),
            "saying it again changes nothing"
        );

        let lacking = BTreeMap::from([("record/notes.md".to_owned(), theirs("another"))]);
        assert!(
            told_then_entered(&mut ledger, "wren", lacking),
            "a worker holding none of kestrel's files as kestrel does is heard"
        );
        assert_eq!(
            ledger.read.get("wren"),
            Some(&BTreeMap::new()),
            "and kept holding nothing, so a wait for it waits for its files"
        );
        assert!(
            told_then_entered(&mut ledger, "osprey", BTreeMap::new()),
            "a worker saying it holds nothing yet is heard"
        );
        assert!(
            !told_then_entered(&mut ledger, "osprey", BTreeMap::new()),
            "and saying it again changes nothing"
        );

        fs::remove_file(quest.record.join("README.md")).expect("removed");
        ledger.scan(&quest, "kestrel").expect("scanned");
        assert!(
            ledger.bound_theirs(),
            "what kestrel no longer holds drops out"
        );
        assert_eq!(
            ledger.read.get("tern"),
            Some(&BTreeMap::new()),
            "a worker keeps none of what kestrel no longer holds"
        );
    }

    // KP0L6A's finding 51a51497, 6 December: home knew a worker to be
    // only behind by one hash, the copy of its own the worker last said
    // it held while home still held it. Home wrote a day's journal twice
    // before a room's word of the first write came back, so the room's
    // copy, home's own earlier one, was taken for the room's writing and
    // put beside: eleven such copies stood on home that day. A ledger
    // keeps the copies of its own it sent a worker since the one that
    // worker last said it held.
    #[test]
    fn the_copies_a_worker_was_sent_are_kept_eight_a_file_and_go_with_it() {
        const NOTES: &str = "attachments/notes.md";
        const KEY: &str = "record/attachments/notes.md";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = quest(dir.path());
        let mut ledger = Ledger::default();
        assert!(
            !ledger.sends("tern", KEY),
            "a file this machine doesn't hold is kept as no copy sent"
        );
        let mut hashes = Vec::new();
        for copy in 1..=9 {
            write(&quest, NOTES, &"a line\n".repeat(copy));
            ledger.scan(&quest, "kestrel").expect("scanned");
            hashes.push(ledger.files[KEY].hash.clone().expect("held"));
            assert!(ledger.sends("tern", KEY), "copy {copy} is kept as sent");
            assert!(!ledger.sends("tern", KEY), "and kept once");
        }
        let sent = |ledger: &Ledger, worker: &str| -> Vec<usize> {
            let was = |hash: &&String| ledger.sent_since(worker, KEY, hash);
            let sent = hashes.iter().filter(was);
            sent.map(|hash| 1 + hashes.iter().position(|other| other == hash).expect("one"))
                .collect()
        };
        assert_eq!(
            sent(&ledger, "tern"),
            [2, 3, 4, 5, 6, 7, 8, 9],
            "the eight sent last are kept, and the first no longer"
        );
        assert_eq!(sent(&ledger, "wren"), [0_usize; 0], "another was sent none");
        assert!(
            !ledger.sent_since("tern", "record/other.md", &hashes[8]),
            "nor was tern sent them as another file"
        );

        // The worker says it holds the fifth: a copy sent it before that
        // one is behind what it holds, so one it says it holds after is
        // its own writing, as a change taken back is.
        let fifth = State {
            hash: Some(hashes[4].clone()),
            version: Version::default(),
        };
        told_then_entered(
            &mut ledger,
            "tern",
            BTreeMap::from([(KEY.to_owned(), fifth)]),
        );
        assert_eq!(
            sent(&ledger, "tern"),
            [5, 6, 7, 8, 9],
            "only the copy it holds and those sent since are kept"
        );
        let kept = serde_json::to_vec(&ledger).expect("written");
        let kept: Ledger = serde_json::from_slice(&kept).expect("read");
        assert_eq!(
            sent(&kept, "tern"),
            [5, 6, 7, 8, 9],
            "and a ledger kept and read again holds the same"
        );

        // Our council on the fix, 6 December (F5, F8, F9): copies that
        // drop out are a change to keep, though what the worker reads
        // is as it was, and a copy sent again is the one sent last.
        let held = |copy: usize| {
            let state = State {
                hash: Some(hashes[copy - 1].clone()),
                version: Version::default(),
            };
            BTreeMap::from([(KEY.to_owned(), state)])
        };
        assert!(
            told_then_entered(&mut ledger, "tern", held(7)),
            "copies that drop out behind the one it holds are a change"
        );
        assert!(
            !told_then_entered(&mut ledger, "tern", held(7)),
            "and its saying so again is none"
        );
        write(&quest, NOTES, &"a line\n".repeat(8));
        ledger.scan(&quest, "kestrel").expect("scanned");
        assert!(
            ledger.sends("tern", KEY),
            "a copy sent before, sent again, is the one sent last"
        );
        assert!(!ledger.sends("tern", KEY), "and is kept so once");
        told_then_entered(&mut ledger, "tern", held(8));
        assert_eq!(
            sent(&ledger, "tern"),
            [8],
            "so the copies sent between its two sendings are behind it"
        );

        // They go with the worker, as it is let go for good, and with
        // the file, once this machine holds it no longer.
        let mut let_go = ledger.clone();
        assert!(
            let_go.let_go(&BTreeSet::from(["tern".to_owned()])),
            "tern is let go"
        );
        assert_eq!(
            sent(&let_go, "tern"),
            [0_usize; 0],
            "a worker let go was sent nothing the ledger keeps"
        );
        fs::remove_file(quest.record.join(NOTES)).expect("removed");
        ledger.scan(&quest, "kestrel").expect("scanned");
        ledger.bound_theirs();
        // By hand: with a worker sent none kept by name, this fails.
        assert!(
            sent(&ledger, "tern").is_empty() && ledger.sent.is_empty(),
            "nor is any copy kept of a file this machine holds no longer, nor tern"
        );
    }

    // Our council on the fix, 6 December (F3, F7, F14): a quest's
    // ledger was held to let a worker go only where it named the worker
    // among those that hold or read the quest, so one sent a copy that
    // never said what it held kept its copies sent for good.
    #[test]
    fn a_worker_named_only_by_the_copies_sent_it_is_let_go() {
        const NOTES: &str = "attachments/notes.md";
        const KEY: &str = "record/attachments/notes.md";
        const QUEST: &str = "QEST-20261206-AAAAAA";
        let dir = tempfile::tempdir().expect("a temporary folder");
        let quest = quest(dir.path());
        let ledgers = Ledgers::in_state(&dir.path().join("state"));
        write(&quest, NOTES, "a line\n");
        let mut held = ledgers.hold(QUEST).expect("held");
        held.ledger.scan(&quest, "kestrel").expect("scanned");
        let hash = held.ledger.files[KEY].hash.clone().expect("held");
        held.ledger.sends("tern", KEY);
        held.keep().expect("kept");
        drop(held);

        let let_go = ledgers
            .let_go(&BTreeSet::from(["tern".to_owned()]))
            .expect("the quests are listed");
        assert_eq!(let_go.quests, [QUEST], "the ledger lets tern go");
        assert!(
            !ledgers
                .read(QUEST)
                .expect("read")
                .sent_since("tern", KEY, &hash),
            "and keeps no copy sent it"
        );
    }
}
