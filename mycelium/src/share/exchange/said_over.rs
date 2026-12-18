//! The version this end says its copy of a file over, to a worker
//! that holds a count this end's ledger never takes: kept as the
//! worker says it holds this end's copy, and kept on as it says it
//! holds one this end sent it before, under no change of its own
//! past that version, which is its word of a copy come as this end
//! wrote the file again. A link keeps it no longer than it stands,
//! so of a worker given the quest only to read it is kept anew as
//! the worker names any earlier copy of this end's own, and this
//! end's copy is said to it again over that. Such a worker counts
//! none of this end's changes, so one that names a count of this
//! end's own above the one held here names a copy this end lost
//! count of: this end's is counted past it, and said over it too,
//! once the worker's copy is kept here where it names a change of
//! the worker's own.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

use super::{
    Deleted, Exchange, Ledger, Place, Say, Standing, State, Version, crosses, local, shared_of,
    standing_at, worker_writes,
};
use crate::declared::controls_escaped;
use crate::share::disk::translates;
use crate::share::pieces::is_hash;

/// The highest count of this machine's own that a worker's word
/// counts a file past ([`Exchange::counted_past`]): half the counts
/// there are, so a worker that names what it likes leaves this
/// machine as many changes of the file to count as it takes.
const COUNTED_TO: u64 = u64::MAX / 2;

/// What a link keeps of the other end's word, a worker's, of its
/// files, to say this end's own copies over.
#[derive(Default)]
pub(super) struct Over {
    /// The version the worker last said of each file whose copy this
    /// end then held alike or settled against its own, by quest and
    /// file: whatever this end says of the file to that worker is
    /// said over it ([`Exchange::over_theirs`]), the counts of other
    /// machines among them, which no ledger takes of a worker, so one
    /// holding a count this end's lacks reads this end's copy newer
    /// and takes it. Forgotten as the worker says the file again,
    /// until that copy is settled too, so nothing it wrote and hasn't
    /// sent is said over; but kept on where it says a copy this end
    /// sent it before ([`Exchange::held_alike`]).
    pub(super) versions: BTreeMap<String, BTreeMap<String, Version>>,
    /// Each file asked of a worker that only reads, to keep its copy
    /// before this end's is said over it ([`Exchange::keeps_first`]).
    pub(super) kept_first: BTreeSet<(String, String)>,
}

impl Over {
    /// Forgets all that is kept of quest `id`, as it is renamed.
    pub(super) fn forget(&mut self, id: &str) {
        self.versions.remove(id);
        self.kept_first.retain(|(quest, _)| quest != id);
    }

    /// Whether file `key` of quest `id` is asked of the worker, to
    /// keep its copy first.
    pub(super) fn asked(&self, id: &str, key: &str) -> bool {
        self.kept_first.contains(&(id.to_owned(), key.to_owned()))
    }

    /// Forgets that file `key` of quest `id` is asked of the worker
    /// to keep its copy first, and says whether it was.
    pub(super) fn unasked(&mut self, id: &str, key: &str) -> bool {
        self.kept_first.remove(&(id.to_owned(), key.to_owned()))
    }
}

impl Exchange {
    /// Forgets the version kept of each of `files` of quest `id` as the
    /// other end, a worker, says it again, since what it holds now may
    /// be a copy this end has yet to read, and keeps the version of one
    /// it holds as this end does, where this end's ledger holds less
    /// ([`Self::settle_over`]): what this end writes of it next is then
    /// said over that, and the worker takes it. One it holds as this
    /// end sent it before ([`holds_one_sent`]) is this end's own copy too,
    /// so its version is kept as well: forgotten, what this end wrote
    /// since would be said over no count of the worker's, and the
    /// worker would read the two as written apart and take neither.
    ///
    /// A worker given the quest only to read has no copy taken of it
    /// but its own journal, so one that holds an earlier copy of this
    /// end's
    /// ([`holds_one_earlier`]) under a version this end said nothing
    /// over, as it does once its link has begun again, would stay on
    /// that copy for good: its version is kept too, and what is
    /// answered says this end's copy again, over it, for the worker to
    /// take. Bytes this end never sent it are its own writing, kept
    /// as no version and said over by nothing, but where it names a
    /// count of this end's own that this end holds no longer
    /// ([`Self::names_past`]): this end's copy is then said again
    /// over its version, as counted ([`Self::counted_past`]), at
    /// once where the worker's version names no change of its own,
    /// and else only once its copy is asked for and kept here
    /// ([`Self::keeps_first`]), which what is answered asks.
    pub(super) fn held_alike(&mut self, id: &str, files: &BTreeMap<String, State>) -> Vec<Say> {
        let Ok(ledger) = self.places.ledgers().look(id) else {
            return Vec::new();
        };
        let reads = self.reads(id);
        let (mut past, mut first) = (BTreeMap::new(), BTreeMap::new());
        for (key, theirs) in files {
            let names = reads && self.names_past(id, &ledger, key, theirs);
            let own = theirs.version.count_of(&self.other) > 0;
            if names && !own {
                past.insert(key.clone(), theirs.clone());
            } else if names && shared_of(key).is_some_and(|shared| worker_writes(&shared)) {
                first.insert(key.clone(), theirs.clone());
            } else {
                self.settled.unasked(id, key);
            }
        }
        let past = self.counted_past(id, &past, None);
        let asks = self.asks_first(id, &first);
        let mut again = BTreeMap::new();
        for (key, theirs) in files {
            let kept = self.settled.versions.get_mut(id);
            let said = kept.and_then(|kept| kept.remove(key));
            let alike = theirs.hash.is_some()
                && ledger.files.get(key).is_some_and(|ours| {
                    ours.hash == theirs.hash && !ours.version.holds(&theirs.version)
                });
            let sent = |said| holds_one_sent(&ledger, &self.other, key, theirs, &said);
            let sent = said.is_some_and(sent);
            let earlier = reads && !sent && holds_one_earlier(&ledger, &self.other, key, theirs);
            let counted = past.get(key);
            if alike || sent || earlier || counted.is_some() {
                self.settle_over(id, key, &theirs.version);
            }
            if let Some(counted) = counted {
                again.insert(key.clone(), counted.clone());
            } else if earlier {
                again.insert(key.clone(), ledger.state_of(key));
            }
        }
        let mut says = Vec::new();
        if !again.is_empty() {
            let quest = id.to_owned();
            says.push(Say::Holds {
                quest,
                files: again,
            });
        }
        says.extend(asks);
        says
    }

    /// Whether `theirs`, what the other end, a worker given quest
    /// `id` only to read, holds of file `key`, names a count of this
    /// machine's own above the one `holds` does, this machine's
    /// ledger ([`names_above`]): of a file of the record that
    /// crosses, and never its own journal of a day
    /// ([`Self::takes_own`]), which is left to it.
    fn names_past(&self, id: &str, holds: &Ledger, key: &str, theirs: &State) -> bool {
        let record = shared_of(key).filter(crosses);
        record.is_some_and(|shared| shared.place == Place::Record)
            && !self.takes_own(id, key)
            && names_above(&self.machine, &self.other, &holds.state_of(key), theirs)
    }

    /// Counts this end's copy of each of `files` of quest `id` past
    /// the count of this machine's own that the other end, a worker
    /// given the quest only to read, names of it
    /// ([`Self::names_past`]), and answers what this end holds of
    /// each counted so. Only this machine counts its own changes, and
    /// a worker that only reads is sent this machine's copies and
    /// writes none of the record but its own journal of a day: a
    /// count of this machine's above the one its ledger holds is one
    /// this machine gave an earlier copy and holds no longer, its
    /// ledger gone back. Left so, the worker's copy reads as the
    /// newer for good and this machine's never crosses. This
    /// machine's text stands; the worker's copy gives way to it,
    /// which the log says of each file with where that copy is
    /// `kept`, or that it is kept nowhere. Its copy is entered as the
    /// one of this machine's it holds ([`Ledger::built_on`]), so a
    /// worker whose link ends before it takes this machine's is
    /// brought up as the next begins ([`holds_one_earlier`]). Nothing
    /// is counted where the ledger can't be held or kept, which the
    /// log says.
    fn counted_past(
        &self,
        id: &str,
        files: &BTreeMap<String, State>,
        kept: Option<&Path>,
    ) -> BTreeMap<String, State> {
        if files.is_empty() {
            return BTreeMap::new();
        }
        let held = self.places.ledgers().hold_shared(id).and_then(|held| {
            let mut past = BTreeMap::new();
            // Stopped the moment before, nothing is counted or kept.
            let Some(mut held) = held else {
                return Ok(past);
            };
            for (key, theirs) in files {
                if !self.names_past(id, &held.ledger, key, theirs) {
                    continue;
                }
                let ours = held.ledger.state_of(key).version;
                let named = theirs.version.count_of(&self.machine);
                let own = ours.count_of(&self.machine);
                let version = ours.changed_past(&self.machine, named);
                let entry = standing_at(&held.ledger, key, version);
                past.insert(key.clone(), (entry.state(), named, own));
                held.ledger.enter(key.clone(), entry);
                if let Some(hash) = theirs.hash.clone() {
                    held.ledger.held_by.hold(&self.other, key.clone(), hash);
                }
            }
            held.keep()?;
            Ok(past)
        });
        let (other, quest) = (&self.other, controls_escaped(id));
        let kept = kept.map_or_else(
            || "kept nowhere: it names no change of the worker's own".to_owned(),
            |kept| format!("kept here first at {}", kept.display()),
        );
        let past = held.unwrap_or_else(|error| {
            said!(
                "the files of {quest} that {other}, a worker given it only to read, holds \
                 under a count of this machine's own above the one held here weren't \
                 counted past it: {error}"
            );
            BTreeMap::new()
        });
        let mut counted = BTreeMap::new();
        for (key, (state, named, own)) in past {
            said!(
                "{} of {quest} is held by {other}, a worker given it only to read, under \
                 another hash at {named} changes of this machine's own, where this machine \
                 counts {own}: this machine lost count of it, so its copy is counted past \
                 what the worker said and is said to the worker again, and the copy the \
                 worker holds gives way to it there, {kept}",
                controls_escaped(&key)
            );
            counted.insert(key, state);
        }
        counted
    }

    /// Keeps `body`, the copy of file `key` of quest `id` that the
    /// other end, a worker given the quest only to read, sent as
    /// `theirs` at this end's ask ([`Self::asks_first`]), and only
    /// then counts this end's copy past the count it names
    /// ([`Self::counted_past`]), answering this end's copy said over
    /// it. The worker's version names a change of its own, so its
    /// copy may hold what the worker wrote on one this end sent it,
    /// which nothing here tells from one it only took: nothing that
    /// stands there is laid over with no way back. Nothing is taken
    /// of it: the copy is kept in mycelium's folder of what was
    /// ([`Self::kept_past`]) and no file of the quest's is written.
    /// Where it can't be kept, nothing is counted and nothing said
    /// of the file on this link, which the log says, and it is asked
    /// for again as the worker next says it, as the next link's
    /// first word does. One that names such a count no longer, or
    /// comes with no body, is let be.
    pub(super) fn keeps_first(
        &mut self,
        id: &str,
        key: &str,
        theirs: &State,
        body: Option<&[u8]>,
    ) -> Vec<Say> {
        let Ok(ledger) = self.places.ledgers().look(id) else {
            return Vec::new();
        };
        let Some(body) = body.filter(|_| self.names_past(id, &ledger, key, theirs)) else {
            return Vec::new();
        };
        let kept = match self.kept_past(id, key, body) {
            Ok(kept) => kept,
            Err(error) => {
                said!(
                    "{} of {}, which {}, a worker given it only to read, holds under a \
                     count of this machine's own above the one held here and a change of \
                     its own, couldn't be kept here before this machine's copy is said \
                     over it, so nothing is counted and nothing said of it on this link, \
                     and it is asked for again as the next begins: {error}",
                    controls_escaped(key),
                    controls_escaped(id),
                    self.other
                );
                return Vec::new();
            }
        };
        let files = BTreeMap::from([(key.to_owned(), theirs.clone())]);
        let files = self.counted_past(id, &files, Some(&kept));
        if files.is_empty() {
            return Vec::new();
        }
        self.settle_over(id, key, &theirs.version);
        let quest = id.to_owned();
        vec![Say::Holds { quest, files }]
    }

    /// Writes `body`, a worker's copy of file `key` of quest `id`,
    /// through to the disk under mycelium's folder of what was, and
    /// answers where: beside the files of the quest that went at
    /// another machine's word, in a lot of its own named by the
    /// second, under `counted-past/` and the worker's name. It is
    /// written as it would land in the record here, each place
    /// under a home folder under this machine's ([`local`]), so it
    /// reads against this machine's own copy. It is synced through
    /// what wrote it, under the name it was made by, and no folder
    /// is: a folder's sync writes down names other writers gave
    /// files they never synced. What is kept of the quest is then
    /// held to its size, the oldest lots going first and never this
    /// one ([`Deleted::hold_kept`]). Refused for a worker or a file
    /// whose name is no plain one, and where a copy is kept under
    /// that name within the second; one that can't be written whole
    /// is taken away again.
    fn kept_past(&self, id: &str, key: &str, body: &[u8]) -> io::Result<PathBuf> {
        let plain = |path: &str| {
            let mut names = Path::new(path).components();
            !path.is_empty() && names.all(|name| matches!(name, Component::Normal(_)))
        };
        if !plain(key) || !plain(&self.other) || self.other.contains('/') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the worker's name or the file's is no plain one",
            ));
        }
        let mut lot = Deleted::default();
        let root = self.places.state.join("before-share");
        let under = lot.kept_under(&root, id).join("counted-past");
        let kept = under.join(&self.other).join(key);
        std::fs::create_dir_all(kept.parent().unwrap_or(&under))?;
        let marked = shared_of(key).is_some_and(|shared| translates(&shared));
        let lands = if marked {
            local(body, &self.places.home)
        } else {
            body.to_vec()
        };
        let mut file = std::fs::File::create_new(&kept)?;
        let written = file.write_all(&lands).and_then(|()| file.sync_all());
        drop(file);
        if let Err(error) = written {
            let _ = std::fs::remove_file(&kept);
            return Err(error);
        }
        lot.kept = 1;
        lot.hold_kept(id);
        Ok(kept)
    }

    /// Whether this end has seen every change the other end, a worker,
    /// says it made itself of file `key` of quest `id`, which it says
    /// it holds at `theirs`: this end's version of the file, `ours`,
    /// holds them, or the version this end says its copy over does
    /// ([`Self::held_alike`]), which is kept only of a copy of this
    /// end's own.
    pub(super) fn seen_of_theirs(
        &self,
        (id, key): (&str, &str),
        ours: &Version,
        theirs: &Version,
    ) -> bool {
        let own = theirs.of(&self.other);
        let said = self.settled.versions.get(id);
        let said = said.and_then(|kept| kept.get(key));
        ours.holds(&own) || said.is_some_and(|said| said.holds(&own))
    }
}

/// Whether `theirs`, what a worker holds of a file, names a count of
/// the changes of `here`, this machine, above the one `ours` holds,
/// this machine's copy, under another hash than this machine's: a
/// copy this machine lost count of. Never a count past
/// [`COUNTED_TO`], nor of a file either end holds deleted or the
/// worker holds under what is no hash. Nor where the worker, `other`,
/// names a count of a third machine above the one `ours` holds: its
/// copy then carries a change this machine lacks, more than a count
/// it lost. The text this machine holds is taken as the newer since
/// only the count went back, never the file.
fn names_above(here: &str, other: &str, ours: &State, theirs: &State) -> bool {
    let said = theirs.version.count_of(here);
    let lacked = |machine: &str| {
        ![here, other].contains(&machine)
            && theirs.version.count_of(machine) > ours.version.count_of(machine)
    };
    theirs.hash.as_deref().is_some_and(is_hash)
        && ours.hash.is_some()
        && ours.hash != theirs.hash
        && said > ours.version.count_of(here)
        && said <= COUNTED_TO
        && !theirs.version.machines().any(lacked)
}

/// Whether the worker `other` holds, as `theirs`, a copy of file `key`
/// that this end sent it before the one it holds now
/// ([`Ledger::sent_since`]), under no change of its own past `said`,
/// the version this end said that copy over: its word of the copy
/// came as this end wrote the file again, and it wrote nothing. One
/// under a change of its own past `said` is its own return to those
/// bytes, and its writing as any is.
fn holds_one_sent(ledger: &Ledger, other: &str, key: &str, theirs: &State, said: &Version) -> bool {
    let ours = ledger.state_of(key);
    let sent = |hash: &String| ledger.sent_since(other, key, hash);
    ours.hash.is_some()
        && ours.hash != theirs.hash
        && theirs.hash.as_ref().is_some_and(sent)
        && said.holds(&theirs.version.of(other))
}

/// Whether the worker `other` holds, as `theirs`, bytes of file `key`
/// that are an earlier copy of this end's own, by this end's ledger
/// alone: the copy it last said it held ([`Ledger::built_on`]) or one
/// this end sent it since ([`Ledger::sent_since`]), where this end
/// holds another now under a version written apart from the worker's,
/// which the worker reads so too and takes neither. One this end's
/// version holds it reads as behind already, and one under a version
/// that holds this end's is the worker's return to those bytes over
/// this end's newer copy, its own change as any is. Written apart,
/// it holds nothing this end never held, whatever it wrote between.
fn holds_one_earlier(ledger: &Ledger, other: &str, key: &str, theirs: &State) -> bool {
    let ours = ledger.state_of(key);
    let Some(hash) = theirs.hash.as_deref() else {
        return false;
    };
    let sent = || ledger.sent_since(other, key, hash);
    ours.hash.as_deref().is_some_and(|ours| ours != hash)
        && ours.version.against(&theirs.version) == Standing::Apart
        && (ledger.built_on(other, key) == Some(hash) || sent())
}
