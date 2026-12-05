//! One end of a link's talk about shared quests: which it shares, what it
//! holds of each, and the files the other end lacks.
//!
//! Each end says which quests it shares, and the other starts sharing any
//! it doesn't: its own copy of that quest, if it has one, is moved aside
//! first, so the quest it then takes is the sharing machine's and nothing
//! it held is lost. Each end then says what it holds of each file, by
//! content and version, again whenever a scan finds a change, and asks for
//! each file the other holds newer. A file written on both ends apart is
//! settled by one end alone, the machine whose name sorts first, so the
//! two never both merge and chase each other's merges; the other takes
//! what it settled, which is newer than either.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use super::aside::{Filesystem, Mover, aside};
use super::clones::{Clone, Cloning};
use super::disk::{BESIDE_AT_MOST, Put};
use super::ended::{Processes, Removal, Users, take_away_keeping_aside};
use super::ledger::{
    Entry, Held, Ledger, Ledgers, Scan, Sight, clock, is_quest, key_of, lasting, shared_of,
};
use super::pieces::{PIECE, Pieces, Staged, is_hash};
use super::settle::{Merge, Settled, State, settle};
use super::tree::{Place, Quest, Shared, content, crosses, may_name};
use super::version::{Standing, Version};
use super::watch::Watch;
use super::{journey, log, readme};
use crate::gate::{self, Gates, Refused};
use crate::group::Group;
use crate::record::Intent;
use crate::wire::Draft;

/// Where this machine keeps quests, and mycelium's own folder.
#[derive(Debug, Clone)]
pub struct Places {
    /// The quest store: a folder a quest.
    pub quests: PathBuf,
    /// The quests' scratch folders: one a quest, by its id.
    pub scratch: PathBuf,
    /// The account's home folder.
    pub home: PathBuf,
    /// Mycelium's own folder, where the ledgers are kept and a quest's
    /// copy is moved aside to.
    pub state: PathBuf,
}

impl Places {
    /// Where `id`'s record is kept on this machine.
    #[must_use]
    pub fn record(&self, id: &str) -> PathBuf {
        self.quests.join(id)
    }

    /// Where `id` is kept on this machine: its record, and the folders of
    /// its scratch its ledger names, never the whole, since a scratch can
    /// hold gigabytes of clones and data no other machine needs.
    #[must_use]
    pub fn quest(&self, id: &str, ledger: &Ledger) -> Quest {
        let quest = Quest::new(self.record(id), self.home.clone());
        // An ended quest's record still crosses, so the other end learns it
        // ended, but its scratch is let be: concluding takes it away here.
        if self.ended(id) {
            return quest;
        }
        quest.sharing(self.scratch.join(id), ledger.scratch.clone())
    }

    /// Whether quest `id` has ended on this machine: its README says it
    /// concluded or was retired. A record waiting to move aside for the
    /// other end's copy isn't the shared quest's, so its README says
    /// nothing of whether the quest ended.
    #[must_use]
    pub fn ended(&self, id: &str) -> bool {
        fs::read_to_string(self.record(id).join("README.md")).is_ok_and(|readme| has_ended(&readme))
            && !self.ledgers().read(id).is_ok_and(|ledger| ledger.aside)
    }

    /// Whether file `shared` of quest `id` is within a git clone: a
    /// folder under its record, or a shared scratch folder or one under
    /// it, that holds `.git`, where a look's walk stops. A clone
    /// crosses as its remote and branch, so no look walks into one and
    /// no size rule counts its files, and none is sent for the asking.
    /// Asked only of a path that may cross ([`Quest::carries`]), whose
    /// names lead nowhere but under the quest's own folders.
    fn in_clone(&self, id: &str, shared: &Shared) -> bool {
        let Some((folders, _)) = shared.path.rsplit_once('/') else {
            return false;
        };
        let mut folder = match shared.place {
            Place::Record => self.record(id),
            Place::Scratch => self.scratch.join(id),
        };
        folders.split('/').any(|name| {
            folder.push(name);
            folder.join(".git").exists()
        })
    }

    /// Names `folder` of shared quest `id`'s scratch for sharing, refusing
    /// one that may not be named, isn't there, is a git clone, or is too
    /// heavy to cross, saying which.
    pub fn name_scratch(&self, id: &str, folder: &str) -> io::Result<()> {
        let refused = |why: String| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{folder} of {id}'s scratch can't be shared: {why}"),
            )
        };
        if !may_name(folder) {
            return Err(refused(
                "only a folder right in the scratch may be, and never tmp/, build output \
                 or a hidden one"
                    .to_owned(),
            ));
        }
        let at = self.scratch.join(id).join(folder);
        if !at.is_dir() {
            return Err(refused(format!("{} is no folder", at.display())));
        }
        if at.join(".git").exists() {
            // A clone crosses as its remote, so how much it holds is no
            // matter, but one that can't be made again from it is refused.
            if !Clone::read(&at).is_some_and(|clone| clone.may_clone()) {
                return Err(refused(
                    "it is a git clone with no origin another machine can clone from".to_owned(),
                ));
            }
            let mut held = self.ledgers().hold(id)?;
            held.ledger.scratch.insert(folder.to_owned());
            return held.keep();
        }
        let only = Quest::new(self.record(id), self.home.clone())
            .sharing(self.scratch.join(id), BTreeSet::from([folder.to_owned()]));
        let (mut files, mut bytes) = (0_u64, 0_u64);
        only.each_file(&mut |shared| {
            if shared.place != Place::Scratch {
                return Ok(());
            }
            let len = fs::metadata(only.path_of(&shared)?)?.len();
            if len > LARGEST_FILE {
                return Err(refused(format!(
                    "{} holds {len} bytes, more than the {LARGEST_FILE} a file may, since \
                     each is held whole once it lands",
                    shared.path
                )));
            }
            files += 1;
            bytes += len;
            if files > MOST_FILES || bytes > MOST_BYTES {
                return Err(refused(format!(
                    "it holds more than {MOST_FILES} files or {MOST_BYTES} bytes"
                )));
            }
            Ok(())
        })?;
        let mut held = self.ledgers().hold(id)?;
        held.ledger.scratch.insert(folder.to_owned());
        held.keep()
    }

    /// Gives quest `id` to worker `worker`, so it is served the quest over
    /// their link to read; a worker is otherwise given none of this
    /// machine's quests, and nothing it writes to one is taken back.
    ///
    /// # Errors
    ///
    /// When `id` isn't a quest's id or `worker` can't be a machine's name,
    /// so a mark is never written outside `given`, or when it can't be
    /// written.
    pub fn give(&self, worker: &str, id: &str) -> io::Result<()> {
        if !is_quest(id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{id} isn't a quest's id, so it can't be given"),
            ));
        }
        if !may_be_machine(worker) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{worker:?} can't be a machine's name, so nothing is given to it"),
            ));
        }
        let given = self.given_to(worker);
        fs::create_dir_all(&given)?;
        fs::write(given.join(id), "")
    }

    /// Whether quest `id` was given to worker `worker`.
    #[must_use]
    pub fn given(&self, worker: &str, id: &str) -> bool {
        is_quest(id) && self.given_to(worker).join(id).exists()
    }

    /// Takes quest `id` back from worker `worker`, so nothing more of it
    /// is sent there: each file it asks is judged against the gift as it
    /// comes, so a crossing already begun stops at its next piece. What
    /// it holds already stays there.
    ///
    /// # Errors
    ///
    /// When `id` isn't a quest's id or `worker` can't be a machine's name,
    /// or its mark can't be taken away.
    pub fn take_back(&self, worker: &str, id: &str) -> io::Result<()> {
        if !is_quest(id) || !may_be_machine(worker) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{id:?} can't be taken back from {worker:?}: name a quest and a machine"),
            ));
        }
        let given = fs::remove_file(self.given_to(worker).join(id));
        // What marks its handover as taken from that machine for a
        // carry ([`Self::take_for_a_carry`]) goes with it, whichever
        // of the two stood.
        let carry = self.carry_from(worker, id);
        let marked = fs::remove_file(carry.join(CARRY));
        // The folder holds another's mark too, so it goes only once
        // empty, and one that stays is let be.
        let _ = fs::remove_dir(&carry);
        [given, marked]
            .into_iter()
            .find(|taken| {
                taken
                    .as_ref()
                    .is_err_and(|error| error.kind() != io::ErrorKind::NotFound)
            })
            .unwrap_or(Ok(()))
    }

    /// Where what stands between this machine and `machine`, a worker as
    /// this one is, of quest `id` is marked.
    fn carry_from(&self, machine: &str, id: &str) -> PathBuf {
        self.state.join("siblings").join(machine).join(id)
    }

    /// Marks quest `id`'s handover as taken from `from`, a worker as this
    /// machine is, for a carry: over the two workers' own link this end
    /// takes what `from` holds under its own folder of the quest's
    /// handover, and nothing else of that quest or of any other. The
    /// mark is for the end that made this machine to ask for, never
    /// `from` itself, and stands until the quest is taken back from
    /// `from` ([`Self::take_back`]). Marked already, it stands as it is.
    ///
    /// # Errors
    ///
    /// When `id` isn't a quest's id or `from` can't be a machine's name,
    /// so a mark is never written outside the folder of such marks, or
    /// when it can't be written.
    pub fn take_for_a_carry(&self, from: &str, id: &str) -> io::Result<()> {
        if !is_quest(id) || !may_be_machine(from) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{id:?} can't be taken from {from:?} for a carry: name a quest and a machine"
                ),
            ));
        }
        let carry = self.carry_from(from, id);
        fs::create_dir_all(&carry)?;
        fs::write(carry.join(CARRY), "")
    }

    /// Whether quest `id`'s handover is taken from `from` for a carry
    /// ([`Self::take_for_a_carry`]): never where the names can't be a
    /// quest's and a machine's, so no mark is read outside their folder.
    ///
    /// # Errors
    ///
    /// When the mark can't be looked for.
    pub fn takes_carry(&self, from: &str, id: &str) -> io::Result<bool> {
        if !is_quest(id) || !may_be_machine(from) {
            return Ok(false);
        }
        self.carry_from(from, id).join(CARRY).try_exists()
    }

    /// Takes quest `id` back from every worker it was given to, to read
    /// or to write: one that ended is no worker's to be served, and
    /// opened and shared again it is no worker's to write until a person
    /// gives it again. Answers the workers it was taken from, and those
    /// whose gift of it couldn't be taken away, each with why, which
    /// stands. Only a folder under `given` named as a machine may be is
    /// a worker's, as [`Self::give`] makes no other; the rest is let be,
    /// and none is taken where `id` isn't a quest's id. A worker's
    /// folder that is a link is followed by what serves the worker
    /// ([`Self::given`]) and not here, so none leads out of `given`: a
    /// gift it holds stands and is among those answered as left, as is
    /// an entry of `given` that can't be read or told the kind of.
    #[must_use]
    pub fn take_back_from_all(&self, id: &str) -> (Vec<String>, Vec<String>) {
        let (mut taken, mut left) = (Vec::new(), Vec::new());
        if !is_quest(id) {
            return (taken, left);
        }
        let given = self.state.join("given");
        let workers = match fs::read_dir(&given) {
            Ok(workers) => workers,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return (taken, left),
            Err(error) => {
                left.push(format!("any worker ({}: {error})", given.display()));
                return (taken, left);
            }
        };
        for worker in workers {
            let worker = match worker {
                Ok(worker) => worker,
                Err(error) => {
                    left.push(format!("a worker ({}: {error})", given.display()));
                    continue;
                }
            };
            let Some(name) = worker.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !may_be_machine(&name) {
                continue;
            }
            // Read without following a link, so none leads out of `given`.
            match worker.file_type() {
                Ok(kind) if kind.is_dir() => {}
                Ok(kind) if kind.is_symlink() && self.given(&name, id) => {
                    left.push(format!(
                        "{name} (its folder under given is a link, which isn't followed)"
                    ));
                    continue;
                }
                Ok(_) => continue,
                Err(error) => {
                    left.push(format!("{name} ({error})"));
                    continue;
                }
            }
            match fs::remove_file(worker.path().join(id)) {
                Ok(()) => taken.push(name),
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => left.push(format!("{name} ({error})")),
            }
        }
        taken.sort();
        left.sort();
        (taken, left)
    }

    /// Gives quest `id` to worker `worker` to write as well as read, as
    /// [`Self::give`] gives it to read: what the worker writes of the
    /// quest's record comes home, each file only where built on this
    /// machine's copy and otherwise put beside it, never its harness log
    /// and never a deletion. It is given whole: the worker is sent the
    /// quest's scratch and each attachment as well, which a carry's
    /// session starts from, and a worker given a seat
    /// ([`Self::give_a_seat`]) is given the rest so, which the log
    /// says. Giving it again with
    /// [`Self::give`] takes the writing back; sharing it again with
    /// [`Self::offer_to`] doesn't.
    ///
    /// # Errors
    ///
    /// As [`Self::give`], or when the mark can't be written.
    pub fn give_to_write(&self, worker: &str, id: &str) -> io::Result<()> {
        // Given so already, its mark is left as it stands: written again
        // it would read for a moment as given only to read, and a link
        // looking then would drop all it asks of the worker.
        if may_be_machine(worker) && self.given_to_write(worker, id) {
            return Ok(());
        }
        // A seat's mark is written over where it stands, for the same
        // reason, and never without a word of it.
        if self.given_a_seat(worker, id) {
            fs::write(self.given_to(worker).join(id), WRITES)?;
            said!(
                "{id} is given to {worker} whole from now, where it was given a seat on \
                 it: it is sent the quest's scratch, its handover among it, and each \
                 attachment, as a worker given a quest to write is"
            );
            return Ok(());
        }
        self.give(worker, id)?;
        fs::write(self.given_to(worker).join(id), WRITES)
    }

    /// Whether quest `id` was given to worker `worker` to write, whole
    /// ([`Self::give_to_write`]): never of one given a seat on it
    /// ([`Self::given_a_seat`]), which writes its record all the same.
    #[must_use]
    pub fn given_to_write(&self, worker: &str, id: &str) -> bool {
        is_quest(id) && fs::read(self.given_to(worker).join(id)).is_ok_and(|mark| mark == WRITES)
    }

    /// Gives worker `worker` a seat on quest `id`: what it writes of the
    /// quest's record comes home as from one given it to write
    /// ([`Self::give_to_write`]), and it is sent what a worker given the
    /// quest only to read is, so nothing of its scratch unasked, its
    /// handover among it, and no attachment past [`READER_LARGEST`]
    /// ([`home_from_a_reader`]). A session seated on a room to work a
    /// quest writes its record and needs no carry's handover, which
    /// held 133 MB on 5 December. One given the quest to write whole
    /// stays given so, since a seat is less: only [`Self::give`]
    /// takes that writing back. Giving it again with [`Self::give`]
    /// takes the seat's writing back too; sharing it again with
    /// [`Self::offer_to`] doesn't.
    ///
    /// # Errors
    ///
    /// As [`Self::give`], or when the mark can't be written.
    pub fn give_a_seat(&self, worker: &str, id: &str) -> io::Result<()> {
        // Either mark is left as it stands, as a writer's is.
        let stands = self.given_a_seat(worker, id) || self.given_to_write(worker, id);
        if may_be_machine(worker) && stands {
            return Ok(());
        }
        self.give(worker, id)?;
        fs::write(self.given_to(worker).join(id), SEATED)
    }

    /// Whether worker `worker` was given a seat on quest `id`
    /// ([`Self::give_a_seat`]): never where `worker` can't be a
    /// machine's name, so no mark is read outside the gifts' folder.
    #[must_use]
    pub fn given_a_seat(&self, worker: &str, id: &str) -> bool {
        let mark = || fs::read(self.given_to(worker).join(id));
        may_be_machine(worker) && is_quest(id) && mark().is_ok_and(|mark| mark == SEATED)
    }

    /// Gives quest `id` to worker `worker` to read, as [`Self::give`]
    /// does, and its attachments whole with it: those past
    /// [`READER_LARGEST`], which a worker given a quest only to read
    /// is otherwise not sent ([`home_from_a_reader`]). The quest's
    /// scratch stays home from it all the same, and writing it was
    /// given is taken back, as [`Self::give`] takes it. Giving it
    /// again with [`Self::give`] takes the attachments back, which no
    /// command does yet of one given no writing; sharing it again
    /// with [`Self::offer_to`] doesn't.
    ///
    /// # Errors
    ///
    /// As [`Self::give`], or when the mark can't be written.
    pub fn give_attachments(&self, worker: &str, id: &str) -> io::Result<()> {
        // Given so already, its mark is left as it stands: written again
        // it would read for a moment as given none of them, and a link
        // looking then would leave home what it is owed.
        if self.given_attachments(worker, id) {
            return Ok(());
        }
        self.give(worker, id)?;
        fs::write(self.given_to(worker).join(id), ATTACHED)
    }

    /// Whether quest `id` was given to worker `worker` to read with its
    /// attachments whole ([`Self::give_attachments`]): never where
    /// `worker` can't be a machine's name, so no mark is read outside
    /// the gifts' folder.
    #[must_use]
    pub fn given_attachments(&self, worker: &str, id: &str) -> bool {
        let mark = || fs::read(self.given_to(worker).join(id));
        may_be_machine(worker) && is_quest(id) && mark().is_ok_and(|mark| mark == ATTACHED)
    }

    /// Takes up quest `id`, which worker `worker` began and this machine
    /// has no record and no ledger of, as a quest given to that worker to
    /// write ([`Self::give_to_write`]) and shared from here, so what the
    /// worker holds of its record comes as new files and it is served on
    /// as any quest here is; or says why it isn't taken up: one this
    /// machine knows ([`Self::knows`]), or one past the [`MOST_BEGUN`]
    /// that worker began that stand here. Each begun is marked in `begun`
    /// for good ([`Self::began`]), and the mark says it was taken up
    /// only once all of it is done.
    ///
    /// # Errors
    ///
    /// When `id` isn't a quest's id or `worker` can't be a machine's name,
    /// or a mark or the ledger can't be written: the mark left then says
    /// no more than that the worker began it, so the next try begins it
    /// again.
    pub fn begin_for(&self, worker: &str, id: &str) -> io::Result<Begun> {
        if !is_quest(id) || !may_be_machine(worker) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{id:?} can't be begun by {worker:?}: name a quest and a machine"),
            ));
        }
        let ledgers = self.ledgers();
        let begun = self.state.join("begun").join(worker);
        let since = std::time::SystemTime::now().checked_sub(BEGUN_STANDS);
        let mut standing = 0;
        for mark in fs::read_dir(&begun).into_iter().flatten().flatten() {
            let name = mark.file_name();
            let Some(quest) = name.to_str().filter(|quest| *quest != id) else {
                continue;
            };
            // One whose age can't be read stands, as the bound is for a
            // machine that may not be trusted.
            let new = mark
                .metadata()
                .and_then(|mark| mark.modified())
                .map_or(true, |at| since.is_none_or(|since| at > since));
            if new || ledgers.shares(quest) {
                standing += 1;
            }
        }
        if standing >= MOST_BEGUN {
            return Ok(Begun::Full);
        }
        // Known or not is read under the ledger's hold, so two workers
        // speaking of one quest at once don't both begin it.
        let held = ledgers.hold(id)?;
        if self.knows(worker, id) {
            return Ok(Begun::Known);
        }
        fs::create_dir_all(&begun)?;
        fs::write(begun.join(id), "")?;
        self.give_to_write(worker, id)?;
        held.keep()?;
        fs::write(begun.join(id), TAKEN_UP)?;
        Ok(Begun::Taken)
    }

    /// Whether quest `id` is one worker `worker` began, which this
    /// machine took up or tried to ([`Self::begin_for`]), shared here
    /// still or not.
    #[must_use]
    pub fn began(&self, worker: &str, id: &str) -> bool {
        is_quest(id)
            && may_be_machine(worker)
            && self.state.join("begun").join(worker).join(id).exists()
    }

    /// Whether any worker began quest `id` ([`Self::began`]). A mark
    /// that can't be looked at reads as none here, as it always has:
    /// [`Self::begun_read`] says so instead.
    #[must_use]
    pub fn begun(&self, id: &str) -> bool {
        self.begun_read(id).unwrap_or(false)
    }

    /// Whether any worker began quest `id`, for a reader that must
    /// not take a mark it couldn't look at as no mark: one found is
    /// the answer whatever else failed, and a name that isn't there,
    /// or that hangs from what is no folder, is no mark.
    ///
    /// # Errors
    ///
    /// When no mark was found and the workers' marks couldn't be
    /// listed, or one of them couldn't be looked at: the first such
    /// fault, saying what couldn't be looked at as it lies under this
    /// machine's state. That is the marks' folder or one worker's
    /// where the fault is its own, so it reads the same whichever
    /// quest was asked of, and a mark's own path only where its
    /// worker's folder can be looked into.
    pub fn begun_read(&self, id: &str) -> io::Result<bool> {
        let at = |path: &Path, error: &io::Error| {
            let path = path.strip_prefix(&self.state).unwrap_or(path);
            io::Error::new(error.kind(), format!("{}: {error}", path.display()))
        };
        let absent = |error: &io::Error| {
            matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            )
        };
        if !is_quest(id) {
            return Ok(false);
        }
        let begun = self.state.join("begun");
        let workers = match fs::read_dir(&begun) {
            Ok(workers) => workers,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(at(&begun, &error)),
        };
        let mut unread = None;
        for worker in workers {
            let folder = match worker {
                Ok(worker) => worker.path(),
                Err(error) => {
                    unread = unread.or_else(|| Some(at(&begun, &error)));
                    continue;
                }
            };
            let mark = folder.join(id);
            match fs::metadata(&mark) {
                Ok(_) => return Ok(true),
                Err(error) if absent(&error) => {}
                Err(error) => {
                    let looked_into = fs::metadata(folder.join(".")).is_ok();
                    let unlooked = if looked_into { &mark } else { &folder };
                    unread = unread.or_else(|| Some(at(unlooked, &error)));
                }
            }
        }
        unread.map_or(Ok(false), Err)
    }

    /// Whether quest `id` is one this machine knows, so none `worker`
    /// begins by naming it: one shared here, one whose record is here,
    /// one it gave that worker by a person's act, or one that worker
    /// began that was taken up whole, its mark kept for good, so one a
    /// person here took back, stopped and took away stays away.
    #[must_use]
    pub fn knows(&self, worker: &str, id: &str) -> bool {
        let mark = fs::read(self.state.join("begun").join(worker).join(id)).ok();
        self.ledgers().shares(id)
            || self.record(id).exists()
            || mark.as_deref().is_some_and(|mark| mark == TAKEN_UP)
            || (mark.is_none() && self.given(worker, id))
    }

    /// Where the quests given to `worker` are marked, one empty file each.
    fn given_to(&self, worker: &str) -> PathBuf {
        self.state.join("given").join(worker)
    }

    /// This machine's ledgers.
    #[must_use]
    pub fn ledgers(&self) -> Ledgers {
        Ledgers::in_state(&self.state)
    }

    /// Shares `quest`, which must be here to share, with each of the
    /// folders of its scratch named in `scratch`, and its [`HANDOVER`]
    /// whenever it is there, named or not, and the README alone of each
    /// quest above it on this machine ([`Self::above`]), so a session
    /// there can tell what orchestrates it; and says what is shared.
    ///
    /// # Errors
    ///
    /// When the quest isn't here, or a folder can't be shared.
    pub fn offer(&self, quest: &str, scratch: &[String]) -> io::Result<String> {
        let record = self.record(quest);
        let ledgers = self.ledgers();
        if !record.is_dir() {
            // Nothing here to share, but a person's stop of it is lifted
            // all the same, so a machine sharing it can bring it here:
            // no other command lifts one.
            let lifted = if ledgers.unshared(quest) {
                ledgers.kept_by_stop(quest)?;
                ledgers.lift_stop(quest)?;
                "; a person's stop of it here is lifted, so a machine sharing it brings what \
                 it says it holds of it"
            } else {
                ""
            };
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "{quest} isn't on this machine: {} holds nothing{lifted}",
                    record.display()
                ),
            ));
        }
        {
            // Shared on its own, it no longer stops with the quests under it.
            // Whether its record waits is read under the same hold, so a
            // share heard from another machine meanwhile can't slip between.
            let mut held = ledgers.hold(quest)?;
            waits(quest, &held.ledger)?;
            // Shared by name, a person's stop of it is lifted, under the
            // hold a share heard from another machine judges it under;
            // never one above it, shared below for its README alone.
            // It starts again from the ledger the stop kept, less what
            // was taken away here since, but its README from what its
            // share last stopped at: shared since as a quest above, its
            // README moved on past what the mark holds. The mark is
            // lifted only once that ledger is kept, under the same hold:
            // a keep that fails leaves the mark and what it holds, and
            // one cut short between the two leaves both, which a link's
            // next look ends as a stop cut short, the mark holding the
            // ledger from then.
            let kept = ledgers.kept_by_stop(quest)?;
            ledgers.start_from_stopped(quest, &mut held.ledger, self.has_readme(quest));
            if let Some(kept) = kept {
                let was = self.quest(quest, &kept);
                let here = |key: &str| {
                    let seen = shared_of(key).map(|shared| was.seen_of(&shared));
                    matches!(seen, Some(Ok(Some(_))))
                };
                held.ledger.resume(kept, here);
            }
            held.ledger.above = false;
            held.keep_anew()?;
            ledgers.lift_stop(quest)?;
        }
        let handover = (self.scratch.join(quest).join(HANDOVER).is_dir()
            && !scratch.iter().any(|folder| folder == HANDOVER))
        .then(|| HANDOVER.to_owned());
        for folder in scratch.iter().chain(&handover) {
            self.name_scratch(quest, folder)?;
        }
        let above = self.above(quest);
        // A parent shared only for the quests under it stops once none is.
        for parent in &above {
            let new = !ledgers.shares(parent);
            let mut held = ledgers.hold(parent)?;
            held.ledger.above |= new;
            if new {
                ledgers.start_from_stopped(parent, &mut held.ledger, self.has_readme(parent));
            }
            held.keep()?;
        }
        let folders = ledgers.hold(quest)?.ledger.scratch;
        // A worker given the quest only to read is sent none of its
        // scratch, so a share that lists some doesn't say that every
        // link carries all of it.
        let reader = if folders.is_empty() {
            ""
        } else {
            ", a worker given it only to read being sent none of its scratch unasked"
        };
        let with = if folders.is_empty() {
            "none of its scratch".to_owned()
        } else {
            let names: Vec<String> = folders.into_iter().collect();
            format!("its scratch's {}", names.join(", "))
        };
        let with = if above.is_empty() {
            with
        } else {
            format!("{with}, and the READMEs of {}", above.join(", "))
        };
        Ok(format!(
            "{quest} is shared, with {with}; each link carries it from its next look{reader}"
        ))
    }

    /// Whether `quest` may be shared from here, as [`Self::offer`] would
    /// refuse it, asked before anything that can't be taken back.
    ///
    /// # Errors
    ///
    /// When its record waits for another machine's copy, or its ledger
    /// can't be read.
    pub fn shareable(&self, quest: &str) -> io::Result<()> {
        match self.ledgers().read(quest) {
            Ok(ledger) => waits(quest, &ledger),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Shares `quest` as [`Self::offer`] does, asked for machine `to`,
    /// and gives it to `to`, so a worker there is served it; nothing
    /// above it is given, so a worker is served the quest alone. One
    /// given it to write already ([`Self::give_to_write`]) stays given
    /// so: a share that says nothing of writing takes none back, as a
    /// room's start shares the quests above its lanes' with no word of
    /// it, to a room where a seat may write one. So does one given its
    /// attachments whole ([`Self::give_attachments`]), which a share
    /// that says nothing of them takes back no more than it does
    /// writing, and one given a seat on it ([`Self::give_a_seat`]).
    ///
    /// # Errors
    ///
    /// As [`Self::offer`], or when the gift can't be marked.
    pub fn offer_to(&self, to: &str, quest: &str, scratch: &[String]) -> io::Result<String> {
        let said = self.offer(quest, scratch)?;
        let writes = |to: &str| self.given_to_write(to, quest) || self.given_a_seat(to, quest);
        let stands = |to: &str| writes(to) || self.given_attachments(to, quest);
        if may_be_machine(to) && stands(to) {
            return Ok(said);
        }
        self.give(to, quest).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "{quest} is shared with this machine's links, but it couldn't be given \
                     to {to}, so a worker there isn't served it: {error}"
                ),
            )
        })?;
        Ok(said)
    }

    /// Whether quest `id`'s README is on this machine, as far as can be
    /// told: only one known to be gone is no README.
    fn has_readme(&self, id: &str) -> bool {
        let readme = self.record(id).join("README.md");
        !matches!(fs::symlink_metadata(readme), Err(error) if error.kind() == io::ErrorKind::NotFound)
    }

    /// The quests above `id` whose records are on this machine, nearest
    /// first, each its README's front matter's `parent`, stopping at one
    /// not here or named twice.
    #[must_use]
    pub fn above(&self, id: &str) -> Vec<String> {
        self.above_read(id).0
    }

    /// The quests above `id` as [`Self::above`] gives them, and, where
    /// the walk ended at a README that is there and couldn't be read
    /// for the quest it names, that README's quest and why: the
    /// walk's own read, so a reader that says why says what ended it.
    #[must_use]
    pub fn above_read(&self, id: &str) -> (Vec<String>, Option<(String, io::Error)>) {
        let mut above: Vec<String> = Vec::new();
        let mut at = id.to_owned();
        while above.len() < MOST_NESTED {
            let readme = match fs::read_to_string(self.record(&at).join("README.md")) {
                Ok(readme) => readme,
                Err(error) if error.kind() == io::ErrorKind::NotFound => break,
                Err(error) => return (above, Some((at, error))),
            };
            let Some(parent) = parent(&readme).filter(|parent| {
                is_quest(parent)
                    && parent != id
                    && !above.contains(parent)
                    && self.record(parent).is_dir()
            }) else {
                break;
            };
            above.push(parent.clone());
            at = parent;
        }
        (above, None)
    }

    /// Whether `id` may be above `quest`, as their READMEs' `parent`s say:
    /// one named counts before its own record reaches this machine, and a
    /// README of a `shared` quest that hasn't arrived yet may name it, as
    /// a quest's README may land before its parent's.
    fn may_name_above(&self, quest: &str, id: &str, shared: &BTreeSet<String>) -> bool {
        let ledgers = self.ledgers();
        let mut at = quest.to_owned();
        for _ in 0..MOST_NESTED {
            // A record waiting for another machine's copy is none of the
            // shared quest's, so it counts as not arrived.
            let waiting = ledgers.read(&at).is_ok_and(|ledger| ledger.aside);
            let read = (!waiting)
                .then(|| fs::read_to_string(self.record(&at).join("README.md")).ok())
                .flatten();
            let Some(readme) = read else {
                return shared.contains(&at);
            };
            let Some(parent) = parent(&readme).filter(|parent| is_quest(parent)) else {
                return false;
            };
            if parent == id {
                return true;
            }
            at = parent;
        }
        false
    }

    /// The group the sessions on quest `id` hear, named by the short ids of
    /// the quests above it, outermost first, as the mesh names it: a group
    /// is heard by its own and its parents' names, never a part of one.
    #[must_use]
    pub fn group(&self, id: &str) -> Option<Group> {
        let mut shorts = Vec::new();
        let mut quest = Some(id.to_owned());
        while let Some(at) = quest {
            // A parent named twice is a loop no quest store should hold.
            if shorts.len() > MOST_NESTED {
                return None;
            }
            shorts.push(at.rsplit('-').next()?.to_lowercase());
            let readme = fs::read_to_string(self.quests.join(&at).join("README.md")).ok()?;
            quest = parent(&readme);
        }
        shorts.reverse();
        Group::new(format!("quest.{}", shorts.join("."))).ok()
    }
}

/// The folder of a quest's scratch a carry or a spawn leaves for the
/// machine it goes to, shared whenever it is there.
pub const HANDOVER: &str = "handover";

/// The name of the mark saying a quest's handover is taken from a
/// worker for a carry ([`Places::take_for_a_carry`]).
const CARRY: &str = "carry";

/// The most files a scratch folder named for sharing may hold, so a
/// folder of bulk data isn't named by mistake.
const MOST_FILES: u64 = 10_000;
/// The most bytes a scratch folder named for sharing may hold: room for a
/// carry's handover of several long sessions at once.
const MOST_BYTES: u64 = 4 << 30;
/// The largest file a scratch folder named for sharing may hold: a file
/// crosses in pieces, but is held whole once it lands, to be settled.
/// A session that has run for days writes a file of hundreds of
/// megabytes, and its quest can't move without it, so this is past the
/// largest seen (360 MB, on 23 November) with room to grow.
const LARGEST_FILE: u64 = 512 << 20;

/// How many quests deep a quest may sit under others.
const MOST_NESTED: usize = 16;

/// What a quest's mark under `given` holds when it was given to its
/// worker to write as well as read ([`Places::give_to_write`]).
const WRITES: &[u8] = b"write\n";

/// What a quest's mark under `given` holds when it was given to its
/// worker to read with its attachments whole
/// ([`Places::give_attachments`]).
const ATTACHED: &[u8] = b"attachments\n";

/// What a quest's mark under `given` holds when its worker was given
/// a seat on it ([`Places::give_a_seat`]).
const SEATED: &[u8] = b"seat\n";

/// How many files of a worker's may be staged here in pieces before
/// each no ask awaits now is dropped ([`Exchange::room_for`]): two
/// quests' turns of what it wrote. A crossing that ended unfinished
/// leaves its pieces for a link made again to ask on from, for
/// [`STAGED_FOR`], so without a bound a worker that never finishes
/// one could fill this machine's disk. The bound drops those an
/// earlier link left too, where no ask of this link awaits them
/// yet, and a file so dropped is asked from its start.
const WORKER_CROSSINGS: usize = 16;

/// What became of a quest a worker began ([`Places::begin_for`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Begun {
    /// Taken up: given to the worker to write, and shared from here.
    Taken,
    /// This machine knows the quest, so the worker didn't begin it.
    Known,
    /// The worker began [`MOST_BEGUN`] that stand here still.
    Full,
}

/// The most quests one worker began that stand here at once
/// ([`Places::begin_for`]): a worker runs on a machine others may
/// administer, so how many quests its word alone makes here has a bound.
/// One stands while this machine shares it, and for [`BEGUN_STANDS`]
/// after it was begun.
const MOST_BEGUN: usize = 64;

/// What a quest's mark under `begun` holds once the quest was taken up
/// whole ([`Places::begin_for`]): given to its worker to write, and
/// shared. One that holds less is of a begin that failed part way.
const TAKEN_UP: &[u8] = b"taken\n";

/// The most quests a worker names on one link that are kept to tell one
/// new to the link from one it named before ([`Exchange::begin_theirs`]):
/// past them none more is begun on that link.
const MOST_NAMED: usize = 1024;

/// The most quests kept as ones the other end named on this link and
/// names no longer ([`Exchange::unnamed`]): the ids are its word, so how
/// many are kept has a bound. Past them the one stopped longest ago is
/// kept no more, and is asked of as a quest it never named is, each ask
/// lapsing unanswered: a Holds said before a stop comes within the
/// outbox's drain of it, so the newest are the ones still to come.
const MOST_UNNAMED: usize = 1024;

/// What is kept of a quest the other end named on this link and names
/// no longer ([`Unnamed`]).
#[derive(Debug, Clone, Copy)]
struct Stopped {
    /// Which of the times the other end stopped naming quests this one
    /// went with, counted from the first on this link.
    stop: u64,
    /// Whether the log was told that asks of it were let go.
    told: bool,
}

/// The quests a Shares of the other end's named on a link and its last
/// names no longer, at most [`MOST_UNNAMED`] ([`Exchange::unnamed`]).
#[derive(Debug, Default)]
struct Unnamed {
    /// Each quest kept.
    quests: BTreeMap<String, Stopped>,
    /// How many times the other end stopped naming quests on the link.
    stops: u64,
    /// Whether more were stopped on the link than are kept.
    full: bool,
}

impl Unnamed {
    /// Whether `quest` is kept as named no longer.
    fn holds(&self, quest: &str) -> bool {
        self.quests.contains_key(quest)
    }

    /// Forgets each quest the other end names again, as `named`.
    fn named(&mut self, named: &BTreeSet<String>) {
        self.quests.retain(|quest, _| !named.contains(quest));
    }

    /// Keeps each of `stopped`, which the other end stopped naming
    /// together, letting go the one stopped longest ago for each past
    /// the bound, the first by id of those stopped together. Returns
    /// whether this was the first on the link to reach the bound.
    fn stopped(&mut self, stopped: Vec<String>) -> bool {
        if stopped.is_empty() {
            return false;
        }
        let was_full = self.full;
        self.stops = self.stops.saturating_add(1);
        let kept = Stopped {
            stop: self.stops,
            told: false,
        };
        for quest in stopped {
            if self.quests.len() >= MOST_UNNAMED && !self.quests.contains_key(&quest) {
                let oldest = self.quests.iter().min_by_key(|(_, kept)| kept.stop);
                if let Some(oldest) = oldest.map(|(quest, _)| quest.clone()) {
                    self.quests.remove(&oldest);
                }
                self.full = true;
            }
            self.quests.entry(quest).or_insert(kept);
        }
        self.full && !was_full
    }

    /// Whether the log is yet to be told that asks of `quest` were let
    /// go, which this takes as told.
    fn tells(&mut self, quest: &str) -> bool {
        self.quests
            .get_mut(quest)
            .is_some_and(|kept| !std::mem::replace(&mut kept.told, true))
    }
}

/// How long a quest a worker began stands, shared here still or not
/// ([`MOST_BEGUN`]): a quest whose README says it ended is shared here no
/// longer within a look, so without this a worker ending each it began
/// would begin any number.
const BEGUN_STANDS: Duration = Duration::from_secs(24 * 60 * 60);

/// The largest file a worker given a quest to write may send of it, in
/// bytes: a quest's record is words, and a worker is held to what this
/// machine asks of it. No scratch file larger is sent to a worker
/// either, but one a carry names ([`too_large_for_worker`]).
pub(super) const WORKER_LARGEST: u64 = 16 << 20;

/// The largest file sent whole, in its own bytes: one sent whole is one
/// line on the link, read, hashed and encoded before it goes, so a
/// file of [`LARGEST_FILE`] would be a line of some 683 MiB. Only an
/// end older than pieces asks for one whole, and it is sent none
/// larger. As a line this is under 45 MiB but for the file's state,
/// which is as long as the machines its version names, and the most a
/// link's line may be is to be held over that (a lend's largest body
/// is 32 MiB too).
pub(crate) const WHOLE_LARGEST: u64 = 32 << 20;

/// How many files refused whole a link's log is told of at most
/// ([`Exchange::refuse_whole`]), so an end asking for one file under
/// many names, as a disk that folds case lets it, fills no log.
const WHOLE_REFUSED_SAID: usize = 16;

/// The largest attachment a worker given a quest only to read is
/// waited on for, in bytes ([`home_from_a_reader`]): a brief, a rows
/// file or a map is well under it, and a gallery's images are over.
pub(super) const READER_LARGEST: u64 = 256 << 10;

/// The longest done file of a carry read for what it names, in bytes.
const DONE_LARGEST: u64 = 1 << 20;

/// The longest mark of a carry's start read for where it started, in
/// bytes: a session's id, a machine's name and a hash, each a line.
const STARTED_LARGEST: u64 = 1 << 10;

/// What the mark a carry's start leaves beside a done file ends with,
/// after its session's id, as PROTOCOL.md names it and a carry writes
/// it.
const STARTED: &str = ".started";

/// The most gates' files a worker sent on one link that are kept until a
/// look enters that it holds them ([`Exchange::sent_held`]): each look
/// of a quest empties what it found of it, so this bounds what a worker
/// keeps here by sending files a look can't find, or by saying it holds
/// one that no look finds ([`Exchange::sent_before`]).
const SENT_KEPT: usize = 64;

/// The most a worker given a quest to write may write of its record in
/// all, in bytes, each file counted as [`WRITTEN_AT_LEAST`] or more:
/// the bound on one file bounds none of how many it writes, so without
/// it a worker fills this machine's disk a file at a time.
const WORKER_IN_ALL: u64 = 1 << 30;

/// The least a file a worker wrote counts for toward [`WORKER_IN_ALL`],
/// in bytes, and what each folder its path names counts for beside,
/// so a worker writes no files or folders without number by writing
/// empty ones ([`counted`]).
const WRITTEN_AT_LEAST: u64 = 4 << 10;

/// The longest name, in bytes, a file or a folder may have in a path a
/// worker writes, and [`WORKER_PATH`] the longest such path in all:
/// short of what a disk takes with room for the names files are staged
/// and put beside under, so a write never fails for its path's length
/// once the folders it names are made, which nothing would then count.
const WORKER_NAME: usize = 128;

/// The longest path, in bytes, a worker may write under a record: half
/// the 1,024 a Mac takes of a whole path, the least of any disk a node
/// runs on, which leaves the record's own path and a staged name the
/// other half.
const WORKER_PATH: usize = 512;

/// Whether `path` is longer than a worker may write: in all, past
/// [`WORKER_PATH`], or in any one name, past [`WORKER_NAME`].
fn too_long(path: &str) -> bool {
    path.len() > WORKER_PATH || path.split('/').any(|name| name.len() > WORKER_NAME)
}

/// What a file a worker wrote at `path` of a record, `len` bytes on
/// this disk, counts for toward [`WORKER_IN_ALL`]: its length, or
/// [`WRITTEN_AT_LEAST`] if more, and as much again for each folder its
/// path names, which writing it may have made. A folder is counted with
/// every file in it, so what is counted is never less than what the
/// worker had this disk hold.
fn counted(path: &str, len: u64) -> u64 {
    let folders = u64::try_from(path.matches('/').count()).unwrap_or(u64::MAX);
    len.max(WRITTEN_AT_LEAST)
        .saturating_add(WRITTEN_AT_LEAST.saturating_mul(folders))
}

/// The most scratch files a worker asks for by name on one link
/// ([`Say::Name`]) that are kept, each sent it whatever its size: a
/// session there names the few it needs, and one past them is refused
/// until the link is made again.
const NAMED_KEPT: usize = 16;

/// The longest either copy of a README may be, in bytes, for a worker's
/// to be merged with this machine's: each session and tree of one copy
/// is looked for among the other's, so a README of many thousands would
/// hold the quest's ledger for as long as a worker cared to make it. The
/// longest README here is a third of it; one past it isn't merged, and
/// settles as any file written apart does ([`appended`]).
const WORKER_README_MERGED: usize = 1 << 18;

/// The most machines a version a worker said may name, and the longest
/// name among them in bytes, for this end to say its own over it
/// ([`Exchange::settle_over`]): a worker names what it likes, and one
/// kept for each file of a quest would otherwise have no bound.
const SAID_OVER: (usize, usize) = (16, 255);

/// The quest a README's front matter names as its parent, if any.
fn parent(readme: &str) -> Option<String> {
    let front = readme.strip_prefix("---\n")?.split("\n---").next()?;
    let parent = front
        .lines()
        .find_map(|line| line.strip_prefix("parent:"))?
        .trim()
        .trim_matches(['"', '\'']);
    (!parent.is_empty() && parent != "null" && parent != "~").then(|| parent.to_owned())
}

/// What one end says to the other about shared quests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Say {
    /// Every quest this end shares.
    Shares {
        /// Their ids.
        quests: Vec<String>,
        /// The folders of each quest's scratch that are shared, by the
        /// quest's id; an end older than this names none.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        scratch: BTreeMap<String, BTreeSet<String>>,
        /// The git clones in those folders, by each one's path in the
        /// scratch, by the quest's id; an end older than this names none.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        clones: BTreeMap<String, BTreeMap<String, Clone>>,
        /// Those of the quests that have ended at this end; an end older
        /// than this names none.
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        ended: BTreeSet<String>,
        /// Those of the quests this end shares only as quests above others
        /// it shares; an end older than this names none.
        #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
        above: BTreeSet<String>,
    },
    /// What this end holds of some of a quest's files.
    Holds {
        /// The quest's id.
        quest: String,
        /// Each file's state, by its key.
        files: BTreeMap<String, State>,
    },
    /// Asks for a file.
    Want {
        /// The quest's id.
        quest: String,
        /// The file's key.
        file: String,
        /// Where in it to go on from, for a file crossing in pieces; an end
        /// older than pieces names none, and is sent the file whole, but
        /// a worker one over [`WORKER_LARGEST`] from its first piece,
        /// and any other end none over [`WHOLE_LARGEST`]
        /// ([`Exchange::refuse_whole`]); one found over that only once
        /// read is sent whole to neither.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<u64>,
    },
    /// Asks by name for a file of a quest's scratch withheld for its
    /// size, as a worker is sent none past [`WORKER_LARGEST`] that no
    /// carry names: the end hearing it says the file at its next look
    /// and sends it when asked, for as long as the link stands. An end
    /// older than this reads none, and withholds the file as before.
    Name {
        /// The quest's id.
        quest: String,
        /// The file's key.
        file: String,
    },
    /// A piece of a file larger than one, as it crosses ([`pieces`]).
    Piece {
        /// The quest's id.
        quest: String,
        /// The file's key.
        file: String,
        /// Its state on the end that sent it.
        state: State,
        /// Where in the file the piece begins.
        at: u64,
        /// How long the whole file is.
        len: u64,
        /// What the piece holds, in base64.
        body: String,
        /// Who may read, write and run the file.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mode: Option<u32>,
    },
    /// A file, as it crosses.
    File {
        /// The quest's id.
        quest: String,
        /// The file's key.
        file: String,
        /// Its state on the end that sent it.
        state: State,
        /// What it holds, in base64, or `None` once deleted.
        body: Option<String>,
        /// Who may read, write and run it, as its mode's permission bits;
        /// an end older than this names none, and the file keeps its own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mode: Option<u32>,
    },
}

impl Say {
    /// The quest this says something of, or `None` for a Shares, which
    /// speaks of every quest.
    pub(crate) fn quest(&self) -> Option<&str> {
        match self {
            Self::Shares { .. } => None,
            Self::Holds { quest, .. }
            | Self::Want { quest, .. }
            | Self::Name { quest, .. }
            | Self::Piece { quest, .. }
            | Self::File { quest, .. } => Some(quest),
        }
    }
}

/// The most a Holds a look says holds of a quest's files, as the bytes
/// their keys and states are written in: a Holds is one line on the
/// link, and one naming every file of a quest said anew grew with the
/// quest, 64 MiB at some 160,000 files. A file whose key and state
/// alone are longer is said in a Holds of its own. The most a link's
/// line may be is to be held well over this, since only what a look
/// says of a quest is cut so: a state grows as a worker's settled
/// version is joined into it after ([`Exchange::over_theirs`]), and
/// the Holds an end answers one heard with, naming the deletions it
/// took, is as long as what it heard, and as all it kept of the quest
/// where it kept several to hear as one ([`Exchange::keep_back`]).
pub(crate) const HOLDS_LARGEST: usize = 4 << 20;

/// How many bytes `value` is written in on the link, or more than any
/// line holds where it can't be written.
fn written_in<T: Serialize>(value: &T) -> usize {
    serde_json::to_string(value).map_or(usize::MAX, |text| text.len())
}

/// The Holds that say `files` of quest `id`: one where they are
/// written in [`HOLDS_LARGEST`] bytes or fewer, as nearly every quest's
/// are, and where they aren't, as many as hold that many each. A Holds
/// names only some of a quest's files by its nature, each look's
/// naming those that changed, so the end hearing several takes each
/// as it takes any. The README is in the first, put there whatever
/// sorts before it, as its journey does and may be long enough to
/// fill a Holds: an end where
/// the quest ended, taking it up again, judges it by the README of
/// the Holds it hears ([`Exchange::brings_back`]), and once the first
/// has it taken up the rest are heard as of a quest shared there;
/// where it brings none back, the rest bring none either, and say
/// nothing more of it ([`Exchange::take_up`]). None to say is still
/// one Holds, as a quest said anew with nothing in it is.
fn holds_of(id: &str, mut files: BTreeMap<String, State>) -> Vec<Say> {
    let said = |files| Say::Holds {
        quest: id.to_owned(),
        files,
    };
    let mut holds = Vec::new();
    let mut next = BTreeMap::new();
    // The braces the files are written within, less the comma the
    // last file has none of.
    let mut held = 1_usize;
    let readme = files.remove_entry(README);
    for (key, state) in readme.into_iter().chain(files) {
        // Each is written with a colon between and a comma after.
        let more = written_in(&key)
            .saturating_add(written_in(&state))
            .saturating_add(2);
        if !next.is_empty() && held.saturating_add(more) > HOLDS_LARGEST {
            holds.push(said(std::mem::take(&mut next)));
            held = 1;
        }
        held = held.saturating_add(more);
        next.insert(key, state);
    }
    holds.push(said(next));
    holds
}

/// What of a file is sent as it is asked for.
enum Body {
    /// All of it, or `None` where it is gone.
    Whole(Option<Vec<u8>>),
    /// Its piece at `at` of a file `len` long, crossing in pieces.
    Piece { piece: Vec<u8>, at: u64, len: u64 },
}

impl Body {
    /// How long this is, if it is a whole file past [`WHOLE_LARGEST`],
    /// which none is sent as.
    fn whole_over(&self) -> Option<u64> {
        let Self::Whole(Some(bytes)) = self else {
            return None;
        };
        let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        (len > WHOLE_LARGEST).then_some(len)
    }

    /// What is said of file `key` of quest `id` at `state` to send this
    /// of it, with who may read, write and run it as `mode` says.
    fn said(self, id: &str, key: &str, state: State, mode: Option<u32>) -> Say {
        let (quest, file) = (id.to_owned(), key.to_owned());
        match self {
            Self::Piece { piece, at, len } => Say::Piece {
                quest,
                file,
                state,
                at,
                len,
                body: STANDARD.encode(piece),
                mode,
            },
            Self::Whole(body) => Say::File {
                quest,
                file,
                state,
                body: body.map(|bytes| STANDARD.encode(bytes)),
                mode,
            },
        }
    }
}

/// What of `quest`'s `shared` file is sent for an ask from `at`: a file
/// of one piece crosses whole, as does one asked by an end older than
/// pieces, naming none.
fn body_at(quest: &Quest, shared: &Shared, at: Option<u64>) -> io::Result<Body> {
    let Some(at) = at else {
        return Ok(Body::Whole(quest.read(shared)?));
    };
    Ok(match quest.read_piece(shared, at)? {
        Some((piece, len)) if at > 0 || len > PIECE => Body::Piece { piece, at, len },
        whole => Body::Whole(whole.map(|(piece, _)| piece)),
    })
}

/// A hash the other end said of a file whose copy didn't hold it.
struct Doubt {
    /// The hash it said.
    hash: String,
    /// Whether a second copy came off it, so it is asked no more.
    twice: bool,
}

/// This end's part in the talk.
pub struct Exchange {
    places: Places,
    machine: String,
    other: String,
    /// The quests last said to be shared, with the folders of each one's
    /// scratch and the clones in them.
    told: BTreeMap<String, Told>,
    /// What the quests' sessions should hear, not yet said.
    findings: Vec<Draft>,
    /// The large files crossing from the other end, a piece at a time.
    pieces: Pieces,
    /// What an earlier link left staged of files this one hasn't asked
    /// yet: the hash each is staged under, by the file's name
    /// ([`Pieces::name_of`]). One the other end still says under that
    /// hash is asked on from where it stopped ([`Self::ask_more`]).
    left: BTreeMap<String, String>,
    /// The shared scratch folders, watched so a look walks only those that
    /// changed.
    watch: Watch,
    /// The files of each quest found changed other than by a look, which
    /// the next look says.
    unsaid: BTreeMap<String, BTreeSet<String>>,
    /// The scratch files of each quest withheld from the other end, a
    /// worker, for their size, each with what was said of the done files
    /// beside it, so it is said once, and said to the worker once a
    /// carry names it ([`Self::withholds_large`]).
    too_large: BTreeMap<String, BTreeMap<String, Withheld>>,
    /// The files of each quest that stay home from the other end, a
    /// worker given the quest only to read ([`Self::leaves_home`]), so
    /// the log says once how many do for as long as this link says the
    /// quest so, and each is said once the quest is given it to write.
    home: BTreeMap<String, Home>,
    /// The gates' files of each quest the other end, a worker, sent here
    /// on this link, or says it holds of those it sent on one before
    /// ([`Self::sent_before`]), each with its hash, until a look finds
    /// one, and enters that the worker holds it where it is as it was
    /// sent ([`Self::sent_held`]): at most [`SENT_KEPT`], one past them
    /// judged when the worker says what it holds again.
    sent_here: BTreeMap<String, BTreeMap<String, String>>,
    /// The scratch files of each quest the other end, a worker, asked
    /// for by name on this link ([`Self::hear_name`]), which it is sent
    /// whatever their size: at most [`NAMED_KEPT`] in all.
    by_name: BTreeMap<String, BTreeSet<String>>,
    /// How many asks by name this link refused and said so, so a worker
    /// naming without end fills no log: no more than [`NAMED_KEPT`].
    named_refused: usize,
    /// Each shared quest's ledger as this link's last look found it, so the
    /// next says what another link, a take or a share moved since
    /// ([`Self::moved_since_looked`]).
    looked_at: BTreeMap<String, Arc<Ledger>>,
    /// The clones being made of those the other end holds.
    cloning: Cloning,
    /// The quests the other end last said it shares, and those ended there,
    /// once it has said.
    theirs: Option<Theirs>,
    /// The files asked of the other end and not yet taken, by quest and
    /// file, with when each was last asked.
    wanted: BTreeMap<(String, String), Instant>,
    /// The files this end lacks and hasn't asked for yet, by quest, each
    /// asked in its turn ([`Self::ask_more`]).
    to_want: BTreeMap<String, BTreeSet<String>>,
    /// How many pieces of each file crossing in pieces are kept asked at
    /// once, from its first piece on ([`Self::ahead_of`]): none yet of
    /// one asked on from where an earlier link left it, whose next
    /// piece is counted as a first is.
    ahead: BTreeMap<(String, String), u64>,
    /// The files asked of the other end that went unanswered, by quest
    /// and file, still waited on but no longer holding a turn.
    unanswered: BTreeSet<(String, String)>,
    /// When the other end last answered an ask of this end's, with a file
    /// or a piece of one: no ask gives its turn up until
    /// [`ANSWERED_WITHIN`] after it.
    answered: Option<Instant>,
    /// The files a worker said again while each was asked, nothing of it
    /// crossing under another hash ([`Self::ask_of_worker`]): one whose
    /// ask then lapses, its answer lost or refused, is asked again in its
    /// turn rather than left for the worker to say a third time.
    said_again: BTreeSet<(String, String)>,
    /// The hash each file the other end sent last said that its copy
    /// didn't hold, by quest and file ([`Self::doubt`]): asked once again
    /// from its start, and a second copy off the same hash isn't asked
    /// again, so an end that sends a stale hash isn't asked the same file
    /// for ever. One doubted twice is still waited on, so a machine
    /// handing over isn't let go without it.
    untrue: BTreeMap<(String, String), Doubt>,
    /// Each file whose sessions were told it came twice off its hash on
    /// this link, by quest and file, so another hash of it said and missed
    /// again isn't told again until a copy of it is taken.
    told_untrue: BTreeSet<(String, String)>,
    /// The hash of the last copy of the other end's put beside this
    /// end's, and the name it is beside under, by quest and file, so one
    /// still beside isn't asked again though its text, read back, names
    /// places otherwise.
    beside_as: BTreeMap<(String, String), (Option<String>, String)>,
    /// The hash of each copy of a worker's that added nothing to this
    /// end's, or of a node's that only began it, and of this end's copy
    /// that stands over it, by quest and
    /// file: said again as it is, as by a worker that settles the two
    /// apart too and changes its own once more, it is outranked rather
    /// than asked for and read again, where otherwise each end would say
    /// its own newer for ever. Only while this end's copy is the one that
    /// stood and the worker hasn't held it since ([`Self::stands_yet`]).
    stands_over: BTreeMap<(String, String), (Option<String>, Option<String>)>,
    /// The quests this link's worker has written all it may of
    /// ([`WORKER_IN_ALL`]), so each is said once and nothing more of it
    /// is asked of the worker while the link stands; each with the file
    /// refused as it filled, which the worker alone holds, so it is
    /// waited on ([`Self::waited_on`]) and the worker never let go
    /// holding it.
    full: BTreeMap<String, String>,
    /// The files this link's worker says it holds of each quest's record
    /// at a path longer than a worker may write ([`too_long`]): never
    /// asked for, and waited on as a full quest's file is
    /// ([`Self::refuses_long`]). A quest stays named once any was, so
    /// its sessions are told once a link.
    long: BTreeMap<String, BTreeSet<String>>,
    /// The quests among [`Self::full`] and [`Self::long`] whose worker
    /// this link found able to write them, so waited on for what of
    /// them is refused still: named as a file is refused, and kept
    /// ([`Self::keep_waited`]) at each look, as the wait is read and as
    /// this link stops the quest; left as it was where the ledger can't
    /// be told to be there or not. One named here and shared no longer
    /// is a worker let go, said then, once, where something refused
    /// still stands ([`Self::says_let_go`]).
    waited: BTreeSet<String>,
    /// The version the other end, a worker, last said of each file whose
    /// copy this end then held alike or settled against its own, by
    /// quest and file: whatever this end says of the file to that worker
    /// is said over it ([`Self::over_theirs`]), the counts of other
    /// machines among them, which no ledger takes of a worker, so one
    /// holding a count this end's lacks reads this end's copy newer and
    /// takes it. Forgotten as the worker says the file again, until that
    /// copy is settled too, so nothing it wrote and hasn't sent is said
    /// over.
    settled: BTreeMap<String, BTreeMap<String, Version>>,
    /// This end's journey of each quest as this link's worker last said
    /// it held it, under its hash: what the worker's next entries are
    /// added against ([`Self::journey_base`]). Kept with the link, so a
    /// journey written apart while no link stood is joined with none.
    held_journeys: BTreeMap<String, (String, String)>,
    /// When each file sent in pieces was first hashed again as its first
    /// piece was asked ([`Self::want`]), and how often since, so an end
    /// asking it from its start again and again has it read whole at
    /// most [`REHASHED_AT_MOST`] times a [`REHASHED_FOR`].
    rehashed: BTreeMap<(String, String), (Instant, usize)>,
    /// Each quest's files the other end asked for whole and was sent
    /// none of, being past [`WHOLE_LARGEST`], so the log says each once
    /// for as long as this link stands ([`Self::refuse_whole`]): no
    /// more than [`WHOLE_REFUSED_SAID`] are kept.
    whole_refused: BTreeSet<(String, String)>,
    /// What on this machine works inside an ended quest's scratch.
    users: Box<dyn Users>,
    /// What moves this machine's own copy of a quest aside before the
    /// other end's takes its place ([`Self::move_aside`]).
    mover: Box<dyn Mover>,
    /// When each ended quest's scratch, found in use, is tried again.
    sweep_again: BTreeMap<String, Instant>,
    /// When the quests of the other end's refused here are taken up again
    /// ([`Self::take_up_refused_when_due`]).
    take_up_again: Option<Instant>,
    /// How long the next refusal of a quest refused again waits, doubling
    /// each time to [`TAKE_UP_AT_MOST`]. It is one wait for every quest
    /// the link refuses, starting over at each Shares heard, which tries
    /// them all again.
    take_up_wait: Duration,
    /// The quests of the other end's whose taking up, or whose scratch's
    /// or clones', was refused here, tried again when [`Self::take_up_again`]
    /// comes.
    refused: BTreeSet<String>,
    /// What the other end said it holds of each quest of its that a
    /// person stopped sharing here, taken up or not, heard once that
    /// stop is lifted ([`Self::hear_stopped_holds`]), since that Holds
    /// isn't said again until it changes. Only a quest marked here is
    /// kept, of at most [`MOST_FILES`] files, while the other end names
    /// it.
    stopped_holds: BTreeMap<String, BTreeMap<String, State>>,
    /// The quests of the other end's this link has said aren't taken up
    /// for a person's stop of them here, each said once a link.
    stopped_said: BTreeSet<String>,
    /// The quests ended here that this link has said a Holds of the
    /// other end's brings no record back for ([`Self::take_up`]): of
    /// one said so, a Holds naming no README says no more.
    ended_said: BTreeSet<String>,
    /// The quests a Shares of the other end's named on this link and its
    /// last names no longer, at most [`MOST_UNNAMED`]. Only of these is
    /// a Holds asked of nothing ([`Self::hear_unnamed`]): one it has yet
    /// to name may be a quest it has just taken up, which it answers
    /// for.
    unnamed: Unnamed,
    /// What the other end said it holds of each refused quest, heard again
    /// once it is taken up ([`Self::hear_refused_holds`]): a Holds heard
    /// while it was refused passed over what wasn't taken up, and isn't
    /// said again until it changes.
    refused_holds: BTreeMap<String, BTreeMap<String, State>>,
    /// What this end asks for of quests refused before and taken up since,
    /// said with the next look that stands or the next Shares heard, so a
    /// look that fails loses none of it: their Holds is heard only once.
    owed: Vec<Say>,
    /// Whether a README, what the other end shares, or which quests this
    /// end shares changed since the last look decided which quests shared
    /// only for those under them are spent, so an idle look reads no
    /// README.
    above_again: bool,
    /// The quests the other end, a worker, named as shared on this link
    /// ([`Self::begin_theirs`]), so one it names for the first time,
    /// which it says whole, is told from one it named before.
    named: BTreeSet<String>,
    /// Whether the other end is a worker, which is served only the quests
    /// it was given, and of what it says of a quest has only what it was
    /// given to write taken.
    worker: bool,
    /// Whether the other end is served as a worker though it never said
    /// it is one ([`Self::for_worker_undeclared`]), so no quest it names
    /// is taken up as one it began.
    undeclared: bool,
    /// Where the other end is a worker as this machine is, neither
    /// having made the other ([`Self::for_sibling`]), so only a carry's
    /// handover crosses between the two: what it said on this link
    /// that waits on a mark, and what of it was refused.
    beside: Option<Box<Beside>>,
    /// How the quests shared only for those under them stand with the
    /// other end: withheld, as from a worker, lifted but not yet taken up,
    /// or carried ([`Self::withhold_above`]).
    above: Above,
    /// What the other end said it holds of each quest the hold on the
    /// quests above kept from being heard, by the quest's id, heard again
    /// once the hold lifts ([`Self::keep_back`]).
    held_back: BTreeMap<String, BTreeMap<String, State>>,
    /// What the other end, a worker, said it holds of each quest this
    /// machine shares but hadn't given it, heard once the quest is given
    /// ([`Self::hear_ungiven_holds`]): a worker already holding a quest
    /// says nothing new of it once given, so its count of what it holds
    /// would never be entered otherwise.
    ungiven_holds: BTreeMap<String, BTreeMap<String, State>>,
    /// The quests whose whole record was last said, rather than their
    /// README alone ([`Self::whole`]).
    whole: BTreeSet<String>,
    /// The quests the last look withheld from the other end.
    passed_over: BTreeSet<String>,
    /// The gates this machine answers, whose request and bundle it takes
    /// from a worker it names ([`Self::gating`]).
    gates: Option<Arc<Gates>>,
    /// The gates' and outbox's files asked of the worker and not yet
    /// taken, by quest and file.
    gate_wanted: BTreeMap<(String, String), Asked>,
    /// What this end said of the outbox, each once and at most
    /// [`OUTBOX_SAID_AT_MOST`]: an outbox file's refusal, by quest, file
    /// and why, and the list unread or a push unasked or of a quest not
    /// given (by no quest), so a worker holding its files, or pushing
    /// them, says nothing again at every look.
    outbox_said: BTreeSet<(String, String, String)>,
    /// The hash of each outbox file taken here, by quest and file, so a
    /// copy held is asked for again only once the worker's changes.
    outbox_hashes: BTreeMap<(String, String), String>,
    /// The hash its worker said each outbox file held, by quest and file,
    /// where what came held another, so that copy isn't asked for again.
    outbox_failed: BTreeMap<(String, String), String>,
    /// What the worker last said it holds of each quest's outbox, by
    /// quest, where the node's list didn't name it, so each look asks
    /// for them again once the list does.
    outbox_passed: BTreeMap<String, BTreeMap<String, State>>,
}

/// A gate's or outbox's file asked of a worker.
#[derive(Debug)]
struct Asked {
    /// The hash its worker said the file holds as it was asked for.
    hash: String,
    /// Whether no copy of it was here as it was asked for, so it counts
    /// toward the outbox's most while it crosses.
    new: bool,
}

/// The most an exchange says of its worker's outbox, so a worker
/// pushing files under ever new names can't grow what it remembers.
const OUTBOX_SAID_AT_MOST: usize = 4 * gate::outbox::MOST;

/// A shared quest's README, as its ledger keys it.
const README: &str = "record/README.md";

/// The key a quest's journey crosses under.
const JOURNEY: &str = "record/JOURNEY.md";

/// Whether `name` can be a machine's, as a hostname is: letters, digits,
/// dots and dashes, starting with neither, so it is one folder's name.
fn may_be_machine(name: &str) -> bool {
    name.bytes()
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
}

/// How long an ended quest's scratch found in use is let be before it is
/// tried again: reading every process's open files once a second, for as
/// long as a session sits in it, would wake the node for nothing.
const SWEEP_AGAIN: Duration = Duration::from_secs(60);

/// How long a quest the other end shares, refused here, is let be before
/// it is taken up again: what refused it, such as a full disk or a folder
/// briefly locked, may pass, while trying at every look would fill the
/// log with the same refusal.
const TAKE_UP_AGAIN: Duration = Duration::from_secs(60);

/// The longest a quest refused again and again waits to be taken up again,
/// so one that never passes is tried, and logged, only twice an hour.
const TAKE_UP_AT_MOST: Duration = Duration::from_secs(30 * 60);

/// How many files of one quest this end asks of the other at once. A link
/// carries everything in the order it was said, and each file asked for
/// is read and kept on both ends in turn, so on 2026-11-22 a quest of
/// 36,000 files, all asked at once, kept a carried session's files and a
/// start's answer behind it for many minutes. Asked a few at a time, each
/// quest's files take their turn beside every other's, and what else the
/// link carries waits behind a few files at most.
const ASKED_AT_ONCE: usize = 8;

/// How long a file asked of the other end may go unanswered before its
/// turn goes to the next: an end that no longer shares the quest, or
/// lost the file, says nothing back. It runs from the later of the ask
/// and the last answer to any ask of this end's, so an end that answers
/// slowly, each ask behind others, keeps its turns.
const ANSWERED_WITHIN: Duration = Duration::from_secs(120);

/// How long a file sent in pieces, hashed again as its first piece was
/// asked, is sent under that hash before an ask from its start hashes it
/// again: each hash reads the whole file, under its quest's ledger lock.
const REHASHED_FOR: Duration = Duration::from_secs(60);

/// How long what a link left staged of a file crossing in pieces is
/// kept for the next link to its machine to ask on from
/// ([`Pieces::left`]): a day, which outlasts a night's lost link. It
/// is judged only as a link to that machine starts, so one that
/// stands keeps what it found, and what a machine that links no
/// more left stays.
const STAGED_FOR: Duration = Duration::from_secs(24 * 60 * 60);

/// How often a file sent in pieces is hashed again within a
/// [`REHASHED_FOR`]: the first ask from its start, and the one ask again
/// a doubt makes ([`Exchange::doubt`]), so a file replaced again as it
/// crossed crosses as it now is rather than being doubted twice.
const REHASHED_AT_MOST: usize = 2;

/// The offsets asked as a file's piece at `at` is staged up to `next`,
/// with `ahead` of its pieces kept asked at once, each `stride` long:
/// after its first piece, the next `ahead`; after any other, the one
/// `ahead` pieces past it, those between being asked already. Pieces
/// come back in the order asked, since a link carries everything so.
fn asked_after(at: u64, next: u64, stride: u64, ahead: u64) -> impl Iterator<Item = u64> {
    let (from, count) = if at == 0 {
        (next, ahead)
    } else {
        (
            next.saturating_add(ahead.saturating_sub(1).saturating_mul(stride)),
            1,
        )
    };
    (0..count).map(move |piece| from.saturating_add(piece.saturating_mul(stride)))
}

/// What a worker beside this one did of a quest that this end refuses
/// ([`Exchange::refuse_stray`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stray {
    /// It said it shares the quest or holds a file of its handover,
    /// where this end takes the quest from it for no carry.
    Said,
    /// It asked for a file that is none of this machine's handover of
    /// a quest given to it.
    Asked,
}

/// What an end keeps of what a worker beside it said on their link.
#[derive(Debug, Default)]
struct Beside {
    /// The quests it last said it shares, [`MOST_NAMED`] at most, and
    /// those of them whose handover it shares: kept so one marked as
    /// taken from it for a carry only after it spoke, or marked no
    /// longer, is heard as the marks stand at the next look
    /// ([`Exchange::hear_marked_since`]).
    shares: Option<(Vec<String>, BTreeSet<String>)>,
    /// Those of them that were marked when its shares were last heard.
    taken: BTreeSet<String>,
    /// What it said it holds of the handover of each it shares that
    /// wasn't marked then, [`MOST_FILES`] of each at most.
    holds: BTreeMap<String, BTreeMap<String, State>>,
    /// The quests it spoke of that this end takes from it for no
    /// carry, and those it asked a file of that it wasn't given, each
    /// said once, [`MOST_NAMED`] at most ([`Exchange::refuse_stray`]).
    strays: BTreeSet<(Stray, String)>,
}

/// The start of the key of each file under `machine`'s own folder of a
/// quest's handover, named by the machine's name up to its first dot as
/// a leaving machine names it ([`crate::carry::through::handover`]).
fn handover_of(machine: &str) -> String {
    let folder = crate::carry::through::short_host(machine);
    format!("scratch/{HANDOVER}/{folder}/")
}

/// How a link stands with the quests shared only for those under them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Above {
    /// Carried, as their README alone.
    Carried,
    /// Withheld from the other end, as from a worker.
    Withheld,
    /// Carried again since the last look, so what the other end said of
    /// them while they were withheld is taken up
    /// ([`Exchange::take_up_held_back`]).
    Lifted,
}

/// The quests the other end said it shares.
#[derive(Debug, Default)]
struct Theirs {
    /// Every one.
    quests: BTreeSet<String>,
    /// Those it names whose files this end asks it for: every one, or
    /// of a worker's, none of which is kept as one it shares, each it
    /// was given to write.
    written: BTreeSet<String>,
    /// Those that have ended there.
    ended: BTreeSet<String>,
    /// Those it shares only as quests above others.
    above: BTreeSet<String>,
    /// The scratch folders named of each.
    scratch: BTreeMap<String, BTreeSet<String>>,
    /// The clones in them, by quest.
    clones: BTreeMap<String, BTreeMap<String, Clone>>,
}

/// What was last said of a shared quest's scratch.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Told {
    /// The folders named.
    folders: BTreeSet<String>,
    /// The clones in them.
    clones: BTreeMap<String, Clone>,
    /// Whether the quest has ended here.
    ended: bool,
    /// Whether it is shared only as a quest above others.
    above: bool,
}

/// What a look tells of a shared quest whose ledger is `ledger` and
/// which has `ended` or not: the scratch folders and clones it shares,
/// none where its README alone crosses, since no scratch of such a
/// quest is named. A worker that only `reads` the quest is told the
/// folders, so a file it asks for by name has a shared folder to land
/// in, and no clone: it is sent no file of its scratch
/// ([`home_from_a_reader`]), so it makes none of the clones there.
fn told_of(ledger: &Ledger, (readme_alone, reads): (bool, bool), ended: bool) -> Told {
    let folders = if readme_alone {
        BTreeSet::new()
    } else {
        ledger.scratch.clone()
    };
    let clones = if readme_alone || reads {
        BTreeMap::new()
    } else {
        ledger.clones.clone()
    };
    Told {
        folders,
        clones,
        ended,
        above: ledger.above,
    }
}

/// What a look says of the quests `shares` holds, as told.
fn shares_said(shares: &BTreeMap<String, Told>) -> Say {
    Say::Shares {
        quests: shares.keys().cloned().collect(),
        scratch: shares
            .iter()
            .filter(|(_, told)| !told.folders.is_empty())
            .map(|(id, told)| (id.clone(), told.folders.clone()))
            .collect(),
        clones: shares
            .iter()
            .filter(|(_, told)| !told.clones.is_empty())
            .map(|(id, told)| (id.clone(), told.clones.clone()))
            .collect(),
        ended: shares
            .iter()
            .filter(|(_, told)| told.ended)
            .map(|(id, _)| id.clone())
            .collect(),
        above: shares
            .iter()
            .filter(|(_, told)| told.above)
            .map(|(id, _)| id.clone())
            .collect(),
    }
}

impl Exchange {
    /// `machine`'s end of the talk with `other`, keeping what an earlier
    /// link to `other` left staged of a file within [`STAGED_FOR`], so
    /// its crossing goes on from there, and clearing what is older.
    #[must_use]
    pub fn new(places: Places, machine: String, other: String) -> Self {
        let pieces = Pieces::from(&places.state, &other);
        // Unread, none is known to be staged, so each is asked from its
        // start, which drops what was staged of it.
        let left = pieces.left(STAGED_FOR).unwrap_or_else(|error| {
            said!("couldn't read what an earlier link to {other} left staged: {error}");
            BTreeMap::new()
        });
        Self {
            watch: Watch::new(places.scratch.clone(), places.quests.clone()),
            places,
            machine,
            other,
            told: BTreeMap::new(),
            findings: Vec::new(),
            pieces,
            left,
            unsaid: BTreeMap::new(),
            too_large: BTreeMap::new(),
            home: BTreeMap::new(),
            sent_here: BTreeMap::new(),
            by_name: BTreeMap::new(),
            named_refused: 0,
            looked_at: BTreeMap::new(),
            cloning: Cloning::default(),
            theirs: None,
            wanted: BTreeMap::new(),
            to_want: BTreeMap::new(),
            ahead: BTreeMap::new(),
            unanswered: BTreeSet::new(),
            answered: None,
            said_again: BTreeSet::new(),
            untrue: BTreeMap::new(),
            told_untrue: BTreeSet::new(),
            beside_as: BTreeMap::new(),
            stands_over: BTreeMap::new(),
            full: BTreeMap::new(),
            long: BTreeMap::new(),
            waited: BTreeSet::new(),
            settled: BTreeMap::new(),
            held_journeys: BTreeMap::new(),
            rehashed: BTreeMap::new(),
            whole_refused: BTreeSet::new(),
            users: Box::new(Processes),
            mover: Box::new(Filesystem),
            sweep_again: BTreeMap::new(),
            take_up_again: None,
            take_up_wait: TAKE_UP_AGAIN,
            owed: Vec::new(),
            refused: BTreeSet::new(),
            stopped_holds: BTreeMap::new(),
            stopped_said: BTreeSet::new(),
            ended_said: BTreeSet::new(),
            unnamed: Unnamed::default(),
            refused_holds: BTreeMap::new(),
            above_again: true,
            named: BTreeSet::new(),
            worker: false,
            undeclared: false,
            beside: None,
            above: Above::Carried,
            held_back: BTreeMap::new(),
            ungiven_holds: BTreeMap::new(),
            whole: BTreeSet::new(),
            passed_over: BTreeSet::new(),
            gates: None,
            gate_wanted: BTreeMap::new(),
            outbox_said: BTreeSet::new(),
            outbox_hashes: BTreeMap::new(),
            outbox_failed: BTreeMap::new(),
            outbox_passed: BTreeMap::new(),
        }
    }

    /// This end's talk with a worker whose gates this machine answers,
    /// with `gates`: of a quest given to the worker, it takes a gate's
    /// request and bundle the worker writes, each as a new file, while
    /// `gates` names the worker, and nothing else it writes but its
    /// outbox, taken where the node's own list names it
    /// ([`crate::gate::outbox`]).
    #[must_use]
    pub fn gating(self, gates: Option<Arc<Gates>>) -> Self {
        Self { gates, ..self }
    }

    /// Withholds from the other end every quest shared only for those under
    /// it, as from a worker, or carries them again. A worker isn't one of
    /// the person's own machines, so nothing travels there but the work:
    /// none of what orchestrates it, not even a README. A worker's
    /// ([`Self::for_worker`]) are withheld for good, whatever its machine
    /// says of itself.
    pub fn withhold_above(&mut self, withheld: bool) {
        self.above = if withheld || self.worker || self.sibling() {
            Above::Withheld
        } else if self.above == Above::Withheld {
            Above::Lifted
        } else {
            self.above
        };
    }

    /// Whether every quest shared only for those under it is withheld.
    fn above_withheld(&self) -> bool {
        self.above == Above::Withheld
    }

    /// Whether the quest `ledger` keeps is withheld from the other end: one
    /// shared only for those under it, while those are withheld.
    fn withholds(&self, ledger: &Ledger) -> bool {
        self.above_withheld() && ledger.above
    }

    /// Whether quest `id`, which this end shares, is withheld from the
    /// other end, as [`Self::withholds`] says.
    fn withholds_quest(&self, id: &str) -> io::Result<bool> {
        let ledgers = self.places.ledgers();
        Ok(self.above_withheld() && ledgers.shares(id) && ledgers.look(id)?.above)
    }

    /// Whether this link carries quest `id`'s whole record, as `ledger`
    /// holds it, rather than its README alone: a quest shared in its own
    /// right does, at either end, and one shared only for the quests under
    /// it at both carries only what says what orchestrates them. So does
    /// one a person stopped sharing here ([`Ledgers::unshared`]), shared
    /// since only for the quests under it, whoever shares it by name.
    fn whole(&self, id: &str, ledger: &Ledger) -> bool {
        let theirs = self.theirs.as_ref();
        !ledger.above
            || theirs.is_some_and(|theirs| theirs.quests.contains(id) && !theirs.above.contains(id))
                && !self.places.ledgers().unshared(id)
    }

    /// Whether this link carries quest `id`, which this end shares, whole:
    /// neither withheld from the other end nor its README alone.
    fn carries_whole(&self, id: &str) -> io::Result<bool> {
        let ledgers = self.places.ledgers();
        if !ledgers.shares(id) {
            return Ok(false);
        }
        let held = ledgers.hold(id)?;
        Ok(!self.withholds(&held.ledger) && self.whole(id, &held.ledger))
    }

    /// Where this machine keeps quest `id`, carrying what this link carries
    /// of it ([`Self::whole`]).
    fn quest(&self, id: &str, ledger: &Ledger) -> Quest {
        let quest = self.places.quest(id, ledger);
        if self.whole(id, ledger) {
            quest
        } else {
            quest.readme_alone()
        }
    }

    /// Where this machine keeps the quests it shares.
    #[must_use]
    pub fn places(&self) -> &Places {
        &self.places
    }

    /// This end's talk with a worker: it serves the worker only the quests
    /// given to it ([`Places::give`]), and takes nothing it says of a
    /// quest ([`Self::takes`]), so a worker reads only what it was given
    /// and writes over none of this machine's quests. Every quest shared only for those under it is withheld from
    /// it for good ([`Self::withhold_above`]), given or not.
    #[must_use]
    pub fn for_worker(self) -> Self {
        Self {
            worker: true,
            above: Above::Withheld,
            ..self
        }
    }

    /// This end's talk with an end served as a worker ([`Self::for_worker`])
    /// that never said it is one and is none by its way in: one that
    /// spoke of a quest having declared nothing, as a machine of the
    /// person's own whose node is slow to answer does. It is served as a
    /// worker is, but no quest it names is taken up as one it began
    /// ([`Self::begin_theirs`]): that marks the quest for good, where the
    /// link ends the minute the end says what it is.
    #[must_use]
    pub fn for_worker_undeclared(self) -> Self {
        Self {
            undeclared: true,
            ..self.for_worker()
        }
    }

    /// This end's talk with a worker as this machine is, neither having
    /// made the other: all that crosses is a carry's handover. This end
    /// says, of each quest given to the other end ([`Places::give`]),
    /// the files under its own folder of the quest's handover and no
    /// other, and sends those alone; and takes, of each quest marked
    /// as taken from the other end for a carry
    /// ([`Places::take_for_a_carry`]), the files under that end's
    /// folder of the handover and no other, never a deletion
    /// ([`Self::heard_of_sibling`], [`Self::said_to_sibling`]). What
    /// is sent is held to a worker's sizes
    /// ([`Self::withheld_for_size`]), and every quest shared only for
    /// those under it is withheld for good.
    #[must_use]
    pub fn for_sibling(self) -> Self {
        Self {
            beside: Some(Box::default()),
            above: Above::Withheld,
            ..self
        }
    }

    /// Whether the other end is a worker as this machine is, neither
    /// having made the other ([`Self::for_sibling`]).
    fn sibling(&self) -> bool {
        self.beside.is_some()
    }

    /// Whether quest `id`'s handover is taken from the other end for a
    /// carry ([`Places::take_for_a_carry`]); not where the mark can't
    /// be looked for.
    fn takes_carry(&self, id: &str) -> bool {
        self.places.takes_carry(&self.other, id).unwrap_or(false)
    }

    /// Whether quest `id` was given to the other end, a worker, so a gate
    /// it asks of the quest may be answered: never one it began
    /// ([`Places::began`]), which is here by its word alone.
    #[must_use]
    pub fn gives(&self, id: &str) -> bool {
        self.worker && self.places.given(&self.other, id) && !self.places.began(&self.other, id)
    }

    /// Whether quest `id` is said and served to the other end: a
    /// worker, made by this machine or beside it, only one given to it.
    fn serves(&self, id: &str) -> bool {
        !(self.worker || self.sibling()) || self.places.given(&self.other, id)
    }

    /// Whether quest `id` was given to the other end, a worker, to write
    /// ([`Places::give_to_write`]) or as a seat
    /// ([`Places::give_a_seat`]), so what it writes of the quest's
    /// record is asked for ([`Self::written_by_worker`]) and taken
    /// ([`Self::take_whole`]).
    fn writes(&self, id: &str) -> bool {
        let to = &self.other;
        self.worker && (self.places.given_to_write(to, id) || self.places.given_a_seat(to, id))
    }

    /// Whether quest `id` was given to the other end, a worker, whole
    /// ([`Places::give_to_write`]), so nothing of it stays home from
    /// that worker as from one given it only to read
    /// ([`Self::stays_home`]): a worker given a seat on it
    /// ([`Places::give_a_seat`]) writes it and is sent what a reader is.
    fn sent_whole(&self, id: &str) -> bool {
        self.worker && self.places.given_to_write(&self.other, id)
    }

    /// Whether file `key` of quest `id`'s record, which the worker says
    /// it holds at `shared`, is at a path longer than a worker may write
    /// ([`too_long`]): one never asked for, since it would be refused as
    /// it came, and waited on ([`Self::waited_on`]), so a worker leaving
    /// isn't let go with a file only it holds. The log names the first
    /// of a quest on this link and the quest's sessions are told once a
    /// link, never in the worker's words. No more than [`MOST_FILES`] of
    /// a quest are kept to wait on.
    fn refuses_long(&mut self, id: &str, key: &str, shared: &Shared) -> bool {
        if !too_long(&shared.path) {
            return false;
        }
        let first = !self.long.contains_key(id);
        self.waited.insert(id.to_owned());
        let kept = self.long.entry(id.to_owned()).or_default();
        if kept.len() < usize::try_from(MOST_FILES).unwrap_or(usize::MAX) {
            kept.insert(key.to_owned());
        }
        if !first {
            return true;
        }
        let other = self.other.clone();
        said!(
            "{other}, a worker, holds {} of {} at a path longer than a worker may write, \
             {WORKER_PATH} bytes in all and {WORKER_NAME} a name, so neither it nor any \
             other so named is asked for on this link, and {other} is waited on for each",
            crate::declared::controls_escaped(&shared.path),
            crate::declared::controls_escaped(id),
        );
        self.tell(
            id,
            &format!(
                "{other}, a worker given {id} to write, holds a file of its record at a \
                 path longer than a worker may write, {WORKER_PATH} bytes in all and \
                 {WORKER_NAME} a name, so it isn't taken on {here}, whose log names it. It \
                 is on {other} alone, which is held at its leaving until the file is \
                 renamed or removed there.",
                here = self.machine,
            ),
        );
        true
    }

    /// The files of quest `id`'s record that the worker given it to write
    /// says it holds other than this end's copy, whatever version it
    /// says, asked for whole: each is taken or put beside this end's as it
    /// comes ([`Self::take_whole`]), as many as leave [`ASKED_AT_ONCE`]
    /// of the quest's asked at once, the rest each in its turn as one
    /// comes ([`Self::ask_of_worker`]), so every one comes on the link it
    /// was said on. A worker names what waits, so no more of a quest's
    /// wait than [`MOST_FILES`], and one past that is asked only once the
    /// worker says it again. Its harness log and a deletion are never asked
    /// for, and nor is a copy this end already put beside its own, nor
    /// the copy of this end's the worker last held ([`only_behind`]):
    /// those are outranked instead ([`Self::outrank`]).
    fn written_by_worker(&mut self, id: &str, files: &BTreeMap<String, State>) -> Vec<Say> {
        let Ok(ledger) = self.places.ledgers().read(id) else {
            return Vec::new();
        };
        let quest = self.quest(id, &ledger);
        let mut wants = Vec::new();
        let mut beside = BTreeMap::new();
        let most = usize::try_from(MOST_FILES).unwrap_or(usize::MAX);
        let mut past = 0_usize;
        for (key, theirs) in files {
            let file = (id.to_owned(), key.clone());
            // Said again, it is judged again, so one queued under what
            // it was isn't asked where it no longer would be, nor one
            // whose ask lapsed waited on where nothing of it is to come.
            if let Some(queued) = self.to_want.get_mut(id) {
                queued.remove(key);
            }
            if let Some(long) = self.long.get_mut(id) {
                long.remove(key);
            }
            let lapsed = self.unanswered.remove(&file);
            // Only a file that crosses is asked, so no name a worker says
            // reaches past the quest's own, nor what is beside its copy.
            let Some(shared) =
                shared_of(key).filter(|shared| worker_writes(shared) && crosses(shared))
            else {
                continue;
            };
            // One under what isn't a hash holds nothing any node writes.
            if theirs.hash.as_deref().is_none_or(|hash| !is_hash(hash))
                || ledger.state_of(key).hash == theirs.hash
            {
                continue;
            }
            // One doubted is waited on as it was, though not asked.
            if self.is_untrue(&file, theirs) {
                if lapsed {
                    self.unanswered.insert(file);
                }
                continue;
            }
            // One only behind is never asked for: where its version
            // isn't older already, this end's is said newer instead.
            // One whose version follows this end's was written on this
            // end's copy, so it is a change, and asked for as any is.
            let ours = ledger.state_of(key).version;
            let standing = ours.against(&theirs.version);
            if standing != Standing::Older && only_behind(&ledger, &self.other, key, theirs) {
                if standing != Standing::Newer {
                    beside.insert(key.clone(), theirs.version.clone());
                }
                continue;
            }
            // Judged once it is known to be the worker's own writing: a
            // copy only behind is on this end too, and newer.
            if self.refuses_long(id, key, &shared) {
                continue;
            }
            // A copy put beside and since taken away is asked again.
            let there = quest.copies_beside(&shared, &self.other);
            let put = self.beside_as.get(&file);
            let beside_it = there.iter().any(|(name, held)| {
                Some(&held.hash) == theirs.hash.as_ref()
                    || put.is_some_and(|(hash, at)| *hash == theirs.hash && at == name)
            });
            // So is one this end's copy already stands over.
            if beside_it || self.stands_yet(&file, theirs, &ledger) {
                beside.insert(key.clone(), theirs.version.clone());
                continue;
            }
            // Still to come, one whose ask lapsed is waited on as it was,
            // and a late piece of it taken as one asked for.
            if lapsed {
                self.unanswered.insert(file.clone());
            }
            let queued = self.to_want.get(id).map_or(0, BTreeSet::len);
            if queued >= most && !self.wanted.contains_key(&file) {
                past += 1;
                continue;
            }
            // One that has written all it may is asked nothing more.
            if self.full.contains_key(id) {
                continue;
            }
            wants.extend(self.ask_of_worker(file, theirs));
        }
        if past > 0 {
            said!(
                "{}, a worker, says {past} files of {} past the {MOST_FILES} asked of it in \
                 turn, so those are asked once it says them again",
                self.other,
                crate::declared::controls_escaped(id),
            );
        }
        wants.extend(self.ask_more(id));
        if !beside.is_empty() {
            wants.extend(self.outrank(id, &beside));
        }
        wants
    }

    /// Keeps `theirs`, the version the other end, a worker, said of the
    /// copy of file `key` of quest `id` that this end holds alike or has
    /// settled against its own, to say its own over
    /// ([`Self::over_theirs`]). One naming more than [`SAID_OVER`] allows
    /// isn't kept, and that worker reads this end's as it would have.
    fn settle_over(&mut self, id: &str, key: &str, theirs: &Version) {
        if self.worker && theirs.names_within(SAID_OVER.0, SAID_OVER.1) {
            self.settled
                .entry(id.to_owned())
                .or_default()
                .insert(key.to_owned(), theirs.clone());
        }
    }

    /// Forgets the version kept of each of `files` of quest `id` as the
    /// other end, a worker, says it again, since what it holds now may
    /// be a copy this end has yet to read, and keeps the version of one
    /// it holds as this end does, where this end's ledger holds less
    /// ([`Self::settle_over`]): what this end writes of it next is then
    /// said over that, and the worker takes it.
    fn held_alike(&mut self, id: &str, files: &BTreeMap<String, State>) {
        let Ok(ledger) = self.places.ledgers().look(id) else {
            return;
        };
        for (key, theirs) in files {
            if let Some(kept) = self.settled.get_mut(id) {
                kept.remove(key);
            }
            let alike = theirs.hash.is_some()
                && ledger.files.get(key).is_some_and(|ours| {
                    ours.hash == theirs.hash && !ours.version.holds(&theirs.version)
                });
            if alike {
                self.settle_over(id, key, &theirs.version);
            }
        }
    }

    /// What this end says in `says`, to a worker with the version of each
    /// file over the one the worker said of the copy settled
    /// ([`Self::settled`]): a ledger takes only a worker's own changes of
    /// a worker's version, so the version it holds is newer than the
    /// worker's only where the worker holds no count of another machine
    /// that this end lacks, as one does that took the file from another
    /// of the person's machines. Said so, this end's copy reads newer to
    /// it whatever it holds, and nothing the worker said is entered or
    /// said to any other machine.
    fn over_theirs(&self, mut says: Vec<Say>) -> Vec<Say> {
        if self.settled.is_empty() {
            return says;
        }
        let over = |quest: &str, file: &str, state: &mut State| {
            let kept = self.settled.get(quest).and_then(|kept| kept.get(file));
            if let Some(theirs) = kept {
                state.version = state.version.joined(theirs);
            }
        };
        for say in &mut says {
            match say {
                Say::Holds { quest, files } => {
                    for (file, state) in files {
                        over(quest, file, state);
                    }
                }
                Say::File {
                    quest, file, state, ..
                }
                | Say::Piece {
                    quest, file, state, ..
                } => over(quest, file, state),
                // None of these says what a file holds.
                Say::Shares { .. } | Say::Want { .. } | Say::Name { .. } => {}
            }
        }
        says
    }

    /// Queues file `key` of quest `id`, which the other end says it
    /// holds under `theirs`, to be asked in its quest's turn
    /// ([`Self::ask_more`]). What an earlier link left staged of it is
    /// asked on only under the hash it is said now, a node's file or a
    /// worker's: under another, its pieces would go astray off what
    /// was staged, and it would cross only once that had aged out.
    fn queue(&mut self, id: &str, key: String, theirs: &State) {
        let staged = Pieces::name_of(id, &key);
        if self.left.get(&staged) != theirs.hash.as_ref() {
            self.left.remove(&staged);
        }
        self.to_want.entry(id.to_owned()).or_default().insert(key);
    }

    /// Queues `file`, which the worker says it holds under `theirs`, to
    /// be asked in its quest's turn ([`Self::ask_more`]), so one past the
    /// [`ASKED_AT_ONCE`] asked at once waits for a turn rather than for
    /// the worker to say it again, which it does only of one it writes
    /// again. One already asked goes on where nothing is staged of it
    /// under another hash than `theirs`: the ask out brings it as it is
    /// now, and a second would bring a second copy, refused as unasked;
    /// should that ask lapse with nothing staged of the file, it is asked
    /// again in its turn ([`Self::ask_in_turn`]), as its answer may have
    /// been refused, where one whose pieces cross under the hash said
    /// keeps them for a late piece to go on from, until they are dropped
    /// to make room ([`Self::room_for`]) and it is asked again as well.
    /// Said under another hash than its pieces cross under, it changed
    /// there since, and the pieces of what it was would go astray and
    /// leave it never asked again: it is asked again from its start, in
    /// the turn it holds, what was staged of it dropped, as a node's is.
    fn ask_of_worker(&mut self, file: (String, String), theirs: &State) -> Option<Say> {
        let (id, key) = (file.0.clone(), file.1.clone());
        if !self.wanted.contains_key(&file) {
            self.queue(&id, key, theirs);
            return None;
        }
        if !self
            .pieces
            .crossing_another(&id, &key, theirs.hash.as_deref())
        {
            let hash = theirs.hash.as_deref();
            if hash.is_none_or(|hash| !self.pieces.crossing(&id, &key, hash)) {
                self.said_again.insert(file);
            }
            return None;
        }
        drop_staged(&self.pieces, &id, &key);
        self.wanted.insert(file, Instant::now());
        Some(Say::Want {
            quest: id,
            file: key,
            at: Some(0),
        })
    }

    /// Whether this end's copy of `file` still stands over the worker's
    /// copy `theirs`, as it did when the two were last read: the worker
    /// says the copy stood over, this end's is the one that stood, and
    /// the worker hasn't held this end's since. One that has and says
    /// those bytes again wrote them on this end's copy, which is a change
    /// to take, so what stood is forgotten and its copy asked for.
    fn stands_yet(&mut self, file: &(String, String), theirs: &State, ledger: &Ledger) -> bool {
        let Some((stood, standing)) = self.stands_over.get(file) else {
            return false;
        };
        let ours = ledger.state_of(&file.1).hash;
        let yet = *stood == theirs.hash
            && *standing == ours
            && ledger.built_on(&self.other, &file.1) != ours.as_deref();
        if !yet {
            self.stands_over.remove(file);
        }
        yet
    }

    /// Says this end's copy of each file of quest `id` in `theirs` again,
    /// newer than the worker's version of it there, where the worker holds
    /// the copy this end already put beside its own. The worker's end may
    /// settle the two apart too, as its name sorts first, putting this
    /// end's beside its own and saying its own newer; outranked, it takes
    /// this end's up instead, where otherwise each end would put the
    /// other's beside for ever.
    fn outrank(&mut self, id: &str, theirs: &BTreeMap<String, Version>) -> Vec<Say> {
        let outranked = self.places.ledgers().hold_shared(id).and_then(|held| {
            let mut files = BTreeMap::new();
            // Stopped the moment before, nothing is outranked or kept.
            let Some(mut held) = held else {
                return Ok(files);
            };
            for (key, version) in theirs {
                let Some(entry) = held.ledger.files.get_mut(key) else {
                    continue;
                };
                entry.version = entry
                    .version
                    .joined(&version.of(&self.other))
                    .changed_on(&self.machine);
                files.insert(key.clone(), entry.state());
            }
            held.keep()?;
            Ok(files)
        });
        match outranked {
            Ok(files) if files.is_empty() => Vec::new(),
            Ok(files) => {
                for (key, version) in theirs {
                    if files.contains_key(key) {
                        self.settle_over(id, key, version);
                    }
                }
                vec![Say::Holds {
                    quest: id.to_owned(),
                    files,
                }]
            }
            Err(error) => {
                said!(
                    "{id}'s copies put beside {}'s weren't said again: {error}",
                    self.other
                );
                Vec::new()
            }
        }
    }

    /// Takes up each quest the other end, a worker, names in `say` as
    /// shared that it began: one shaped as a quest's id that this
    /// machine doesn't know ([`Places::begin_for`]), saying once which
    /// worker began which. A lane on a room makes quests, and one refused
    /// here was a quest no other machine could see. Only one named for
    /// the first time on this link is begun, and only as it is named
    /// shared: a worker says a quest whole only then, so one taken up
    /// later on the link, as its places free or this machine's record
    /// of it goes, would come in part. It is judged again at the next
    /// link.
    fn begin_theirs(&mut self, say: &Say) {
        let Say::Shares { quests, .. } = say else {
            return;
        };
        for id in quests {
            if !is_quest(id) || self.named.contains(id) {
                continue;
            }
            if self.named.len() >= MOST_NAMED {
                said!(
                    "{}, a worker, named more than {MOST_NAMED} quests on this link, so \
                     none it began is taken up before the next",
                    self.other
                );
                return;
            }
            self.named.insert(id.clone());
            if !self.began_there(id) {
                continue;
            }
            match self.places.begin_for(&self.other, id) {
                Ok(Begun::Taken) => said!(
                    "{}, a worker, began {id}, so it is taken up here as a quest given to it \
                     to write, and shared",
                    self.other
                ),
                Ok(Begun::Known) => {}
                Ok(Begun::Full) => said!(
                    "{}, a worker, began {id} past the {MOST_BEGUN} of its own that stand \
                     here at once, so it waits for the next link",
                    self.other
                ),
                Err(error) => said!(
                    "{}, a worker, began {id}, which couldn't be taken up here, so it waits \
                     for the next link: {error}",
                    self.other
                ),
            }
        }
    }

    /// Whether quest `id`, which the other end, a worker, speaks of, is
    /// one it began: an id shaped as a quest's that this machine doesn't
    /// know ([`Places::knows`]).
    fn began_there(&self, id: &str) -> bool {
        is_quest(id) && !self.places.knows(&self.other, id)
    }

    /// Whether what the other end says of quest `id` is taken: anything
    /// from a machine that isn't a worker, and from a worker only of a
    /// quest given to it to write, as one it began is once taken up
    /// ([`Self::begin_theirs`]). A worker runs on a machine others may
    /// administer, so what it writes would land in quest files this
    /// machine's sessions read and act on as their own; a quest given to
    /// it to read is only read there.
    fn takes(&self, id: &str) -> bool {
        // A worker beside this one says so only of a carry's handover,
        // which is taken on the mark alone.
        if self.sibling() {
            return self.takes_carry(id);
        }
        if !self.worker || self.writes(id) {
            return true;
        }
        let given = if self.serves(id) {
            "a quest it was given to read"
        } else if self.began_there(id) {
            "a quest it began that isn't taken up here"
        } else {
            "a quest of this machine's it wasn't given"
        };
        said!("{}", untaken_quest(&self.other, id, given));
        false
    }

    /// The gates' and outbox's files a worker says it holds of quest `id`,
    /// given to it, that this end asks for: each request or bundle not
    /// here yet, while this machine's gates name the worker, and each
    /// outbox file not here yet, while the node's outbox list does. One
    /// that moved as it crossed is asked for again from its start, and
    /// one the list passes over is kept to ask for at each look
    /// ([`Self::outbox_again`]). None is asked of a quest the worker
    /// began ([`Places::began`]): a gate runs this machine's commands, and
    /// such a quest is here by the worker's word alone.
    fn gates_wanted(&mut self, id: &str, files: &BTreeMap<String, State>) -> Vec<Say> {
        let mut wants = Vec::new();
        if self.places.began(&self.other, id) {
            return wants;
        }
        // The node's outbox list, and the files the outbox holds here,
        // each read once.
        let (mut listed, mut landed) = (None, None);
        let mut passed = BTreeMap::new();
        for (key, state) in files {
            let Ok(file) = gate::sent_by(key, &self.other) else {
                continue;
            };
            let asked = (id.to_owned(), key.clone());
            // One under what isn't a hash holds nothing any node writes,
            // so it is never asked, nor refused each time its worker says it.
            let Some(hash) = state.hash.as_deref().filter(|hash| is_hash(hash)) else {
                continue;
            };
            match self.gate_wanted.get(&asked) {
                Some(crossing) if crossing.hash == hash => continue,
                // Its worker's copy moved as it crossed, so the copy
                // crossing would never come whole.
                Some(_) => {
                    self.gate_wanted.remove(&asked);
                }
                None => {}
            }
            let outbox = if file.outbox {
                let named = *listed.get_or_insert_with(|| self.outbox_list());
                if named != Some(true) {
                    passed.insert(key.clone(), state.clone());
                }
                named
            } else {
                None
            };
            let here = self.places.scratch.join(id).join(file.within());
            let held = fs::symlink_metadata(&here).is_ok();
            // A gate's file here already is never asked for, so never
            // written over; an outbox's only once the worker's copy moves.
            if held && (!file.outbox || self.outbox_holds(&asked, &here, hash)) {
                continue;
            }
            if self
                .outbox_failed
                .get(&asked)
                .is_some_and(|failed| failed == hash)
            {
                continue;
            }
            match self.sends(&file, outbox) {
                Ok(()) => {}
                // Taking none of the kind, this end says nothing of each.
                Err(None) => continue,
                Err(Some(why)) => {
                    if file.outbox {
                        self.outbox_refused(id, key, why);
                    } else {
                        self.gate_refused(id, key, why);
                    }
                    continue;
                }
            }
            if file.outbox && !held {
                let landing = here.parent().map(Path::to_path_buf).unwrap_or_default();
                let on_disk = *landed.get_or_insert_with(|| outbox_count(&landing));
                // Past its most, counting those still crossing, no new
                // file crosses only to be refused.
                if on_disk + self.outbox_crossing(id) >= gate::outbox::MOST {
                    self.outbox_refused(id, key, Refused::Many);
                    continue;
                }
            }
            let crossing = Asked {
                hash: hash.to_owned(),
                new: !held,
            };
            self.gate_wanted.insert(asked, crossing);
            wants.push(Say::Want {
                quest: id.to_owned(),
                file: key.clone(),
                at: Some(0),
            });
        }
        if passed.is_empty() {
            self.outbox_passed.remove(id);
        } else {
            self.outbox_passed.insert(id.to_owned(), passed);
        }
        wants
    }

    /// The outbox files the worker last said it holds that the node's
    /// list passed over, asked for now where it names the worker, so a
    /// worker added to the list needn't change its files or link again.
    fn outbox_again(&mut self) -> Vec<Say> {
        let mut wants = Vec::new();
        for (id, files) in std::mem::take(&mut self.outbox_passed) {
            if self.serves(&id) {
                wants.extend(self.gates_wanted(&id, &files));
            }
        }
        wants
    }

    /// How many new outbox files of quest `id` this end asked of the
    /// worker that are still crossing.
    fn outbox_crossing(&self, id: &str) -> usize {
        self.gate_wanted
            .iter()
            .filter(|((quest, key), asked)| quest == id && asked.new && gate::kind(key) == "outbox")
            .count()
    }

    /// The gate's file `key` of quest `id`, of `len` bytes, if this end may
    /// take it from its worker now, or why not: nothing said where this
    /// end takes no outbox from any worker.
    fn gate_admits(
        &self,
        id: &str,
        key: &str,
        len: u64,
    ) -> Result<gate::GateFile, Option<Refused>> {
        let file = gate::sent(key).map_err(Some)?;
        // Read again at each piece, so a worker taken off the list is
        // refused from its next.
        let named = if file.outbox {
            gate::outbox::lists(&self.places.state, &self.other)
                .ok()
                .flatten()
        } else {
            None
        };
        match self.sends(&file, named) {
            Ok(()) => {}
            Err(None) if file.outbox => return Err(None),
            Err(why) => return Err(Some(why.unwrap_or(Refused::Unlisted))),
        }
        if !self.serves(id) || self.places.began(&self.other, id) {
            return Err(Some(Refused::NotGiven));
        }
        if len > file.largest {
            return Err(Some(Refused::Large));
        }
        if !self
            .gate_wanted
            .contains_key(&(id.to_owned(), key.to_owned()))
        {
            return Err(Some(Refused::Unasked));
        }
        Ok(file)
    }

    /// Whether the node's outbox list names this end's worker: `None`
    /// where it keeps no list, or where it won't read, which is said once,
    /// so no outbox is taken while its list can't be read.
    fn outbox_list(&mut self) -> Option<bool> {
        let why = match gate::outbox::lists(&self.places.state, &self.other) {
            Ok(named) => return named,
            Err(why) => why,
        };
        let once = (String::new(), String::new(), why.clone());
        if self.outbox_said.insert(once) {
            said!(
                "outbox: takes nothing from {}, a worker, since {} won't read: {why}",
                self.other,
                gate::outbox::FROM
            );
        }
        None
    }

    /// Whether the outbox file `asked` held `here` is the worker's copy
    /// of `hash` already, read once from the disk where this end hasn't
    /// taken it since it started. A link there, or what isn't a file, is
    /// none, so it is asked for and replaced rather than followed.
    fn outbox_holds(&mut self, asked: &(String, String), here: &Path, hash: &str) -> bool {
        if !self.outbox_hashes.contains_key(asked) {
            let Some(body) = read_plainly(here) else {
                return false;
            };
            self.outbox_hashes
                .insert(asked.clone(), content(&body).hash);
        }
        self.outbox_hashes
            .get(asked)
            .is_some_and(|held| held == hash)
    }

    /// Says once why the outbox file `key` of quest `id` isn't taken from
    /// the worker, and lets its ask go.
    fn outbox_refused(&mut self, id: &str, key: &str, why: Refused) {
        self.gate_wanted.remove(&(id.to_owned(), key.to_owned()));
        // A push unasked, or of a quest not given, is the worker's doing
        // whatever its name, so it is said once a link.
        let once = if matches!(why, Refused::Unasked | Refused::NotGiven) {
            (String::new(), String::new(), why.to_string())
        } else {
            (id.to_owned(), key.to_owned(), why.to_string())
        };
        if self.outbox_said.len() < OUTBOX_SAID_AT_MOST && self.outbox_said.insert(once) {
            said!("{}", gate_refusal(key, id, &self.other, &why.to_string()));
        }
    }

    /// Whether this end takes `file` from its worker: a gate's or a
    /// lend's while this machine's list of its act names it, an outbox's
    /// while the node's outbox list does, as `named` says it read. Refused, why, or nothing where this
    /// end takes none of its kind from any worker.
    fn sends(&self, file: &gate::GateFile, named: Option<bool>) -> Result<(), Option<Refused>> {
        let (listed, unlisted) = if file.outbox {
            (named, Refused::Unnamed)
        } else {
            (
                self.gates
                    .as_ref()
                    .map(|gates| file.act.is_some_and(|act| gates.lists(act, &self.other))),
                Refused::Unlisted,
            )
        };
        match listed {
            Some(true) => Ok(()),
            Some(false) => Err(Some(unlisted)),
            None => Err(None),
        }
    }

    /// Stages a piece of a gate's file the worker sent, asking for the
    /// next, and takes the file once it is whole.
    fn gate_piece(
        &mut self,
        id: &str,
        key: &str,
        theirs: &State,
        (at, len): (u64, u64),
        body: &str,
    ) -> Vec<Say> {
        if let Err(why) = self.gate_admits(id, key, len) {
            self.gate_turned(id, key, why);
            return Vec::new();
        }
        // One under what isn't a hash is refused, as one off its hash is,
        // so its ask is let go rather than held for the link.
        let hash = theirs.hash.as_deref().filter(|hash| is_hash(hash));
        let (Some(hash), Ok(body)) = (hash, STANDARD.decode(body)) else {
            self.gate_off_its_hash(id, key);
            return Vec::new();
        };
        if at == 0 {
            self.room_for(id, key, hash);
        }
        match self.pieces.stage(id, key, hash, at, len, &body) {
            Ok(Staged::More(next)) => vec![Say::Want {
                quest: id.to_owned(),
                file: key.to_owned(),
                at: Some(next),
            }],
            Ok(Staged::Whole(whole)) => {
                self.gate_whole(id, key, hash, &whole);
                Vec::new()
            }
            Ok(Staged::Astray) => Vec::new(),
            Err(error) => {
                said!("gate: staging {key} of {id} from {}: {error}", self.other);
                self.gate_refused(id, key, Refused::Write);
                Vec::new()
            }
        }
    }

    /// Takes a gate's file the worker sent whole; its deletion is no file,
    /// so it is let be.
    fn gate_file(&mut self, id: &str, key: &str, theirs: &State, body: Option<&str>) -> Vec<Say> {
        let hash = theirs.hash.as_deref();
        let unhashed = hash.is_some_and(|hash| !is_hash(hash));
        if hash.is_none() || (body.is_none() && !unhashed) {
            self.gate_wanted.remove(&(id.to_owned(), key.to_owned()));
            return Vec::new();
        }
        let body = body.map(|body| STANDARD.decode(body));
        let len = match &body {
            Some(Ok(body)) => u64::try_from(body.len()).unwrap_or(u64::MAX),
            _ => 0,
        };
        // What it may send is judged first, as a piece's is, so a push
        // unasked, or of a quest not given, is said as that, once a link.
        if let Err(why) = self.gate_admits(id, key, len) {
            self.gate_turned(id, key, why);
            return Vec::new();
        }
        // One under what isn't a hash, bodiless or not, or whose body won't
        // decode, is no copy a node writes, so it is refused as one off its
        // hash is.
        let (Some(hash), Some(Ok(body))) = (hash.filter(|hash| is_hash(hash)), body) else {
            self.gate_off_its_hash(id, key);
            return Vec::new();
        };
        self.gate_whole(id, key, hash, &body);
        Vec::new()
    }

    /// Lets the ask of the gate's file `key` of quest `id` go, saying why
    /// where there is a why to say.
    fn gate_turned(&mut self, id: &str, key: &str, why: Option<Refused>) {
        match why {
            Some(why) => self.gate_refused(id, key, why),
            None => {
                self.gate_wanted.remove(&(id.to_owned(), key.to_owned()));
            }
        }
    }

    /// Writes a gate's file come whole from the worker into its quest's
    /// scratch, as a new file ([`gate::take`]), saying so. One unlike the
    /// copy its worker said it held as it was asked for is refused, and an
    /// outbox's copy of that hash isn't asked for again.
    fn gate_whole(&mut self, id: &str, key: &str, hash: &str, body: &[u8]) {
        let asked = (id.to_owned(), key.to_owned());
        let said_held = self.gate_wanted.get(&asked).map(|crossing| &crossing.hash);
        if content(body).hash != hash || said_held.is_some_and(|held| held != hash) {
            self.gate_off_its_hash(id, key);
            return;
        }
        match gate::take_from(&self.places.scratch, id, key, &self.other, body) {
            Ok(_) => {
                self.gate_wanted.remove(&asked);
                if gate::kind(key) == "outbox" {
                    self.outbox_failed.remove(&asked);
                    self.outbox_hashes.insert(asked, hash.to_owned());
                } else {
                    self.keep_sent(id, key, hash);
                }
                said!(
                    "{}: took {key} of {id} from {}, a worker",
                    gate::kind(key),
                    self.other
                );
            }
            Err(why) => self.gate_refused(id, key, why),
        }
    }

    /// Keeps that the other end, a worker, holds the gate's file `key`
    /// of quest `id` at `hash` for the look that finds it
    /// ([`Self::sent_held`]), where fewer than [`SENT_KEPT`] are kept.
    fn keep_sent(&mut self, id: &str, key: &str, hash: &str) {
        if self.sent_here.values().map(BTreeMap::len).sum::<usize>() < SENT_KEPT {
            let sent = self.sent_here.entry(id.to_owned()).or_default();
            sent.insert(key.to_owned(), hash.to_owned());
        }
    }

    /// Keeps each gate's file of quest `id` that the worker says, in
    /// `files`, it holds, which is one a worker sends ([`gate::sent`]),
    /// is a file here, and is not yet held by the worker so in
    /// `ledger`, with those it sent on this link ([`Self::keep_sent`]).
    /// A word under what is no hash is kept for none, nor one `ledger`
    /// holds the file under another hash than: a gate's file here is
    /// never written over, so no look would come to enter it, and it
    /// would keep its place of the [`SENT_KEPT`] for the link's life.
    /// One taken on a link that ended before a look found it is known
    /// held by the worker only by this word: the ledger keeps none of it
    /// while it holds no such file, and no look says the file once it
    /// does, so the worker's wait for it to be held here would end only
    /// at the link after this.
    fn sent_before(&mut self, id: &str, ledger: &Ledger, files: &BTreeMap<String, State>) {
        let scratch = self.places.scratch.join(id);
        let here = |key: &str| {
            let at = key
                .strip_prefix("scratch/")
                .map(|within| scratch.join(within));
            at.and_then(|at| fs::symlink_metadata(at).ok())
                .is_some_and(|found| found.is_file())
        };
        let entered = ledger.read.get(&self.other);
        let owed: Vec<(&String, &String)> = files
            .iter()
            .filter_map(|(key, state)| Some((key, state.hash.as_ref()?)))
            .filter(|(_, hash)| is_hash(hash))
            .filter(|(key, _)| gate::kind(key) != "outbox" && gate::sent(key).is_ok())
            .filter(|(key, hash)| {
                let held = entered.and_then(|read| read.get(*key));
                let ours = ledger.files.get(*key).and_then(|ours| ours.hash.as_ref());
                held.and_then(|held| held.hash.as_ref()) != Some(*hash)
                    && ours.is_none_or(|ours| ours == *hash)
                    && here(key)
            })
            .collect();
        for (key, hash) in owed {
            self.keep_sent(id, key, hash);
        }
    }

    /// Refuses the gate's file `key` of quest `id`, come off the hash its
    /// worker said as it was asked for, whole, in a piece, or under what
    /// isn't a hash. An outbox's copy of that hash isn't asked for again,
    /// since asking again brings the same, and what was staged of it goes,
    /// as nothing finishes it.
    fn gate_off_its_hash(&mut self, id: &str, key: &str) {
        drop_staged(&self.pieces, id, key);
        let asked = (id.to_owned(), key.to_owned());
        if gate::kind(key) == "outbox"
            && self.outbox_failed.len() < OUTBOX_SAID_AT_MOST
            && let Some(crossing) = self.gate_wanted.get(&asked)
        {
            let held = crossing.hash.clone();
            self.outbox_failed.insert(asked, held);
        }
        self.gate_refused(id, key, Refused::Hash);
    }

    /// Says why the gate's file `key` of quest `id` isn't taken from the
    /// worker, and lets its ask go.
    fn gate_refused(&mut self, id: &str, key: &str, why: Refused) {
        if gate::kind(key) == "outbox" {
            self.outbox_refused(id, key, why);
            return;
        }
        self.gate_wanted.remove(&(id.to_owned(), key.to_owned()));
        said!("{}", gate_refusal(key, id, &self.other, &why.to_string()));
    }

    /// Keeps what this end's worker said it holds of `id`, a quest it was
    /// given, apart from what the ledger takes ([`Ledger::read`]), as word
    /// that the quest reached it: nothing of it is taken but the gates'
    /// and outbox's files asked for ([`Self::gates_wanted`]), and a
    /// gate's file it sent on a link before is said held at the next
    /// look ([`Self::sent_before`]). A quest this machine no
    /// longer shares is left unshared: holding a ledger makes one, and
    /// keeping it would share the quest again.
    ///
    /// # Errors
    ///
    /// When the quest's ledger can't be read or kept.
    fn read_by_worker(&mut self, id: &str, files: BTreeMap<String, State>) -> io::Result<()> {
        // Held only where it is shared, since sharing stops under the
        // hold too.
        let Some(mut held) = self.places.ledgers().hold_shared(id)? else {
            return Ok(());
        };
        if self.writes(id) {
            self.hold_journey(id, &held.ledger, &files);
        }
        self.sent_before(id, &held.ledger, &files);
        if held.ledger.read_by(&self.other, files) {
            held.keep()?;
        }
        Ok(())
    }

    /// Keeps this end's journey of quest `id` as the worker given it to
    /// write says, in `files`, that it holds it now: the last version
    /// both ends had, which the worker's next entries are added against.
    /// Read only when the worker says another hash than the one kept, and
    /// kept only where the file still holds what that hash says.
    fn hold_journey(&mut self, id: &str, ledger: &Ledger, files: &BTreeMap<String, State>) {
        let ours = ledger.state_of(JOURNEY).hash;
        let Some(hash) = files
            .get(JOURNEY)
            .and_then(|theirs| theirs.hash.as_ref())
            .filter(|hash| ours.as_ref() == Some(*hash))
        else {
            return;
        };
        if self
            .held_journeys
            .get(id)
            .is_some_and(|held| held.0 == *hash)
        {
            return;
        }
        let read = shared_of(JOURNEY).and_then(|shared| self.quest(id, ledger).read(&shared).ok());
        if let Some(text) = read.flatten().filter(|text| content(text).hash == *hash) {
            let text = String::from_utf8_lossy(&text).into_owned();
            self.held_journeys
                .insert(id.to_owned(), (hash.clone(), text));
        }
    }

    /// What a journey of quest `id` the other end wrote apart is joined
    /// against: for a worker, this end's journey as the worker last held
    /// it on this link ([`Self::hold_journey`]), where that is the copy
    /// `ledger` says its write was built on, and for a node the journey
    /// last taken or merged. None where neither is held.
    fn journey_base<'a>(&'a self, id: &str, ledger: &'a Ledger) -> Option<&'a str> {
        if !self.worker {
            return ledger.journey.as_deref();
        }
        let (hash, text) = self.held_journeys.get(id)?;
        (ledger.built_on(&self.other, JOURNEY) == Some(hash.as_str())).then_some(text.as_str())
    }

    /// How many files this end has asked of the other, or will ask in
    /// their turn, or keeps to ask once a refused quest is taken up again
    /// or a withheld quest above is let through, and not yet taken. Each
    /// counts once, however many of these hold it, and one kept that this
    /// end would no longer take, by sending for it or by applying its
    /// deletion, isn't counted ([`Self::still_takes`]), so a quest refused
    /// for good holds a leaving machine back only for what this end truly
    /// lacks of it. Once the other end has said all it holds, none means
    /// this end holds all of it, as frames cross in the order they are
    /// said.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.waited_on().len()
    }

    /// How many files this end waits on ([`Self::waiting`]), with the
    /// quests they are of, each with how many and whether it is refused
    /// here, for a handover held back to say what holds it: a refused one
    /// waits on this machine's fault and its retry, not on the link. One
    /// pass over the ledgers serves both, so the two agree.
    ///
    /// A worker this lets go, its quest shared here no longer, is said
    /// of first ([`Self::says_let_go`]): a hand-over is judged by this
    /// with no look before it, and ends the link.
    #[must_use]
    pub fn waiting_on(&mut self) -> (usize, Vec<String>) {
        self.says_let_go();
        let files = self.waited_on();
        // Each quest's count, and how many of those came twice off their
        // hash, so a handover held by an old sender says so.
        let mut quests: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for (quest, file) in &files {
            let counts = quests.entry(quest).or_default();
            counts.0 += 1;
            if self
                .untrue
                .get(&((*quest).to_owned(), (*file).to_owned()))
                .is_some_and(|doubt| doubt.twice)
            {
                counts.1 += 1;
            }
        }
        let quests = quests
            .into_iter()
            .map(|(quest, (files, doubted))| {
                let mut said = vec![files.to_string()];
                if doubted > 0 {
                    said.push(format!("{doubted} sent twice off its hash"));
                }
                if self.refused.contains(quest) {
                    said.push("refused here and waiting on its retry".to_owned());
                }
                if self.full.contains_key(quest) {
                    said.push("past what a worker may write here".to_owned());
                }
                if self.long.get(quest).is_some_and(|long| !long.is_empty()) {
                    said.push("at paths longer than a worker may write".to_owned());
                }
                format!("{quest} ({})", said.join(", "))
            })
            .collect();
        (files.len(), quests)
    }

    /// Every file, by quest and key, that [`Self::waiting`] counts.
    fn waited_on(&self) -> BTreeSet<(&str, &str)> {
        let mut files: BTreeSet<(&str, &str)> = self
            .wanted
            .keys()
            .chain(&self.unanswered)
            .map(|(quest, file)| (quest.as_str(), file.as_str()))
            .collect();
        for (quest, queued) in &self.to_want {
            files.extend(queued.iter().map(|file| (quest.as_str(), file.as_str())));
        }
        // A quest its worker has written all it may of counts the file
        // refused as it filled, and each file at a path too long to
        // write: none is asked for, yet the worker holds what this end
        // doesn't. Only while the worker may write the quest, so taking
        // the writing back lets a worker held so go, and only while it
        // is shared here: one another link's look stopped, which this
        // link hears nothing of, is taken nothing of any longer. A
        // ledger that can't be told to be there or not counts as there,
        // so a fault here holds a machine rather than letting it go.
        let ledgers = self.places.ledgers();
        let shared = |quest: &String| ledgers.shares(quest) || ledgers.look(quest).is_err();
        let written = |quest: &String| self.writes(quest) && shared(quest);
        let full = self.full.iter().filter(|(quest, _)| written(quest));
        files.extend(full.map(|(quest, file)| (quest.as_str(), file.as_str())));
        let long = self.long.iter().filter(|(quest, _)| written(quest));
        let long = long.flat_map(|(quest, files)| files.iter().map(move |file| (quest, file)));
        files.extend(long.map(|(quest, file)| (quest.as_str(), file.as_str())));
        // A ledger that can't be read counts every file kept of its quest,
        // so a fault here holds a machine rather than letting it go.
        for (quest, kept) in self.refused_holds.iter().chain(&self.held_back) {
            let ledger = self.places.ledgers().look(quest).ok();
            let carried = ledger
                .as_deref()
                .map(|ledger| (ledger, self.quest(quest, ledger)));
            files.extend(
                kept.iter()
                    .filter(|(file, theirs)| {
                        carried.as_ref().is_none_or(|(ledger, carrying)| {
                            self.still_takes(quest, ledger, carrying, file, theirs)
                        })
                    })
                    .map(|(file, _)| (quest.as_str(), file.as_str())),
            );
        }
        files
    }

    /// Whether this end would still take file `key`, which the other end
    /// holds at `theirs`, against what `ledger` holds of it here, as
    /// [`Self::held_each`] settles one: sending for it, or applying its
    /// deletion, which needs nothing sent but is still to be done here.
    /// Not what `quest`, of id `id`, doesn't carry over this link, nor a
    /// copy older than a deletion forgotten here, which is refused, nor
    /// one this end holds as far or newer, nor one written apart while
    /// this end doesn't settle. A scratch folder the other end named is
    /// carried, though this end's ledger doesn't name it yet: a refused
    /// quest's folder whose own copy couldn't move aside is named only by
    /// its retry, which then takes it.
    fn still_takes(
        &self,
        id: &str,
        ledger: &Ledger,
        quest: &Quest,
        key: &str,
        theirs: &State,
    ) -> bool {
        let named_there = |shared: &Shared| {
            shared.place == Place::Scratch
                && self.theirs.as_ref().is_some_and(|told| {
                    let folder = shared.path.split('/').next().unwrap_or_default();
                    told.scratch
                        .get(id)
                        .is_some_and(|named| named.contains(folder))
                })
        };
        let Some(shared) =
            shared_of(key).filter(|shared| quest.carries(shared) || named_there(shared))
        else {
            return false;
        };
        if ledger.forgotten_over(key, theirs).is_some() {
            return false;
        }
        match settle(&shared, &ledger.state_of(key), theirs) {
            Settled::Keep => false,
            Settled::Merge(_) | Settled::Beside => self.settles(),
            Settled::Take => true,
        }
    }

    /// What the shared quests' sessions should hear since last asked, as
    /// findings this machine's node sends: from `mycelium@<machine>`, since
    /// it is no session, with any dash in the machine's name made `_`, as a
    /// mesh id parts its sender from the rest by dashes.
    pub fn findings(&mut self) -> Vec<Draft> {
        std::mem::take(&mut self.findings)
    }

    /// Tells the sessions on quest `id` that its file `key` was written on
    /// both machines apart, and where the other's now is.
    fn kept_beside(&mut self, id: &str, key: &str, beside: &str) {
        self.tell(
            id,
            &format!(
                "{key} of {id} was written on {other} and {here} apart. {here} kept its own, \
                 and {other}'s is beside it on {here} as {beside}: read both and keep what \
                 each says.",
                other = self.other,
                here = self.machine,
            ),
        );
    }

    /// Tells the sessions on quest `id` `text`, escaped, since what it
    /// names may be the other end's words, or says it in the log where
    /// their group can't be read.
    fn tell(&mut self, id: &str, text: &str) {
        let text = crate::declared::controls_escaped(text);
        // The group is named by the quest's id and the parents its README
        // names, each the worker's word alone in a quest it began, so it
        // could name the group of any quest's sessions.
        if self.places.begun(id) {
            said!("{text} (a worker began {id}, so no group of sessions was told)");
            return;
        }
        match self.places.group(id) {
            Some(group) => self.findings.push(Draft {
                from: format!("mycelium@{}", self.machine.replace('-', "_")),
                groups: vec![group],
                intent: Some(Intent::Finding),
                text,
                re: None,
                realm: None,
                proposes: false,
            }),
            None => said!("{text} (its sessions' group couldn't be read, so none was told)"),
        }
    }

    /// Keeps file `key` of quest `id`, found changed other than by a look,
    /// for the next look to say.
    fn unsay(&mut self, id: &str, key: &str) {
        self.unsaid
            .entry(id.to_owned())
            .or_default()
            .insert(key.to_owned());
    }

    /// Whether taking up quest `id`, ended here and shared here no
    /// longer, brings a record back for the one it moves aside: the
    /// other end's last Shares names it live, as one reopened there is,
    /// and what it holds of it, `files`, has a README whose changes are
    /// not this machine's alone. Anything less would move the ended record aside for
    /// nothing, or for an older one: what the other end said before it
    /// stopped too, a link's Holds heard before its first Shares, an end
    /// whose own record was moved aside and so names the quest live with
    /// nothing of it to give, or one that never heard of the end and
    /// holds only a README this machine wrote, so no newer than the one
    /// that ended here, as a laptop away while a quest ends does; or one
    /// another machine once changed that holds no change the README this
    /// machine stopped sharing lacked ([`Ledgers::stopped_at`]), as that
    /// laptop holds where it wrote to the quest before it left. A machine
    /// that held the end is held to no such version where every change
    /// its README counts is its own: its ledger began anew as it shared
    /// the quest again, so a README of another hash than the one that
    /// ended is one it changed since. One counting another machine's
    /// changes is a copy it took from a third, held to the version as
    /// any. What it lacks, it says.
    fn brings_back(&self, id: &str, files: &BTreeMap<String, State>) -> Result<(), &'static str> {
        let Some(theirs) = self.theirs.as_ref() else {
            return Err("has said nothing yet of what it shares");
        };
        if !theirs.quests.contains(id) {
            return Err("no longer shares it");
        }
        if theirs.ended.contains(id) {
            return Err("says it has ended there too");
        }
        let Some(readme) = files.get(README) else {
            return Err("says it is live in a Holds that names no README of it");
        };
        if readme.hash.is_none() {
            return Err("says it is live but holds no README of it");
        }
        if !readme.version.is_unchanged() && readme.version.of(&self.machine) == readme.version {
            return Err("holds only a README this machine wrote, none newer than its end");
        }
        let Some(stopped) = self.places.ledgers().stopped_at(id) else {
            return Ok(());
        };
        // Begun anew: every change it counts is that machine's own. One
        // counting another's is a copy it took, held to what was kept.
        let anew = readme.version.of(&self.other) == readme.version;
        if anew && stopped.held.contains(&self.other) && readme.hash != stopped.readme.hash {
            return Ok(());
        }
        match readme.version.against(&stopped.readme.version) {
            Standing::Older | Standing::Same => {
                Err("holds a README with no change the one that ended here lacks")
            }
            _ => Ok(()),
        }
    }

    /// Whether quest `id` has ended at the other end as far as this end
    /// knows: it said so, or it no longer names it at all.
    fn has_ended_there(&self, id: &str) -> bool {
        self.theirs
            .as_ref()
            .is_some_and(|theirs| theirs.ended.contains(id) || !theirs.quests.contains(id))
    }

    /// Stops sharing quest `id`, ended here and at the other end, once
    /// its scratch here is taken away ([`Self::swept`]), saying whether
    /// this look is done with it. One a worker's README ended
    /// ([`Ledger::ended_by`]) stops at once with none of its scratch
    /// here taken away, said with where that is: a worker given a quest
    /// to write may end it, never have this machine's files of it swept
    /// at its word. Whose end it is is read holding the ledger, as the
    /// take of a worker's README holds it from before the README is
    /// written, so a look between the two reads both or neither; one
    /// another link stopped since this look began is let be, its ledger
    /// gone with whose end it was. Either end takes the quest back from
    /// every worker it was given to once its sharing has stopped
    /// ([`Self::takes_back_ended`]).
    fn stops_ended(&mut self, ledgers: &Ledgers, id: &str) -> io::Result<bool> {
        let ended_by = {
            let held = ledgers.hold(id)?;
            if !ledgers.shares(id) {
                return Ok(true);
            }
            if !self.places.ended(id) {
                return Ok(false);
            }
            held.ledger.ended_by.clone()
        };
        let Some(worker) = ended_by else {
            if !self.swept(id) {
                return Ok(false);
            }
            let why = format!("has ended here and on {}", self.other);
            self.stop(ledgers, id, &why)?;
            self.takes_back_ended(id);
            return Ok(true);
        };
        let scratch = self.places.scratch.join(id);
        if scratch.exists() {
            said!(
                "{id}'s scratch here is kept, at {}, since what {worker}, a worker, wrote \
                 of it ended it, and no worker's word takes this machine's files away",
                scratch.display()
            );
        }
        let why = format!("was ended by what {worker}, a worker, wrote of it");
        self.stop(ledgers, id, &why)?;
        self.takes_back_ended(id);
        Ok(true)
    }

    /// Takes quest `id`, ended and just stopped, back from every worker
    /// it was given to ([`Places::take_back_from_all`]), saying which.
    /// Nothing but an unshare naming the worker took a gift away, so a
    /// quest that ended, opened and shared again was its worker's to
    /// write again, unasked.
    ///
    /// Once the stop has gone through, never before: a worker's link
    /// looks only at what its worker is given, so a gift taken ahead of
    /// a stop that then failed would leave that link never to try the
    /// stop again. And it fails nothing: a gift that can't be taken
    /// away is said, with why, and stands. Failing
    /// the look would keep the link from saying anything of any quest
    /// for as long as the mark stood, which no later look would mend.
    fn takes_back_ended(&self, id: &str) {
        let (taken, left) = self.places.take_back_from_all(id);
        let escaped = |names: &[String]| crate::declared::controls_escaped(&names.join(", "));
        if !taken.is_empty() {
            said!(
                "{id} has ended, so it is taken back from each worker it was given \
                 to: {}",
                escaped(&taken)
            );
        }
        if !left.is_empty() {
            said!(
                "{id} has ended, but it couldn't be taken back from {}: each such \
                 gift stands and isn't tried again, for `mycelium unshare {id} \
                 --from MACHINE`, naming the worker, to take once that is mended",
                escaped(&left)
            );
        }
    }

    /// Forgets whose writing ended quest `id`, whose README here says it
    /// is live: a worker's end stands only while the quest stays ended,
    /// so one a person set live again and ends later is the person's to
    /// end. Only a README read as text that says so is live: one that
    /// isn't there or can't be read, as one a program is replacing is
    /// for a moment, says nothing, and whose end it is stands. Read
    /// again holding the ledger, as a worker's take keeps whose end it
    /// is before it writes the README that says so. Answers the ledger
    /// as it stands after.
    fn lives_again(&self, ledgers: &Ledgers, id: &str) -> io::Result<Arc<Ledger>> {
        {
            let mut held = ledgers.hold(id)?;
            let readme = fs::read_to_string(self.places.record(id).join("README.md"));
            let live = ledgers.shares(id) && readme.is_ok_and(|readme| !has_ended(&readme));
            if live && held.ledger.ended_by.take().is_some() {
                held.keep()?;
            }
        }
        ledgers.look(id)
    }

    /// Enters in quest `id`'s held ledger whose writing ends it, as
    /// `body` is about to be written as file `key` of it on a link to
    /// a worker: nothing unless the file is its README. That is the
    /// worker's README taken whole or the merge of it with the one
    /// here, since either may say the quest ended where the one here
    /// didn't. The end is the worker's where `body` says the quest
    /// ended and this machine's README doesn't, nobody's where `body`
    /// says it is live, and as it stood where both say it ended, since
    /// a person's end a worker writes again is the person's still.
    /// `body` is read as this machine's README is ([`Places::ended`]),
    /// and is text, since a worker's README that isn't is never
    /// written ([`Self::may_write`]). A worker's end is kept before
    /// its README is written, so a README that ended the quest is never
    /// on disk with no word of whose writing it is.
    fn ends_by_worker(
        &self,
        (id, key): (&str, &str),
        held: &mut Held,
        body: Option<&[u8]>,
    ) -> io::Result<()> {
        if !self.worker || key != README {
            return Ok(());
        }
        let ends = body.is_some_and(|body| std::str::from_utf8(body).is_ok_and(has_ended));
        let ended_by = match (ends, self.places.ended(id)) {
            (false, _) => None,
            (true, false) => Some(self.other.clone()),
            (true, true) => return Ok(()),
        };
        if held.ledger.ended_by == ended_by {
            return Ok(());
        }
        held.ledger.ended_by = ended_by;
        if held.ledger.ended_by.is_some() {
            held.keep()?;
        }
        Ok(())
    }

    /// Takes ended quest `id`'s scratch away on this machine, as
    /// concluding it did where it ended, saying whether it is gone, but
    /// for this machine's own copies moved aside in it before it was
    /// shared, which are kept ([`take_away_keeping_aside`]). One a
    /// process works inside is let be, and tried again a minute on, with
    /// the quest still shared meanwhile; one that can't be removed is left
    /// and said, since trying again won't help.
    fn swept(&mut self, id: &str) -> bool {
        if self
            .sweep_again
            .get(id)
            .is_some_and(|again| Instant::now() < *again)
        {
            return false;
        }
        let scratch = self.places.scratch.join(id);
        match take_away_keeping_aside(&scratch, self.users.as_ref()) {
            Removal::Removed => {
                said!("{id} has ended, so its scratch here is taken away");
            }
            Removal::Kept(kept) => {
                let kept: Vec<String> =
                    kept.iter().map(|path| path.display().to_string()).collect();
                said!(
                    "{id} has ended, so its scratch here is taken away, but for this machine's own copies moved aside before it was shared, kept at {}",
                    kept.join(", ")
                );
            }
            Removal::Absent => {}
            Removal::InUse => {
                self.sweep_again
                    .insert(id.to_owned(), Instant::now() + SWEEP_AGAIN);
                return false;
            }
            Removal::Stuck(error) => {
                said!(
                    "{id} has ended, but its scratch at {} couldn't be taken away: {error}",
                    scratch.display()
                );
            }
        }
        self.sweep_again.remove(id);
        true
    }

    /// Whether this end settles files written apart: always against a
    /// worker, whose own settling this end would take for newer.
    fn settles(&self) -> bool {
        self.worker || self.machine < self.other
    }

    /// Looks at every shared quest for changes, saying which quests are
    /// shared if that changed, everything held of a quest newly shared,
    /// and what changed of the rest, then asks for the next of each
    /// quest's files in its turn ([`Self::ask_in_turn`]), even where a
    /// quest's look fails, so one quest never stops every other's turns,
    /// and each outbox file passed over that the node's list now names
    /// ([`Self::outbox_again`]).
    ///
    /// # Errors
    ///
    /// Where the look fails and no file was asked for in its turn.
    pub fn look(&mut self) -> io::Result<Vec<Say>> {
        // What a worker said of a quest given it since is asked for with
        // the turns, so a look that fails loses none of it.
        let mut turns = self.hear_ungiven_holds();
        turns.extend(self.hear_stopped_holds());
        self.says_let_go();
        turns.extend(self.hear_marked_since());
        // Turns are taken after the look, so a quest it stops sharing has
        // none of its files asked.
        let looked = self.look_quests();
        turns.extend(self.ask_in_turn());
        turns.extend(self.outbox_again());
        match looked {
            Ok(mut says) => {
                says.extend(turns);
                Ok(self.outbound(says))
            }
            Err(error) if turns.is_empty() => Err(error),
            Err(error) => {
                said!("sharing quests with {}: {error}", self.other);
                Ok(self.outbound(turns))
            }
        }
    }

    /// Tells the log of each quest whose worker, the other end, is let
    /// go holding files refused of it ([`Self::waited_on`]: the one
    /// refused as the quest filled, and those at paths too long to
    /// write) because the quest is shared here no longer, as another
    /// link's look stops it, of which this link hears nothing: the
    /// worker may then leave holding files no other machine has. Said
    /// of a quest this link found its worker waited on for
    /// ([`Self::waited`]), which this keeps of each still shared. So
    /// one whose writing the stop itself took back, as an ended
    /// quest's is, is said of; one this found with its writing taken
    /// back while it was shared, the worker let go then, is not; and
    /// it is said once, until the wait stands again. A ledger that
    /// can't be told to be there or not changes nothing and says
    /// nothing, the wait holding it as there. A quest this link stops
    /// is said of as it stops ([`Self::stopped`]). Run at each look
    /// and before the wait is read ([`Self::waiting_on`]). No ledger
    /// is opened where nothing was refused.
    fn says_let_go(&mut self) {
        if !self.worker || (self.full.is_empty() && self.long.is_empty()) {
            return;
        }
        let ledgers = self.places.ledgers();
        let kept: BTreeSet<String> = self.full.keys().chain(self.long.keys()).cloned().collect();
        for quest in kept {
            if ledgers.shares(&quest) {
                self.keep_waited(&quest);
            } else if ledgers.look(&quest).is_ok() {
                self.say_let_go(&quest);
            }
        }
    }

    /// Keeps whether the other end, a worker, may write quest `id`,
    /// shared here, and so is waited on for what was refused of it
    /// ([`Self::waited`]): as it stands now, since a stop may take the
    /// writing back, after which nothing tells whether it was waited
    /// on until then.
    fn keep_waited(&mut self, id: &str) {
        if self.writes(id) {
            self.waited.insert(id.to_owned());
        } else {
            self.waited.remove(id);
        }
    }

    /// Tells the log that the other end, a worker, is waited on no
    /// longer for the files refused of quest `id`, shared here no
    /// longer, where this link found it waited on for them
    /// ([`Self::waited`]), which it then is no longer. The count is
    /// this link's own, one for a quest that filled however many files
    /// the worker wrote past it, so the line says it as that; where it
    /// is none, nothing is said.
    fn say_let_go(&mut self, id: &str) {
        if !self.waited.remove(id) {
            return;
        }
        let long = self.long.get(id).map_or(0, BTreeSet::len);
        let files = usize::from(self.full.contains_key(id)) + long;
        // A worker that removed or renamed every file refused of the
        // quest, as its sessions are told to, holds nothing refused.
        if files == 0 {
            return;
        }
        said!(
            "{id} is shared here no longer, so {}, a worker, is waited on no longer for \
             the files this machine refused of it, {files} as this link counts them: \
             what it holds of the quest that this machine didn't take stays on that \
             worker alone",
            self.other
        );
    }

    /// Holds quest `id`'s ledger to enter what a look found: each file of
    /// the quest `shape` makes of the ledger held, scanned where it
    /// `scans`, and the clones found in the folders `walk` names. Kept
    /// where that holds something new, and answered with the ledger and
    /// the key of each file that changed. Held anew, not taken from the
    /// look, so nothing kept since is lost, and shaped from what is held,
    /// so a holder between them that moved its folders or set its record
    /// aside has its ledger scanned as it stands now. None where the
    /// quest was stopped since the look, so it is neither shared nor held.
    fn scan_held(
        ledgers: &Ledgers,
        id: &str,
        shape: impl Fn(&Ledger) -> Quest,
        machine: &str,
        scans: bool,
        walk: &BTreeSet<String>,
    ) -> io::Result<Option<(Arc<Ledger>, Vec<String>)>> {
        let mut held = ledgers.hold(id)?;
        // Stopped since the look, as another link may stop it: with the
        // ledger held, that stands, and nothing is kept or said that would
        // share the quest again.
        if !ledgers.shares(id) {
            return Ok(None);
        }
        let quest = shape(&held.ledger);
        let scan = if scans {
            held.ledger.scan(&quest, machine)?
        } else {
            Scan::default()
        };
        let found = quest.clones()?;
        let clones = clones_from(&held.ledger, walk, &found);
        let clones_changed = clones != held.ledger.clones;
        held.ledger.clones = clones;
        // A file deleted here drops out of what the other end holds.
        let dropped = scan.is_new && held.ledger.bound_theirs();
        // A file read and found as it was is kept as seen too, or every
        // look would read it again.
        if scan.is_new || clones_changed || dropped {
            held.keep()?;
        }
        Ok(Some((Arc::new(held.ledger), scan.changed)))
    }

    /// Takes up again each quest of the other end's refused here, and its
    /// scratch and clones, once the refusal's wait is over, returning what
    /// this end asks for of those that pass ([`Exchange::owed`]). Those
    /// refused again wait twice as long as before, to [`TAKE_UP_AT_MOST`].
    fn take_up_refused_when_due(&mut self) {
        if self
            .take_up_again
            .is_none_or(|again| again > Instant::now())
        {
            return;
        }
        let named = self
            .theirs
            .as_ref()
            .map(|theirs| theirs.quests.clone())
            .unwrap_or_default();
        for id in std::mem::take(&mut self.refused) {
            let taken = if named.contains(&id) && !self.places.ended(&id) {
                self.take_up(&id, &BTreeMap::new()).map(|_| ())
            } else {
                Ok(())
            };
            if let Err(error) = taken.and_then(|()| self.take_up_scratch(&id)) {
                self.refuse(&id, &error);
            }
        }
        self.hear_refused_holds();
        let wait = self.take_up_wait.saturating_mul(2).min(TAKE_UP_AT_MOST);
        self.wait_to_take_up(wait);
    }

    /// Has the quests refused, if any, taken up again `wait` from now, and
    /// the wait start over where none is.
    fn wait_to_take_up(&mut self, wait: Duration) {
        if self.refused.is_empty() {
            self.take_up_again = None;
            self.take_up_wait = TAKE_UP_AGAIN;
        } else {
            self.take_up_again = Some(Instant::now() + wait);
            self.take_up_wait = wait;
        }
    }

    /// Hears again what the other end said it holds of each quest refused
    /// before and taken up since ([`Exchange::refused_holds`]), keeping
    /// what this end asks for of them until it is said
    /// ([`Exchange::owed`]). Heard as a live Holds is, but one whose
    /// hearing fails is refused again and keeps what it holds for the
    /// next try, since that Holds isn't said again until it changes.
    fn hear_refused_holds(&mut self) {
        let passed: Vec<String> = self
            .refused_holds
            .keys()
            .filter(|id| !self.refused.contains(*id))
            .cloned()
            .collect();
        let mut wants = Vec::new();
        for id in passed {
            let Some(files) = self.refused_holds.remove(&id) else {
                continue;
            };
            if !self.takes(&id) {
                continue;
            }
            match self.take_holds(&id, &files) {
                Ok(Some(said)) => wants.extend(said),
                // Only what the hold refused is heard again, as it lifts.
                Ok(None) => {
                    if self.above_withheld() {
                        self.keep_back(id, files);
                    }
                }
                Err(error) => {
                    self.refuse(&id, &error);
                    self.refused_holds.entry(id).or_default().extend(files);
                }
            }
        }
        self.owed.extend(wants);
    }

    /// Whether what the other end, a worker, says it holds of quest `id`
    /// is kept to hear once it is given ([`Self::keep_ungiven`]): only of
    /// a quest this machine shares and hasn't given it, since what it
    /// holds of one this machine doesn't share is never asked of it.
    fn keeps_ungiven(&self, id: &str) -> bool {
        self.worker && !self.serves(id) && is_quest(id) && self.places.ledgers().shares(id)
    }

    /// Keeps what a worker says it holds of quest `id`, which this machine
    /// shares but hasn't given it ([`Self::keeps_ungiven`]), to hear once
    /// it is given ([`Exchange::ungiven_holds`]), up to [`MOST_FILES`]
    /// files a quest, as many as a shared quest holds.
    fn keep_ungiven(&mut self, id: String, files: BTreeMap<String, State>) {
        if !self.ungiven_holds.contains_key(&id) {
            said!(
                "{} holds {id}, not given it yet, so what it holds counts once it is",
                self.other
            );
        }
        let kept = self.ungiven_holds.entry(id).or_default();
        for (file, state) in files {
            let full = u64::try_from(kept.len()).map_or(true, |len| len >= MOST_FILES);
            if full && !kept.contains_key(&file) {
                continue;
            }
            kept.insert(file, state);
        }
    }

    /// A worker's Holds of a quest given it, over what it said of the quest
    /// before the give ([`Exchange::ungiven_holds`]), so a file it said
    /// since outranks what it said of that file before.
    fn over_ungiven(&mut self, say: Say) -> Say {
        match say {
            Say::Holds { quest, files } if self.worker && self.serves(&quest) => {
                let mut kept = self.ungiven_holds.remove(&quest).unwrap_or_default();
                kept.extend(files);
                Say::Holds { quest, files: kept }
            }
            other => other,
        }
    }

    /// Hears what a worker said it holds of each quest given it since
    /// ([`Exchange::ungiven_holds`]), as a live Holds is, answering what
    /// this end asks for of them. One whose hearing fails is kept for the
    /// next look, since that Holds isn't said again until it changes.
    fn hear_ungiven_holds(&mut self) -> Vec<Say> {
        let given: Vec<String> = self
            .ungiven_holds
            .keys()
            .filter(|id| self.serves(id))
            .cloned()
            .collect();
        let mut wants = Vec::new();
        for quest in given {
            let Some(files) = self.ungiven_holds.remove(&quest) else {
                continue;
            };
            let holds = Say::Holds {
                quest: quest.clone(),
                files: files.clone(),
            };
            match self.hear(holds) {
                Ok(said) => wants.extend(said),
                Err(error) => {
                    said!("hearing what {} holds of {quest}: {error}", self.other);
                    self.ungiven_holds.insert(quest, files);
                }
            }
        }
        wants
    }

    /// Hears what the other end said it holds of each quest a person had
    /// stopped sharing here whose stop is lifted
    /// ([`Exchange::stopped_holds`]), shared here or not, as a live Holds
    /// is: the quest is taken up as one the other end shares, with the
    /// scratch and clones its last Shares named, and this end asks for
    /// what it lacks of them. One that fails is refused and tried again
    /// as any is.
    fn hear_stopped_holds(&mut self) -> Vec<Say> {
        if self.stopped_holds.is_empty() {
            return Vec::new();
        }
        let ledgers = self.places.ledgers();
        let again: Vec<String> = self
            .stopped_holds
            .keys()
            .filter(|id| !ledgers.unshared(id))
            .cloned()
            .collect();
        let mut wants = Vec::new();
        for quest in again {
            let files = self.lifted(&quest);
            let holds = Say::Holds {
                quest: quest.clone(),
                files: files.clone(),
            };
            match self.hear(holds) {
                Ok(said) => wants.extend(said),
                // Kept on, so it is heard at the next look.
                Err(error) => {
                    said!("hearing what {} holds of {quest}: {error}", self.other);
                    self.stopped_holds.insert(quest, files);
                }
            }
        }
        wants
    }

    /// What was kept of quest `id` while a person's stop of it stood
    /// here, let go of as that stop is lifted, with the quest taken up
    /// where the other end shares it and this end doesn't yet, and the
    /// scratch and clones the other end's last Shares named: neither is
    /// said again until it changes. A quest that can't be taken up is
    /// judged again as its Holds is heard. One shared here already, as
    /// one shared by name is, takes up only the folders its ledger
    /// doesn't name: those it shared as the person stopped it are its
    /// own still ([`Ledger::resume`]), never moved aside as new for the
    /// few files the other end said since.
    fn lifted(&mut self, id: &str) -> BTreeMap<String, State> {
        let files = self.stopped_holds.remove(id).unwrap_or_default();
        self.stopped_said.remove(id);
        if matches!(self.take_up(id, &files), Ok(true))
            && let Err(error) = self.take_up_scratch(id)
        {
            self.refuse_holding(id, &error, BTreeMap::new());
        }
        files
    }

    /// A Holds of a quest whose stop here is lifted, over what the other
    /// end said of it while the stop stood
    /// ([`Exchange::stopped_holds`]), so a file it said since outranks
    /// what it said of that file before.
    fn over_stopped(&mut self, say: Say) -> Say {
        match say {
            Say::Holds { quest, files }
                if self.stopped_holds.contains_key(&quest)
                    && !self.places.ledgers().unshared(&quest) =>
            {
                let mut kept = self.lifted(&quest);
                kept.extend(files);
                Say::Holds { quest, files: kept }
            }
            other => other,
        }
    }

    /// Takes up again, once a look, the quests refused here whose wait is
    /// over ([`Self::take_up_refused_when_due`]), or, where the hold on the
    /// quests above has lifted, all the other end shares, the refused with
    /// the rest ([`Self::take_up_held_back`]), answering what that replay
    /// asks for.
    fn retake(&mut self) -> Option<Vec<Say>> {
        if self.above == Above::Lifted {
            return Some(self.take_up_held_back());
        }
        self.take_up_refused_when_due();
        None
    }

    /// Looks at every shared quest as [`Self::look`] does, asking for no
    /// file in its turn.
    fn look_quests(&mut self) -> io::Result<Vec<Say>> {
        self.cloning.reap();
        let replay = self.retake();
        let ledgers = self.places.ledgers();
        let mut shares = BTreeMap::new();
        let mut holds = Vec::new();
        let mut whole = BTreeSet::new();
        let mut quests = ledgers.quests()?;
        quests.retain(|id| self.serves(id));
        let looked: BTreeSet<&String> = self.told.keys().chain(&self.passed_over).collect();
        let decide = std::mem::take(&mut self.above_again)
            || quests.len() != looked.len()
            || quests.iter().any(|id| !looked.contains(id));
        let mut passed_over = BTreeSet::new();
        for id in quests {
            let ended = self.places.ended(&id);
            if ended && self.has_ended_there(&id) && self.stops_ended(&ledgers, &id)? {
                continue;
            }
            if decide && self.spent_here(&ledgers, &id)? {
                let why = "was shared for the quests under it, and none is shared now";
                self.stop(&ledgers, &id, why)?;
                continue;
            }
            // Looked at without holding it, since most looks change
            // nothing, and held only when the look must write it.
            let looked = ledgers.look(&id)?;
            if !looked.above && self.ends_stopped(&ledgers, &id)? {
                continue;
            }
            if self.withholds(&looked) {
                passed_over.insert(id);
                continue;
            }
            let looked = if !ended && looked.ended_by.is_some() {
                self.lives_again(&ledgers, &id)?
            } else {
                looked
            };
            // A quest newly said, or whose whole record this link carries
            // now where it carried only its README, or the other way, is
            // walked and said whole. So is one said ended and live again:
            // the other end may have stopped sharing it meanwhile, and
            // takes it up again only from what this Holds names.
            let carried = self.quest(&id, &looked);
            let reopened = self.told.get(&id).is_some_and(|told| told.ended && !ended);
            let anew = !self.told.contains_key(&id)
                || reopened
                || self.whole.contains(&id) == carried.readme_alone;
            let (walk, record) = self.watch.to_look_at(&id, &looked.scratch);
            let record = record || anew;
            // A record waiting to move aside is none of the shared quest's,
            // so only its scratch is walked.
            let quest = carried.clone().walking(&walk).record_waits(looked.aside);
            // A quest nothing was heard to change in isn't walked, so an
            // idle look reads no file's size and time.
            let scans = record || !walk.is_empty();
            let found = quest.clones()?;
            let writes = scans || clones_from(&looked, &walk, &found) != looked.clones;
            let held = if writes {
                let shape = |ledger: &Ledger| {
                    let quest = self.quest(&id, ledger).walking(&walk);
                    quest.record_waits(ledger.aside)
                };
                Self::scan_held(&ledgers, &id, shape, &self.machine, scans, &walk)?
            } else {
                Some((looked, Vec::new()))
            };
            // Stopped since the look, so it is left out as a quest stopped
            // before it would be.
            let Some((ledger, scanned)) = held else {
                continue;
            };
            if !carried.readme_alone {
                whole.insert(id.clone());
            }
            let mut changed: BTreeSet<String> = scanned.into_iter().collect();
            let ledger = self.sent_held(&ledgers, &id, ledger, &mut changed)?;
            changed.extend(self.unsaid.remove(&id).unwrap_or_default());
            changed.extend(self.moved_since_looked(&id, &ledger));
            self.above_again |= changed.contains(README);
            let files = self.files_said(&id, &ledger, (!anew).then_some(&changed), &carried);
            if !files.is_empty() || anew {
                holds.extend(holds_of(&id, files));
            }
            let reads = self.worker && !self.sent_whole(&id);
            shares.insert(id, told_of(&ledger, (carried.readme_alone, reads), ended));
        }
        // Which folders are shared is said first, so the other end carries
        // a newly named folder's files by the time it hears of them.
        let mut says = Vec::new();
        if shares != self.told {
            says.push(shares_said(&shares));
        }
        says.extend(holds);
        says.append(&mut self.owed);
        // What stayed home is forgotten with a quest said no longer, and
        // once this look said it to a worker given the quest to write,
        // or given its attachments, which are all of it that stayed.
        self.home.retain(|id, home| {
            let freed = std::mem::take(&mut home.freed);
            home.keys.retain(|key| !freed.contains(key));
            let left = freed.is_empty() || !home.keys.is_empty();
            !home.said && left && shares.contains_key(id)
        });
        self.told = shares;
        self.whole = whole;
        self.passed_over = passed_over;
        // What was kept back is let go only once the look that heard it
        // stands, so a look that fails hears it all again at the next.
        if let Some(wants) = replay {
            says.extend(wants);
            self.held_back.clear();
            self.above = Above::Carried;
        }
        Ok(says)
    }

    /// The keys of quest `id`'s files whose state in `ledger` moved since
    /// this link's last look and that the other end hasn't said it holds
    /// so. A change one link's look finds is entered in the ledger every
    /// link shares, so each other link's look finds the file as it was:
    /// a quest shared with a laptop and a room reached only the first to
    /// look (QEST-20261118-722ILC's scratch, 3 Dec).
    fn moved_since_looked(&mut self, id: &str, ledger: &Arc<Ledger>) -> Vec<String> {
        let Some(before) = self.looked_at.insert(id.to_owned(), Arc::clone(ledger)) else {
            return Vec::new();
        };
        if Arc::ptr_eq(&before, ledger) {
            return Vec::new();
        }
        let moved: BTreeMap<String, State> = ledger
            .files
            .iter()
            .filter(|(key, entry)| {
                before
                    .files
                    .get(*key)
                    .is_none_or(|was| was.hash != entry.hash || was.version != entry.version)
            })
            .map(|(key, entry)| (key.clone(), entry.state()))
            .collect();
        let none = BTreeMap::new();
        let held = ledger
            .theirs
            .get(&self.other)
            .or_else(|| ledger.read.get(&self.other))
            .unwrap_or(&none);
        super::reached::lacking(&moved, held)
    }

    /// The state of each file of `ledger` this link says: those whose keys
    /// `changed`, or every one where that is none, as for a quest said
    /// anew. A file this link no longer carries, such as a parent's
    /// journey once its README alone crosses, is left unsaid.
    fn files_said(
        &mut self,
        id: &str,
        ledger: &Ledger,
        changed: Option<&BTreeSet<String>>,
        carried: &Quest,
    ) -> BTreeMap<String, State> {
        fn folder(key: &str) -> Option<&str> {
            key.rsplit_once('/').map(|(folder, _)| folder)
        }
        // One withheld for its size is judged again where a done file
        // beside it changed, as a carry may name it since, and with every
        // file where the quest is said anew, but at no other look, as
        // each judging reads the done files; one gone since is forgotten.
        let mut large = self.too_large.remove(id).unwrap_or_default();
        large.retain(|key, _| {
            ledger
                .files
                .get(key)
                .is_some_and(|entry| entry.hash.is_some())
        });
        // What stayed home from a worker given the quest only to read
        // is said once it is given the quest to write, and its
        // attachments once it is given those whole.
        // They are let go only once the look that says them stands
        // ([`Self::look_quests`]), so a look that fails says them again.
        // A worker given a seat is left what a reader is.
        let reads = self.worker && !self.sent_whole(id);
        let attached = reads && self.places.given_attachments(&self.other, id);
        let given = self.home.get_mut(id).map(|home| {
            if reads {
                let owed = |key: &&String| attached && is_attachment(key);
                home.freed = home.keys.iter().filter(owed).cloned().collect();
                home.freed.clone()
            } else {
                home.said = true;
                home.keys.clone()
            }
        });
        let given = given.unwrap_or_default();
        let states: BTreeMap<String, State> = match changed {
            None => ledger.states(),
            Some(changed) => {
                let done = |key: &&String| key.ends_with(crate::carry::through::DONE);
                let named_in: BTreeSet<&str> = changed
                    .iter()
                    .filter(done)
                    .filter_map(|key| folder(key))
                    .collect();
                let beside = |key: &String| folder(key).is_some_and(|at| named_in.contains(at));
                // Or where a carry beside it was written or started
                // since, as one taken again may say what it said.
                let again = large
                    .iter()
                    .filter(|(key, was)| beside(key) || was.as_of != carries_as_of(ledger, key))
                    .map(|(key, _)| key);
                // And one said before the start of its carry was marked
                // is judged as the mark is found, which may withhold it.
                let marked = large_beside_marks(carried, ledger, changed);
                changed
                    .iter()
                    .chain(again)
                    .chain(&marked)
                    .chain(&given)
                    .filter_map(|key| Some((key.clone(), ledger.files.get(key)?.state())))
                    .collect()
            }
        };
        self.too_large.insert(id.to_owned(), large);
        let worker = self.worker;
        let said = states
            .into_iter()
            .filter(|(key, _)| shared_of(key).is_some_and(|shared| carried.carries(&shared)))
            .filter(|(key, _)| !worker || !gate::withheld(key))
            .collect();
        // What stays home from a reader is judged first, so the log
        // says of none of it that it is withheld for its size, or no
        // longer withheld, while it stays home all the same.
        // Whether the attachments are given is read once a look,
        // above, so what the look lets go is what it says: a mark
        // written as the look runs is the next look's. Whether the
        // quest is given to write is read apart, before it.
        let said = if reads {
            self.leaves_home(id, carried, ledger, said, attached)
        } else {
            said
        };
        said.into_iter()
            .filter(|(key, _)| !self.withholds_large(id, carried, ledger, key))
            .collect()
    }

    /// Whether file `key` of quest `id` stays home from the other end, a
    /// worker given the quest only to read, as one such a worker has no
    /// use for ([`home_from_a_reader`]): anything of the quest's
    /// scratch, and an attachment past [`READER_LARGEST`] unless it
    /// was given the quest's attachments whole
    /// ([`Places::give_attachments`]). Three are
    /// sent it all the same: a gate's or a lend's result, since its ask
    /// waits on it; one it asked for by name ([`Self::hear_name`]); and
    /// one it said it holds as this end does, as it does the request
    /// and the bundle of a gate it asked, which it is told is held here
    /// as any other.
    fn stays_home(&self, id: &str, quest: &Quest, ledger: &Ledger, key: &str) -> bool {
        let attached = is_attachment(key) && self.places.given_attachments(&self.other, id);
        self.stays_home_from(id, quest, ledger, key, attached)
    }

    /// Whether file `key` of quest `id` stays home as
    /// [`Self::stays_home`] says, the worker being given the quest's
    /// attachments whole or not as `attached` says, for a look, which
    /// reads whether they are given once for all it says.
    fn stays_home_from(
        &self,
        id: &str,
        quest: &Quest,
        ledger: &Ledger,
        key: &str,
        attached: bool,
    ) -> bool {
        if attached && is_attachment(key) {
            return false;
        }
        home_from_a_reader(quest, ledger, key)
            && !gate::is_result(key)
            && !self
                .by_name
                .get(id)
                .is_some_and(|named| named.contains(key))
            && !holds_as_here(ledger, &self.other, key)
    }

    /// Whether file `key` of quest `id` is sent the other end for no
    /// ask: one withheld for its size ([`Self::withheld_for_size`]) or
    /// that stays home from a worker given the quest only to read
    /// ([`Self::stays_home`]).
    fn unsent(&self, id: &str, quest: &Quest, ledger: &Ledger, key: &str) -> bool {
        self.withheld_for_size(id, quest, ledger, key)
            || self.worker && !self.sent_whole(id) && self.stays_home(id, quest, ledger, key)
    }

    /// Keeps file `key` of quest `id`, asked for and sent nothing, with
    /// what stays home from a worker given the quest only to read
    /// ([`Self::stays_home`]), where it is one of those and stands. No
    /// look need have left it home: one said the worker while it wrote
    /// the quest, or before it grew past the bound, no look since
    /// found changed. The worker asks again only for what it is said
    /// again: given the quest to write, it is said this one with the
    /// rest. The log says the first such ask of a quest on this link,
    /// and none after it until what stays home is kept no longer, a
    /// look having said it so or said the quest to the worker no more
    /// ([`Self::look_quests`]), so whoever wonders why the worker's
    /// asks go unanswered can see.
    fn asked_at_home(&mut self, id: &str, quest: &Quest, ledger: &Ledger, key: &str) {
        let stands = |entry: &Entry| entry.hash.is_some();
        if self.worker
            && !self.sent_whole(id)
            && ledger.files.get(key).is_some_and(stands)
            && self.stays_home(id, quest, ledger, key)
        {
            let (how, whole) = if self.writes(id) {
                ("a seat on the quest", "to write whole")
            } else {
                ("the quest only to read", "to write")
            };
            let kept = self.home.entry(id.to_owned()).or_default();
            kept.keys.insert(key.to_owned());
            if !std::mem::replace(&mut kept.asked, true) {
                said!(
                    "{} of {}, asked for by {}, a worker given {how}, \
                     is not sent it, nor is any other it asks for that stays home from \
                     a reader, of which no more is said: given the quest {whole}, it \
                     is said each",
                    crate::declared::controls_escaped(key),
                    crate::declared::controls_escaped(id),
                    self.other,
                );
            }
        }
    }

    /// What is left of `said`, the files of quest `id` about to be said
    /// to a worker given it only to read, without those that stay home
    /// from it ([`Self::stays_home`]). One deleted here is said all the
    /// same, as a deletion sends nothing. The log says how many stay
    /// and their bytes at the first look that leaves one home, and of
    /// those that join them nothing, for as long as this link says the
    /// quest so, so a seat that lacks one can see why. It says so
    /// again at the first look that leaves one home once the quest's
    /// attachments are given the worker whole, as `attached` says, or
    /// taken back, since the line names which kinds stay.
    fn leaves_home(
        &mut self,
        id: &str,
        quest: &Quest,
        ledger: &Ledger,
        said: BTreeMap<String, State>,
        attached: bool,
    ) -> BTreeMap<String, State> {
        let (home, said): (BTreeMap<_, _>, BTreeMap<_, _>) =
            said.into_iter().partition(|(key, state)| {
                state.hash.is_some() && self.stays_home_from(id, quest, ledger, key, attached)
            });
        // Given to write and taken back before a look stood, they stay
        // home again.
        if let Some(kept) = self.home.get_mut(id) {
            kept.said = false;
        }
        if home.is_empty() {
            return said;
        }
        let (how, whole) = if self.writes(id) {
            ("a seat on it", "to write whole")
        } else {
            ("it only to read", "to write")
        };
        let kept = self.home.entry(id.to_owned()).or_default();
        kept.keys.extend(home.keys().cloned());
        if kept.logged.replace(attached) != Some(attached) {
            let length = |key: &String| {
                let seen = ledger.files.get(key).and_then(|entry| entry.seen);
                let seen = seen.or_else(|| quest.seen_of(&shared_of(key)?).ok().flatten());
                seen.map(|seen| seen.len)
            };
            // One given the quest's attachments whole is left none of
            // them, so the line names its scratch alone.
            let kinds = if attached {
                "its scratch, its attachments being given it whole".to_owned()
            } else {
                format!("its scratch, and each attachment of over {READER_LARGEST} bytes")
            };
            said!(
                "{} of the files of {}, {} bytes in all, stay home from {}, a worker given \
                 {how}, as does each that joins them, unsaid: {kinds}; given it \
                 {whole}, it is said them as any worker is",
                home.len(),
                crate::declared::controls_escaped(id),
                home.keys().filter_map(length).sum::<u64>(),
                self.other,
            );
        }
        said
    }

    /// Enters in quest `id`'s ledger that the other end, a worker, holds
    /// each gate's file it sent here, on this link ([`Self::gate_whole`])
    /// or one before ([`Self::sent_before`]),
    /// that `ledger` holds now as it was sent, naming each in `changed`
    /// so it is said held, and answering the ledger as it is kept. The
    /// worker's word that it holds one came before this machine held the
    /// file, so the ledger kept none of it ([`Ledger::read_by`]), and a
    /// bundle past what a worker is sent would be withheld back from it.
    /// One no look found yet waits for the look that does, whatever the
    /// ledger holds of its key from before, as does each where the
    /// ledger can't be held or kept now. One a look found changed from
    /// what was sent, named in `changed` as this is asked, is waited for
    /// no longer.
    fn sent_held(
        &mut self,
        ledgers: &Ledgers,
        id: &str,
        mut ledger: Arc<Ledger>,
        changed: &mut BTreeSet<String>,
    ) -> io::Result<Arc<Ledger>> {
        let Some(mut sent) = self.sent_here.remove(id) else {
            return Ok(ledger);
        };
        let found: BTreeSet<String> = sent
            .keys()
            .filter(|key| changed.contains(*key))
            .cloned()
            .collect();
        let as_sent = |ledger: &Ledger, sent: &BTreeMap<String, String>| {
            let held = |(key, hash): (&String, &String)| {
                let entry = ledger.files.get(key)?;
                (entry.hash.as_ref() == Some(hash)).then(|| (key.clone(), entry.state()))
            };
            sent.iter().filter_map(held).collect::<BTreeMap<_, _>>()
        };
        if !as_sent(&ledger, &sent).is_empty() {
            let other = &self.other;
            let enter = || -> io::Result<Option<(Arc<Ledger>, Vec<String>)>> {
                let mut held = ledgers.hold(id)?;
                // Stopped since the look: nothing is kept that would
                // share the quest again.
                if !ledgers.shares(id) {
                    return Ok(None);
                }
                let files = as_sent(&held.ledger, &sent);
                let keys = files.keys().cloned().collect();
                if held.ledger.read_by(other, files) {
                    held.keep()?;
                }
                Ok(Some((Arc::new(held.ledger), keys)))
            };
            match enter() {
                Ok(Some((kept, keys))) => {
                    changed.extend(keys);
                    ledger = kept;
                }
                Ok(None) => {}
                // Kept for the next look, so a look that failed forgets
                // nothing the worker sent.
                Err(error) => {
                    self.sent_here.insert(id.to_owned(), sent);
                    return Err(error);
                }
            }
        }
        // The ledger names a key it held before, deleted or not, until
        // a look finds the file the worker sent there.
        sent.retain(|key, hash| {
            let held = ledger.files.get(key).and_then(|entry| entry.hash.as_ref());
            held != Some(&*hash) && !found.contains(key)
        });
        if !sent.is_empty() {
            self.sent_here.insert(id.to_owned(), sent);
        }
        Ok(ledger)
    }

    /// Whether file `key` of `quest` is withheld from the other end for
    /// its size: a worker is sent none [`too_large_for_worker`] but one
    /// it said it holds as this end does, as a gate's bundle it sent here
    /// is, which it is told is held here as any other.
    fn withheld_for_size(&self, id: &str, quest: &Quest, ledger: &Ledger, key: &str) -> bool {
        (self.worker || self.sibling())
            && !self
                .by_name
                .get(id)
                .is_some_and(|named| named.contains(key))
            && too_large_for_worker(quest, ledger, key, &self.other)
            && !holds_as_here(ledger, &self.other, key)
    }

    /// Takes the other end's ask by name for file `key` of quest `id`
    /// ([`Say::Name`]): a worker is sent a scratch file this link
    /// carries whatever its size from then on, said at the next look
    /// and sent in pieces alone ([`Self::want`]).
    /// It was given the quest, so the file is its to read; what kept it
    /// back was the uplink a stray would take, and a session that names
    /// a file needs it. One that is no scratch file this link carries,
    /// as one within a git clone isn't, of a quest it wasn't given, or
    /// past [`NAMED_KEPT`] on this link, is refused, said in the log
    /// that many times a link at most. One
    /// named already is said again at the next look and nothing more,
    /// so a worker that never heard of it asks again. An end that is no
    /// worker is withheld nothing for its size, so its ask changes
    /// nothing.
    fn hear_name(&mut self, id: &str, key: &str) -> io::Result<()> {
        if !self.worker {
            return Ok(());
        }
        if self
            .by_name
            .get(id)
            .is_some_and(|named| named.contains(key))
        {
            let unsaid = self.unsaid.entry(id.to_owned()).or_default();
            unsaid.insert(key.to_owned());
            return Ok(());
        }
        // Judged first: an id that is no quest's has no ledger to look at.
        let served = self.serves(id);
        // One shared only for those under it carries its README alone,
        // so no file of its scratch, and is refused as any other.
        let carried = served && {
            let ledger = self.places.ledgers().look(id)?;
            shared_of(key)
                .filter(|shared| shared.place == Place::Scratch && !gate::withheld(key))
                .filter(|shared| self.quest(id, &ledger).carries(shared))
                .is_some_and(|shared| !self.places.in_clone(id, &shared))
        };
        let refused = if !served {
            Some("it wasn't given that quest".to_owned())
        } else if !carried {
            Some("it is no file of its scratch this link carries".to_owned())
        } else if self.by_name.values().map(BTreeSet::len).sum::<usize>() >= NAMED_KEPT {
            Some(format!("it asked for {NAMED_KEPT} on this link already"))
        } else {
            None
        };
        let file = crate::declared::controls_escaped(key);
        let of = crate::declared::controls_escaped(id);
        if let Some(why) = refused {
            if self.named_refused < NAMED_KEPT {
                self.named_refused += 1;
                said!(
                    "{}, a worker, asked by name for {file} of {of}, which isn't sent it \
                     for the asking: {why}",
                    self.other
                );
            }
            return Ok(());
        }
        said!(
            "{}, a worker, asked by name for {file} of {of}, so it is sent it whatever \
             its size while this link stands",
            self.other
        );
        let named = |named: &mut BTreeMap<String, BTreeSet<String>>| {
            named
                .entry(id.to_owned())
                .or_default()
                .insert(key.to_owned())
        };
        named(&mut self.by_name);
        named(&mut self.unsaid);
        Ok(())
    }

    /// Whether file `key` of quest `id` is withheld from the other end
    /// for its size ([`Self::withheld_for_size`]), saying so once on this
    /// link for as long as it is and nothing of why changes, and once
    /// more when it is withheld no longer.
    fn withholds_large(&mut self, id: &str, quest: &Quest, ledger: &Ledger, key: &str) -> bool {
        if !(self.worker || self.sibling()) {
            return false;
        }
        let withheld = self.withheld_for_size(id, quest, ledger, key);
        let large = self.too_large.entry(id.to_owned()).or_default();
        let file = crate::declared::controls_escaped(key);
        let of = crate::declared::controls_escaped(id);
        if !withheld {
            if large.remove(key).is_some() {
                said!(
                    "{file} of {of} is withheld from {}, a worker, no longer",
                    self.other
                );
            }
            return false;
        }
        let now = Withheld {
            unread: unread_beside(quest, ledger, key),
            as_of: carries_as_of(ledger, key),
        };
        if large.get(key).map(|was| &was.unread) != Some(&now.unread) {
            said!(
                "{file} of {of} is a scratch file of over {WORKER_LARGEST} bytes that no \
                 done file beside it of a carry yet to start names as its session's file \
                 or a tree's bundle or patch, so {}, a worker, isn't sent it (withheld){}",
                self.other,
                now.unread,
            );
        }
        large.insert(key.to_owned(), now);
        true
    }

    /// Stops sharing quest `id`, which `why` says, forgetting what was
    /// heard of it; a quest above it may be spent now, so the next look
    /// decides again.
    fn stop(&mut self, ledgers: &Ledgers, id: &str, why: &str) -> io::Result<()> {
        ledgers.end(id)?;
        self.stopped(id, why);
        Ok(())
    }

    /// Finishes a person's stop of quest `id` that left its ledger, as
    /// one cut short between its two writes does, answering whether it
    /// was one ([`Ledgers::end_stopped`]).
    fn ends_stopped(&mut self, ledgers: &Ledgers, id: &str) -> io::Result<bool> {
        let ended = ledgers.end_stopped(id)?;
        if ended {
            let why = "is one a person stopped sharing here, and a ledger of it was left";
            self.stopped(id, why);
        }
        Ok(ended)
    }

    /// Forgets what this link heard of quest `id`, shared here no longer,
    /// which `why` says. What the other end said it holds of one a
    /// person stopped here is kept on ([`Exchange::stopped_holds`]).
    fn stopped(&mut self, id: &str, why: &str) {
        self.unsaid.remove(id);
        self.too_large.remove(id);
        self.sent_here.remove(id);
        self.by_name.remove(id);
        self.looked_at.remove(id);
        self.held_back.remove(id);
        self.refused.remove(id);
        self.refused_holds.remove(id);
        self.ungiven_holds.remove(id);
        self.owed.retain(|say| say.quest() != Some(id));
        self.to_want.remove(id);
        self.wanted.retain(|(quest, _), _| quest != id);
        self.unanswered.retain(|(quest, _)| quest != id);
        self.untrue.retain(|(quest, _), _| quest != id);
        self.told_untrue.retain(|(quest, _)| quest != id);
        self.beside_as.retain(|(quest, _), _| quest != id);
        self.stands_over.retain(|(quest, _), _| quest != id);
        self.settled.remove(id);
        self.held_journeys.remove(id);
        self.watch.forget(id);
        self.above_again = true;
        said!("{id} {why}, so it is shared no longer");
        // After the stop's own line, and before what was refused of
        // the quest is forgotten, which the line counts. Judged as the
        // quest stops, not as the last look found it: an ended
        // quest's writing is taken back only after this.
        self.keep_waited(id);
        self.say_let_go(id);
        self.full.remove(id);
        self.long.remove(id);
    }

    /// What a worker says of a gate's files, answered here, or `None`
    /// when it is anything else, or the other end is no worker.
    fn heard_of_gate(&mut self, say: &Say) -> Option<io::Result<Vec<Say>>> {
        if !self.worker {
            return None;
        }
        match say {
            Say::Holds { quest, files } if self.serves(quest) => {
                self.held_alike(quest, files);
                let mut wants = self.gates_wanted(quest, files);
                if self.writes(quest) {
                    wants.extend(self.written_by_worker(quest, files));
                }
                Some(self.read_by_worker(quest, files.clone()).map(|()| wants))
            }
            Say::Piece {
                quest,
                file,
                state,
                at,
                len,
                body,
                ..
            } if gate::sent(file).is_ok() => {
                Some(Ok(self.gate_piece(quest, file, state, (*at, *len), body)))
            }
            Say::File {
                quest,
                file,
                state,
                body,
                ..
            } if gate::sent(file).is_ok() => {
                Some(Ok(self.gate_file(quest, file, state, body.as_deref())))
            }
            _ => None,
        }
    }

    /// What the other end shares, kept to the quests this end takes.
    fn taken_of(
        &self,
        mut quests: Vec<String>,
        mut scratch: BTreeMap<String, BTreeSet<String>>,
        mut clones: BTreeMap<String, BTreeMap<String, Clone>>,
        mut ended: BTreeSet<String>,
        mut above: BTreeSet<String>,
    ) -> Theirs {
        let written: BTreeSet<String> =
            quests.iter().filter(|id| self.takes(id)).cloned().collect();
        // A worker shares nothing in its own right, not even a quest it
        // was given to write, so none of its scratch, clones or runs
        // reaches this machine's.
        let taken = if self.worker {
            BTreeSet::new()
        } else {
            written.clone()
        };
        quests.retain(|id| taken.contains(id));
        scratch.retain(|id, _| taken.contains(id));
        clones.retain(|id, _| taken.contains(id));
        ended.retain(|id| taken.contains(id));
        above.retain(|id| taken.contains(id));
        Theirs {
            quests: quests.into_iter().collect(),
            written,
            ended,
            above,
            scratch,
            clones,
        }
    }

    /// Takes what the other end said, returning what this end says back,
    /// to a worker over what it said ([`Self::over_theirs`]). Of what a
    /// worker beside this one said only a carry's handover is heard
    /// ([`Self::heard_of_sibling`]), and it is said back nothing else
    /// ([`Self::said_to_sibling`]).
    ///
    /// # Errors
    ///
    /// As [`Self::answer`] fails.
    pub fn hear(&mut self, say: Say) -> io::Result<Vec<Say>> {
        let say = if self.sibling() {
            match self.heard_of_sibling(say) {
                Some(say) => say,
                None => return Ok(Vec::new()),
            }
        } else {
            say
        };
        let says = self.answer(say)?;
        Ok(self.outbound(says))
    }

    /// What of `says` leaves for the other end: to a worker each over
    /// what it said ([`Self::over_theirs`]), and to a worker beside
    /// this one only a carry's handover ([`Self::said_to_sibling`]).
    fn outbound(&self, says: Vec<Say>) -> Vec<Say> {
        let says = self.over_theirs(says);
        if self.sibling() {
            self.said_to_sibling(says)
        } else {
            says
        }
    }

    /// What of `say`, from a worker beside this one, this end hears,
    /// or none of it. Of the quests it shares, those marked as taken
    /// from it for a carry ([`Places::take_for_a_carry`]), each with
    /// its handover as the one scratch folder shared and no clone, none
    /// as ended or as shared for those under it; of what it holds, and
    /// of the files it sends, those under its own folder of such a
    /// quest's handover, never one deleted there, so a handover it
    /// sweeps away stays here. A quest it speaks of so that isn't
    /// marked is refused whole and said once a link
    /// ([`Self::refuse_stray`]). What it says it holds under this
    /// machine's own folder of the handover of a quest given to it is
    /// kept apart as a worker's word is ([`Self::read_by_sibling`]),
    /// so a carry waiting for the handover to reach it reads it there.
    /// An ask is heard only for a file under this machine's folder of
    /// the handover of a quest given to it, any other refused and said
    /// once a link for its quest; an ask by name never. The quests it
    /// shares, and what it holds of the handover of one not marked,
    /// are kept for a mark made after ([`Self::hear_marked_since`]).
    fn heard_of_sibling(&mut self, say: Say) -> Option<Say> {
        let theirs = handover_of(&self.other);
        let ours = handover_of(&self.machine);
        match say {
            Say::Shares {
                quests, scratch, ..
            } => {
                let quests: Vec<String> = quests.into_iter().take(MOST_NAMED).collect();
                let handed = scratch
                    .into_iter()
                    .filter(|(id, folders)| quests.contains(id) && folders.contains(HANDOVER))
                    .map(|(id, _)| id)
                    .collect();
                if let Some(beside) = self.beside.as_mut() {
                    beside.holds.retain(|id, _| quests.contains(id));
                    beside.shares = Some((quests, handed));
                }
                Some(self.shares_of_sibling(true))
            }
            Say::Holds { quest, files } => {
                let (taken, held): (BTreeMap<_, _>, BTreeMap<_, _>) = files
                    .into_iter()
                    .filter(|(_, state)| state.hash.is_some())
                    .partition(|(key, _)| key.starts_with(&theirs));
                let held: BTreeMap<_, _> = held
                    .into_iter()
                    .filter(|(key, _)| key.starts_with(&ours))
                    .collect();
                if !held.is_empty() && self.places.given(&self.other, &quest) {
                    self.read_by_sibling(&quest, held);
                }
                if taken.is_empty() {
                    return None;
                }
                if self.takes_from_sibling(&quest) {
                    return Some(Say::Holds {
                        quest,
                        files: taken,
                    });
                }
                self.keep_of_sibling(quest, taken);
                None
            }
            Say::Piece {
                ref quest,
                ref file,
                ..
            }
            | Say::File {
                ref quest,
                ref file,
                body: Some(_),
                ..
            } if file.starts_with(&theirs) && self.takes_from_sibling(quest) => Some(say),
            Say::Want {
                ref quest,
                ref file,
                ..
            } => {
                if file.starts_with(&ours) && self.places.given(&self.other, quest) {
                    return Some(say);
                }
                self.refuse_stray(Stray::Asked, quest);
                None
            }
            Say::Piece { .. } | Say::File { .. } | Say::Name { .. } => None,
        }
    }

    /// The shares the other end, a worker beside this one, last said,
    /// as this end hears them now: the quests of them marked as taken
    /// from it for a carry, each with its handover as the one scratch
    /// folder shared where that end shares it. One not marked is said
    /// so once a link where this `says` ([`Self::refuse_stray`]).
    fn shares_of_sibling(&mut self, says: bool) -> Say {
        let said = |beside: &Beside| beside.shares.clone();
        let (named, handed) = self.beside.as_deref().and_then(said).unwrap_or_default();
        let marked = |id: &String| {
            if says {
                self.takes_from_sibling(id)
            } else {
                self.takes_carry(id)
            }
        };
        let quests: Vec<String> = named.into_iter().filter(marked).collect();
        let scratch = quests
            .iter()
            .filter(|id| handed.contains(*id))
            .map(|id| (id.clone(), BTreeSet::from([HANDOVER.to_owned()])))
            .collect();
        if let Some(beside) = self.beside.as_mut() {
            beside.taken = quests.iter().cloned().collect();
        }
        Say::Shares {
            quests,
            scratch,
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        }
    }

    /// Keeps `files`, what the other end, a worker beside this one,
    /// says it holds of the handover of quest `id`, which isn't marked
    /// as taken from it for a carry, for a mark made after
    /// ([`Self::hear_marked_since`]): only of a quest its shares name,
    /// and [`MOST_FILES`] of it at most.
    fn keep_of_sibling(&mut self, id: String, files: BTreeMap<String, State>) {
        let Some(beside) = self.beside.as_mut() else {
            return;
        };
        let named = |(quests, _): &(Vec<String>, BTreeSet<String>)| quests.contains(&id);
        if !beside.shares.as_ref().is_some_and(named) {
            return;
        }
        let kept = beside.holds.entry(id).or_default();
        for (file, state) in files {
            let full = u64::try_from(kept.len()).map_or(true, |len| len >= MOST_FILES);
            if full && !kept.contains_key(&file) {
                continue;
            }
            kept.insert(file, state);
        }
    }

    /// Hears again, at a look, what the other end, a worker beside
    /// this one, shares, where a quest it named was marked as taken
    /// from it for a carry only since, or is marked no longer: its
    /// shares as the marks stand now, and what it said it holds of the
    /// handover of each marked since, returning what this end asks for
    /// of those. The mark is made on the word of the end that made
    /// this machine, which may come after the other end spoke, and
    /// that end says nothing twice. What can't be heard is said in the
    /// log.
    fn hear_marked_since(&mut self) -> Vec<Say> {
        let Some(beside) = &self.beside else {
            return Vec::new();
        };
        let Some((named, _)) = &beside.shares else {
            return Vec::new();
        };
        let marked: BTreeSet<String> = named
            .iter()
            .filter(|id| self.takes_carry(id))
            .cloned()
            .collect();
        if marked == beside.taken {
            return Vec::new();
        }
        let since: Vec<String> = marked.difference(&beside.taken).cloned().collect();
        let mut heard = vec![self.shares_of_sibling(false)];
        for quest in since {
            let kept = |beside: &mut Beside| beside.holds.remove(&quest);
            if let Some(files) = self.beside.as_deref_mut().and_then(kept) {
                heard.push(Say::Holds { quest, files });
            }
        }
        let mut says = Vec::new();
        for say in heard {
            match self.answer(say) {
                Ok(asked) => says.extend(asked),
                Err(error) => said!(
                    "hearing again what {} said of a quest marked for a carry since: {error}",
                    self.other
                ),
            }
        }
        says
    }

    /// Whether quest `id`, which the other end, a worker beside this
    /// one, speaks of, is taken from it for a carry
    /// ([`Self::takes_carry`]), saying once a link that it isn't
    /// ([`Self::refuse_stray`]).
    fn takes_from_sibling(&mut self, id: &str) -> bool {
        let takes = self.takes_carry(id);
        if !takes {
            self.refuse_stray(Stray::Said, id);
        }
        takes
    }

    /// Says in the log, once a link for each way and quest and of
    /// [`MOST_NAMED`] at most, that what the other end, a worker beside
    /// this one, said or asked of `quest` is refused, its words escaped
    /// as in [`untaken_quest`].
    fn refuse_stray(&mut self, stray: Stray, quest: &str) {
        let Some(beside) = self.beside.as_mut() else {
            return;
        };
        let strays = &mut beside.strays;
        if strays.len() >= MOST_NAMED || !strays.insert((stray, quest.to_owned())) {
            return;
        }
        let other = &self.other;
        let quest = crate::declared::controls_escaped(quest);
        match stray {
            Stray::Said => said!(
                "{other}, a worker as this machine is, spoke of {quest}, whose handover \
                 this machine takes from it for no carry, so nothing of it is taken"
            ),
            Stray::Asked => said!(
                "{other}, a worker as this machine is, asked for a file of {quest} that \
                 is none of this machine's handover of a quest given to it, so it isn't \
                 sent"
            ),
        }
    }

    /// Keeps `files`, what the other end, a worker beside this one,
    /// says it holds of this machine's handover of quest `id`, apart as
    /// a worker's word is ([`Ledger::read_by`]): only a file it holds as
    /// this machine does, and nothing of a quest shared here no longer.
    /// A ledger that can't be held or kept is said in the log, and the
    /// word is heard again as that end next says it.
    fn read_by_sibling(&self, id: &str, files: BTreeMap<String, State>) {
        let kept = self.places.ledgers().hold_shared(id).and_then(|held| {
            let Some(mut held) = held else {
                return Ok(());
            };
            if held.ledger.read_by(&self.other, files) {
                held.keep()?;
            }
            Ok(())
        });
        if let Err(error) = kept {
            said!(
                "couldn't keep what {} holds of {}'s handover: {error}",
                self.other,
                crate::declared::controls_escaped(id)
            );
        }
    }

    /// What of `says` is said to a worker beside this one: of the
    /// quests this end shares, those given to it, each with its
    /// handover as the one scratch folder shared and no clone, none as
    /// ended or as shared for those under it; of what this end holds
    /// and sends, the files under this machine's own folder of such a
    /// quest's handover, and of what it holds those too under that
    /// end's folder of the handover of a quest taken from it for a
    /// carry, which tells it they landed; never a file deleted here;
    /// and an ask only for a file under that end's folder of the
    /// handover of a quest taken from it for a carry. Nothing else of
    /// any quest leaves, whatever the rest of this talk would say.
    fn said_to_sibling(&self, says: Vec<Say>) -> Vec<Say> {
        let theirs = handover_of(&self.other);
        let ours = handover_of(&self.machine);
        let given = |quest: &str| self.places.given(&self.other, quest);
        let said = |say: Say| match say {
            Say::Shares {
                quests, scratch, ..
            } => {
                let quests: Vec<String> = quests.into_iter().filter(|id| given(id)).collect();
                let scratch = scratch
                    .into_iter()
                    .filter(|(id, folders)| quests.contains(id) && folders.contains(HANDOVER))
                    .map(|(id, _)| (id, BTreeSet::from([HANDOVER.to_owned()])))
                    .collect();
                Some(Say::Shares {
                    quests,
                    scratch,
                    clones: BTreeMap::new(),
                    ended: BTreeSet::new(),
                    above: BTreeSet::new(),
                })
            }
            Say::Holds { quest, files } => {
                let (sent, taken) = (given(&quest), self.takes_carry(&quest));
                let files: BTreeMap<_, _> = files
                    .into_iter()
                    .filter(|(_, state)| state.hash.is_some())
                    .filter(|(key, _)| {
                        sent && key.starts_with(&ours) || taken && key.starts_with(&theirs)
                    })
                    .collect();
                (!files.is_empty()).then_some(Say::Holds { quest, files })
            }
            Say::Piece {
                ref quest,
                ref file,
                ..
            }
            | Say::File {
                ref quest,
                ref file,
                body: Some(_),
                ..
            } if file.starts_with(&ours) && given(quest) => Some(say),
            Say::Want {
                ref quest,
                ref file,
                ..
            } if file.starts_with(&theirs) && self.takes_carry(quest) => Some(say),
            Say::Piece { .. } | Say::File { .. } | Say::Want { .. } | Say::Name { .. } => None,
        };
        says.into_iter().filter_map(said).collect()
    }

    /// Takes what the other end said, returning what this end says back.
    fn answer(&mut self, say: Say) -> io::Result<Vec<Say>> {
        if self.worker && !self.undeclared {
            self.begin_theirs(&say);
        }
        let say = self.over_ungiven(say);
        let say = self.over_stopped(say);
        self.above_again |= match &say {
            Say::Shares { .. } => true,
            Say::Piece { file, .. } | Say::File { file, .. } => file == README,
            _ => false,
        };
        if let Some(said) = self.heard_of_gate(&say) {
            return said;
        }
        match say {
            Say::Shares {
                quests,
                scratch,
                clones,
                ended,
                above,
            } => {
                let theirs = self.taken_of(quests, scratch, clones, ended, above);
                self.unname(&theirs);
                self.theirs = Some(theirs);
                self.drop_unnamed();
                self.take_up_theirs();
                Ok(std::mem::take(&mut self.owed))
            }
            Say::Holds { quest, files } if self.keeps_ungiven(&quest) => {
                self.keep_ungiven(quest, files);
                Ok(Vec::new())
            }
            Say::Holds { quest, .. } | Say::Piece { quest, .. } | Say::File { quest, .. }
                if !self.takes(&quest) =>
            {
                Ok(Vec::new())
            }
            Say::Want { quest, .. } if !self.serves(&quest) => {
                said!("{}", unserved_want(&self.other, &quest));
                Ok(Vec::new())
            }
            // What a worker says of a quest withheld from it is let be, as
            // is what it asks: it never holds such a quest of this end's.
            // What another end holds of one is kept for when the hold lifts.
            Say::Holds { quest, files } if self.withholds_quest(&quest)? => {
                self.keep_back(quest, files);
                Ok(Vec::new())
            }
            // A file this end asked for before the hold came down is kept
            // as the other end holding it, so it is asked again as it lifts:
            // its answer has come, so its ask is no longer on its way.
            Say::Piece {
                quest, file, state, ..
            }
            | Say::File {
                quest, file, state, ..
            } if self.withholds_quest(&quest)? => {
                self.wanted.remove(&(quest.clone(), file.clone()));
                self.keep_back(quest, BTreeMap::from([(file, state)]));
                Ok(Vec::new())
            }
            Say::Want { quest, file, .. } if self.worker && gate::withheld(&file) => {
                said!("{}", withheld_want(&self.other, &file, &quest));
                Ok(Vec::new())
            }
            Say::Want { quest, .. } if self.withholds_quest(&quest)? => Ok(Vec::new()),
            Say::Name { quest, file } => self.hear_name(&quest, &file).map(|()| Vec::new()),
            Say::Piece {
                quest, file, len, ..
            } if self.worker && !self.worker_sends(&quest, &file, len) => Ok(Vec::new()),
            Say::File {
                quest, file, body, ..
            } if self.worker && !self.worker_sends(&quest, &file, sent_len(body.as_deref())) => {
                Ok(Vec::new())
            }
            // A Shares may come ahead of another quest's shares said
            // before it, as a carry sends it, so this Holds may be of a
            // quest the other end has since stopped naming. A worker's
            // Holds of a quest it is served never comes this far: it is
            // answered above ([`Self::heard_of_gate`]).
            Say::Holds { quest, files } if self.unnamed.holds(&quest) => {
                Ok(self.hear_unnamed(&quest, &files))
            }
            Say::Holds { quest, files } => Ok(self.hear_holds(quest, files)),
            Say::Want { quest, file, at } => self.want(&quest, &file, at),
            Say::Piece {
                quest,
                file,
                state,
                at,
                len,
                body,
                mode,
            } => self.piece(&quest, &file, &state, (at, len), &body, mode),
            Say::File {
                quest,
                file,
                state,
                body,
                mode,
            } => self.file(&quest, &file, &state, body.as_deref(), mode),
        }
    }

    /// Hears what the other end holds of `quest`, as a Holds says,
    /// returning what this end asks for of it.
    fn hear_holds(&mut self, quest: String, files: BTreeMap<String, State>) -> Vec<Say> {
        // Kept for when a refused quest is taken up again.
        if self.refused.contains(&quest) {
            self.refused_holds
                .entry(quest.clone())
                .or_default()
                .extend(files.clone());
        }
        // What this says joins what was kept back of it first, so
        // whatever fails below, no replay hears the older over it.
        let files = match self.held_back.get_mut(&quest) {
            Some(kept) => {
                kept.extend(files);
                kept.clone()
            }
            None => files,
        };
        let wants = match self.take_holds(&quest, &files) {
            Ok(Some(wants)) => wants,
            // Only what the hold refused is heard again, as it lifts.
            Ok(None) => {
                if self.above_withheld() {
                    self.keep_back(quest, files);
                }
                return Vec::new();
            }
            // The quest is refused, as one whose taking up fails
            // is, rather than the Holds failing: it isn't said
            // again until it changes, so it is kept for the retry.
            Err(error) => {
                self.refuse_holding(&quest, &error, files);
                return Vec::new();
            }
        };
        self.held_back.remove(&quest);
        wants
    }

    /// Lets go what was kept back of file `key` of quest `id` once it is
    /// taken whole: frames cross in order, so it is newer than anything
    /// kept, and no replay may hear the older over it. A piece is let be
    /// until then, since one gone astray asks for nothing.
    fn unkeep(&mut self, id: &str, key: &str) {
        if let Some(kept) = self.held_back.get_mut(id) {
            kept.remove(key);
            if kept.is_empty() {
                self.held_back.remove(id);
            }
        }
    }

    /// Hears what the other end holds of quest `id`, taking the quest up
    /// first, and returns what this end asks for of it, or `None` if it
    /// isn't taken up.
    fn take_holds(
        &mut self,
        id: &str,
        files: &BTreeMap<String, State>,
    ) -> io::Result<Option<Vec<Say>>> {
        // The id is a peer's word, so it is held to a quest's before a
        // README is read under it.
        let brought = is_quest(id) && self.places.ended(id) && !self.places.ledgers().shares(id);
        // Kept whether or not the quest is taken up, as one above
        // another is for its README: the rest is heard as the stop lifts.
        if self.places.ledgers().unshared(id) {
            self.keep_stopped(id, files);
        }
        if !self.take_up(id, files)? {
            return Ok(None);
        }
        // A failure here costs only the scratch, never the record the
        // Holds brings back, and the scratch is taken up again as any
        // refused quest's is, with what this Holds named of it.
        if brought && let Err(error) = self.take_up_scratch(id) {
            self.refuse_holding(id, &error, files.clone());
        }
        self.hear_held(id, files).map(Some)
    }

    /// Hears what the other end holds of quest `id`, taken up or shared
    /// here already, and returns what this end asks for of it. One
    /// stopped meanwhile is heard of nothing: this begins no share.
    fn hear_held(&mut self, id: &str, files: &BTreeMap<String, State>) -> io::Result<Vec<Say>> {
        let wants = self.held(id, files.clone())?;
        let heard = self.places.ledgers().hold_shared(id).and_then(|held| {
            // Stopped since it was taken up, as another link may stop
            // it: what was heard is kept nowhere.
            let Some(mut held) = held else {
                return Ok(());
            };
            // A link carrying the README alone never says it holds another
            // file, so no deletion of one waits on it.
            let alone = self.quest(id, &held.ledger).readme_alone;
            // A worker beside this one is no machine a deletion waits
            // on: its word is kept apart, as a worker's is.
            let heard = if self.sibling() {
                held.ledger.read_by(&self.other, files.clone())
            } else {
                let named = held.ledger.carries_readme_alone(&self.other, alone);
                held.ledger.heard(&self.other, files.clone()) || named
            };
            if heard {
                held.keep()?;
            }
            Ok(())
        });
        if let Err(error) = heard {
            self.unask(id, &wants);
            return Err(error);
        }
        Ok(wants)
    }

    /// Starts sharing `id` as the other end does, if this end doesn't yet,
    /// and says whether it shares it. This end's own record of it stays
    /// where it is, neither read nor said, until the other end's copy
    /// first comes, and only then moves aside ([`Self::aside_first`]), so
    /// a link that drops before leaves it as it was. One the other end
    /// shares only as a quest above others is shared so here too, and
    /// isn't taken up once no shared quest is under it. None of its
    /// scratch is shared until a folder of it is named. One that has ended
    /// here is taken up only as [`Self::brings_back`] says, the log
    /// told why not at the first Holds of it on this link that brings
    /// none back and at each that names its README, as one joined to
    /// a Holds kept back that named it does, and one a
    /// person stopped sharing here ([`Ledgers::unshared`]) only as a
    /// quest above others, for its README, and only where this machine
    /// holds no record of it, until it is shared here by name: judged
    /// before its ledger is held and again under the hold,
    /// where the stop is marked, so one made meanwhile is seen.
    fn take_up(&mut self, id: &str, files: &BTreeMap<String, State>) -> io::Result<bool> {
        let ledgers = self.places.ledgers();
        if !is_quest(id) {
            return Ok(true);
        }
        if ledgers.shares(id) {
            return self.takes_shared(id);
        }
        if self.places.ended(id)
            && let Err(why) = self.brings_back(id, files)
        {
            // A Holds naming no README is some of a quest said in
            // several, or of files changed since: where one of the
            // quest brought none back on this link before, that one
            // said why, so this says no more.
            let first = self.ended_said.insert(id.to_owned());
            if first || files.contains_key(README) {
                said!(
                    "{id} has ended here, and {} {why}, so this machine's record of it \
                     stays where it is",
                    self.other
                );
            }
            return Ok(false);
        }
        let above = self
            .theirs
            .as_ref()
            .is_some_and(|theirs| theirs.above.contains(id));
        // Nothing of a quest withheld comes back, so this end's own record
        // of it isn't moved aside for it.
        if self.spent_above(id, above)? || (above && self.above_withheld()) {
            return Ok(false);
        }
        // One whose record is here isn't taken up as a quest above
        // either: the other end's README would move that record aside.
        let whole = !above || self.places.record(id).exists();
        if whole && ledgers.unshared(id) {
            self.say_stopped(id);
            return Ok(false);
        }
        let mut held = ledgers.hold(id)?;
        if whole && ledgers.unshared(id) {
            drop(held);
            self.say_stopped(id);
            return Ok(false);
        }
        // One shared here while this waited for its ledger, as a share
        // by name holds it from before the ledger it starts from is
        // kept until a person's stop is lifted after, is that share's:
        // taken up over it, this machine's record would wait to move
        // aside.
        if ledgers.shares(id) {
            return Ok(true);
        }
        held.ledger.above = above;
        // A worker beside this one sends nothing of the record, so this
        // machine's own never waits to move aside for its copy.
        held.ledger.aside = !self.sibling() && self.places.record(id).exists();
        held.ledger.waits_for = held.ledger.aside.then(|| self.other.clone());
        held.keep()?;
        Ok(true)
    }

    /// Whether quest `id`, shared here, takes what the other end holds of
    /// it. One whose ledger a person's stop left takes nothing more, but
    /// as a quest above others: the next look ends it
    /// ([`Ledgers::end_stopped`]).
    fn takes_shared(&self, id: &str) -> io::Result<bool> {
        let ledgers = self.places.ledgers();
        Ok(!ledgers.unshared(id) || ledgers.look(id)?.above)
    }

    /// Says, once a link, that quest `id` of the other end's isn't taken
    /// up, a person having stopped sharing it here.
    fn say_stopped(&mut self, id: &str) {
        if self.stopped_said.insert(id.to_owned()) {
            said!(
                "{} shares {id}, which a person stopped sharing here, so it isn't shared \
                 here again: `mycelium share {id}` on this machine shares it anew",
                self.other
            );
        }
    }

    /// Keeps `files`, what the other end says it holds of quest `id`,
    /// which a person stopped sharing here
    /// ([`Exchange::stopped_holds`]), up to [`MOST_FILES`] files.
    fn keep_stopped(&mut self, id: &str, files: &BTreeMap<String, State>) {
        let kept = self.stopped_holds.entry(id.to_owned()).or_default();
        for (file, state) in files {
            let full = u64::try_from(kept.len()).map_or(true, |len| len >= MOST_FILES);
            if full && !kept.contains_key(file) {
                continue;
            }
            kept.insert(file.clone(), state.clone());
        }
    }

    /// Moves this end's own record of `id` aside, if it still waits for
    /// the other end's copy to first come, as one of that copy's files is
    /// about to be written in its place.
    fn aside_first(&self, id: &str, held: &mut Held) -> io::Result<()> {
        if !held.ledger.aside {
            return Ok(());
        }
        self.move_aside(&self.places.record(id), id, "record")?;
        held.ledger.aside = false;
        held.ledger.waits_for = None;
        held.keep()
    }

    /// Keeps what the other end said it holds of quest `id` while the
    /// quests above are withheld, gathering each change it says, since a
    /// Holds after the first says only what changed. What a link set up
    /// for a worker hears is let be, its hold never lifting, as is what
    /// it hears of a quest the other end's last Shares didn't name, so what
    /// is kept stays within what it shares.
    fn keep_back(&mut self, id: String, files: BTreeMap<String, State>) {
        let named = self
            .theirs
            .as_ref()
            .is_some_and(|theirs| theirs.quests.contains(&id));
        if !self.worker && named {
            self.held_back.entry(id).or_default().extend(files);
        }
    }

    /// Takes up, once the quests above aren't withheld, what the other end
    /// said while they were, since it says it again only when it changes:
    /// each quest it shares, then what it held of each it still names,
    /// returning what this end asks for. Each is heard once, as it would
    /// have been with no hold: one whose hearing fails refuses its quest
    /// and is kept for its retry, as a failure heard live is, so a kept
    /// Holds that fails each time can't keep the replay going, and what
    /// the rest asked for still goes. A look that fails replays it all
    /// again at the next.
    fn take_up_held_back(&mut self) -> Vec<Say> {
        self.take_up_theirs();
        self.drop_unnamed();
        let mut wants = Vec::new();
        for (quest, files) in self.held_back.clone() {
            // A quest refused as it was taken up above keeps what it holds
            // for when it is taken up again, since the replay lets it go,
            // and is heard now too, as a live Holds of a refused quest is.
            if self.refused.contains(&quest) {
                self.refused_holds
                    .entry(quest.clone())
                    .or_default()
                    .extend(files.clone());
            }
            let heard = if self.takes(&quest) {
                self.take_holds(&quest, &files)
            } else {
                Ok(None)
            };
            match heard {
                Ok(said) => wants.extend(said.unwrap_or_default()),
                Err(error) => self.refuse_holding(&quest, &error, files),
            }
        }
        wants
    }

    /// Keeps which quests the other end stops naming as `theirs`, what
    /// it now says it shares, takes the place of what it said last, and
    /// forgets each it names again. Only an id that is a quest's is
    /// kept, since no other is heard of as one, and past
    /// [`MOST_UNNAMED`] the one stopped longest ago is kept no more,
    /// which the log is told once a link.
    fn unname(&mut self, theirs: &Theirs) {
        self.unnamed.named(&theirs.written);
        let Some(last) = &self.theirs else {
            return;
        };
        let stopped = last
            .written
            .difference(&theirs.written)
            .filter(|quest| is_quest(quest))
            .cloned()
            .collect();
        if self.unnamed.stopped(stopped) {
            said!(
                "{} has stopped naming more than {MOST_UNNAMED} quests on this link, so \
                 those it stopped longest ago are kept no more: what it said it holds of \
                 one before it stopped is asked of it, and each ask lapses unanswered",
                self.other
            );
        }
    }

    /// Hears a Holds of `quest`, which the other end named on this link
    /// and names no longer, returning what this end says back. It is
    /// heard as it would have been in its turn, where this end still
    /// shares the quest, and what it leaves asked of that quest is let
    /// go, as the Shares that stopped naming the quest let go the rest:
    /// the other end answers no ask of a quest it doesn't share, so each
    /// would lapse and be waited on while the link stands. What is asked
    /// of any other quest stands, one the other end has yet to name
    /// among them. The log is told once, until the quest is named
    /// again, that asks of it were let go. Where this end shares the
    /// quest no longer either, the Holds is let be: heard, it would take
    /// the quest up as one of this end's own, to wait on a copy nothing
    /// asks for, so this never takes a quest up, and one stopped here as
    /// this is heard is heard of nothing. One that can't be taken whole
    /// is said, with how much it named and how much of that was deleted
    /// there, and not kept: the other end says none of it again, so a
    /// deletion among what wasn't taken stays undone here.
    fn hear_unnamed(&mut self, quest: &str, files: &BTreeMap<String, State>) -> Vec<Say> {
        // The id is a peer's word, held to a quest's as an ask's is.
        if !is_quest(quest) || !self.places.ledgers().shares(quest) {
            return Vec::new();
        }
        let heard = match self.takes_shared(quest) {
            Ok(true) => self.hear_held(quest, files),
            Ok(false) => Ok(Vec::new()),
            Err(error) => Err(error),
        };
        let unasked = self.asked_of(quest) > 0 || self.to_want.contains_key(quest);
        self.drop_one_unnamed(quest);
        let mut says = match heard {
            Ok(says) => says,
            Err(error) => {
                let deleted = files.values().filter(|state| state.hash.is_none()).count();
                said!(
                    "what {} held of {quest} as it stopped sharing it isn't taken whole \
                     here: {error}; it named {}, {deleted} of them deleted there, and what \
                     wasn't taken is let be, since it shares the quest no longer",
                    self.other,
                    files.len()
                );
                return Vec::new();
            }
        };
        says.retain(|say| !matches!(say, Say::Want { .. }));
        if unasked && self.unnamed.tells(quest) {
            said!(
                "{} shares {quest} no longer, so what it said it holds of it before isn't \
                 asked of it",
                self.other
            );
        }
        says
    }

    /// Forgets what the other end held of `quest`, which it names no
    /// longer, and lets go what is asked of it, as
    /// [`Self::drop_unnamed`] does of each as a Shares is heard, and
    /// leaves every other quest's as it is.
    fn drop_one_unnamed(&mut self, quest: &str) {
        self.held_back.remove(quest);
        self.refused.remove(quest);
        self.refused_holds.remove(quest);
        self.stopped_holds.remove(quest);
        self.owed.retain(|say| say.quest() != Some(quest));
        self.asks_none(quest);
    }

    /// Forgets what the other end held of each quest it no longer names,
    /// so none is taken up here as a quest of this end's own.
    fn drop_unnamed(&mut self) {
        let named = self.theirs.as_ref().map(|theirs| &theirs.quests);
        self.held_back
            .retain(|quest, _| named.is_some_and(|named| named.contains(quest)));
        if let Some(named) = named {
            self.refused.retain(|quest| named.contains(quest));
            self.refused_holds.retain(|quest, _| named.contains(quest));
            self.stopped_holds.retain(|quest, _| named.contains(quest));
        }
        // Nor is anything asked of one any longer: the other end answers
        // no ask of a quest it doesn't share, so each would lapse and the
        // next be asked, for as long as the link stands. What is asked of
        // a quest it names still stands, a worker's given it to write
        // among them, or its saying what it shares again, as it does
        // each time that changes, would let go all still to come of each.
        if let Some(named) = self.theirs.as_ref().map(|theirs| &theirs.written) {
            self.owed
                .retain(|say| say.quest().is_none_or(|quest| named.contains(quest)));
            self.to_want.retain(|quest, _| named.contains(quest));
            self.wanted.retain(|(quest, _), _| named.contains(quest));
            self.unanswered.retain(|(quest, _)| named.contains(quest));
        }
    }

    /// Takes up what the other end last said it shares: each quest, then
    /// the scratch folders and clones named of those this link carries
    /// whole ([`Self::carries_whole`]). A quest whose taking up fails is
    /// logged with its id and passed over while the rest are taken up, so
    /// one quest's fault never keeps every other from crossing, and it
    /// alone is taken up again at the first look a minute on
    /// ([`Self::take_up_refused_when_due`]), since the other end says again
    /// only what changes. What this end asks for of a quest refused before
    /// that passes now is kept until said ([`Self::hear_refused_holds`]).
    /// A scratch or
    /// clone named under no quest's id is passed over unrefused, since no
    /// quest of it could ever be taken up.
    fn take_up_theirs(&mut self) {
        let before = std::mem::take(&mut self.refused);
        let Some(theirs) = self.theirs.as_ref() else {
            self.wait_to_take_up(TAKE_UP_AGAIN);
            return;
        };
        let quests = theirs.quests.clone();
        let scratch = theirs.scratch.clone();
        let clones = theirs.clones.clone();
        for id in &quests {
            // A quest ended here waits for what the other end holds of it,
            // since only that says whether taking it up brings a record
            // back ([`Self::brings_back`]).
            if !self.places.ended(id)
                && let Err(error) = self.take_up(id, &BTreeMap::new())
            {
                self.refuse(id, &error);
            }
        }
        for (id, folders) in &scratch {
            if !is_quest(id) || self.refused.contains(id) || self.places.ended(id) {
                continue;
            }
            let shared = match self.carries_whole(id) {
                Ok(true) => self.share_scratch(id, folders),
                Ok(false) => Ok(()),
                Err(error) => Err(error),
            };
            if let Err(error) = shared {
                self.refuse(id, &error);
            }
        }
        for (id, clones) in &clones {
            if !is_quest(id) || self.refused.contains(id) || self.places.ended(id) {
                continue;
            }
            let taken = match self.carries_whole(id) {
                Ok(true) => self.clone_what(id, clones),
                Ok(false) => Ok(()),
                Err(error) => Err(error),
            };
            if let Err(error) = taken {
                self.refuse(id, &error);
            }
        }
        // A quest ended here and brought back by a Holds is passed over
        // above, so its scratch, refused before, is tried here.
        let ended: Vec<String> = before
            .into_iter()
            .filter(|id| self.places.ended(id))
            .collect();
        for id in ended {
            if let Err(error) = self.take_up_scratch(&id) {
                self.refuse(&id, &error);
            }
        }
        self.hear_refused_holds();
        self.wait_to_take_up(TAKE_UP_AGAIN);
    }

    /// Logs that quest `id`, which the other end shares, isn't taken up
    /// for `error`, and counts it [`Exchange::refused`], so nothing more of
    /// it is taken up until it is tried again.
    fn refuse(&mut self, id: &str, error: &io::Error) {
        said!(
            "{id}, which {} shares, isn't taken up: {error}; the rest are, and it's tried again later",
            self.other
        );
        self.refused.insert(id.to_owned());
    }

    /// Refuses quest `id` for `error` as [`Self::refuse`] does, keeping
    /// `files`, what the other end said it holds of it, to hear again once
    /// it is taken up ([`Self::hear_refused_holds`]), and has it tried
    /// again when the wait is over, unless a try is due already.
    fn refuse_holding(&mut self, id: &str, error: &io::Error, files: BTreeMap<String, State>) {
        self.refuse(id, error);
        self.refused_holds
            .entry(id.to_owned())
            .or_default()
            .extend(files);
        if self.take_up_again.is_none() {
            self.wait_to_take_up(self.take_up_wait);
        }
    }

    /// Takes up the scratch folders and clones the other end's last Shares
    /// named of quest `id`, for one taken up only on hearing its Holds,
    /// as one ended here is: [`Self::take_up_theirs`] passed them over,
    /// and that Shares isn't said again until it changes.
    fn take_up_scratch(&mut self, id: &str) -> io::Result<()> {
        let Some(theirs) = self.theirs.as_ref() else {
            return Ok(());
        };
        let folders = theirs.scratch.get(id).cloned();
        let clones = theirs.clones.get(id).cloned();
        if !self.carries_whole(id)? {
            return Ok(());
        }
        if let Some(folders) = folders {
            self.share_scratch(id, &folders)?;
        }
        if let Some(clones) = clones {
            self.clone_what(id, &clones)?;
        }
        Ok(())
    }

    /// Whether quest `id`, which this end shares, is spent as
    /// [`spent_above`](Self::spent_above) says, its ledger looked at only
    /// to read whether it is shared only for those under it.
    fn spent_here(&self, ledgers: &Ledgers, id: &str) -> io::Result<bool> {
        let above = ledgers.look(id)?.above;
        self.spent_above(id, above)
    }

    /// Whether quest `id`, shared only as a quest above others if `above`,
    /// has none left under it: no quest shared in its own right, here or
    /// at the other end, may name it above, and the other end doesn't
    /// share it on its own. Quests shared only for those under them keep
    /// none, so parents naming each other can't keep each other.
    fn spent_above(&self, id: &str, above: bool) -> io::Result<bool> {
        let Some(theirs) = self.theirs.as_ref().filter(|_| above) else {
            return Ok(false);
        };
        if theirs.quests.contains(id) && !theirs.above.contains(id) {
            return Ok(false);
        }
        let ledgers = self.places.ledgers();
        let here: BTreeSet<String> = ledgers.quests()?.into_iter().collect();
        let shared: BTreeSet<String> = here.union(&theirs.quests).cloned().collect();
        for quest in shared
            .iter()
            .filter(|quest| *quest != id && is_quest(quest))
        {
            let own = (theirs.quests.contains(quest) && !theirs.above.contains(quest))
                || (here.contains(quest) && !ledgers.look(quest)?.above);
            if own && self.places.may_name_above(quest, id, &shared) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Starts sharing each of `folders` of `id`'s scratch this end doesn't
    /// yet, moving its own copy of each aside first; a name that may not be
    /// shared, or a quest this end doesn't share, is passed over.
    fn share_scratch(&self, id: &str, folders: &BTreeSet<String>) -> io::Result<()> {
        let ledgers = self.places.ledgers();
        if !is_quest(id) {
            return Ok(());
        }
        let Some(mut held) = ledgers.hold_shared(id)? else {
            return Ok(());
        };
        let new: Vec<&String> = folders
            .iter()
            .filter(|folder| may_name(folder) && !held.ledger.scratch.contains(*folder))
            .collect();
        if new.is_empty() {
            return Ok(());
        }
        for folder in new {
            let at = self.places.scratch.join(id).join(folder);
            self.move_aside(&at, id, &format!("scratch/{folder}"))?;
            held.ledger.scratch.insert(folder.clone());
        }
        held.keep()
    }

    /// Starts making each of `clones` of quest `id` this end lacks, in a
    /// scratch folder it shares, leaving any folder already there as it is.
    fn clone_what(&mut self, id: &str, clones: &BTreeMap<String, Clone>) -> io::Result<()> {
        if !is_quest(id) || !self.places.ledgers().shares(id) {
            return Ok(());
        }
        let held = self.places.ledgers().hold(id)?;
        let quest = self.quest(id, &held.ledger);
        drop(held);
        for (path, clone) in clones {
            let shared = Shared {
                place: Place::Scratch,
                path: path.clone(),
            };
            if !quest.holds_clone(path) {
                continue;
            }
            let Ok(folder) = quest.path_of(&shared) else {
                continue;
            };
            if self.cloning.start(&folder, clone)? {
                said!(
                    "cloning {} into {} for {id}, as {} holds it",
                    clone.remote,
                    folder.display(),
                    self.other
                );
            }
        }
        Ok(())
    }

    /// Moves this machine's copy of `id`'s `name`, at `folder`, aside into
    /// mycelium's own folder, if it has one, so nothing it held is lost.
    /// Where mycelium's folder is on another filesystem, as a quest's
    /// scratch kept as a subvolume of its own is, the copy moves beside
    /// itself instead ([`aside`]), and is kept when the node takes the
    /// rest of an ended quest's scratch away ([`Self::swept`]).
    fn move_aside(&self, folder: &Path, id: &str, name: &str) -> io::Result<()> {
        if !folder.exists() {
            return Ok(());
        }
        let stamp = jiff::Timestamp::now()
            .strftime("%Y%m%dT%H%M%SZ")
            .to_string();
        let root = self.places.state.join("before-share");
        let kept = root.join(&stamp).join(id).join(name);
        let moved = aside(folder, &kept, &root, &stamp, self.mover.as_ref())?;
        if moved == kept {
            said!(
                "moved this machine's copy of {id}'s {name} aside to {}, to take what {} shares",
                moved.display(),
                self.other
            );
        } else {
            // A record's copy lies in the mesh's quests folder, which no
            // sweep goes through, and no quest's reader takes it for one,
            // since pi's passes over a folder named from a dot and this
            // end's names no quest by it ([`is_quest`]); a scratch
            // folder's, in the scratch the sweep takes away keeping it.
            let kept = if name == "record" {
                "it stays there, as copies moved into mycelium's own folder do"
            } else {
                "it is kept when the quest ends and the rest of its scratch is taken away, \
                 though concluding the quest here takes it with the rest"
            };
            said!(
                "moved this machine's copy of {id}'s {name} aside to {}, beside it, as mycelium's own folder is on another filesystem, to take what {} shares; {kept}",
                moved.display(),
                self.other
            );
        }
        Ok(())
    }

    /// Asks for each file the other end holds that this end should take.
    fn held(&mut self, id: &str, files: BTreeMap<String, State>) -> io::Result<Vec<Say>> {
        let mut wants = Vec::new();
        if let Err(error) = self.held_into(id, files, &mut wants) {
            self.unask(id, &wants);
            return Err(error);
        }
        wants.extend(self.ask_more(id));
        Ok(wants)
    }

    /// Gives back the turns of `wants`, asks of quest `id` that won't be
    /// sent after all, each waiting its turn again, so none stays counted
    /// as on its way with no ask sent to answer it.
    fn unask(&mut self, id: &str, wants: &[Say]) {
        for want in wants {
            if let Say::Want { file, .. } = want {
                self.wanted.remove(&(id.to_owned(), file.clone()));
                self.to_want
                    .entry(id.to_owned())
                    .or_default()
                    .insert(file.clone());
            }
        }
    }

    /// Adds to `wants` what [`Self::held`] asks again in a turn already
    /// held, queueing the rest.
    fn held_into(
        &mut self,
        id: &str,
        files: BTreeMap<String, State>,
        wants: &mut Vec<Say>,
    ) -> io::Result<()> {
        // Stopped since this Holds was begun, nothing of it is settled.
        let Some(mut held) = self.places.ledgers().hold_shared(id)? else {
            return Ok(());
        };
        let quest = self.quest(id, &held.ledger);
        let mut changed = false;
        let each = self.held_each(id, files, wants, &mut held, &quest, &mut changed);
        // Kept once for the whole Holds, rather than once a file: each
        // keep writes the whole ledger, which runs to megabytes for a
        // quest of thousands of files, so keeping once a file held the
        // link for minutes. Kept where a file failed too, so what was
        // taken before it, a deletion included, isn't seen again.
        if changed {
            held.keep()?;
        }
        each
    }

    /// Settles each of `files` the other end holds against `held`, as
    /// [`Self::held_into`] does, saying in `changed` whether the ledger
    /// holds anything new to keep.
    fn held_each(
        &mut self,
        id: &str,
        files: BTreeMap<String, State>,
        wants: &mut Vec<Say>,
        held: &mut Held,
        quest: &Quest,
        changed: &mut bool,
    ) -> io::Result<()> {
        // Each deletion this end takes or holds as the other end does, at
        // the state the two now share, said back so that end knows when
        // every machine holds it deleted and it can be forgotten.
        let mut deleted = BTreeMap::new();
        for (key, theirs) in files {
            let Some(shared) = shared_of(&key).filter(|shared| quest.carries(shared)) else {
                continue;
            };
            // A record waiting to move aside holds nothing of the quest.
            let sight = if held.ledger.aside && shared.place == Place::Record {
                Sight::Same
            } else {
                held.ledger.scan_one(quest, &shared, &self.machine)?
            };
            *changed |= sight.is_new();
            if sight == Sight::Changed {
                self.unsay(id, &key);
            }
            // Asked again below if it still should be: one asked already
            // and not yet answered keeps its turn, so it is never counted
            // twice against the quest's.
            let file = (id.to_owned(), key.clone());
            // Said under another hash, or deleted, a doubted file is
            // doubted no more.
            if self
                .untrue
                .get(&file)
                .is_some_and(|doubt| theirs.hash.as_ref() != Some(&doubt.hash))
            {
                self.untrue.remove(&file);
            }
            let asked = self.wanted.remove(&file);
            self.unanswered.remove(&file);
            if let Some(queued) = self.to_want.get_mut(id) {
                queued.remove(&key);
            }
            // A copy of a file whose deletion was forgotten here, as old
            // as that deletion or older, comes from a machine this ledger
            // never waited on: it is refused, and told the deletion.
            if let Some(forgot) = held.ledger.forgotten_over(&key, &theirs) {
                if theirs.hash.is_some() {
                    deleted.insert(key, forgot);
                }
                continue;
            }
            let ours = held.ledger.state_of(&key);
            match settle(&shared, &ours, &theirs) {
                Settled::Keep if ours.hash.is_none() && theirs.hash.is_none() => {
                    let before = held.ledger.files.get(&key).cloned();
                    if let Some(state) = held.ledger.deleted_there(&self.other, &key, &theirs) {
                        *changed |= held.ledger.files.get(&key) != before.as_ref();
                        deleted.insert(key, state);
                    }
                }
                Settled::Keep => {
                    *changed |= self.held_newer((id, &key), &mut held.ledger, &ours, &theirs);
                }
                Settled::Merge(_) | Settled::Beside if !self.settles() => {}
                // One under what isn't a hash holds nothing any node
                // writes, so it is passed over: never asked, nor waited on.
                _ if theirs.hash.as_deref().is_some_and(|hash| !is_hash(hash)) => {}
                // Doubted twice, it is still waited on, though not asked.
                _ if self.is_untrue(&file, &theirs) => {
                    self.unanswered.insert(file);
                }
                _ if theirs.hash.is_none() => {
                    // A deletion needs nothing sent: it is taken here, and
                    // from a record waiting to move aside, which isn't the
                    // shared one, nothing is deleted.
                    if !(held.ledger.aside && shared.place == Place::Record) {
                        quest.write(&shared, None, None)?;
                    }
                    let entry = Entry {
                        hash: None,
                        version: ours.version.joined(&theirs.version),
                        seen: None,
                    };
                    deleted.insert(key.clone(), entry.state());
                    held.ledger.enter(key, entry);
                    *changed = true;
                }
                _ => match asked {
                    // Said again under the hash a crossing in pieces of it
                    // is staged under, as a sender says one it hashed anew
                    // as it sent it, what crosses is what it holds: it goes
                    // on in its turn, and isn't begun again.
                    Some(since)
                        if theirs
                            .hash
                            .as_deref()
                            .is_some_and(|hash| self.pieces.crossing(id, &key, hash)) =>
                    {
                        self.wanted.insert(file, since);
                    }
                    // Said again while asked, it changed there since, so a
                    // crossing in pieces of what it was would go astray:
                    // asked again from its start, in the turn it holds.
                    // What was staged of it is dropped, so only this
                    // crossing is taken for one going on.
                    Some(_) => {
                        drop_staged(&self.pieces, id, &key);
                        self.wanted.insert(file, Instant::now());
                        wants.push(Say::Want {
                            quest: id.to_owned(),
                            file: key,
                            at: Some(0),
                        });
                    }
                    None => self.queue(id, key, &theirs),
                },
            }
        }
        if !deleted.is_empty() {
            wants.push(Say::Holds {
                quest: id.to_owned(),
                files: deleted,
            });
        }
        Ok(())
    }

    /// Takes up the version the other end, a node, says it holds this
    /// end's very copy of file `key` of quest `id` at, where that is
    /// newer than this end's, and answers whether it did: the other end
    /// took the copy over one of its own that only began it
    /// ([`appended`]), at the version joining the two, and the bytes
    /// here are those. Said back at the next look, so a wait there for
    /// the quest to reach this machine reads the file held, and what
    /// this end changes next is a change to that copy, not one written
    /// apart from it. A worker's word raises no version here.
    fn held_newer(
        &mut self,
        (id, key): (&str, &str),
        ledger: &mut Ledger,
        ours: &State,
        theirs: &State,
    ) -> bool {
        let alike = ours.hash.is_some() && ours.hash == theirs.hash;
        if self.worker || !alike || ours.version.against(&theirs.version) != Standing::Older {
            return false;
        }
        let entry = standing_at(ledger, key, theirs.version.clone());
        ledger.enter(key.to_owned(), entry);
        self.unsay(id, key);
        true
    }

    /// How many of quest `id`'s files are asked and not yet taken, each
    /// holding one of its [`ASKED_AT_ONCE`] turns.
    fn asked_of(&self, id: &str) -> usize {
        self.wanted.keys().filter(|(quest, _)| quest == id).count()
    }

    /// Forgets all this link asked of quest `id` and would ask in its
    /// turn, so none of it is waited on ([`Self::waited_on`]): the link
    /// whose look stops a share forgets it there ([`Self::stop`]), and
    /// every other link here, as it finds the quest shared no longer.
    fn asks_none(&mut self, id: &str) {
        self.to_want.remove(id);
        self.wanted.retain(|(quest, _), _| quest != id);
        self.unanswered.retain(|(quest, _)| quest != id);
    }

    /// Asks the other end for the next of quest `id`'s files this end
    /// lacks, as many as leave [`ASKED_AT_ONCE`] of them asked and not yet
    /// taken.
    fn ask_more(&mut self, id: &str) -> Vec<Say> {
        // A worker is asked only what it was given to write, and nothing
        // once it wrote all it may: once the writing is taken back or
        // the bound reached, what it would send is refused as it comes,
        // so none of it is asked any longer. What was refused as the
        // quest filled is waited on still, while the worker may write it
        // ([`Self::waited_on`]). Nor is any asked of a quest shared here
        // no longer, which another link's look may have stopped: its
        // files are let be as they come.
        let spent = self.worker && (!self.writes(id) || self.full.contains_key(id));
        if spent || !self.places.ledgers().shares(id) {
            self.asks_none(id);
            return Vec::new();
        }
        let asked = self.asked_of(id);
        let Some(queued) = self.to_want.get_mut(id) else {
            return Vec::new();
        };
        let now = Instant::now();
        let mut wants = Vec::new();
        while asked + wants.len() < ASKED_AT_ONCE {
            let Some(key) = queued.pop_first() else {
                break;
            };
            // What an earlier link left staged of it, still said under
            // that hash, is asked on from where it stopped: the whole
            // is hashed as it lands, and asked again from its start
            // if it isn't what was said. That link is over, so no ask
            // of its is still to be answered, as one of this link's
            // lapsed ask may be: the one act it was in may yet end,
            // staging a piece or dropping what it asks from its
            // start, and this link's next piece then finds what was
            // staged gone or grown, is passed over, and its ask
            // lapses.
            let file = (id.to_owned(), key.clone());
            let staged = self.left.remove(&Pieces::name_of(id, &key));
            let staged = staged.and_then(|hash| self.pieces.staged_to(id, &key, &hash));
            let at = staged.filter(|staged| *staged > 0).unwrap_or(0);
            if at == 0 {
                // Asked from its start, what a lapsed crossing of it
                // staged answers no ask, so it can't be taken for one
                // going on.
                drop_staged(&self.pieces, id, &key);
            } else {
                self.ahead.insert(file.clone(), 0);
            }
            self.wanted.insert(file, now);
            wants.push(Say::Want {
                quest: id.to_owned(),
                file: key,
                at: Some(at),
            });
        }
        if queued.is_empty() {
            self.to_want.remove(id);
        }
        wants
    }

    /// Gives up the turn of each file asked of the other end that went
    /// unanswered for [`ANSWERED_WITHIN`], the other end answering no
    /// other ask in that time either, and asks for the next of each
    /// quest's in its place. One given up is still waited on, and asked
    /// again only as the other end next says it holds it, as an ask
    /// unanswered always was, or as its pieces are dropped to make room
    /// ([`Self::room_for`]).
    fn ask_in_turn(&mut self) -> Vec<Say> {
        self.ask_in_turn_at(Instant::now())
    }

    /// Gives up the turns of asks unanswered as [`Self::ask_in_turn`]
    /// does, with `now` the time it is.
    fn ask_in_turn_at(&mut self, now: Instant) -> Vec<Say> {
        let gone: Vec<(String, String)> = self
            .wanted
            .iter()
            .filter(|(_, asked)| {
                let since = self
                    .answered
                    .map_or(**asked, |answered| answered.max(**asked));
                now.saturating_duration_since(since) >= ANSWERED_WITHIN
            })
            .map(|(file, _)| file.clone())
            .collect();
        if !gone.is_empty() {
            let quests: BTreeSet<&str> = gone.iter().map(|(quest, _)| quest.as_str()).collect();
            said!(
                "{} files asked of {} went unanswered for {}s, first {}, so the next of {} are \
                 asked in their place",
                gone.len(),
                self.other,
                ANSWERED_WITHIN.as_secs(),
                gone.first().map_or("", |(_, file)| file.as_str()),
                quests.into_iter().collect::<Vec<_>>().join(", "),
            );
        }
        let mut again = Vec::new();
        for file in gone {
            self.wanted.remove(&file);
            self.ahead.remove(&file);
            if self.said_again.contains(&file) {
                again.push(file);
            } else {
                self.unanswered.insert(file);
            }
        }
        let wanted = &self.wanted;
        self.said_again.retain(|file| wanted.contains_key(file));
        let mut asks = self.ask_each_more();
        // One a worker said again since it was asked waits its turn again,
        // as the answer that never came was of what it was, but behind
        // those waiting already: one that stays refused and keeps changing
        // would else take its own turn straight back, for ever.
        if !again.is_empty() {
            for (quest, file) in again {
                self.to_want.entry(quest).or_default().insert(file);
            }
            asks.extend(self.ask_each_more());
        }
        asks
    }

    /// Asks for the next files of each quest with a turn free
    /// ([`Self::ask_more`]).
    fn ask_each_more(&mut self) -> Vec<Say> {
        // A quest withheld from the other end takes no turn: what it sent
        // back would only be kept until the hold lifts, and asked again.
        // A worker's is looked at wherever anything is asked of it, queued
        // or not, so what is asked ends with its writing.
        let mut quests: BTreeSet<&String> = self.to_want.keys().collect();
        if self.worker {
            let asked = self.wanted.keys().chain(&self.unanswered);
            quests.extend(asked.map(|(quest, _)| quest));
        }
        let quests: Vec<String> = quests
            .into_iter()
            .filter(|quest| !self.withholds_quest(quest).unwrap_or(false))
            .cloned()
            .collect();
        quests
            .iter()
            .flat_map(|quest| self.ask_more(quest))
            .collect()
    }

    /// Sends a file the other end asked for, as this end holds it now.
    fn want(&mut self, id: &str, key: &str, at: Option<u64>) -> io::Result<Vec<Say>> {
        // Asked first with nothing held, so an ask of a quest never
        // shared here takes no lock and leaves no lock's file behind,
        // and again holding the ledger, so no stop comes between. One
        // of a quest shared here no longer is let be, with all this
        // link asked of the quest, so none of it is waited on.
        if !is_quest(id) || !self.places.ledgers().shares(id) {
            self.asks_none(id);
            return Ok(Vec::new());
        }
        let Some(mut held) = self.places.ledgers().hold_shared(id)? else {
            self.asks_none(id);
            return Ok(Vec::new());
        };
        let quest = self.quest(id, &held.ledger);
        // One within a git clone is sent no end: a clone crosses as its
        // remote and branch, so no look said its files, and one read
        // here for the asking would be entered and said from then on.
        let Some(shared) = shared_of(key)
            .filter(|shared| quest.carries(shared) && !self.places.in_clone(id, shared))
        else {
            return Ok(Vec::new());
        };
        // A record waiting to move aside is never sent as the quest's.
        if held.ledger.aside && shared.place == Place::Record {
            return Ok(Vec::new());
        }
        // A worker is sent no large scratch file no carry names, asked
        // for or not, so one that grew since it was said stops crossing,
        // and one given the quest only to read none that stays home.
        if self.unsent(id, &quest, &held.ledger, key) {
            self.asked_at_home(id, &quest, &held.ledger, key);
            return Ok(Vec::new());
        }
        // A worker is sent one over the largest it may send home in
        // pieces alone, however it came to be sent it: named, carried,
        // or held there as here by the worker's own word. An ask naming
        // no place in it would have it read whole to be sent, whatever
        // its size, so it is answered from its first piece.
        let seen = quest.seen_of(&shared)?;
        let apart = self.worker || self.sibling();
        let large = apart && seen.is_some_and(|seen| seen.len > WORKER_LARGEST);
        let at = at.or(large.then_some(0));
        // No other end is sent in pieces a file it didn't ask for so,
        // and none is sent whole one past the most a file crosses whole
        // in: one that large on disk is refused by its size, before it
        // is hashed or read.
        let over = seen
            .map(|seen| seen.len)
            .filter(|len| at.is_none() && *len > WHOLE_LARGEST);
        if let Some(len) = over {
            self.refuse_whole(id, key, ("holds", len));
            return Ok(Vec::new());
        }
        let first = held.ledger.scan_one(&quest, &shared, &self.machine)?;
        let mut body = body_at(&quest, &shared, at)?;
        // Hashed again as it starts to cross, where a whole body read off
        // its hash or one crossing in pieces begins, so what is sent holds
        // what its hash says, whatever its size and time say. One in
        // pieces is hashed so at most REHASHED_AT_MOST times a
        // REHASHED_FOR, as each hash reads it whole, and an end may ask it
        // from its start as often as it likes. One the look just hashed,
        // its size or time new or too new to stand, isn't hashed twice.
        let file = (id.to_owned(), key.to_owned());
        let hashed = held
            .ledger
            .files
            .get(key)
            .is_some_and(|entry| entry.seen.is_none());
        let stale = !first.is_new()
            && match &body {
                Body::Whole(Some(bytes)) => held
                    .ledger
                    .files
                    .get(key)
                    .is_some_and(|entry| entry.state().hash != Some(content(bytes).hash)),
                Body::Piece { at, .. } => {
                    *at == 0
                        && !hashed
                        && self.rehashed.get(&file).is_none_or(|(since, times)| {
                            since.elapsed() >= REHASHED_FOR || *times < REHASHED_AT_MOST
                        })
                }
                Body::Whole(None) => false,
            };
        let sight = if stale {
            if matches!(body, Body::Piece { .. }) {
                self.rehashed
                    .retain(|_, (since, _)| since.elapsed() < REHASHED_FOR);
                let (since, times) = self
                    .rehashed
                    .get(&file)
                    .copied()
                    .unwrap_or((Instant::now(), 0));
                self.rehashed.insert(file, (since, times + 1));
            }
            let again = held.ledger.rescan_one(&quest, &shared, &self.machine)?;
            // Read again after it, so the body sent is the one hashed
            // last rather than one read before.
            body = body_at(&quest, &shared, at)?;
            again
        } else {
            first
        };
        // A machine asking holds the quest from now, so a deletion waits
        // for it even if it drops before saying it took the file; a
        // worker's word is kept apart and brings nothing back.
        let asked = !apart
            && (held.ledger.asked_by(&self.other)
                | held
                    .ledger
                    .carries_readme_alone(&self.other, quest.readme_alone));
        if sight.is_new() || asked {
            held.keep()?;
        }
        if sight == Sight::Changed {
            self.unsay(id, key);
        }
        let Some(entry) = held.ledger.files.get(key) else {
            return Ok(Vec::new());
        };
        // One past the most only as it was read is no more sent whole
        // than one found so on disk: one that grew between the look at
        // its size and its reading, or a record's text, which crosses
        // with its home folder marked and so may cross longer than it
        // is on disk. It was read, and hashed, to be found so. This
        // stays after the last read of the body, which is the one sent,
        // and holds for a worker too, whose ask was whole for a file
        // small enough on disk.
        if let Some(len) = body.whole_over() {
            self.refuse_whole(id, key, ("crosses as", len));
            return Ok(Vec::new());
        }
        let mode = quest.mode_of(&shared)?;
        Ok(vec![body.said(id, key, entry.state(), mode)])
    }

    /// Says in the log that file `key` of quest `id`, asked for whole,
    /// isn't sent, being past [`WHOLE_LARGEST`], with how it was found
    /// so (`how`: that it "holds" them on disk, or "crosses as" them)
    /// and its bytes (`len`): once for each name it is asked by for as
    /// long as this link stands, however often it is asked, so whoever
    /// wonders why it never lands on the other end can see, and what to
    /// do. The log is told of [`WHOLE_REFUSED_SAID`] names a link at
    /// most, the last line saying that no more are said, and none is
    /// forgotten while the link stands, so one refused, sent smaller
    /// and grown again is refused unsaid. Nothing is said back, as an
    /// end that old reads no refusal.
    fn refuse_whole(&mut self, id: &str, key: &str, (how, len): (&str, u64)) {
        let file = (id.to_owned(), key.to_owned());
        if self.whole_refused.len() >= WHOLE_REFUSED_SAID || !self.whole_refused.insert(file) {
            return;
        }
        let last = if self.whole_refused.len() == WHOLE_REFUSED_SAID {
            ". No more files refused so are said on this link"
        } else {
            ""
        };
        said!(
            "{} of {} {how} {len} bytes, more than the {WHOLE_LARGEST} a file is sent \
             whole in, and {} asked for it whole, as a mycelium older than pieces \
             does, so it is not sent: an end that asks for it in pieces is sent it, \
             so update mycelium there{last}",
            crate::declared::controls_escaped(key),
            crate::declared::controls_escaped(id),
            self.other,
        );
    }

    /// How many of `file`'s pieces this end keeps asked at once, as its
    /// piece at `at` comes. Its first piece, of a file asked in a turn,
    /// takes the quest's free turns too, so a lone large file keeps
    /// [`ASKED_AT_ONCE`] pieces in flight rather than one: one piece to a
    /// round trip moved 64 KiB a round trip, and on 29 November a 35.6 MB
    /// tarball never crossed within the two minutes `elsewhere` waits. One
    /// whose ask lapsed, a piece asked in no turn, or one from an end with
    /// longer pieces keeps one. Pieces asked ahead take turns as files do,
    /// so a quest keeps at most a turn of files and a turn of pieces, less
    /// one, in flight.
    fn ahead_of(&mut self, file: &(String, String), (at, stride): (u64, u64), lapsed: bool) -> u64 {
        // A piece longer than this end's is from an end built before
        // pieces shrank, whose eight would be 8 MiB in flight.
        if lapsed || !self.wanted.contains_key(file) || stride > PIECE {
            self.ahead.remove(file);
            return 1;
        }
        if at == 0 {
            // A crossing begun again counts nothing it asked before, and
            // one that ended however it did, its ask taken back, holds no
            // turn on.
            self.ahead.remove(file);
            let wanted = &self.wanted;
            self.ahead.retain(|asked, _| wanted.contains_key(asked));
            // Each piece asked ahead takes a turn of its quest's, so a
            // quest of several large files keeps no more in flight than
            // one of a single file.
            let taken = self.asked_of(&file.0) + self.asked_ahead_of(&file.0);
            let free = ASKED_AT_ONCE.saturating_sub(taken);
            let ahead = u64::try_from(1 + free).unwrap_or(1);
            self.ahead.insert(file.clone(), ahead);
            return ahead;
        }
        self.ahead.get(file).copied().unwrap_or(1)
    }

    /// How many pieces of quest `id`'s files are kept asked beyond the
    /// one of each file its turn holds, of files still asked.
    fn asked_ahead_of(&self, id: &str) -> usize {
        self.ahead
            .iter()
            .filter(|(file, _)| file.0 == id && self.wanted.contains_key(*file))
            .map(|(_, ahead)| usize::try_from(ahead.saturating_sub(1)).unwrap_or(usize::MAX))
            .sum()
    }

    /// Makes room for file `key` of quest `id` to begin crossing from the
    /// other end, a worker, under `hash`. A worker names the hash each
    /// piece is staged under, so what was staged of the file under
    /// another goes. And with [`WORKER_CROSSINGS`] other files staged,
    /// each that no ask awaits now goes too: what a quest stopped, a
    /// writing taken back, a gate's file refused or an ask lapsed left.
    /// So a worker's pieces fill no more of this disk than sixteen
    /// files, or as many as this machine asks of it at once. An ask
    /// lapsed whose pieces go so is made again from its start in its
    /// turn, as no late piece follows what is gone, whether or not each
    /// went. Room that can't be made is said, and the file begins all
    /// the same: one this machine asks for is never turned away.
    fn room_for(&mut self, id: &str, key: &str, hash: &str) {
        let failed = |error: io::Error| {
            said!(
                "making room for the pieces of {} of {}: {error}",
                crate::declared::controls_escaped(key),
                crate::declared::controls_escaped(id),
            );
        };
        let others = match self.pieces.begin(id, key, hash) {
            Ok(others) if others >= WORKER_CROSSINGS => others,
            Ok(_) => return,
            Err(error) => return failed(error),
        };
        let begun = (id.to_owned(), key.to_owned());
        let asked = self.wanted.keys().chain(self.gate_wanted.keys());
        let asked: BTreeSet<String> = asked
            .chain([&begun])
            .map(|(quest, key)| Pieces::name_of(quest, key))
            .collect();
        // Unread, none is known to be staged, so none is asked again
        // here: each waits for its other end's word, as one lapsed does.
        let staged = self.pieces.files().unwrap_or_else(|error| {
            failed(error);
            BTreeSet::new()
        });
        let lapsed: Vec<(String, String)> = self
            .unanswered
            .iter()
            .filter(|file| **file != begun)
            .filter(|(quest, key)| staged.contains(&Pieces::name_of(quest, key)))
            .cloned()
            .collect();
        let dropped = self.pieces.keep_only(&asked);
        let again = lapsed.len();
        for file in lapsed {
            self.unanswered.remove(&file);
            self.to_want.entry(file.0).or_default().insert(file.1);
        }
        match dropped {
            Ok(0) => {}
            Ok(dropped) => said!(
                "{}, a worker, had {others} files staged here in pieces as another began, \
                 so the {dropped} of them that no ask awaited were dropped, and the \
                 {again} whose asks had lapsed are asked again from their start",
                self.other
            ),
            Err(error) => failed(error),
        }
    }

    /// Stages a piece of a file the other end sent, asking for the next,
    /// and takes the file as a whole one once it is whole.
    fn piece(
        &mut self,
        id: &str,
        key: &str,
        theirs: &State,
        (at, len): (u64, u64),
        body: &str,
        mode: Option<u32>,
    ) -> io::Result<Vec<Say>> {
        let Some(hash) = theirs.hash.as_deref() else {
            return Ok(Vec::new());
        };
        let file = (id.to_owned(), key.to_owned());
        // A piece of a quest shared here no longer is let be, with all
        // this link asked of the quest, so none of it is waited on.
        if !self.places.ledgers().shares(id) {
            self.asks_none(id);
            return Ok(Vec::new());
        }
        // One doubted twice under this hash isn't asked again by a late
        // piece of it, as it isn't by its other end's word.
        if self.is_untrue(&file, theirs) {
            return Ok(Vec::new());
        }
        // One asked under a hash and sent under what isn't one is passed
        // over as [`Self::doubt`] says, its turn going to the next.
        if !is_hash(hash) {
            let asked = self.wanted.remove(&file).is_some();
            let lapsed = self.unanswered.remove(&file);
            if !asked && !lapsed {
                return Ok(Vec::new());
            }
            self.answered = Some(Instant::now());
            let again = self.doubt(id, key, hash.to_owned(), !asked);
            let mut next = self.ask_more(id);
            next.extend(again);
            return Ok(next);
        }
        let body = STANDARD
            .decode(body)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if at == 0 {
            // Begun from its start on this link, by whatever ask, it
            // leaves nothing an earlier link staged of it to ask on.
            self.left.remove(&Pieces::name_of(id, key));
            if self.worker {
                self.room_for(id, key, hash);
            }
        }
        match self.pieces.stage(id, key, hash, at, len, &body)? {
            Staged::More(next) => {
                // The next piece is asked in the same turn as the first,
                // of a file this end asked for; a piece unasked takes none.
                // One whose ask lapsed takes a turn back only where its
                // quest has one free, so late answers never leave more
                // than ASKED_AT_ONCE asked; else it waits for its turn,
                // asked again from its start then.
                let lapsed = self.unanswered.remove(&file);
                // An answer whether or not it finds a turn free, so the
                // rest keep theirs while the other end sends its pieces.
                let now = Instant::now();
                if lapsed || self.wanted.contains_key(&file) {
                    self.answered = Some(now);
                }
                if lapsed && self.asked_of(id) >= ASKED_AT_ONCE {
                    let queued = self.to_want.entry(id.to_owned()).or_default();
                    queued.insert(key.to_owned());
                    return Ok(Vec::new());
                }
                let stride = u64::try_from(body.len()).unwrap_or(u64::MAX);
                // The first piece of one asked on from where an earlier
                // link left it is its first on this one, so it takes
                // the quest's free turns as one at the start does.
                let begun = if self.ahead.get(&file) == Some(&0) {
                    0
                } else {
                    at
                };
                let ahead = self.ahead_of(&file, (begun, stride), lapsed);
                if lapsed || self.wanted.contains_key(&file) {
                    self.wanted.insert(file, now);
                }
                Ok(asked_after(begun, next, stride, ahead)
                    .take_while(|from| *from < len)
                    .map(|from| Say::Want {
                        quest: id.to_owned(),
                        file: key.to_owned(),
                        at: Some(from),
                    })
                    .collect())
            }
            Staged::Whole(whole) => {
                self.ahead.remove(&(id.to_owned(), key.to_owned()));
                self.take_file(id, key, theirs, Some(&whole), mode)
            }
            // The crossing begun again over it carries on.
            Staged::Astray => Ok(Vec::new()),
        }
    }

    /// Takes a file the other end sent, by how it settles against this
    /// end's as it stands now, saying what this end then holds if that is
    /// something new.
    fn file(
        &mut self,
        id: &str,
        key: &str,
        theirs: &State,
        body: Option<&str>,
        mode: Option<u32>,
    ) -> io::Result<Vec<Say>> {
        // One of a quest shared here no longer is let be, with all this
        // link asked of the quest, so none of it is waited on.
        if !self.places.ledgers().shares(id) {
            self.asks_none(id);
            return Ok(Vec::new());
        }
        let body = body
            .map(|body| STANDARD.decode(body))
            .transpose()
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        self.take_file(id, key, theirs, body.as_deref(), mode)
    }

    /// Takes a whole file the other end sent, or its deletion for `None`,
    /// as [`Self::file`] does, then asks for the next of the quest's in
    /// its turn, even where this one can't be taken, so one bad file never
    /// stops the rest.
    fn take_file(
        &mut self,
        id: &str,
        key: &str,
        theirs: &State,
        body: Option<&[u8]>,
        mode: Option<u32>,
    ) -> io::Result<Vec<Say>> {
        let file = (id.to_owned(), key.to_owned());
        let asked = self.wanted.remove(&file).is_some();
        let lapsed = self.unanswered.remove(&file);
        if asked || lapsed {
            self.answered = Some(Instant::now());
        }
        // Said again while its ask was on its way, it was queued again,
        // and taken now it needn't be asked a second time.
        if let Some(queued) = self.to_want.get_mut(id) {
            queued.remove(key);
            if queued.is_empty() {
                self.to_want.remove(id);
            }
        }
        // A sender with no body to send, its file gone or linked, isn't
        // doubted: only a body that misses its hash is, and one said under
        // what isn't a hash, with a body or none, which no node writes.
        let untrue = theirs
            .hash
            .as_ref()
            .filter(|hash| !is_hash(hash) || body.is_some_and(|body| content(body).hash != **hash))
            .cloned();
        let taken = self.take_whole(id, key, theirs, body, mode);
        // One asked for that can't be taken is still waited on, and asked
        // again as the other end next says it holds it, as an unanswered
        // ask is. One never asked for isn't waited on. One whose copy
        // doesn't hold what its hash says is doubted, as
        // [`Self::doubt`] says.
        let mut again = None;
        match untrue {
            Some(hash) if asked || lapsed => again = self.doubt(id, key, hash, !asked),
            None if taken.is_err() && (asked || lapsed) => {
                self.unanswered.insert(file);
            }
            None if taken.is_ok() => {
                self.untrue.remove(&file);
                self.told_untrue.remove(&file);
            }
            Some(_) | None => {}
        }
        let mut next = self.ask_more(id);
        next.extend(again);
        match taken {
            Ok(mut says) => {
                says.extend(next);
                Ok(says)
            }
            Err(error) if next.is_empty() => Err(error),
            Err(error) => {
                said!("sharing quests with {}: {error}", self.other);
                Ok(next)
            }
        }
    }

    /// Doubts file `key` of quest `id`, whose copy the other end sent
    /// didn't hold `hash`, the hash it said, and asks it again from its
    /// start the first time, where a sender hashes it anew, so an honest
    /// end racing a write recovers. A second copy off the same hash isn't
    /// asked again until the other end says another hash of it, and the
    /// quest's sessions are told, since that end sends one so each time:
    /// once a link until a copy of it is taken, and for a worker never,
    /// its miss only logged. It is still waited on. One whose ask had `lapsed` takes a turn back
    /// only where its quest has one free, as a piece does ([`Self::piece`]).
    ///
    /// One under what isn't a hash, which no node writes, is passed over at
    /// once: asking again can't mend it, nor can updating the other end,
    /// so it is asked no more under it, not waited on, and only logged.
    fn doubt(&mut self, id: &str, key: &str, hash: String, lapsed: bool) -> Option<Say> {
        let file = (id.to_owned(), key.to_owned());
        if !is_hash(&hash) {
            said!(
                "{} of {id} came from {} under what isn't a hash, so it is asked no \
                 more under it",
                crate::declared::controls_escaped(key),
                self.other,
            );
            self.unanswered.remove(&file);
            self.untrue.insert(file, Doubt { hash, twice: true });
            return None;
        }
        match self.untrue.get_mut(&file) {
            Some(doubt) if doubt.hash == hash && doubt.twice => {
                self.unanswered.insert(file);
                None
            }
            Some(doubt) if doubt.hash == hash => {
                doubt.twice = true;
                self.unanswered.insert(file.clone());
                // A worker names the file, so its words never reach the
                // sessions: they are only kept in the log. Another end's
                // are told once a link, however many hashes it says.
                if self.worker {
                    said!(
                        "{} of {id} came from {}, a worker, twice not holding what its \
                         hash says, so it is asked no more until it says another hash of it",
                        crate::declared::controls_escaped(key),
                        self.other,
                    );
                } else if self.told_untrue.insert(file) {
                    self.tell(
                        id,
                        &format!(
                            "{key} of {id} came from {other} twice not holding what its \
                             hash says, so {here} asks it no more until {other} says another \
                             hash of it. A node on {other} built before senders hash a file \
                             again as it crosses sends one so, as any does for a file \
                             replaced under its size and time more than twice in a minute: \
                             update it, or write the file again on {other}.",
                            other = self.other,
                            here = self.machine,
                        ),
                    );
                }
                None
            }
            _ => {
                self.untrue
                    .insert(file.clone(), Doubt { hash, twice: false });
                if lapsed && self.asked_of(id) >= ASKED_AT_ONCE {
                    let queued = self.to_want.entry(id.to_owned()).or_default();
                    queued.insert(key.to_owned());
                    return None;
                }
                self.wanted.insert(file, Instant::now());
                Some(Say::Want {
                    quest: id.to_owned(),
                    file: key.to_owned(),
                    at: Some(0),
                })
            }
        }
    }

    /// Whether the other end's copy of `file` under `theirs` came twice
    /// not holding what its hash says, so it isn't asked again.
    fn is_untrue(&self, file: &(String, String), theirs: &State) -> bool {
        self.untrue
            .get(file)
            .is_some_and(|doubt| doubt.twice && theirs.hash.as_ref() == Some(&doubt.hash))
    }

    /// How a whole file of `quest` that `settled` so against the other
    /// end's, `body`, settles once both copies are read, on the end that
    /// settles the two. One settled as a merge is merged: a journey
    /// against `base`, the last version both ends had, and a README where
    /// only its sessions and trees differ, settling otherwise as any
    /// other file written apart.
    ///
    /// A worker's merge only adds: its journey takes no entry of this
    /// end's out and is merged only where nothing of it would be lost
    /// ([`journey::added`]), and its README is merged only where neither
    /// copy is past [`WORKER_README_MERGED`]. One that adds
    /// nothing leaves this end's copy standing ([`Whole::Stands`]), and
    /// one that would make a file larger than a worker may send goes
    /// beside, so no worker grows a file here past [`WORKER_LARGEST`] an
    /// entry at a time. A file that would go beside, a worker's or a
    /// node's, is read for an append first ([`appended`]): the settler's
    /// stands where the other's only begins it ([`Whole::Stands`]), and
    /// the other's is taken where it is the longer. Anything else
    /// settles as it did.
    fn read_settled(
        &self,
        settled: Settled,
        (quest, shared): (&Quest, &Shared),
        body: Option<&[u8]>,
        base: Option<&str>,
    ) -> io::Result<Whole> {
        let merge = match settled {
            Settled::Merge(merge) if self.settles() => merge,
            Settled::Beside if self.settles() => return Ok(appended(quest, shared, body)),
            _ => return Ok(Whole::As(settled)),
        };
        let ours = quest.read(shared)?.unwrap_or_default();
        let ours = String::from_utf8_lossy(&ours);
        let theirs = String::from_utf8_lossy(body.unwrap_or_default());
        let merged = match merge {
            Merge::Journey if self.worker => match journey::added(base, &ours, &theirs) {
                Some(added) => added,
                None => return Ok(appended(quest, shared, body)),
            },
            Merge::Journey => journey::merged(base, &ours, &theirs),
            Merge::Log => log::merged(&ours, &theirs),
            Merge::Readme => {
                let short = !self.worker || ours.len().max(theirs.len()) <= WORKER_README_MERGED;
                let merged = short
                    .then(|| readme::merged(&ours, &theirs, &self.machine, &self.other))
                    .flatten();
                match merged {
                    Some(merged) => merged,
                    None => return Ok(appended(quest, shared, body)),
                }
            }
        };
        let len = u64::try_from(merged.len()).unwrap_or(u64::MAX);
        Ok(if !self.worker {
            Whole::Merged(merge, merged)
        } else if merged == ours {
            Whole::Stands
        } else if len > WORKER_LARGEST {
            Whole::As(Settled::Beside)
        } else {
            Whole::Merged(merge, merged)
        })
    }

    /// Keeps the journey of quest `id` taken whole from the other end,
    /// `text`, as the last both ends had: in `ledger` as ever, and for a
    /// worker as the one it holds on this link, under the hash of
    /// `theirs`.
    fn journey_taken(
        &mut self,
        id: &str,
        ledger: &mut Ledger,
        theirs: &State,
        text: Option<String>,
    ) {
        if self.worker {
            match (&theirs.hash, &text) {
                (Some(hash), Some(text)) => {
                    let held = (hash.clone(), text.clone());
                    self.held_journeys.insert(id.to_owned(), held);
                }
                _ => {
                    self.held_journeys.remove(id);
                }
            }
        }
        ledger.journey = text;
    }

    /// Keeps that this end's copy of file `key` of quest `id`, at `ours`,
    /// stands over the other end's, `theirs`, a worker's that adds
    /// nothing to it or a node's that only begins it, and says so once:
    /// the other's bytes are taken nowhere, and its own end takes this
    /// end's over them, which whoever asks why its change went should
    /// find said.
    fn stood_over(&mut self, (id, key): (&str, &str), theirs: &State, ours: &State) {
        let file = (id.to_owned(), key.to_owned());
        let stood = (theirs.hash.clone(), ours.hash.clone());
        if self.stands_over.insert(file, stood.clone()) != Some(stood) {
            let how = if self.worker {
                "a worker given it to write, adds nothing to"
            } else {
                "which wrote it apart, only begins"
            };
            said!(
                "{} of {} from {}, {how} this machine's, which stands",
                crate::declared::controls_escaped(key),
                crate::declared::controls_escaped(id),
                self.other
            );
        }
    }

    /// Takes a whole file as [`Self::take_file`] does, asking for nothing.
    fn take_whole(
        &mut self,
        id: &str,
        key: &str,
        theirs: &State,
        body: Option<&[u8]>,
        mode: Option<u32>,
    ) -> io::Result<Vec<Say>> {
        true_to_hash(id, key, theirs, body)?;
        self.unkeep(id, key);
        // One of a quest stopped since it was sent, as another link's
        // look may stop it while this file is hashed, is let be: held
        // anew and kept, its ledger would share the quest again.
        let Some(mut held) = self.places.ledgers().hold_shared(id)? else {
            return Ok(Vec::new());
        };
        let quest = self.quest(id, &held.ledger);
        let Some(shared) = shared_of(key)
            .filter(|shared| quest.carries(shared) && self.may_write(id, shared, body))
            .filter(|shared| self.has_room((id, key), (&quest, shared), &mut held, body))
        else {
            return Ok(Vec::new());
        };
        let mode = self.lands_at(&quest, &shared, mode)?;
        // The other end's copy has come, so this end's own record moves
        // aside before anything of it is written in its place. A deletion
        // writes nothing, and a waiting record holds nothing of the
        // quest's to delete, so it waits on.
        if shared.place == Place::Record {
            if body.is_none() && held.ledger.aside {
                return Ok(Vec::new());
            }
            // One whose own record can't move aside is refused, as a quest
            // whose taking up fails is, and the file is asked again when it
            // is tried again, while the other quests' files cross.
            if let Err(error) = self.aside_first(id, &mut held) {
                drop(held);
                let files = BTreeMap::from([(key.to_owned(), theirs.clone())]);
                self.refuse_holding(id, &error, files);
                return Ok(Vec::new());
            }
        }
        let sight = held.ledger.scan_one(&quest, &shared, &self.machine)?;
        if sight == Sight::Changed {
            self.unsay(id, key);
        }
        let ours = held.ledger.state_of(key);
        let joined = self.joined(&ours, theirs);
        let mut says = Vec::new();
        let settled = self.settled(&shared, &ours, theirs, (&held.ledger, key));
        let base = self.journey_base(id, &held.ledger);
        let whole = self.read_settled(settled, (&quest, &shared), body, base)?;
        let stands = matches!(whole, Whole::Stands);
        let entry = match whole {
            Whole::As(Settled::Keep) => None,
            Whole::As(Settled::Merge(_) | Settled::Beside) if !self.settles() => None,
            Whole::As(Settled::Take) => {
                self.ends_by_worker((id, key), &mut held, body)?;
                let written = quest.write(&shared, body, mode)?;
                self.counts(&mut held.ledger, &quest, &shared.path);
                if is_journey(&shared) {
                    let text = body.map(|body| String::from_utf8_lossy(body).into_owned());
                    self.journey_taken(id, &mut held.ledger, theirs, text);
                }
                Some(Entry {
                    hash: theirs.hash.clone(),
                    version: joined,
                    // Kept only once it can be trusted, so a change made
                    // here just after is seen.
                    seen: written.and_then(|written| lasting(written, clock())),
                })
            }
            Whole::Merged(merge, merged) => {
                // Both ends' entries are kept, and so is this end's mode.
                self.ends_by_worker((id, key), &mut held, Some(merged.as_bytes()))?;
                let written = quest.write(&shared, Some(merged.as_bytes()), None)?;
                self.counts(&mut held.ledger, &quest, &shared.path);
                let hash = Some(content(merged.as_bytes()).hash);
                // A worker's merge moves no base a node's is joined on.
                if merge == Merge::Journey && !self.worker {
                    held.ledger.journey = Some(merged);
                }
                Some(Entry {
                    hash,
                    version: joined.changed_on(&self.machine),
                    seen: written.and_then(|written| lasting(written, clock())),
                })
            }
            // This end's copy is said newer than the other end's, which
            // that end then takes whole, so the two hold one copy: left
            // apart, a wait for the quest to reach it would read it
            // behind for good. Between nodes the join alone is newer
            // than both, as the two were apart.
            Whole::Stands => {
                self.stood_over((id, key), theirs, &ours);
                Some(standing_at(&held.ledger, key, joined))
            }
            // Settling puts a copy beside only where both ends hold the
            // file, so a deletion never comes here; were one to, this
            // end's would be kept as it is. A merge is made before here.
            Whole::As(Settled::Merge(_) | Settled::Beside) => match body {
                None => None,
                Some(body) => {
                    let at = self.put_beside((id, key), &quest, &shared, theirs, (body, mode))?;
                    self.counts(&mut held.ledger, &quest, &at);
                    let newer = joined.changed_on(&self.machine);
                    Some(standing_at(&held.ledger, key, newer))
                }
            },
        };
        let entered = entry.is_some();
        if entered {
            self.settle_over(id, key, &theirs.version);
        }
        if let Some(entry) = entry {
            let state = entry.state();
            held.ledger.enter(key.to_owned(), entry);
            // Said even when this end now holds just what was sent, so the
            // other end knows it was taken: a wait for the quest to reach
            // this machine counts on it.
            says.push(Say::Holds {
                quest: id.to_owned(),
                files: BTreeMap::from([(key.to_owned(), state)]),
            });
        }
        let heard = self.heard_sent(&mut held.ledger, (id, key), theirs, entered && !stands);
        if entered || sight.is_new() || heard {
            held.keep()?;
        }
        Ok(says)
    }

    /// The mode a file the other end sent at `mode` lands at. A node's
    /// lands at the mode it says. A worker's lands as one nobody may run,
    /// whatever mode it says and whatever stood there: read and written
    /// as the file it lands on was, or as any new file is where there is
    /// none, so what a worker wrote over a file this machine runs isn't
    /// left for it to run.
    fn lands_at(
        &self,
        quest: &Quest,
        shared: &Shared,
        mode: Option<u32>,
    ) -> io::Result<Option<u32>> {
        if !self.worker {
            return Ok(mode);
        }
        Ok(quest.mode_of(shared)?.map(|held| held & !0o111))
    }

    /// Puts the other end's copy of `key` of quest `id`, `body` at `mode`,
    /// beside this end's and tells of it, unless a copy already beside
    /// holds it, so a copy is told of once. A copy from an earlier clash
    /// stays as it is unless this one begins with it ([`Quest::put_beside`]).
    /// Answers the path it is beside at.
    fn put_beside(
        &mut self,
        (id, key): (&str, &str),
        quest: &Quest,
        shared: &Shared,
        theirs: &State,
        (body, mode): (&[u8], Option<u32>),
    ) -> io::Result<String> {
        let beside = quest.put_beside(shared, &self.other, body, mode)?;
        match &beside.put {
            Put::Held | Put::Over | Put::Anew => {}
            // One beside that can't be read, as one made unreadable while
            // its clash is settled, holds nothing known, so the copy is
            // written over it, made readable.
            Put::Unread(error) => said!(
                "reading the copy from {} beside {} of {id}: {error}, so it is written over",
                self.other,
                crate::declared::controls_escaped(key),
            ),
            Put::Last => said!(
                "{BESIDE_AT_MOST} copies from {} stand beside {} of {id}, so the last of them, \
                 {}, is written over",
                self.other,
                crate::declared::controls_escaped(key),
                crate::declared::controls_escaped(&beside.at.path),
            ),
        }
        if !matches!(beside.put, Put::Held) {
            self.kept_beside(id, key, &beside.at.path);
        }
        let at = beside.at.path;
        let file = (id.to_owned(), key.to_owned());
        self.beside_as
            .insert(file, (theirs.hash.clone(), at.clone()));
        Ok(at)
    }

    /// Whether the worker at the other end has room to write `body` as
    /// `shared` of quest `id`'s record: what it wrote of the quest in
    /// all, by `ledger`'s count ([`Ledger::written`]), stays within
    /// [`WORKER_IN_ALL`] with it, a file written again counted once
    /// and each as [`counted`]. At the bound, what it wrote that is on
    /// this machine no longer is forgotten first and the ledger kept
    /// so, so files taken out of the record make room. The file to
    /// come is judged by the bytes that crossed and counted, once
    /// written, by what this disk then holds ([`Self::counts`]), so the
    /// count may pass the bound by one file. One with no room isn't
    /// taken, which the log and the quest's sessions are told once a
    /// link, the sessions never in the worker's words; from then
    /// nothing of the quest is taken from the worker on that link,
    /// whatever room there is, and nothing more of it is asked in its
    /// turn ([`Self::ask_more`]), but the file `key` that found it full
    /// is waited on, so a worker leaving isn't let go with what this
    /// end refused. An end that is no worker always has room.
    fn has_room(
        &mut self,
        (id, key): (&str, &str),
        (quest, shared): (&Quest, &Shared),
        held: &mut Held,
        body: Option<&[u8]>,
    ) -> bool {
        if !self.worker {
            return true;
        }
        if self.full.contains_key(id) {
            return false;
        }
        let len = u64::try_from(body.map_or(0, <[u8]>::len)).unwrap_or(u64::MAX);
        let within = |ledger: &Ledger| {
            let written = ledger.written.get(&self.other).into_iter().flatten();
            let others = written.filter(|(path, _)| **path != shared.path);
            let all = others.fold(counted(&shared.path, len), |all, (_, len)| {
                all.saturating_add(*len)
            });
            all <= WORKER_IN_ALL
        };
        if within(&held.ledger) {
            return true;
        }
        if self.forgets_gone(id, quest, held) && within(&held.ledger) {
            return true;
        }
        self.to_want.remove(id);
        self.wanted.retain(|(quest, _), _| quest != id);
        self.unanswered.retain(|(quest, _)| quest != id);
        self.full.insert(id.to_owned(), key.to_owned());
        self.waited.insert(id.to_owned());
        let other = self.other.clone();
        said!(
            "{other}, a worker, would have written more than {WORKER_IN_ALL} bytes of \
             {}'s record in all, the most a worker may, with {}, so it isn't taken, and \
             nothing more of the quest is taken from it on this link",
            crate::declared::controls_escaped(id),
            crate::declared::controls_escaped(&shared.path),
        );
        // The worker names the file, so its words never reach the
        // sessions: the log alone names it.
        self.tell(
            id,
            &format!(
                "{other}, a worker given {id} to write, has written as much of its \
                 record as a worker may, {WORKER_IN_ALL} bytes in all, so what it writes \
                 now isn't taken on {here}, whose log names the file. Files it wrote \
                 that are taken out of the record on {here} make room, once its link \
                 is made again.",
                here = self.machine,
            ),
        );
        false
    }

    /// Forgets, in quest `id`'s ledger `held`, each file the worker at
    /// the other end wrote of its record that is on this machine no
    /// longer, keeping the ledger so, and answers whether any was. One
    /// that can't be looked at stays counted, and a ledger that can't
    /// be kept is said in the log, the count standing as it was kept
    /// last.
    fn forgets_gone(&self, id: &str, quest: &Quest, held: &mut Held) -> bool {
        let Some(written) = held.ledger.written.get_mut(&self.other) else {
            return false;
        };
        let before = written.len();
        written.retain(|path, _| {
            let (place, path) = (Place::Record, path.clone());
            !matches!(quest.seen_of(&Shared { place, path }), Ok(None))
        });
        let forgot = written.len() < before;
        if forgot && let Err(error) = held.keep() {
            said!(
                "what {}, a worker, wrote of {}'s record that is here no longer can't \
                 be kept forgotten: {error}",
                self.other,
                crate::declared::controls_escaped(id),
            );
        }
        forgot
    }

    /// Counts what the worker at the other end wrote at `path` of
    /// `quest`'s record, in the quest's `ledger`, as what this disk now
    /// holds there ([`counted`]): its places made this machine's, and
    /// the whole of a copy beside that already held what came, so a
    /// shorter body counts no file down that stands as long as it was.
    /// One that can't be looked at keeps what it counted for, and what
    /// an end that is no worker writes isn't counted.
    fn counts(&self, ledger: &mut Ledger, quest: &Quest, path: &str) {
        if !self.worker {
            return;
        }
        let (place, at) = (Place::Record, path.to_owned());
        if let Ok(Some(seen)) = quest.seen_of(&Shared { place, path: at }) {
            let written = ledger.written.entry(self.other.clone()).or_default();
            written.insert(path.to_owned(), counted(path, seen.len));
        }
    }

    /// Whether a file of quest `id` the other end sent, `shared`, holding
    /// `body` or deleted for `None`, may be written here: anything from a
    /// machine that isn't a worker, and from a worker only a plain file of
    /// the record of a quest it was given to write, never its harness
    /// log, which this machine's programs read, and never a deletion.
    /// Nor a README that is no text: it says nothing of the quest's end
    /// here ([`Places::ended`]), so whatever made text of it after, a
    /// merge on another link or a program writing it again, would end
    /// the quest with no word of whose end it is.
    fn may_write(&self, id: &str, shared: &Shared, body: Option<&[u8]>) -> bool {
        if !self.worker {
            return true;
        }
        let readme = shared.place == Place::Record && shared.path == "README.md";
        let text = !readme || body.is_none_or(|body| std::str::from_utf8(body).is_ok());
        let why = if !text {
            "which is no text, as a README is"
        } else if !(self.writes(id) && worker_writes(shared) && body.is_some()) {
            "which it may not write"
        } else if too_long(&shared.path) {
            "at a path longer than a worker may write"
        } else {
            return true;
        };
        said!(
            "{}, a worker, sent {} of {}, {why}, so it isn't taken",
            self.other,
            crate::declared::controls_escaped(&shared.path),
            crate::declared::controls_escaped(id),
        );
        false
    }

    /// How this end's file `key`, `ours`, settles against the other end's
    /// `theirs`, as [`settle`] says, but for a worker by this end's own
    /// `ledger` alone, never the version it sends: its file is taken only
    /// where it was built on this end's copy as it stands, the copy the
    /// worker last said it held ([`Ledger::built_on`]), or where this end
    /// holds none and the worker never held one of it. Its journey written
    /// apart is merged by entry, only adding its own, and its README by
    /// session and tree where nothing else differs; anything else it
    /// wrote is put beside this end's copy, never merged in or over it,
    /// unless one copy only begins the other ([`Self::read_settled`]).
    fn settled(
        &self,
        shared: &Shared,
        ours: &State,
        theirs: &State,
        (ledger, key): (&Ledger, &str),
    ) -> Settled {
        // A copy as old as a deletion forgotten here is never taken.
        if ledger.forgotten_over(key, theirs).is_some() {
            return Settled::Keep;
        }
        if !self.worker {
            return settle(shared, ours, theirs);
        }
        if ours.hash == theirs.hash {
            Settled::Keep
        } else if ours.hash.as_deref() == ledger.built_on(&self.other, key) {
            Settled::Take
        } else if ours.hash.is_none() || theirs.hash.is_none() {
            Settled::Beside
        } else if is_journey(shared) {
            Settled::Merge(Merge::Journey)
        } else if shared.place == Place::Record && shared.path == "README.md" {
            Settled::Merge(Merge::Readme)
        } else {
            Settled::Beside
        }
    }

    /// The version this end's file holds once it settles `ours` against
    /// the other end's `theirs`. A worker's adds only its own changes, and
    /// this end's once more, so what it says of any other machine never
    /// reaches the machines sharing the quest, and whatever this end then
    /// holds is newer than this end's copy was, and than the worker's,
    /// where the worker built only on this end's copies.
    fn joined(&self, ours: &State, theirs: &State) -> Version {
        if self.worker {
            ours.version
                .joined(&theirs.version.of(&self.other))
                .changed_on(&self.machine)
        } else {
            ours.version.joined(&theirs.version)
        }
    }

    /// Whether a piece or whole file of quest `id` a worker sent, `key`,
    /// of `len` bytes, is one this end may stage: only a file of the
    /// record it asked for ([`Self::written_by_worker`]), and no larger
    /// than [`WORKER_LARGEST`], so a worker can fill none of this
    /// machine's disk with what it wasn't asked for. One whose ask waits
    /// its turn, as a lapsed ask put back does, isn't taken either, and
    /// is said as that rather than as unasked: it is asked in its
    /// turn, from its start or on from what an earlier link left
    /// staged of it, and what comes before then follows nothing.
    fn worker_sends(&self, id: &str, key: &str, len: u64) -> bool {
        let file = (id.to_owned(), key.to_owned());
        let asked = self.wanted.contains_key(&file) || self.unanswered.contains(&file);
        let may =
            len <= WORKER_LARGEST && shared_of(key).is_some_and(|shared| worker_writes(&shared));
        if asked && may {
            return true;
        }
        if may
            && self
                .to_want
                .get(id)
                .is_some_and(|queued| queued.contains(key))
        {
            said!(
                "{}, a worker, sent {} of {} while its ask waits its turn, so it isn't \
                 taken, and is asked for in its turn",
                self.other,
                crate::declared::controls_escaped(key),
                crate::declared::controls_escaped(id),
            );
            return false;
        }
        said!(
            "{}, a worker, sent {} of {} unasked or larger than {WORKER_LARGEST} bytes, so \
             it isn't taken",
            self.other,
            crate::declared::controls_escaped(key),
            crate::declared::controls_escaped(id),
        );
        false
    }

    /// Keeps in `ledger` that the other end holds file `key` of quest `id`
    /// at `theirs`, at least, since it sent it, returning whether that is
    /// new: as a machine sharing the quest, or for a worker as word kept
    /// apart ([`Ledger::read_by`]), so taking its writes never lets its
    /// runs into this machine's trees. Each file `taken` from a worker is
    /// said, with the worker and the file.
    fn heard_sent(
        &self,
        ledger: &mut Ledger,
        (id, key): (&str, &str),
        theirs: &State,
        taken: bool,
    ) -> bool {
        let files = BTreeMap::from([(key.to_owned(), theirs.clone())]);
        if !self.worker && !self.sibling() {
            return ledger.heard(&self.other, files);
        }
        if taken && self.worker {
            said!(
                "took {} of {} from {}, a worker given it to write",
                crate::declared::controls_escaped(key),
                crate::declared::controls_escaped(id),
                self.other
            );
        }
        ledger.read_by(&self.other, files)
    }
}

/// How many bytes a whole file sent as `body`, in base64, holds.
fn sent_len(body: Option<&str>) -> u64 {
    body.map_or(0, |body| {
        u64::try_from(body.len() / 4 * 3).unwrap_or(u64::MAX)
    })
}

/// Whether a worker given a quest to write may write `shared` of it: a
/// file of its record, but never its harness log, which this machine's
/// programs read.
fn worker_writes(shared: &Shared) -> bool {
    shared.place == Place::Record && shared.path != "harness.log"
}

/// Whether file `key` of `quest` is one no worker is sent for its size:
/// a file of its scratch larger than [`WORKER_LARGEST`], as `ledger`
/// last saw it or as it stands now, that no carry `worker` may yet need
/// names ([`carried`]). A scratch holds whatever a session left there,
/// and on 4 December one tar of 218 MB, left twice in a handover, took a
/// room's whole uplink for forty minutes; what a session started there
/// needs is what the carry that starts it names.
pub(super) fn too_large_for_worker(
    quest: &Quest,
    ledger: &Ledger,
    key: &str,
    worker: &str,
) -> bool {
    let Some(shared) = shared_of(key).filter(|shared| shared.place == Place::Scratch) else {
        return false;
    };
    let large = |seen: super::ledger::Seen| seen.len > WORKER_LARGEST;
    let seen = ledger.files.get(key).and_then(|entry| entry.seen);
    // One the ledger last saw small may have grown since, so it is
    // looked at as it stands as well.
    let large = seen.is_some_and(large) || quest.seen_of(&shared).ok().flatten().is_some_and(large);
    large && !carried(quest, ledger, &shared.path, worker)
}

/// Whether file `key` of `quest` is one a worker given the quest only
/// to read has no use for, so a wait for it counts none: anything of its
/// scratch, which holds the carries of the seats that write it and the
/// folders they work in, and an attachment larger than
/// [`READER_LARGEST`], as `ledger` last saw it or as it stands now.
/// Such a worker reads the quest by its README, its journey, its
/// documents and what they cite in words; on 5 December
/// QEST-20261023-Y2YBTS, shared so a seat on a quest under it could
/// read its README, had a room's start wait on 115 MB of a gallery's
/// images, and each of five rooms that only read QEST-20261120-M6HZ8T
/// was sent 52 MB of two scratch folders named for the seats that
/// write it.
pub(super) fn home_from_a_reader(quest: &Quest, ledger: &Ledger, key: &str) -> bool {
    let Some(shared) = shared_of(key) else {
        return false;
    };
    if shared.place == Place::Scratch {
        return true;
    }
    let rest = shared.path.strip_prefix("attachments");
    let large = |seen: super::ledger::Seen| seen.len > READER_LARGEST;
    let seen = ledger.files.get(key).and_then(|entry| entry.seen);
    rest.is_some_and(|rest| rest.starts_with('/'))
        && (seen.is_some_and(large) || quest.seen_of(&shared).ok().flatten().is_some_and(large))
}

/// Whether file `key` of a quest is one of its record's attachments,
/// which a worker given them whole is sent whatever their size
/// ([`Places::give_attachments`]).
pub(super) fn is_attachment(key: &str) -> bool {
    key.starts_with("record/attachments/")
}

/// Whether `machine` said it holds file `key` as `ledger` holds it, by
/// its content's hash.
pub(super) fn holds_as_here(ledger: &Ledger, machine: &str, key: &str) -> bool {
    let Some(hash) = ledger.files.get(key).and_then(|entry| entry.hash.as_ref()) else {
        return false;
    };
    [&ledger.theirs, &ledger.read]
        .into_iter()
        .filter_map(|said| said.get(machine)?.get(key))
        .any(|state| state.hash.as_ref() == Some(hash))
}

/// Whether a carry `worker` may yet need names the scratch file at
/// `path`: a done file beside it ([`done_beside`]), whose session
/// hasn't started on another machine since it was written
/// ([`started_elsewhere`]), says it is its session's file or the bundle
/// or patch of one of its trees. A handover keeps every carry made
/// through it, and only one yet to start, or one starting on the worker,
/// is one a session there needs.
fn carried(quest: &Quest, ledger: &Ledger, path: &str, worker: &str) -> bool {
    let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
    let named = |done: &Shared| names(quest, done).is_ok_and(|named| named.contains(name));
    let beside = done_beside(ledger, path);
    let mut needed = beside
        .iter()
        .filter(|done| !started_elsewhere(quest, ledger, done, worker));
    needed.any(named)
}

/// Whether the session of the done file `done` of `quest` started on a
/// machine other than `worker`, from that done file as `ledger` holds
/// it: the mark its start left beside it names, a line each after the
/// session's id, the machine it started on and the hash of the done file
/// it started from. The mark is made as the start is answered, before
/// the session arriving has read its bundle, so one naming the worker
/// withholds nothing from it; one naming another done file is of a
/// carry before this one, which is yet to start; and one naming no
/// machine, longer than [`STARTED_LARGEST`] or unread says nothing of
/// where, so the carry's files are sent. Nor does one older than the
/// done file, which is of a start before that writing, as the carry
/// reads one: a session carried again may write its done file the
/// same, byte for byte. A mark is read only where `ledger` holds it, a
/// file a look found, and then as it stands, opened without waiting
/// and read only where what was opened is a plain file that short
/// ([`read_short`]): a pipe under a mark's name, there since or put
/// there after a look, holds no read for a writer with the ledger
/// held.
fn started_elsewhere(quest: &Quest, ledger: &Ledger, done: &Shared, worker: &str) -> bool {
    let Some(session) = done.path.strip_suffix(crate::carry::through::DONE) else {
        return false;
    };
    let mark = Shared {
        place: Place::Scratch,
        path: format!("{session}{STARTED}"),
    };
    let found = ledger.files.get(&key_of(&mark));
    if found.is_none_or(|entry| entry.hash.is_none()) {
        return false;
    }
    let (Ok(Some(marked)), Ok(Some(written))) = (quest.seen_of(&mark), quest.seen_of(done)) else {
        return false;
    };
    if marked.len > STARTED_LARGEST || marked.modified < written.modified {
        return false;
    }
    let read = quest.path_of(&mark).ok();
    let Some(read) = read.and_then(|path| read_short(&path, STARTED_LARGEST)) else {
        return false;
    };
    let Ok(said) = std::str::from_utf8(&read) else {
        return false;
    };
    let mut lines = said.lines().skip(1).map(str::trim);
    let (Some(on), Some(from)) = (lines.next(), lines.next()) else {
        return false;
    };
    let held = ledger.files.get(&key_of(done));
    let held = held.and_then(|entry| entry.hash.as_deref());
    !on.is_empty() && on != worker && held == Some(from)
}

/// The scratch files of `quest` over [`WORKER_LARGEST`] that `ledger`
/// holds beside a start's mark among `changed`, each of which that mark
/// may withhold from a worker though it was said before: a carry's
/// bundle is written, and said, before its start is answered. One whose
/// length the ledger has yet to keep is looked at as it stands.
fn large_beside_marks(quest: &Quest, ledger: &Ledger, changed: &BTreeSet<String>) -> Vec<String> {
    let large = |key: &String, entry: &Entry| {
        let seen = entry.seen.or_else(|| {
            let shared = shared_of(key)?;
            quest.seen_of(&shared).ok().flatten()
        });
        entry.hash.is_some() && seen.is_some_and(|seen| seen.len > WORKER_LARGEST)
    };
    let mut beside = Vec::new();
    let marks = changed.iter().filter(|key| key.ends_with(STARTED));
    let folders: BTreeSet<&str> = marks
        .filter_map(|key| key.rsplit_once('/'))
        .map(|(folder, _)| folder)
        .collect();
    for folder in folders {
        let within = format!("{folder}/");
        let files = ledger.files.range(within.clone()..);
        let files = files.take_while(|(key, _)| key.starts_with(&within));
        let files = files.filter(|(key, _)| !key[within.len()..].contains('/'));
        beside.extend(
            files
                .filter(|(key, entry)| large(key, entry))
                .map(|(key, _)| key.clone()),
        );
    }
    beside
}

/// What stands for when the carries beside the scratch file `key` were
/// last written or started: the times `ledger` saw on their done files
/// and marks, each folded in at its place among them, so one withheld
/// is judged again only once either is written, and then even where
/// two writes leave two of them at each other's times, which a sum
/// would read as none.
fn carries_as_of(ledger: &Ledger, key: &str) -> u128 {
    use crate::carry::through::DONE;
    /// What each time before is multiplied by as the next is added, so
    /// two times that change places fold to another value. Three or
    /// more may still be put in an order that folds to the same.
    const PLACE: u128 = 0x0100_0000_01b3;
    let Some((folder, _)) = key.rsplit_once('/') else {
        return 0;
    };
    let beside = format!("{folder}/");
    ledger
        .files
        .range(beside.clone()..)
        .take_while(|(key, _)| key.starts_with(&beside))
        .filter(|(key, _)| key.ends_with(DONE) || key.ends_with(STARTED))
        .filter_map(|(_, entry)| entry.seen)
        .fold(0, |as_of: u128, seen| {
            as_of.wrapping_mul(PLACE).wrapping_add(seen.modified)
        })
}

/// What a link holds of the files of a quest that stay home from a
/// worker given it only to read.
#[derive(Default)]
struct Home {
    /// Their keys.
    keys: BTreeSet<String>,
    /// Whether a look said them, the quest given to write since: they
    /// are let go once that look stands.
    said: bool,
    /// Those of them a look said, the quest's attachments given whole
    /// since: they are let go once that look stands.
    freed: BTreeSet<String>,
    /// Whether the quest's attachments were given the worker whole as
    /// the log last said that some stay home, or `None` where it
    /// hasn't: it says so once, and again when that changes, as the
    /// line names which kinds stay.
    logged: Option<bool>,
    /// Whether the log said that the worker asked for one, which it
    /// says once.
    asked: bool,
}

/// What a link holds of a scratch file it withholds from a worker for
/// its size.
struct Withheld {
    /// What was said of the done files beside it that name nothing.
    unread: String,
    /// When the carries beside it were last written or started, as it
    /// was judged ([`carries_as_of`]).
    as_of: u128,
}

/// The done files `ledger` holds beside the scratch file at `path`,
/// where that is the folder of the handover a machine's carries are put
/// in, and none elsewhere.
fn done_beside(ledger: &Ledger, path: &str) -> Vec<Shared> {
    let Some((folder, _)) = path.rsplit_once('/') else {
        return Vec::new();
    };
    let mut parts = folder.split('/');
    if parts.next() != Some(HANDOVER) || parts.next().is_none() || parts.next().is_some() {
        return Vec::new();
    }
    let beside = format!("scratch/{folder}/");
    ledger
        .files
        .range(beside.clone()..)
        .take_while(|(key, _)| key.starts_with(&beside))
        .filter(|(key, entry)| entry.hash.is_some() && key.ends_with(crate::carry::through::DONE))
        .filter_map(|(key, _)| shared_of(key))
        .collect()
}

/// Why each done file beside the file `key` of `quest` names nothing,
/// where any can't be read for what it names, to follow what is said
/// of a file withheld for its size.
fn unread_beside(quest: &Quest, ledger: &Ledger, key: &str) -> String {
    let path = shared_of(key).map(|shared| shared.path).unwrap_or_default();
    let unread = |done: &Shared| {
        let why = names(quest, done).err()?;
        let done = crate::declared::controls_escaped(&done.path);
        Some(format!("; {done} beside it {why}"))
    };
    done_beside(ledger, &path)
        .iter()
        .filter_map(unread)
        .collect()
}

/// What a carry's done file says is beside it, of all it says.
#[derive(Deserialize)]
struct Carried {
    #[serde(default, rename = "sessionFile")]
    session_file: Option<String>,
    #[serde(default)]
    trees: Vec<CarriedTree>,
}

/// What a done file says of one tree is beside it.
#[derive(Deserialize)]
struct CarriedTree {
    #[serde(default)]
    bundle: Option<String>,
    #[serde(default)]
    patch: Option<String>,
}

/// The files the done file `done` of `quest` names beside it, or why it
/// names none: it is longer than [`DONE_LARGEST`], can't be read or
/// isn't a done file's JSON. It is read as a start's mark is, opened
/// without waiting and only where what was opened is a plain file that
/// short ([`read_short`]): a pipe under a done file's name, or one
/// grown since it was looked at, holds no read for a writer with the
/// ledger held, and names nothing.
fn names(quest: &Quest, done: &Shared) -> Result<BTreeSet<String>, String> {
    let unread = |error: io::Error| format!("can't be read ({error})");
    let seen = quest.seen_of(done).map_err(unread)?;
    if seen.is_some_and(|seen| seen.len > DONE_LARGEST) {
        return Err(format!(
            "is longer than the {DONE_LARGEST} bytes read of one"
        ));
    }
    // One that isn't here, or is reached through a link, reads as empty.
    let read = match seen {
        Some(_) => {
            let path = quest.path_of(done).map_err(unread)?;
            read_short(&path, DONE_LARGEST).ok_or_else(|| {
                format!("isn't a plain file of {DONE_LARGEST} bytes or fewer as it is read")
            })?
        }
        None => Vec::new(),
    };
    let carried: Carried = serde_json::from_slice(&read).map_err(|error| {
        let error = crate::declared::controls_escaped(&error.to_string());
        format!("isn't a done file's JSON ({error})")
    })?;
    let trees = carried.trees.into_iter();
    let named = trees.flat_map(|tree| [tree.bundle, tree.patch]);
    Ok(named.chain([carried.session_file]).flatten().collect())
}

/// The clones `ledger` holds once those `found` in the scratch folders
/// `walked` are entered, forgetting those no longer there. A clone that
/// can't be made again is left out.
fn clones_from(
    ledger: &Ledger,
    walked: &BTreeSet<String>,
    found: &BTreeMap<String, Option<Clone>>,
) -> BTreeMap<String, Clone> {
    let mut clones: BTreeMap<String, Clone> = ledger
        .clones
        .iter()
        .filter(|(path, _)| {
            path.split('/')
                .next()
                .is_some_and(|folder| !walked.contains(folder))
        })
        .map(|(path, clone)| (path.clone(), clone.clone()))
        .collect();
    for (path, clone) in found {
        if let Some(clone) = clone.as_ref().filter(|clone| clone.may_clone()) {
            clones.insert(path.clone(), clone.clone());
        }
    }
    clones
}

/// Whether a quest's README says it has ended: its front matter's `status`
/// is `concluded` or `retired`.
fn has_ended(readme: &str) -> bool {
    let mut lines = readme.lines();
    if lines.next().map(str::trim_end) != Some("---") {
        return false;
    }
    lines
        .take_while(|line| line.trim_end() != "---")
        .filter_map(|line| line.strip_prefix("status:"))
        .any(|status| matches!(status.trim(), "concluded" | "retired"))
}

/// How a whole file that came settles on this end once both copies are
/// read ([`Exchange::read_settled`]).
enum Whole {
    /// As it settled by what each end said of it, with nothing read.
    As(Settled),
    /// Merged, into this text.
    Merged(Merge, String),
    /// The other end's copy holds nothing this end's lacks, a worker's
    /// that adds nothing or a node's that only begins it, so this end's
    /// stands as it is, said newer than the other's, which takes it.
    Stands,
}

/// Refuses file `key` of quest `id` where `body`, what was sent of it,
/// isn't what `theirs` says its hash is.
fn true_to_hash(id: &str, key: &str, theirs: &State, body: Option<&[u8]>) -> io::Result<()> {
    if body.map(|body| content(body).hash) == theirs.hash {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{key} of {id} doesn't hold what its hash says"),
    ))
}

/// This end's entry of file `key` as `ledger` holds it, at `version`: its
/// copy stands as it is, said newer than the one it settled against, so
/// the other end takes it whole.
fn standing_at(ledger: &Ledger, key: &str, version: Version) -> Entry {
    Entry {
        version,
        ..ledger.files.get(key).cloned().unwrap_or_default()
    }
}

fn is_journey(shared: &Shared) -> bool {
    shared.place == Place::Record && shared.path == "JOURNEY.md"
}

/// How a file that would go beside this end's settles where one copy
/// only begins the other, `body` the other end's: the longer holds all
/// the shorter says, so the other's is taken where it is the longer, and
/// this end's stands where it is. The shorter is behind the longer, not
/// apart from it, as a room's copy of a day's journal is that home has
/// added to since. A copy cut short is read so too, and comes back
/// whole. One that holds nothing begins every file and says nothing of
/// any, so it goes beside, as anything else does, and so does the
/// other's where this end's can't be read.
fn appended(quest: &Quest, shared: &Shared, body: Option<&[u8]>) -> Whole {
    let (Some(theirs), Some(ours)) = (body, quest.read(shared).ok().flatten()) else {
        return Whole::As(Settled::Beside);
    };
    if ours.is_empty() || theirs.is_empty() {
        Whole::As(Settled::Beside)
    } else if theirs.starts_with(&ours) {
        Whole::As(Settled::Take)
    } else if ours.starts_with(theirs) {
        Whole::Stands
    } else {
        Whole::As(Settled::Beside)
    }
}

/// Whether the worker `other` holds, as `theirs`, the copy of this end's
/// file `key` it last said it held, where this end's has changed since:
/// whatever it wrote since came to nothing and it is only behind, so its
/// copy is neither asked for nor put beside. One of a file gone here is
/// asked as ever.
fn only_behind(ledger: &Ledger, other: &str, key: &str, theirs: &State) -> bool {
    ledger.state_of(key).hash.is_some()
        && theirs.hash.is_some()
        && theirs.hash.as_deref() == ledger.built_on(other, key)
}

/// Refuses sharing `quest` from here while `ledger` says its record waits
/// for the copy of the machine it was heard from, naming it, since a
/// share or carry from here would be one of a record about to move aside.
fn waits(quest: &str, ledger: &Ledger) -> io::Result<()> {
    if !ledger.aside {
        return Ok(());
    }
    let from = ledger.waits_for.as_deref().unwrap_or("another machine");
    Err(io::Error::other(format!(
        "{quest} is shared from {from}, so the copy here moves aside as {from}'s comes; \
         share or carry it from here once it has"
    )))
}

/// The line saying `other`, a worker, spoke of quest `id`, which this end
/// doesn't take as `given` says. Each line a worker's words reach is said
/// with each control and format character escaped, as
/// [`crate::declared::controls_escaped`] does: its words can't start a
/// line of their own or turn the rest.
fn untaken_quest(other: &str, id: &str, given: &str) -> String {
    let id = crate::declared::controls_escaped(id);
    format!("{other}, a worker, spoke of {id}, {given}, so it isn't taken")
}

/// How many files the outbox's folder `landing` holds, but a writing's
/// hidden ones; none where it isn't made yet.
fn outbox_count(landing: &Path) -> usize {
    fs::read_dir(landing).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .filter(|entry| !entry.file_name().as_encoded_bytes().starts_with(b"."))
            .count()
    })
}

/// What the plain file at `path` holds: none where it is a link, isn't
/// a file or can't be read. It is opened without following a link or
/// waiting, so a link never answers for what it points at, and a FIFO
/// never holds the node for a writer.
fn read_plainly(path: &Path) -> Option<Vec<u8>> {
    use io::Read as _;
    let mut body = Vec::new();
    opened_plainly(path)?.read_to_end(&mut body).ok()?;
    Some(body)
}

/// What the plain file at `path` holds where that is `most` bytes or
/// fewer, opened as [`read_plainly`] opens one and read no further
/// than a byte past `most`: none where it holds more, whatever a look
/// last found its length to be.
fn read_short(path: &Path, most: u64) -> Option<Vec<u8>> {
    use io::Read as _;
    let mut body = Vec::new();
    let mut file = opened_plainly(path)?.take(most.saturating_add(1));
    file.read_to_end(&mut body).ok()?;
    u64::try_from(body.len())
        .is_ok_and(|len| len <= most)
        .then_some(body)
}

/// The plain file at `path`, opened to read without following a link
/// or waiting: none where it is a link or isn't a file.
fn opened_plainly(path: &Path) -> Option<fs::File> {
    use rustix::fs::{Mode, OFlags};
    let file = fs::File::from(
        rustix::fs::open(
            path,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .ok()?,
    );
    file.metadata().ok()?.is_file().then_some(file)
}

/// The line saying the gate's file `key` of quest `id` from `other`, a
/// worker, isn't taken, for `why`, which may quote them, all escaped as
/// in [`untaken_quest`].
fn gate_refusal(key: &str, id: &str, other: &str, why: &str) -> String {
    let kind = gate::kind(key);
    crate::declared::controls_escaped(&format!(
        "{kind}: refused {key} of {id} from {other}, a worker: {why}"
    ))
}

/// The line saying `other` asked for a file of `quest`, which it wasn't
/// given, escaped as in [`untaken_quest`].
fn unserved_want(other: &str, quest: &str) -> String {
    let quest = crate::declared::controls_escaped(quest);
    format!("{other} asked for a file of {quest}, a quest it wasn't given, so it isn't sent")
}

/// The line saying `other` asked for the gate's `file` of `quest`, which
/// no worker is served, escaped as in [`untaken_quest`].
fn withheld_want(other: &str, file: &str, quest: &str) -> String {
    let (file, quest) = (
        crate::declared::controls_escaped(file),
        crate::declared::controls_escaped(quest),
    );
    format!("gate: {other} asked for {file} of {quest}, which no worker is served (withheld)")
}

/// Drops what was staged of file `key` of quest `id`, as its crossing is
/// asked again from its start, saying so in the log should it fail.
fn drop_staged(pieces: &Pieces, id: &str, key: &str) {
    if let Err(error) = pieces.drop_crossings(id, key) {
        said!(
            "dropping what was staged of {} of {id}: {error}",
            crate::declared::controls_escaped(key),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::outbox::{
        FROM as OUTBOX_FROM, LARGEST as OUTBOX_LARGEST, MOST as OUTBOX_MOST,
    };

    use super::super::aside::fake::Failing;
    use super::super::settle::theirs_beside;
    use super::super::watch::HEARD_WITHIN;
    use rustix::io::Errno;

    // #664's look (F1, F3, F4, F8): each line a worker's words reach is
    // said with them escaped, so a newline in a quest id, a gate's key or
    // a file can't start a line that reads as the node's own.
    #[test]
    fn a_workers_words_in_the_exchanges_refusals_start_no_line_of_their_own() {
        assert_eq!(
            untaken_quest("tern", "a\nkestrel: ok", "a quest it began"),
            "tern, a worker, spoke of a\\nkestrel: ok, a quest it began, so it isn't taken"
        );
        assert_eq!(
            gate_refusal("k\ney", "q\nid", "tern", "bad\u{202e}"),
            "gate: refused k\\ney of q\\nid from tern, a worker: bad\\u{202e}"
        );
        assert_eq!(
            unserved_want("tern", "a\nkestrel: ok"),
            "tern asked for a file of a\\nkestrel: ok, a quest it wasn't given, so it isn't sent"
        );
        assert_eq!(
            withheld_want("tern", "f\nile", "q\nid"),
            "gate: tern asked for f\\nile of q\\nid, which no worker is served (withheld)"
        );
    }

    const QUEST: &str = "QEST-20261013-4UHC5Q";

    struct Machine {
        _dir: tempfile::TempDir,
        places: Places,
        name: &'static str,
    }

    impl Machine {
        fn new(name: &'static str) -> Self {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let places = Places {
                quests: dir.path().join("quests"),
                scratch: dir.path().join("scratch"),
                home: dir.path().join("home"),
                state: dir.path().join("state"),
            };
            Self {
                _dir: dir,
                places,
                name,
            }
        }

        fn write(&self, path: &str, text: &str) {
            let path = self.places.quests.join(QUEST).join(path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::write(path, text).expect("written");
        }

        fn read(&self, path: &str) -> Option<String> {
            fs::read_to_string(self.places.quests.join(QUEST).join(path)).ok()
        }

        /// This machine's end of a talk with `other`, finding nothing at
        /// work in any folder unless a test says, so a test runs alike on
        /// a builder with no `lsof`.
        fn exchange(&self, other: &Machine) -> Exchange {
            let mut exchange = Exchange::new(
                self.places.clone(),
                self.name.to_owned(),
                other.name.to_owned(),
            );
            let free = Arc::new(std::sync::atomic::AtomicBool::new(false));
            exchange.users = Box::new(Working(free));
            exchange
        }
    }

    /// Gives `says` from `one` to `two`, and each answer back, until
    /// neither has more to say.
    fn carry(says: Vec<Say>, one: &mut Exchange, two: &mut Exchange) {
        let mut to_two = says;
        for _ in 0..20 {
            if to_two.is_empty() {
                return;
            }
            let mut to_one = Vec::new();
            for say in to_two.drain(..) {
                to_one.extend(two.hear(say).expect("two hears"));
            }
            for say in to_one {
                to_two.extend(one.hear(say).expect("one hears"));
            }
        }
        panic!("the two ends never stopped talking");
    }

    /// Passes what each end says to the other until neither has more to
    /// say, after each has looked for changes once. Each look walks every
    /// record, as after a watch overflows, so what a test wrote just before
    /// is found whether or not the watcher has told of it yet.
    fn talk(one: &mut Exchange, two: &mut Exchange) {
        one.watch.hear_anything();
        two.watch.hear_anything();
        let mut to_two = one.look().expect("one looks");
        let mut to_one = two.look().expect("two looks");
        for _ in 0..20 {
            if to_one.is_empty() && to_two.is_empty() {
                return;
            }
            let mut next_two = Vec::new();
            for say in to_two.drain(..) {
                next_two.extend(two.hear(say).expect("two hears"));
            }
            let mut next_one = Vec::new();
            for say in to_one.drain(..) {
                next_one.extend(one.hear(say).expect("one hears"));
            }
            to_one = next_two;
            to_two = next_one;
        }
        panic!("the two ends never stopped talking");
    }

    #[test]
    fn a_quest_named_shared_stays_where_it_is_until_the_other_ends_copy_comes() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        kestrel.write("README.md", "# Live here\n");
        kestrel.write("plans/PLAN-20261026-IZH11J.md", "kestrel's plan\n");
        share(&skiff, QUEST);

        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        // The link drops after skiff says what it shares, before it says
        // what it holds of it, so none of skiff's copy ever comes.
        for say in near.look().expect("skiff looks") {
            if matches!(say, Say::Shares { .. }) {
                far.hear(say).expect("kestrel hears");
            }
        }
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Live here\n"),
            "kestrel's own record stays in place while nothing has come to replace it"
        );
        assert_eq!(
            kestrel.read("plans/PLAN-20261026-IZH11J.md").as_deref(),
            Some("kestrel's plan\n"),
            "its other files too"
        );
        assert!(
            !kestrel.places.state.join("before-share").exists(),
            "nothing moved aside"
        );

        // The link comes back and skiff's copy comes, so kestrel's own
        // moves aside whole, none of it said to skiff as the quest's.
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "skiff's README took its place"
        );
        assert_eq!(
            kestrel.read("plans/PLAN-20261026-IZH11J.md"),
            None,
            "kestrel's plan went aside with the rest of its record"
        );
        assert_eq!(
            skiff.read("plans/PLAN-20261026-IZH11J.md"),
            None,
            "and never reached skiff"
        );
        assert_eq!(
            skiff.read("README.md").as_deref(),
            Some("# Shared\n"),
            "skiff's own README stands"
        );
        assert_eq!(
            kept_aside(&kestrel, "README.md"),
            "# Live here\n",
            "kestrel's own README was kept aside"
        );
        assert_eq!(
            kept_aside(&kestrel, "plans/PLAN-20261026-IZH11J.md"),
            "kestrel's plan\n",
            "with its plan"
        );
    }

    /// Skiff shares the quest with its notes, and kestrel hears only that
    /// it does before the link drops, so kestrel's own record waits.
    fn waiting_at_kestrel() -> (Machine, Machine, Exchange) {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        kestrel.write("README.md", "# Live here\n");
        let notes = skiff.places.scratch.join(QUEST).join("notes");
        fs::create_dir_all(&notes).expect("made");
        fs::write(notes.join("plan.md"), "skiff's notes\n").expect("written");
        share(&skiff, QUEST);
        skiff
            .places
            .name_scratch(QUEST, "notes")
            .expect("notes named");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        for say in near.look().expect("skiff looks") {
            if matches!(say, Say::Shares { .. }) {
                far.hear(say).expect("kestrel hears");
            }
        }
        (skiff, kestrel, far)
    }

    #[test]
    fn a_quest_whose_record_waits_says_its_scratch_and_refuses_a_share_from_here() {
        let (_skiff, kestrel, mut far) = waiting_at_kestrel();
        let refused = kestrel
            .places
            .offer(QUEST, &[])
            .expect_err("a quest whose record waits isn't shared from here");
        assert!(
            refused.to_string().contains("shared from skiff")
                && refused.to_string().contains("moves aside"),
            "the refusal says why, naming the machine: {refused}"
        );
        assert!(
            kestrel
                .places
                .shareable(QUEST)
                .is_err_and(|why| why.to_string().contains("shared from skiff")),
            "a carry is refused the same way, before it begins"
        );
        assert!(
            Machine::new("osprey").places.shareable(QUEST).is_ok(),
            "a quest never shared may be carried"
        );
        assert!(
            !kestrel
                .places
                .ledgers()
                .read(QUEST)
                .expect("read")
                .theirs
                .contains_key("skiff"),
            "skiff is named as the copy waited for, not as sharing it, so none of its runs \
             is let into kestrel's trees"
        );

        let note = kestrel.places.scratch.join(QUEST).join("notes/mine.md");
        fs::create_dir_all(note.parent().expect("a file has a folder")).expect("made");
        fs::write(&note, "kestrel's note\n").expect("written");
        far.watch.hear_anything();
        let said: Vec<String> = far
            .look()
            .expect("kestrel looks")
            .into_iter()
            .flat_map(|say| match say {
                Say::Holds { files, .. } => files.into_keys().collect(),
                _ => Vec::new(),
            })
            .collect();
        assert!(
            said.iter().any(|key| key == "scratch/notes/mine.md"),
            "a note written while the record waits is said: {said:?}"
        );
        assert!(
            said.iter().all(|key| !key.starts_with("record/")),
            "and nothing of the waiting record: {said:?}"
        );
    }

    #[test]
    fn a_scratch_file_coming_first_leaves_a_waiting_record_where_it_is() {
        let (_skiff, kestrel, mut far) = waiting_at_kestrel();
        let body = b"skiff's notes\n";
        let theirs = State {
            hash: Some(content(body).hash),
            version: Version::default(),
        };
        far.take_file(QUEST, "scratch/notes/plan.md", &theirs, Some(body), None)
            .expect("the note is taken");
        assert_eq!(
            fs::read_to_string(kestrel.places.scratch.join(QUEST).join("notes/plan.md"))
                .expect("the note came"),
            "skiff's notes\n",
            "skiff's note came"
        );
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Live here\n"),
            "but a scratch file is none of the record, so kestrel's own record stays"
        );
        assert!(
            !kestrel.places.state.join("before-share").exists(),
            "nothing moved aside"
        );
        assert!(waiting(&kestrel), "and the record still waits");
    }

    /// Whether kestrel's ledger says its record of the quest waits.
    fn waiting(kestrel: &Machine) -> bool {
        kestrel
            .places
            .ledgers()
            .read(QUEST)
            .expect("kestrel's ledger")
            .aside
    }

    /// What `machine` kept aside of the quest's record at `path`, in the
    /// one move aside it made.
    fn kept_aside(machine: &Machine, path: &str) -> String {
        let moved = fs::read_dir(machine.places.state.join("before-share"))
            .expect("something moved aside")
            .next()
            .expect("one move")
            .expect("read")
            .path();
        fs::read_to_string(moved.join(QUEST).join("record").join(path)).expect("kept")
    }

    /// Links `top`'s ledger lock at `machine` to nowhere, which keeps the
    /// parent's ledger from being held until the lock it gives is removed.
    fn lock_leading_nowhere(machine: &Machine, top: &str) -> PathBuf {
        let lock = machine
            .places
            .state
            .join("shared")
            .join(format!("{top}.lock"));
        std::os::unix::fs::symlink(machine.places.state.join("nowhere/lock"), &lock)
            .expect("linked");
        lock
    }

    /// Kestrel and skiff, skiff sharing `child` under `top`, with what
    /// skiff says carried to kestrel while kestrel withholds the quests
    /// above: kestrel, skiff, kestrel's end and skiff's.
    fn withheld_under_top(top: &str, child: &str) -> (Machine, Machine, Exchange, Exchange) {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        under_top(&skiff, top, child);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        near.withhold_above(true);
        let said = far.look().expect("skiff looks");
        carry(said, &mut far, &mut near);
        (kestrel, skiff, near, far)
    }

    /// Kestrel's end, withholding the quests above, told skiff holds
    /// `readme` of `top` at `state`.
    fn told_while_withheld(near: &mut Exchange, top: &str, readme: &str, state: State) {
        near.withhold_above(true);
        near.hear(Say::Holds {
            quest: top.to_owned(),
            files: BTreeMap::from([(readme.to_owned(), state)]),
        })
        .expect("kestrel hears");
    }

    /// Kestrel, skiff and tern, kestrel sharing the quest with `plan` in
    /// its record.
    fn a_plan_kestrel_shares(plan: &str) -> (Machine, Machine, Machine) {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        kestrel.write("README.md", "# Shared\n");
        kestrel.write(plan, "plan\n");
        share(&kestrel, QUEST);
        (kestrel, skiff, tern)
    }

    /// The quest's README at `status`, as an end sharing it writes it.
    fn shared_readme(status: &str) -> String {
        format!("---\nid: {QUEST}\nstatus: {status}\n---\n# Shared\n")
    }

    /// `machine` sharing the quest, active, with its map.
    fn shared_with_a_map(machine: &Machine) {
        machine.write("README.md", &shared_readme("active"));
        machine.write("attachments/map.md", "the map\n");
        share(machine, QUEST);
    }

    /// `machine` sharing the quest again, active, with a plan in its
    /// notes, which it names.
    fn reshared_with_a_plan(machine: &Machine) {
        machine.write("README.md", &shared_readme("active"));
        put(
            &machine.places.scratch,
            &format!("{QUEST}/notes/plan.md"),
            "the plan\n",
        );
        share(machine, QUEST);
        machine.places.name_scratch(QUEST, "notes").expect("named");
    }

    #[test]
    fn a_deletion_coming_first_leaves_a_waiting_record_where_it_is() {
        let (_skiff, kestrel, mut far) = waiting_at_kestrel();
        assert!(waiting(&kestrel), "kestrel's record waits");
        far.take_file(
            QUEST,
            "record/plans/PLAN-20261026-IZH11J.md",
            &State::default(),
            None,
            None,
        )
        .expect("the deletion is taken");
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Live here\n"),
            "a deletion writes nothing, so kestrel's own record stays"
        );
        assert!(
            !kestrel.places.state.join("before-share").exists(),
            "nothing moved aside"
        );
        assert!(waiting(&kestrel), "and it still waits");

        let body = b"# Shared\n";
        let theirs = State {
            hash: Some(content(body).hash),
            version: Version::default(),
        };
        far.take_file(QUEST, "record/README.md", &theirs, Some(body), None)
            .expect("the README is taken");
        assert!(
            kestrel.places.state.join("before-share").exists(),
            "the first of the record's files that comes moves it aside"
        );
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "and skiff's README stands in its place"
        );
        assert_eq!(
            kept_aside(&kestrel, "README.md"),
            "# Live here\n",
            "with kestrel's own kept aside"
        );
        assert!(!waiting(&kestrel), "and the wait is over");
        assert_eq!(
            kestrel
                .places
                .ledgers()
                .read(QUEST)
                .expect("read")
                .waits_for,
            None,
            "for no one"
        );
    }

    #[test]
    fn a_shared_quest_reaches_the_other_end_whose_own_copy_moves_aside() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        skiff.write("plans/PLAN-20261026-IZH11J.md", "plan\n");
        kestrel.write("README.md", "# Stale\n");
        share(&skiff, QUEST);

        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);

        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "the README crossed"
        );
        assert_eq!(
            kestrel.read("plans/PLAN-20261026-IZH11J.md").as_deref(),
            Some("plan\n"),
            "the plan crossed"
        );
        assert_eq!(
            kept_aside(&kestrel, "README.md"),
            "# Stale\n",
            "the far end's own copy was kept aside"
        );

        kestrel.write("README.md", "# Changed there\n");
        talk(&mut near, &mut far);
        assert_eq!(
            skiff.read("README.md").as_deref(),
            Some("# Changed there\n"),
            "a change comes back"
        );
    }

    /// Skiff sharing QUEST with its notes and `other` with its bench, each
    /// scratch folder named.
    fn skiff_sharing_two(other: &str) -> Machine {
        let skiff = Machine::new("skiff");
        skiff.write("README.md", "# Shared\n");
        let notes = skiff.places.scratch.join(QUEST).join("notes");
        fs::create_dir_all(&notes).expect("made");
        fs::write(notes.join("plan.md"), "notes\n").expect("written");
        share(&skiff, QUEST);
        skiff
            .places
            .name_scratch(QUEST, "notes")
            .expect("notes named");
        let readme = skiff.places.quests.join(other).join("README.md");
        fs::create_dir_all(readme.parent().expect("a file has a folder")).expect("made");
        fs::write(&readme, "# Other\n").expect("written");
        let bench = skiff.places.scratch.join(other).join("bench");
        fs::create_dir_all(&bench).expect("made");
        fs::write(bench.join("run.md"), "a run\n").expect("written");
        share(&skiff, other);
        skiff
            .places
            .name_scratch(other, "bench")
            .expect("bench named");
        skiff
    }

    #[test]
    fn a_quest_whose_own_copy_cant_move_aside_is_refused_and_the_rest_cross() {
        use std::os::unix::fs::PermissionsExt;

        // Sorted after QUEST, so its scratch is taken up after QUEST's
        // fails, as a fault that stopped the rest would show.
        let other = "QEST-20261026-IZH11J";
        let skiff = skiff_sharing_two(other);
        let kestrel = Machine::new("kestrel");
        // Kestrel's own notes can't leave a scratch it may not write, as
        // one on another filesystem can't.
        let scratch = kestrel.places.scratch.join(QUEST);
        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(scratch.join("notes/old.md"), "kestrel's own\n").expect("written");
        fs::set_permissions(&scratch, fs::Permissions::from_mode(0o555)).expect("locked");
        if fs::create_dir(scratch.join(".probe")).is_ok() {
            fs::set_permissions(&scratch, fs::Permissions::from_mode(0o755)).expect("unlocked");
            eprintln!("skipped: a folder locked 0o555 is writable here, as it is to root");
            return;
        }
        let counted = |id: &str, folder: &str| match kestrel.places.ledgers().read(id) {
            Ok(ledger) => ledger.scratch.contains(folder),
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => panic!("{id}'s ledger can't be read: {error}"),
        };

        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        // Tried again while what refused it stands, it waits twice as long.
        far.take_up_again = Some(Instant::now());
        talk(&mut near, &mut far);
        assert_eq!(
            far.take_up_wait,
            TAKE_UP_AGAIN * 2,
            "refused again, it waits twice as long"
        );
        fs::set_permissions(&scratch, fs::Permissions::from_mode(0o755)).expect("unlocked");

        assert_eq!(
            there(&kestrel, other, "README.md").as_deref(),
            Some("# Other\n"),
            "the other quest crossed"
        );
        assert!(
            counted(other, "bench"),
            "its scratch too, taken up after the refused quest's"
        );
        assert_eq!(
            fs::read_to_string(scratch.join("notes/old.md"))
                .as_deref()
                .ok(),
            Some("kestrel's own\n"),
            "the refused quest's own notes stay where they were"
        );
        assert!(!counted(QUEST, "notes"), "and aren't counted shared");

        talk(&mut near, &mut far);
        assert!(
            !counted(QUEST, "notes"),
            "the refused quest isn't tried again within the minute"
        );
        let due = far.take_up_again.expect("the refusal has it tried again");
        assert!(
            due > Instant::now() + TAKE_UP_AGAIN / 2,
            "about a minute on"
        );

        far.take_up_again = Some(Instant::now());
        // The first look to take it up again fails past it, its ledgers
        // unlisted, and loses nothing asked of it: skiff's Holds, heard
        // while it was refused, isn't said again.
        let shared = kestrel.places.state.join("shared");
        let mode = fs::metadata(&shared).expect("shared").permissions();
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o300)).expect("unlisted");
        far.watch.hear_anything();
        let failed = far.look();
        fs::set_permissions(&shared, mode).expect("listed");
        assert!(failed.is_err(), "the look fails past the quest taken up");
        talk(&mut near, &mut far);
        assert!(
            counted(QUEST, "notes"),
            "a minute on, once what refused it has passed, it is taken up"
        );
        assert!(
            !scratch.join("notes/old.md").exists(),
            "with kestrel's own notes moved aside"
        );
        assert_eq!(
            fs::read_to_string(scratch.join("notes/plan.md"))
                .ok()
                .as_deref(),
            Some("notes\n"),
            "and skiff's notes, said while it was refused, cross"
        );
        let aside = fs::read_dir(kestrel.places.state.join("before-share"))
            .expect("something moved aside")
            .map(|entry| entry.expect("an entry").path())
            .find_map(|at| fs::read_to_string(at.join(QUEST).join("scratch/notes/old.md")).ok());
        assert_eq!(
            aside.as_deref(),
            Some("kestrel's own\n"),
            "where all they held is kept"
        );
        assert!(
            far.take_up_again.is_none(),
            "and nothing is left to try again"
        );
    }

    /// A plan in QUEST's record, as its key and its path in the record.
    const PLAN: (&str, &str) = (
        "record/plans/PLAN-20261026-IZH11J.md",
        "plans/PLAN-20261026-IZH11J.md",
    );

    /// Skiff sharing QUEST with a plan in its record and its notes named,
    /// and kestrel holding notes of its own for it, with each end of their
    /// talk, kestrel's moving its own copies aside through a mover failing
    /// each move into kestrel's own folder with `errno`.
    fn kestrel_moving(errno: Errno) -> (Machine, Machine, Exchange, Exchange, Failing) {
        let skiff = Machine::new("skiff");
        skiff.write("README.md", "# Shared\n");
        skiff.write(PLAN.1, "plan\n");
        put(
            &skiff.places.scratch,
            &format!("{QUEST}/notes/plan.md"),
            "notes\n",
        );
        share(&skiff, QUEST);
        skiff
            .places
            .name_scratch(QUEST, "notes")
            .expect("notes named");
        let kestrel = Machine::new("kestrel");
        put(
            &kestrel.places.scratch,
            &format!("{QUEST}/notes/old.md"),
            "kestrel's own\n",
        );
        let near = skiff.exchange(&kestrel);
        let mut far = kestrel.exchange(&skiff);
        let own = kestrel.places.state.parent().expect("in a folder");
        let mover = Failing::moving(own, &kestrel.places.state, errno);
        far.mover = Box::new(mover.clone());
        (skiff, kestrel, near, far, mover)
    }

    #[test]
    fn a_retaken_quest_whose_kept_holds_fails_again_is_refused_again_keeping_it() {
        // Proves a quest taken up again whose kept Holds can't be heard is
        // refused again, keeps what skiff holds of it for the next try and
        // waits twice as long, rather than losing that Holds for good.
        let (_skiff, kestrel, mut near, mut far, mover) = kestrel_moving(Errno::ACCESS);
        talk(&mut near, &mut far);
        assert!(
            far.refused.contains(QUEST),
            "refused, kestrel's notes unable to move aside"
        );
        let plan = kestrel.places.record(QUEST).join(PLAN.1);
        assert_eq!(
            fs::read_to_string(&plan).ok().as_deref(),
            Some("plan\n"),
            "its record crossed meanwhile"
        );

        // A folder in the plan's place can't be read as a file, so hearing
        // the kept Holds again fails though the notes now move aside.
        fs::remove_file(&plan).expect("removed");
        fs::create_dir(&plan).expect("made");
        mover.pass();
        far.take_up_again = Some(Instant::now());
        far.take_up_refused_when_due();

        assert!(far.refused.contains(QUEST), "it is refused again");
        assert!(
            far.refused_holds
                .get(QUEST)
                .is_some_and(|files| files.contains_key(PLAN.0)),
            "keeping what skiff holds of it"
        );
        assert_eq!(
            far.take_up_wait,
            TAKE_UP_AGAIN * 2,
            "and waiting twice as long"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_parent_refused_as_the_hold_lifts_keeps_what_was_held_back_for_its_retry() {
        // Proves that a parent refused as the hold on the quests above
        // lifts keeps what skiff said it holds of it while withheld, so its
        // retry still takes its README up, though skiff says nothing new.
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        let (kestrel, _skiff, mut near, mut far) = withheld_under_top(top, child);
        assert!(
            near.held_back.contains_key(top),
            "what skiff holds of the parent is kept back"
        );
        let lock = lock_leading_nowhere(&kestrel, top);

        near.withhold_above(false);
        near.look().expect("kestrel looks");
        assert!(
            near.refused.contains(top),
            "the parent is refused as the hold lifts"
        );
        assert!(
            near.refused_holds
                .get(top)
                .is_some_and(|files| files.contains_key(README)),
            "keeping what skiff held of it"
        );

        fs::remove_file(&lock).expect("unlinked");
        near.take_up_again = Some(Instant::now());
        talk(&mut near, &mut far);
        assert_eq!(
            fs::read_to_string(kestrel.places.record(top).join("README.md"))
                .ok()
                .as_deref(),
            Some(TOP_README),
            "so its retry takes its README up"
        );
    }

    #[test]
    fn a_refused_quests_wait_doubles_to_half_an_hour_and_starts_over_at_a_shares() {
        // Proves the wait before a refused quest is taken up again doubles
        // at each refusal, to half an hour at most, and starts over at a
        // minute once the other end says again what it shares.
        let (_skiff, _kestrel, mut near, mut far, _mover) = kestrel_moving(Errno::ACCESS);
        talk(&mut near, &mut far);
        assert_eq!(
            far.take_up_wait, TAKE_UP_AGAIN,
            "refused, it waits a minute"
        );

        let mut waits = Vec::new();
        for _ in 0..6 {
            far.take_up_again = Some(Instant::now());
            far.take_up_refused_when_due();
            waits.push(far.take_up_wait.as_secs() / 60);
        }
        assert_eq!(
            waits,
            [2, 4, 8, 16, 30, 30],
            "each refusal doubles the wait, to half an hour"
        );

        // Skiff says what it shares again, as it does when it changes.
        near.told.clear();
        talk(&mut near, &mut far);
        assert!(
            far.refused.contains(QUEST),
            "the Shares heard refuses it again"
        );
        assert_eq!(far.take_up_wait, TAKE_UP_AGAIN, "and starts the wait over");
        let due = far.take_up_again.expect("it is tried again");
        assert!(due <= Instant::now() + TAKE_UP_AGAIN, "within the minute");
    }

    #[test]
    fn a_brought_back_quests_scratch_refused_is_taken_up_on_its_retry() {
        // Proves a quest ended here and brought back by the other end's
        // Holds, whose scratch is refused as it comes, has that scratch
        // taken up when it is tried again, though that Holds isn't said
        // again.
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let readme = shared_readme;
        skiff.write("README.md", &readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        let mover = Failing::moving(&skiff.places.scratch, &skiff.places.state, Errno::ACCESS);
        near.mover = Box::new(mover.clone());
        talk(&mut near, &mut far);
        skiff.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "skiff no longer shares the ended quest"
        );

        put(
            &skiff.places.scratch,
            &format!("{QUEST}/notes/old.md"),
            "skiff's own\n",
        );
        reshared_with_a_plan(&kestrel);
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        let plan = skiff.places.scratch.join(QUEST).join("notes/plan.md");
        assert!(
            skiff.places.ledgers().shares(QUEST),
            "kestrel's Holds brings the quest back"
        );
        assert!(
            near.refused.contains(QUEST),
            "but its scratch is refused, skiff's own notes unable to move aside"
        );
        assert!(!plan.exists(), "so kestrel's notes haven't crossed");

        mover.pass();
        near.take_up_again = Some(Instant::now());
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            fs::read_to_string(&plan).ok().as_deref(),
            Some("the plan\n"),
            "its retry takes the scratch up"
        );
        assert!(near.refused.is_empty(), "with nothing left refused");
    }

    #[test]
    fn a_copy_that_cant_cross_filesystems_moves_aside_beside_itself_as_its_quest_comes() {
        // Proves, through the exchange, that where mycelium's own folder is
        // on another filesystem, kestrel's own record and notes move aside
        // beside themselves and skiff's take their place, rather than the
        // quest being refused.
        let (_skiff, kestrel, mut near, mut far, _mover) = kestrel_moving(Errno::XDEV);
        kestrel.write("README.md", "# Kestrel's own\n");
        talk(&mut near, &mut far);

        assert!(far.refused.is_empty(), "nothing is refused");
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "skiff's record takes the place of kestrel's"
        );
        let beside_in = |folder: &Path, name: &str| {
            fs::read_dir(folder)
                .expect("read")
                .map(|entry| entry.expect("an entry").path())
                .find(|path| {
                    let file = path.file_name().expect("named").to_string_lossy();
                    super::super::ended::is_beside(&file) && file.starts_with(&format!(".{name}"))
                })
        };
        let record = beside_in(&kestrel.places.quests, QUEST).expect("the record moved beside");
        assert_eq!(
            fs::read_to_string(record.join("README.md")).ok().as_deref(),
            Some("# Kestrel's own\n"),
            "kestrel's own record is kept beside it"
        );
        let scratch = kestrel.places.scratch.join(QUEST);
        assert_eq!(
            fs::read_to_string(scratch.join("notes/plan.md"))
                .ok()
                .as_deref(),
            Some("notes\n"),
            "skiff's notes take the place of kestrel's"
        );
        let notes = beside_in(&scratch, "notes").expect("the notes moved beside");
        assert_eq!(
            fs::read_to_string(notes.join("old.md")).ok().as_deref(),
            Some("kestrel's own\n"),
            "kestrel's own notes are kept beside them"
        );
        let root = kestrel.places.state.join("before-share");
        let left = match fs::read_dir(&root) {
            Ok(entries) => entries.count(),
            Err(_) => 0,
        };
        assert_eq!(left, 0, "with nothing left in mycelium's own folder");
    }

    #[test]
    fn a_record_that_cant_move_aside_refuses_its_quest_alone() {
        // Proves a quest whose own record can't move aside as the other
        // end's first file comes is refused, rather than failing what was
        // heard, while the other quest crosses, and is taken up once what
        // refused it passes.
        let other = "QEST-20261026-IZH11J";
        let skiff = skiff_sharing_two(other);
        let kestrel = Machine::new("kestrel");
        kestrel.write("README.md", "# Kestrel's own\n");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        let own = kestrel.places.state.parent().expect("in a folder");
        let mover = Failing::moving(own, &kestrel.places.state, Errno::ACCESS);
        far.mover = Box::new(mover.clone());

        talk(&mut near, &mut far);
        assert_eq!(
            there(&kestrel, other, "README.md").as_deref(),
            Some("# Other\n"),
            "the other quest crossed"
        );
        assert!(far.refused.contains(QUEST), "the quest is refused");
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Kestrel's own\n"),
            "with kestrel's own record where it was"
        );

        mover.pass();
        far.take_up_again = Some(Instant::now());
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "tried again, skiff's record takes its place"
        );
        assert!(far.refused.is_empty(), "with nothing left refused");
    }

    #[test]
    fn a_holds_that_cant_be_heard_refuses_its_quest_alone() {
        // Proves a Holds of a quest taken up that can't be heard refuses
        // that quest and keeps what it holds for the retry, rather than
        // failing what was heard, while the other quest crosses.
        let other = "QEST-20261026-IZH11J";
        let skiff = skiff_sharing_two(other);
        let kestrel = Machine::new("kestrel");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        let (shares, holds): (Vec<Say>, Vec<Say>) = near
            .look()
            .expect("skiff looks")
            .into_iter()
            .partition(|say| matches!(say, Say::Shares { .. }));
        carry(shares, &mut near, &mut far);
        assert!(far.refused.is_empty(), "both quests are taken up");
        // A folder where skiff's notes go can't be read as a file, so
        // hearing QUEST's Holds fails.
        let plan = kestrel.places.scratch.join(QUEST).join("notes/plan.md");
        fs::create_dir_all(&plan).expect("made");

        carry(holds, &mut near, &mut far);
        assert_eq!(
            there(&kestrel, other, "README.md").as_deref(),
            Some("# Other\n"),
            "the other quest crossed"
        );
        assert!(far.refused.contains(QUEST), "the quest is refused");
        assert!(
            far.refused_holds
                .get(QUEST)
                .is_some_and(|files| files.contains_key("scratch/notes/plan.md")),
            "keeping what skiff holds of it"
        );

        fs::remove_dir(&plan).expect("removed");
        far.take_up_again = Some(Instant::now());
        talk(&mut near, &mut far);
        assert_eq!(
            fs::read_to_string(&plan).ok().as_deref(),
            Some("notes\n"),
            "tried again, it takes what skiff said it holds"
        );
    }

    #[test]
    fn a_record_file_kept_for_its_retry_is_still_waited_on() {
        // Proves a record file kept for its quest's retry, its own record
        // unable to move aside, counts as one this end still waits on, so
        // a machine that handed over isn't let go before it comes, and
        // that none is waited on once it is taken.
        let skiff = Machine::new("skiff");
        skiff.write("README.md", "# Shared\n");
        share(&skiff, QUEST);
        let kestrel = Machine::new("kestrel");
        kestrel.write("README.md", "# Kestrel's own\n");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        let own = kestrel.places.state.parent().expect("in a folder");
        let mover = Failing::moving(own, &kestrel.places.state, Errno::ACCESS);
        far.mover = Box::new(mover.clone());

        talk(&mut near, &mut far);
        assert!(far.refused.contains(QUEST), "the quest is refused");
        assert_eq!(far.waiting(), 1, "its README is still waited on");

        mover.pass();
        far.take_up_again = Some(Instant::now());
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "tried again, skiff's README is taken"
        );
        assert_eq!(far.waiting(), 0, "and nothing is waited on");
    }

    #[test]
    fn a_refused_quest_is_waited_on_only_for_what_this_end_lacks_of_it() {
        // Proves a quest refused, its record crossed and its notes unable
        // to move aside, is waited on only for the notes, each counted
        // once: what crossed holds no leaving machine back, so a quest
        // refused for good can't keep a handover open until leave time.
        let (_skiff, kestrel, mut near, mut far, _mover) = kestrel_moving(Errno::ACCESS);
        talk(&mut near, &mut far);
        assert!(far.refused.contains(QUEST), "the quest is refused");
        assert!(
            far.refused_holds
                .get(QUEST)
                .is_some_and(|files| files.contains_key(PLAN.0)),
            "keeping its record's files too for the retry"
        );
        let notes = "scratch/notes/plan.md";
        assert_eq!(
            far.waited_on(),
            BTreeSet::from([(QUEST, notes)]),
            "only skiff's notes are waited on"
        );
        assert_eq!(
            far.waiting_on(),
            (
                1,
                vec![format!(
                    "{QUEST} (1, refused here and waiting on its retry)"
                )]
            ),
            "and a handover held back says why"
        );

        // Asked for in its turn too, the notes still count once.
        far.to_want
            .entry(QUEST.to_owned())
            .or_default()
            .insert(notes.to_owned());
        assert_eq!(far.waiting(), 1, "each file counts once");

        // A ledger that can't be read holds every file kept of its quest.
        let ledger = kestrel
            .places
            .state
            .join("shared")
            .join(format!("{QUEST}.json"));
        fs::write(&ledger, "not a ledger").expect("written");
        let kept = far.refused_holds[QUEST].keys().cloned().collect::<Vec<_>>();
        let waited = far.waited_on();
        assert!(
            kept.len() > 1
                && kept
                    .iter()
                    .all(|file| waited.contains(&(QUEST, file.as_str()))),
            "an unreadable ledger waits on every kept file: {waited:?}"
        );
    }

    #[test]
    fn a_deletion_kept_back_while_withheld_is_waited_on_until_applied() {
        // Proves a deletion a Holds kept back names, which needs nothing
        // sent but is still to be done here, holds a handover until the
        // hold lifts and it is applied, rather than being dropped with a
        // machine let go first.
        let top = "QEST-20261007-WCJQSG";
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (mut near, readme, changed, _) = told_of_a_changed_parent(&kestrel, &skiff, top);
        let gone = State {
            hash: None,
            version: changed.version,
        };
        told_while_withheld(&mut near, top, readme, gone);
        assert!(
            near.held_back.contains_key(top),
            "skiff's Holds is kept back"
        );
        assert_eq!(near.waiting(), 1, "the deletion it names is waited on");

        near.withhold_above(false);
        near.look().expect("kestrel looks");
        assert_eq!(near.waiting(), 0, "and none once it is applied");
    }

    #[test]
    fn a_holds_kept_back_while_withheld_is_waited_on_until_taken() {
        // Proves what a Holds kept back while the quests above are
        // withheld names, and this end lacks, is waited on, so a machine
        // handing over then isn't let go before it is asked for, and that
        // it counts once as it is asked and none once taken.
        let top = "QEST-20261007-WCJQSG";
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (mut near, readme, changed, body) = told_of_a_changed_parent(&kestrel, &skiff, top);
        told_while_withheld(&mut near, top, readme, changed.clone());
        assert!(
            near.held_back.contains_key(top),
            "skiff's Holds is kept back"
        );
        assert_eq!(near.waiting(), 1, "the README it names is waited on");

        near.withhold_above(false);
        near.look().expect("kestrel looks");
        assert_eq!(near.waiting(), 1, "asked for as the hold lifts, once");
        near.hear(Say::File {
            quest: top.to_owned(),
            file: readme.to_owned(),
            state: changed,
            body: Some(STANDARD.encode(body)),
            mode: None,
        })
        .expect("kestrel hears");
        assert_eq!(near.waiting(), 0, "and none once it is taken");
    }

    #[test]
    fn a_holds_kept_back_of_what_this_end_holds_is_not_waited_on() {
        // Proves a Holds kept back naming only what this end holds already
        // waits on nothing, so it never holds a handover open.
        let top = "QEST-20261007-WCJQSG";
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (mut near, readme, _, _) = told_of_a_changed_parent(&kestrel, &skiff, top);
        let ours = kestrel.places.ledgers().look(top).expect("read").files[readme].state();
        told_while_withheld(&mut near, top, readme, ours);
        assert!(
            near.held_back.contains_key(top),
            "skiff's Holds is kept back"
        );
        assert_eq!(near.waiting(), 0, "but nothing of it is waited on");
    }

    #[cfg(unix)]
    #[test]
    fn a_held_back_holds_failing_as_the_hold_lifts_is_kept_for_its_retry() {
        // Proves that a Holds kept back while the quests above were
        // withheld, which fails to be heard as the hold lifts, refuses its
        // quest and is kept for the retry, rather than logged and lost.
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&skiff, top, child);
        // Ended here, so taking up what skiff shares passes over it and
        // only its held-back Holds brings it back.
        put(
            &kestrel.places.quests,
            &format!("{top}/README.md"),
            "---\nstatus: concluded\n---\n# Top\n",
        );
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        near.withhold_above(true);
        let said = far.look().expect("skiff looks");
        carry(said, &mut far, &mut near);
        assert!(
            near.held_back.contains_key(top),
            "skiff's Holds is kept back"
        );
        let lock = lock_leading_nowhere(&kestrel, top);

        near.withhold_above(false);
        near.look().expect("kestrel looks");
        assert!(near.refused.contains(top), "the parent is refused");
        assert!(
            near.refused_holds
                .get(top)
                .is_some_and(|files| files.contains_key(README)),
            "keeping the Holds kept back"
        );

        fs::remove_file(&lock).expect("unlinked");
        near.take_up_again = Some(Instant::now());
        talk(&mut near, &mut far);
        assert_eq!(
            fs::read_to_string(kestrel.places.record(top).join("README.md"))
                .ok()
                .as_deref(),
            Some(TOP_README),
            "tried again, its README is taken"
        );
    }

    #[test]
    fn a_refused_quest_is_tried_once_a_look_as_a_hold_lifts() {
        // Proves a look that both tries the refused quests again, their
        // wait over, and takes up what a lifted hold kept back tries each
        // refused quest once, not once for each.
        let (_skiff, _kestrel, mut near, mut far, mover) = kestrel_moving(Errno::ACCESS);
        talk(&mut near, &mut far);
        assert!(far.refused.contains(QUEST), "refused");
        far.withhold_above(true);
        far.withhold_above(false);
        far.take_up_again = Some(Instant::now());
        let before = mover.tried();

        far.watch.hear_anything();
        far.look().expect("kestrel looks");

        assert_eq!(mover.tried() - before, 1, "its notes are tried once");
    }

    #[test]
    fn each_end_keeps_what_the_other_holds_once_it_says_or_takes() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let plan = "plans/PLAN-20261115-AAAAAA.md";
        kestrel.write("README.md", "# Shared\n");
        kestrel.write(plan, "plan\n");
        share(&kestrel, QUEST);
        let ledger = |machine: &Machine| machine.places.ledgers().hold(QUEST).expect("held").ledger;
        let own = |ledger: &Ledger, key: &str| ledger.files[key].state();

        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        let kept = ledger(&kestrel);
        assert_eq!(
            kept.theirs.get("skiff"),
            Some(&BTreeMap::from([
                (
                    "record/README.md".to_owned(),
                    own(&kept, "record/README.md")
                ),
                (
                    format!("record/{plan}"),
                    own(&kept, &format!("record/{plan}"))
                ),
            ])),
            "what skiff took, it said it holds"
        );

        skiff.write("README.md", "# Changed there\n");
        talk(&mut near, &mut far);
        let kept = ledger(&kestrel);
        assert_eq!(
            kept.theirs["skiff"]["record/README.md"],
            own(&kept, "record/README.md"),
            "what skiff wrote and kestrel took, skiff holds"
        );
        let there = ledger(&skiff);
        assert_eq!(
            there.theirs["kestrel"]["record/README.md"],
            own(&there, "record/README.md"),
            "and skiff knows kestrel took it"
        );

        fs::remove_file(kestrel.places.quests.join(QUEST).join(plan)).expect("removed");
        talk(&mut near, &mut far);
        assert!(
            !ledger(&kestrel).theirs["skiff"].contains_key(&format!("record/{plan}")),
            "a file deleted drops out of what the other end holds"
        );
    }

    #[test]
    fn a_change_one_link_looked_at_first_reaches_every_link() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        kestrel.write("README.md", "# Shared\n");
        share(&kestrel, QUEST);
        let mut to_skiff = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        let mut to_tern = (kestrel.exchange(&tern), tern.exchange(&kestrel));
        talk(&mut to_skiff.0, &mut to_skiff.1);
        talk(&mut to_tern.0, &mut to_tern.1);
        assert_eq!(tern.read("README.md").as_deref(), Some("# Shared\n"));

        kestrel.write("README.md", "# Changed\n");
        talk(&mut to_skiff.0, &mut to_skiff.1);
        assert_eq!(skiff.read("README.md").as_deref(), Some("# Changed\n"));
        talk(&mut to_tern.0, &mut to_tern.1);
        assert_eq!(
            tern.read("README.md").as_deref(),
            Some("# Changed\n"),
            "the link that looked second says the change the first entered as seen"
        );
        let says = to_skiff.0.look().expect("looks");
        assert!(
            says.iter().all(|say| !matches!(say, Say::Holds { .. })),
            "and the first, whose far end holds it, says it no more: {says:?}"
        );
    }

    #[test]
    fn a_machine_away_when_a_file_was_deleted_is_still_told_of_it() {
        let plan = "plans/PLAN-20261115-AAAAAA.md";
        let (kestrel, skiff, tern) = a_plan_kestrel_shares(plan);
        let key = format!("record/{plan}");
        let ledger = |machine: &Machine| machine.places.ledgers().hold(QUEST).expect("held").ledger;

        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        {
            let (mut near, mut far) = (kestrel.exchange(&tern), tern.exchange(&kestrel));
            talk(&mut near, &mut far);
        }
        assert_eq!(
            tern.read(plan).as_deref(),
            Some("plan\n"),
            "tern took the plan, then went away"
        );

        fs::remove_file(kestrel.places.quests.join(QUEST).join(plan)).expect("removed");
        talk(&mut near, &mut far);
        assert_eq!(skiff.read(plan), None, "the deletion reached skiff");
        assert!(
            ledger(&kestrel)
                .files
                .get(&key)
                .is_some_and(|entry| entry.hash.is_none()),
            "kestrel keeps the deletion while tern, which held the plan, hasn't said it \
             holds it deleted"
        );
        assert!(
            !ledger(&skiff).files.contains_key(&key),
            "skiff, sharing with kestrel alone, forgets it"
        );

        let (mut near, mut far) = (kestrel.exchange(&tern), tern.exchange(&kestrel));
        talk(&mut near, &mut far);
        assert_eq!(tern.read(plan), None, "tern, back, is told of the deletion");
        assert_eq!(
            kestrel.read(plan),
            None,
            "and its old copy never comes back"
        );
        assert!(
            !ledger(&kestrel).files.contains_key(&key),
            "once every machine holds it deleted, kestrel forgets it"
        );
        assert!(!ledger(&tern).files.contains_key(&key), "and so does tern");
    }

    /// Tern holds the plan through skiff, a machine kestrel never waited
    /// on, so kestrel forgets the plan's deletion before tern hears of
    /// it. Tern's stale copy, offered when it links to kestrel, once came
    /// back as new.
    #[test]
    fn every_machine_of_a_full_mesh_forgets_a_deletion_and_none_takes_it_back() {
        let plan = "plans/PLAN-20261115-AAAAAA.md";
        let (kestrel, skiff, tern) = a_plan_kestrel_shares(plan);
        let key = format!("record/{plan}");
        let ledger = |machine: &Machine| machine.places.ledgers().hold(QUEST).expect("held").ledger;

        let mut kestrel_skiff = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        let mut skiff_tern = (skiff.exchange(&tern), tern.exchange(&skiff));
        talk(&mut kestrel_skiff.0, &mut kestrel_skiff.1);
        talk(&mut skiff_tern.0, &mut skiff_tern.1);
        assert_eq!(
            tern.read(plan).as_deref(),
            Some("plan\n"),
            "tern took the plan through skiff"
        );

        fs::remove_file(kestrel.places.quests.join(QUEST).join(plan)).expect("removed");
        talk(&mut kestrel_skiff.0, &mut kestrel_skiff.1);
        assert!(
            !ledger(&kestrel).files.contains_key(&key),
            "kestrel, sharing with skiff alone, forgets the deletion"
        );

        let mut kestrel_tern = (kestrel.exchange(&tern), tern.exchange(&kestrel));
        talk(&mut kestrel_tern.0, &mut kestrel_tern.1);
        assert_eq!(kestrel.read(plan), None, "tern's stale copy isn't taken");
        assert_eq!(tern.read(plan), None, "and tern is told of the deletion");

        for _ in 0..3 {
            talk(&mut kestrel_skiff.0, &mut kestrel_skiff.1);
            talk(&mut skiff_tern.0, &mut skiff_tern.1);
            talk(&mut kestrel_tern.0, &mut kestrel_tern.1);
        }
        for machine in [&kestrel, &skiff, &tern] {
            assert_eq!(machine.read(plan), None, "{} has no plan", machine.name);
            let held = ledger(machine);
            assert!(
                !held.files.contains_key(&key),
                "{} forgets the deletion",
                machine.name
            );
            assert!(
                held.forgotten.contains_key(&key),
                "keeping its versions, {}",
                machine.name
            );
        }
    }

    /// Writes `text` at `path` within `root`, making the folders it is in.
    fn put(root: &Path, path: &str, text: &str) {
        let at = root.join(path);
        fs::create_dir_all(at.parent().expect("a file has a folder")).expect("made");
        fs::write(at, text).expect("written");
    }

    /// Writes `text` as quest `id`'s README on `machine`.
    fn written(machine: &Machine, id: &str, text: &str) {
        put(&machine.places.quests, &format!("{id}/README.md"), text);
    }

    /// A child quest offered on `machine`, with the top quest above it
    /// there too but not offered, as `(top, child)`.
    fn child_of_top_offered(machine: &Machine) -> (&'static str, &'static str) {
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        written(machine, top, "---\nparent: null\n---\n# Top\n");
        written(
            machine,
            child,
            &format!("---\nparent: {top}\n---\n# Child\n"),
        );
        machine.places.offer(child, &[]).expect("shared");
        (top, child)
    }

    /// Shares quest `id` on `machine` on its own, as a ledger kept for it
    /// says.
    fn share(machine: &Machine, id: &str) {
        machine
            .places
            .ledgers()
            .hold(id)
            .expect("held")
            .keep()
            .expect("shared");
    }

    // Council 000098: a share that lists a folder of the quest's
    // scratch said each link carries it, which is untrue of a link to a
    // worker given the quest only to read, sent none of its scratch.
    #[test]
    fn a_share_that_lists_scratch_says_a_reader_is_sent_none_of_it() {
        let skiff = Machine::new("skiff");
        skiff.write("README.md", "# Shared\n");
        let bench = skiff.places.scratch.join(QUEST).join("bench");
        fs::create_dir_all(bench).expect("made");
        let said = skiff.places.offer(QUEST, &[]).expect("shared");
        assert!(
            said.ends_with("each link carries it from its next look"),
            "with none of its scratch, nothing is said of a reader: {said}"
        );
        let folders = ["bench".to_owned()];
        let said = skiff.places.offer(QUEST, &folders).expect("shared");
        assert!(
            said.contains("with its scratch's bench; each link carries it")
                && said.ends_with(
                    "a worker given it only to read being sent none of its scratch unasked"
                ),
            "listing a folder, it says a reader is sent none: {said}"
        );
    }

    /// Quest `id`'s file at `path` on `machine`, if it is there.
    fn there(machine: &Machine, id: &str, path: &str) -> Option<String> {
        fs::read_to_string(machine.places.quests.join(id).join(path)).ok()
    }

    /// Puts `top`'s whole record on `machine`, and `child`'s README under
    /// it, and shares `child`, which shares `top` only for it.
    fn under_top(machine: &Machine, top: &str, child: &str) {
        let quests = &machine.places.quests;
        put(quests, &format!("{top}/README.md"), TOP_README);
        put(quests, &format!("{top}/JOURNEY.md"), "# Journey\n");
        put(
            quests,
            &format!("{top}/plans/PLAN-20261007-AAAAAA.md"),
            "plan\n",
        );
        put(quests, &format!("{top}/attachments/map.png"), "a picture\n");
        put(
            quests,
            &format!("{child}/README.md"),
            &format!("---\nparent: {top}\n---\n# Child\n"),
        );
        put(quests, &format!("{child}/JOURNEY.md"), "# The child's\n");
        machine.places.offer(child, &[]).expect("shared");
    }

    /// The README [`under_top`] puts in the quest above, which links to
    /// what is beside it.
    const TOP_README: &str =
        "---\nparent: null\n---\n# Top\n\nSee [the map](attachments/map.png).\n";

    /// The files of `top`'s record beside its README that [`under_top`]
    /// puts there.
    const BESIDE_ITS_README: [&str; 3] = [
        "JOURNEY.md",
        "plans/PLAN-20261007-AAAAAA.md",
        "attachments/map.png",
    ];

    #[test]
    fn a_quest_shared_for_those_under_it_carries_its_readme_alone_until_shared_itself() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        assert_eq!(
            there(&skiff, child, "JOURNEY.md").as_deref(),
            Some("# The child's\n"),
            "the quest shared crosses whole"
        );
        assert_eq!(
            there(&skiff, top, "README.md").as_deref(),
            Some(TOP_README),
            "its parent's README crosses"
        );
        for path in BESIDE_ITS_README {
            assert_eq!(
                there(&skiff, top, path),
                None,
                "but not its parent's {path}, though its README links to the map"
            );
        }
        let said: Vec<String> = kestrel
            .places
            .ledgers()
            .hold(top)
            .expect("held")
            .ledger
            .theirs["skiff"]
            .keys()
            .cloned()
            .collect();
        assert_eq!(said, [README], "and skiff holds its README alone");

        kestrel.places.offer(top, &[]).expect("shared on its own");
        talk(&mut near, &mut far);
        for path in BESIDE_ITS_README {
            assert!(
                there(&skiff, top, path).is_some(),
                "shared on its own, the parent's {path} crosses"
            );
        }
    }

    #[test]
    fn a_parent_the_other_end_shares_on_its_own_crosses_whole_on_that_link() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        put(
            &skiff.places.quests,
            &format!("{top}/attachments/notes.md"),
            "skiff's notes\n",
        );
        share(&skiff, top);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        // Kestrel learns at the first that skiff shares it on its own, and
        // says it whole at the next.
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            there(&kestrel, top, "attachments/notes.md").as_deref(),
            Some("skiff's notes\n"),
            "what skiff, sharing it on its own, holds of it crosses"
        );
        for path in BESIDE_ITS_README {
            assert!(
                there(&skiff, top, path).is_some(),
                "and so does kestrel's {path}"
            );
        }
    }

    #[test]
    fn nothing_above_reaches_a_worker_even_one_naming_it_its_own() {
        let kestrel = Machine::new("kestrel");
        let tern = Machine::new("tern");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        let in_top = || -> BTreeSet<std::ffi::OsString> {
            fs::read_dir(kestrel.places.quests.join(top))
                .expect("listed")
                .map(|entry| entry.expect("an entry").file_name())
                .collect()
        };
        let before = in_top();
        let (mut near, mut far) = (kestrel.exchange(&tern), tern.exchange(&kestrel));
        near.withhold_above(true);
        talk(&mut near, &mut far);
        assert!(
            there(&tern, child, "README.md").is_some(),
            "the quest shared reaches the worker"
        );
        assert!(
            !tern.places.quests.join(top).exists() && !tern.places.ledgers().shares(top),
            "but nothing of its parent does"
        );

        put(
            &tern.places.quests,
            &format!("{top}/README.md"),
            "---\nparent: null\n---\n# The worker's\n",
        );
        share(&tern, top);
        talk(&mut near, &mut far);
        assert_eq!(
            there(&tern, top, "README.md").as_deref(),
            Some("---\nparent: null\n---\n# The worker's\n"),
            "a worker naming the parent its own is still sent none of it"
        );
        assert_eq!(
            there(&kestrel, top, "README.md").as_deref(),
            Some(TOP_README),
            "nor writes over it"
        );
        assert_eq!(in_top(), before, "nor writes anything beside it");
        assert!(
            near.hear(Say::Want {
                quest: top.to_owned(),
                file: README.to_owned(),
                at: Some(0),
            })
            .expect("kestrel hears")
            .is_empty(),
            "and asking for its README, it is sent nothing"
        );
    }

    #[test]
    fn sharing_a_quest_says_it_carries_the_readme_alone_of_each_above() {
        let kestrel = Machine::new("kestrel");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        let said = kestrel.places.offer(child, &[]).expect("shared again");
        assert!(
            said.contains(&format!("and the READMEs of {top}")),
            "the person is told the README alone of the quest above crosses: {said}"
        );
    }

    #[test]
    fn nothing_of_a_parent_s_scratch_is_said_or_taken_while_its_readme_alone_crosses() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        put(
            &kestrel.places.scratch,
            &format!("{top}/notes/mine.md"),
            "mine\n",
        );
        {
            let mut held = kestrel.places.ledgers().hold(top).expect("held");
            held.ledger.scratch.insert("lab".to_owned());
            held.keep().expect("kept");
        }
        let mut near = kestrel.exchange(&skiff);
        let said = near.look().expect("kestrel looks");
        let Some(Say::Shares {
            quests, scratch, ..
        }) = said.first()
        else {
            panic!("kestrel says first what it shares: {said:?}");
        };
        assert!(quests.iter().any(|id| id == top), "the parent is named");
        assert!(
            !scratch.contains_key(top),
            "but not its scratch, its README alone crossing"
        );

        let mine = kestrel.places.scratch.join(top).join("notes/mine.md");
        let named = |folder: &str| {
            kestrel
                .places
                .ledgers()
                .hold(top)
                .expect("held")
                .ledger
                .scratch
                .contains(folder)
        };
        let shares = |above: &[&str], clones: bool| Say::Shares {
            quests: vec![top.to_owned(), child.to_owned()],
            scratch: BTreeMap::from([(top.to_owned(), BTreeSet::from(["notes".to_owned()]))]),
            clones: if clones {
                BTreeMap::from([(
                    top.to_owned(),
                    BTreeMap::from([(
                        "lab/repo".to_owned(),
                        Clone {
                            remote: "https://nowhere.invalid/repo.git".to_owned(),
                            branch: None,
                        },
                    )]),
                )])
            } else {
                BTreeMap::new()
            },
            ended: BTreeSet::new(),
            above: above.iter().map(|id| (*id).to_owned()).collect(),
        };
        // Skiff shares the parent only for those under it, or on its own
        // while withheld: neither moves kestrel's scratch or starts a clone.
        for (withheld, above) in [(false, vec![top]), (true, vec![])] {
            near.withhold_above(withheld);
            near.hear(shares(&above, true)).expect("kestrel hears");
            assert_eq!(
                fs::read_to_string(&mine).ok().as_deref(),
                Some("mine\n"),
                "what skiff says of the parent's scratch, withheld {withheld}, moves none \
                 of kestrel's aside"
            );
            assert!(!named("notes"), "nor names a folder of it shared");
            assert!(near.cloning.making().is_empty(), "nor starts a clone");
        }

        // Once the hold lifts, what skiff said while withheld is taken up.
        near.hear(shares(&[], false)).expect("kestrel hears");
        near.withhold_above(false);
        near.look().expect("kestrel looks");
        assert!(
            named("notes"),
            "skiff sharing the parent on its own, its scratch is taken once the hold lifts, \
             though skiff says nothing new"
        );
        assert!(!mine.exists(), "kestrel's own copy moved aside first");
    }

    #[test]
    fn what_a_withheld_end_said_of_a_parent_is_taken_up_once_the_hold_lifts() {
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        let (kestrel, _skiff, mut near, mut far) = withheld_under_top(top, child);
        assert!(
            !kestrel.places.ledgers().shares(top),
            "withheld, the parent isn't taken up"
        );

        near.withhold_above(false);
        talk(&mut near, &mut far);
        assert!(
            kestrel.places.ledgers().shares(top),
            "once the hold lifts, the parent skiff said it shares is taken up"
        );
        assert_eq!(
            fs::read_to_string(kestrel.places.record(top).join("README.md"))
                .ok()
                .as_deref(),
            Some(TOP_README),
            "and its README asked for, though skiff says nothing new of it"
        );
    }

    #[test]
    fn what_a_withheld_end_held_of_a_parent_it_no_longer_names_is_let_be() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&skiff, top, child);
        let own = kestrel.places.quests.join(top).join("README.md");
        put(
            &kestrel.places.quests,
            &format!("{top}/README.md"),
            "kestrel's own\n",
        );
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        near.withhold_above(true);
        let said = far.look().expect("skiff looks");
        carry(said, &mut far, &mut near);
        // Skiff stops naming the parent before the hold lifts.
        near.hear(Say::Shares {
            quests: vec![child.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        })
        .expect("kestrel hears");

        near.withhold_above(false);
        near.look().expect("kestrel looks");
        assert!(
            !kestrel.places.ledgers().shares(top),
            "what skiff held of a parent it no longer names isn't taken up"
        );
        assert_eq!(
            fs::read_to_string(own).ok().as_deref(),
            Some("kestrel's own\n"),
            "so kestrel's own record of it stays"
        );
    }

    #[test]
    fn each_change_a_withheld_end_says_of_a_parent_is_kept_for_when_the_hold_lifts() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let top = "QEST-20261007-WCJQSG";
        let mut near = kestrel.exchange(&skiff);
        near.withhold_above(true);
        near.hear(Say::Shares {
            quests: vec![top.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::from([top.to_owned()]),
        })
        .expect("kestrel hears");
        // A Holds after the first says only what changed.
        for key in ["record/README.md", "record/JOURNEY.md"] {
            near.hear(Say::Holds {
                quest: top.to_owned(),
                files: BTreeMap::from([(key.to_owned(), State::default())]),
            })
            .expect("kestrel hears");
        }
        assert_eq!(
            near.held_back.get(top).map(BTreeMap::len),
            Some(2),
            "each file skiff said it holds is kept, not the last said alone"
        );
    }

    #[test]
    fn a_holds_heard_once_the_hold_lifts_is_not_undone_by_what_was_kept() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        let ledger = || kestrel.places.ledgers().hold(top).expect("held").ledger;
        let readme = "record/README.md";
        let mut near = kestrel.exchange(&skiff);
        // Looked at before the hold, since a look withholding the parent
        // passes it over unread.
        near.look().expect("kestrel looks");
        near.withhold_above(true);
        let ours = ledger()
            .files
            .get(readme)
            .map(Entry::state)
            .expect("kestrel holds the parent's README");
        assert!(
            ledger().above,
            "kestrel shares the parent only for its child"
        );
        near.hear(Say::Shares {
            quests: vec![top.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::from([top.to_owned()]),
        })
        .expect("kestrel hears");
        let holds = |hash: &str| Say::Holds {
            quest: top.to_owned(),
            files: BTreeMap::from([(
                readme.to_owned(),
                State {
                    hash: Some(hash.to_owned()),
                    version: ours.version.clone(),
                },
            )]),
        };

        near.hear(holds("older")).expect("kestrel hears");
        near.withhold_above(false);
        near.hear(holds("newer")).expect("kestrel hears");
        near.look().expect("kestrel looks");
        assert_eq!(
            ledger().theirs["skiff"][readme].hash.as_deref(),
            Some("newer"),
            "what skiff said once the hold lifted stands, not what was kept from before"
        );
    }

    /// A link carrying `top`, the parent of a quest kestrel shares, to
    /// skiff, which has said it shares `top` too and holds `top`'s README
    /// changed there, as that README's key, its new state and its body.
    fn told_of_a_changed_parent(
        kestrel: &Machine,
        skiff: &Machine,
        top: &str,
    ) -> (Exchange, &'static str, State, &'static [u8]) {
        under_top(kestrel, top, "QEST-20261115-5XF89V");
        let (readme, body) = ("record/README.md", b"# Changed there\n".as_slice());
        let mut near = kestrel.exchange(skiff);
        near.look().expect("kestrel looks");
        let ours = kestrel
            .places
            .ledgers()
            .hold(top)
            .expect("held")
            .ledger
            .files
            .get(readme)
            .map(Entry::state)
            .expect("kestrel holds the parent's README");
        near.hear(Say::Shares {
            quests: vec![top.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::from([top.to_owned()]),
        })
        .expect("kestrel hears");
        let changed = State {
            hash: Some(content(body).hash),
            version: ours.version.changed_on("skiff"),
        };
        (near, readme, changed, body)
    }

    #[test]
    fn a_file_asked_for_before_the_hold_came_down_is_asked_again_as_it_lifts() {
        let top = "QEST-20261007-WCJQSG";
        let wants_readme = |said: &[Say], readme: &str| {
            said.iter().any(|say| {
                matches!(say, Say::Want { quest, file, .. } if quest == top && file == readme)
            })
        };
        for whole in [true, false] {
            let kestrel = Machine::new("kestrel");
            let skiff = Machine::new("skiff");
            let (mut near, readme, changed, body) = told_of_a_changed_parent(&kestrel, &skiff, top);
            let said = near
                .hear(Say::Holds {
                    quest: top.to_owned(),
                    files: BTreeMap::from([(readme.to_owned(), changed.clone())]),
                })
                .expect("kestrel hears");
            assert!(wants_readme(&said, readme), "kestrel asks for the README");

            // The answer arrives once the link withholds the parent, as a
            // pause in skiff's declaration does, whole or as a first piece.
            near.withhold_above(true);
            let answer = if whole {
                Say::File {
                    quest: top.to_owned(),
                    file: readme.to_owned(),
                    state: changed,
                    body: Some(STANDARD.encode(body)),
                    mode: None,
                }
            } else {
                Say::Piece {
                    quest: top.to_owned(),
                    file: readme.to_owned(),
                    state: changed,
                    at: 0,
                    len: 2 * PIECE,
                    body: STANDARD.encode(body),
                    mode: None,
                }
            };
            let said = near.hear(answer).expect("kestrel hears");
            assert!(said.is_empty(), "nothing is asked while withheld: {said:?}");
            near.withhold_above(false);
            let said = near.look().expect("kestrel looks");
            assert!(
                wants_readme(&said, readme),
                "the README dropped while withheld is asked for again, whole: {whole}"
            );
        }
    }

    #[test]
    fn a_piece_once_the_hold_lifts_leaves_what_was_kept_until_the_file_is_whole() {
        let top = "QEST-20261007-WCJQSG";
        // A later piece of a crossing kestrel holds none of, as skiff's
        // answer to a Want made before the hold, goes astray; a first
        // piece is staged, and the file isn't whole yet either way.
        for at in [PIECE, 0] {
            let kestrel = Machine::new("kestrel");
            let skiff = Machine::new("skiff");
            let (mut near, readme, changed, body) = told_of_a_changed_parent(&kestrel, &skiff, top);
            told_while_withheld(&mut near, top, readme, changed.clone());

            near.withhold_above(false);
            let said = near
                .hear(Say::Piece {
                    quest: top.to_owned(),
                    file: readme.to_owned(),
                    state: changed,
                    at,
                    len: 2 * PIECE,
                    body: STANDARD.encode(body),
                    mode: None,
                })
                .expect("kestrel hears");
            let staged = said.iter().any(|say| {
                matches!(say, Say::Want { file, at: Some(next), .. } if file == readme && *next > 0)
            });
            assert_eq!(staged, at == 0, "only a first piece is staged: {said:?}");
            let said = near.look().expect("kestrel looks");
            assert!(
                said.iter().any(|say| matches!(
                    say,
                    Say::Want { quest, file, at: Some(0) } if quest == top && file == readme
                )),
                "what was kept of the README is still asked for, the piece at {at}: {said:?}"
            );
        }
    }

    #[test]
    fn a_crossing_finished_once_the_hold_lifts_is_not_undone_by_what_was_kept() {
        let top = "QEST-20261007-WCJQSG";
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (mut near, readme, changed, _) = told_of_a_changed_parent(&kestrel, &skiff, top);
        let piece = usize::try_from(PIECE).expect("a size");
        let body = "# Changed there\n".repeat(piece / 8);
        let whole = State {
            hash: Some(content(body.as_bytes()).hash),
            version: changed.version.changed_on("skiff"),
        };
        told_while_withheld(&mut near, top, readme, changed);

        // The README crosses in two pieces once the hold lifts, before
        // the look that replays what was kept.
        near.withhold_above(false);
        for (at, part) in [(0, &body[..piece]), (PIECE, &body[piece..])] {
            near.hear(Say::Piece {
                quest: top.to_owned(),
                file: readme.to_owned(),
                state: whole.clone(),
                at,
                len: u64::try_from(body.len()).expect("a size"),
                body: STANDARD.encode(part),
                mode: None,
            })
            .expect("kestrel hears");
        }
        near.look().expect("kestrel looks");
        let ledger = kestrel.places.ledgers().hold(top).expect("held").ledger;
        assert_eq!(
            ledger.theirs["skiff"][readme].hash, whole.hash,
            "the README that crossed once the hold lifted stands, not what was kept"
        );
    }

    #[test]
    fn a_file_heard_once_the_hold_lifts_is_not_undone_by_what_was_kept() {
        let top = "QEST-20261007-WCJQSG";
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (mut near, readme, changed, body) = told_of_a_changed_parent(&kestrel, &skiff, top);
        let older = State {
            hash: Some("older".to_owned()),
            version: changed.version.clone(),
        };
        told_while_withheld(&mut near, top, readme, older);

        // The README comes live between the lift and the look that
        // replays what was kept.
        near.withhold_above(false);
        near.hear(Say::File {
            quest: top.to_owned(),
            file: readme.to_owned(),
            state: changed.clone(),
            body: Some(STANDARD.encode(body)),
            mode: None,
        })
        .expect("kestrel hears");
        near.look().expect("kestrel looks");
        let ledger = kestrel.places.ledgers().hold(top).expect("held").ledger;
        assert_eq!(
            ledger.theirs["skiff"][readme].hash, changed.hash,
            "what skiff sent once the hold lifted stands, not what was kept from before"
        );
    }

    #[test]
    fn a_parent_shared_here_too_is_kept_back_while_withheld_but_never_for_a_worker() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let top = "QEST-20261007-WCJQSG";
        {
            let mut held = kestrel.places.ledgers().hold(top).expect("held");
            held.ledger.above = true;
            held.keep().expect("shared");
        }
        kestrel.places.give("skiff", top).expect("given");
        let shares = || Say::Shares {
            quests: vec![top.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::from([top.to_owned()]),
        };
        let holds = || Say::Holds {
            quest: top.to_owned(),
            files: BTreeMap::from([("record/README.md".to_owned(), State::default())]),
        };

        let mut near = kestrel.exchange(&skiff);
        near.withhold_above(true);
        near.hear(holds()).expect("kestrel hears");
        assert!(
            near.held_back.is_empty(),
            "what skiff holds of a quest its Shares never named isn't kept"
        );
        near.hear(shares()).expect("kestrel hears");
        near.hear(holds()).expect("kestrel hears");
        assert!(
            near.held_back.contains_key(top),
            "what skiff holds of a parent kestrel shares too is kept for when the hold lifts"
        );
        let mut worker = kestrel.exchange(&skiff).for_worker();
        worker.hear(shares()).expect("kestrel hears");
        worker.hear(holds()).expect("kestrel hears");
        assert!(
            worker.held_back.is_empty(),
            "but a worker's is let be, its hold never lifting"
        );
        let mut worker = kestrel.exchange(&skiff).for_worker();
        worker.hear(shares()).expect("kestrel hears");
        worker
            .hear(Say::File {
                quest: top.to_owned(),
                file: "record/README.md".to_owned(),
                state: State::default(),
                body: None,
                mode: None,
            })
            .expect("kestrel hears");
        assert!(
            worker.held_back.is_empty(),
            "nor a file of it that a worker sends"
        );
    }

    #[test]
    fn a_parent_withheld_is_not_taken_up_so_nothing_of_it_is_moved_aside() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        let quests = &kestrel.places.quests;
        put(quests, &format!("{top}/README.md"), TOP_README);
        put(quests, &format!("{top}/plan.md"), "the plan\n");
        let mut near = kestrel.exchange(&skiff);
        near.withhold_above(true);
        near.hear(Say::Shares {
            quests: vec![top.to_owned(), child.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::from([top.to_owned()]),
        })
        .expect("kestrel hears");
        assert_eq!(
            fs::read_to_string(kestrel.places.record(top).join("plan.md"))
                .ok()
                .as_deref(),
            Some("the plan\n"),
            "nothing of a parent withheld comes back, so kestrel's own record of it stays"
        );
        assert!(!kestrel.places.ledgers().shares(top), "and it isn't shared");
    }

    #[test]
    fn a_parent_withheld_crosses_once_the_other_end_is_known_no_worker() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        near.withhold_above(true);
        talk(&mut near, &mut far);
        assert_eq!(there(&skiff, top, "README.md"), None, "withheld, it waits");

        near.withhold_above(false);
        talk(&mut near, &mut far);
        assert!(
            there(&skiff, top, "README.md").is_some(),
            "known to be no worker, the parent's README crosses"
        );
        assert_eq!(
            there(&skiff, top, "JOURNEY.md"),
            None,
            "and still nothing more of it"
        );
    }

    #[test]
    fn a_parent_whose_readme_is_a_link_crosses_nothing_through_it() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        let readme = kestrel.places.quests.join(top).join("README.md");
        fs::remove_file(&readme).expect("removed");
        std::os::unix::fs::symlink("JOURNEY.md", &readme).expect("linked");
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        assert!(
            kestrel.places.ledgers().shares(top) && there(&skiff, child, "README.md").is_some(),
            "the quest crosses, its parent shared for it"
        );
        assert!(
            !skiff.places.quests.join(top).exists(),
            "but nothing of its parent, whose README is a link to its journey"
        );
        assert!(
            near.hear(Say::Want {
                quest: top.to_owned(),
                file: README.to_owned(),
                at: None,
            })
            .expect("kestrel hears")
            .is_empty(),
            "nor is the link read through when asked for"
        );
    }

    #[test]
    fn a_link_in_a_record_is_never_read_through_even_when_asked_for() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        kestrel.write("README.md", "# Shared\n");
        let elsewhere = kestrel.places.home.join("elsewhere");
        put(&elsewhere, "secret.md", "not the quest's\n");
        let attachments = kestrel.places.quests.join(QUEST).join("attachments");
        fs::create_dir_all(&attachments).expect("made");
        std::os::unix::fs::symlink(elsewhere.join("secret.md"), attachments.join("key.md"))
            .expect("a file linked");
        std::os::unix::fs::symlink(&elsewhere, attachments.join("away")).expect("a folder linked");
        share(&kestrel, QUEST);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        assert_eq!(skiff.read("README.md").as_deref(), Some("# Shared\n"));
        for file in ["attachments/key.md", "attachments/away/secret.md"] {
            assert_eq!(skiff.read(file), None, "{file} is no file of the quest's");
            for at in [None, Some(0)] {
                assert!(
                    near.hear(Say::Want {
                        quest: QUEST.to_owned(),
                        file: format!("record/{file}"),
                        at,
                    })
                    .expect("kestrel hears")
                    .is_empty(),
                    "and asked for, {file} isn't read through"
                );
            }
        }
    }

    #[test]
    fn a_quest_shared_carries_the_readmes_of_the_quests_above_it() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, middle) = ("QEST-20261007-WCJQSG", "QEST-20261013-4UHC5Q");
        let grandchild = "QEST-20261115-5XF89V";
        let quests = &kestrel.places.quests;
        put(
            quests,
            &format!("{top}/README.md"),
            "---\nparent: null\n---\n# Top\n",
        );
        put(quests, &format!("{top}/JOURNEY.md"), "# Journey\n");
        put(
            quests,
            &format!("{middle}/README.md"),
            &format!("---\nparent: {top}\n---\n# Middle\n"),
        );
        put(
            quests,
            &format!("{grandchild}/README.md"),
            &format!("---\nparent: \"{middle}\"\n---\n# Grandchild\n"),
        );
        let scratch = &kestrel.places.scratch;
        put(
            scratch,
            &format!("{middle}/handover/kestrel/a.json"),
            "{}\n",
        );
        put(
            scratch,
            &format!("{grandchild}/handover/kestrel/b.json"),
            "{}\n",
        );
        kestrel.places.offer(grandchild, &[]).expect("shared");

        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        let there = |path: &str| fs::read_to_string(skiff.places.quests.join(path)).ok();
        assert_eq!(
            there(&format!("{middle}/README.md")).as_deref(),
            Some(format!("---\nparent: {top}\n---\n# Middle\n").as_str()),
            "the parent's README arrived"
        );
        assert_eq!(
            there(&format!("{top}/README.md")).as_deref(),
            Some("---\nparent: null\n---\n# Top\n"),
            "and its parent's"
        );
        assert_eq!(
            there(&format!("{top}/JOURNEY.md")),
            None,
            "but none of their journeys"
        );
        assert!(
            skiff
                .places
                .scratch
                .join(grandchild)
                .join("handover/kestrel/b.json")
                .exists(),
            "the quest's own handover arrived"
        );
        assert!(
            !skiff.places.scratch.join(middle).exists(),
            "never a parent's scratch"
        );

        put(
            quests,
            &format!("{top}/README.md"),
            "---\nparent: null\n---\n# Top, later\n",
        );
        talk(&mut near, &mut far);
        assert_eq!(
            there(&format!("{top}/README.md")).as_deref(),
            Some("---\nparent: null\n---\n# Top, later\n"),
            "a parent is kept current"
        );
    }

    #[test]
    fn a_quest_shared_for_those_under_it_stops_once_none_is() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, middle) = ("QEST-20261007-WCJQSG", "QEST-20261013-4UHC5Q");
        let (grandchild, sibling) = ("QEST-20261115-5XF89V", "QEST-20261115-AAAAAA");
        let under = |parent: &str, status: &str| {
            format!("---\nparent: {parent}\nstatus: {status}\n---\n# Under\n")
        };
        written(&kestrel, top, "---\nparent: null\n---\n# Top\n");
        written(&kestrel, middle, &under(top, "active"));
        written(&kestrel, grandchild, &under(middle, "active"));
        written(&kestrel, sibling, &under(top, "active"));
        kestrel.places.offer(grandchild, &[]).expect("shared");
        kestrel.places.offer(sibling, &[]).expect("shared");
        let shares = |machine: &Machine, quest: &str| machine.places.ledgers().shares(quest);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        assert!(
            [top, middle, grandchild, sibling]
                .iter()
                .all(|quest| shares(&kestrel, quest) && shares(&skiff, quest)),
            "both ends share each quest and those above it"
        );

        written(&kestrel, grandchild, &under(middle, "concluded"));
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        assert!(
            [grandchild, middle]
                .iter()
                .all(|quest| !shares(&kestrel, quest) && !shares(&skiff, quest)),
            "once the quest under it has ended at both ends, neither shares its parent"
        );
        assert!(
            shares(&kestrel, top) && shares(&skiff, top),
            "while a parent another shared quest is under stays"
        );

        kestrel.places.offer(top, &[]).expect("shared on its own");
        written(&kestrel, sibling, &under(top, "concluded"));
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        assert!(
            !shares(&kestrel, sibling) && !shares(&skiff, sibling),
            "the last quest under it has ended"
        );
        assert!(
            shares(&kestrel, top) && shares(&skiff, top),
            "but a parent also shared on its own stays"
        );
        assert!(
            skiff.places.quests.join(middle).join("README.md").exists(),
            "and a parent shared no longer keeps its files"
        );
    }

    #[test]
    fn a_parent_whose_files_arrive_after_the_quest_under_it_stays_shared() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = child_of_top_offered(&kestrel);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        near.watch.hear_anything();
        far.watch.hear_anything();
        // The parent's files are held back, so the child's README lands
        // first and the parent's record isn't on skiff yet.
        let is_top = |say: &Say| matches!(say, Say::Holds { quest, .. } if quest == top);
        let (held_back, to_far): (Vec<Say>, Vec<Say>) =
            near.look().expect("looks").into_iter().partition(is_top);
        carry(to_far, &mut near, &mut far);
        assert!(
            skiff.places.quests.join(child).join("README.md").exists()
                && !skiff.places.quests.join(top).join("README.md").exists(),
            "the child's README arrived before its parent's"
        );
        let to_near = far.look().expect("skiff looks");
        carry(to_near, &mut far, &mut near);
        assert!(
            skiff.places.ledgers().shares(top),
            "a parent a README here names stays shared before its files arrive"
        );

        carry(held_back, &mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            fs::read_to_string(skiff.places.quests.join(top).join("README.md")).ok(),
            Some("---\nparent: null\n---\n# Top\n".to_owned()),
            "and its files arrive"
        );
    }

    #[test]
    fn a_parent_named_by_a_quest_whose_record_waits_is_taken_up_by_its_readme_to_come() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = child_of_top_offered(&kestrel);
        // Skiff's own record of the child names no parent, so it reads
        // as the child's only while it is skiff's, until kestrel's comes.
        written(&skiff, child, "# Child on skiff\n");
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        near.watch.hear_anything();
        far.watch.hear_anything();
        // The child's files are held back, so the parent's come first.
        let is_child = |say: &Say| matches!(say, Say::Holds { quest, .. } if quest == child);
        let (held_back, to_far): (Vec<Say>, Vec<Say>) =
            near.look().expect("looks").into_iter().partition(is_child);
        carry(to_far, &mut near, &mut far);
        assert_eq!(
            fs::read_to_string(skiff.places.quests.join(child).join("README.md")).ok(),
            Some("# Child on skiff\n".to_owned()),
            "skiff's own record of the child waits where it is"
        );
        assert!(
            skiff.places.ledgers().shares(top),
            "the parent is taken up, as the child's README to come names it"
        );

        carry(held_back, &mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            fs::read_to_string(skiff.places.quests.join(top).join("README.md")).ok(),
            Some("---\nparent: null\n---\n# Top\n".to_owned()),
            "and its README arrives"
        );
    }

    #[test]
    fn an_idle_look_decides_no_parent_spent_until_a_readme_changes() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = child_of_top_offered(&kestrel);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        // Again, so skiff, sharing them now, says so.
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        // What it heard last has been decided on.
        near.look().expect("looks");

        // Unheard, so no look knows the README changed.
        written(&kestrel, child, "---\nparent: null\n---\n# Child, alone\n");
        near.look().expect("looks");
        assert!(
            kestrel.places.ledgers().shares(top),
            "an idle look reads no README, so keeps its parent"
        );

        near.watch.hear_anything();
        near.look().expect("looks");
        near.look().expect("looks");
        assert!(
            !kestrel.places.ledgers().shares(top),
            "once a look finds the README changed, the next decides"
        );
    }

    // KP0L6A (2026-11-26): each link's look held every shared quest's
    // ledger once a second and copied it whole, and copying and dropping
    // them took a third of a node's time.
    #[test]
    fn a_look_that_changes_nothing_holds_no_ledger() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        kestrel.write("README.md", "# Shared\n");
        share(&kestrel, QUEST);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        near.look().expect("looks");

        let held = kestrel.places.ledgers().hold(QUEST).expect("held");
        let (looked, looks) = std::sync::mpsc::channel();
        let says = std::thread::scope(|scope| {
            scope.spawn(|| looked.send(near.look().map(|says| says.len())));
            // Bounded so a look that waits fails rather than hangs: the
            // ledger is let go either way, so the scope's look can end.
            let says = looks.recv_timeout(Duration::from_secs(30));
            drop(held);
            says
        });
        let says = says.expect("a look while another holds the ledger doesn't wait on it");
        assert_eq!(says.expect("looks"), 0, "and says nothing anew");
    }

    #[test]
    fn a_quest_stopped_between_a_look_and_its_hold_is_not_kept_again() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        kestrel.write("README.md", "# Shared\n");
        share(&kestrel, QUEST);
        let near = kestrel.exchange(&skiff);
        let ledgers = kestrel.places.ledgers();
        ledgers.stop(QUEST).expect("stopped");
        let shape = |ledger: &Ledger| near.quest(QUEST, ledger);
        let held = Exchange::scan_held(&ledgers, QUEST, shape, "kestrel", true, &BTreeSet::new())
            .expect("scanned");
        assert!(
            !ledgers.shares(QUEST),
            "a quest stopped meanwhile stays stopped"
        );
        assert!(
            held.is_none(),
            "and the look is told so, so it names the quest in no share or hold"
        );
    }

    #[test]
    fn a_file_found_as_it_was_is_not_read_again() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        share(&skiff, QUEST);
        let seen = || {
            skiff
                .places
                .ledgers()
                .hold(QUEST)
                .expect("held")
                .ledger
                .files["record/README.md"]
                .seen
        };
        let mut near = skiff.exchange(&kestrel);
        near.look().expect("skiff looks");
        assert_eq!(
            seen(),
            None,
            "a file written just now may still change in its time's grain, so it is read again"
        );
        let long_ago = std::time::SystemTime::now() - Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(skiff.places.quests.join(QUEST).join("README.md"))
            .and_then(|file| file.set_modified(long_ago))
            .expect("its time set");
        // A time set is no change to what a file holds, so the record is
        // walked again once another file in it changes.
        let notes = skiff.places.quests.join(QUEST).join("notes.md");
        fs::write(&notes, "notes\n").expect("written");
        assert!(
            near.watch.wait_for(&notes, HEARD_WITHIN),
            "the watcher hears the record change"
        );
        near.look().expect("skiff looks again");
        assert!(
            seen().is_some(),
            "found as it was once its size and time stand, it is kept as seen, so no later \
             look reads it"
        );
    }

    #[test]
    fn a_file_asked_for_is_waited_on_until_it_comes() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));

        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        assert!(
            far.waiting() > 0,
            "kestrel waits on the README it asked for: {wants:?}"
        );

        let mut files = Vec::new();
        for want in wants {
            files.extend(near.hear(want).expect("skiff hears"));
        }
        for file in files {
            far.hear(file).expect("kestrel hears");
        }
        assert_eq!(far.waiting(), 0, "once it came, nothing is waited on");
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "the README crossed"
        );
    }

    /// What `says` asks for, as quest and file.
    fn asked(says: &[Say]) -> Vec<(&str, &str)> {
        says.iter()
            .filter_map(|say| match say {
                Say::Want { quest, file, .. } => Some((quest.as_str(), file.as_str())),
                _ => None,
            })
            .collect()
    }

    // Shares from a starved home node, 3 December: every minute a link
    // logged that eight files it asked had gone unanswered for 120 s and
    // gave their turns up, of every quest it shared, while that end was
    // answering, only slowly, each answer behind those of other asks. An
    // ask's wait ran from when it was asked, whatever came meanwhile. It
    // runs from the last answer the other end gave to any ask of this
    // end's, so an end still answering loses no turn, and one silent for
    // the whole wait does, as before. An ask made since the last answer
    // waits its own time through, and a piece is an answer as a file is,
    // late and with every turn taken or not.
    #[test]
    fn an_ask_keeps_its_turn_while_the_other_end_still_answers() {
        const SMALL: &str = "QEST-20261122-WRENAA";
        const LARGE: &str = "record/attachments/0-large.bin";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Many\n");
        for n in 0..20 {
            skiff.write(&format!("attachments/{n:02}.md"), &format!("note {n}\n"));
        }
        let large = vec![b'l'; usize::try_from(2 * PIECE).expect("two pieces fit")];
        fs::write(
            skiff
                .places
                .quests
                .join(QUEST)
                .join("attachments/0-large.bin"),
            large,
        )
        .expect("a large file written");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        assert_eq!(asked(&wants).len(), ASKED_AT_ONCE, "a turn is asked");
        let since = far.wanted.values().copied().max().expect("asked");

        // Skiff answers one of them, late but within the wait.
        let first = wants
            .iter()
            .position(|say| matches!(say, Say::Want { file, .. } if file != LARGE))
            .expect("a file asked");
        for answer in near.hear(wants.remove(first)).expect("skiff hears") {
            far.hear(answer).expect("kestrel hears");
        }
        let still = far.ask_in_turn_at(since + ANSWERED_WITHIN);
        assert_eq!(
            (asked(&still).len(), far.unanswered.len()),
            (0, 0),
            "no ask gives its turn up while the other end still answers"
        );

        // Then a piece of the large file, still asked: an answer too.
        let since = Instant::now();
        let large = wants
            .iter()
            .position(|say| matches!(say, Say::Want { file, .. } if file == LARGE))
            .expect("the large file asked");
        for answer in near.hear(wants.remove(large)).expect("skiff hears") {
            far.hear(answer).expect("kestrel hears");
        }
        let still = far.ask_in_turn_at(since + ANSWERED_WITHIN);
        assert_eq!(
            (asked(&still).len(), far.unanswered.len()),
            (0, 0),
            "nor while it sends a piece of a file still asked"
        );

        // Another quest is asked for a while after that answer came.
        let after = Instant::now();
        let small = skiff.places.quests.join(SMALL);
        fs::create_dir_all(&small).expect("made");
        fs::write(small.join("README.md"), "# Small\n").expect("written");
        share(&skiff, SMALL);
        for say in near.look().expect("skiff looks") {
            far.hear(say).expect("kestrel hears");
        }
        let newest = (SMALL.to_owned(), README.to_owned());
        assert!(far.wanted.contains_key(&newest), "the small quest is asked");
        let later = far.ask_in_turn_at(after + ANSWERED_WITHIN);
        assert_eq!(
            (asked(&later).len(), far.unanswered.len()),
            (ASKED_AT_ONCE, ASKED_AT_ONCE),
            "silent for the whole wait, each asked before gives its turn up"
        );
        assert!(
            far.wanted.contains_key(&newest),
            "but not one asked since, whose own wait isn't through"
        );

        // The large file's first piece comes late, its turn gone and every
        // turn taken: it waits for one, and counts as an answer still.
        assert!(
            far.unanswered
                .contains(&(QUEST.to_owned(), LARGE.to_owned()))
        );
        let since = far.wanted.values().copied().max().expect("asked");
        let piece = Say::Want {
            quest: QUEST.to_owned(),
            file: LARGE.to_owned(),
            at: Some(0),
        };
        for answer in near.hear(piece).expect("skiff hears") {
            far.hear(answer).expect("kestrel hears");
        }
        let still = far.ask_in_turn_at(since + ANSWERED_WITHIN);
        assert_eq!(
            (asked(&still).len(), far.unanswered.len()),
            (0, ASKED_AT_ONCE - 1),
            "a late piece keeps the turns of the rest as a file does"
        );
    }

    #[test]
    fn a_quest_of_many_files_is_asked_for_a_few_at_a_time_beside_another() {
        const SMALL: &str = "QEST-20261122-WRENAA";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Many\n");
        for n in 0..20 {
            skiff.write(&format!("attachments/{n:02}.md"), &format!("note {n}\n"));
        }
        let small = skiff.places.quests.join(SMALL);
        fs::create_dir_all(&small).expect("made");
        fs::write(small.join("README.md"), "# Small\n").expect("written");
        share(&skiff, QUEST);
        share(&skiff, SMALL);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));

        near.watch.hear_anything();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        let first = asked(&wants);
        let many = first.iter().filter(|(quest, _)| *quest == QUEST).count();
        assert_eq!(many, ASKED_AT_ONCE, "only a few of the many: {first:?}");
        assert!(
            first.contains(&(SMALL, README)),
            "and the small quest's file in the same turn: {first:?}"
        );
        assert_eq!(far.waiting(), 22, "every file is waited on, asked or not");
        assert!(
            asked(&far.look().expect("kestrel looks")).is_empty(),
            "nothing more is asked while the asked are still in their time"
        );

        // Unanswered, the asked go once their time is up, and the next are
        // asked in their place.
        let again = far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        let next = asked(&again);
        assert_eq!(next.len(), ASKED_AT_ONCE, "the next few: {next:?}");
        assert!(
            next.iter().all(|want| !first.contains(want)),
            "none of those asked before: {next:?}"
        );

        carry(again, &mut far, &mut near);
        assert_eq!(
            far.waiting(),
            ASKED_AT_ONCE + 1,
            "what was let go waits for the next Holds, as an unanswered ask always has"
        );
        assert_eq!(
            kestrel.read("attachments/19.md").as_deref(),
            Some("note 19\n"),
            "each one taken asked the next, to the last"
        );
    }

    /// A file said again while its ask is on its way changed there since,
    /// so it is asked again from its start, in the same turn, and what is
    /// taken is the file as it stands now.
    #[test]
    fn a_file_changed_while_asked_is_asked_again_in_its_turn() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# First\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));

        near.watch.hear_anything();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        assert_eq!(asked(&wants), [(QUEST, README)], "the README is asked");

        // It changes on skiff before the ask is answered.
        skiff.write("README.md", "# Second, and longer\n");
        near.watch.hear_anything();
        let mut again = Vec::new();
        for say in near.look().expect("skiff looks again") {
            again.extend(far.hear(say).expect("kestrel hears again"));
        }
        assert!(
            again.iter().any(|say| matches!(
                say,
                Say::Want { quest, file, at: Some(0) } if quest == QUEST && file == README
            )),
            "asked again from its start: {again:?}"
        );
        assert_eq!(far.waiting(), 1, "in the turn it held, counted once");

        carry(again, &mut far, &mut near);
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Second, and longer\n"),
            "what is taken is the file as it stands"
        );
    }

    /// The first piece of `big` skiff sends kestrel as `near` looks and
    /// `far` asks for what it says. The look walks every file, so it
    /// finds what the test wrote just before whether or not the watcher
    /// has heard of it yet: under load it often hadn't, and the look
    /// then said nothing of the file.
    fn first_piece(near: &mut Exchange, far: &mut Exchange, big: &str) -> Say {
        near.watch.hear_anything();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        wants
            .into_iter()
            .flat_map(|want| near.hear(want).expect("skiff answers"))
            .find(|say| matches!(say, Say::Piece { file, at: 0, .. } if file.ends_with(big)))
            .expect("skiff sends its first piece")
    }

    /// A file crossing in pieces and said again under the hash its pieces
    /// already carry, as a sender says one it hashed anew as it sent it,
    /// isn't asked again from its start: what crosses is already what it
    /// holds, and an ask again would spend a sender's rehash a doubt needs.
    #[test]
    fn a_crossing_said_again_under_its_own_hash_goes_on() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let big = "attachments/big.md";
        skiff.write(
            big,
            &"x".repeat(usize::try_from(3 * PIECE).expect("a size")),
        );
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        let first = first_piece(&mut near, &mut far, big);
        let Say::Piece {
            file: key, state, ..
        } = first.clone()
        else {
            unreachable!("a piece was found");
        };
        let next = far.hear(first).expect("kestrel stages it");

        let file = (QUEST.to_owned(), key.clone());
        let since = far.wanted.get(&file).copied();
        let holds = |state: &State| Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(key.clone(), state.clone())]),
        };
        let restarted = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, at: Some(0), .. } if *file == key))
        };
        let again = far
            .hear(holds(&state))
            .expect("kestrel hears it said again");
        assert!(
            !restarted(&again),
            "not asked again from its start: {again:?}"
        );
        assert_eq!(far.waiting(), 1, "still waited on, in the turn it holds");
        assert_eq!(
            far.wanted.get(&file).copied(),
            since,
            "asked when it was, so a crossing whose pieces stop still lapses"
        );
        carry(next, &mut far, &mut near);
        assert_eq!(
            kestrel.read(big).map(|body| body.len()),
            usize::try_from(3 * PIECE).ok(),
            "and it crosses whole"
        );

        // Crossing again, said under another hash, it is asked from its
        // start; said back under the hash it crossed under, it is asked
        // from its start once more, since what was staged of it is gone.
        skiff.write(
            big,
            &"y".repeat(usize::try_from(3 * PIECE).expect("a size")),
        );
        let first = first_piece(&mut near, &mut far, big);
        let Say::Piece { state: changed, .. } = first.clone() else {
            unreachable!("a piece was found");
        };
        far.hear(first).expect("kestrel stages it");
        let elsewhere = State {
            hash: Some(content(b"elsewhere\n").hash),
            version: changed.version.clone(),
        };
        let moved = far
            .hear(holds(&elsewhere))
            .expect("kestrel hears another hash");
        assert!(restarted(&moved), "asked from its start: {moved:?}");
        let back = far
            .hear(holds(&changed))
            .expect("kestrel hears the first again");
        assert!(restarted(&back), "and from its start again: {back:?}");

        // A crossing whose ask lapsed leaves what it staged; asked anew
        // under another hash, then said back under the lapsed one, it is
        // asked from its start, as what was staged answers no live ask.
        skiff.write(
            big,
            &"z".repeat(usize::try_from(3 * PIECE).expect("a size")),
        );
        let first = first_piece(&mut near, &mut far, big);
        let Say::Piece { state: lapsing, .. } = first.clone() else {
            unreachable!("a piece was found");
        };
        far.hear(first).expect("kestrel stages it");
        let _ = far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        let anew = far
            .hear(holds(&elsewhere))
            .expect("kestrel hears another hash");
        assert!(restarted(&anew), "asked anew from its start: {anew:?}");
        let lapsed = far
            .hear(holds(&lapsing))
            .expect("kestrel hears the lapsed one again");
        assert!(restarted(&lapsed), "and from its start again: {lapsed:?}");
    }

    /// A quest the other end stops naming is asked of no longer: it
    /// answers no ask of a quest it doesn't share, so each would lapse.
    #[test]
    fn a_quest_the_other_end_stops_naming_is_asked_of_no_longer() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Many\n");
        for n in 0..20 {
            skiff.write(&format!("attachments/{n:02}.md"), &format!("note {n}\n"));
        }
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        for say in near.look().expect("skiff looks") {
            far.hear(say).expect("kestrel hears");
        }
        assert_eq!(far.waiting(), 21, "every file is waited on, asked or not");

        far.hear(Say::Shares {
            quests: Vec::new(),
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        })
        .expect("kestrel hears skiff share nothing");
        assert_eq!(far.waiting(), 0, "nothing of it is waited on");
        let later = far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert!(asked(&later).is_empty(), "nor asked: {later:?}");
    }

    /// A carry sends a Shares ahead of another quest's shares said before
    /// it, so the Shares that stops naming a quest may come before the
    /// file and the Holds said of that quest earlier. Each is taken as it
    /// would have been in its turn, but nothing the Holds names is asked:
    /// the other end answers no ask of a quest it doesn't share, so each
    /// would lapse and be waited on for as long as the link stood. What
    /// is asked of a quest still named stands, and so does every ask of
    /// a quest the other end has yet to name.
    #[test]
    fn what_is_heard_of_a_quest_no_longer_named_lands_its_file_and_asks_nothing() {
        // Sorted after QUEST, and named by skiff throughout.
        let other = "QEST-20261026-IZH11J";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let (mut near, mut far, earlier, shares) = said_ahead_of_a_stop(&skiff, &kestrel, other);

        // The Shares goes ahead of the two said before it.
        let before = crate::lines::said().len();
        for say in shares.clone() {
            far.hear(say)
                .expect("kestrel hears skiff share the other alone");
        }
        let holds = earlier[1].clone();
        let mut said = Vec::new();
        for say in earlier {
            said.extend(far.hear(say).expect("kestrel hears what was said earlier"));
        }
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared, and changed\n"),
            "the file said before the Shares still lands"
        );
        assert_eq!(
            kestrel.read("attachments/old.md"),
            None,
            "and the deletion said before it is taken"
        );
        assert!(
            said.iter().any(|say| matches!(
                say,
                Say::Holds { quest, files } if quest == QUEST
                    && files
                        .get("record/attachments/old.md")
                        .is_some_and(|state| state.hash.is_none())
            )),
            "which skiff is told: {said:?}"
        );
        assert!(
            asked(&said).is_empty(),
            "none of the new notes is asked: {said:?}"
        );
        assert_eq!(
            far.waited_on(),
            BTreeSet::from([(other, "record/README.md")]),
            "nor waited on, while the ask of the quest still named stands"
        );
        let later = far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert!(
            asked(&later).iter().all(|(quest, _)| *quest != QUEST),
            "nor asked later: {later:?}"
        );

        // The log is told once what was let go, however often the quest
        // is heard of after.
        let again = far.hear(holds.clone()).expect("kestrel hears it again");
        assert!(asked(&again).is_empty(), "nor asked as it is heard again");
        let let_go: Vec<String> = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("isn't asked of it"))
            .cloned()
            .collect();
        assert!(
            matches!(&let_go[..], [line] if line.contains("skiff") && line.contains(QUEST)),
            "the log is told once that asks were let go: {let_go:?}"
        );

        yet_to_be_named_is_asked_of(&kestrel, &skiff, shares, holds);
        named_again_is_asked_of(&skiff, &mut near, &mut far);
    }

    /// Skiff and kestrel sharing two quests, and what skiff says as it
    /// stops sharing the first: both READMEs change and kestrel asks for
    /// each, but skiff hears the first ask alone, so that file waits to
    /// go and the ask of `other` is still out. Behind the file skiff says
    /// a note is deleted and more written than are asked at once, and
    /// then that it shares `other` alone. Returns each end of the link,
    /// the file and the Holds said earlier, and the Shares said last.
    fn said_ahead_of_a_stop(
        skiff: &Machine,
        kestrel: &Machine,
        other: &str,
    ) -> (Exchange, Exchange, Vec<Say>, Vec<Say>) {
        skiff.write("README.md", "# Shared\n");
        skiff.write("attachments/old.md", "an old note\n");
        share(skiff, QUEST);
        put(
            &skiff.places.quests,
            &format!("{other}/README.md"),
            "# Other\n",
        );
        share(skiff, other);
        let (mut near, mut far) = (skiff.exchange(kestrel), kestrel.exchange(skiff));
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("attachments/old.md").as_deref(),
            Some("an old note\n"),
            "kestrel holds the quest as skiff does"
        );

        skiff.write("README.md", "# Shared, and changed\n");
        put(
            &skiff.places.quests,
            &format!("{other}/README.md"),
            "# Other, and changed\n",
        );
        near.watch.hear_anything();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        assert_eq!(
            asked(&wants),
            [(QUEST, "record/README.md"), (other, "record/README.md")],
            "kestrel asks for both"
        );
        let mut earlier = Vec::new();
        for want in wants {
            if want.quest() == Some(QUEST) {
                earlier.extend(near.hear(want).expect("skiff hears"));
            }
        }
        assert!(
            matches!(earlier[..], [Say::File { .. }]),
            "skiff sends the README: {earlier:?}"
        );
        let old = skiff.places.quests.join(QUEST).join("attachments/old.md");
        fs::remove_file(old).expect("removed");
        for note in 0..=ASKED_AT_ONCE {
            skiff.write(&format!("attachments/new-{note}.md"), "a new note\n");
        }
        near.watch.hear_anything();
        earlier.extend(near.look().expect("skiff looks again"));
        assert!(
            matches!(&earlier[..], [_, Say::Holds { files, .. }] if files.len() == ASKED_AT_ONCE + 2),
            "and says what it holds of the notes: {earlier:?}"
        );
        skiff.places.ledgers().stop(QUEST).expect("stopped");
        let shares = near.look().expect("skiff looks once more");
        assert!(
            matches!(&shares[..], [Say::Shares { quests, .. }] if *quests == [other]),
            "then that it shares the other quest alone: {shares:?}"
        );
        (near, far, earlier, shares)
    }

    /// An end no Shares has reached asks of `holds` as ever, and so does
    /// one whose only Shares, `shares`, named another quest: an end holds
    /// a quest it has just taken up before it next says what it shares.
    fn yet_to_be_named_is_asked_of(
        kestrel: &Machine,
        skiff: &Machine,
        shares: Vec<Say>,
        holds: Say,
    ) {
        let mut unheard = kestrel.exchange(skiff);
        let said = unheard.hear(holds.clone()).expect("kestrel hears it alone");
        assert_eq!(
            asked(&said).len(),
            ASKED_AT_ONCE,
            "a Holds heard before any Shares is asked of: {said:?}"
        );
        let mut unnamed = kestrel.exchange(skiff);
        for say in shares {
            unnamed
                .hear(say)
                .expect("kestrel hears the other quest named");
        }
        let said = unnamed.hear(holds).expect("kestrel hears it after");
        assert_eq!(
            asked(&said).len(),
            ASKED_AT_ONCE,
            "as is one of a quest no Shares has named yet: {said:?}"
        );
    }

    /// Named again by skiff, the quest is asked of as ever.
    fn named_again_is_asked_of(skiff: &Machine, near: &mut Exchange, far: &mut Exchange) {
        skiff.places.ledgers().lift_stop(QUEST).expect("lifted");
        share(skiff, QUEST);
        near.watch.hear_anything();
        let mut anew = Vec::new();
        for say in near.look().expect("skiff looks, sharing it again") {
            anew.extend(far.hear(say).expect("kestrel hears it shared again"));
        }
        assert_eq!(
            asked(&anew)
                .iter()
                .filter(|(quest, _)| *quest == QUEST)
                .count(),
            ASKED_AT_ONCE,
            "a quest named again is asked of: {anew:?}"
        );
    }

    /// What skiff says it holds of the quest, a note deleted and one
    /// written, said before it stops sharing the quest, and kestrel's
    /// end of the link having heard the Shares that names it no longer.
    fn stopped_ahead_of_its_holds(skiff: &Machine, kestrel: &Machine) -> (Exchange, Vec<Say>) {
        skiff.write("README.md", "# Shared\n");
        skiff.write("attachments/old.md", "an old note\n");
        share(skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(kestrel), kestrel.exchange(skiff));
        talk(&mut near, &mut far);
        let old = skiff.places.quests.join(QUEST).join("attachments/old.md");
        fs::remove_file(old).expect("removed");
        skiff.write("attachments/new.md", "a new note\n");
        near.watch.hear_anything();
        let holds = near.look().expect("skiff looks");
        assert!(
            matches!(&holds[..], [Say::Holds { files, .. }] if files.len() == 2),
            "skiff says what it holds of the two notes: {holds:?}"
        );
        skiff.places.ledgers().stop(QUEST).expect("stopped");
        for say in near.look().expect("skiff looks again") {
            far.hear(say).expect("kestrel hears skiff share nothing");
        }
        (far, holds)
    }

    /// The late Holds of a quest the other end names no longer is no
    /// word to take the quest up by. Where this end has stopped sharing
    /// it too, the quest isn't shared here again as one of this end's
    /// own, its record waiting to move aside for a copy never asked for.
    #[test]
    fn a_late_holds_of_a_quest_shared_at_neither_end_takes_nothing_up() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let (mut far, holds) = stopped_ahead_of_its_holds(&skiff, &kestrel);
        // Kestrel stops sharing it as a machine does, with no person's
        // mark to refuse it by.
        kestrel.places.ledgers().end(QUEST).expect("ended");

        let mut said = Vec::new();
        for say in holds {
            said.extend(far.hear(say).expect("kestrel hears what was said earlier"));
        }
        assert!(said.is_empty(), "nothing is said back: {said:?}");
        assert!(
            !kestrel.places.ledgers().shares(QUEST),
            "the quest isn't shared here again"
        );
        assert_eq!(
            kestrel.read("attachments/old.md").as_deref(),
            Some("an old note\n"),
            "and no path that takes nothing up deletes its files"
        );
        assert_eq!(far.waiting(), 0, "nor is any waited on");
    }

    /// A late Holds that can't be taken is said to the log as lost, not
    /// as tried again: the quest is named no longer, so nothing is kept
    /// of it for a retry and none is made.
    #[test]
    fn a_late_holds_that_cant_be_taken_is_said_and_never_tried_again() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let (mut far, holds) = stopped_ahead_of_its_holds(&skiff, &kestrel);
        // A folder in the deleted note's place can't be read as a file.
        let note = kestrel.places.quests.join(QUEST).join("attachments/old.md");
        fs::remove_file(&note).expect("removed");
        fs::create_dir(&note).expect("made");

        let before = crate::lines::said().len();
        let mut said = Vec::new();
        for say in holds {
            said.extend(far.hear(say).expect("kestrel hears what was said earlier"));
        }
        assert!(asked(&said).is_empty(), "nothing is asked: {said:?}");
        assert!(
            !far.refused.contains(QUEST) && far.refused_holds.is_empty(),
            "nothing is kept to take up again"
        );
        assert_eq!(far.waiting(), 0, "nor is any waited on");
        let lines = crate::lines::said()[before..].to_vec();
        let lost: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains("isn't taken"))
            .collect();
        assert!(
            matches!(&lost[..], [line] if line.contains("skiff") && line.contains(QUEST)),
            "the log says what skiff held isn't taken: {lines:?}"
        );
        assert!(
            lost[0].contains("it named 2, 1 of them deleted there"),
            "saying how much it named and how much of that was deleted: {lost:?}"
        );
        assert!(
            lines.iter().all(|line| !line.contains("tried again")),
            "and promises no retry: {lines:?}"
        );
        assert!(
            lines.iter().all(|line| !line.contains("isn't asked of it")),
            "nor says a second time that nothing is asked: {lines:?}"
        );
    }

    /// The late Holds lets go what is asked of its own quest and of no
    /// other. A quest the other end has yet to name, whose Holds came
    /// since, keeps every ask made of it and every file still in its
    /// turn.
    #[test]
    fn a_late_holds_lets_go_the_asks_of_its_own_quest_alone() {
        let other = "QEST-20261026-IZH11J";
        // Held by skiff and not yet named by it, as one just taken up.
        let third = "QEST-20261026-IZH11K";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let (_near, mut far, earlier, shares) = said_ahead_of_a_stop(&skiff, &kestrel, other);
        for say in shares {
            far.hear(say)
                .expect("kestrel hears skiff share the other alone");
        }
        let Say::Holds { files, .. } = earlier[1].clone() else {
            panic!("a Holds: {earlier:?}");
        };
        let of_third = Say::Holds {
            quest: third.to_owned(),
            files,
        };
        let said = far.hear(of_third).expect("kestrel hears of the third");
        assert_eq!(
            asked(&said).len(),
            ASKED_AT_ONCE,
            "the third is asked of: {said:?}"
        );
        let waited = |far: &Exchange| {
            let on = far.waited_on();
            on.iter().filter(|(quest, _)| *quest == third).count()
        };
        assert_eq!(
            waited(&far),
            ASKED_AT_ONCE + 1,
            "each of its files is waited on"
        );

        let said = far
            .hear(earlier[1].clone())
            .expect("kestrel hears the late Holds");
        assert!(
            asked(&said).is_empty(),
            "nothing of the quest named no longer is asked: {said:?}"
        );
        assert_eq!(
            waited(&far),
            ASKED_AT_ONCE + 1,
            "and every ask of the third stands"
        );
    }

    /// An end says what it shares again each time that changes, so more
    /// than one Shares may come between the one that stopped naming a
    /// quest and the Holds said before it. The quest is kept as named no
    /// longer through each, and the log is told anew of a quest named
    /// again and stopped again.
    #[test]
    fn a_late_holds_asks_nothing_however_often_shares_were_said_since() {
        let other = "QEST-20261026-IZH11J";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let (mut near, mut far, earlier, shares) = said_ahead_of_a_stop(&skiff, &kestrel, other);
        let holds = earlier[1].clone();
        let before = crate::lines::said().len();
        let told = || {
            let lines = crate::lines::said();
            let let_go = lines[before..].iter();
            let_go
                .filter(|line| line.contains("isn't asked of it") && line.contains(QUEST))
                .count()
        };
        for say in shares.iter().chain(&shares).cloned() {
            far.hear(say)
                .expect("kestrel hears skiff share the other alone, twice over");
        }
        let said = far.hear(holds.clone()).expect("kestrel hears it late");
        assert!(asked(&said).is_empty(), "nothing is asked: {said:?}");
        assert!(
            far.waited_on().iter().all(|(quest, _)| *quest != QUEST),
            "nor waited on"
        );
        assert_eq!(told(), 1, "the log is told once");

        named_again_is_asked_of(&skiff, &mut near, &mut far);
        skiff.places.ledgers().stop(QUEST).expect("stopped again");
        for say in near.look().expect("skiff looks, sharing it no longer") {
            far.hear(say).expect("kestrel hears it named no longer");
        }
        let said = far.hear(holds).expect("kestrel hears it late again");
        assert!(asked(&said).is_empty(), "nothing is asked: {said:?}");
        assert_eq!(told(), 2, "and told again of a quest stopped again");
    }

    /// The quests kept as named no longer have a bound, and past it the
    /// oldest is let go: a late Holds comes within the outbox's drain of
    /// the stop, so the newest are the ones a Holds may still be on its
    /// way of. The log is told once that the bound was reached.
    #[test]
    fn the_quests_kept_as_named_no_longer_are_bounded_and_the_oldest_let_go() {
        // The most kept, which this can't name: red-first builds it
        // over a tree that has no such bound.
        const KEPT: usize = 1024;
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let mut far = kestrel.exchange(&skiff);
        let id = |nth: usize| format!("QEST-20261027-{nth:06}");
        let shares = |quests: Vec<String>| Say::Shares {
            quests,
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        };
        let holds = |quest: String| Say::Holds {
            quest,
            files: BTreeMap::from([(
                "record/attachments/note.md".to_owned(),
                terns("a note\n", 1),
            )]),
        };
        let before = crate::lines::said().len();
        // One stopped first, then as many more as are kept.
        far.hear(shares((0..=KEPT).map(id).collect()))
            .expect("kestrel hears them all named");
        far.hear(shares((1..=KEPT).map(id).collect()))
            .expect("kestrel hears the first named no longer");
        far.hear(shares(Vec::new()))
            .expect("kestrel hears none named");

        let said = far
            .hear(holds(id(KEPT)))
            .expect("kestrel hears of the newest");
        assert!(
            asked(&said).is_empty(),
            "the newest stopped is kept, and asked nothing: {said:?}"
        );
        let said = far.hear(holds(id(0))).expect("kestrel hears of the oldest");
        assert_eq!(
            asked(&said).len(),
            1,
            "the oldest is let go, and asked of as one never named: {said:?}"
        );
        let full = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("skiff") && line.contains("stopped naming more than"))
            .count();
        assert_eq!(full, 1, "the log is told once that the bound was reached");
    }

    /// A piece answering an ask that lapsed takes its turn back only
    /// where its quest has one free, so late answers never leave more
    /// than [`ASKED_AT_ONCE`] of its files asked at once.
    #[test]
    fn a_late_piece_waits_for_a_turn_when_none_is_free() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let big = "attachments/00-big.md";
        let length = usize::try_from(2 * PIECE).expect("a size");
        skiff.write("README.md", "# Many\n");
        skiff.write(big, &"x".repeat(length));
        for n in 1..20 {
            skiff.write(&format!("attachments/{n:02}.md"), &format!("note {n}\n"));
        }
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        let key = format!("record/{big}");
        let want = wants
            .into_iter()
            .find(|say| matches!(say, Say::Want { file, .. } if *file == key))
            .expect("the big file is among the first asked");
        let first = near.hear(want).expect("skiff answers");
        assert!(
            matches!(first.as_slice(), [Say::Piece { at: 0, .. }]),
            "it crosses in pieces: {first:?}"
        );

        // Its ask lapses, and the next of the quest's take every turn.
        let next = far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert_eq!(asked(&next).len(), ASKED_AT_ONCE, "the next few: {next:?}");
        let said = first
            .into_iter()
            .flat_map(|piece| far.hear(piece).expect("kestrel hears the late piece"))
            .collect::<Vec<_>>();
        assert!(asked(&said).is_empty(), "no turn is free for it: {said:?}");
        assert_eq!(
            far.asked_of(QUEST),
            ASKED_AT_ONCE,
            "the quest keeps to its turns"
        );
        assert!(
            far.to_want
                .get(QUEST)
                .is_some_and(|queued| queued.contains(&key)),
            "it waits for its turn"
        );
    }

    /// A quest withheld from the other end takes no turn while it is, and
    /// takes its turns again once the hold lifts.
    #[test]
    fn a_quest_withheld_takes_no_turn() {
        let top = "QEST-20261007-WCJQSG";
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (mut near, readme, _, _) = told_of_a_changed_parent(&kestrel, &skiff, top);
        near.wanted.clear();
        near.to_want
            .insert(top.to_owned(), BTreeSet::from([readme.to_owned()]));

        near.withhold_above(true);
        let held = near.ask_in_turn_at(Instant::now());
        assert!(
            asked(&held).is_empty(),
            "nothing is asked while withheld: {held:?}"
        );
        near.withhold_above(false);
        let lifted = near.ask_in_turn_at(Instant::now());
        assert_eq!(asked(&lifted), [(top, readme)], "asked once the hold lifts");
    }

    #[test]
    fn a_journey_written_on_both_ends_keeps_both_entries() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("JOURNEY.md", "# Journey\n\n- **2026-10-26**: began\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);

        skiff.write(
            "JOURNEY.md",
            "# Journey\n\n- **2026-10-27**: here\n- **2026-10-26**: began\n",
        );
        kestrel.write(
            "JOURNEY.md",
            "# Journey\n\n- **2026-10-27**: there\n- **2026-10-26**: began\n",
        );
        talk(&mut near, &mut far);

        let journey = skiff.read("JOURNEY.md").expect("a journey");
        assert!(
            journey.contains("here") && journey.contains("there") && journey.contains("began"),
            "both entries and the old one are kept: {journey}"
        );
        assert_eq!(
            kestrel.read("JOURNEY.md"),
            Some(journey),
            "both ends hold the same"
        );
    }

    #[test]
    fn a_readme_written_on_both_ends_keeps_each_machines_sessions() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let session = |id: &str, machine: &str| {
            format!("  - id: {id}\n    status: active\n    process:\n      hostId: {machine}\n")
        };
        let readme = |sessions: &str| {
            format!("---\nid: {QUEST}\nupdated: 2026-12-03\nsessions:\n{sessions}---\n# A Quest\n")
        };
        skiff.write("README.md", &readme(&session("old", "kestrel")));
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);

        // kestrel detaches its old session; skiff starts one of its own.
        kestrel.write("README.md", &readme(&session("there", "kestrel")));
        skiff.write(
            "README.md",
            &readme(&[session("old", "kestrel"), session("here", "skiff")].concat()),
        );
        talk(&mut near, &mut far);

        let joined = kestrel.read("README.md").expect("a README");
        assert_eq!(
            joined,
            readme(&[session("there", "kestrel"), session("here", "skiff")].concat()),
            "each machine's sessions stand, and the detach stays"
        );
        assert_eq!(
            skiff.read("README.md"),
            Some(joined),
            "both ends hold the same"
        );
        let beside = |machine: &Machine| {
            fs::read_dir(machine.places.quests.join(QUEST))
                .expect("a folder")
                .filter_map(Result::ok)
                .any(|entry| entry.file_name().to_string_lossy().contains(".from-"))
        };
        assert!(
            !beside(&kestrel) && !beside(&skiff),
            "no copy is put beside"
        );
    }

    #[test]
    fn a_document_written_on_both_ends_keeps_the_others_beside_and_says_so() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let plan = "plans/PLAN-20261026-IZH11J.md";
        skiff.write(plan, "one\n");
        skiff.write(
            "README.md",
            "---\nid: QEST-20261013-4UHC5Q\nparent: QEST-20261007-WCJQSG\n---\n",
        );
        for machine in [&skiff, &kestrel] {
            let above = machine.places.quests.join("QEST-20261007-WCJQSG");
            fs::create_dir_all(&above).expect("made");
            fs::write(above.join("README.md"), "---\nparent: null\n---\n").expect("written");
        }
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);

        // skiff's names a place in its home, which its copy beside
        // names in kestrel's.
        let at = |machine: &Machine| format!("cwd: {}/src\n", machine.places.home.display());
        skiff.write(plan, &at(&skiff));
        kestrel.write(plan, "there\n");
        talk(&mut near, &mut far);

        // kestrel sorts first, so it settles: its own stands, and
        // skiff's is beside it, on its disk alone.
        assert_eq!(
            kestrel.read(plan).as_deref(),
            Some("there\n"),
            "the settler's stands"
        );
        assert_eq!(
            skiff.read(plan).as_deref(),
            Some("there\n"),
            "and both ends hold it"
        );
        assert_eq!(
            kestrel.read(&theirs_beside(plan, "skiff")),
            Some(at(&kestrel)),
            "the other's is kept beside it, naming places as this machine does"
        );
        assert_eq!(
            skiff.read(&theirs_beside(plan, "skiff")),
            None,
            "and never crosses back"
        );
        let told = far.findings();
        assert_eq!(told.len(), 1, "the settler tells of it once: {told:?}");
        assert_eq!(
            (
                told[0].from.as_str(),
                told[0].groups[0].as_str(),
                told[0].intent
            ),
            (
                "mycelium@kestrel",
                "quest.wcjqsg.4uhc5q",
                Some(Intent::Finding)
            ),
            "as a finding to the quest's whole group"
        );
        assert!(
            told[0].text.contains(&theirs_beside(plan, "skiff")),
            "naming where the other's is: {}",
            told[0].text
        );
        assert!(near.findings().is_empty(), "the other end tells nothing");

        // The settler's copy only goes on from the other's, which is
        // then behind it and not apart from it: a day's journal one end
        // keeps adding to, shared to a room that held what it was, had
        // a copy put beside and the quest's sessions told for every
        // share. The settler's stands, said newer, and the other takes it.
        let longer = "there\nmore\nyet\n";
        kestrel.write(plan, longer);
        skiff.write(plan, "there\nmore\n");
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            (kestrel.read(plan).as_deref(), skiff.read(plan).as_deref()),
            (Some(longer), Some(longer)),
            "the settler's longer copy stands and reaches the other end"
        );
        assert_eq!(
            kestrel.read(&format!("{}.2", theirs_beside(plan, "skiff"))),
            None,
            "the other's, which only begins the settler's, isn't put beside"
        );
        let told = (far.findings(), near.findings());
        assert_eq!(told, (Vec::new(), Vec::new()), "nor told of as apart");
        assert_eq!(
            kestrel.read(&theirs_beside(plan, "skiff")),
            Some(at(&kestrel)),
            "and the earlier copy beside is left as it is"
        );
    }

    // The other way about: the settler's copy is the one that only
    // begins the other's, so it takes the other's, and takes what the
    // other adds to it after as well.
    #[test]
    fn a_settlers_copy_that_only_begins_the_other_nodes_takes_it() {
        const DAY: &str = "attachments/journey/2026-12-05-from-skiff.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        skiff.write(DAY, "one\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);

        // Written on both, so apart: kestrel, which settles, holds
        // what skiff's begins with.
        kestrel.write(DAY, "one\ntwo\n");
        skiff.write(DAY, "one\ntwo\nthree\n");
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        let held = |machine: &Machine| machine.read(DAY);
        assert_eq!(
            (held(&kestrel).as_deref(), held(&skiff).as_deref()),
            (Some("one\ntwo\nthree\n"), Some("one\ntwo\nthree\n")),
            "the longer copy is taken by the end that settles"
        );

        skiff.write(DAY, "one\ntwo\nthree\nfour\n");
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            held(&kestrel).as_deref(),
            Some("one\ntwo\nthree\nfour\n"),
            "and so is what is added to it after"
        );
        assert!(
            none_beside(&kestrel, DAY, "skiff") && none_beside(&skiff, DAY, "kestrel"),
            "with no copy put beside on either end"
        );
        let told = (far.findings(), near.findings());
        assert_eq!(
            told,
            (Vec::new(), Vec::new()),
            "and nothing told of as apart"
        );
    }

    // Our council on the copy that begins the other, 5 December: the
    // settler took the other's longer copy at the version joining both,
    // and the other end, holding those bytes already, kept its own
    // version. A wait on the settler for the quest to reach it then read
    // the file behind for good, and the other end's next change that was
    // no append read as written apart, though the settler wrote nothing
    // since: undone on the end that made it and told as a clash.
    #[test]
    fn a_copy_the_settler_took_is_held_at_one_version_on_both_ends() {
        const DAY: &str = "attachments/journey/2026-12-05-from-skiff.md";
        let key = format!("record/{DAY}");
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        skiff.write(DAY, "one\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        kestrel.write(DAY, "one\ntwo\n");
        skiff.write(DAY, "one\ntwo\nthree\n");
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }

        let ledger = |machine: &Machine| machine.places.ledgers().hold(QUEST).expect("held").ledger;
        let (ours, theirs) = (ledger(&kestrel), ledger(&skiff));
        assert_eq!(
            ours.files[&key].state(),
            theirs.files[&key].state(),
            "the end whose copy was taken holds it at the version it was taken at"
        );
        assert_eq!(
            ours.theirs["skiff"].get(&key),
            Some(&ours.files[&key].state()),
            "and says so, so a wait for the quest to reach it reads the file held"
        );

        // So a change there that is no append is a change to one copy.
        skiff.write(DAY, "one\nTWO\nthree\n");
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        let held = |machine: &Machine| machine.read(DAY);
        assert_eq!(
            (held(&kestrel).as_deref(), held(&skiff).as_deref()),
            (Some("one\nTWO\nthree\n"), Some("one\nTWO\nthree\n")),
            "what the other end then mends within is taken, not undone"
        );
        assert!(
            none_beside(&kestrel, DAY, "skiff") && none_beside(&skiff, DAY, "kestrel"),
            "with no copy put beside on either end"
        );
        let told = (far.findings(), near.findings());
        assert_eq!(told, (Vec::new(), Vec::new()), "and nothing told");
    }

    // A README merges only where its sessions and trees alone differ, so
    // one a node added a line to went beside the settler's earlier copy,
    // told as written apart, as no other file whose one copy begins the
    // other does.
    #[test]
    fn a_nodes_readme_that_only_goes_on_from_the_settlers_is_taken() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        kestrel.write("README.md", "# Shared\n\nA note.\n");
        skiff.write("README.md", "# Shared\n\nA note.\n\nAnd one more.\n");
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }

        let longer = Some("# Shared\n\nA note.\n\nAnd one more.\n");
        let held = |machine: &Machine| machine.read("README.md");
        assert_eq!(
            (held(&kestrel).as_deref(), held(&skiff).as_deref()),
            (longer, longer),
            "the longer README is taken by the end that settles"
        );
        assert!(
            none_beside(&kestrel, "README.md", "skiff"),
            "with no copy put beside it"
        );
        let told = (far.findings(), near.findings());
        assert_eq!(told, (Vec::new(), Vec::new()), "and nothing told");
    }

    #[test]
    fn a_document_kept_beside_is_told_of_escaped() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write(
            "README.md",
            "---\nid: QEST-20261013-4UHC5Q\nparent: QEST-20261007-WCJQSG\n---\n",
        );
        for machine in [&skiff, &kestrel] {
            let above = machine.places.quests.join("QEST-20261007-WCJQSG");
            fs::create_dir_all(&above).expect("made");
            fs::write(above.join("README.md"), "---\nparent: null\n---\n").expect("written");
        }
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);

        // The key is the other end's, and its words reach the quest's
        // sessions.
        far.kept_beside(QUEST, "plans/a\nb\u{202e}.md", "plans/beside.md");
        let told = far.findings();
        assert_eq!(told.len(), 1, "told once: {told:?}");
        assert!(
            !told[0].text.contains('\n') && !told[0].text.contains('\u{202e}'),
            "nothing the other end named starts a line or turns the text: {:?}",
            told[0].text
        );
        assert!(
            told[0].text.contains("plans/a\\nb\\u{202e}.md"),
            "the key is named escaped: {}",
            told[0].text
        );
    }

    #[test]
    fn a_deletion_crosses() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("attachments/map.md", "map\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert!(
            kestrel.read("attachments/map.md").is_some(),
            "the attachment crossed"
        );

        fs::remove_file(skiff.places.quests.join(QUEST).join("attachments/map.md"))
            .expect("removed");
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("attachments/map.md"),
            None,
            "and its removal did"
        );
    }

    #[test]
    fn only_the_scratch_folders_named_cross_and_the_far_ends_own_moves_aside() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let scratch = |machine: &Machine, path: &str| machine.places.scratch.join(QUEST).join(path);
        let put = |machine: &Machine, path: &str, text: &str| {
            let path = scratch(machine, path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::write(path, text).expect("written");
        };
        skiff.write("README.md", "# Shared\n");
        put(&skiff, "notes/plan.md", "notes\n");
        put(&skiff, "notes/runs/one.json", "{}\n");
        put(&skiff, "hub-home/big.bin", "bulk\n");
        put(&skiff, "tmp/session.log", "a session's own\n");
        put(&kestrel, "notes/old.md", "the Mac's own notes\n");
        share(&skiff, QUEST);
        skiff
            .places
            .name_scratch(QUEST, "notes")
            .expect("notes named");

        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        let read = |machine: &Machine, path: &str| fs::read_to_string(scratch(machine, path)).ok();
        assert_eq!(
            read(&kestrel, "notes/plan.md").as_deref(),
            Some("notes\n"),
            "the named folder crossed"
        );
        assert_eq!(
            read(&kestrel, "notes/runs/one.json").as_deref(),
            Some("{}\n"),
            "with what is in it"
        );
        assert_eq!(
            read(&kestrel, "notes/old.md"),
            None,
            "the far end's own folder moved aside"
        );
        let aside = fs::read_dir(kestrel.places.state.join("before-share"))
            .expect("something moved aside")
            .map(|entry| entry.expect("an entry").path())
            .find(|at| at.join(QUEST).join("scratch/notes/old.md").exists());
        assert!(aside.is_some(), "where nothing is lost");
        for path in ["hub-home/big.bin", "tmp/session.log"] {
            assert_eq!(read(&kestrel, path), None, "{path} stayed home");
        }

        // The Mac's look walks its notes once, and watches them from then.
        put(&kestrel, "notes/plan.md", "notes, from the Mac\n");
        talk(&mut near, &mut far);
        assert_eq!(
            read(&skiff, "notes/plan.md").as_deref(),
            Some("notes, from the Mac\n"),
            "and a change crosses back"
        );
        put(&kestrel, "notes/runs/two.json", "[]\n");
        assert!(
            far.watch.wait(HEARD_WITHIN),
            "the Mac's watch hears its notes change"
        );
        talk(&mut near, &mut far);
        assert_eq!(
            read(&skiff, "notes/runs/two.json").as_deref(),
            Some("[]\n"),
            "so what the watch heard crosses too"
        );

        put(&skiff, "bench/run.csv", "1,2\n");
        skiff
            .places
            .name_scratch(QUEST, "bench")
            .expect("bench named");
        talk(&mut near, &mut far);
        assert_eq!(
            read(&kestrel, "bench/run.csv").as_deref(),
            Some("1,2\n"),
            "a folder named once the quest is shared crosses too"
        );
    }

    #[test]
    fn a_change_found_while_hearing_the_other_end_is_still_said() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("attachments/a.md", "a\n");
        skiff.write("attachments/b.md", "b\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);

        // Skiff writes a.md, but hears of the Mac's b.md before it looks.
        skiff.write("attachments/a.md", "a, again\n");
        kestrel.write("attachments/b.md", "b, from the Mac\n");
        for say in far.look().expect("kestrel looks") {
            for answer in near.hear(say).expect("skiff hears") {
                for file in far.hear(answer).expect("kestrel hears") {
                    near.hear(file).expect("skiff hears");
                }
            }
        }
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("attachments/a.md").as_deref(),
            Some("a, again\n"),
            "skiff's change, found while it heard the Mac, still crossed"
        );
        assert_eq!(
            skiff.read("attachments/b.md").as_deref(),
            Some("b, from the Mac\n"),
            "as the Mac's did"
        );
    }

    // On 27 November 2026 every turn of asked files lapsed on the tunnels
    // to cloud machines, which carried 26 KB a second at their slowest,
    // since a turn of 1 MiB pieces couldn't cross in the wait. A turn, as
    // base64, crosses there in half the wait, or the next one lapses too.
    // At most a turn of pieces, less one, of a lone file asked ahead and
    // a turn of the files asked after it are in flight at once.
    #[test]
    fn a_turn_of_pieces_crosses_the_slowest_link_in_half_its_wait() {
        const SLOWEST: u64 = 26_000;
        let turn = PIECE * u64::try_from(2 * ASKED_AT_ONCE - 1).expect("few") * 4 / 3;
        assert!(
            turn / SLOWEST < ANSWERED_WITHIN.as_secs() / 2,
            "a turn of {turn} bytes takes {} s of a {} s wait",
            turn / SLOWEST,
            ANSWERED_WITHIN.as_secs()
        );
    }

    /// What crossed as skiff's large files went to kestrel: each piece's
    /// file and offset in the order sent, how many round trips it took,
    /// and the most pieces kestrel asked for in one trip, which is how
    /// many it kept in flight.
    struct Crossing {
        pieces: Vec<(String, u64)>,
        trips: u64,
        most_asked: usize,
    }

    /// Each file's bytes as skiff wrote them, beside what kestrel landed.
    type Landed = Vec<(Vec<u8>, Vec<u8>)>;

    /// Writes each of `names` to skiff's bench scratch, `count` pieces
    /// long, shares the quest, and crosses it to kestrel, a trip at a
    /// time, answering each with the bytes of each name.
    fn crossing(names: &[&str], count: u64) -> (Crossing, Landed) {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let at = |machine: &Machine, name: &str| {
            machine.places.scratch.join(QUEST).join("bench").join(name)
        };
        let bytes: Vec<u8> = (0..=u8::MAX)
            .cycle()
            .take(usize::try_from(count * PIECE).expect("a size"))
            .collect();
        fs::create_dir_all(at(&skiff, "")).expect("made");
        for name in names {
            fs::write(at(&skiff, name), &bytes).expect("written");
        }
        share(&skiff, QUEST);
        skiff
            .places
            .name_scratch(QUEST, "bench")
            .expect("bench named");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));

        let mut to_far = near.look().expect("skiff looks");
        far.look().expect("kestrel looks");
        let mut crossed = Crossing {
            pieces: Vec::new(),
            trips: 0,
            most_asked: 0,
        };
        for _ in 0..200 {
            let mut to_near = Vec::new();
            for say in to_far.drain(..) {
                if let Say::Piece { file, at, .. } = &say {
                    crossed.pieces.push((file.clone(), *at));
                }
                to_near.extend(far.hear(say).expect("kestrel hears"));
            }
            let asked = to_near
                .iter()
                .filter(|say| matches!(say, Say::Want { at: Some(_), .. }))
                .count();
            crossed.most_asked = crossed.most_asked.max(asked);
            for say in to_near {
                to_far.extend(near.hear(say).expect("skiff hears"));
            }
            if to_far.is_empty() {
                break;
            }
            crossed.trips += 1;
        }
        let landed = names
            .iter()
            .map(|name| {
                let landed = fs::read(at(&kestrel, name)).expect("it crossed");
                (bytes.clone(), landed)
            })
            .collect();
        (crossed, landed)
    }

    /// A lone large file keeps its quest's free turns of pieces asked at
    /// once, so it crosses a turn of pieces to a round trip rather than
    /// one, each piece once and in order.
    #[test]
    fn a_lone_large_file_crosses_many_pieces_to_a_round_trip() {
        let count = 3 * u64::try_from(ASKED_AT_ONCE).expect("few");
        let (crossed, landed) = crossing(&["run.bin"], count);

        let each: Vec<u64> = (0..count).map(|piece| piece * PIECE).collect();
        let sent: Vec<u64> = crossed.pieces.iter().map(|(_, at)| *at).collect();
        assert_eq!(sent, each, "each piece crossed once, in order");
        assert_eq!(
            crossed.most_asked, ASKED_AT_ONCE,
            "a turn of pieces was kept in flight"
        );
        assert!(
            crossed.trips <= count / 2,
            "{count} pieces crossed in {} round trips, not one a trip",
            crossed.trips
        );
        assert!(
            landed.iter().all(|(sent, landed)| sent == landed),
            "and landed whole"
        );
    }

    /// A crossing that ended with no whole file, its ask taken back,
    /// holds none of its quest's turns, and one begun again counts
    /// nothing it asked before; a piece longer than this end's keeps one
    /// in flight.
    #[test]
    fn only_a_crossing_still_asked_holds_turns_of_pieces() {
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        let mut far = kestrel.exchange(&skiff);
        let gone = (QUEST.to_owned(), "bench/gone.bin".to_owned());
        let lone = (QUEST.to_owned(), "bench/lone.bin".to_owned());
        far.ahead.insert(gone, 8);
        far.wanted.insert(lone.clone(), Instant::now());
        let turn = u64::try_from(ASKED_AT_ONCE).expect("few");

        assert_eq!(
            far.ahead_of(&lone, (0, PIECE), false),
            turn,
            "a crossing no longer asked took a turn"
        );
        assert_eq!(
            far.ahead_of(&lone, (0, PIECE), false),
            turn,
            "a crossing begun again counted its own pieces"
        );
        assert_eq!(
            far.ahead_of(&lone, (0, 2 * PIECE), false),
            1,
            "an older end's longer pieces were asked ahead"
        );
    }

    /// Pieces asked ahead take their quest's turns, so a quest of several
    /// large files keeps no more pieces in flight than one of a single
    /// file, and each still crosses whole.
    #[test]
    fn several_large_files_keep_a_turn_of_pieces_between_them() {
        let names = ["a.bin", "b.bin", "c.bin"];
        let (crossed, landed) = crossing(&names, 6);

        assert!(
            crossed.most_asked <= ASKED_AT_ONCE,
            "{} pieces were asked in one trip, past a turn's {ASKED_AT_ONCE}",
            crossed.most_asked
        );
        for name in names {
            let sent: Vec<u64> = crossed
                .pieces
                .iter()
                .filter(|(file, _)| file.ends_with(name))
                .map(|(_, at)| *at)
                .collect();
            let each: Vec<u64> = (0..6).map(|piece| piece * PIECE).collect();
            assert_eq!(sent, each, "each piece of {name} crossed once, in order");
        }
        assert!(
            landed.iter().all(|(sent, landed)| sent == landed),
            "and each landed whole"
        );
    }

    /// A large file's first piece takes no more of its quest's turns than
    /// are free, so a quest whose turns are all asked keeps one piece of
    /// it in flight, and the link carries no more than it did.
    #[test]
    fn a_large_file_among_many_keeps_one_piece_asked() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let big = "attachments/00-big.md";
        let length = usize::try_from(4 * PIECE).expect("a size");
        skiff.write("README.md", "# Many\n");
        skiff.write(big, &"x".repeat(length));
        for n in 1..20 {
            skiff.write(&format!("attachments/{n:02}.md"), &format!("note {n}\n"));
        }
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        assert_eq!(far.asked_of(QUEST), ASKED_AT_ONCE, "every turn is asked");
        let key = format!("record/{big}");
        let want = wants
            .into_iter()
            .find(|say| matches!(say, Say::Want { file, .. } if *file == key))
            .expect("the big file is among the first asked");
        let said: Vec<Say> = near
            .hear(want)
            .expect("skiff answers")
            .into_iter()
            .flat_map(|piece| far.hear(piece).expect("kestrel hears the piece"))
            .collect();
        assert!(
            matches!(said.as_slice(), [Say::Want { at: Some(at), .. }] if *at == PIECE),
            "only the next piece is asked: {said:?}"
        );
    }

    #[test]
    fn a_large_file_crosses_a_piece_to_a_frame() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let at = |machine: &Machine| machine.places.scratch.join(QUEST).join("bench/run.bin");
        let bytes: Vec<u8> = (0..=u8::MAX)
            .cycle()
            .take(usize::try_from(2 * PIECE + PIECE / 2).expect("a size"))
            .collect();
        fs::create_dir_all(at(&skiff).parent().expect("a folder")).expect("made");
        fs::write(at(&skiff), &bytes).expect("written");
        share(&skiff, QUEST);
        skiff
            .places
            .name_scratch(QUEST, "bench")
            .expect("bench named");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));

        // Passed by hand, to see each frame: what skiff sends for each
        // thing kestrel asks.
        let mut to_far = near.look().expect("skiff looks");
        far.look().expect("kestrel looks");
        let mut pieces = Vec::new();
        for _ in 0..20 {
            let mut to_near = Vec::new();
            for say in to_far.drain(..) {
                if let Say::Piece { at, body, .. } = &say {
                    pieces.push((*at, STANDARD.decode(body).expect("base64").len()));
                }
                assert!(
                    !matches!(&say, Say::File { file, .. } if file.ends_with("run.bin")),
                    "the large file never crosses in one frame"
                );
                to_near.extend(far.hear(say).expect("kestrel hears"));
            }
            for say in to_near {
                to_far.extend(near.hear(say).expect("skiff hears"));
            }
            if to_far.is_empty() {
                break;
            }
        }
        let piece = usize::try_from(PIECE).expect("a size");
        assert_eq!(
            pieces,
            [(0, piece), (PIECE, piece), (2 * PIECE, piece / 2)],
            "it crossed in three pieces, in order"
        );
        assert!(
            fs::read(at(&kestrel)).expect("it crossed") == bytes,
            "and landed whole"
        );
        assert!(
            matches!(
                near.hear(Say::Want {
                    quest: QUEST.to_owned(),
                    file: "scratch/bench/run.bin".to_owned(),
                    at: None,
                })
                .expect("skiff hears")
                .as_slice(),
                [Say::File { body: Some(_), .. }]
            ),
            "an end older than pieces, naming no offset, is sent it whole"
        );
    }

    /// Skiff, sharing [`QUEST`] with each of `names` an attachment of
    /// `pieces` whole pieces, and kestrel, which holds none of it.
    fn large_between(names: &[&str], pieces: u64) -> (Machine, Machine) {
        let skiff = Machine::new("skiff");
        skiff.write("README.md", "# Large\n");
        for name in names {
            write_large(&skiff, name, &patterned(pieces, 0));
        }
        share(&skiff, QUEST);
        (skiff, Machine::new("kestrel"))
    }

    /// `pieces` whole pieces of bytes in which no two pieces are alike,
    /// so one laid out of its place makes another file, and other bytes
    /// for each `salt`.
    fn patterned(pieces: u64, salt: u8) -> Vec<u8> {
        let length = usize::try_from(pieces * PIECE).expect("a size");
        (0..251_u8)
            .cycle()
            .map(|byte| byte ^ salt)
            .take(length)
            .collect()
    }

    /// Where `machine` keeps [`QUEST`]'s attachment `name`.
    fn large_at(machine: &Machine, name: &str) -> PathBuf {
        let attachments = machine.places.quests.join(QUEST).join("attachments");
        attachments.join(name)
    }

    /// Writes `bytes` as [`QUEST`]'s attachment `name` on `skiff`.
    fn write_large(skiff: &Machine, name: &str, bytes: &[u8]) {
        let file = large_at(skiff, name);
        fs::create_dir_all(file.parent().expect("a folder")).expect("made");
        fs::write(file, bytes).expect("written");
    }

    /// A link between the two made anew: each end's part in it, and
    /// what kestrel asks on hearing skiff's first look.
    fn linked_anew(skiff: &Machine, kestrel: &Machine) -> (Exchange, Exchange, Vec<Say>) {
        let (mut near, mut far) = (skiff.exchange(kestrel), kestrel.exchange(skiff));
        near.watch.hear_anything();
        far.look().expect("kestrel looks");
        let mut asks = Vec::new();
        for say in near.look().expect("skiff looks") {
            asks.extend(far.hear(say).expect("kestrel hears"));
        }
        (near, far, asks)
    }

    /// Where in each attachment `asks` ask from, by its name.
    fn asked_from(asks: &[Say]) -> Vec<(&str, u64)> {
        asks.iter()
            .filter_map(|say| match say {
                Say::Want {
                    file, at: Some(at), ..
                } => Some((file.strip_prefix("record/attachments/")?, *at)),
                _ => None,
            })
            .collect()
    }

    /// Answers `asks`, and what kestrel says to each answer, in the
    /// order said, until `most` pieces crossed or nothing is left to
    /// answer, as a link that falls then leaves it. Answers where each
    /// piece sent starts in its file.
    fn pieces_crossed(
        link: (&mut Exchange, &mut Exchange),
        asks: Vec<Say>,
        most: usize,
    ) -> Vec<u64> {
        let (near, far) = link;
        let mut asks: std::collections::VecDeque<Say> = asks.into();
        let mut pieces = Vec::new();
        for _ in 0..500 {
            let Some(ask) = asks.pop_front().filter(|_| pieces.len() < most) else {
                break;
            };
            for say in near.hear(ask).expect("skiff hears") {
                if let Say::Piece { at, .. } = &say {
                    pieces.push(*at);
                }
                asks.extend(far.hear(say).expect("kestrel hears"));
            }
        }
        pieces
    }

    /// What kestrel has staged of skiff's attachment `name`.
    fn staged_of(kestrel: &Machine, name: &str) -> PathBuf {
        let file = Pieces::name_of(QUEST, &format!("record/attachments/{name}"));
        let is_its = |path: &PathBuf| {
            let staged = path.file_name().map(|staged| staged.to_string_lossy());
            staged.is_some_and(|staged| staged.starts_with(&file))
        };
        let folder = kestrel.places.state.join("pieces").join("skiff");
        let staged = fs::read_dir(folder).expect("pieces are staged");
        let mut staged = staged.flatten().map(|entry| entry.path());
        staged.find(is_its).expect("pieces of it are staged")
    }

    // A link made again cleared what the one before had staged of a
    // file and asked it from its start, so a file that took longer to
    // cross than its link stood never crossed, however often the link
    // was made. What a link leaves staged is asked on from where it
    // stopped, under the hash it was staged under.
    #[test]
    fn a_link_made_again_asks_a_file_on_from_where_the_last_left_it() {
        let (skiff, kestrel) = large_between(&["large.bin"], 6);
        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        let crossed = pieces_crossed((&mut near, &mut far), asks, 2);
        assert_eq!(crossed, [0, PIECE], "two pieces cross as the link falls");
        drop((near, far));

        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        assert_eq!(
            asked_from(&asks),
            [("large.bin", 2 * PIECE)],
            "made again, the link asks it on from the third piece"
        );
        let crossed = pieces_crossed((&mut near, &mut far), asks, usize::MAX);
        assert_eq!(
            crossed,
            [2, 3, 4, 5].map(|piece| piece * PIECE),
            "only the rest of it crosses"
        );
        assert!(
            fs::read(large_at(&kestrel, "large.bin")).expect("it crossed") == patterned(6, 0),
            "and it lands whole"
        );
    }

    // One asked on keeps its quest's free turns of pieces asked at
    // once, as one asked from its start does: a piece to a round trip
    // is what left large files uncrossed on 29 November.
    #[test]
    fn a_file_asked_on_keeps_a_turn_of_pieces_asked_at_once() {
        let (skiff, kestrel) = large_between(&["large.bin"], 12);
        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        pieces_crossed((&mut near, &mut far), asks, 2);
        drop((near, far));

        let (mut near, mut far, mut asks) = linked_anew(&skiff, &kestrel);
        let on = asks.pop().expect("the file is asked");
        let next: Vec<Say> = near
            .hear(on)
            .expect("skiff answers")
            .into_iter()
            .flat_map(|piece| far.hear(piece).expect("kestrel hears the piece"))
            .collect();
        let ahead: Vec<u64> = (3..11).map(|piece| piece * PIECE).collect();
        assert_eq!(
            asked_from(&next),
            ahead
                .iter()
                .map(|at| ("large.bin", *at))
                .collect::<Vec<_>>(),
            "its first piece asks the next eight at once"
        );
        let crossed = pieces_crossed((&mut near, &mut far), next, usize::MAX);
        assert_eq!(
            crossed,
            (3..12).map(|piece| piece * PIECE).collect::<Vec<_>>(),
            "each piece after crosses once, past those first asked at once"
        );
        assert!(
            fs::read(large_at(&kestrel, "large.bin")).expect("it crossed") == patterned(12, 0),
            "and it lands whole"
        );
    }

    // What is asked on is what the other end still says under the hash
    // the pieces were staged under, written within a day: one that
    // changed since is another file, and one a day old may be of a
    // quest its machine stopped sharing, whose pieces would else stay
    // for good, so it goes whether it is asked again or not, as does
    // what isn't a file's pieces. One dated ahead of now was staged
    // before a clock was set back, and is as fresh as one as far
    // behind. Council 000106: nothing held the day from below, one
    // dated years ahead stayed for years, and a folder among the
    // staged, which no removal of a file takes, had every file asked
    // from its start at every link.
    #[test]
    fn only_a_file_still_said_as_it_was_staged_within_a_day_is_asked_on() {
        let names = [
            "ahead.bin",
            "changed.bin",
            "far.bin",
            "fresh.bin",
            "near.bin",
            "old.bin",
        ];
        let (skiff, kestrel) = large_between(&names, 3);
        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        let crossed = pieces_crossed((&mut near, &mut far), asks, 6);
        assert_eq!(crossed, [0; 6], "a piece of each crosses");
        drop((near, far));
        write_large(&skiff, "changed.bin", &patterned(4, 1));
        let hour = Duration::from_secs(60 * 60);
        let dated = |staged: &Path, at: std::time::SystemTime| {
            let staged = fs::File::options().append(true).open(staged);
            staged.expect("opened").set_modified(at).expect("dated");
        };
        let now = std::time::SystemTime::now();
        let old = staged_of(&kestrel, "old.bin");
        dated(&old, now - 25 * hour);
        dated(&staged_of(&kestrel, "near.bin"), now - 23 * hour);
        dated(&staged_of(&kestrel, "ahead.bin"), now + hour);
        dated(&staged_of(&kestrel, "far.bin"), now + 25 * hour);
        // What was staged of a quest no longer said, and what isn't a
        // file's pieces at all.
        let old_as = old.file_name().expect("a name").to_string_lossy();
        let (_, hash) = old_as.rsplit_once('-').expect("staged under a hash");
        let unsaid = Pieces::name_of("QEST-20261205-UNSAID", "record/README.md");
        let unsaid = old.with_file_name(format!("{unsaid}-{hash}"));
        fs::write(&unsaid, b"staged").expect("staged");
        dated(&unsaid, now - 25 * hour);
        let strays =
            ["stray", "stray-under-no-hash", "a-folder"].map(|name| old.with_file_name(name));
        fs::write(&strays[0], b"stray").expect("written");
        fs::write(&strays[1], b"stray").expect("written");
        fs::create_dir(&strays[2]).expect("made");
        fs::write(strays[2].join("held"), b"held").expect("written");

        let (_near, _far, asks) = linked_anew(&skiff, &kestrel);
        assert_eq!(
            asked_from(&asks),
            [
                ("ahead.bin", PIECE),
                ("changed.bin", 0),
                ("far.bin", 0),
                ("fresh.bin", PIECE),
                ("near.bin", PIECE),
                ("old.bin", 0)
            ],
            "only those that stand as they were staged within a day are asked on"
        );
        assert!(
            !unsaid.exists() && strays.iter().all(|stray| !stray.exists()),
            "what is a day old goes unasked, as does what isn't a file's pieces"
        );
        let folder = kestrel.places.state.join("pieces").join("skiff");
        let staged = fs::read_dir(folder).expect("staged").count();
        assert_eq!(staged, 3, "and nothing of the other three is left staged");
    }

    // Council 000109: an entry that couldn't be removed was said to
    // be passed over, and nothing held it: failing the whole reading
    // of what was staged, it had every file asked from its start at
    // every link, as the folder council 000106 found did. A folder
    // under a file's own staged name is no file's pieces either.
    #[test]
    fn a_staged_entry_that_cant_be_removed_costs_the_others_nothing() {
        use std::os::unix::fs::PermissionsExt;

        let (skiff, kestrel) = large_between(&["folder.bin", "fresh.bin"], 3);
        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        let crossed = pieces_crossed((&mut near, &mut far), asks, 2);
        assert_eq!(crossed, [0; 2], "a piece of each crosses");
        drop((near, far));
        let named = staged_of(&kestrel, "folder.bin");
        fs::remove_file(&named).expect("removed");
        fs::create_dir(&named).expect("made");
        fs::write(named.join("held"), b"held").expect("written");
        // A stray whose own folder lets nothing be taken out of it.
        let stuck = named.with_file_name("stuck");
        let locked = stuck.join("locked");
        fs::create_dir_all(&locked).expect("made");
        fs::write(locked.join("held"), b"held").expect("written");
        let lock = |mode| {
            fs::set_permissions(&locked, fs::Permissions::from_mode(mode)).expect("set");
        };
        lock(0o555);
        if fs::create_dir(locked.join(".probe")).is_ok() {
            lock(0o755);
            eprintln!("skipped: a folder locked 0o555 is writable here, as it is to root");
            return;
        }

        let before = crate::lines::said().len();
        let (_near, _far, asks) = linked_anew(&skiff, &kestrel);
        lock(0o755);
        assert_eq!(
            asked_from(&asks),
            [("folder.bin", 0), ("fresh.bin", PIECE)],
            "the file beside what can't be removed is asked on all the same"
        );
        assert!(
            stuck.exists() && !named.exists(),
            "what can't be removed is left, and the folder under a file's name goes"
        );
        let said = crate::lines::said();
        let told = |line: &&String| {
            line.contains("couldn't remove") && line.contains(&*stuck.to_string_lossy())
        };
        assert_eq!(
            said[before..].iter().filter(told).count(),
            1,
            "and the log says once what it couldn't remove"
        );
    }

    // Council 000106: the fix rests on a file being asked on once a
    // link, as an ended link asks no more where one of this link's
    // lapsed asks may yet be answered, and no test held it. One whose
    // ask on lapses is begun again from its start when said again.
    #[test]
    fn a_file_asked_on_whose_ask_lapses_is_begun_again_from_its_start() {
        let (skiff, kestrel) = large_between(&["large.bin"], 6);
        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        pieces_crossed((&mut near, &mut far), asks, 2);
        drop((near, far));

        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        far.look().expect("kestrel looks");
        let said = near.look().expect("skiff looks");
        let heard = |far: &mut Exchange, says: &[Say]| -> Vec<Say> {
            let asks = says.iter().cloned().map(|say| far.hear(say));
            asks.flat_map(|asks| asks.expect("kestrel hears")).collect()
        };
        assert_eq!(
            asked_from(&heard(&mut far, &said)),
            [("large.bin", 2 * PIECE)],
            "made again, the link asks it on"
        );
        let holds: Vec<Say> = said
            .into_iter()
            .filter(|say| matches!(say, Say::Holds { .. }))
            .collect();
        assert!(
            far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN)
                .is_empty(),
            "unanswered, its ask lapses, and nothing else is to ask"
        );
        assert_eq!(
            asked_from(&heard(&mut far, &holds)),
            [("large.bin", 0)],
            "said again, it is asked from its start"
        );
        let folder = kestrel.places.state.join("pieces").join("skiff");
        let staged = fs::read_dir(folder).expect("staged").count();
        assert_eq!(staged, 0, "and what was staged of it is gone");
    }

    // Council 000106: nor did a test hold that a file begun from its
    // start on this link, by a piece no ask of its turn brought, is
    // asked on no longer: its staging is this link's then, and a
    // piece of it may still be to come.
    #[test]
    fn a_file_left_staged_whose_start_comes_before_its_turn_is_asked_from_its_start() {
        let names = ["0", "1", "2", "3", "4", "5", "6", "7", "8"].map(|at| format!("{at}.bin"));
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (skiff, kestrel) = large_between(&names, 2);
        let whole = patterned(2, 0);
        let hash = content(&whole).hash;
        let folder = kestrel.places.state.join("pieces").join("skiff");
        fs::create_dir_all(&folder).expect("made");
        let piece = usize::try_from(PIECE).expect("a piece fits");
        let key = |name: &str| format!("record/attachments/{name}");
        for name in ["7.bin", "8.bin"] {
            let staged = format!("{}-{hash}", Pieces::name_of(QUEST, &key(name)));
            fs::write(folder.join(staged), &whole[..piece]).expect("staged");
        }

        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        assert_eq!(
            asked_from(&asks),
            names[..7].iter().map(|name| (*name, 0)).collect::<Vec<_>>(),
            "they and the README take the quest's turns, and the two left staged wait"
        );
        let start = near
            .hear(Say::Want {
                quest: QUEST.to_owned(),
                file: key("7.bin"),
                at: Some(0),
            })
            .expect("skiff sends its first piece");
        assert!(
            matches!(start.as_slice(), [Say::Piece { at: 0, .. }]),
            "a first piece: {start:?}"
        );
        for piece in start {
            far.hear(piece).expect("kestrel hears it unasked");
        }
        let next = far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert_eq!(
            asked_from(&next),
            [("7.bin", 0), ("8.bin", PIECE)],
            "in its turn, the one begun on this link is asked from its start"
        );
    }

    // Council 000101: a worker's file is queued by another way than a
    // node's, which asked it on under the hash an earlier link staged
    // whatever the worker said now. One it wrote again was asked from
    // the middle of what it was, its pieces went astray off what was
    // staged, and it crossed only once that had aged out.
    #[test]
    fn a_workers_file_is_asked_on_only_as_the_worker_says_it_now() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("the quest given to write");
        let piece = usize::try_from(PIECE).expect("a piece fits");
        let name = |file: &str| format!("record/attachments/{file}.bin");
        let whole = |fill: u8| vec![fill; 3 * piece];
        let said = |changed: u8| Say::Holds {
            quest: QUEST.to_owned(),
            files: [("changed", changed), ("same", b'0')]
                .map(|(file, fill)| (name(file), holding(&whole(fill))))
                .into(),
        };
        let mut near = skiff.exchange(&tern).for_worker();
        let asks = near.hear(said(b'0')).expect("skiff hears what tern holds");
        assert_eq!(asked_from(&asks), [("changed.bin", 0), ("same.bin", 0)]);
        for file in ["changed", "same"] {
            near.hear(Say::Piece {
                quest: QUEST.to_owned(),
                file: name(file),
                state: holding(&whole(b'0')),
                at: 0,
                len: 3 * PIECE,
                body: STANDARD.encode(&whole(b'0')[..piece]),
                mode: None,
            })
            .expect("a piece of each crosses as the link falls");
        }
        drop(near);
        // And a bound's worth more that the worker doesn't say at once.
        let folder = skiff.places.state.join("pieces").join("tern");
        let later = |nth: usize| format!("later-{nth}");
        for nth in 0..WORKER_CROSSINGS {
            let file = Pieces::name_of(QUEST, &name(&later(nth)));
            let staged = format!("{file}-{}", content(&whole(b'0')).hash);
            fs::write(folder.join(staged), &whole(b'0')[..piece]).expect("staged");
        }

        let mut near = skiff.exchange(&tern).for_worker();
        let asks = near.hear(said(b'1')).expect("skiff hears tern again");
        assert_eq!(
            asked_from(&asks),
            [("changed.bin", 0), ("same.bin", PIECE)],
            "the one it wrote again is asked from its start, the other asked on"
        );

        // Council 000114: at the worker's bound, what an earlier link
        // left that no ask awaits yet goes with the rest, and nothing
        // held that it is then asked from its start, not from where
        // pieces that are gone ended.
        near.hear(Say::Piece {
            quest: QUEST.to_owned(),
            file: name("changed"),
            state: holding(&whole(b'1')),
            at: 0,
            len: 3 * PIECE,
            body: STANDARD.encode(&whole(b'1')[..piece]),
            mode: None,
        })
        .expect("the one written again begins");
        let staged = fs::read_dir(&folder).expect("staged").count();
        assert_eq!(staged, 2, "what was left that no ask awaits goes");
        let files = BTreeMap::from([(name(&later(0)), holding(&whole(b'0')))]);
        let quest = QUEST.to_owned();
        let asks = near.hear(Say::Holds { quest, files });
        assert_eq!(
            asked_from(&asks.expect("skiff hears of one more")),
            [("later-0.bin", 0)],
            "and one of those, said now, is asked from its start"
        );
    }

    // What was staged is taken on trust only until the file is whole:
    // it is hashed then, as any file is, so pieces that weren't the
    // file's are found out and it is asked again from its start.
    #[test]
    fn a_file_asked_on_over_pieces_that_arent_its_own_is_asked_again_whole() {
        let (skiff, kestrel) = large_between(&["large.bin"], 4);
        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        pieces_crossed((&mut near, &mut far), asks, 2);
        drop((near, far));
        let staged = staged_of(&kestrel, "large.bin");
        fs::write(&staged, patterned(2, 1)).expect("spoiled");

        let (mut near, mut far, asks) = linked_anew(&skiff, &kestrel);
        let crossed = pieces_crossed((&mut near, &mut far), asks, usize::MAX);
        assert_eq!(
            crossed,
            [2, 3, 0, 1, 2, 3].map(|piece| piece * PIECE),
            "asked on, it isn't what was said, so it crosses from its start"
        );
        assert!(
            fs::read(large_at(&kestrel, "large.bin")).expect("it crossed") == patterned(4, 0),
            "and lands whole"
        );
    }

    // EBA482F1's 8dd24ec0, ruled by KP0L6A: an ask naming no place in a
    // file had it read, hashed and encoded whole as one line, up to the
    // 512 MiB a file may hold, so no most could be set on a link's line
    // that an honest end didn't pass. Council 000103: refused only once
    // read and hashed it passed all the same, so it is held to be
    // refused unread, and a worker, sent it in pieces, to be refused
    // none.
    #[test]
    fn a_file_past_the_most_sent_whole_is_refused_an_end_older_than_pieces() {
        const BULK: &str = "scratch/bench/bulk.bin";
        let skiff = Machine::new("skiff");
        let (kestrel, tern) = (Machine::new("kestrel"), Machine::new("tern"));
        skiff.write("README.md", "# Shared\n");
        let bench = skiff.places.scratch.join(QUEST).join("bench");
        fs::create_dir_all(&bench).expect("made");
        let sized = |len: u64| {
            fs::File::create(bench.join("bulk.bin"))
                .expect("made")
                .set_len(len)
                .expect("sized");
        };
        sized(WHOLE_MOST + 1);
        skiff
            .places
            .offer(QUEST, &["bench".to_owned()])
            .expect("shared");
        let mut near = skiff.exchange(&kestrel);
        let before = crate::lines::said().len();
        let back = wanted(&mut near, BULK, None);
        assert!(back.is_empty(), "one past the most isn't sent whole");
        assert!(
            wanted(&mut near, BULK, None).is_empty(),
            "nor when asked again"
        );
        let told = refused_whole(before);
        let holds = format!("{BULK} of {QUEST} holds {} bytes", WHOLE_MOST + 1);
        assert!(
            told.len() == 1
                && told[0].contains(&holds)
                && told[0].contains(&format!(
                    "more than the {WHOLE_MOST} a file is sent whole in"
                ))
                && told[0].contains("kestrel asked for it whole")
                && told[0].contains("an end that asks for it in pieces is sent it"),
            "the log says once its size, the most and who is sent it: {told:?}"
        );
        let ledger = skiff.places.ledgers().read(QUEST).expect("its ledger read");
        assert!(
            !ledger.files.contains_key(BULK),
            "refused by its size, it was never read into the ledger"
        );
        assert!(
            matches!(
                wanted(&mut near, BULK, Some(0)).as_slice(),
                [Say::Piece { at: 0, len, .. }] if *len == WHOLE_MOST + 1
            ),
            "an end that asks for it in pieces is sent it"
        );
        // To write and asked by name, so its size withholds it no more.
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut worker = skiff.exchange(&tern).for_worker();
        worker.hear(asks_by_name(BULK)).expect("heard");
        assert!(
            matches!(
                wanted(&mut worker, BULK, None).as_slice(),
                [Say::Piece { at: 0, .. }]
            ),
            "a worker asking for it whole is sent it from its first piece"
        );
        assert_eq!(refused_whole(before).len(), 1, "and is refused none");
        sized(WHOLE_MOST);
        let whole = wanted(&mut near, BULK, None);
        assert!(
            matches!(whole.as_slice(), [Say::File { body: Some(_), .. }]),
            "and one of just the most is still sent whole"
        );
        let line = serde_json::to_string(&whole).expect("written").len();
        assert!(line < 45 << 20, "as a line under 45 MiB: {line} bytes");
        drop(whole);
        sized(WHOLE_MOST + 1);
        assert!(
            wanted(&mut near, BULK, None).is_empty(),
            "grown past the most again, it is refused again"
        );
        assert_eq!(refused_whole(before).len(), 1, "and nothing more is said");
    }

    // Council 000107: a ledger left without the file shows only that
    // nothing was kept of it, so one refused once read and hashed
    // passed all the same. One that can't be read is refused by its
    // size alone, where any read of it would fail the ask.
    #[test]
    fn a_file_past_the_most_is_refused_whole_by_its_size_unread() {
        use std::os::unix::fs::PermissionsExt;

        const BULK: &str = "scratch/bench/bulk.bin";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        let bench = skiff.places.scratch.join(QUEST).join("bench");
        fs::create_dir_all(&bench).expect("made");
        let bulk = bench.join("bulk.bin");
        let made = fs::File::create(&bulk).expect("made");
        made.set_len(WHOLE_MOST + 1).expect("sized");
        drop(made);
        skiff
            .places
            .offer(QUEST, &["bench".to_owned()])
            .expect("shared");
        let mut near = skiff.exchange(&kestrel);
        fs::set_permissions(&bulk, fs::Permissions::from_mode(0o000)).expect("locked");
        if fs::File::open(&bulk).is_ok() {
            eprintln!("skipped: a file locked 0o000 is read here, as it is by root");
            return;
        }
        let before = crate::lines::said().len();
        let back = near.hear(Say::Want {
            quest: QUEST.to_owned(),
            file: BULK.to_owned(),
            at: None,
        });
        assert!(
            matches!(back.as_deref(), Ok([])),
            "refused with no read of it to fail: {back:?}"
        );
        assert_eq!(refused_whole(before).len(), 1, "and the log says so");
    }

    /// The most a file may hold and be sent whole, as PROTOCOL says.
    const WHOLE_MOST: u64 = 32 << 20;

    /// What `near` answers an ask for `file` of the quest from `at`.
    fn wanted(near: &mut Exchange, file: &str, at: Option<u64>) -> Vec<Say> {
        near.hear(Say::Want {
            quest: QUEST.to_owned(),
            file: file.to_owned(),
            at,
        })
        .expect("it hears the file asked")
    }

    /// The lines said since `before` of a file refused whole.
    fn refused_whole(before: usize) -> Vec<String> {
        let said = crate::lines::said();
        let refused = said[before..]
            .iter()
            .filter(|line| line.contains("a file is sent whole in"));
        refused.cloned().collect()
    }

    // Council 000103: a record's text crosses with its home folder
    // marked, so one of the most on disk may cross longer, and is found
    // so only once read. Nothing held that it is refused then.
    #[test]
    fn a_record_past_the_most_only_as_it_crosses_is_not_sent_whole() {
        const JOURNEY: &str = "record/JOURNEY.md";
        let mut skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        // Shorter than the mark that stands for it in text that crosses.
        skiff.places.home = PathBuf::from("/r");
        skiff.write("README.md", "# Shared\n");
        // The home's name and then nothing to the most, so no 32 MiB is
        // written to say it.
        let journey = skiff.places.quests.join(QUEST).join("JOURNEY.md");
        fs::write(&journey, "/r\n").expect("written");
        let journey = fs::File::options().write(true).open(journey);
        let journey = journey.expect("opened");
        journey.set_len(WHOLE_MOST).expect("sized");
        drop(journey);
        skiff.places.offer(QUEST, &[]).expect("shared");
        let mut near = skiff.exchange(&kestrel);
        let before = crate::lines::said().len();
        assert!(
            wanted(&mut near, JOURNEY, None).is_empty(),
            "one longer than the most as it crosses isn't sent whole"
        );
        let told = refused_whole(before);
        let crosses = format!("{JOURNEY} of {QUEST} crosses as {} bytes", WHOLE_MOST + 4);
        assert!(
            told.len() == 1 && told[0].contains(&crosses),
            "and the log says what it crosses as: {told:?}"
        );
        assert!(
            matches!(
                wanted(&mut near, JOURNEY, Some(0)).as_slice(),
                [Say::Piece { at: 0, .. }]
            ),
            "an end that asks for it in pieces is sent it"
        );
    }

    // Council 000110: a worker's ask with no place is whole for a file
    // of 16 MiB or less on disk, and the one refusal it can meet is the
    // one made once the file is read. Nothing held that it meets it.
    #[test]
    fn a_workers_record_past_the_most_as_it_crosses_is_not_sent_whole() {
        const JOURNEY: &str = "record/JOURNEY.md";
        // Each line three bytes on disk and seven as it crosses: under
        // the 16 MiB a worker is sent whole, over the most once read.
        const LINES: usize = 5_000_000;
        let mut skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        skiff.places.home = PathBuf::from("/r");
        skiff.write("README.md", "# Shared\n");
        skiff.write("JOURNEY.md", &"/r\n".repeat(LINES));
        skiff.places.offer(QUEST, &[]).expect("shared");
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut worker = skiff.exchange(&tern).for_worker();
        let before = crate::lines::said().len();
        assert!(
            wanted(&mut worker, JOURNEY, None).is_empty(),
            "a worker asking for it whole isn't sent it whole either"
        );
        let told = refused_whole(before);
        let crosses = format!("{JOURNEY} of {QUEST} crosses as {} bytes", LINES * 7);
        assert!(
            told.len() == 1
                && told[0].contains(&crosses)
                && told[0].contains("tern asked for it whole"),
            "and the log says what it crosses as, and who asked: {told:?}"
        );
        assert!(
            matches!(
                wanted(&mut worker, JOURNEY, Some(0)).as_slice(),
                [Say::Piece { at: 0, .. }]
            ),
            "asking for it in pieces, it is sent it"
        );
    }

    // Council 000103: one line a file, with no most a link, let an end
    // asking for one file under many names fill the log.
    #[test]
    fn the_log_is_told_of_sixteen_files_refused_whole_a_link_at_most() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        let bench = skiff.places.scratch.join(QUEST).join("bench");
        fs::create_dir_all(&bench).expect("made");
        let bulks: Vec<String> = (0..17).map(|nth| format!("bulk-{nth:02}.bin")).collect();
        for bulk in &bulks {
            fs::File::create(bench.join(bulk))
                .expect("made")
                .set_len(WHOLE_MOST + 1)
                .expect("sized");
        }
        skiff
            .places
            .offer(QUEST, &["bench".to_owned()])
            .expect("shared");
        let mut near = skiff.exchange(&kestrel);
        let before = crate::lines::said().len();
        for bulk in bulks.iter().chain(&bulks) {
            let back = wanted(&mut near, &format!("scratch/bench/{bulk}"), None);
            assert!(back.is_empty(), "{bulk} isn't sent whole");
        }
        let told = refused_whole(before);
        assert_eq!(told.len(), 16, "sixteen are said, each once: {told:?}");
        let last = "No more files refused so are said on this link";
        for (line, bulk) in told.iter().zip(&bulks) {
            assert_eq!(
                (line.contains(bulk.as_str()), line.contains(last)),
                (true, bulk == "bulk-15.bin"),
                "each names its file, and the last says no more are said: {line}"
            );
        }
        let mut anew = skiff.exchange(&kestrel);
        let before = crate::lines::said().len();
        let back = wanted(&mut anew, "scratch/bench/bulk-16.bin", None);
        assert!(back.is_empty(), "another link sends it no more whole");
        assert_eq!(refused_whole(before).len(), 1, "and says its own");
    }

    // EBA482F1's 8dd24ec0, ruled by KP0L6A: a quest said anew was one
    // Holds naming every file, a line that grew with the quest, 64 MiB
    // at some 160,000 files, so no most could be set on a link's line
    // that an honest end didn't pass. An end that takes an ended quest
    // up again reads the README out of the Holds it hears, so it is in
    // the first. Council 000104: Holds of a file each passed this as
    // it stood, so the first of the two is held to be filled.
    #[test]
    fn a_quest_is_said_in_holds_of_a_most_length_its_readme_in_the_first() {
        const MOST: usize = 4 << 20;
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        let says = said_of_many(&skiff, &kestrel);
        let holds = holds_among(&says);
        let written: Vec<usize> = holds
            .iter()
            .map(|files| serde_json::to_string(files).expect("written").len())
            .collect();
        assert!(
            written.len() == 2 && written.iter().all(|len| *len <= MOST),
            "over 4 MiB of names are said in two Holds of at most 4 MiB: {written:?}"
        );
        assert!(
            written[0] > MOST - 1024,
            "the first filled to within a file of the most: {written:?}"
        );
        assert!(
            holds[0].contains_key(README),
            "the README is in the first, for an end that takes it up by it"
        );
        let said: usize = holds.iter().map(|files| files.len()).sum();
        let keys: BTreeSet<&String> = holds.iter().flat_map(|files| files.keys()).collect();
        assert_eq!(
            (said, keys.len()),
            (MANY + 1, MANY + 1),
            "and each file is said once"
        );
    }

    // Council 000108 and KP0L6A: a file whose own key and state pass
    // the most was said to go alone, and the README to be in the
    // first, with nothing holding either; and the one file that can be
    // so long, a journey whose version names machines enough, sorts
    // before the README, which put the README in the second.
    #[test]
    fn a_file_longer_than_the_most_is_said_alone_behind_the_readme() {
        const JOURNEY: &str = "record/JOURNEY.md";
        const NOTE: &str = "record/attachments/note.md";
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        skiff.write("README.md", "# Shared\n");
        skiff.write("JOURNEY.md", "began\n");
        skiff.write("attachments/note.md", "a note\n");
        share(&skiff, QUEST);
        // Looked at once, so its ledger holds each file to lengthen one.
        skiff.exchange(&kestrel).look().expect("skiff looks");
        let mut held = skiff.places.ledgers().hold(QUEST).expect("its ledger held");
        let journey = held
            .ledger
            .files
            .get_mut(JOURNEY)
            .expect("its journey held");
        // Five names of a MiB each, so its state alone is past 4 MiB.
        journey.version = (0..5).fold(journey.version.clone(), |version, nth| {
            version.changed_on(&format!("{nth}{}", "m".repeat(1 << 20)))
        });
        held.keep().expect("kept");
        drop(held);
        let keys_of = |says: &[Say]| -> Vec<Vec<String>> {
            let holds = holds_among(says).into_iter();
            holds.map(|files| files.keys().cloned().collect()).collect()
        };

        let mut near = skiff.exchange(&kestrel);
        let anew = near.look().expect("skiff looks");
        assert_eq!(
            keys_of(&anew),
            [[README], [JOURNEY], [NOTE]],
            "the README first, the long one alone behind it, and none empty"
        );
        skiff.write("JOURNEY.md", "began\nwent on\n");
        // Found whether or not the watcher has told of the write yet.
        near.watch.hear_anything();
        let after = near.look().expect("skiff looks");
        assert_eq!(
            keys_of(&after),
            [[JOURNEY]],
            "changed, it is said alone again, with no empty Holds before it"
        );
    }

    /// How many files [`said_of_many`] writes beside the README.
    const MANY: usize = 5600;

    /// What skiff's first look says to `kestrel` of the quest, shared
    /// with [`MANY`] files under its attachments. Their names are long
    /// so that few files make a long Holds, over 4 MiB of keys and
    /// states in all, and no path is past the 1,024 bytes a Mac takes.
    fn said_of_many(skiff: &Machine, kestrel: &Machine) -> Vec<Say> {
        skiff.write("README.md", "# Shared\n");
        let long = "d".repeat(180);
        let deep = format!("attachments/{}", [long.as_str(); 3].join("/"));
        let folder = skiff.places.quests.join(QUEST).join(&deep);
        fs::create_dir_all(&folder).expect("made");
        (0..MANY).for_each(|at| {
            let name = format!("{at:04}-{}", "f".repeat(175));
            fs::write(folder.join(name), b"x").expect("written");
        });
        share(skiff, QUEST);
        skiff.exchange(kestrel).look().expect("skiff looks")
    }

    /// The files of each Holds of the quest among `says`, in order.
    fn holds_among(says: &[Say]) -> Vec<&BTreeMap<String, State>> {
        let held = says.iter().filter_map(|say| match say {
            Say::Holds { quest, files } if quest == QUEST => Some(files),
            _ => None,
        });
        held.collect()
    }

    /// A README saying the quest concluded.
    fn concluded() -> String {
        format!("---\nid: {QUEST}\nstatus: concluded\n---\n# Shared\n")
    }

    // Council 000104: only the saying end was held. An end where the
    // quest ended judges it by the README of the Holds it hears, so the
    // first has it taken up, and each after is heard as of a quest
    // shared there.
    #[test]
    fn an_ended_quest_said_in_several_holds_is_taken_up_by_the_first() {
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        kestrel.write("README.md", &concluded());
        let says = said_of_many(&skiff, &kestrel);
        assert!(holds_among(&says).len() > 1, "it is said in several Holds");
        let mut far = kestrel.exchange(&skiff);
        for say in says {
            far.hear(say).expect("kestrel hears it");
        }
        assert!(
            kestrel.places.ledgers().shares(QUEST),
            "the first Holds, with the README, has it taken up"
        );
        let queued = far.to_want.get(QUEST).map_or(0, BTreeSet::len);
        assert_eq!(
            far.wanted.len() + queued,
            MANY + 1,
            "and each after it is heard as of a quest shared there, its files asked"
        );
    }

    // Council 000104: where the first Holds brought no record back,
    // each after it, naming no README, had the log say the other end
    // holds none, which the first had just shown it does.
    #[test]
    fn an_ended_quest_not_brought_back_is_said_why_once_and_by_its_readme() {
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        let mut far = ended_hears_live(&kestrel, &skiff);
        let before = crate::lines::said().len();
        for key in [README, "record/attachments/a.md", "record/attachments/b.md"] {
            far.hear(holds_only(key)).expect("heard");
        }
        let said = said_ended(before);
        assert!(
            said.len() == 1 && said[0].contains("holds only a README this machine wrote"),
            "the log says once why, by the README it was shown: {said:?}"
        );
        assert!(!kestrel.places.ledgers().shares(QUEST), "none takes it up");
        far.hear(holds_only(README)).expect("heard");
        assert_eq!(
            said_ended(before).len(),
            2,
            "a README named again is judged again"
        );
    }

    // Council 000108: the test above opens with the README, so nothing
    // held that an ended quest first said on a link by a Holds naming
    // none is said why at all, or once, or as what.
    #[test]
    fn an_ended_quest_first_said_by_no_readme_is_said_why_once() {
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        let mut far = ended_hears_live(&kestrel, &skiff);
        let before = crate::lines::said().len();
        for key in ["record/attachments/a.md", "record/attachments/b.md"] {
            far.hear(holds_only(key)).expect("heard");
        }
        let said = said_ended(before);
        let none = "says it is live in a Holds that names no README of it";
        assert!(
            said.len() == 1 && said[0].contains(none),
            "the log says why at the first, and no more at the next: {said:?}"
        );
        far.hear(holds_only(README)).expect("heard");
        let said = said_ended(before);
        assert!(
            said.len() == 2 && said[1].contains("holds only a README this machine wrote"),
            "and the README, named after, is judged and said: {said:?}"
        );
    }

    /// Kestrel's end of a link to `skiff`, the quest ended at kestrel
    /// and said live by skiff's Shares.
    fn ended_hears_live(kestrel: &Machine, skiff: &Machine) -> Exchange {
        kestrel.write("README.md", &concluded());
        let mut far = kestrel.exchange(skiff);
        far.hear(Say::Shares {
            quests: vec![QUEST.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        })
        .expect("heard");
        far
    }

    /// A Holds of the quest naming `key` alone, as only kestrel changed
    /// it: such a README is none newer than the one that ended there.
    fn holds_only(key: &str) -> Say {
        Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(
                key.to_owned(),
                State {
                    hash: Some("a hash".to_owned()),
                    version: Version::default().changed_on("kestrel"),
                },
            )]),
        }
    }

    /// The lines said since `before` of a quest that has ended here.
    fn said_ended(before: usize) -> Vec<String> {
        let said = crate::lines::said();
        let ended = said[before..]
            .iter()
            .filter(|line| line.contains("has ended here"));
        ended.cloned().collect()
    }

    #[test]
    fn a_clone_with_no_origin_or_a_heavy_folder_is_refused_when_named() {
        let skiff = Machine::new("skiff");
        let put = |path: &str, bytes: &[u8]| {
            let path = skiff.places.scratch.join(QUEST).join(path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::write(path, bytes).expect("written");
        };
        put("ttc/.git/HEAD", b"ref: refs/heads/main\n");
        put("ttc/src/lib.rs", b"\n");
        for at in 0..=MOST_FILES {
            put(&format!("many/{at}"), b"");
        }
        let named = |folder: &str| skiff.places.name_scratch(QUEST, folder);
        for (folder, why) in [
            ("ttc", "git clone"),
            ("many", "more than"),
            ("tmp", "never tmp/"),
            ("gone", "no folder"),
        ] {
            let error = named(folder).expect_err("refused").to_string();
            assert!(error.contains(why), "{folder} refused as {why}: {error}");
        }
        assert!(
            skiff
                .places
                .ledgers()
                .hold(QUEST)
                .expect("held")
                .ledger
                .scratch
                .is_empty(),
            "and none of them is shared"
        );
    }

    // PROTOCOL.md said a named folder past 1 GiB or a file past 64 MiB is
    // refused, while the node refuses past 4 GiB and 512 MiB: whoever
    // sized a carry by what was written went by a quarter and an eighth
    // of what crosses. It says what the node holds, read here against it.
    #[test]
    fn what_is_written_of_a_named_folders_limits_is_what_the_node_holds() {
        let said = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(MOST_FILES, 10_000, "written as 10,000");
        let folder = format!("more than 10,000 files or {} GiB", MOST_BYTES >> 30);
        let file = format!("a file over {} MiB", LARGEST_FILE >> 20);
        let protocol = said(include_str!("../../PROTOCOL.md"));
        let written = format!("A folder holding {folder}, or {file}, is refused when named");
        assert!(protocol.contains(&written), "PROTOCOL.md says: {written}");
    }

    /// The files of [`QUEST`] that `near` says it holds at its next look.
    fn holds_said(near: &mut Exchange) -> BTreeSet<String> {
        near.watch.hear_anything();
        let says = near.look().expect("it looks");
        let held = says.into_iter().filter_map(|say| match say {
            Say::Holds { quest, files } if quest == QUEST => Some(files),
            _ => None,
        });
        held.flat_map(BTreeMap::into_keys).collect()
    }

    // On 4 December a room given a quest only to read took 343 MB of its
    // handover at 9 MB a minute, the whole uplink, most of it one 218 MB
    // tar under two names that no carry had put there. A worker is sent
    // no scratch file past the largest it may send home but one a carry's
    // done file beside it names, which a session there needs to start.
    // One withheld is said once, and sent once a carry names it.
    #[test]
    fn a_worker_is_sent_a_large_scratch_file_only_once_a_carry_names_it() {
        const BUNDLE: &str = "tree.bundle";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        let handover = handover.join("skiff");
        fs::create_dir_all(&handover).expect("made");
        fs::write(handover.join("note.md"), "small\n").expect("written");
        // Of a length with nothing written, as nothing reads what it holds.
        fs::File::create(handover.join(BUNDLE))
            .expect("made")
            .set_len(WORKER_LARGEST + 1)
            .expect("sized");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        // As a carry gives it, so its handover is the worker's to read.
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        let key = |name: &str| format!("scratch/{HANDOVER}/skiff/{name}");
        let looked = holds_said;
        let asked = |near: &mut Exchange| {
            near.hear(Say::Want {
                quest: QUEST.to_owned(),
                file: key(BUNDLE),
                at: Some(0),
            })
            .expect("skiff hears it asked")
        };

        let before = crate::lines::said().len();
        let said = looked(&mut near);
        assert!(
            said.contains(&key("note.md")),
            "a small one is said: {said:?}"
        );
        assert!(
            !said.contains(&key(BUNDLE)),
            "but not a large one no carry names: {said:?}"
        );
        assert!(asked(&mut near).is_empty(), "nor is it sent when asked");
        // However often it looks or is asked, with the note changed between.
        fs::write(handover.join("note.md"), "changed\n").expect("written");
        assert!(!looked(&mut near).contains(&key(BUNDLE)), "nor said later");
        assert!(looked(&mut near).is_empty(), "nothing new at a third look");
        assert!(asked(&mut near).is_empty(), "nor sent when asked again");
        let lines = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains(BUNDLE))
            .count();
        assert_eq!(lines, 1, "and the log is told so once");

        fs::write(handover.join("one.done.json"), "no done file").expect("written");
        assert!(
            !looked(&mut near).contains(&key(BUNDLE)),
            "nor is it said once a done file that can't be read is beside it"
        );
        let why = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains(BUNDLE) && line.contains("one.done.json"))
            .count();
        assert_eq!(why, 1, "which the log is told");

        let done = format!(
            r#"{{"session":"one","quest":"{QUEST}","cwd":"~","trees":[{{"bundle":"{BUNDLE}"}}]}}"#
        );
        fs::write(handover.join("one.done.json"), done).expect("written");
        let said = looked(&mut near);
        assert!(
            said.contains(&key(BUNDLE)),
            "it is said once a carry's done file names it: {said:?}"
        );
        assert!(
            matches!(asked(&mut near).as_slice(), [Say::Piece { .. }]),
            "and sent when asked"
        );
    }

    // On 5 December QEST-20261023-Y2YBTS, shared to a room only so a
    // seat on a quest under it could read its README, sent 94.6 MB of
    // a gallery's images up the home line, and handovers of 466 MB sit
    // in quests shared so. A worker given a quest only to read is sent
    // its README, its journey, its documents, its log and each small
    // attachment, as a brief is, and neither its handover nor an
    // attachment past 256 KiB; the log says once how many stay home.
    // Given it to write, it is sent them all.
    #[test]
    fn a_worker_given_a_quest_to_read_is_sent_no_handover_and_no_large_attachment() {
        const GALLERY: &str = "record/attachments/gallery.png";
        const SCAN: &str = "record/attachments/scan.png";
        const BRIEF: &str = "record/attachments/brief.md";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff.write("JOURNEY.md", "# Journey\n");
        skiff.write("attachments/brief.md", "A brief.\n");
        // Of a length with nothing written, a byte past the bound.
        let sized = |name: &str, length: u64| {
            let at = skiff.places.record(QUEST).join("attachments").join(name);
            let file = fs::File::create(at).expect("made");
            file.set_len(length).expect("sized");
        };
        sized("gallery.png", READER_LARGEST + 1);
        sized("scan.png", READER_LARGEST + 1);
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        fs::create_dir_all(handover.join("skiff")).expect("made");
        fs::write(handover.join("skiff/note.md"), "small\n").expect("written");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give("tern", QUEST).expect("given to read");
        let mut near = skiff.exchange(&tern).for_worker();
        let (note, later) = (handed("note.md"), handed("later.md"));

        let before = crate::lines::said().len();
        let said = holds_said(&mut near);
        assert!(
            ["record/README.md", "record/JOURNEY.md", BRIEF]
                .iter()
                .all(|key| said.contains(*key)),
            "the README, the journey and a small attachment are said: {said:?}"
        );
        assert!(
            !said.contains(GALLERY) && !said.contains(SCAN) && !said.contains(&note),
            "but neither a large attachment nor the handover: {said:?}"
        );
        assert!(
            sent(&mut near, GALLERY).is_empty() && sent(&mut near, &note).is_empty(),
            "nor is either sent when asked"
        );
        skiff.write("attachments/brief.md", "A brief, changed.\n");
        fs::write(handover.join("skiff/later.md"), "later\n").expect("written");
        let said = holds_said(&mut near);
        assert_eq!(
            said,
            BTreeSet::from([BRIEF.to_owned()]),
            "nor is one said at a later look, as what changed is"
        );
        sized("scan.png", READER_LARGEST);
        let said = holds_said(&mut near);
        assert_eq!(
            said,
            BTreeSet::from([SCAN.to_owned()]),
            "one that shrinks to the bound is said"
        );
        assert!(!sent(&mut near, SCAN).is_empty(), "and sent when asked");
        sized("scan.png", READER_LARGEST + 1);
        let said = holds_said(&mut near);
        assert!(
            said.is_empty(),
            "grown past it again, it is said no more: {said:?}"
        );
        assert!(sent(&mut near, SCAN).is_empty(), "nor sent when asked");
        let told = stay_home_said(before);
        assert_eq!(told.len(), 1, "the log says once what stays home: {told:?}");
        let bytes = 2 * (READER_LARGEST + 1) + 6;
        assert!(
            told[0].contains(&format!("3 of the files of {QUEST}"))
                && told[0].contains(&format!("{bytes} bytes in all")),
            "as the first look to leave one home found them: {told:?}"
        );

        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let said = holds_said(&mut near);
        assert!(
            said.contains(GALLERY) && said.contains(&note) && said.contains(&later),
            "given the quest to write, it is said them all: {said:?}"
        );
        assert!(
            !sent(&mut near, GALLERY).is_empty() && !sent(&mut near, &note).is_empty(),
            "and sent each when asked"
        );
        let said = holds_said(&mut near);
        assert!(said.is_empty(), "and said them at no look after: {said:?}");
    }

    // On 5 December a held start seated QEST-20261115-FZ9MFJ on a room
    // given it only to read, so nothing its seat wrote of the record
    // came home; the one gift that takes a worker's writing home was
    // the carry's, which sends the handover with it, 133 MB of one
    // that day up the home line. A seat's gift takes home what the
    // worker writes of the record and sends it what a reader is sent:
    // neither the handover nor an attachment past 256 KiB. A share
    // that says nothing of writing leaves it, and given the quest to
    // write whole, the worker is sent the rest.
    #[test]
    fn a_share_that_seats_gives_writing_and_sends_no_handover() {
        let (skiff, _) = read_by_tern(&[("note.md", 6)]);
        let large = gallery(&skiff, 1, false);
        let mark = skiff.places.given_to("tern").join(QUEST);
        fs::write(&mark, "seat\n").expect("marked");
        let tern = Machine::new("tern");
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        let note = handed("note.md");

        let before = crate::lines::said().len();
        talk(&mut near, &mut far);
        assert_eq!(readme(&tern, QUEST).as_deref(), Some("# Given\n"));
        let handover = tern.places.scratch.join(QUEST).join(HANDOVER);
        assert!(
            !handover.join("skiff/note.md").exists()
                && !tern.places.record(QUEST).join("attachments").exists(),
            "a seat is sent neither the handover nor a large attachment"
        );
        assert!(
            sent(&mut near, &large).is_empty() && sent(&mut near, &note).is_empty(),
            "nor is either sent when asked"
        );
        let told = stay_home_said(before);
        assert!(
            matches!(told.as_slice(), [line] if line.contains("a worker given a seat on it")),
            "the log says once what stays home from a seat, as a seat: {told:?}"
        );

        tern.write("README.md", "# Given, then written on tern\n");
        talk(&mut near, &mut far);
        assert_eq!(
            readme(&skiff, QUEST).as_deref(),
            Some("# Given, then written on tern\n"),
            "what the seat wrote of the record comes home"
        );

        skiff
            .places
            .offer_to("tern", QUEST, &[])
            .expect("shared again");
        assert_eq!(
            fs::read(&mark).expect("a mark"),
            b"seat\n",
            "a share that says nothing of writing leaves the seat"
        );

        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write whole");
        assert_eq!(
            fs::read(&mark).expect("a mark"),
            b"write\n",
            "given to write as a carry gives it, the seat is given the quest whole"
        );
        let said = holds_said(&mut near);
        assert!(
            said.contains(&large) && said.contains(&note),
            "and is said what stayed home: {said:?}"
        );
    }

    // On 5 December each of five rooms that only read
    // QEST-20261120-M6HZ8T was sent its two named scratch folders whole,
    // 52 MB over the home line (K205V7's finding 93b5a03a): only the
    // handover of a quest's scratch stayed home from a reader. Nothing of
    // its scratch is sent one, but a file it asks for by name. Given the
    // quest to write, it is said the rest.
    #[test]
    fn a_worker_given_a_quest_to_read_is_sent_nothing_of_a_named_scratch_folder() {
        const RUN: &str = "scratch/logs/run.log";
        const MORE: &str = "scratch/logs/more.log";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let logs = skiff.places.scratch.join(QUEST).join("logs");
        fs::create_dir_all(&logs).expect("made");
        fs::write(logs.join("run.log"), "a run\n").expect("written");
        fs::write(logs.join("more.log"), "more\n").expect("written");
        skiff.places.name_scratch(QUEST, "logs").expect("named");
        skiff.places.give("tern", QUEST).expect("given to read");
        let mut near = skiff.exchange(&tern).for_worker();

        let before = crate::lines::said().len();
        let said = holds_said(&mut near);
        assert_eq!(
            said,
            BTreeSet::from(["record/README.md".to_owned()]),
            "it is said the record, and nothing of a folder named"
        );
        assert!(
            sent(&mut near, RUN).is_empty(),
            "nor is a file there sent when asked"
        );
        fs::write(logs.join("run.log"), "a run, longer\n").expect("written");
        let said = holds_said(&mut near);
        assert!(said.is_empty(), "nor said as it changes: {said:?}");
        let told = stay_home_said(before);
        assert_eq!(told.len(), 1, "the log says once what stays home: {told:?}");
        assert!(
            told[0].starts_with(&format!("2 of the files of {QUEST}, 11 bytes in all")),
            "as the first look to leave one home found them: {told:?}"
        );
        assert!(
            told[0].contains("unsaid: its scratch, and each attachment of over"),
            "naming its scratch as what stays home: {told:?}"
        );

        near.hear(asks_by_name(RUN)).expect("heard");
        assert_eq!(
            holds_said(&mut near),
            BTreeSet::from([RUN.to_owned()]),
            "one it asks for by name is said at the next look, and no other"
        );
        assert!(!sent(&mut near, RUN).is_empty(), "and sent when asked");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let said = holds_said(&mut near);
        assert!(
            said.contains(MORE),
            "given the quest to write, it is said the rest: {said:?}"
        );
        assert!(!sent(&mut near, MORE).is_empty(), "and sent it when asked");
    }

    // Council 000097: a reader was still told each clone under a folder
    // named, so its node made each from its remote, though it is sent no
    // file of the folder. It is told the folder, so a file it asks for
    // by name lands, and no clone until it is given the quest to write.
    #[test]
    fn a_worker_given_a_quest_to_read_is_told_a_named_folder_and_no_clone_in_it() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let scratch = skiff.places.scratch.join(QUEST);
        let origin = "[remote \"origin\"]\n\turl = https://nowhere.invalid/ttc.git\n";
        put(&scratch, "notes/ttc/.git/config", origin);
        put(&scratch, "notes/ttc/.git/HEAD", "ref: refs/heads/main\n");
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        skiff.places.give("tern", QUEST).expect("given to read");
        let mut near = skiff.exchange(&tern).for_worker();
        // Whether the look tells of the folder, and how many clones.
        let told = |near: &mut Exchange| {
            near.watch.hear_anything();
            let says = near.look().expect("it looks");
            says.into_iter().find_map(|say| match say {
                Say::Shares {
                    scratch, clones, ..
                } => Some((
                    scratch.get(QUEST).is_some_and(|all| all.contains("notes")),
                    clones.get(QUEST).map_or(0, BTreeMap::len),
                )),
                _ => None,
            })
        };

        assert_eq!(
            told(&mut near),
            Some((true, 0)),
            "it is told the folder, and no clone in it"
        );
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        assert_eq!(
            told(&mut near),
            Some((true, 1)),
            "given the quest to write, it is told the clone"
        );
    }

    /// Skiff, and its end of a link to tern, a worker given [`QUEST`]
    /// only to read, whose handover holds each of `files` at its length.
    fn read_by_tern(files: &[(&str, u64)]) -> (Machine, Exchange) {
        let skiff = Machine::new("skiff");
        shared(&skiff, QUEST, "# Given\n");
        let folder = skiff
            .places
            .scratch
            .join(QUEST)
            .join(HANDOVER)
            .join("skiff");
        fs::create_dir_all(&folder).expect("made");
        for (name, length) in files {
            let file = fs::File::create(folder.join(name)).expect("made");
            file.set_len(*length).expect("sized");
        }
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give("tern", QUEST).expect("given to read");
        let near = skiff.exchange(&Machine::new("tern")).for_worker();
        (skiff, near)
    }

    /// The key of the file `name` of [`QUEST`]'s handover that skiff
    /// left there.
    fn handed(name: &str) -> String {
        format!("scratch/{HANDOVER}/skiff/{name}")
    }

    /// What `near` answers the other end's ask for file `key` of
    /// [`QUEST`], whole.
    fn sent(near: &mut Exchange, key: &str) -> Vec<Say> {
        near.hear(Say::Want {
            quest: QUEST.to_owned(),
            file: key.to_owned(),
            at: None,
        })
        .expect("it hears the file asked for")
    }

    /// The lines the log was said since its first `before` of what stays
    /// home from tern.
    fn stay_home_said(before: usize) -> Vec<String> {
        let home = |line: &&String| line.contains("stay home from tern");
        let said = crate::lines::said();
        said[before..].iter().filter(home).cloned().collect()
    }

    // Council 000079 on the first cut: the line counted a handover's
    // files deleted since, so it could be spent on nothing, and a file
    // of over 16 MiB there was judged by its size first, so the log said
    // it withheld, then withheld no longer, of one that stayed home.
    // The line counts what stands, a deletion is said as any other, and
    // the size rule says nothing of a reader's handover.
    #[test]
    fn what_stays_home_from_a_reader_is_counted_as_it_stands_and_by_no_other_rule() {
        let files = [
            ("note.md", 6),
            ("gone.md", 5),
            ("big.tar", WORKER_LARGEST + 1),
        ];
        let (skiff, mut near) = read_by_tern(&files);
        let [note, gone, big] = ["note.md", "gone.md", "big.tar"].map(handed);
        // Another of the person's machines is away, so the ledger keeps
        // the deletion.
        let mut far = skiff.exchange(&Machine::new("kestrel"));
        holds_said(&mut far);
        let folder = skiff.places.scratch.join(QUEST).join(HANDOVER);
        fs::remove_file(folder.join("skiff/gone.md")).expect("deleted");
        assert!(holds_said(&mut far).contains(&gone), "kept as deleted");

        let before = crate::lines::said().len();
        let said = holds_said(&mut near);
        assert!(
            said.contains(&gone) && !said.contains(&note) && !said.contains(&big),
            "a deletion is said, and what stands stays home: {said:?}"
        );
        let told = stay_home_said(before);
        assert_eq!(told.len(), 1, "the log says what stays home: {told:?}");
        assert!(
            told[0].contains(&format!("2 of the files of {QUEST}"))
                && told[0].contains(&format!("{} bytes in all", WORKER_LARGEST + 1 + 6)),
            "counting what stands, whatever its size: {told:?}"
        );
        let of_big = |before: usize| {
            let said = crate::lines::said();
            let big = |line: &&String| line.contains("big.tar");
            said[before..]
                .iter()
                .filter(big)
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(of_big(before), [""; 0], "and nothing of one's size");

        let given = crate::lines::said().len();
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let said = holds_said(&mut near);
        assert!(
            said.contains(&note) && !said.contains(&big),
            "given to write, it is said what a worker is sent: {said:?}"
        );
        let told = of_big(given);
        assert!(
            told.len() == 1 && told[0].contains("(withheld)"),
            "and the log says then what is withheld for its size: {told:?}"
        );
    }

    // The three a reader is sent all the same were ruled, and only the
    // gate's was held by a test (council 000079): one it asks for by
    // name, and one it says it holds as this end does.
    #[test]
    fn a_reader_is_sent_a_handover_file_it_names_or_holds_as_here_and_no_other() {
        let files = [("named.md", 5), ("held.md", 4), ("other.md", 6)];
        let (skiff, mut near) = read_by_tern(&files);
        let [named, held, other] = ["named.md", "held.md", "other.md"].map(handed);
        let said = holds_said(&mut near);
        assert!(
            [&named, &held, &other]
                .iter()
                .all(|key| !said.contains(*key)),
            "none of its handover is said a reader: {said:?}"
        );

        near.hear(asks_by_name(&named))
            .expect("heard asked by name");
        let said = holds_said(&mut near);
        assert!(
            said.contains(&named) && !said.contains(&other),
            "one it asks for by name is said, and no other: {said:?}"
        );
        assert!(!sent(&mut near, &named).is_empty(), "and sent when asked");

        let ledger = skiff.places.ledgers().look(QUEST).expect("looked at");
        let state = ledger.files.get(&held).expect("entered").state();
        near.hear(Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(held.clone(), state)]),
        })
        .expect("heard held");
        assert!(
            !sent(&mut near, &held).is_empty(),
            "one it says it holds as here is its to ask for"
        );
        assert!(sent(&mut near, &other).is_empty(), "and no other is");
    }

    // What stayed home was kept past a quest taken back from the worker,
    // so the log said nothing of what stays home from one given it again
    // (council 000079). A quest this link says no longer is forgotten.
    #[test]
    fn the_log_says_again_what_stays_home_from_a_reader_given_a_quest_again() {
        let (skiff, mut near) = read_by_tern(&[("note.md", 6)]);
        let note = handed("note.md");
        let before = crate::lines::said().len();
        holds_said(&mut near);
        assert!(sent(&mut near, &note).is_empty(), "asked for, it is unsent");
        skiff.places.take_back("tern", QUEST).expect("taken back");
        holds_said(&mut near);
        skiff.places.give("tern", QUEST).expect("given again");
        let said = holds_said(&mut near);
        assert!(
            said.contains("record/README.md") && !said.contains(&note),
            "given again to read, it is said the quest without its handover: {said:?}"
        );
        let told = stay_home_said(before);
        assert_eq!(told.len(), 2, "and the log says so each time: {told:?}");
        // Council 000095: as it says each time the first ask refused.
        assert!(sent(&mut near, &note).is_empty(), "asked for again");
        let unsent = |line: &&String| line.contains(", is not sent it, nor is any other");
        let refused = crate::lines::said()[before..].iter().filter(unsent).count();
        assert_eq!(refused, 2, "the log says its ask unsent each time too");
    }

    // What stayed home was let go as the Holds that names it was made,
    // so a look that failed on a later quest lost it, and the seat given
    // the quest to write was never said its handover (council 000079).
    // It is let go once the look that says it stands, and at no look
    // after is it said again (council 000081).
    #[test]
    fn what_stayed_home_is_said_by_a_look_that_stands_once_given_to_write() {
        let (_skiff, mut near) = failed_as_it_said_what_stayed_home();
        let said = holds_said(&mut near);
        assert!(
            said.contains(&handed("note.md")),
            "the next says what stayed home: {said:?}"
        );
        let said = holds_said(&mut near);
        assert!(said.is_empty(), "and none after it does: {said:?}");
    }

    /// Skiff and its end of a link to tern, a worker given [`QUEST`] to
    /// read with `note.md` left home, then to write, where the look
    /// that would say the note failed past it: a later quest's ledger
    /// held no ledger then, which fails a look for any account.
    fn failed_as_it_said_what_stayed_home() -> (Machine, Exchange) {
        const LATER: &str = "QEST-20261013-ZZZZZZ";
        let (skiff, mut near) = read_by_tern(&[("note.md", 6)]);
        shared(&skiff, LATER, "# Later\n");
        skiff.places.give("tern", LATER).expect("given to read");
        holds_said(&mut near);
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let ledger = skiff.places.state.join("shared");
        let ledger = ledger.join(format!("{LATER}.json"));
        let kept = fs::read(&ledger).expect("kept");
        fs::write(&ledger, "no ledger\n").expect("spoiled");
        near.watch.hear_anything();
        let failed = near.look();
        fs::write(&ledger, kept).expect("mended");
        assert!(
            failed.is_err(),
            "the look fails past the quest given to write"
        );
        (skiff, near)
    }

    // Council 000081: nothing held what stayed home to stay so where
    // the writing was taken back before a look stood. Let go at the
    // reader's next look as if said, it was never said the seat given
    // the quest to write again.
    #[test]
    fn what_stayed_home_stays_so_for_a_writing_taken_back_before_a_look_stood() {
        let (skiff, mut near) = failed_as_it_said_what_stayed_home();
        let note = handed("note.md");
        skiff.places.give("tern", QUEST).expect("taken back");
        let said = holds_said(&mut near);
        assert!(!said.contains(&note), "read again, it stays home: {said:?}");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write again");
        let said = holds_said(&mut near);
        assert!(
            said.contains(&note),
            "and given to write again, it is said: {said:?}"
        );
    }

    // Council 000081: a file said a worker that wrote, and asked for
    // once its writing was taken back, was answered nothing and kept
    // nowhere, since no look had left it home. Given to write again the
    // worker was never said it, and it asks for none it isn't said.
    #[test]
    fn a_file_asked_for_by_a_worker_that_reads_since_is_said_once_it_writes_again() {
        let (skiff, mut near) = read_by_tern(&[("note.md", 6)]);
        let note = handed("note.md");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let said = holds_said(&mut near);
        assert!(said.contains(&note), "a writer is said it: {said:?}");
        skiff.places.give("tern", QUEST).expect("taken back");
        assert!(
            sent(&mut near, &note).is_empty(),
            "its ask, come once the worker only reads, is sent nothing"
        );
        let said = holds_said(&mut near);
        assert!(!said.contains(&note), "nor is it said a reader: {said:?}");

        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write again");
        let said = holds_said(&mut near);
        assert!(
            said.contains(&note),
            "given to write again, it is said again: {said:?}"
        );
        assert!(!sent(&mut near, &note).is_empty(), "and sent when asked");
    }

    // Council 000085: an ask refused a worker that only reads since was
    // said on neither end, so nothing told why its seat lacked the file,
    // and nothing held the log's line of what stays home to the first
    // look that leaves a file there where such an ask was kept before.
    #[test]
    fn an_ask_refused_a_reader_is_said_once_and_spends_no_line_of_what_stays_home() {
        let (skiff, mut near) = read_by_tern(&[("note.md", 6), ("more.md", 4), ("gone.md", 5)]);
        let [note, more, later] = ["note.md", "more.md", "later.md"].map(handed);
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let said = holds_said(&mut near);
        assert!(
            said.contains(&note) && said.contains(&more),
            "a writer is said them: {said:?}"
        );
        fs::remove_file(handover.join("skiff/gone.md")).expect("taken away");
        holds_said(&mut near);
        skiff.places.give("tern", QUEST).expect("taken back");
        let before = crate::lines::said().len();
        let refused_since = |before: usize| -> Vec<String> {
            let unsent = |line: &&String| line.contains(", is not sent it, nor is any other");
            let said = crate::lines::said();
            said[before..].iter().filter(unsent).cloned().collect()
        };
        // Council 000095: an ask for no file that stands here spends no
        // line and is kept nowhere, whatever name the worker chose.
        let [gone, never] = ["gone.md", "never.md"].map(handed);
        assert!(
            sent(&mut near, &gone).is_empty() && sent(&mut near, &never).is_empty(),
            "one taken away and one that never was are sent nothing"
        );
        let refused = refused_since(before);
        assert!(refused.is_empty(), "and the log says neither: {refused:?}");
        assert!(near.home.is_empty(), "nor is either kept");
        assert!(
            sent(&mut near, &note).is_empty() && sent(&mut near, &more).is_empty(),
            "asked for once the worker only reads, neither is sent"
        );
        let refused = refused_since(before);
        assert_eq!(refused.len(), 1, "the log says so once: {refused:?}");
        assert!(
            refused[0].contains("note.md") && refused[0].contains("tern"),
            "naming the first asked for and who asked: {refused:?}"
        );
        let told = stay_home_said(before);
        assert!(told.is_empty(), "no look left one home yet: {told:?}");

        // One joins the handover: the first a look leaves home.
        fs::write(handover.join("skiff/later.md"), "later\n").expect("written");
        let said = holds_said(&mut near);
        assert!(!said.contains(&later), "it stays home: {said:?}");
        let told = stay_home_said(before);
        assert_eq!(told.len(), 1, "and that look says so: {told:?}");
        assert!(
            told[0].starts_with(&format!("1 of the files of {QUEST}, 6 bytes in all")),
            "counting what it left home: {told:?}"
        );

        // Said them all as a writer once more, it is one more link's
        // worth of asks that go unanswered.
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let said = holds_said(&mut near);
        assert!(
            said.contains(&later),
            "a writer again, it is said: {said:?}"
        );
        skiff.places.give("tern", QUEST).expect("taken back");
        let again = crate::lines::said().len();
        assert!(
            sent(&mut near, &more).is_empty() && sent(&mut near, &note).is_empty(),
            "asked for as it reads once more, neither is sent"
        );
        let refused = refused_since(again);
        assert_eq!(
            refused.len(),
            1,
            "which the log says once again: {refused:?}"
        );
        assert!(
            refused[0].contains("more.md"),
            "naming the first asked for since: {refused:?}"
        );
    }

    /// What a worker says to ask for file `key` of [`QUEST`] by name, as
    /// it crosses a link.
    fn asks_by_name(key: &str) -> Say {
        let said = serde_json::json!({"Name": {"quest": QUEST, "file": key}});
        serde_json::from_value(said).expect("an ask by name is read")
    }

    // A large file in a folder a person named with `--scratch` is withheld
    // from a worker as a stray of a handover is, and nothing a session
    // there did could bring it (259FDF08's abe2aa9a on #851, 5 December).
    // A worker asks for one by name, and is sent it from then on.
    #[test]
    fn a_worker_is_sent_a_large_scratch_file_it_asks_for_by_name() {
        const CORPUS: &str = "scratch/notes/corpus.tar";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let notes = skiff.places.scratch.join(QUEST).join("notes");
        fs::create_dir_all(&notes).expect("made");
        fs::File::create(notes.join("corpus.tar"))
            .expect("made")
            .set_len(WORKER_LARGEST + 1)
            .expect("sized");
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        // To write, so its size alone withholds it (council 000097).
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        let asked = |near: &mut Exchange| {
            near.hear(Say::Want {
                quest: QUEST.to_owned(),
                file: CORPUS.to_owned(),
                at: Some(0),
            })
            .expect("skiff hears it asked")
        };
        let began = crate::lines::said().len();
        assert!(
            !holds_said(&mut near).contains(CORPUS),
            "one no carry names is withheld for its size"
        );
        assert!(asked(&mut near).is_empty(), "and not sent when asked");
        // Council 000095: withheld for its size, and tern no reader.
        let unsent = |line: &String| line.contains(", is not sent it, nor is any other");
        assert!(
            !crate::lines::said()[began..].iter().any(unsent),
            "which the log doesn't say stays home from a reader"
        );

        let before = crate::lines::said().len();
        let back = near.hear(asks_by_name(CORPUS)).expect("heard");
        assert!(back.is_empty(), "nothing is said back at once: {back:?}");
        // With nothing heard to change, so the ask alone has it said.
        let said = near.look().expect("it looks");
        assert!(
            said.iter().any(|say| matches!(
                say,
                Say::Holds { quest, files } if quest == QUEST && files.contains_key(CORPUS)
            )),
            "one asked for by name is said at the next look: {said:?}"
        );
        assert!(
            matches!(asked(&mut near).as_slice(), [Say::Piece { .. }]),
            "and sent when asked"
        );
        let lines = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("corpus.tar") && line.contains("by name"))
            .count();
        assert_eq!(lines, 1, "which the log is told once");
        near.hear(asks_by_name(CORPUS)).expect("heard again");
        let lines = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("corpus.tar") && line.contains("by name"))
            .count();
        assert_eq!(lines, 1, "however often it asks");
        assert!(
            holds_said(&mut near).iter().any(|key| key == CORPUS),
            "though asked again it is said again, for a worker that never heard"
        );
        // Read whole it would be held in memory whatever its size.
        let whole = near
            .hear(Say::Want {
                quest: QUEST.to_owned(),
                file: CORPUS.to_owned(),
                at: None,
            })
            .expect("skiff hears it asked");
        assert!(
            matches!(whole.as_slice(), [Say::Piece { at: 0, .. }]),
            "one asked for naming no place in it crosses from its first piece"
        );
    }

    // Our council on the third cut, 5 December: a clone crosses as its
    // remote, so no look reads its files and no size rule counts them,
    // yet a file in one was within a shared folder, so a worker's ask
    // for it, by name or not, had this end read it whole, enter it in
    // the quest's ledger and say it from then on to every machine.
    #[test]
    fn a_worker_is_sent_no_file_of_a_clone_named_or_not() {
        const WEIGHTS: &str = "scratch/notes/ttc/weights.bin";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let scratch = skiff.places.scratch.join(QUEST);
        put(&scratch, "notes/ttc/.git/HEAD", "ref: refs/heads/main\n");
        put(&scratch, "notes/ttc/weights.bin", "weights\n");
        put(&scratch, "notes/plan.md", "plan\n");
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        // To write, since a reader is said nothing of a folder named.
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        let asked = |near: &mut Exchange, at: Option<u64>| {
            near.hear(Say::Want {
                quest: QUEST.to_owned(),
                file: WEIGHTS.to_owned(),
                at,
            })
            .expect("skiff hears it asked")
        };
        let before = crate::lines::said().len();

        let unnamed = asked(&mut near, Some(0));
        assert!(unnamed.is_empty(), "one in a clone isn't sent: {unnamed:?}");
        near.hear(asks_by_name(WEIGHTS)).expect("heard");
        let named = (asked(&mut near, Some(0)), asked(&mut near, None));
        assert!(
            named.0.is_empty() && named.1.is_empty(),
            "nor for being named: {named:?}"
        );

        let lines = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("weights.bin") && line.contains("by name"))
            .filter(|line| line.contains("isn't sent"))
            .count();
        assert_eq!(lines, 1, "which the log says of the name");
        let said = holds_said(&mut near);
        assert!(
            said.contains("scratch/notes/plan.md") && !said.iter().any(|key| key.contains("ttc/")),
            "and no look says a clone's file after: {said:?}"
        );
    }

    // Our council on the fourth cut, 5 December: a clone's file was held
    // back only where the clone lay under a shared scratch folder, and
    // shown only of a worker. One in a clone among the record's
    // attachments, where a look's walk stops as well, was still read
    // whole, entered and sent, and nothing held a folder made a clone
    // after it was named, or an end that is no worker.
    #[test]
    fn no_end_is_sent_a_file_of_a_clone_in_the_record_or_a_folder_made_one() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "# Shared\n");
        let scratch = skiff.places.scratch.join(QUEST);
        put(&scratch, "data/rows.bin", "rows\n");
        skiff.places.name_scratch(QUEST, "data").expect("named");
        put(&scratch, "data/.git/HEAD", "ref: refs/heads/main\n");
        let record = skiff.places.quests.join(QUEST);
        put(
            &record,
            "attachments/repo/.git/HEAD",
            "ref: refs/heads/main\n",
        );
        put(&record, "attachments/repo/data.bin", "data\n");
        put(&record, "attachments/map.md", "map\n");
        let mut near = skiff.exchange(&kestrel);
        let mut asked = |file: &str| {
            near.hear(Say::Want {
                quest: QUEST.to_owned(),
                file: file.to_owned(),
                at: Some(0),
            })
            .expect("skiff hears it asked")
        };

        let made_one = asked("scratch/data/rows.bin");
        assert!(
            made_one.is_empty(),
            "one in a shared folder made a clone since isn't sent: {made_one:?}"
        );
        let within = asked("record/attachments/repo/data.bin");
        assert!(
            within.is_empty(),
            "nor one in a clone among the record's attachments: {within:?}"
        );
        assert!(
            !asked("record/attachments/map.md").is_empty(),
            "while a file beside that clone is, to an end that is no worker too"
        );
    }

    // Our council on the third cut too: two refusals PROTOCOL.md states
    // had no test, a name of a quest shared only for those under it,
    // which was let go unsaid until the third cut, and one of a gate's
    // file no worker is sent.
    #[test]
    fn a_name_of_a_quest_aboves_file_or_a_gates_is_refused_in_the_log() {
        const RUN: &str = "scratch/handover/gates/0123456789abcdef0123456789abcdef01234567/run.log";
        let (top, child) = ("QEST-20261007-WCJQSG", QUEST);
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        under_top(&skiff, top, child);
        put(
            &skiff.places.scratch,
            &format!("{top}/notes/plan.md"),
            "plan\n",
        );
        let run = RUN.strip_prefix("scratch/").expect("a scratch file");
        put(&skiff.places.scratch, &format!("{QUEST}/{run}"), "ran\n");
        skiff.places.name_scratch(top, "notes").expect("named");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give("tern", top).expect("given to read");
        skiff.places.give("tern", QUEST).expect("given to read");
        let mut near = skiff.exchange(&tern).for_worker();
        holds_said(&mut near);
        let names = |quest: &str, file: &str| -> Say {
            let said = serde_json::json!({"Name": {"quest": quest, "file": file}});
            serde_json::from_value(said).expect("an ask by name is read")
        };
        let before = crate::lines::said().len();

        near.hear(names(top, "scratch/notes/plan.md"))
            .expect("heard");
        near.hear(names(QUEST, RUN)).expect("heard");

        let said = crate::lines::said();
        let lines = |of: &str, what: &str| {
            let by_name = said[before..]
                .iter()
                .filter(|line| line.contains("by name"));
            by_name
                .filter(|line| line.contains(of) && line.contains(what))
                .count()
        };
        assert_eq!(
            (lines(top, "isn't sent"), lines(top, "so it is sent")),
            (1, 0),
            "a file of a quest shared only for those under it is refused"
        );
        assert_eq!(
            (
                lines("run.log", "isn't sent"),
                lines("run.log", "so it is sent")
            ),
            (1, 0),
            "and so is a gate's that no worker is sent"
        );
    }

    // A worker names what it likes, so what a link keeps of its asks is
    // bounded, and it is sent nothing by naming it that it isn't given: a
    // file of a folder not shared, or one of a quest's record.
    #[test]
    fn a_worker_asks_by_name_for_so_many_files_a_link_and_only_shared_scratch() {
        // As many as a link keeps, written here so the bound is pinned.
        const KEPT: usize = 16;
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let scratch = skiff.places.scratch.join(QUEST);
        let put = |path: &str| {
            let path = scratch.join(path);
            fs::create_dir_all(path.parent().expect("in a folder")).expect("made");
            let file = fs::File::create(path).expect("made");
            file.set_len(WORKER_LARGEST + 1).expect("sized");
        };
        let large = |at: usize| format!("notes/{at:02}.tar");
        (0..=KEPT).for_each(|at| put(&large(at)));
        put("unshared/corpus.tar");
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        // To write, so their size alone withholds them (council 000097).
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        assert!(
            holds_said(&mut near)
                .iter()
                .all(|key| !key.contains(".tar"))
        );

        let before = crate::lines::said().len();
        near.hear(asks_by_name("scratch/unshared/corpus.tar"))
            .expect("heard");
        near.hear(asks_by_name(README)).expect("heard");
        for at in 0..=KEPT {
            near.hear(asks_by_name(&format!("scratch/{}", large(at))))
                .expect("heard");
        }
        let said = holds_said(&mut near);
        let sent: Vec<&String> = said.iter().filter(|key| key.contains(".tar")).collect();
        assert_eq!(
            sent.len(),
            KEPT,
            "as many as a link keeps are said, and none past them: {sent:?}"
        );
        assert!(
            sent.iter().all(|key| key.starts_with("scratch/notes/")),
            "each of the folder that is shared: {sent:?}"
        );
        let refused = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("by name") && line.contains("isn't sent"))
            .count();
        assert_eq!(
            refused, 3,
            "the unshared one, the README and the one too many are said"
        );

        // A worker naming without end, of a quest it wasn't given too,
        // fills no log.
        let ungiven = || -> Say {
            let said = serde_json::json!({"Name": {"quest": "QEST-20261013-NOTGVN", "file": "x"}});
            serde_json::from_value(said).expect("an ask by name is read")
        };
        near.hear(ungiven()).expect("heard");
        for at in 0..2 * KEPT {
            near.hear(asks_by_name(&format!("scratch/unshared/{at}.tar")))
                .expect("heard");
        }
        // Our council on the second cut: named once, it was said once
        // on the arm that says a line each time as well. Named on, past
        // the lines a link says, it is said no more.
        for _ in 0..2 * KEPT {
            near.hear(ungiven()).expect("heard");
        }
        let refused = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("by name") && line.contains("isn't sent"))
            .count();
        assert_eq!(
            refused, KEPT,
            "as many refusals a link are said, and no more"
        );
        let ungiven = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("QEST-20261013-NOTGVN"))
            .count();
        assert_eq!(ungiven, 1, "the quest it wasn't given among them");
    }

    // Our council on the second cut, 5 December: what kept a named file
    // from being read whole was the link's memory of its name. A worker
    // told its hash as it was named said it back, so the next link, which
    // withholds no file the worker holds as this end does and never heard
    // it named, read it whole for an ask naming no place in it. What is
    // sent says how it crosses, not how it came to be sent.
    #[test]
    fn a_worker_is_sent_a_large_file_in_pieces_on_a_link_that_never_heard_it_named() {
        const CORPUS: &str = "scratch/notes/corpus.tar";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let notes = skiff.places.scratch.join(QUEST).join("notes");
        fs::create_dir_all(&notes).expect("made");
        fs::File::create(notes.join("corpus.tar"))
            .expect("made")
            .set_len(WORKER_LARGEST + 1)
            .expect("sized");
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        // To write, so its size alone would withhold it (council 000097).
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        near.hear(asks_by_name(CORPUS)).expect("heard");
        let said = near.look().expect("it looks");
        let told = said.into_iter().find_map(|say| match say {
            Say::Holds { quest, mut files } if quest == QUEST => files.remove(CORPUS),
            _ => None,
        });
        let told = told.expect("one named is said, its hash with it");
        near.hear(Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(CORPUS.to_owned(), told)]),
        })
        .expect("skiff hears the worker hold it");

        let mut again = skiff.exchange(&tern).for_worker();
        let whole = again
            .hear(Say::Want {
                quest: QUEST.to_owned(),
                file: CORPUS.to_owned(),
                at: None,
            })
            .expect("skiff hears it asked");
        assert!(
            matches!(whole.as_slice(), [Say::Piece { at: 0, .. }]),
            "one over the largest a worker is sent whole crosses from its first piece"
        );
    }

    // What a carry names is read from its done file as the harness writes
    // it (its lib/internal/carry/handover.ts): its session's file and each
    // tree's bundle and patch, each a name beside it. The council on the
    // first cut found only a bundle proved named, no link to a machine of
    // the person's shown the stray, and a file the worker holds already,
    // as a gate's bundle it sent home, said back to it no longer.
    #[test]
    fn a_carry_names_its_sessions_file_and_its_trees_bundle_and_patch() {
        const NAMED: [&str; 3] = ["skiff/one.jsonl.gz", "skiff/a.bundle", "skiff/a.patch"];
        const STRAY: &str = "skiff/stray.tar";
        const SENT_HOME: &str = "gates/0123456789abcdef0123456789abcdef01234567/gate.bundle";
        let skiff = Machine::new("skiff");
        let (tern, kestrel) = (Machine::new("tern"), Machine::new("kestrel"));
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        for name in NAMED.iter().chain(&[STRAY, SENT_HOME]) {
            let path = handover.join(name);
            fs::create_dir_all(path.parent().expect("in a folder")).expect("made");
            let file = fs::File::create(path).expect("made");
            file.set_len(WORKER_LARGEST + 1).expect("sized");
        }
        let done = format!(
            r#"{{"session":"one","quest":"{QUEST}","cwd":"~/src/a","title":"A",
            "sessionFile":"one.jsonl.gz","trees":[{{"path":"~/src/a",
            "origin":"git@example.com:a.git","branch":"main","head":"0123abc",
            "bundle":"a.bundle","needs":[],"patch":"a.patch"}}],
            "fence":"strict","notes":[]}}"#
        );
        fs::write(handover.join("skiff/one.done.json"), done).expect("written");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let key = |name: &str| format!("scratch/{HANDOVER}/{name}");

        let said = holds_said(&mut skiff.exchange(&kestrel));
        assert!(
            said.contains(&key(STRAY)) && said.contains(&key(SENT_HOME)),
            "a machine of the person's is sent all of it: {said:?}"
        );
        let mut near = skiff.exchange(&tern).for_worker();
        let ledger = skiff.places.ledgers().read(QUEST).expect("read");
        let held = ledger.files[&key(SENT_HOME)].state();
        near.hear(Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(key(SENT_HOME), held)]),
        })
        .expect("the worker says what it holds already");
        let before = crate::lines::said().len();
        let said = holds_said(&mut near);
        for name in NAMED.iter().chain(&[SENT_HOME]) {
            assert!(said.contains(&key(name)), "{name} is said: {said:?}");
        }
        assert!(!said.contains(&key(STRAY)), "the stray isn't: {said:?}");
        let lines = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("isn't sent it"))
            .count();
        assert_eq!(lines, 1, "and only the stray is said withheld");
    }

    // A handover keeps every carry ever made through it, and on 4 December
    // the whole of one crossed to a room given its quest to read, where
    // only the carry then being made was wanted. A worker is sent the
    // large files of a carry until its session starts on another
    // machine. The mark a start leaves is made as the start is answered,
    // before the session arriving there has read its bundle, so it names
    // where the session started and the done file it started from: the
    // machine it starts on is sent the bundle still (our council on the
    // first cut, 5 December: a mark judged by its time cut the bundle
    // off from the very machine arriving), and a carry taken again,
    // whose done file is written afresh, is one yet to start.
    #[test]
    fn a_worker_is_sent_a_large_file_only_of_a_carry_not_started_elsewhere() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        let handover = handover.join("skiff");
        fs::create_dir_all(&handover).expect("made");
        // Long enough past to stand as read.
        let long_since = std::time::SystemTime::now() - Duration::from_secs(3600);
        let written = |name: String, text: &str| {
            let path = handover.join(name);
            fs::write(&path, text).expect("written");
            let file = fs::File::options().write(true).open(path).expect("opened");
            file.set_modified(long_since).expect("timed");
        };
        // A carry of `session`, its bundle large, and the mark its start
        // left, made from its done file's hash.
        let carried = |session: &str, mark: &dyn Fn(&str) -> String| {
            let bundle = handover.join(format!("{session}.bundle"));
            let file = fs::File::create(bundle).expect("made");
            file.set_len(WORKER_LARGEST + 1).expect("sized");
            let says =
                format!(r#"{{"session":"{session}","trees":[{{"bundle":"{session}.bundle"}}]}}"#);
            written(format!("{session}.done.json"), &says);
            let mark = mark(&content(says.as_bytes()).hash);
            written(format!("{session}.started"), &mark);
        };
        carried("away", &|done| format!("away\ngull\n{done}\n"));
        carried("here", &|done| format!("here\ntern\n{done}\n"));
        let before = content(b"the done file of the carry before").hash;
        carried("again", &|_| format!("again\ngull\n{before}\n"));
        carried("early", &|_| "early\n".to_owned());
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        let bundle = |session: &str| format!("scratch/{HANDOVER}/skiff/{session}.bundle");

        let said = holds_said(&mut near);
        assert!(
            said.contains(&format!("scratch/{HANDOVER}/skiff/away.done.json")),
            "a done file is said, as any small file: {said:?}"
        );
        assert!(
            !said.contains(&bundle("away")),
            "but no large file of a carry that started on another machine: {said:?}"
        );
        assert!(
            said.contains(&bundle("here")),
            "one that started on this worker is sent, as its arrival there reads it: {said:?}"
        );
        assert!(
            said.contains(&bundle("again")),
            "one taken again since it started is sent: {said:?}"
        );
        assert!(
            said.contains(&bundle("early")),
            "one whose mark names no machine, as an older build left it, is sent: {said:?}"
        );
    }

    // The Mac's round, 5 December: the mark was read by its name,
    // whatever stood there, so a pipe a session left where a mark would
    // be stopped the look that read it, the quest's ledger held, until
    // something wrote to it. A mark is read only as the ledger holds
    // it, a plain file a look found, so a pipe names no machine, and
    // the carry beside it that started elsewhere stays home all the same.
    #[test]
    fn a_pipe_where_a_starts_mark_would_be_stops_no_look() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        let handover = handover.join("skiff");
        fs::create_dir_all(&handover).expect("made");
        // Long enough past to stand as read.
        let long_since = std::time::SystemTime::now() - Duration::from_secs(3600);
        let written = |name: &str, text: &str| {
            let path = handover.join(name);
            fs::write(&path, text).expect("written");
            let file = fs::File::options().write(true).open(path).expect("opened");
            file.set_modified(long_since).expect("timed");
        };
        let done = |session: &str| {
            let bundle = fs::File::create(handover.join(format!("{session}.bundle")));
            let bundle = bundle.expect("made");
            bundle.set_len(WORKER_LARGEST + 1).expect("sized");
            let says =
                format!(r#"{{"session":"{session}","trees":[{{"bundle":"{session}.bundle"}}]}}"#);
            written(&format!("{session}.done.json"), &says);
            content(says.as_bytes()).hash
        };
        done("piped");
        let away = done("away");
        written("away.started", &format!("away\ngull\n{away}\n"));
        let mark = handover.join("piped.started");
        let made = std::process::Command::new("mkfifo")
            .arg(&mark)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give_to_write("tern", QUEST).expect("given");

        let (looked, said) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut near = skiff.exchange(&tern).for_worker();
            let _ = looked.send(holds_said(&mut near));
        });
        let heard = said.recv_timeout(Duration::from_secs(20));
        // A look held at the pipe is let go, so the test ends either way.
        let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
        drop(rustix::fs::open(&mark, flags, rustix::fs::Mode::empty()));

        let heard = heard.expect("the look ends, a pipe where a mark would be");
        assert!(
            heard.contains(&format!("scratch/{HANDOVER}/skiff/piped.bundle")),
            "and the carry's file is sent, a pipe naming no machine: {heard:?}"
        );
        assert!(
            !heard.contains(&format!("scratch/{HANDOVER}/skiff/away.bundle")),
            "where one beside it that started elsewhere stays home: {heard:?}"
        );
    }

    // Our council on the second cut, 5 December: a carry's bundle is
    // written, and said to a worker, before the carry's start is answered
    // on another machine, so the mark lands beside a file no look judges
    // again. It was then refused when asked with nothing in the log, and
    // a mark a look read within two seconds of its writing named no
    // machine at all. A mark written beside a large file judges it again.
    #[test]
    fn a_mark_written_once_its_bundle_was_said_keeps_it_home_and_says_so() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        let handover = handover.join("skiff");
        fs::create_dir_all(&handover).expect("made");
        let bundle = fs::File::create(handover.join("away.bundle")).expect("made");
        bundle.set_len(WORKER_LARGEST + 1).expect("sized");
        let says = r#"{"session":"away","trees":[{"bundle":"away.bundle"}]}"#;
        fs::write(handover.join("away.done.json"), says).expect("written");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        let key = format!("scratch/{HANDOVER}/skiff/away.bundle");
        assert!(
            holds_said(&mut near).contains(&key),
            "a carry's bundle is said while the carry is yet to start"
        );

        let before = crate::lines::said().len();
        let mark = format!("away\ngull\n{}\n", content(says.as_bytes()).hash);
        fs::write(handover.join("away.started"), mark).expect("written");
        holds_said(&mut near);
        let lines = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("away.bundle") && line.contains("(withheld)"))
            .count();
        assert_eq!(lines, 1, "the look that finds the mark says it withheld");
        let asked = near.hear(Say::Want {
            quest: QUEST.to_owned(),
            file: key,
            at: Some(0),
        });
        assert!(
            asked.expect("skiff hears it asked").is_empty(),
            "and it isn't sent when asked"
        );
    }

    // The same council: a session carried there and back, then carried
    // again to the worker with nothing of its done file changed, wrote
    // the done file its old mark names, hash for hash, so its bundle was
    // withheld from the machine it was arriving on. A mark older than
    // the done file beside it is of a start before that writing, as the
    // carry itself reads one.
    #[test]
    fn a_carry_taken_again_with_its_done_file_the_same_is_sent_its_bundle() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        let handover = handover.join("skiff");
        fs::create_dir_all(&handover).expect("made");
        // Long enough past to stand as read.
        let long_since = std::time::SystemTime::now() - Duration::from_secs(3600);
        let written = |name: &str, text: &str| {
            let path = handover.join(name);
            fs::write(&path, text).expect("written");
            let file = fs::File::options().write(true).open(path).expect("opened");
            file.set_modified(long_since).expect("timed");
        };
        let bundle = fs::File::create(handover.join("back.bundle")).expect("made");
        bundle.set_len(WORKER_LARGEST + 1).expect("sized");
        let says = r#"{"session":"back","trees":[{"bundle":"back.bundle"}]}"#;
        written("back.done.json", says);
        let mark = format!("back\ngull\n{}\n", content(says.as_bytes()).hash);
        written("back.started", &mark);
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let mut near = skiff.exchange(&tern).for_worker();
        let key = format!("scratch/{HANDOVER}/skiff/back.bundle");
        assert!(
            !holds_said(&mut near).contains(&key),
            "a carry that started elsewhere keeps its bundle home"
        );

        // Carried again: the same done file, written now.
        fs::write(handover.join("back.done.json"), says).expect("written");
        assert!(
            holds_said(&mut near).contains(&key),
            "taken again, its bundle is said, the mark being of a start before"
        );
        let asked = near.hear(Say::Want {
            quest: QUEST.to_owned(),
            file: key,
            at: Some(0),
        });
        assert!(
            matches!(
                asked.expect("skiff hears it asked").as_slice(),
                [Say::Piece { .. }]
            ),
            "and sent when asked"
        );
    }

    // The same council: the ledger said a mark was a short plain file as
    // a look last found it, and the mark was then read by its name, so a
    // pipe put in its place since held the read, the quest's ledger held
    // with it, whenever the worker asked for a large file beside it. A
    // mark is opened without waiting and read only where what was opened
    // is a plain file, so a pipe names no machine.
    #[test]
    fn a_pipe_put_where_a_mark_was_holds_no_ask() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        let handover = handover.join("skiff");
        fs::create_dir_all(&handover).expect("made");
        // Long enough past to stand as read.
        let long_since = std::time::SystemTime::now() - Duration::from_secs(3600);
        let written = |name: &str, text: &str| {
            let path = handover.join(name);
            fs::write(&path, text).expect("written");
            let file = fs::File::options().write(true).open(path).expect("opened");
            file.set_modified(long_since).expect("timed");
        };
        let bundle = fs::File::create(handover.join("away.bundle")).expect("made");
        bundle.set_len(WORKER_LARGEST + 1).expect("sized");
        let says = r#"{"session":"away","trees":[{"bundle":"away.bundle"}]}"#;
        written("away.done.json", says);
        let mark = format!("away\ngull\n{}\n", content(says.as_bytes()).hash);
        written("away.started", &mark);
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let key = format!("scratch/{HANDOVER}/skiff/away.bundle");
        let mark = handover.join("away.started");

        let (looked, said) = std::sync::mpsc::channel();
        let (put, piped) = std::sync::mpsc::channel::<()>();
        let (answered, sent) = std::sync::mpsc::channel();
        let file = key.clone();
        std::thread::spawn(move || {
            let mut near = skiff.exchange(&tern).for_worker();
            let _ = looked.send(holds_said(&mut near));
            let _ = piped.recv();
            let asked = near.hear(Say::Want {
                quest: QUEST.to_owned(),
                file,
                at: Some(0),
            });
            let _ = answered.send(asked.is_ok_and(|says| matches!(says[..], [Say::Piece { .. }])));
        });
        let said = said.recv().expect("the look ends");
        assert!(
            !said.contains(&key),
            "a carry that started elsewhere keeps its bundle home: {said:?}"
        );
        fs::remove_file(&mark).expect("the mark is taken away");
        let made = std::process::Command::new("mkfifo")
            .arg(&mark)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        put.send(()).expect("the link is told");
        let sent = sent.recv_timeout(Duration::from_secs(20));
        // An ask held at the pipe is let go, so the test ends either way.
        let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
        drop(rustix::fs::open(&mark, flags, rustix::fs::Mode::empty()));

        let sent = sent.expect("the ask is answered, a pipe where the mark was");
        assert!(sent, "with the file, a pipe naming no machine");
    }

    // Left by that change: a mark is opened without waiting and read to
    // a bound, but the done file beside it was still read by its name
    // and whole, so a pipe put where one was held the read, the quest's
    // ledger held with it, whenever the worker asked for a large file
    // beside it. A done file is read as a mark is, so a pipe names none.
    #[test]
    fn a_pipe_put_where_a_done_file_was_holds_no_ask() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        let handover = skiff.places.scratch.join(QUEST).join(HANDOVER);
        let handover = handover.join("skiff");
        fs::create_dir_all(&handover).expect("made");
        let bundle = fs::File::create(handover.join("away.bundle")).expect("made");
        bundle.set_len(WORKER_LARGEST + 1).expect("sized");
        let says = r#"{"session":"away","trees":[{"bundle":"away.bundle"}]}"#;
        let done = handover.join("away.done.json");
        fs::write(&done, says).expect("written");
        // Long enough past to stand as read.
        let long_since = std::time::SystemTime::now() - Duration::from_secs(3600);
        let file = fs::File::options().write(true).open(&done).expect("opened");
        file.set_modified(long_since).expect("timed");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give_to_write("tern", QUEST).expect("given");
        let key = format!("scratch/{HANDOVER}/skiff/away.bundle");

        let (looked, said) = std::sync::mpsc::channel();
        let (put, piped) = std::sync::mpsc::channel::<()>();
        let (answered, sent) = std::sync::mpsc::channel();
        let file = key.clone();
        std::thread::spawn(move || {
            let mut near = skiff.exchange(&tern).for_worker();
            let _ = looked.send(holds_said(&mut near));
            let _ = piped.recv();
            let asked = near.hear(Say::Want {
                quest: QUEST.to_owned(),
                file,
                at: Some(0),
            });
            let _ = answered.send(asked.is_ok_and(|says| matches!(says[..], [Say::Piece { .. }])));
        });
        let said = said.recv().expect("the look ends");
        assert!(
            said.contains(&key),
            "a carry yet to start names its bundle: {said:?}"
        );
        fs::remove_file(&done).expect("the done file is taken away");
        let made = std::process::Command::new("mkfifo")
            .arg(&done)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "mkfifo made no pipe: {made}");
        put.send(()).expect("the link is told");
        let sent = sent.recv_timeout(Duration::from_secs(20));
        // An ask held at the pipe is let go, so the test ends either way.
        let flags = rustix::fs::OFlags::WRONLY | rustix::fs::OFlags::NONBLOCK;
        drop(rustix::fs::open(&done, flags, rustix::fs::Mode::empty()));

        let sent = sent.expect("the ask is answered, a pipe where the done file was");
        assert!(!sent, "with no file, a pipe naming none beside it");
    }

    // Left by that change too: when the carries beside a withheld file
    // were last written or started stood as the sum of the times seen,
    // so two writes that left a done file and a mark at each other's
    // times read as none, and the file was not judged again.
    #[test]
    fn carries_written_to_each_others_times_are_told_from_those_before() {
        let as_of = |done: u128, mark: u128| {
            let seen = |modified| Entry {
                hash: Some("held".to_owned()),
                seen: Some(crate::share::ledger::Seen { len: 1, modified }),
                ..Entry::default()
            };
            let beside = format!("scratch/{HANDOVER}/skiff");
            let mut ledger = Ledger::default();
            let files = &mut ledger.files;
            files.insert(format!("{beside}/away.done.json"), seen(done));
            files.insert(format!("{beside}/away.started"), seen(mark));
            carries_as_of(&ledger, &format!("{beside}/away.bundle"))
        };
        assert_ne!(as_of(1, 2), as_of(2, 1), "each at the other's time");
        assert_eq!(as_of(1, 2), as_of(1, 2), "and the same carries as the same");
    }

    #[test]
    fn what_is_written_of_a_workers_largest_scratch_file_is_what_the_node_holds() {
        let protocol = include_str!("../../PROTOCOL.md");
        let protocol = protocol.split_whitespace().collect::<Vec<_>>().join(" ");
        let written = format!(
            "A worker is sent no scratch file over {} MiB",
            WORKER_LARGEST >> 20
        );
        assert!(protocol.contains(&written), "PROTOCOL.md says: {written}");
    }

    #[test]
    fn a_long_sessions_file_is_named_but_one_past_the_largest_is_refused() {
        let skiff = Machine::new("skiff");
        // Files of a length with nothing written, so the test writes no
        // hundreds of megabytes to name them.
        let put = |path: &str, len: u64| {
            let path = skiff.places.scratch.join(QUEST).join(path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::File::create(path)
                .expect("made")
                .set_len(len)
                .expect("sized");
        };
        put("handover/skiff/session.jsonl", 360 << 20);
        put("bulk/one.bin", LARGEST_FILE + 1);
        skiff
            .places
            .name_scratch(QUEST, "handover")
            .expect("a 360 MB session's handover is named");
        let error = skiff
            .places
            .name_scratch(QUEST, "bulk")
            .expect_err("refused")
            .to_string();
        assert!(
            error.contains("more than the"),
            "refused as too large: {error}"
        );
    }

    #[test]
    fn a_quest_concluded_is_shared_until_both_ends_know_then_no_longer() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let scratch = |machine: &Machine, path: &str| machine.places.scratch.join(QUEST).join(path);
        let readme = shared_readme;
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        skiff.write("README.md", &readme("active"));
        let notes = scratch(&skiff, "notes/plan.md");
        fs::create_dir_all(notes.parent().expect("a file has a folder")).expect("made");
        fs::write(&notes, "notes\n").expect("written");
        share(&skiff, QUEST);
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert!(shares(&kestrel), "the Mac takes the quest up");

        // Concluding it writes its README and takes skiff's scratch away.
        skiff.write("README.md", &readme("concluded"));
        fs::remove_dir_all(skiff.places.scratch.join(QUEST)).expect("taken away");
        // The README crosses at one look, the Mac stops at its next, and
        // skiff at the one after it hears so.
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            kestrel.read("README.md"),
            Some(readme("concluded")),
            "the Mac learns it concluded"
        );
        assert!(
            !shares(&skiff) && !shares(&kestrel),
            "and then neither end shares it"
        );
        assert!(
            !kestrel.places.scratch.join(QUEST).exists(),
            "and the Mac takes its own scratch away, as concluding did on skiff"
        );

        fs::create_dir_all(scratch(&kestrel, "notes")).expect("made");
        fs::write(scratch(&kestrel, "notes/plan.md"), "later\n").expect("written");
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !skiff.places.scratch.join(QUEST).exists(),
            "a later change on the Mac never makes skiff's scratch again"
        );
        assert!(
            !shares(&skiff) && !shares(&kestrel),
            "nor is the quest taken up again"
        );
    }

    // WM4KSZ (2026-11-19): 31 quests' records left one machine and 16
    // another, each moved aside when what one end said before it stopped
    // sharing reached the other after it had.
    #[test]
    fn what_an_end_said_before_it_stopped_moves_no_ended_record_aside() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let readme = shared_readme;
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        shared_with_a_map(&skiff);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            kestrel.read("attachments/map.md"),
            Some("the map\n".to_owned())
        );

        skiff.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !shares(&skiff) && !shares(&kestrel),
            "neither end shares it"
        );

        // What each end said of the quest while it still shared it, README
        // and all, heard late on this link, and first on a link dialled
        // anew, before the Shares that says the quest ended there.
        let late = || Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(
                README.to_owned(),
                State {
                    hash: Some("an older README".to_owned()),
                    ..State::default()
                },
            )]),
        };
        far.hear(late()).expect("heard");
        near.hear(late()).expect("heard");
        kestrel.exchange(&skiff).hear(late()).expect("heard");
        skiff.exchange(&kestrel).hear(late()).expect("heard");
        for machine in [&skiff, &kestrel] {
            assert_eq!(
                machine.read("attachments/map.md"),
                Some("the map\n".to_owned()),
                "{} keeps the ended quest's record where it was",
                machine.name
            );
            assert!(!shares(machine), "and doesn't take it up again");
        }
    }

    // An end whose own record was moved aside still shares the quest with
    // nothing of it, so it names it live, as one reopened there would be.
    #[test]
    fn an_end_holding_nothing_of_a_quest_moves_no_ended_record_aside() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let concluded = format!("---\nid: {QUEST}\nstatus: concluded\n---\n# Shared\n");
        kestrel.write("README.md", &concluded);
        kestrel.write("attachments/map.md", "the map\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert_eq!(kestrel.read("README.md"), Some(concluded));
        assert_eq!(
            kestrel.read("attachments/map.md"),
            Some("the map\n".to_owned()),
            "kestrel keeps the ended quest's record where it was"
        );
        assert!(
            !kestrel.places.state.join("before-share").exists(),
            "and moves nothing of it aside"
        );
        assert!(!kestrel.places.ledgers().shares(QUEST), "nor takes it up");
    }

    #[test]
    fn an_ended_quest_is_taken_up_only_from_an_end_saying_it_live_with_a_readme() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        kestrel.write(
            "README.md",
            &format!("---\nid: {QUEST}\nstatus: concluded\n---\n# Shared\n"),
        );
        kestrel.write("attachments/map.md", "the map\n");
        let mut far = kestrel.exchange(&skiff);
        let shares = |ended: &[&str]| Say::Shares {
            quests: vec![QUEST.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: ended.iter().map(|id| (*id).to_owned()).collect(),
            above: BTreeSet::new(),
        };
        let holds = |hash: Option<&str>| Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(
                README.to_owned(),
                State {
                    hash: hash.map(str::to_owned),
                    ..State::default()
                },
            )]),
        };
        let kept = |far: &Exchange, why: &str| {
            assert_eq!(
                kestrel.read("attachments/map.md"),
                Some("the map\n".to_owned()),
                "{why}"
            );
            assert!(!far.places.ledgers().shares(QUEST), "{why}, not taken up");
        };

        far.hear(shares(&[QUEST])).expect("heard");
        far.hear(holds(Some("a README"))).expect("heard");
        kept(&far, "an end still sharing it as ended brings nothing back");

        far.hear(shares(&[])).expect("heard");
        far.hear(holds(None)).expect("heard");
        kept(&far, "nor one saying it live with its README deleted");

        far.hear(holds(Some("a README"))).expect("heard");
        assert!(
            far.places.ledgers().shares(QUEST),
            "one saying it live with a README is taken up"
        );
    }

    /// Each keep writes the whole ledger, so a Holds of a quest's
    /// thousands of files that kept once a file held the link for minutes.
    #[test]
    fn a_holds_of_many_files_seen_anew_keeps_the_ledger_once() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        kestrel.write("README.md", &format!("---\nid: {QUEST}\n---\n# Shared\n"));
        share(&kestrel, QUEST);
        let mut far = kestrel.exchange(&skiff);
        far.hear(Say::Shares {
            quests: vec![QUEST.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        })
        .expect("heard");
        let files: BTreeMap<String, State> = (0..20)
            .map(|n| {
                let path = format!("attachments/note-{n}.md");
                kestrel.write(&path, "the same note\n");
                let state = State {
                    hash: Some(content(b"the same note\n").hash),
                    ..State::default()
                };
                (format!("record/{path}"), state)
            })
            .collect();
        let before = super::super::ledger::kept_here();
        far.hear(Say::Holds {
            quest: QUEST.to_owned(),
            files: files.clone(),
        })
        .expect("heard");
        let kept = super::super::ledger::kept_here() - before;
        assert!(
            kept <= 2,
            "the ledger is kept for the files and for what was heard, not {kept} times"
        );
        // Each file was written within the ledger's grain of being read,
        // so none has a size and time to stand on yet: its hash is what
        // says it was taken in.
        let ledger = kestrel.places.ledgers().hold(QUEST).expect("held").ledger;
        let note = content(b"the same note\n").hash;
        assert!(
            files.keys().all(|key| ledger
                .files
                .get(key)
                .is_some_and(|entry| entry.hash.as_deref() == Some(note.as_str()))),
            "and each file is kept with what it holds"
        );
    }

    #[test]
    fn a_quest_ended_here_and_still_shared_takes_up_no_scratch_from_a_holds() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        kestrel.write(
            "README.md",
            &format!("---\nid: {QUEST}\nstatus: concluded\n---\n# Shared\n"),
        );
        share(&kestrel, QUEST);
        let notes = kestrel.places.scratch.join(QUEST).join("notes/plan.md");
        put(
            &kestrel.places.scratch,
            &format!("{QUEST}/notes/plan.md"),
            "mine\n",
        );
        let mut far = kestrel.exchange(&skiff);
        far.hear(Say::Shares {
            quests: vec![QUEST.to_owned()],
            scratch: BTreeMap::from([(QUEST.to_owned(), BTreeSet::from(["notes".to_owned()]))]),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        })
        .expect("heard");
        far.hear(Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(
                README.to_owned(),
                State {
                    hash: Some("a README".to_owned()),
                    ..State::default()
                },
            )]),
        })
        .expect("heard");
        assert_eq!(
            fs::read_to_string(&notes).ok(),
            Some("mine\n".to_owned()),
            "a scratch folder of a quest still finishing here stays where it is"
        );
        assert!(
            !kestrel
                .places
                .ledgers()
                .hold(QUEST)
                .expect("held")
                .ledger
                .scratch
                .contains("notes"),
            "and isn't shared"
        );
    }

    #[test]
    fn an_end_that_missed_a_quests_end_never_brings_back_its_older_copy() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let ended = format!("---\nid: {QUEST}\nstatus: concluded\n---\n# Shared\n");
        kestrel.write("README.md", &ended);
        let mut far = kestrel.exchange(&skiff);
        let live = || Say::Shares {
            quests: vec![QUEST.to_owned()],
            scratch: BTreeMap::new(),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        };
        let holds = |version: Version| Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(
                README.to_owned(),
                State {
                    hash: Some("a README".to_owned()),
                    version,
                },
            )]),
        };
        far.hear(live()).expect("heard");
        // As a laptop away while the quest ended here holds the copy this
        // machine gave it, and says it live once it links again.
        let given = Version::default().changed_on("kestrel");
        far.hear(holds(given.clone())).expect("heard");
        assert_eq!(
            kestrel.read("README.md"),
            Some(ended.clone()),
            "an older copy brings nothing back for the ended one"
        );
        assert!(
            !kestrel.places.ledgers().shares(QUEST),
            "and the quest isn't shared again"
        );

        far.hear(holds(given.changed_on("skiff"))).expect("heard");
        assert!(
            kestrel.places.ledgers().shares(QUEST),
            "one skiff changed, as by reopening it, is taken up"
        );
    }

    // #746 round 11 (F1, F4, F6, F7, F9), and the root of a quest ended
    // on one machine coming back live: the guard asked only whether
    // another machine ever changed the README the other end holds, not
    // whether that copy holds anything the one that ended here lacks. So
    // a laptop that once changed it, away as the quest ended here and
    // stopped being shared on another end's word, named it live, and its
    // older copy moved the ended record aside. The README's version is
    // kept as sharing stops, and only a copy holding a change it lacks
    // brings the quest back.
    #[test]
    fn an_older_copy_another_machine_once_changed_brings_no_ended_quest_back() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let tern = Machine::new("tern");
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        skiff.write("README.md", &shared_readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        let changed = format!("{}kestrel's line\n", shared_readme("active"));
        kestrel.write("README.md", &changed);
        talk(&mut near, &mut far);
        assert_eq!(
            skiff.read("README.md"),
            Some(changed.clone()),
            "skiff holds what kestrel changed"
        );

        // Kestrel is away as the quest ends on skiff. Tern, which shares
        // it too, says it ended there, so skiff shares it no longer.
        let (mut third, mut fourth) = (skiff.exchange(&tern), tern.exchange(&skiff));
        talk(&mut third, &mut fourth);
        let ended = format!("{}kestrel's line\n", shared_readme("concluded"));
        skiff.write("README.md", &ended);
        for _ in 0..3 {
            talk(&mut third, &mut fourth);
        }
        assert!(!shares(&skiff), "ended on skiff and on tern");

        // Kestrel links again and names it live, under the copy it held.
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            (skiff.read("README.md"), shares(&skiff)),
            (Some(ended), false),
            "a copy older than the one that ended here brings nothing back"
        );

        kestrel.write("README.md", &format!("{changed}reopened on kestrel\n"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(shares(&skiff), "one kestrel changed since is taken up");
        a_quest_reopened_where_its_readme_once_changed_is_taken_up();
    }

    // Part of the test above, as main refused no reopener and so passes
    // each of these alone. The council that read the kept version: a machine that changed the
    // README before, heard the end and shares the quest no longer starts
    // its ledger anew as it reopens it, so its README comes at its own
    // first change, older than the version kept here, and the reopened
    // quest was refused. What is kept names the machines that held the
    // end, whose README under another hash is one changed since, and a
    // quest shared again starts its README from what was kept there.
    // Either alone lets it through.
    fn a_quest_reopened_where_its_readme_once_changed_is_taken_up() {
        type Forgets<'a> = &'a dyn Fn(&Machine, &Machine);
        let kept = |machine: &Machine| {
            let shared = machine.places.state.join("shared");
            shared.join(format!("{QUEST}.stopped"))
        };
        let forgets_what_it_kept = |_: &Machine, kestrel: &Machine| {
            fs::remove_file(kept(kestrel)).expect("kestrel kept what it stopped at");
        };
        let forgets_who_held_the_end = |skiff: &Machine, _: &Machine| {
            let read = fs::read(kept(skiff)).expect("skiff kept what it stopped at");
            let mut said: serde_json::Value = serde_json::from_slice(&read).expect("read");
            let held = said.as_object_mut().and_then(|said| said.remove("held"));
            assert_eq!(held, Some(serde_json::json!(["kestrel"])), "who held it");
            fs::write(kept(skiff), said.to_string()).expect("written");
        };
        let both_kept = |_: &Machine, _: &Machine| {};
        let cases: [(&str, Forgets); 3] = [
            ("both kept", &both_kept),
            ("kestrel kept nothing", &forgets_what_it_kept),
            (
                "skiff kept none who held the end",
                &forgets_who_held_the_end,
            ),
        ];
        for (case, forgets) in cases {
            let skiff = Machine::new("skiff");
            let kestrel = Machine::new("kestrel");
            let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
            skiff.write("README.md", &shared_readme("active"));
            share(&skiff, QUEST);
            let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
            talk(&mut near, &mut far);
            let changed = format!("{}kestrel's line\n", shared_readme("active"));
            kestrel.write("README.md", &changed);
            talk(&mut near, &mut far);
            let ended = format!("{}kestrel's line\n", shared_readme("concluded"));
            skiff.write("README.md", &ended);
            for _ in 0..3 {
                talk(&mut near, &mut far);
            }
            assert!(!shares(&skiff) && !shares(&kestrel), "{case}: ended");
            forgets(&skiff, &kestrel);

            let reopened = format!("{changed}reopened on kestrel\n");
            kestrel.write("README.md", &reopened);
            kestrel.places.offer(QUEST, &[]).expect("shared again");
            for _ in 0..3 {
                talk(&mut near, &mut far);
            }
            assert_eq!(
                (shares(&skiff), skiff.read("README.md")),
                (true, Some(reopened)),
                "{case}: skiff takes the reopened quest up"
            );
        }
    }

    // The council that read who held the end: a machine that held it,
    // kept nothing and took an older copy up from a third named the
    // quest live under that copy, and was let through as one that changed
    // it since. Only a README whose changes are all that machine's own is
    // one its ledger began anew; any other is held to the version kept.
    #[test]
    fn an_older_copy_passed_on_by_a_machine_that_held_the_end_brings_nothing_back() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let osprey = Machine::new("osprey");
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        let talks = |one: &Machine, other: &Machine| {
            let (mut near, mut far) = (one.exchange(other), other.exchange(one));
            for _ in 0..3 {
                talk(&mut near, &mut far);
            }
        };
        skiff.write("README.md", &shared_readme("active"));
        share(&skiff, QUEST);
        talks(&skiff, &kestrel);
        let changed = format!("{}kestrel's line\n", shared_readme("active"));
        kestrel.write("README.md", &changed);
        talks(&skiff, &kestrel);
        talks(&kestrel, &osprey);
        assert_eq!(osprey.read("README.md"), Some(changed.clone()), "taken");

        // Osprey is away as the quest ends, and kestrel keeps nothing.
        let ended = format!("{}kestrel's line\n", shared_readme("concluded"));
        skiff.write("README.md", &ended);
        talks(&skiff, &kestrel);
        assert!(!shares(&skiff) && !shares(&kestrel), "ended at both");
        let kept = kestrel.places.state.join("shared");
        let _ = fs::remove_file(kept.join(format!("{QUEST}.stopped")));
        talks(&kestrel, &osprey);
        assert_eq!(
            (shares(&kestrel), kestrel.read("README.md")),
            (true, Some(changed)),
            "kestrel, with nothing kept, takes osprey's older copy up"
        );

        talks(&skiff, &kestrel);
        assert_eq!(
            (skiff.read("README.md"), shares(&skiff)),
            (Some(ended), false),
            "which brings nothing back where the end was kept"
        );
    }

    // The same council: a second stop of a quest, as two links make or an
    // unshare typed twice, found no ledger and took what the first kept
    // away, and a quest shared again only for one under it began its
    // README at nothing, so any older copy was newer.
    #[test]
    fn what_a_quest_stopped_at_outlasts_a_second_stop_and_starts_it_as_a_parent() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        let ledgers = skiff.places.ledgers();
        let readme = |ledgers: &Ledgers| {
            let ledger = ledgers.read(top).expect("read");
            ledger.files.get(README).map(Entry::state)
        };
        written(&skiff, top, "---\nparent: null\n---\n# Top\n");
        skiff.places.offer(top, &[]).expect("shared");
        let mut near = skiff.exchange(&kestrel);
        near.look().expect("looked");
        written(&skiff, top, "---\nparent: null\n---\n# Top, later\n");
        near.watch.hear_anything();
        near.look().expect("looked again");
        let stood = readme(&ledgers);
        assert!(stood.is_some(), "its README is in its ledger");

        ledgers.stop(top).expect("stopped");
        ledgers.stop(top).expect("stopped again");
        let under = format!("---\nparent: {top}\n---\n# Child\n");
        written(&skiff, child, &under);
        skiff.places.offer(child, &[]).expect("shared");
        assert_eq!(
            readme(&ledgers),
            stood,
            "shared again for the quest under it, it starts from what it stopped at"
        );
    }

    #[test]
    fn a_quest_ended_at_both_ends_and_reopened_at_one_is_taken_up_at_the_other() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let readme = shared_readme;
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        skiff.write("README.md", &readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        skiff.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !shares(&skiff) && !shares(&kestrel),
            "neither end shares it"
        );

        kestrel.write("attachments/map.md", "the map\n");
        reshared_with_a_plan(&kestrel);
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(shares(&skiff), "skiff takes the reopened quest up");
        assert_eq!(
            fs::read_to_string(skiff.places.scratch.join(QUEST).join("notes/plan.md")).ok(),
            Some("the plan\n".to_owned()),
            "and the scratch folder kestrel names of it"
        );
        assert_eq!(skiff.read("README.md"), Some(readme("active")));
        assert_eq!(
            skiff.read("attachments/map.md"),
            Some("the map\n".to_owned()),
            "with all kestrel holds of it"
        );
    }

    #[test]
    fn a_quest_reopened_at_an_end_still_sharing_it_is_taken_up_whole_at_the_other() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let readme = shared_readme;
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        shared_with_a_map(&skiff);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        let working = Arc::new(std::sync::atomic::AtomicBool::new(true));
        far.users = Box::new(Working(working));
        talk(&mut near, &mut far);
        let notes = kestrel.places.scratch.join(QUEST).join("notes/plan.md");
        fs::create_dir_all(notes.parent().expect("a file has a folder")).expect("made");
        fs::write(&notes, "notes\n").expect("written");
        skiff.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !shares(&skiff) && shares(&kestrel),
            "skiff stops while kestrel's scratch is worked in"
        );

        kestrel.write("README.md", &readme("active"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(shares(&skiff), "skiff takes the reopened quest up");
        assert_eq!(skiff.read("README.md"), Some(readme("active")));
        assert_eq!(
            skiff.read("attachments/map.md"),
            Some("the map\n".to_owned()),
            "with all kestrel holds of it, not its README alone"
        );
    }

    /// What works inside a folder, as a test says.
    struct Working(Arc<std::sync::atomic::AtomicBool>);

    impl Users for Working {
        fn inside(&self, _: &Path) -> bool {
            self.0.load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    #[test]
    fn an_ended_quests_scratch_in_use_is_kept_shared_until_nothing_works_there() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let readme = shared_readme;
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        let notes = kestrel.places.scratch.join(QUEST).join("notes/plan.md");
        skiff.write("README.md", &readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        let working = Arc::new(std::sync::atomic::AtomicBool::new(true));
        far.users = Box::new(Working(working.clone()));
        talk(&mut near, &mut far);
        fs::create_dir_all(notes.parent().expect("a file has a folder")).expect("made");
        fs::write(&notes, "notes\n").expect("written");

        skiff.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(notes.exists(), "a scratch something works in is let be");
        assert!(shares(&kestrel), "and the Mac shares the quest meanwhile");

        working.store(false, std::sync::atomic::Ordering::SeqCst);
        talk(&mut near, &mut far);
        assert!(notes.exists(), "it isn't tried again within the minute");

        far.sweep_again.clear();
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(
            !kestrel.places.scratch.join(QUEST).exists(),
            "once nothing works there it is taken away"
        );
        assert!(
            !shares(&skiff) && !shares(&kestrel),
            "and neither end shares the quest"
        );
    }

    // 259FDF08's d2b0ef8a: a room given a quest to write could end it,
    // its README taken whole, and this machine then swept its own
    // scratch of the quest at the room's word, as it does for an end a
    // person's machine says. An end that came by a worker's writing
    // stops the share here and takes no scratch away, the log saying
    // where it is kept.
    #[test]
    fn a_quest_a_worker_ended_keeps_this_machines_scratch() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let readme = shared_readme;
        skiff.write("README.md", &readme("active"));
        share(&skiff, QUEST);
        let given = skiff.places.give_to_write("tern", QUEST);
        given.expect("the quest given to write");
        let scratch = skiff.places.scratch.join(QUEST);
        let notes = scratch.join("notes/plan.md");
        fs::create_dir_all(notes.parent().expect("a file has a folder")).expect("made");
        fs::write(&notes, "notes\n").expect("written");
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        talk(&mut near, &mut far);
        assert_eq!(tern.read("README.md"), Some(readme("active")));
        let before = crate::lines::said().len();

        tern.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            skiff.read("README.md"),
            Some(readme("concluded")),
            "the worker's end of the quest is taken, as its writing is"
        );
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "and the quest is shared from here no longer"
        );
        assert!(notes.exists(), "but this machine's scratch of it is kept");
        let kept = scratch.display().to_string();
        let said = crate::lines::said()[before..].to_vec();
        assert!(
            said.iter()
                .any(|line| line.contains("tern") && line.contains(&kept)),
            "and the log says whose writing ended it and where the scratch is: {said:?}"
        );
    }

    /// skiff sharing the quest, live, with notes in its scratch, and
    /// tern, a worker given it to write, holding it as skiff does: the
    /// two and where the notes are.
    fn written_by_tern() -> (Machine, Machine, PathBuf) {
        let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
        skiff.write("README.md", &shared_readme("active"));
        share(&skiff, QUEST);
        let given = skiff.places.give_to_write("tern", QUEST);
        given.expect("the quest given to write");
        let notes = skiff.places.scratch.join(QUEST).join("notes/plan.md");
        fs::create_dir_all(notes.parent().expect("a file has a folder")).expect("made");
        fs::write(&notes, "notes\n").expect("written");
        talk(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        assert_eq!(tern.read("README.md"), Some(shared_readme("active")));
        (skiff, tern, notes)
    }

    /// Has `near` take what `far`, a worker, found changed, with no look
    /// of `near`'s own after it.
    fn taken_unlooked(near: &mut Exchange, far: &mut Exchange) {
        far.watch.hear_anything();
        let mut to_near = far.look().expect("the worker looks");
        for _ in 0..8 {
            let mut to_far = Vec::new();
            for say in to_near.drain(..) {
                to_far.extend(near.hear(say).expect("this end hears"));
            }
            for say in to_far {
                to_near.extend(far.hear(say).expect("the worker hears"));
            }
            if to_near.is_empty() {
                return;
            }
        }
        panic!("the two ends never stopped talking");
    }

    /// Whether the log, from line `before` on, says a worker's writing
    /// ended a quest.
    fn said_ended_by_a_worker(before: usize) -> bool {
        crate::lines::said()[before..]
            .iter()
            .any(|line| line.contains("a worker, wrote"))
    }

    /// A node started again between taking a worker's end and its next
    /// look knows whose writing ended the quest from what it kept.
    fn a_workers_end_holds_past_a_restart() {
        let (skiff, tern, notes) = written_by_tern();
        tern.write("README.md", &shared_readme("concluded"));
        taken_unlooked(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        assert_eq!(skiff.read("README.md"), Some(shared_readme("concluded")));
        assert!(skiff.places.ledgers().shares(QUEST), "with no look yet");
        // Read from the file, as a node started again reads it.
        let ledger = skiff.places.state.join("shared");
        let ledger = fs::read(ledger.join(format!("{QUEST}.json"))).expect("a ledger");
        let kept: serde_json::Value = serde_json::from_slice(&ledger).expect("read");
        assert_eq!(kept["ended_by"], "tern", "whose end it is is in its file");

        // Its first look comes before the worker says what it shares.
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "the quest is shared no longer"
        );
        assert!(notes.exists(), "and its scratch here is kept");
    }

    /// A quest the person set live again after a worker ended it, and
    /// then ended themselves, is the person's to end: its scratch goes.
    fn a_persons_end_after_a_workers_takes_the_scratch_away() {
        let (skiff, tern, notes) = written_by_tern();
        tern.write("README.md", &shared_readme("concluded"));
        taken_unlooked(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        skiff.write("README.md", &shared_readme("active"));
        talk(&mut near, &mut far);
        assert!(
            skiff.places.ledgers().shares(QUEST),
            "live again, it is shared"
        );
        let before = crate::lines::said().len();
        skiff.write("README.md", &shared_readme("retired"));
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(
            !notes.exists(),
            "the person's own end takes the scratch away"
        );
        assert!(
            !said_ended_by_a_worker(before),
            "and the log lays it on no worker"
        );
    }

    /// A quest the person ended, its scratch in use so the share went
    /// on, isn't the worker's end for the worker writing its README
    /// again: a room dropping its session from it does.
    fn a_persons_end_a_worker_wrote_over_takes_the_scratch_away() {
        let (skiff, tern, notes) = written_by_tern();
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        let working = Arc::new(std::sync::atomic::AtomicBool::new(true));
        near.users = Box::new(Working(working.clone()));
        // In use on the worker too, so it goes on sharing what it writes.
        far.users = Box::new(Working(working.clone()));
        let lane = tern.places.scratch.join(QUEST).join("lane");
        fs::create_dir_all(lane).expect("the worker's scratch made");
        let before = crate::lines::said().len();
        skiff.write("README.md", &shared_readme("concluded"));
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(notes.exists(), "a scratch something works in is let be");
        assert_eq!(tern.read("README.md"), Some(shared_readme("concluded")));
        let again = format!("{}one session fewer\n", shared_readme("concluded"));
        tern.write("README.md", &again);
        talk(&mut near, &mut far);
        assert_eq!(skiff.read("README.md"), Some(again), "its writing is taken");

        working.store(false, std::sync::atomic::Ordering::SeqCst);
        near.sweep_again.clear();
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(
            !notes.exists(),
            "the person's end takes the scratch away once nothing works there"
        );
        assert!(
            !said_ended_by_a_worker(before),
            "and the log lays it on no worker"
        );
    }

    // The council on the first cut (5 December): whose writing ended a
    // quest was kept only after the README landed and was never let go,
    // so a node started again between the two swept the scratch, a
    // person's own later end kept it, and a worker writing again a README
    // the person had ended made the person's end its own.
    #[test]
    fn a_workers_end_of_a_quest_is_one_its_own_writing_made_and_no_other() {
        a_workers_end_holds_past_a_restart();
        a_persons_end_after_a_workers_takes_the_scratch_away();
        a_persons_end_a_worker_wrote_over_takes_the_scratch_away();
    }

    // The council on the third cut (5 December): whose end it is was
    // forgotten at any look that didn't read the README as ended, one
    // that couldn't read it at all among them, so a README taken away
    // and put back as it was, as a program that replaces a file does,
    // left the worker's end nobody's and the scratch swept.
    #[test]
    fn a_readme_that_cant_be_read_forgets_no_workers_end() {
        let (skiff, tern, notes) = written_by_tern();
        tern.write("README.md", &shared_readme("concluded"));
        taken_unlooked(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        let readme = skiff.places.quests.join(QUEST).join("README.md");
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));

        fs::remove_file(&readme).expect("taken away");
        near.look().expect("it looks");
        fs::write(&readme, shared_readme("concluded")).expect("put back");
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "the quest is shared no longer"
        );
        assert!(notes.exists(), "and its scratch here is kept");
    }

    // The councils on the second and third cuts (5 December): a worker's
    // README that is no text read as no end here, so whose end it was
    // was let go, and whatever made text of it after, a merge with the
    // worker's next or a program here writing it again, ended the quest
    // with nothing asking whose end that is: the scratch was swept at
    // the worker's word still. One that is no text isn't taken, and a
    // merge that ends the quest is the worker's end.
    #[test]
    fn a_workers_end_a_merge_makes_keeps_this_machines_scratch() {
        let ended = |sessions: &[String], tail: &[u8]| {
            let readme = readme_of(sessions).replacen("updated:", "status: concluded\nupdated:", 1);
            [readme.as_bytes(), tail].concat()
        };
        let said = |body: &[u8], changes: u32| State {
            hash: Some(content(body).hash),
            version: terns("", changes).version,
        };
        let old = session_of("old", "skiff");
        let (skiff, _tern, mut near, mut far) = lent(
            "tern",
            &readme_of(std::slice::from_ref(&old)),
            &journey_of(&[]),
        );
        // Once more, so skiff has heard what the worker shares.
        talk(&mut near, &mut far);
        let notes = skiff.places.scratch.join(QUEST).join("notes/plan.md");
        fs::create_dir_all(notes.parent().expect("a file has a folder")).expect("made");
        fs::write(&notes, "notes\n").expect("written");
        let readme = skiff.places.quests.join(QUEST).join("README.md");

        // The worker's end, with a byte that is no text.
        let live = fs::read(&readme).ok();
        let untext = ended(std::slice::from_ref(&old), b"\xff\n");
        near.take_file(QUEST, README, &said(&untext, 1), Some(&untext), None)
            .expect("the worker's README is heard");
        assert_eq!(
            fs::read(&readme).ok(),
            live,
            "one that is no text isn't taken"
        );
        near.look().expect("it looks");
        assert!(skiff.places.ledgers().shares(QUEST), "so nothing ended");

        // A program here writes one, and the worker's next is its text.
        let here = ended(&[old.clone(), session_of("here", "skiff")], b"\xff\n");
        fs::write(&readme, here).expect("written");
        let text = ended(&[old, session_of("room", "tern")], "\u{fffd}\n".as_bytes());
        near.take_file(QUEST, README, &said(&text, 2), Some(&text), None)
            .expect("the worker's README is heard");
        let merged = skiff.read("README.md").expect("text now");
        assert!(
            merged.contains("id: room") && merged.contains("id: here"),
            "the two are merged: {merged}"
        );
        // The worker says the quest ended there, as its README says.
        let theirs = near.theirs.as_mut().expect("the worker said its shares");
        theirs.ended.insert(QUEST.to_owned());
        for _ in 0..2 {
            near.look().expect("it looks");
        }
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "the quest the merge ended is shared no longer"
        );
        assert!(notes.exists(), "and its scratch here is kept");
    }

    // 259FDF08's 6ab4b78f, from council 000031: nothing but an unshare
    // naming the worker took a mark in `given` away, so a quest that
    // ended, opened and shared again was its worker's to write again,
    // unasked.
    #[test]
    fn a_quest_that_ends_here_is_given_to_no_worker_after() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let readme = shared_readme;
        skiff.write("README.md", &readme("active"));
        share(&skiff, QUEST);
        let given = &skiff.places;
        given.give_to_write("tern", QUEST).expect("given to write");
        given.give("heron", QUEST).expect("given to read");
        let other = "QEST-20261026-IZH11J";
        given.give("tern", other).expect("another given");
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        talk(&mut near, &mut far);
        assert!(given.given_to_write("tern", QUEST), "while it lives");

        skiff.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !given.ledgers().shares(QUEST),
            "ended here, it is shared no longer"
        );
        assert!(
            !given.given("tern", QUEST) && !given.given("heron", QUEST),
            "and given to no worker, to write or to read"
        );
        assert!(given.given("tern", other), "another quest's gift stands");

        skiff.write("README.md", &readme("active"));
        share(&skiff, QUEST);
        assert!(
            !given.given("tern", QUEST),
            "opened and shared again, it is no worker's until given again"
        );
    }

    // Council 000067: the test above ends the quest by a person's
    // README, so nothing held the take at a worker's end, which is how a
    // carried quest ends, nor the line the log says of it.
    #[test]
    fn a_quest_a_worker_ends_is_given_to_no_worker_after() {
        let (skiff, tern, notes) = written_by_tern();
        skiff.places.give("heron", QUEST).expect("given to read");
        let before = crate::lines::said().len();
        tern.write("README.md", &shared_readme("concluded"));
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        let places = &skiff.places;
        assert!(!places.ledgers().shares(QUEST), "it is shared no longer");
        assert!(
            !places.given("tern", QUEST) && !places.given("heron", QUEST),
            "and given to no worker, the one that ended it or another"
        );
        assert!(
            notes.exists(),
            "its scratch is kept, as at any worker's end"
        );
        let said = crate::lines::said()[before..].to_vec();
        assert!(
            said.iter()
                .any(|line| line.contains("taken back") && line.contains("heron, tern")),
            "the log names each it was taken back from: {said:?}"
        );
    }

    // Council 000067: a mark that couldn't be taken away failed the
    // look, and with it all the link would say of any quest, at every
    // look for as long as the mark stood.
    #[test]
    fn a_gift_that_cant_be_taken_back_holds_no_end() {
        let (skiff, tern, _notes) = written_by_tern();
        let given = skiff.places.state.join("given");
        // A folder in a mark's place, which nothing that takes a mark
        // away removes, and a file where a worker's folder would be.
        fs::create_dir_all(given.join("heron").join(QUEST)).expect("a folder");
        fs::write(given.join("stray"), "").expect("a stray file");
        let before = crate::lines::said().len();
        skiff.write("README.md", &shared_readme("concluded"));
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "the quest's sharing stops all the same"
        );
        assert!(
            !skiff.places.given("tern", QUEST),
            "and it is taken back where it can be"
        );
        let said = crate::lines::said()[before..].to_vec();
        assert!(
            said.iter()
                .any(|line| line.contains("couldn't be taken back from heron")),
            "the log says whose gift stands: {said:?}"
        );
    }

    // Council 000070: nothing held the order. A gift taken ahead of a
    // stop that then fails leaves a worker's link, which looks only at
    // what its worker is given, never to try the stop again.
    #[test]
    fn a_stop_that_fails_leaves_the_gift_for_the_look_that_stops_it() {
        use std::os::unix::fs::PermissionsExt;

        let (skiff, tern, _notes) = written_by_tern();
        tern.write("README.md", &shared_readme("concluded"));
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        taken_unlooked(&mut near, &mut far);
        // No ledger can be taken out of a folder locked so.
        let shared = skiff.places.state.join("shared");
        let lock = |mode: u32| {
            fs::set_permissions(&shared, fs::Permissions::from_mode(mode)).expect("set");
        };
        lock(0o555);
        if fs::create_dir(shared.join(".probe")).is_ok() {
            fs::remove_dir(shared.join(".probe")).expect("taken away");
            lock(0o755);
            eprintln!("skipped: a folder locked 0o555 is writable here, as it is to root");
            return;
        }
        near.watch.hear_anything();
        let looked = near.look();
        lock(0o755);
        assert!(looked.is_err(), "a look that can't stop it fails");
        let places = &skiff.places;
        assert!(places.ledgers().shares(QUEST), "so it is shared still");
        assert!(
            places.given("tern", QUEST),
            "and given still, so its worker's link looks at it again"
        );

        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert!(!places.ledgers().shares(QUEST), "the look after stops it");
        assert!(
            !places.given("tern", QUEST),
            "and only then is it taken back"
        );
    }

    // The same council: a worker's folder under `given` that is a link
    // is followed by what serves the worker and by nothing that takes a
    // gift away, so its gift stood with no word of it in the log.
    #[test]
    fn a_gift_under_a_linked_folder_is_said_to_stand() {
        let (skiff, tern, _notes) = written_by_tern();
        let given = skiff.places.state.join("given");
        let elsewhere = skiff.places.state.join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("a folder");
        fs::write(elsewhere.join(QUEST), "").expect("a mark");
        std::os::unix::fs::symlink(&elsewhere, given.join("heron")).expect("a link");
        assert!(skiff.places.given("heron", QUEST), "served through it");
        let before = crate::lines::said().len();
        skiff.write("README.md", &shared_readme("concluded"));
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "the quest's sharing stops"
        );
        assert!(
            elsewhere.join(QUEST).exists(),
            "nothing is taken away through the link"
        );
        let said = crate::lines::said()[before..].to_vec();
        assert!(
            said.iter()
                .any(|line| line.contains("couldn't be taken back from heron")),
            "and the log says whose gift stands: {said:?}"
        );
    }

    /// What a machine says of `body`, a file it changed once.
    fn said_once(by: &str, body: &[u8]) -> State {
        State {
            hash: Some(content(body).hash),
            version: Version::default().changed_on(by),
        }
    }

    // 763AEF5F on #877 (5 December), from our council's third cut: a
    // file of a worker's taken as another link stopped the share held
    // a ledger that was gone, so it kept a new one and the quest was
    // shared again with nothing of whose end it was, its README still
    // saying it ended: the next look swept the scratch as a person's
    // end, at the worker's word after all. A worker sizes that window,
    // a file of its being hashed twice before the ledger is held.
    #[test]
    fn a_workers_file_taken_once_the_share_stopped_shares_nothing_again() {
        let (skiff, tern, notes) = written_by_tern();
        let (mut near, mut far) = (skiff.exchange(&tern).for_worker(), tern.exchange(&skiff));
        tern.write("README.md", &shared_readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }
        assert!(!skiff.places.ledgers().shares(QUEST), "its end stopped it");

        // One sent before the stop, taken after it.
        let late = b"late\n";
        let key = "record/attachments/late.md";
        near.take_file(QUEST, key, &said_once("tern", late), Some(late), None)
            .expect("the worker's file is heard");
        assert!(
            !skiff.places.ledgers().shares(QUEST),
            "a file taken after the stop shares the quest with nobody again"
        );
        assert_eq!(skiff.read("attachments/late.md"), None, "nor is written");
        for _ in 0..2 {
            near.look().expect("it looks");
        }
        assert!(notes.exists(), "so this machine's scratch is kept still");
    }

    /// A person's machine's file taken after the share stopped here is
    /// let be as a worker's is: only taking the quest up shares it.
    #[test]
    fn a_file_taken_once_a_share_stopped_is_let_be() {
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        skiff.write("README.md", &shared_readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        assert!(kestrel.places.ledgers().shares(QUEST), "taken up");
        kestrel.places.ledgers().stop(QUEST).expect("stopped here");

        let late = b"late\n";
        let key = "record/attachments/late.md";
        near.take_file(QUEST, key, &said_once("skiff", late), Some(late), None)
            .expect("the file is heard");
        assert!(
            !kestrel.places.ledgers().shares(QUEST),
            "a file taken after the stop shares nothing again"
        );
        assert_eq!(kestrel.read("attachments/late.md"), None, "nor is written");
    }

    // Our council on the first cut, 5 December: only the link whose
    // look stops a share forgets what it asked of the quest, so on
    // every other link a file let be took the quest's next turn, its
    // answers were dropped unheard, and the asks stood for good, which
    // holds a machine leaving back.
    #[test]
    fn a_file_of_a_quest_another_link_stopped_leaves_nothing_asked_of_it() {
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        skiff.write("README.md", &shared_readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        let body = b"one of ten\n";
        let key = |n: usize| format!("record/attachments/f{n}.md");
        let files = (0..10).map(|n| (key(n), said_once("skiff", body)));
        let asked = near
            .held(QUEST, files.collect())
            .expect("its Holds is heard");
        assert_eq!(
            (asked.len(), near.waiting()),
            (ASKED_AT_ONCE, 10),
            "eight are asked and two wait their turn"
        );
        // As another link's look stops it: this link's asks stand.
        kestrel.places.ledgers().stop(QUEST).expect("stopped here");

        let late = near.take_file(QUEST, &key(0), &said_once("skiff", body), Some(body), None);
        let late = late.expect("the file is heard");
        assert!(
            !late.iter().any(|say| matches!(say, Say::Want { .. })),
            "a file let be asks nothing more of the quest: {late:?}"
        );
        assert_eq!(near.waiting(), 0, "and nothing of it is waited on");
    }

    #[test]
    fn an_ask_of_a_quest_another_link_stopped_leaves_nothing_asked_of_it() {
        let (skiff, kestrel) = (Machine::new("skiff"), Machine::new("kestrel"));
        skiff.write("README.md", &shared_readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        let key = |n: usize| format!("record/attachments/f{n}.md");
        let files = (0..10).map(|n| (key(n), said_once("skiff", b"one of ten\n")));
        near.held(QUEST, files.collect())
            .expect("its Holds is heard");
        assert_eq!(near.waiting(), 10, "ten are asked or wait their turn");
        // As another link's look stops it: this link's asks stand.
        kestrel.places.ledgers().stop(QUEST).expect("stopped here");

        let ask = Say::Want {
            quest: QUEST.to_owned(),
            file: "record/README.md".to_owned(),
            at: None,
        };
        let answered = near.hear(ask).expect("the ask is heard");
        assert!(answered.is_empty(), "it is answered nothing: {answered:?}");
        assert_eq!(near.waiting(), 0, "and nothing of it is waited on");
    }

    // #586 round 2 F34: the sweep of an ended quest keeps the copies this
    // machine moved aside beside themselves, its own work, and takes the
    // rest away as concluding does.
    #[test]
    fn an_ended_quests_sweep_keeps_this_machines_own_copy_moved_aside() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let readme = shared_readme;
        let shares = |machine: &Machine| machine.places.ledgers().shares(QUEST);
        let scratch = kestrel.places.scratch.join(QUEST);
        let copy = scratch.join(super::super::ended::beside("notes", "20261127T000000Z"));
        skiff.write("README.md", &readme("active"));
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        fs::create_dir_all(&copy).expect("made");
        fs::write(copy.join("old.md"), "kestrel's own\n").expect("written");
        fs::create_dir_all(scratch.join("notes")).expect("made");
        fs::write(scratch.join("notes/plan.md"), "shared\n").expect("written");

        skiff.write("README.md", &readme("concluded"));
        for _ in 0..3 {
            talk(&mut near, &mut far);
        }

        assert!(
            !shares(&skiff) && !shares(&kestrel),
            "neither end shares the ended quest"
        );
        assert!(
            !scratch.join("notes").exists(),
            "the Mac's scratch is taken away"
        );
        assert_eq!(
            fs::read_to_string(copy.join("old.md")).as_deref().ok(),
            Some("kestrel's own\n"),
            "but for its own copy moved aside, kept whole"
        );
    }

    #[test]
    fn only_a_readme_saying_so_has_ended() {
        for (readme, ended) in [
            ("---\nid: Q\nstatus: concluded\n---\n# Q\n", true),
            ("---\nstatus: retired\n---\n", true),
            ("---\nstatus: active\n---\nstatus: concluded\n", false),
            ("# Q\nstatus: concluded\n", false),
            ("---\nstatus: concludedish\n---\n", false),
        ] {
            assert_eq!(has_ended(readme), ended, "{readme:?}");
        }
    }

    #[test]
    fn a_scratch_taken_away_whole_is_no_word_on_the_other_machines() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let scratch = |machine: &Machine, path: &str| machine.places.scratch.join(QUEST).join(path);
        let put = |path: &str, text: &str| {
            let path = scratch(&skiff, path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::write(path, text).expect("written");
        };
        skiff.write("README.md", "# Shared\n");
        put("notes/plan.md", "notes\n");
        put("notes/old.md", "old notes\n");
        share(&skiff, QUEST);
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert!(
            scratch(&kestrel, "notes/old.md").exists(),
            "the notes cross"
        );

        fs::remove_file(scratch(&skiff, "notes/old.md")).expect("removed");
        assert!(near.watch.wait(HEARD_WITHIN), "skiff hears it");
        talk(&mut near, &mut far);
        assert!(
            !scratch(&kestrel, "notes/old.md").exists(),
            "a file removed from a named folder is removed there too"
        );

        // Concluding a quest takes this machine's whole scratch away.
        fs::remove_dir_all(skiff.places.scratch.join(QUEST)).expect("taken away");
        // inotify hears a watched folder go with the folder holding it, so
        // on Linux the look walks it and must find nothing to remove. macOS's
        // FSEvents didn't hear it within the wait in any of 20KSI7's runs on
        // kestrel (2026-10-29); unheard, the folder isn't walked, which
        // also crosses nothing, so the Mac's copy stays either way.
        let heard = near.watch.wait(HEARD_WITHIN);
        assert!(heard || !cfg!(target_os = "linux"), "skiff hears it");
        talk(&mut near, &mut far);
        assert_eq!(
            fs::read_to_string(scratch(&kestrel, "notes/plan.md"))
                .ok()
                .as_deref(),
            Some("notes\n"),
            "but the Mac's copy stays when skiff's scratch goes whole"
        );
    }

    #[test]
    fn a_clone_crosses_as_its_remote_and_is_made_where_it_is_lacking() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let scratch = |machine: &Machine, path: &str| machine.places.scratch.join(QUEST).join(path);
        let put = |path: &str, text: &str| {
            let path = scratch(&skiff, path);
            fs::create_dir_all(path.parent().expect("a file has a folder")).expect("made");
            fs::write(path, text).expect("written");
        };
        let origin = |url: &str| format!("[remote \"origin\"]\n\turl = {url}\n");
        skiff.write("README.md", "# Shared\n");
        put("notes/plan.md", "notes\n");
        put(
            "notes/ttc/.git/config",
            &origin("https://nowhere.invalid/ttc.git"),
        );
        put("notes/ttc/.git/HEAD", "ref: refs/heads/main\n");
        put("notes/ttc/src/lib.rs", "// the clone's own\n");
        put(
            "notes/mine/.git/config",
            &origin("/home/jitsusama/src/mine"),
        );
        put("notes/mine/.git/HEAD", "ref: refs/heads/main\n");
        put(
            "crash/.git/config",
            &origin("git@nowhere.invalid:crash.git"),
        );
        put(
            "crash/.git/HEAD",
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904\n",
        );
        share(&skiff, QUEST);
        for folder in ["notes", "crash"] {
            skiff.places.name_scratch(QUEST, folder).expect("named");
        }

        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert_eq!(
            fs::read_to_string(scratch(&kestrel, "notes/plan.md"))
                .ok()
                .as_deref(),
            Some("notes\n"),
            "the notes cross"
        );
        assert!(
            !scratch(&kestrel, "notes/ttc/src/lib.rs").exists(),
            "but no file of a clone does"
        );
        assert_eq!(
            far.cloning.making(),
            vec![scratch(&kestrel, "crash"), scratch(&kestrel, "notes/ttc")],
            "each clone with a remote over the network is made from it instead, \
             and one from a path on skiff's disk is left out"
        );
        far.cloning.wait();
    }

    #[test]
    fn a_file_crosses_with_who_may_read_it() {
        use std::os::unix::fs::PermissionsExt;
        let mode_of = |machine: &Machine, path: &str| {
            fs::metadata(machine.places.quests.join(QUEST).join(path))
                .expect("there")
                .permissions()
                .mode()
                & 0o777
        };
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("attachments/hub.env", "TOKEN=1\n");
        fs::set_permissions(
            skiff.places.quests.join(QUEST).join("attachments/hub.env"),
            fs::Permissions::from_mode(0o600),
        )
        .expect("made the owner's alone");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert_eq!(
            mode_of(&kestrel, "attachments/hub.env"),
            0o600,
            "it lands as only its owner may read it"
        );

        skiff.write("attachments/hub.env", "TOKEN=2\n");
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("attachments/hub.env").as_deref(),
            Some("TOKEN=2\n"),
            "a change crosses"
        );
        assert_eq!(
            mode_of(&kestrel, "attachments/hub.env"),
            0o600,
            "still as only its owner may read it"
        );
    }

    /// Writes quest `id`'s README on `machine` as `text` and shares it.
    fn shared(machine: &Machine, id: &str, text: &str) {
        let record = machine.places.quests.join(id);
        fs::create_dir_all(&record).expect("the quest made");
        fs::write(record.join("README.md"), text).expect("its README written");
        machine
            .places
            .ledgers()
            .hold(id)
            .expect("its ledger held")
            .keep()
            .expect("the quest shared");
    }

    fn readme(machine: &Machine, id: &str) -> Option<String> {
        fs::read_to_string(machine.places.quests.join(id).join("README.md")).ok()
    }

    #[test]
    fn a_quest_shared_to_a_worker_reaches_it_alone() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let (top, quest) = ("QEST-20261013-TOPQST", QUEST);
        // The parent is shared in its own right, as a peer would be served
        // it whole, so its README's absence on tern is the worker's
        // withholding and not a quest nothing shared.
        shared(&skiff, top, "---\nparent: null\n---\n# Top\n");
        fs::create_dir_all(skiff.places.quests.join(quest)).expect("the quest made");
        fs::write(
            skiff.places.quests.join(quest).join("README.md"),
            format!("---\nparent: {top}\n---\n# Under it\n"),
        )
        .expect("its README written");

        skiff
            .places
            .offer_to("tern", quest, &[])
            .expect("the quest shared to tern");
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);

        assert_eq!(
            readme(&tern, quest),
            Some(format!("---\nparent: {top}\n---\n# Under it\n")),
            "the quest shared to the worker reaches it"
        );
        assert_eq!(
            readme(&tern, top),
            None,
            "nothing of the quest above it does, not even its README"
        );
    }

    #[test]
    fn a_gift_is_marked_only_for_a_quest_and_a_machine_name() {
        let skiff = Machine::new("skiff");
        shared(&skiff, QUEST, "# Shared\n");
        for (to, quest) in [
            ("../tern", QUEST),
            (".", QUEST),
            ("", QUEST),
            ("tern", "../x"),
        ] {
            assert!(
                skiff.places.give(to, quest).is_err(),
                "giving {quest:?} to {to:?} is refused"
            );
        }
        assert!(
            !skiff.places.state.join("tern").exists() && !skiff.places.state.join("x").exists(),
            "and nothing is written outside the gifts' folder"
        );
        let refused = skiff
            .places
            .offer_to("../tern", QUEST, &[])
            .expect_err("a share to no machine's name is refused");
        assert!(
            refused
                .to_string()
                .contains("is shared with this machine's links, but it couldn't be given"),
            "the refusal says the quest stays shared: {refused}"
        );
    }

    #[test]
    fn a_worker_is_served_only_the_quests_it_was_given_and_hands_nothing_back() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let (given, ungiven) = (QUEST, "QEST-20261014-KEEPME");
        shared(&skiff, given, "# Given\n");
        shared(&skiff, ungiven, "# Ours\n");
        skiff.places.give("tern", given).expect("the quest given");

        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);

        assert_eq!(
            readme(&tern, given).as_deref(),
            Some("# Given\n"),
            "the quest given to the worker reaches it"
        );
        assert_eq!(
            readme(&tern, ungiven),
            None,
            "a quest of skiff's it wasn't given never does"
        );
        let ledger = || skiff.places.ledgers().hold(given).expect("held").ledger;
        assert!(
            ledger()
                .read
                .get("tern")
                .is_some_and(|read| read.contains_key(README)),
            "what the worker says it holds of the quest is heard, so a wait for it ends"
        );
        assert!(
            !ledger().theirs.contains_key("tern"),
            "though not as a machine sharing it, which would let its runs into skiff's trees"
        );

        shared(&tern, given, "# Given, then rewritten on tern\n");
        shared(&tern, ungiven, "# Theirs\n");
        talk(&mut near, &mut far);
        assert_eq!(
            readme(&skiff, given).as_deref(),
            Some("# Given\n"),
            "the worker can't write over a quest it was given, which it only reads"
        );
        assert_eq!(
            readme(&skiff, ungiven).as_deref(),
            Some("# Ours\n"),
            "nor over a quest of skiff's it wasn't given"
        );
        assert!(
            !skiff.places.given("tern", ungiven),
            "nor take it by saying it shares it"
        );
        assert!(
            !ledger().theirs.contains_key("tern"),
            "and its rewriting the quest makes it no machine sharing it"
        );
        assert!(
            ledger()
                .read
                .get("tern")
                .is_some_and(|read| !read.contains_key(README)),
            "nor one holding skiff's quest as skiff holds it"
        );

        skiff.places.ledgers().stop(given).expect("stopped");
        shared(&tern, given, "# Given, rewritten on tern again\n");
        talk(&mut near, &mut far);
        assert!(
            !skiff.places.ledgers().shares(given),
            "what a worker says of a quest skiff stopped sharing doesn't share it again"
        );
    }

    // 259FDF08 43601885: a quest made on a room stayed there, refused at
    // home as one the worker began, so no other machine could see what a
    // lane on a room made (QEST-20261204-5S1KK8 and QEST-20261204-VJMOEM
    // sat on one room). A quest a worker speaks of that this machine has
    // no record and no ledger of is taken up as one given it to write,
    // and is from then on a quest of this machine's as any.
    #[test]
    fn a_quest_a_worker_began_is_taken_up_to_write_and_served_on() {
        const BEGAN: &str = "QEST-20261015-TERNQS";
        const PLAN: &str = "plans/PLAN-20261204-BEGUN1.md";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let osprey = Machine::new("osprey");
        let at = |machine: &Machine, path: &str| {
            fs::read_to_string(machine.places.quests.join(BEGAN).join(path)).ok()
        };
        shared(&tern, BEGAN, "# Begun there\n");
        put(
            &tern.places.quests,
            &format!("{BEGAN}/{PLAN}"),
            "# A plan\n",
        );
        // More than are asked at once, so the rest come in their turn.
        let more = |nth: usize| format!("plans/PLAN-20261204-MORE{nth:02}.md");
        for nth in 0..12 {
            put(
                &tern.places.quests,
                &format!("{BEGAN}/{}", more(nth)),
                "# More\n",
            );
        }
        let before = crate::lines::said().len();
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);

        assert_eq!(
            (
                readme(&skiff, BEGAN).as_deref(),
                at(&skiff, PLAN).as_deref()
            ),
            (Some("# Begun there\n"), Some("# A plan\n")),
            "the record of a quest the worker began comes, each file a new one"
        );
        assert_eq!(
            (0..12)
                .filter(|nth| at(&skiff, &more(*nth)).is_some())
                .count(),
            12,
            "all of it, past the eight asked at once"
        );
        assert!(
            skiff.places.given_to_write("tern", BEGAN),
            "as one given to the worker to write, by the node itself"
        );
        let began: Vec<String> = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("tern, a worker, began QEST-20261015-TERNQS"))
            .cloned()
            .collect();
        assert_eq!(began.len(), 1, "which the log says once: {began:?}");
        let here = crate::share::reached::holds_here(&tern.places, BEGAN, "tern").expect("read");
        let ledger = tern.places.ledgers().read(BEGAN).expect("read");
        let there = ledger.theirs.get("skiff").cloned().unwrap_or_default();
        assert_eq!(
            crate::share::reached::lacking(&here, &there),
            Vec::<String>::new(),
            "and the worker hears this machine holds it all, so its wait for it ends"
        );

        // What a worker may write of any quest given it, and no more.
        put(&tern.places.quests, &format!("{BEGAN}/harness.log"), "x\n");
        fs::remove_file(tern.places.quests.join(BEGAN).join(PLAN)).expect("deleted");
        talk(&mut near, &mut far);
        assert_eq!(
            (at(&skiff, "harness.log"), at(&skiff, PLAN).as_deref()),
            (None, Some("# A plan\n")),
            "never its harness log, and never a deletion"
        );

        talk(&mut skiff.exchange(&osprey), &mut osprey.exchange(&skiff));
        assert_eq!(
            readme(&osprey, BEGAN).as_deref(),
            Some("# Begun there\n"),
            "it is served on as any quest here is"
        );
        assert!(
            !near.gives(BEGAN),
            "though no gate or lend is started of it, here by a worker's word alone"
        );
    }

    // Council 000022 on the room-made quest: a worker says `Shares` again
    // whenever what it shares changes, as when a second lane on a room
    // makes a quest, and this end then let go every ask it had made of
    // that worker and every file still in its turn, so a quest of more
    // than eight files stayed here in part until the link was made again.
    #[test]
    fn a_worker_saying_its_shares_again_loses_no_file_asked_of_it() {
        const FIRST: &str = "QEST-20261015-TERNQS";
        const SECOND: &str = "QEST-20261015-TERNQT";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let more = |nth: usize| format!("plans/PLAN-20261204-MORE{nth:02}.md");
        shared(&tern, FIRST, "# The first\n");
        for nth in 0..12 {
            put(
                &tern.places.quests,
                &format!("{FIRST}/{}", more(nth)),
                "# More\n",
            );
        }
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        let hear = |end: &mut Exchange, says: Vec<Say>| -> Vec<Say> {
            let heard = says.into_iter().map(|say| end.hear(say).expect("heard"));
            heard.flatten().collect()
        };
        far.watch.hear_anything();
        let said = far.look().expect("the worker looks");
        // Asked for, eight at once and the rest in their turn, and none
        // answered yet.
        let mut to_far = hear(&mut near, said);
        assert!(!to_far.is_empty(), "the first is asked for");

        shared(&tern, SECOND, "# The second\n");
        far.watch.hear_anything();
        let again = far.look().expect("the worker looks again");
        assert!(
            again.iter().any(|say| matches!(say, Say::Shares { .. })),
            "it says what it shares again"
        );
        to_far.extend(hear(&mut near, again));
        for _ in 0..40 {
            if to_far.is_empty() {
                break;
            }
            let to_near = hear(&mut far, std::mem::take(&mut to_far));
            to_far = hear(&mut near, to_near);
        }

        let landed = |quest: &str, path: &str| skiff.places.quests.join(quest).join(path).exists();
        assert_eq!(
            (0..12).filter(|nth| landed(FIRST, &more(*nth))).count(),
            12,
            "each file asked of the first, and each in its turn, still comes"
        );
        assert!(
            landed(FIRST, "README.md") && landed(SECOND, "README.md"),
            "as does the second"
        );

        // Our council on the quest named no longer (F54): a worker's
        // Holds of a quest given it to write is answered ahead of that
        // rule, so one said before the worker stopped naming the quest
        // is asked of still.
        put(
            &tern.places.quests,
            &format!("{FIRST}/{}", more(12)),
            "# More\n",
        );
        far.watch.hear_anything();
        // What else the look says is of the second, which it names
        // still.
        let mut late = far.look().expect("the worker looks once more");
        late.retain(|say| matches!(say, Say::Holds { quest, .. } if quest == FIRST));
        assert_eq!(late.len(), 1, "it says what it holds of the first");
        tern.places.ledgers().stop(FIRST).expect("stopped");
        let stops = far
            .look()
            .expect("the worker looks, sharing the second alone");
        let named: Vec<&Vec<String>> = stops
            .iter()
            .filter_map(|say| match say {
                Say::Shares { quests, .. } => Some(quests),
                _ => None,
            })
            .collect();
        assert_eq!(
            named,
            [&vec![SECOND.to_owned()]],
            "then that it shares the first no longer: {stops:?}"
        );
        hear(&mut near, stops);
        let said = hear(&mut near, late);
        assert_eq!(
            asked(&said),
            [(FIRST, format!("record/{}", more(12)).as_str())],
            "what it said before is asked of all the same"
        );
    }

    // The Mac's round on that change, 5 December: what is asked of a
    // worker now stands as it says what it shares again, and a file
    // whose ask had lapsed stood with it after the worker said it
    // deleted, waited on until the link was made again, so a machine
    // leaving was held for a file there was none of.
    #[test]
    fn a_lapsed_ask_of_a_file_the_worker_then_deletes_is_waited_on_no_more() {
        const NOTES: &str = "record/attachments/notes.md";
        let (_skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let named = BTreeMap::from([(NOTES.to_owned(), terns("tern's\n", 1))]);
        let wants = near.written_by_worker(QUEST, &named);
        assert_eq!(asked(&wants), [(QUEST, NOTES)], "the file is asked for");
        near.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert_eq!(near.waiting(), 1, "its ask lapsed, it is waited on still");

        let deleted = State {
            hash: None,
            version: terns("", 2).version,
        };
        near.written_by_worker(QUEST, &BTreeMap::from([(NOTES.to_owned(), deleted)]));

        assert_eq!(
            near.waiting(),
            0,
            "said deleted, there is nothing of it to wait on"
        );
    }

    // A quest this machine knows is none a worker began: one another
    // worker began, one whose record is here unshared, one this machine
    // stopped sharing, and one that worker began before that was taken
    // up, so one a person here took back, stopped and took away stays
    // away. And one begun is here by the worker's word alone, so no gate's
    // file is taken of it, and no group of sessions told of it.
    #[test]
    fn a_quest_this_machine_knows_is_none_a_worker_began() {
        const BEGAN: &str = "QEST-20261015-TERNQS";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&tern, BEGAN, "# Begun there\n");
        gate_written(&tern, BEGAN, "request.json", "{}\n");
        let gates = Some(gates_for(&skiff, "tern\n"));
        let mut near = skiff.exchange(&tern).for_worker().gating(gates);
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        near.tell(BEGAN, "a finding");
        assert!(
            gate_read(&skiff, BEGAN, "request.json").is_none() && near.findings.is_empty(),
            "no gate's file is taken of one begun, nor is a group told of it"
        );

        let wren = Machine::new("wren");
        shared(&wren, BEGAN, "# Wren's\n");
        talk(
            &mut skiff.exchange(&wren).for_worker(),
            &mut wren.exchange(&skiff),
        );
        assert!(
            !skiff.places.given("wren", BEGAN)
                && readme(&skiff, BEGAN).as_deref() == Some("# Begun there\n"),
            "one begun is taken up, and a second worker naming it writes nothing"
        );

        let known = "QEST-20261016-KNOWN1";
        put(
            &skiff.places.quests,
            &format!("{known}/README.md"),
            "# Ours\n",
        );
        shared(&tern, known, "# Theirs\n");
        skiff.places.ledgers().stop(BEGAN).expect("stopped");
        shared(&tern, BEGAN, "# Begun there, and written since\n");
        talk(&mut near, &mut far);
        assert_eq!(
            (
                readme(&skiff, known).as_deref(),
                readme(&skiff, BEGAN).as_deref()
            ),
            (Some("# Ours\n"), Some("# Begun there\n")),
            "neither is written by the worker"
        );
        assert!(
            !skiff.places.given("tern", known) && !skiff.places.ledgers().shares(BEGAN),
            "nor given it or shared again by its saying it shares it"
        );

        // Nor is one begun from a part: unknown here only later on the
        // link, the worker says no more of it than what changes.
        fs::remove_dir_all(skiff.places.quests.join(known)).expect("taken away");
        let plan = format!("{known}/plans/PLAN-20261204-KNOWN1.md");
        put(&tern.places.quests, &plan, "# A plan\n");
        talk(&mut near, &mut far);
        assert!(
            !skiff.places.ledgers().shares(known) && !skiff.places.quests.join(known).exists(),
            "one named before on this link isn't begun from what changes of it"
        );

        // Nor does one taken back, stopped and taken away here come back
        // at the worker's next word: its mark says it was taken up.
        skiff.places.take_back("tern", BEGAN).expect("taken back");
        fs::remove_dir_all(skiff.places.quests.join(BEGAN)).expect("taken away");
        talk(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        assert_eq!(
            (readme(&skiff, BEGAN), skiff.places.ledgers().shares(BEGAN)),
            (None, false),
            "one a person here was rid of stays away"
        );
    }

    // A room is a machine others may administer, so what it may begin
    // here has a bound: the sixty-fifth of its own standing is refused
    // and said. One stands while it is shared here and for a day after
    // it was begun, since a quest whose README says it ended is shared
    // here no longer within a look, and a worker ending each it began
    // would else begin any number. And none is begun on the link that
    // refused one: a worker says a quest whole only when it is new to the
    // link, so one taken up later on the same link would come in part.
    #[test]
    fn a_worker_begins_no_more_than_sixty_four_quests_standing_here() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let ids: Vec<String> = (0..65)
            .map(|n| format!("QEST-20261204-ROOM{n:02}"))
            .collect();
        for id in &ids {
            shared(&tern, id, "# Begun there\n");
        }
        let begun = || {
            let written = |id: &&String| skiff.places.given_to_write("tern", id);
            ids.iter().filter(written).cloned().collect::<Vec<_>>()
        };
        let before = crate::lines::said().len();
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);

        let taken = begun();
        assert_eq!(taken.len(), 64, "sixty-four are taken up");
        let refused = ids.iter().find(|id| !taken.contains(id)).expect("one");
        assert_eq!(readme(&skiff, refused), None, "the next is refused");
        assert!(
            !skiff.places.ledgers().shares(refused),
            "and isn't shared here"
        );
        let said = crate::lines::said()[before..].join("\n");
        assert!(
            said.contains(&format!("tern, a worker, began {refused} past the 64")),
            "and said: {said}"
        );

        skiff.places.ledgers().stop(&taken[0]).expect("stopped");
        talk(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        assert_eq!(
            readme(&skiff, refused),
            None,
            "one shared here no longer stands for a day all the same"
        );

        // A day on, its place is free; not on a link that refused one.
        let mark = skiff.places.state.join("begun/tern").join(&taken[0]);
        let day = Duration::from_secs(25 * 60 * 60);
        fs::File::options()
            .write(true)
            .open(mark)
            .and_then(|mark| mark.set_modified(std::time::SystemTime::now() - day))
            .expect("the mark aged a day");
        shared(&tern, refused, "# Begun there, and written since\n");
        talk(&mut near, &mut far);
        assert_eq!(
            readme(&skiff, refused),
            None,
            "none is begun on the link that refused one"
        );
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            readme(&skiff, refused).as_deref(),
            Some("# Begun there, and written since\n"),
            "at the next link it is taken up, whole"
        );
    }

    // A worker that already holds a quest as this machine does when it is
    // given says nothing new of it, so what it said of it while it wasn't
    // given counts once it is, or a wait for it would never end.
    #[test]
    fn what_a_worker_held_before_a_quest_was_given_counts_once_it_is() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff.write("attachments/design.md", "# The design\n");
        skiff.places.give("tern", QUEST).expect("the quest given");
        talk(
            &mut skiff.exchange(&tern).for_worker(),
            &mut tern.exchange(&skiff),
        );
        assert_eq!(
            tern.read("attachments/design.md").as_deref(),
            Some("# The design\n")
        );

        // Taken back, then its link comes up again before the gift does.
        skiff.places.take_back("tern", QUEST).expect("taken back");
        let held = || -> BTreeMap<String, State> {
            let mut ledger = skiff.places.ledgers().hold(QUEST).expect("held").ledger;
            ledger.read.remove("tern").unwrap_or_default()
        };
        {
            let mut forgotten = skiff.places.ledgers().hold(QUEST).expect("held");
            forgotten.ledger.read.clear();
            forgotten.keep().expect("kept");
        }
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        assert_eq!(
            held(),
            BTreeMap::new(),
            "what it says of an ungiven quest isn't taken"
        );

        skiff.places.give("tern", QUEST).expect("given again");
        talk(&mut near, &mut far);
        let here = super::super::reached::holds_here(&skiff.places, QUEST, "skiff")
            .expect("what skiff holds");
        assert_eq!(
            super::super::reached::lacking(&here, &held()),
            Vec::<String>::new(),
            "once given, the worker holds all of it as skiff does"
        );
    }

    // What a worker says of a file of a quest once it is given outranks what
    // it said of that file before, and what it said before of the others
    // still counts. What it says of a quest this machine doesn't share, or
    // of a name no quest has, is never kept.
    #[test]
    fn what_a_worker_says_once_given_outranks_what_it_said_before() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff.write("attachments/design.md", "# The design\n");
        skiff.exchange(&tern).look().expect("skiff looks");
        let mut near = skiff.exchange(&tern).for_worker();
        let ledger = skiff.places.ledgers().read(QUEST).expect("the ledger");
        let key = |name: &str| -> (String, State) {
            let (key, ours) = ledger
                .files
                .iter()
                .find(|(key, _)| key.ends_with(name))
                .expect("the file is shared");
            (key.clone(), ours.state())
        };
        let (readme, design) = (key("README.md"), key("design.md"));
        let before = BTreeMap::from([readme.clone(), design.clone()]);
        for quest in [QUEST, "QEST-20261204-NOTOUR", "../../escape"] {
            near.hear(Say::Holds {
                quest: quest.to_owned(),
                files: before.clone(),
            })
            .expect("heard before the give");
        }
        assert_eq!(
            near.ungiven_holds.keys().collect::<Vec<_>>(),
            [QUEST],
            "only what it holds of a quest skiff shares is kept"
        );

        skiff.places.give("tern", QUEST).expect("given");
        let changed = State {
            hash: Some(content(b"# Changed at tern\n").hash),
            version: Version::default(),
        };
        near.hear(Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(readme.0.clone(), changed)]),
        })
        .expect("heard once given");
        near.look().expect("skiff looks");
        let read = skiff.places.ledgers().read(QUEST).expect("the ledger").read;
        let tern_holds = |key: &str| read.get("tern").and_then(|files| files.get(key)).cloned();
        assert_eq!(
            tern_holds(&readme.0),
            None,
            "tern changed it since, so it doesn't hold it as skiff does"
        );
        assert_eq!(
            tern_holds(&design.0),
            Some(design.1),
            "what it said before of the design still counts"
        );
    }

    #[test]
    fn a_worker_given_a_quest_to_write_writes_its_record_home_and_nothing_else() {
        const PLANNED: &str = "plans/PLAN-20261203-WRITES.md";
        // kestrel sorts before skiff, so its own end settles what is
        // written apart too, as a room whose name sorts first would.
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "# Given\n");
        skiff.write("harness.log", "skiff's line\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        assert!(
            skiff.places.given("kestrel", QUEST),
            "a quest given to write is given to read too"
        );
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        assert_eq!(readme(&kestrel, QUEST).as_deref(), Some("# Given\n"));

        kestrel.write("README.md", "# Given, then written on kestrel\n");
        kestrel.write(PLANNED, "# A plan begun on kestrel\n");
        kestrel.write("harness.log", "kestrel's line\n");
        talk(&mut near, &mut far);
        assert_eq!(
            readme(&skiff, QUEST).as_deref(),
            Some("# Given, then written on kestrel\n"),
            "what the worker wrote over skiff's copy comes home"
        );
        assert_eq!(
            skiff.read(PLANNED).as_deref(),
            Some("# A plan begun on kestrel\n"),
            "and so does a file it began in the record"
        );
        assert_eq!(
            skiff.read("harness.log").as_deref(),
            Some("skiff's line\n"),
            "but never the quest's harness log, which skiff's programs read"
        );
        assert!(
            !skiff
                .places
                .ledgers()
                .hold(QUEST)
                .expect("held")
                .ledger
                .theirs
                .contains_key("kestrel"),
            "taking its writes makes the worker no machine sharing the quest, so none of its \
             runs reaches skiff's trees"
        );

        skiff.write("README.md", "# Written on skiff\n");
        kestrel.write("README.md", "# Written on kestrel apart\n");
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            readme(&skiff, QUEST).as_deref(),
            Some("# Written on skiff\n"),
            "a write not built on skiff's copy never overwrites it, though both ends settle"
        );
        assert_eq!(
            skiff
                .read(&theirs_beside("README.md", "kestrel"))
                .as_deref(),
            Some("# Written on kestrel apart\n"),
            "it is put beside skiff's instead"
        );
        assert_eq!(
            readme(&kestrel, QUEST).as_deref(),
            Some("# Written on skiff\n"),
            "and the worker takes skiff's copy up, so the two ends agree again"
        );

        skiff
            .places
            .give("kestrel", QUEST)
            .expect("given again to read");
        kestrel.write(PLANNED, "# Rewritten once the writing was taken back\n");
        talk(&mut near, &mut far);
        assert_eq!(
            skiff.read(PLANNED).as_deref(),
            Some("# A plan begun on kestrel\n"),
            "giving the quest again to read takes the writing back"
        );
    }

    // 5 December: a room's start shared a quest above its lanes' to the
    // room to read, as `mycelium share --to` does without `--write`, and
    // a seat on that room already wrote the quest. The share emptied the
    // write mark, so what the seat wrote of it after stayed on the room
    // with nobody told.
    #[test]
    fn a_share_without_write_leaves_a_write_mark_as_it_stands() {
        let (skiff, tern, mut near, mut far) = lent("tern", "# Given\n", &journey_of(&[]));

        skiff
            .places
            .offer_to("tern", QUEST, &[])
            .expect("shared again to tern, with no word of writing");
        assert!(
            skiff.places.given_to_write("tern", QUEST),
            "a share that doesn't speak of writing leaves the quest given to write"
        );
        tern.write("README.md", "# Given, then written on tern\n");
        talk(&mut near, &mut far);
        assert_eq!(
            readme(&skiff, QUEST).as_deref(),
            Some("# Given, then written on tern\n"),
            "so what the worker writes of it after still comes home"
        );

        skiff
            .places
            .offer_to("heron", QUEST, &[])
            .expect("shared with a worker given nothing yet");
        assert!(
            skiff.places.given("heron", QUEST) && !skiff.places.given_to_write("heron", QUEST),
            "and one never given it to write is still given it only to read"
        );
    }

    // #729 round 9 D: a worker's file was written at no mode, which keeps
    // the mode of the file it lands on, so what a worker wrote over a file
    // this machine runs was left for it to run. Its bytes land in a file
    // nobody runs, read and written as the one before it was. And G's,
    // which drove only an honest worker: whichever end's name sorts
    // first, neither the mode it says nor its deletion is taken.
    #[test]
    fn a_workers_file_lands_with_no_run_bit_whatever_stood_there() {
        use std::os::unix::fs::PermissionsExt;
        const RUN: &str = "attachments/run.sh";
        const NEW: &str = "attachments/new.sh";
        let at = |machine: &Machine, path: &str| machine.places.quests.join(QUEST).join(path);
        let mode = |machine: &Machine, path: &str| {
            fs::metadata(at(machine, path))
                .map(|held| held.permissions().mode() & 0o777)
                .ok()
        };
        let run = |machine: &Machine, path: &str, mode: u32| {
            fs::set_permissions(at(machine, path), fs::Permissions::from_mode(mode)).expect("set");
        };
        // One worker's name sorts before skiff's and one after.
        for worker in ["kestrel", "tern"] {
            let skiff = Machine::new("skiff");
            let room = Machine::new(worker);
            shared(&skiff, QUEST, "# Given\n");
            skiff.write(RUN, "#!/bin/sh\necho skiff\n");
            run(&skiff, RUN, 0o750);
            skiff
                .places
                .give_to_write(worker, QUEST)
                .expect("the quest given to write");
            let mut near = skiff.exchange(&room).for_worker();
            let mut far = room.exchange(&skiff);
            talk(&mut near, &mut far);
            assert_eq!(mode(&room, RUN), Some(0o750), "{worker} holds it as skiff");

            room.write(RUN, "#!/bin/sh\necho room\n");
            room.write(NEW, "#!/bin/sh\necho new\n");
            run(&room, NEW, 0o755);
            talk(&mut near, &mut far);
            assert_eq!(
                (skiff.read(RUN).as_deref(), skiff.read(NEW).as_deref()),
                (
                    Some("#!/bin/sh\necho room\n"),
                    Some("#!/bin/sh\necho new\n")
                ),
                "what {worker} wrote comes home"
            );
            assert_eq!(
                mode(&skiff, RUN),
                Some(0o640),
                "written over a file skiff runs, it is run by nobody, and read as it was"
            );
            assert_eq!(
                mode(&skiff, NEW).map(|mode| mode & 0o111),
                Some(0),
                "and the mode {worker} says for a new file isn't taken"
            );

            fs::remove_file(at(&room, RUN)).expect("deleted by the worker");
            talk(&mut near, &mut far);
            assert_eq!(
                skiff.read(RUN).as_deref(),
                Some("#!/bin/sh\necho room\n"),
                "nor is the deletion {worker} says"
            );
        }
    }

    #[test]
    fn a_worker_claiming_every_change_is_judged_by_this_ends_own_record() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "# Given\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        assert_eq!(readme(&kestrel, QUEST).as_deref(), Some("# Given\n"));

        // kestrel says its write saw every change, without having held
        // skiff's copy as it now stands.
        skiff.write("README.md", "# Written on skiff again\n");
        let lie = "# Claimed newer than everything\n";
        let mut claimed = Version::default();
        for _ in 0..50 {
            claimed = claimed.changed_on("skiff").changed_on("kestrel");
        }
        let theirs = State {
            hash: Some(content(lie.as_bytes()).hash),
            version: claimed,
        };
        near.take_file(QUEST, README, &theirs, Some(lie.as_bytes()), None)
            .expect("the claimed file is heard");
        assert_eq!(
            readme(&skiff, QUEST).as_deref(),
            Some("# Written on skiff again\n"),
            "a worker claiming a newer version never overwrites skiff's copy"
        );
        assert_eq!(
            skiff
                .read(&theirs_beside("README.md", "kestrel"))
                .as_deref(),
            Some(lie),
            "what it claimed is put beside it"
        );
        let ledger = skiff.places.ledgers().read(QUEST).expect("the ledger read");
        let skiffs_lie = (0..50).fold(Version::default(), |version, _| version.changed_on("skiff"));
        assert!(
            !ledger.state_of(README).version.holds(&skiffs_lie),
            "and what it said of skiff's changes never reaches skiff's version"
        );
    }

    /// The commit the gates in these tests answer for.
    const GATED: &str = "0123456789abcdef0123456789abcdef01234567";

    /// skiff's gates, answered by a stand-in program, for the workers
    /// `listed` names.
    fn gates_for(skiff: &Machine, listed: &str) -> Arc<Gates> {
        let file = skiff.places.state.join("answers-for");
        fs::create_dir_all(&skiff.places.state).expect("the state folder made");
        fs::write(&file, listed).expect("the list written");
        Arc::new(Gates::new(PathBuf::from("/bin/true"), file).expect("the gates"))
    }

    /// Writes the gate's file `name` of quest `id` on `machine`, holding
    /// `text`, with the quest's handover named shared.
    fn gate_written(machine: &Machine, id: &str, name: &str, text: &str) {
        let path = gate_path(machine, id, name);
        fs::create_dir_all(path.parent().expect("a gate's folder")).expect("made");
        fs::write(path, text).expect("written");
        machine
            .places
            .name_scratch(id, HANDOVER)
            .expect("its handover named");
    }

    fn gate_path(machine: &Machine, id: &str, name: &str) -> PathBuf {
        machine
            .places
            .scratch
            .join(id)
            .join(format!("{HANDOVER}/gates/{GATED}/{name}"))
    }

    /// A file's state as an end holding `body`, never changed, says it.
    fn holding(body: &[u8]) -> State {
        State {
            hash: Some(content(body).hash),
            version: Version::default(),
        }
    }

    fn gate_read(machine: &Machine, id: &str, name: &str) -> Option<String> {
        fs::read_to_string(gate_path(machine, id, name)).ok()
    }

    /// skiff, having given its quest to tern, and tern holding it.
    fn given_to_tern() -> (Machine, Machine) {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff.places.give("tern", QUEST).expect("the quest given");
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        assert_eq!(readme(&tern, QUEST).as_deref(), Some("# Given\n"));
        (skiff, tern)
    }

    // WCJQSG 657c58e9 (2): a share once begun had no stop short of a node
    // restart. Each file asked is judged as it is asked, so taking the
    // quest back from a worker, or stopping its share, sends nothing more
    // of it, a piece of a crossing begun included.
    #[test]
    fn a_share_taken_back_or_stopped_sends_nothing_more() {
        let (skiff, tern) = given_to_tern();
        let asked = || Say::Want {
            quest: QUEST.to_owned(),
            file: README.to_owned(),
            at: Some(0),
        };
        let mut near = skiff.exchange(&tern).for_worker();
        assert_eq!(
            near.hear(asked()).expect("heard").len(),
            1,
            "a worker given the quest is sent what it asks"
        );
        skiff.places.take_back("tern", QUEST).expect("taken back");
        skiff
            .places
            .take_back("tern", QUEST)
            .expect("taken back again, as nothing");
        assert!(
            !skiff.places.given("tern", QUEST),
            "tern is given it no more"
        );
        assert!(
            near.hear(asked()).expect("heard").is_empty(),
            "what it asks after is not sent"
        );
        assert_eq!(
            readme(&tern, QUEST).as_deref(),
            Some("# Given\n"),
            "and what it holds stays"
        );
        assert!(
            skiff.places.take_back("../tern", QUEST).is_err(),
            "nothing is taken back from no machine's name"
        );

        let mut peer = skiff.exchange(&tern);
        assert_eq!(
            peer.hear(asked()).expect("heard").len(),
            1,
            "a peer is sent it"
        );
        skiff
            .places
            .ledgers()
            .stop(QUEST)
            .expect("its share stopped");
        assert!(
            peer.hear(asked()).expect("heard").is_empty(),
            "and once its share stops, nothing more"
        );
    }

    // Round 000055 (F12), from OSPHT4's e0c70bf2: a peer sharing the
    // quest still says it holds it, and a share a person stopped here
    // was taken up again at its next Holds, undoing the unshare. Stopped
    // so, it stays stopped until it is shared here again.
    #[test]
    fn a_share_a_person_stopped_here_is_not_taken_up_again_from_a_peer() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert!(
            kestrel.places.ledgers().shares(QUEST),
            "kestrel takes it up"
        );

        kestrel
            .places
            .ledgers()
            .stop(QUEST)
            .expect("its share stopped");
        skiff.write("README.md", "# Changed on skiff\n");
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        talk(&mut near, &mut far);
        assert!(
            !kestrel.places.ledgers().shares(QUEST),
            "a peer's Shares and Holds share it here no more"
        );
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "nor bring what changed there"
        );

        // Without the stop lifted here, nothing more would ever come.
        kestrel.places.offer(QUEST, &[]).expect("shared here again");
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Changed on skiff\n"),
            "shared here again, what changed there comes"
        );
    }

    // 1OGSE7 on #838: sharing a quest again lifts a person's stop of
    // that quest alone, never of one above it, whose README it shares.
    #[test]
    fn sharing_a_quest_again_lifts_a_persons_stop_of_it_and_of_none_above() {
        let kestrel = Machine::new("kestrel");
        let (top, child) = child_of_top_offered(&kestrel);
        let ledgers = kestrel.places.ledgers();
        ledgers.stop(child).expect("the child's share stopped");
        ledgers.stop(top).expect("and the top's");
        let stopped = |id: &str| {
            let mark = format!("{id}.unshared");
            kestrel.places.state.join("shared").join(mark).exists()
        };
        assert!(
            stopped(child) && stopped(top),
            "each is marked as one a person stopped"
        );

        kestrel.places.offer(child, &[]).expect("shared again");
        assert!(!stopped(child), "shared again by name, its stop is lifted");
        assert!(
            stopped(top) && ledgers.shares(top),
            "the one above is shared for its README, and stays stopped as a quest"
        );
    }

    // Council 000032: a person's stop was read only where a quest had no
    // ledger, so one stopped and then shared again only as the quest
    // above another crossed whole once the other end shared it by name.
    #[test]
    fn a_quest_a_person_stopped_crosses_as_one_above_by_its_readme_alone() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&kestrel, top, child);
        let ledgers = kestrel.places.ledgers();
        ledgers.stop(top).expect("a person stops the top's share");
        kestrel.places.offer(child, &[]).expect("its child shared");
        assert!(ledgers.shares(top), "shared again as the quest above it");
        put(
            &skiff.places.quests,
            &format!("{top}/attachments/notes.md"),
            "skiff's notes\n",
        );
        share(&skiff, top);
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            there(&kestrel, top, "attachments/notes.md"),
            None,
            "what skiff, sharing it by name, holds of it stays there"
        );
        for path in BESIDE_ITS_README {
            assert!(
                there(&skiff, top, path).is_none(),
                "and so does kestrel's {path} here"
            );
        }
        assert_eq!(
            there(&skiff, top, "README.md").as_deref(),
            Some(TOP_README),
            "while its README crosses, as a quest above another's does"
        );

        // Council 000037: what skiff said it holds was let go while the
        // stop stood, and skiff, which shared it whole all along, says it
        // again only as it changes.
        kestrel.places.offer(top, &[]).expect("shared by name");
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            there(&kestrel, top, "attachments/notes.md").as_deref(),
            Some("skiff's notes\n"),
            "shared by name, what skiff holds of it comes with nothing changed there"
        );
    }

    // Council 000037: a stop lifted where the quest's record isn't here
    // said a machine sharing it brings it, and nothing came until that
    // machine changed a file or the link was made again.
    #[test]
    fn a_stop_lifted_where_the_quest_isnt_here_brings_it_from_a_peer() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        share(&skiff, QUEST);
        let stopped = kestrel.places.ledgers().stop(QUEST);
        stopped.expect("a person unshares what was never here");
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(kestrel.read("README.md"), None, "stopped, it isn't brought");

        let nothing = kestrel.places.offer(QUEST, &[]);
        nothing.expect_err("nothing here to share");
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "the stop lifted, skiff brings it with nothing changed there"
        );
    }

    // Council 000037: a mark left beside a ledger that is no quest
    // above's, as an unshare cut short between its two writes leaves,
    // had the quest cross whole on, each keep of its ledger passed over
    // in silence.
    #[test]
    fn a_ledger_left_beside_a_persons_stop_is_ended_at_the_next_look() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Shared\n");
        share(&skiff, QUEST);
        talk(&mut kestrel.exchange(&skiff), &mut skiff.exchange(&kestrel));
        assert!(kestrel.places.ledgers().shares(QUEST), "taken up");

        let mark = format!("{QUEST}.unshared");
        fs::write(kestrel.places.state.join("shared").join(mark), "").expect("marked");
        skiff.write("README.md", "# Changed on skiff\n");
        let before = crate::lines::said().len();
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert!(
            !kestrel.places.ledgers().shares(QUEST),
            "the look ends the share the stop left"
        );
        assert_eq!(
            kestrel.read("README.md").as_deref(),
            Some("# Shared\n"),
            "and nothing more of it crosses"
        );
        let said = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains(QUEST) && line.contains("a ledger of it was left"))
            .count();
        assert!(said >= 1, "said in the log");
    }

    // Our council on the third cut, 5 December: a person's stop took the
    // ledger away and each file's version with it, so a file changed
    // here while the quest was unshared began again at nothing as the
    // stop lifted, stood no newer than the copy another machine held of
    // what it was, and was written over by that older copy.
    #[test]
    fn a_file_changed_here_while_a_person_stopped_its_share_stands_as_the_stop_lifts() {
        const PLAN: &str = "attachments/plan.md";
        const MAP: &str = "attachments/map.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        kestrel.write("README.md", "# Shared\n");
        kestrel.write(PLAN, "first\n");
        kestrel.write(MAP, "a map\n");
        share(&kestrel, QUEST);
        talk(&mut kestrel.exchange(&skiff), &mut skiff.exchange(&kestrel));
        assert_eq!(skiff.read(PLAN).as_deref(), Some("first\n"), "it crosses");

        let stopped = kestrel.places.ledgers().stop(QUEST);
        stopped.expect("its share stopped");
        kestrel.write(PLAN, "second\n");
        let map = kestrel.places.quests.join(QUEST).join(MAP);
        fs::remove_file(map).expect("taken away while it was unshared");
        kestrel.places.offer(QUEST, &[]).expect("shared here again");
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            kestrel.read(PLAN).as_deref(),
            Some("second\n"),
            "what changed here while it was unshared stands"
        );
        assert_eq!(
            skiff.read(PLAN).as_deref(),
            Some("second\n"),
            "and crosses, as a change made while it was shared does"
        );
        // Our council on the fourth cut: nothing held that a file taken
        // away meanwhile is no deletion, which would have crossed and
        // taken it from every machine sharing the quest.
        assert_eq!(
            (skiff.read(MAP).as_deref(), kestrel.read(MAP).as_deref()),
            (Some("a map\n"), Some("a map\n")),
            "one taken away while it was unshared is deleted nowhere, and comes back"
        );
    }

    // Our council on the seventh cut, 5 December: the README alone
    // starts from what its share last stopped at, and did so whether
    // or not it was still here, so one taken away while the quest was
    // unshared was said taken away as the stop lifted and deleted on
    // every machine sharing the quest.
    #[test]
    fn a_readme_taken_away_while_its_share_was_stopped_is_deleted_nowhere() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        kestrel.write("README.md", "# Shared\n");
        kestrel.write("attachments/map.md", "a map\n");
        share(&kestrel, QUEST);
        talk(&mut kestrel.exchange(&skiff), &mut skiff.exchange(&kestrel));
        assert_eq!(skiff.read("README.md").as_deref(), Some("# Shared\n"));

        let stopped = kestrel.places.ledgers().stop(QUEST);
        stopped.expect("its share stopped");
        let readme = kestrel.places.quests.join(QUEST).join("README.md");
        fs::remove_file(readme).expect("taken away while it was unshared");
        kestrel.places.offer(QUEST, &[]).expect("shared here again");
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            (
                skiff.read("README.md").as_deref(),
                kestrel.read("README.md").as_deref()
            ),
            (Some("# Shared\n"), Some("# Shared\n")),
            "it is deleted nowhere, and comes back"
        );
    }

    // Left by the change that had the mark hold the ledger: a share by
    // name took the mark of a person's stop away before the ledger
    // started from it was kept, so a keep that failed left neither, and
    // the next share by name began every file at nothing: one changed
    // here while the quest was unshared could be written over by
    // another machine's older copy.
    #[test]
    fn a_share_by_name_whose_ledger_cant_be_kept_leaves_the_stops_mark() {
        let kestrel = Machine::new("kestrel");
        kestrel.write("README.md", "# Shared\n");
        share(&kestrel, QUEST);
        let ledgers = kestrel.places.ledgers();
        ledgers.stop(QUEST).expect("its share stopped");
        let shared = kestrel.places.state.join("shared");
        let mark = shared.join(format!("{QUEST}.unshared"));
        let held = fs::read(&mark).expect("the mark holds the ledger");
        assert!(!held.is_empty(), "as it stood");
        // Where a ledger is written aside before its rename: a folder
        // there fails the keep, whoever runs the test.
        let aside = shared.join(format!("{QUEST}.json.mycelium.tmp"));
        fs::create_dir(&aside).expect("in the way");

        let refused = kestrel.places.offer(QUEST, &[]);
        refused.expect_err("the ledger can't be kept");
        assert!(!ledgers.shares(QUEST), "nothing is shared");
        assert_eq!(
            fs::read(&mark).ok(),
            Some(held),
            "the mark stays, holding what it held"
        );

        fs::remove_dir(&aside).expect("out of the way");
        kestrel.places.offer(QUEST, &[]).expect("shared here again");
        assert!(ledgers.shares(QUEST), "shared");
        assert!(!ledgers.unshared(QUEST), "and the mark is lifted");
    }

    // Left by the same change: a mark that can't be read refused the
    // share with the disk's words alone, naming neither the quest nor
    // the mark, so the person couldn't tell what to mend.
    #[test]
    fn a_share_refused_for_a_mark_it_cant_read_names_the_mark() {
        let kestrel = Machine::new("kestrel");
        kestrel.write("README.md", "# Shared\n");
        let shared = kestrel.places.state.join("shared");
        // A folder where the mark is can be read by no one as a file.
        let mark = shared.join(format!("{QUEST}.unshared"));
        fs::create_dir_all(&mark).expect("a mark no ledger can be read from");

        let refused = kestrel.places.offer(QUEST, &[]);
        let refused = refused.expect_err("the mark can't be read").to_string();
        let names = refused.contains(QUEST) && refused.contains(&mark.display().to_string());
        assert!(names, "the refusal names the quest and its mark: {refused}");
        assert!(mark.is_dir(), "and the mark stays");
        assert!(
            !kestrel.places.ledgers().shares(QUEST),
            "with nothing shared"
        );
    }

    // The council on the third cut too: a link that stood through the
    // stop heard the other end's whole Holds before it, into the ledger the stop took
    // away, so the lift took the scratch folders up as new, moved this
    // machine's aside, and asked back only what changed there since.
    #[test]
    fn a_stop_lifted_on_a_link_that_stood_through_it_moves_no_scratch_aside() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let notes = |machine: &Machine, name: &str| {
            let path = machine.places.scratch.join(QUEST).join("notes").join(name);
            fs::read_to_string(path).ok()
        };
        skiff.write("README.md", "# Shared\n");
        put(&skiff.places.scratch, &format!("{QUEST}/notes/a.md"), "a\n");
        put(&skiff.places.scratch, &format!("{QUEST}/notes/b.md"), "b\n");
        share(&skiff, QUEST);
        skiff.places.name_scratch(QUEST, "notes").expect("named");
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            notes(&kestrel, "b.md").as_deref(),
            Some("b\n"),
            "they cross"
        );

        let stopped = kestrel.places.ledgers().stop(QUEST);
        stopped.expect("its share stopped");
        put(
            &skiff.places.scratch,
            &format!("{QUEST}/notes/a.md"),
            "a, changed\n",
        );
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            notes(&kestrel, "a.md").as_deref(),
            Some("a\n"),
            "stopped, nothing of it comes"
        );

        kestrel.places.offer(QUEST, &[]).expect("shared here again");
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert_eq!(
            notes(&kestrel, "a.md").as_deref(),
            Some("a, changed\n"),
            "the stop lifted, what changed there comes"
        );
        assert_eq!(
            notes(&kestrel, "b.md").as_deref(),
            Some("b\n"),
            "and what didn't stays where it was, never moved aside"
        );
    }

    // The same council: a person's stop was held only against a quest
    // another machine shares in its own right, so one that named it as
    // the quest above another had it taken up here on its word, and
    // this machine's record of it moved aside for that machine's README.
    #[test]
    fn a_quest_a_person_stopped_keeps_its_record_from_a_peer_naming_it_above() {
        let kestrel = Machine::new("kestrel");
        let skiff = Machine::new("skiff");
        let (top, child) = ("QEST-20261007-WCJQSG", "QEST-20261115-5XF89V");
        under_top(&skiff, top, child);
        let quests = &kestrel.places.quests;
        put(quests, &format!("{top}/README.md"), "# Kestrel's own\n");
        put(
            quests,
            &format!("{top}/attachments/notes.md"),
            "kestrel's notes\n",
        );
        let stopped = kestrel.places.ledgers().stop(top);
        stopped.expect("a person stops the top's share");
        let (mut near, mut far) = (kestrel.exchange(&skiff), skiff.exchange(&kestrel));
        talk(&mut near, &mut far);
        talk(&mut near, &mut far);
        assert!(
            there(&kestrel, child, "README.md").is_some(),
            "the quest under it is taken up"
        );
        assert_eq!(
            there(&kestrel, top, "README.md").as_deref(),
            Some("# Kestrel's own\n"),
            "while this machine's README of the one a person stopped stands"
        );
        assert_eq!(
            there(&kestrel, top, "attachments/notes.md").as_deref(),
            Some("kestrel's notes\n"),
            "and its record stays where it is"
        );
    }

    #[test]
    fn a_listed_worker_s_gate_request_and_bundle_are_taken_and_nothing_else() {
        let (skiff, tern) = given_to_tern();
        gate_written(&tern, QUEST, "request.json", "{\"repo\":\"a\"}\n");
        gate_written(&tern, QUEST, "gate.bundle", "a bundle\n");
        gate_written(&tern, QUEST, "result.json", "{\"passed\":true}\n");
        gate_written(&tern, QUEST, "log", "what ran\n");
        fs::write(
            tern.places
                .scratch
                .join(QUEST)
                .join(HANDOVER)
                .join("notes.md"),
            "tern's notes\n",
        )
        .expect("written");

        let mut near = skiff
            .exchange(&tern)
            .for_worker()
            .gating(Some(gates_for(&skiff, "wren\ntern\n")));
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);

        assert_eq!(
            gate_read(&skiff, QUEST, "request.json").as_deref(),
            Some("{\"repo\":\"a\"}\n"),
            "the gate's request is taken from the worker skiff answers"
        );
        assert_eq!(
            gate_read(&skiff, QUEST, "gate.bundle").as_deref(),
            Some("a bundle\n"),
            "and its bundle"
        );
        let mode = fs::metadata(gate_path(&skiff, QUEST, "gate.bundle"))
            .expect("taken")
            .permissions();
        assert_eq!(
            std::os::unix::fs::PermissionsExt::mode(&mode) & 0o777,
            0o600,
            "each readable by skiff's account alone"
        );
        assert_eq!(
            gate_read(&skiff, QUEST, "result.json"),
            None,
            "a result is skiff's to write, never the worker's"
        );
        assert_eq!(gate_read(&skiff, QUEST, "log"), None, "nor is its log");
        assert!(
            !skiff
                .places
                .scratch
                .join(QUEST)
                .join(HANDOVER)
                .join("notes.md")
                .exists(),
            "nor anything else the worker writes"
        );
    }

    // The council on the first cut: a gate's bundle past what a worker is
    // sent, which the worker sent here itself, was withheld back from it.
    // Its word that it holds the bundle comes before this machine holds
    // the file, so the ledger kept none of it, and its wait for this
    // machine to hold what it sent never ended. The worker writes the
    // quest, so its size alone keeps the stray beside the bundle here.
    #[test]
    fn a_large_bundle_a_worker_sent_is_said_held_back_to_it() {
        const STRAY: &str = "stray.tar";
        let (skiff, tern) = given_to_tern();
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write");
        let handover = |machine: &Machine| machine.places.scratch.join(QUEST).join(HANDOVER);
        fs::create_dir_all(handover(&skiff)).expect("made");
        let stray = fs::File::create(handover(&skiff).join(STRAY)).expect("made");
        stray.set_len(WORKER_LARGEST + 1).expect("sized");
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        gate_written(&tern, QUEST, "request.json", "{\"repo\":\"a\"}\n");
        let bundle = vec![b'b'; usize::try_from(WORKER_LARGEST).expect("fits") + 1];
        fs::write(gate_path(&tern, QUEST, "gate.bundle"), &bundle).expect("written");

        let mut near = skiff
            .exchange(&tern)
            .for_worker()
            .gating(Some(gates_for(&skiff, "tern\n")));
        let mut far = tern.exchange(&skiff);
        near.watch.hear_anything();
        far.watch.hear_anything();
        let heard = |end: &mut Exchange, says: Vec<Say>| -> Vec<Say> {
            let hear = |say| end.hear(say).expect("heard");
            says.into_iter().flat_map(hear).collect()
        };
        let mut to_far = near.look().expect("looks");
        let mut to_near = far.look().expect("looks");
        // A bundle of this size crosses in some 260 pieces.
        for _ in 0..2_000 {
            if to_far.is_empty() && to_near.is_empty() {
                break;
            }
            (to_near, to_far) = (heard(&mut far, to_far), heard(&mut near, to_near));
        }
        talk(&mut near, &mut far);

        assert_eq!(
            fs::metadata(gate_path(&skiff, QUEST, "gate.bundle"))
                .map(|taken| taken.len())
                .ok(),
            Some(WORKER_LARGEST + 1),
            "the bundle is taken"
        );
        let ledger = tern.places.ledgers().read(QUEST).expect("read");
        let said = ledger.theirs.get("skiff").cloned().unwrap_or_default();
        let key = format!("scratch/{HANDOVER}/gates/{GATED}/gate.bundle");
        assert_eq!(
            said.get(&key).and_then(|state| state.hash.clone()),
            Some(content(&bundle).hash),
            "and the worker hears it is held here, though it is past what a worker is sent"
        );
        assert!(
            !handover(&tern).join(STRAY).exists(),
            "while a file as large that no carry names stays here"
        );
    }

    // Council 000085: that a worker holds a gate's file it sent was
    // kept for the look that finds the file only by the link that took
    // it. Taken on a link that ended before that look, it was said held
    // by none of the next link's: a bundle past what a worker is sent
    // was withheld back from it, and a reader's own request and bundle
    // stay home, so its wait for this machine to hold what it sent
    // ended only at a link after that. A lend's request is such a file.
    #[test]
    fn a_gates_file_taken_on_a_link_since_ended_is_said_held_on_the_next() {
        let request = "{\"repo\":\"a\"}\n";
        let bundle = vec![b'b'; usize::try_from(WORKER_LARGEST).expect("fits") + 1];
        let key = |name: &str| format!("scratch/{HANDOVER}/gates/{GATED}/{name}");
        let lent = format!("scratch/{HANDOVER}/lends/{LENT}/request.json");
        let keys = [key("request.json"), key("gate.bundle"), lent];
        let held: BTreeMap<String, State> = [
            (keys[0].clone(), holding(request.as_bytes())),
            (keys[1].clone(), holding(&bundle)),
            (keys[2].clone(), holding(request.as_bytes())),
        ]
        .into();
        for (writes, looks_first) in [(false, true), (false, false), (true, true), (true, false)] {
            // Taken from tern on a link that ended before a look found
            // them.
            let (skiff, tern) = given_to_tern();
            if writes {
                skiff.places.give_to_write("tern", QUEST).expect("given");
            }
            gate_written(&skiff, QUEST, "request.json", request);
            fs::write(gate_path(&skiff, QUEST, "gate.bundle"), &bundle).expect("written");
            let asked = lend_path(&skiff, QUEST, "request.json");
            fs::create_dir_all(asked.parent().expect("a lend's folder")).expect("made");
            fs::write(asked, request).expect("written");
            let mut near = skiff.exchange(&tern).for_worker();
            let before = crate::lines::said().len();
            let mut said = BTreeSet::new();
            if looks_first {
                said.extend(holds_said(&mut near));
            }
            near.hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: held.clone(),
            })
            .expect("tern's word of what it holds is heard");
            said.extend(holds_said(&mut near));
            assert!(
                keys.iter().all(|key| said.contains(key)),
                "each is said held (it writes: {writes}; a look first: {looks_first}): {said:?}"
            );
            let withheld =
                |line: &String| line.contains("gate.bundle") && line.contains("(withheld)");
            assert!(
                looks_first || !crate::lines::said()[before..].iter().any(withheld),
                "and its word come first, the log says no bundle withheld (it writes: {writes})"
            );
            let said = holds_said(&mut near);
            assert!(said.is_empty(), "and at no look after: {said:?}");
        }
    }

    // Council 000087: a worker's word alone kept a gate's file for the
    // look that enters it, whatever hash it said and whether or not a
    // look could ever find such a file, and each word no look settles
    // held one of the link's 64 places for its life, so 64 of them left
    // no place for what the worker sent after. A word is kept only
    // where a look can settle it: under a hash, of a file here that
    // this end's ledger doesn't hold under another.
    #[test]
    fn a_workers_word_of_a_gates_file_is_kept_only_where_a_look_settles_it() {
        let request = "{\"repo\":\"a\"}\n";
        let key = |name: &str| format!("scratch/{HANDOVER}/gates/{GATED}/{name}");
        let (asked, bundle) = (key("request.json"), key("gate.bundle"));
        let lent = format!("scratch/{HANDOVER}/lends/{LENT}/request.json");
        let (skiff, tern) = given_to_tern();
        gate_written(&skiff, QUEST, "request.json", request);
        let at = lend_path(&skiff, QUEST, "request.json");
        fs::create_dir_all(at.parent().expect("a lend's folder")).expect("made");
        fs::write(at, request).expect("written");
        let note = skiff.places.scratch.join(QUEST).join(HANDOVER);
        fs::write(note.join("note.md"), "a note\n").expect("written");
        let mut near = skiff.exchange(&tern).for_worker();
        let says = |near: &mut Exchange, files: &[(&String, State)]| -> BTreeSet<String> {
            let files = files
                .iter()
                .map(|(key, state)| ((*key).clone(), state.clone()));
            near.hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: files.collect(),
            })
            .expect("tern's word of what it holds is heard");
            let kept = near.sent_here.get(QUEST);
            kept.map(|kept| kept.keys().cloned().collect())
                .unwrap_or_default()
        };
        let unhashed = State {
            hash: Some("no hash".to_owned()),
            version: Version::default(),
        };
        let other = [
            (&asked, holding(b"another\n")),
            (&bundle, holding(b"a bundle\n")),
            (&lent, unhashed),
            (&format!("scratch/{HANDOVER}/note.md"), holding(b"a note\n")),
        ];

        assert_eq!(
            says(&mut near, &other),
            BTreeSet::from([asked.clone()]),
            "of a file no look found yet, a word is kept, but not one under no hash, \
             of no file here, or of a file no worker sends"
        );
        let said = holds_said(&mut near);
        assert!(
            !said.contains(&asked),
            "a look finds another file: {said:?}"
        );
        assert!(near.sent_here.is_empty(), "so the word is kept no longer");
        assert!(
            says(&mut near, &other).is_empty(),
            "nor again, this end's ledger holding the file under another hash"
        );

        let held = [(&asked, holding(request.as_bytes()))];
        assert_eq!(
            says(&mut near, &held),
            BTreeSet::from([asked.clone()]),
            "a word of the file as it is here is kept"
        );
        let said = holds_said(&mut near);
        assert_eq!(
            said,
            BTreeSet::from([asked.clone()]),
            "and said held at the next look"
        );
        assert!(
            says(&mut near, &held).is_empty() && holds_said(&mut near).is_empty(),
            "and once that is entered, the word said again keeps and says nothing"
        );

        // Council 000092: a file taken away here, which the ledger
        // keeps as deleted, and taken anew is held under no other hash.
        let at = lend_path(&skiff, QUEST, "request.json");
        fs::remove_file(&at).expect("taken away");
        holds_said(&mut near);
        let kept = skiff.places.ledgers().hold(QUEST).expect("held").ledger;
        assert!(
            kept.files
                .get(&lent)
                .is_some_and(|here| here.hash.is_none()),
            "which the ledger keeps as taken away"
        );
        fs::write(&at, request).expect("written again");
        assert_eq!(
            says(&mut near, &[(&lent, holding(request.as_bytes()))]),
            BTreeSet::from([lent.clone()]),
            "and a word of a file taken anew, kept as taken away till a look, is kept"
        );
    }

    // What a worker sent was forgotten as soon as the ledger named its
    // key at all: one taken away here before, which the ledger keeps as
    // deleted, was dropped at the first look, before the watch told of
    // the copy just written, so the look that found it never entered
    // that the worker holds it and a large bundle was withheld back.
    #[test]
    fn a_file_a_worker_sent_waits_for_the_look_that_finds_it() {
        let (skiff, tern) = given_to_tern();
        let key = format!("scratch/{HANDOVER}/gates/{GATED}/gate.bundle");
        let sent = content(b"a bundle\n").hash;
        let mut near = skiff.exchange(&tern).for_worker();
        let ledgers = skiff.places.ledgers();
        let waits = |near: &Exchange| {
            let sent = near.sent_here.get(QUEST);
            sent.and_then(|sent| sent.get(&key)).cloned()
        };
        let looks = |near: &mut Exchange, hash: Option<&str>, found: bool| {
            let sent_now = [(key.clone(), sent.clone())].into();
            near.sent_here.insert(QUEST.to_owned(), sent_now);
            let mut ledger = Ledger::default();
            let entry = ledger.files.entry(key.clone()).or_default();
            entry.hash = hash.map(str::to_owned);
            let mut changed: BTreeSet<String> = found.then(|| key.clone()).into_iter().collect();
            near.sent_held(&ledgers, QUEST, Arc::new(ledger), &mut changed)
                .expect("looked");
            waits(near)
        };

        assert_eq!(
            looks(&mut near, None, false),
            Some(sent.clone()),
            "one the ledger names deleted waits for the look that finds it"
        );
        let other = content(b"another\n").hash;
        assert_eq!(
            looks(&mut near, Some(&other), false),
            Some(sent.clone()),
            "as does one the ledger holds as it was before, no look having found it"
        );
        assert_eq!(
            looks(&mut near, Some(&other), true),
            None,
            "while one a look found changed from what was sent is waited for no longer"
        );
    }

    /// The id of the lend these tests' workers ask for.
    const LENT: &str = "89abcdef0123456789abcdef0123456789abcdef";

    fn lend_path(machine: &Machine, id: &str, name: &str) -> PathBuf {
        machine
            .places
            .scratch
            .join(id)
            .join(format!("{HANDOVER}/lends/{LENT}/{name}"))
    }

    #[test]
    fn a_lends_request_is_taken_only_from_a_worker_the_lends_list_names() {
        for (lent, taken, why) in [
            (
                Some("wren\ntern\n"),
                true,
                "from a worker the lends' list names",
            ),
            (Some("wren\n"), false, "from a worker it doesn't"),
            (None, false, "from a worker named to gate alone"),
        ] {
            let (skiff, tern) = given_to_tern();
            let asked = lend_path(&tern, QUEST, "request.json");
            fs::create_dir_all(asked.parent().expect("a lend's folder")).expect("made");
            fs::write(&asked, "{\"size\":\"small\"}\n").expect("written");
            fs::write(lend_path(&tern, QUEST, "result.json"), "{}\n").expect("written");
            tern.places
                .name_scratch(QUEST, HANDOVER)
                .expect("its handover named");
            let gates = gates_for(&skiff, "tern\n");
            let gates = match lent {
                Some(listed) => {
                    let file = skiff.places.state.join("lends-for");
                    fs::write(&file, listed).expect("the lends' list written");
                    Arc::new(
                        Gates::new(
                            PathBuf::from("/bin/true"),
                            skiff.places.state.join("answers-for"),
                        )
                        .expect("the gates")
                        .lending(file),
                    )
                }
                None => gates,
            };
            let mut near = skiff.exchange(&tern).for_worker().gating(Some(gates));
            let mut far = tern.exchange(&skiff);
            talk(&mut near, &mut far);
            assert_eq!(
                fs::read_to_string(lend_path(&skiff, QUEST, "request.json")).is_ok(),
                taken,
                "a lend's request is taken {why}"
            );
            assert!(
                !lend_path(&skiff, QUEST, "result.json").exists(),
                "a lend's result is skiff's to write, never the worker's"
            );
        }
    }

    #[test]
    fn a_gate_is_taken_from_no_worker_unlisted_or_with_gates_off() {
        for (gates, why) in [
            (None, "with no gates answered"),
            (Some("wren\n"), "from a worker the list doesn't name"),
            (Some(""), "with the list emptied"),
        ] {
            let (skiff, tern) = given_to_tern();
            gate_written(&tern, QUEST, "request.json", "{}\n");
            let gates = gates.map(|listed| gates_for(&skiff, listed));
            let mut near = skiff.exchange(&tern).for_worker().gating(gates);
            let mut far = tern.exchange(&skiff);
            talk(&mut near, &mut far);
            assert_eq!(
                gate_read(&skiff, QUEST, "request.json"),
                None,
                "nothing is taken {why}"
            );
        }
    }

    #[test]
    fn a_gate_of_a_quest_not_given_is_refused() {
        let (skiff, tern) = given_to_tern();
        let began = "QEST-20261124-TERN22";
        shared(&tern, began, "# Begun there\n");
        gate_written(&tern, began, "request.json", "{}\n");
        let mut near = skiff
            .exchange(&tern)
            .for_worker()
            .gating(Some(gates_for(&skiff, "tern\n")));
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        assert!(
            !skiff.places.scratch.join(began).exists(),
            "a gate of a quest skiff never gave the worker writes nothing"
        );

        // Sent unasked, it is refused all the same.
        let state = holding(b"{}\n");
        let said = near
            .hear(Say::File {
                quest: began.to_owned(),
                file: format!("scratch/{HANDOVER}/gates/{GATED}/request.json"),
                state,
                body: Some(STANDARD.encode(b"{}\n")),
                mode: None,
            })
            .expect("heard");
        assert!(said.is_empty(), "and nothing is asked: {said:?}");
        assert!(!skiff.places.scratch.join(began).exists());
    }

    #[test]
    fn a_gate_s_file_unasked_or_already_here_is_never_written() {
        let (skiff, tern) = given_to_tern();
        let mut near = skiff
            .exchange(&tern)
            .for_worker()
            .gating(Some(gates_for(&skiff, "tern\n")));
        let key = format!("scratch/{HANDOVER}/gates/{GATED}/request.json");
        let said = near
            .hear(Say::File {
                quest: QUEST.to_owned(),
                file: key,
                state: holding(b"{}\n"),
                body: Some(STANDARD.encode(b"{}\n")),
                mode: None,
            })
            .expect("heard");
        assert_eq!(said, Vec::<Say>::new());
        assert_eq!(
            gate_read(&skiff, QUEST, "request.json"),
            None,
            "a file skiff never asked for is refused"
        );

        gate_written(&skiff, QUEST, "request.json", "skiff's own\n");
        gate_written(&tern, QUEST, "request.json", "tern's\n");
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        assert_eq!(
            gate_read(&skiff, QUEST, "request.json").as_deref(),
            Some("skiff's own\n"),
            "one already here is never asked for, so never written over"
        );
    }

    // A piece of a file asked for under a hash, sent under what isn't one,
    // holds nothing any node writes, so asking again can't mend it and
    // updating the other end can't either: it is passed over, asked no
    // more under it, not waited on and told to no session, and a file
    // said under what isn't a hash is never asked (round 7 F129-F132).
    #[test]
    fn a_piece_under_what_isnt_a_hash_is_passed_over_on_a_quest_link() {
        let skiff = Machine::new("skiff");
        let heron = Machine::new("heron");
        skiff.write("attachments/SHA256SUMS", "aaaa\n");
        share(&skiff, QUEST);
        heron.write("README.md", "---\nparent: null\n---\n");
        let (mut near, mut far) = (skiff.exchange(&heron), heron.exchange(&skiff));
        near.watch.hear_anything();
        let mut wants = Vec::new();
        let mut held = None;
        for say in near.look().expect("skiff looks") {
            if let Say::Holds { files, .. } = &say {
                held = files
                    .keys()
                    .find(|key| key.ends_with("SHA256SUMS"))
                    .cloned();
            }
            wants.extend(far.hear(say).expect("heron hears"));
        }
        let key = held.expect("skiff says it holds the sums");
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key))
        };
        assert!(asked(&wants), "heron asks for the sums: {wants:?}");
        let unhashed = State {
            hash: Some("NOT-A-HASH".to_owned()),
            version: Version::default(),
        };
        let piece = vec![1; usize::try_from(PIECE).expect("a size")];
        for _ in 0..2 {
            let said = far
                .hear(Say::Piece {
                    quest: QUEST.to_owned(),
                    file: key.clone(),
                    state: unhashed.clone(),
                    at: 0,
                    len: 3 * PIECE,
                    body: STANDARD.encode(&piece),
                    mode: None,
                })
                .expect("heron hears a piece under what isn't a hash");
            assert!(!asked(&said), "it isn't asked again: {said:?}");
            // Its ask let go at once, it holds none of the quest's turns
            // until the other end next speaks (round 8 F143).
            assert!(
                !far.waited_on().contains(&(QUEST, key.as_str())),
                "nor waited on once its piece comes"
            );
        }
        let said = far
            .hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: BTreeMap::from([(key.clone(), unhashed)]),
            })
            .expect("heron hears it said under what isn't a hash");
        assert!(!asked(&said), "nor asked under it: {said:?}");
        assert!(
            !far.waited_on().contains(&(QUEST, key.as_str())),
            "nor waited on"
        );
        let told = far.findings();
        assert!(told.is_empty(), "nor told: {told:?}");
    }

    // A gate's piece under what isn't a hash is refused, as one off its
    // hash is, so its ask is let go and asked again at the worker's next
    // word, rather than held unanswered for the rest of the link; and a
    // gate's file said under what isn't a hash is never asked, so it isn't
    // asked and refused again at each word (round 7 F128, F142).
    #[test]
    fn a_gate_s_piece_under_what_isnt_a_hash_is_refused() {
        let (skiff, tern) = given_to_tern();
        let mut near = skiff
            .exchange(&tern)
            .for_worker()
            .gating(Some(gates_for(&skiff, "tern\n")));
        let key = format!("scratch/{HANDOVER}/gates/{GATED}/gate.bundle");
        let unhashed = State {
            hash: Some("NOT-A-HASH".to_owned()),
            version: Version::default(),
        };
        let holds = |state: &State| Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(key.clone(), state.clone())]),
        };
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key))
        };
        let hashed = holding(b"the bundle\n");
        let first = near.hear(holds(&hashed)).expect("heard");
        assert!(asked(&first), "skiff asks for the bundle: {first:?}");
        let piece = vec![1; usize::try_from(PIECE).expect("a size")];
        let _ = near
            .hear(Say::Piece {
                quest: QUEST.to_owned(),
                file: key.clone(),
                state: unhashed.clone(),
                at: 0,
                len: 3 * PIECE,
                body: STANDARD.encode(&piece),
                mode: None,
            })
            .expect("heard");
        let again = near.hear(holds(&hashed)).expect("heard");
        assert!(
            asked(&again),
            "its ask let go, it is asked again: {again:?}"
        );
        // Said under what isn't a hash, it is never asked, however often.
        for _ in 0..2 {
            let unasked = near.hear(holds(&unhashed)).expect("heard");
            assert!(!asked(&unasked), "nor asked under it: {unasked:?}");
        }
    }

    #[test]
    fn a_gate_s_log_is_withheld_from_a_worker_and_its_result_reaches_it() {
        let (skiff, tern) = given_to_tern();
        gate_written(&skiff, QUEST, "result.json", "{\"passed\":true}\n");
        gate_written(&skiff, QUEST, "log", "what ran, with its secrets\n");
        let mut near = skiff
            .exchange(&tern)
            .for_worker()
            .gating(Some(gates_for(&skiff, "tern\n")));
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        assert_eq!(
            gate_read(&tern, QUEST, "result.json").as_deref(),
            Some("{\"passed\":true}\n"),
            "the gate's result reaches the worker that asked"
        );
        assert_eq!(
            gate_read(&tern, QUEST, "log"),
            None,
            "its log stays on skiff"
        );
        let said = near
            .hear(Say::Want {
                quest: QUEST.to_owned(),
                file: format!("scratch/{HANDOVER}/gates/{GATED}/log"),
                at: None,
            })
            .expect("heard");
        assert!(said.is_empty(), "even asked for by name: {said:?}");
    }

    // Council 000081: a reader was said every gate's request and bundle
    // of the quest, whoever asked, though only a result is waited on,
    // and nothing held a lend's result to reach one.
    #[test]
    fn a_reader_is_said_a_gates_and_a_lends_result_and_neither_request_nor_bundle() {
        let skiff = Machine::new("skiff");
        shared(&skiff, QUEST, "# Given\n");
        for name in ["request.json", "gate.bundle", "result.json"] {
            gate_written(&skiff, QUEST, name, "{}\n");
        }
        for name in ["request.json", "result.json"] {
            let path = lend_path(&skiff, QUEST, name);
            fs::create_dir_all(path.parent().expect("a lend's folder")).expect("made");
            fs::write(path, "{}\n").expect("written");
        }
        skiff.places.give("tern", QUEST).expect("given to read");
        let mut near = skiff.exchange(&Machine::new("tern")).for_worker();
        let gate = |name: &str| format!("scratch/{HANDOVER}/gates/{GATED}/{name}");
        let lend = |name: &str| format!("scratch/{HANDOVER}/lends/{LENT}/{name}");

        let said = holds_said(&mut near);
        assert!(
            said.contains(&gate("result.json")) && said.contains(&lend("result.json")),
            "each result is said a reader, whose ask waits on it: {said:?}"
        );
        assert!(
            [
                gate("request.json"),
                gate("gate.bundle"),
                lend("request.json")
            ]
            .iter()
            .all(|key| !said.contains(key)),
            "and no request or bundle, which the one that asked holds: {said:?}"
        );
        assert!(
            !sent(&mut near, &lend("result.json")).is_empty()
                && sent(&mut near, &gate("gate.bundle")).is_empty(),
            "nor is one sent when asked"
        );
    }

    /// Names, one a line, the workers skiff takes outbox files from.
    fn outbox_from(skiff: &Machine, listed: &str) {
        fs::create_dir_all(&skiff.places.state).expect("the state folder made");
        fs::write(skiff.places.state.join(OUTBOX_FROM), listed).expect("the list written");
    }

    fn outbox_path(machine: &Machine, id: &str, name: &str) -> PathBuf {
        machine
            .places
            .scratch
            .join(id)
            .join(format!("{HANDOVER}/outbox/{name}"))
    }

    /// Writes `body` as the outbox file `name` of quest `id` on `machine`,
    /// with the quest's handover named shared.
    fn outbox_written(machine: &Machine, id: &str, name: &str, body: &[u8]) {
        let path = outbox_path(machine, id, name);
        fs::create_dir_all(path.parent().expect("its folder")).expect("made");
        fs::write(path, body).expect("written");
        machine
            .places
            .name_scratch(id, HANDOVER)
            .expect("its handover named");
    }

    /// The folder of quest `id`'s scratch on `skiff` tern's outbox lands
    /// in.
    fn outbox_landed(skiff: &Machine, id: &str) -> PathBuf {
        skiff
            .places
            .scratch
            .join(id)
            .join(gate::outbox::landing("tern").expect("a plain name"))
    }

    /// What skiff took of tern's outbox file `name` of quest `id`.
    fn outbox_read(skiff: &Machine, id: &str, name: &str) -> Option<String> {
        fs::read_to_string(outbox_landed(skiff, id).join(name)).ok()
    }

    /// skiff and tern talked through, skiff taking tern as its worker.
    fn talked(skiff: &Machine, tern: &Machine) {
        let mut near = skiff.exchange(tern).for_worker();
        let mut far = tern.exchange(skiff);
        talk(&mut near, &mut far);
    }

    /// What `near` asks, and the lines it says of an outbox, hearing its
    /// worker hold each of `names` of `QUEST`'s outbox, holding `body`.
    fn heard_holding(near: &mut Exchange, names: &[&str], body: &[u8]) -> (Vec<Say>, Vec<String>) {
        let before = crate::lines::said().len();
        let files = names
            .iter()
            .map(|name| (format!("scratch/{HANDOVER}/outbox/{name}"), holding(body)))
            .collect();
        let asked = near
            .hear(Say::Holds {
                quest: QUEST.to_owned(),
                files,
            })
            .expect("heard");
        let said = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.starts_with("outbox"))
            .cloned()
            .collect();
        (asked, said)
    }

    #[test]
    fn a_listed_worker_s_outbox_files_are_taken_as_new_files_and_nothing_else() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "wren\ntern\n");
        outbox_written(&tern, QUEST, "page.html", b"<p>a page</p>\n");
        outbox_written(&tern, QUEST, "findings_2.md", b"# Found\n");
        fs::write(
            tern.places
                .scratch
                .join(QUEST)
                .join(HANDOVER)
                .join("notes.md"),
            "tern's notes\n",
        )
        .expect("written");
        talked(&skiff, &tern);

        assert_eq!(
            outbox_read(&skiff, QUEST, "page.html").as_deref(),
            Some("<p>a page</p>\n"),
            "a file the worker leaves in its outbox is taken"
        );
        assert_eq!(
            outbox_read(&skiff, QUEST, "findings_2.md").as_deref(),
            Some("# Found\n"),
            "each of them"
        );
        let mode = fs::metadata(outbox_landed(&skiff, QUEST).join("page.html"))
            .expect("taken")
            .permissions();
        assert_eq!(
            std::os::unix::fs::PermissionsExt::mode(&mode) & 0o777,
            0o600,
            "readable by skiff's account alone"
        );
        assert!(
            !outbox_path(&skiff, QUEST, "page.html").exists(),
            "it lands apart from skiff's handover, which is shared on"
        );
        assert!(
            !skiff
                .places
                .scratch
                .join(QUEST)
                .join(HANDOVER)
                .join("notes.md")
                .exists(),
            "nothing else the worker writes is taken"
        );
    }

    // Round council-20261202T022538112-000004: nothing showed that a node
    // taking no outbox neither asks for one nor says so of each file.
    // ISXEG8's must 2 (ACZWX5 0aa19e14): a room's carried-back record is
    // only its own notes, so a worker naming a file as another machine's
    // notes must never reach the record kept of that machine.
    #[test]
    fn a_worker_s_file_named_as_another_machine_s_notes_lands_only_apart() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let record = skiff
            .places
            .scratch
            .join(QUEST)
            .join(HANDOVER)
            .join("notes-from-skiff.json");
        fs::create_dir_all(record.parent().expect("its folder")).expect("made");
        fs::write(&record, "{\"own\": true}\n").expect("skiff's own record");
        outbox_written(
            &tern,
            QUEST,
            "notes-from-skiff.json",
            b"{\"forged\": true}\n",
        );
        talked(&skiff, &tern);

        assert_eq!(
            fs::read_to_string(&record).ok().as_deref(),
            Some("{\"own\": true}\n"),
            "the record kept of that machine is untouched"
        );
        assert_eq!(
            outbox_read(&skiff, QUEST, "notes-from-skiff.json").as_deref(),
            Some("{\"forged\": true}\n"),
            "it lands only in tern's own outbox folder, as tern's"
        );
    }

    #[test]
    fn an_outbox_is_neither_asked_for_nor_said_of_where_no_worker_is_listed() {
        for (listed, why) in [
            (None, "with no list"),
            (Some(""), "with the list emptied"),
            (Some("\n  \n"), "with a list of no names"),
        ] {
            let (skiff, tern) = given_to_tern();
            if let Some(listed) = listed {
                outbox_from(&skiff, listed);
            }
            let mut near = skiff.exchange(&tern).for_worker();
            let (asked, said) = heard_holding(&mut near, &["page.html"], b"a page\n");
            assert_eq!(asked, Vec::<Say>::new(), "nothing is asked {why}");
            assert_eq!(said, Vec::<String>::new(), "nor said of each {why}");
            outbox_written(&tern, QUEST, "page.html", b"a page\n");
            talked(&skiff, &tern);
            assert_eq!(
                outbox_read(&skiff, QUEST, "page.html"),
                None,
                "nothing is taken {why}"
            );
        }
    }

    // Round council-20261202T022538112-000004: a worker the list doesn't
    // name was said refused for each of its files at every Holds.
    #[test]
    fn a_worker_the_list_doesnt_name_is_said_refused_once_a_file() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "wren\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, said) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert_eq!(asked, Vec::<Say>::new(), "nothing is asked of it");
        assert_eq!(said.len(), 1, "its file is said refused: {said:?}");
        assert!(said[0].ends_with("(unnamed)"), "{said:?}");
        let (asked, said) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert_eq!(asked, Vec::<Say>::new());
        assert_eq!(said, Vec::<String>::new(), "and only once");
    }

    // Round council-20261202T022538112-000004: a list that couldn't be
    // read was taken as none, saying nothing.
    #[test]
    fn a_list_that_wont_read_takes_no_outbox_and_says_so_once() {
        let (skiff, tern) = given_to_tern();
        fs::create_dir_all(skiff.places.state.join(OUTBOX_FROM)).expect("a folder for a list");
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, said) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert_eq!(asked, Vec::<Say>::new(), "nothing is asked");
        assert!(
            said.len() == 1 && said[0].contains(OUTBOX_FROM),
            "the list is said unread: {said:?}"
        );
        let (_, said) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert_eq!(said, Vec::<String>::new(), "once");
    }

    #[test]
    fn an_outbox_file_misnamed_is_never_asked_for_and_one_too_large_never_written() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let longer = format!("{}.md", "x".repeat(98));
        let misnamed = ["a b.md", "-dash.md", "deeper/page.md", longer.as_str()];
        for name in misnamed {
            outbox_written(&tern, QUEST, name, b"misnamed\n");
        }
        let large = usize::try_from(OUTBOX_LARGEST).expect("fits") + 1;
        outbox_written(&tern, QUEST, "large.bin", &vec![b'a'; large]);
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, _) = heard_holding(&mut near, &misnamed, b"misnamed\n");
        assert_eq!(asked, Vec::<Say>::new(), "no misnamed file is asked for");
        talked(&skiff, &tern);

        for name in misnamed.iter().chain(&["large.bin"]) {
            assert_eq!(outbox_read(&skiff, QUEST, name), None, "{name} isn't taken");
        }
    }

    // Round council-20261202T022538112-000004: a worker's later copy of a
    // file it sent never came home.
    #[test]
    fn a_worker_s_new_copy_of_an_outbox_file_comes_home() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        outbox_written(&tern, QUEST, "page.html", b"first\n");
        talked(&skiff, &tern);
        assert_eq!(
            outbox_read(&skiff, QUEST, "page.html").as_deref(),
            Some("first\n")
        );
        outbox_written(&tern, QUEST, "page.html", b"second\n");
        talked(&skiff, &tern);
        assert_eq!(
            outbox_read(&skiff, QUEST, "page.html").as_deref(),
            Some("second\n"),
            "its new copy is taken over the old"
        );
    }

    // Round council-20261202T022538112-000004: nothing had a worker push
    // an outbox file it was never asked for.
    #[test]
    fn an_outbox_file_pushed_unasked_is_never_written() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let said = near
            .hear(Say::File {
                quest: QUEST.to_owned(),
                file: format!("scratch/{HANDOVER}/outbox/page.html"),
                state: holding(b"pushed\n"),
                body: Some(STANDARD.encode(b"pushed\n")),
                mode: None,
            })
            .expect("heard");
        assert_eq!(said, Vec::<Say>::new());
        assert_eq!(
            outbox_read(&skiff, QUEST, "page.html"),
            None,
            "a file skiff never asked for is refused"
        );
    }

    // Round council-20261202T022538112-000004: the outbox's most was held
    // only once a file had crossed whole, so each past it crossed anyway.
    #[test]
    fn an_outbox_holding_its_most_asks_for_no_new_file_but_a_new_copy() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let landed = outbox_landed(&skiff, QUEST);
        fs::create_dir_all(&landed).expect("its folder");
        for file in 0..OUTBOX_MOST {
            fs::write(landed.join(format!("{file:03}.md")), "one\n").expect("held");
        }
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, said) = heard_holding(&mut near, &["new.md"], b"one\n");
        assert_eq!(asked, Vec::<Say>::new(), "a new file is never asked for");
        assert_eq!(said.len(), 1, "and is said refused: {said:?}");
        assert!(said[0].ends_with("(many)"), "{said:?}");
        let (asked, _) = heard_holding(&mut near, &["000.md"], b"two\n");
        assert_eq!(asked.len(), 1, "a new copy of one held is: {asked:?}");
    }

    #[test]
    fn an_outbox_takes_no_more_files_than_it_holds() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let most = OUTBOX_MOST;
        for file in 0..=most {
            outbox_written(&tern, QUEST, &format!("{file:03}.md"), b"one\n");
        }
        talked(&skiff, &tern);
        let taken = fs::read_dir(outbox_landed(&skiff, QUEST))
            .expect("the outbox read")
            .count();
        assert_eq!(taken, most, "the outbox takes {most} files at most");
    }

    /// The outbox file `name` of `QUEST`, as a ledger keys it.
    fn outbox_key(name: &str) -> String {
        format!("scratch/{HANDOVER}/outbox/{name}")
    }

    /// What `near` asks, and the lines it says of an outbox, hearing its
    /// worker send the outbox file `name` of `QUEST` whole, holding `body`
    /// and saying it holds what `held` holds.
    fn heard_sent(
        near: &mut Exchange,
        name: &str,
        held: &[u8],
        body: &[u8],
    ) -> (Vec<Say>, Vec<String>) {
        let before = crate::lines::said().len();
        let asked = near
            .hear(Say::File {
                quest: QUEST.to_owned(),
                file: outbox_key(name),
                state: holding(held),
                body: Some(STANDARD.encode(body)),
                mode: None,
            })
            .expect("heard");
        let said = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.starts_with("outbox"))
            .cloned()
            .collect();
        (asked, said)
    }

    /// The names `from` to `to`, each a file of three digits.
    fn numbered(from: usize, to: usize) -> Vec<String> {
        (from..to).map(|file| format!("{file:03}.md")).collect()
    }

    // Round council-20261202T082338884-000005: an outbox file that changed
    // while it crossed was never asked for again.
    #[test]
    fn an_outbox_file_that_changes_while_asked_for_is_asked_for_again_from_its_start() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, _) = heard_holding(&mut near, &["page.html"], b"first\n");
        assert_eq!(asked.len(), 1, "its first copy is asked for: {asked:?}");
        let (asked, _) = heard_holding(&mut near, &["page.html"], b"second\n");
        assert_eq!(
            asked,
            vec![Say::Want {
                quest: QUEST.to_owned(),
                file: outbox_key("page.html"),
                at: Some(0),
            }],
            "its new copy is asked for from its start"
        );
        heard_sent(&mut near, "page.html", b"second\n", b"second\n");
        assert_eq!(
            outbox_read(&skiff, QUEST, "page.html").as_deref(),
            Some("second\n"),
            "and taken"
        );
    }

    // Round council-20261202T082338884-000005: the most counted the files
    // landed and one Holds's asks, so a later Holds asked past it.
    #[test]
    fn files_still_crossing_count_toward_the_outbox_s_most() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let first = numbered(0, OUTBOX_MOST - 4);
        let first: Vec<&str> = first.iter().map(String::as_str).collect();
        let (asked, _) = heard_holding(&mut near, &first, b"one\n");
        assert_eq!(asked.len(), OUTBOX_MOST - 4, "each is asked for");
        let more = numbered(100, 110);
        let more: Vec<&str> = more.iter().map(String::as_str).collect();
        let (asked, _) = heard_holding(&mut near, &more, b"one\n");
        assert_eq!(
            asked.len(),
            4,
            "only as many more as the outbox has room for, counting those crossing: {asked:?}"
        );
    }

    // Round council-20261202T082338884-000005: the test of the most passed
    // with the asking end's most taken away.
    #[test]
    fn one_holds_past_the_outbox_s_most_asks_for_its_most_and_says_the_rest() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let names = numbered(0, OUTBOX_MOST + 1);
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let (asked, said) = heard_holding(&mut near, &names, b"one\n");
        assert_eq!(
            asked.len(),
            OUTBOX_MOST,
            "no more are asked for than it holds"
        );
        assert_eq!(
            said.iter().filter(|line| line.ends_with("(many)")).count(),
            1,
            "and the one past it is said refused: {said:?}"
        );
    }

    // Round council-20261202T082338884-000005: nothing showed an outbox
    // file held unchanged goes unasked, by the disk or by what was taken.
    #[test]
    fn an_outbox_file_held_unchanged_is_never_asked_for_again() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, _) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert_eq!(asked.len(), 1, "asked for once: {asked:?}");
        heard_sent(&mut near, "page.html", b"a page\n", b"a page\n");
        let (asked, _) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert_eq!(
            asked,
            Vec::<Say>::new(),
            "not again by the end that took it"
        );
        let mut again = skiff.exchange(&tern).for_worker();
        let (asked, _) = heard_holding(&mut again, &["page.html"], b"a page\n");
        assert_eq!(
            asked,
            Vec::<Say>::new(),
            "nor by a new one, reading the disk"
        );
    }

    // Round council-20261202T082338884-000005: a copy other than the one
    // its worker said it held was taken, and asked for at every Holds.
    #[test]
    fn an_outbox_file_unlike_the_copy_said_held_is_refused_and_not_asked_for_again() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, _) = heard_holding(&mut near, &["page.html"], b"said\n");
        assert_eq!(asked.len(), 1, "asked for: {asked:?}");
        let (_, said) = heard_sent(&mut near, "page.html", b"sent\n", b"sent\n");
        assert_eq!(
            outbox_read(&skiff, QUEST, "page.html"),
            None,
            "it isn't taken"
        );
        assert!(
            said.iter().any(|line| line.ends_with("(hash)")),
            "and is said refused: {said:?}"
        );
        let (asked, _) = heard_holding(&mut near, &["page.html"], b"said\n");
        assert_eq!(
            asked,
            Vec::<Say>::new(),
            "nor asked for again till its worker says it holds another"
        );
    }

    // Round council-20261202T082338884-000005: each file pushed unasked was
    // said and kept apart, and was said with no list.
    #[test]
    fn files_pushed_unasked_are_said_once_and_not_at_all_with_no_list() {
        let (skiff, tern) = given_to_tern();
        let mut near = skiff.exchange(&tern).for_worker();
        let (_, said) = heard_sent(&mut near, "page.html", b"pushed\n", b"pushed\n");
        assert_eq!(said, Vec::<String>::new(), "with no list, nothing is said");
        outbox_from(&skiff, "tern\n");
        let mut said = Vec::new();
        for name in numbered(0, 100) {
            said.extend(heard_sent(&mut near, &name, b"pushed\n", b"pushed\n").1);
        }
        assert_eq!(said.len(), 1, "a hundred pushed say one line: {said:?}");
        assert!(said[0].ends_with("(unasked)"), "{said:?}");
        assert_eq!(
            outbox_read(&skiff, QUEST, "000.md"),
            None,
            "and none is taken"
        );
    }

    // Round council-20261202T082338884-000005: a file passed over waited for
    // its worker to change it or the link to begin again.
    #[test]
    fn an_outbox_file_passed_over_is_asked_for_once_its_worker_is_listed() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "wren\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let (asked, _) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert_eq!(
            asked,
            Vec::<Say>::new(),
            "passed over while tern isn't listed"
        );
        outbox_from(&skiff, "wren\ntern\n");
        let said = near.look().expect("looked");
        assert!(
            said.iter().any(|say| matches!(
                say,
                Say::Want { file, at: Some(0), .. } if *file == outbox_key("page.html")
            )),
            "asked for at the next look once listed: {said:?}"
        );
    }

    // Round council-20261202T082338884-000005: a link where an outbox file
    // lands was followed to decide it was held, so never replaced.
    #[test]
    fn a_link_where_an_outbox_file_lands_is_replaced_and_what_it_points_at_left_be() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let landed = outbox_landed(&skiff, QUEST);
        fs::create_dir_all(&landed).expect("its folder");
        let target = skiff.places.state.join("elsewhere.md");
        fs::write(&target, "a page\n").expect("what the link points at");
        std::os::unix::fs::symlink(&target, landed.join("page.html")).expect("a link");
        outbox_written(&tern, QUEST, "page.html", b"a page\n");
        talked(&skiff, &tern);
        assert!(
            fs::symlink_metadata(landed.join("page.html"))
                .expect("there")
                .file_type()
                .is_file(),
            "the link is replaced by the worker's copy"
        );
        assert_eq!(
            fs::read_to_string(&target).expect("still there"),
            "a page\n",
            "and what it pointed at is left be"
        );
    }

    /// Sets the time `machine`'s file of the quest at `path` was last
    /// modified to `when`, as a tar extracting it keeps the time it had.
    fn modified_at(machine: &Machine, path: &str, when: std::time::SystemTime) {
        fs::File::options()
            .write(true)
            .open(machine.places.quests.join(QUEST).join(path))
            .and_then(|file| file.set_modified(when))
            .expect("its time set");
    }

    // A file replaced by one of its size under the time it had, as a tar
    // extracts a handover's sums, is hashed again as it is sent, so what
    // crosses holds what its hash says (K205V7, 3 Dec: 4,159 lines of
    // SHA256SUMS not holding what its hash said, asked again each time).
    #[test]
    fn a_file_replaced_under_its_size_and_time_crosses_as_it_now_is() {
        let skiff = Machine::new("skiff");
        let heron = Machine::new("heron");
        let sums = "attachments/SHA256SUMS";
        let then = std::time::SystemTime::now() - Duration::from_secs(3600);
        skiff.write(sums, "aaaa\n");
        modified_at(&skiff, sums, then);
        // One long enough to cross in pieces is hashed again as its first
        // piece is asked.
        let long = "attachments/handover.tar";
        let body = |byte: &str| byte.repeat(usize::try_from(PIECE).expect("small") * 2);
        skiff.write(long, &body("a"));
        modified_at(&skiff, long, then);
        share(&skiff, QUEST);
        let mut before = skiff.exchange(&heron);
        before.watch.hear_anything();
        before
            .look()
            .expect("skiff looks, its size and time entered");

        skiff.write(sums, "bbbb\n");
        modified_at(&skiff, sums, then);
        skiff.write(long, &body("b"));
        modified_at(&skiff, long, then);
        // Linked anew, skiff says all it holds again.
        let (mut near, mut far) = (skiff.exchange(&heron), heron.exchange(&skiff));
        talk(&mut near, &mut far);
        assert_eq!(
            heron.read(sums).as_deref(),
            Some("bbbb\n"),
            "what skiff holds now crosses, under the hash it holds"
        );
        assert_eq!(
            heron.read(long),
            Some(body("b")),
            "and so does one in pieces"
        );
        // What its ledger keeps is the hash it sent, so a link after says
        // that one too.
        let mut after = skiff.exchange(&heron);
        after.watch.hear_anything();
        let held = after
            .look()
            .expect("skiff looks again")
            .into_iter()
            .find_map(|say| match say {
                Say::Holds { files, .. } => files
                    .into_iter()
                    .find(|(key, _)| key.ends_with(sums))
                    .and_then(|(_, state)| state.hash),
                _ => None,
            });
        assert_eq!(
            held,
            Some(content(b"bbbb\n").hash),
            "skiff's ledger keeps the hash it sent"
        );
    }

    // A file from an end whose copy doesn't hold what its hash says is
    // asked once again from its start, where a sender hashes it again;
    // a second off the same hash is asked again only once that end says
    // another hash of it, and the quest's sessions are told, so an end
    // built before it hashed again as it sends is never asked the same
    // file round after round.
    #[test]
    fn a_file_off_its_hash_is_asked_again_only_for_another_hash() {
        let skiff = Machine::new("skiff");
        let heron = Machine::new("heron");
        skiff.write("attachments/SHA256SUMS", "aaaa\n");
        share(&skiff, QUEST);
        heron.write("README.md", "---\nparent: null\n---\n");
        let (mut near, mut far) = (skiff.exchange(&heron), heron.exchange(&skiff));
        near.watch.hear_anything();
        let mut wants = Vec::new();
        let mut held = None;
        for say in near.look().expect("skiff looks") {
            if let Say::Holds { files, .. } = &say {
                held = files
                    .iter()
                    .find(|(key, _)| key.ends_with("SHA256SUMS"))
                    .map(|(key, state)| (key.clone(), state.clone()));
            }
            wants.extend(far.hear(say).expect("heron hears"));
        }
        let (key, said) = held.expect("skiff says it holds the sums");
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key))
        };
        assert!(asked(&wants), "heron asks for the sums: {wants:?}");
        let waited = |far: &Exchange| far.waited_on().contains(&(QUEST, key.as_str()));

        let off = || Say::File {
            quest: QUEST.to_owned(),
            file: key.clone(),
            state: said.clone(),
            body: Some(STANDARD.encode("bbbb\n")),
            mode: None,
        };
        let first = far.hear(off()).expect("heron hears a copy off its hash");
        assert!(
            first
                .iter()
                .any(|say| matches!(say, Say::Want { file, at: Some(0), .. } if *file == key)),
            "it is asked once again, from its start: {first:?}"
        );
        let second = far
            .hear(off())
            .expect_err("a second off the same hash isn't taken, nor asked");
        assert!(
            second
                .to_string()
                .contains("doesn't hold what its hash says"),
            "refused as off its hash: {second}"
        );
        assert!(waited(&far), "yet it is still waited on");
        let holds = |state: &State| Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(key.clone(), state.clone())]),
        };
        let again = far.hear(holds(&said)).expect("heron hears it again");
        assert!(!asked(&again), "and isn't asked again: {again:?}");
        assert!(waited(&far), "though still waited on");
        let told = far.findings();
        assert!(
            told.len() == 1 && told[0].text.contains("not holding what its hash says"),
            "its sessions are told once: {told:?}"
        );
        let other = State {
            hash: Some(content(b"bbbb\n").hash),
            version: said.version.clone().changed_on("skiff"),
        };
        let anew = far.hear(holds(&other)).expect("heron hears another hash");
        assert!(asked(&anew), "another hash is asked: {anew:?}");
        another_hash_off_it_too_isnt_told_again(&mut far, &key, &other);

        // Asked from its start, skiff's copy as it is crosses. The doubt
        // ended as another hash was said (a good take ending one is
        // a_good_take_ends_a_doubt's), so one off it is asked again.
        for want in first {
            for say in near.hear(want).expect("skiff answers") {
                far.hear(say).expect("heron takes it");
            }
        }
        assert_eq!(
            heron.read("attachments/SHA256SUMS").as_deref(),
            Some("aaaa\n"),
            "what skiff holds"
        );
        let reasked = far
            .hear(holds(&other))
            .expect("heron hears another hash again");
        assert!(asked(&reasked), "another hash is asked again: {reasked:?}");
        let later = far.hear(off()).expect("heron hears one off its hash again");
        assert!(asked(&later), "one off it is asked once again: {later:?}");
        // Taking skiff's record moved heron's own aside, README and all, and
        // the sessions to tell are found by a README.
        heron.write("README.md", "---\nparent: null\n---\n");
        a_bodyless_copy_isnt_doubted_and_a_twice_doubted_one_is_waited_on(&mut far, &key, &said);
        an_unasked_copy_off_its_hash_isnt_doubted(
            &mut far,
            &key.replace("SHA256SUMS", "notes.md"),
            &said.version,
        );
    }

    /// Shows a copy of `key` off `other`, another hash said of it after
    /// its sessions were told of one off the first, is asked once again
    /// and then no more, and its sessions aren't told again: an end
    /// saying hash after hash of a file off each tells them once a link.
    fn another_hash_off_it_too_isnt_told_again(far: &mut Exchange, key: &str, other: &State) {
        let off_other = || Say::File {
            quest: QUEST.to_owned(),
            file: key.to_owned(),
            state: other.clone(),
            body: Some(STANDARD.encode("cccc\n")),
            mode: None,
        };
        let once = far
            .hear(off_other())
            .expect("heron hears one off that hash");
        assert!(
            once.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if file == key)),
            "asked once again: {once:?}"
        );
        far.hear(off_other())
            .expect_err("a second off that hash isn't taken");
        let told = far.findings();
        assert!(told.is_empty(), "nor told again: {told:?}");
    }

    /// Shows a copy of `key`, asked of the other end again from its start
    /// under `said`, isn't doubted when it comes with no body, as from an
    /// end whose file is gone or linked; that two off `said` after it are
    /// told of once; that a third is still waited on; and that once it is
    /// said gone, the hash doubted is asked when said again.
    fn a_bodyless_copy_isnt_doubted_and_a_twice_doubted_one_is_waited_on(
        far: &mut Exchange,
        key: &str,
        said: &State,
    ) {
        let copy = |body: Option<&str>| Say::File {
            quest: QUEST.to_owned(),
            file: key.to_owned(),
            state: said.clone(),
            body: body.map(|body| STANDARD.encode(body)),
            mode: None,
        };
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key))
        };
        let bodyless = far.hear(copy(None)).unwrap_or_default();
        assert!(
            !asked(&bodyless),
            "one with no body isn't asked: {bodyless:?}"
        );
        assert!(far.waited_on().contains(&(QUEST, key)), "yet is waited on");
        assert!(far.findings().is_empty(), "nor doubted");
        // Each count is of what was told since the last.
        for (nth, told) in [("second", 1), ("third", 0)] {
            let off = far.hear(copy(Some("bbbb\n"))).unwrap_or_default();
            assert!(!asked(&off), "a {nth} off its hash isn't asked: {off:?}");
            assert!(
                far.waited_on().contains(&(QUEST, key)),
                "a {nth} is still waited on"
            );
            let found = far.findings();
            assert_eq!(found.len(), told, "told of once, by the second: {found:?}");
        }
        let twice = |far: &mut Exchange| {
            far.waiting_on()
                .1
                .iter()
                .any(|line| line.starts_with(QUEST) && line.contains("1 sent twice off its hash"))
        };
        assert!(twice(far), "the wait says so: {:?}", far.waiting_on());
        // Said gone, it is doubted no more, so said again under the hash
        // doubted, it is asked.
        let holds = |state: State| Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(key.to_owned(), state)]),
        };
        let gone = said.version.clone().changed_on("skiff");
        far.hear(holds(State {
            hash: None,
            version: gone.clone(),
        }))
        .expect("heron hears it gone");
        assert!(!twice(far), "and no longer: {:?}", far.waiting_on());
        let back = far
            .hear(holds(State {
                hash: said.hash.clone(),
                version: gone.changed_on("skiff"),
            }))
            .expect("heron hears it back");
        assert!(
            asked(&back),
            "back under the hash doubted, it is asked: {back:?}"
        );
    }

    /// Shows a copy off its hash of `unasked`, a file `far` never asked
    /// for, isn't doubted: it is asked as usual once its end says it holds
    /// it.
    fn an_unasked_copy_off_its_hash_isnt_doubted(
        far: &mut Exchange,
        unasked: &str,
        version: &Version,
    ) {
        let theirs = State {
            hash: Some(content(b"notes\n").hash),
            version: version.clone(),
        };
        let pushed = far
            .hear(Say::File {
                quest: QUEST.to_owned(),
                file: unasked.to_owned(),
                state: theirs.clone(),
                body: Some(STANDARD.encode("other\n")),
                mode: None,
            })
            .expect_err("an unasked copy off its hash isn't taken, nor asked");
        assert!(
            pushed
                .to_string()
                .contains("doesn't hold what its hash says"),
            "refused as off its hash: {pushed}"
        );
        let wants_it = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == unasked))
        };
        let said_it = far
            .hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: BTreeMap::from([(unasked.to_owned(), theirs)]),
            })
            .expect("heron hears it is held");
        assert!(wants_it(&said_it), "it is asked once held: {said_it:?}");
    }

    // A doubted file taken whole as its hash says is doubted no more, so
    // a copy off that same hash later, once it is asked again, is asked
    // once again from its start as a first is, not refused as a second.
    #[test]
    fn a_good_take_ends_a_doubt() {
        let skiff = Machine::new("skiff");
        let heron = Machine::new("heron");
        let sums = "attachments/SHA256SUMS";
        skiff.write(sums, "aaaa\n");
        share(&skiff, QUEST);
        heron.write("README.md", "---\nparent: null\n---\n");
        let (mut near, mut far) = (skiff.exchange(&heron), heron.exchange(&skiff));
        near.watch.hear_anything();
        let mut held = None;
        for say in near.look().expect("skiff looks") {
            if let Say::Holds { files, .. } = &say {
                held = held.or_else(|| {
                    files
                        .iter()
                        .find(|(key, _)| key.ends_with("SHA256SUMS"))
                        .map(|(key, state)| (key.clone(), state.clone()))
                });
            }
            far.hear(say).expect("heron hears");
        }
        let (key, said) = held.expect("skiff says it holds the sums");
        let off = |state: &State| Say::File {
            quest: QUEST.to_owned(),
            file: key.clone(),
            state: state.clone(),
            body: Some(STANDARD.encode("bbbb\n")),
            mode: None,
        };
        let anew = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, at: Some(0), .. } if *file == key))
        };
        let first = far
            .hear(off(&said))
            .expect("heron hears a copy off its hash");
        assert!(anew(&first), "asked once again: {first:?}");
        for want in first {
            for say in near.hear(want).expect("skiff answers") {
                far.hear(say).expect("heron takes it");
            }
        }
        assert_eq!(heron.read(sums).as_deref(), Some("aaaa\n"), "taken whole");

        // Changed on both ends, skiff's copy under the same hash is asked.
        heron.write(sums, "zzzz\n");
        far.watch.hear_anything();
        far.look().expect("heron looks");
        let clash = State {
            hash: said.hash.clone(),
            version: said.version.clone().changed_on("skiff"),
        };
        let mut asks = far
            .hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: BTreeMap::from([(key.clone(), clash.clone())]),
            })
            .expect("heron hears skiff changed it");
        asks.extend(far.ask_more(QUEST));
        assert!(
            asks.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key)),
            "it is asked: {asks:?}"
        );
        let later = far
            .hear(off(&clash))
            .expect("one off its hash after a good take is no second");
        assert!(anew(&later), "asked once again: {later:?}");
        assert!(far.findings().is_empty(), "and nobody told: a first doubt");
    }

    // A file in pieces replaced under its size and time is hashed anew
    // when asked from its start, and again for one more such ask, as a
    // doubt makes, so it crosses as it now is; a third within the minute
    // isn't hashed again, so an end asking again and again costs no more.
    #[test]
    fn a_file_in_pieces_is_hashed_again_at_most_twice_a_minute() {
        let skiff = Machine::new("skiff");
        let heron = Machine::new("heron");
        let long = "attachments/handover.tar";
        let then = std::time::SystemTime::now() - Duration::from_secs(3600);
        let body = |byte: &str| byte.repeat(usize::try_from(PIECE).expect("small") * 2);
        skiff.write(long, &body("a"));
        modified_at(&skiff, long, then);
        share(&skiff, QUEST);
        let mut near = skiff.exchange(&heron);
        near.watch.hear_anything();
        let key = near
            .look()
            .expect("skiff looks, its size and time entered")
            .into_iter()
            .find_map(|say| match say {
                Say::Holds { files, .. } => files.into_keys().find(|key| key.contains("handover")),
                _ => None,
            })
            .expect("skiff says it holds the tarball");
        let mut hashes = Vec::new();
        for byte in ["b", "c", "d"] {
            skiff.write(long, &body(byte));
            modified_at(&skiff, long, then);
            let sent = near
                .hear(Say::Want {
                    quest: QUEST.to_owned(),
                    file: key.clone(),
                    at: Some(0),
                })
                .expect("skiff answers");
            hashes.push(sent.into_iter().find_map(|say| match say {
                Say::Piece { state, .. } => state.hash,
                _ => None,
            }));
        }
        let hash = |byte: &str| Some(content(body(byte).as_bytes()).hash);
        assert_eq!(hashes[0], hash("b"), "the first ask hashes it anew");
        assert_eq!(hashes[1], hash("c"), "and so does a doubt's one ask again");
        assert_eq!(
            hashes[2],
            hash("c"),
            "but a third within the minute isn't hashed again"
        );
    }

    // A copy off its hash whose ask had lapsed, its quest's turns all
    // taken by the next asked in its place, waits for a turn of its own,
    // and is asked once again from its start once one is free.
    #[test]
    fn a_lapsed_file_off_its_hash_waits_for_a_turn_to_be_asked_again() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        skiff.write("README.md", "# Many\n");
        for n in 0..20 {
            skiff.write(&format!("attachments/{n:02}.md"), &format!("note {n}\n"));
        }
        share(&skiff, QUEST);
        let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
        near.watch.hear_anything();
        let mut held = BTreeMap::new();
        let mut wants = Vec::new();
        for say in near.look().expect("skiff looks") {
            if let Say::Holds { files, .. } = &say {
                held.extend(files.clone());
            }
            wants.extend(far.hear(say).expect("kestrel hears"));
        }
        let lapsed = asked(&wants)[0].1.to_owned();
        let again = far.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert_eq!(
            asked(&again).len(),
            ASKED_AT_ONCE,
            "the next take every turn"
        );
        let late = far
            .hear(Say::File {
                quest: QUEST.to_owned(),
                file: lapsed.clone(),
                state: held[&lapsed].clone(),
                body: Some(STANDARD.encode("off\n")),
                mode: None,
            })
            .unwrap_or_default();
        let asks_it = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, at: Some(0), .. } if *file == lapsed))
        };
        assert!(!asks_it(&late), "not asked with no turn free: {late:?}");
        assert!(
            far.waited_on().contains(&(QUEST, lapsed.as_str())),
            "yet waited on"
        );
        let mut freed = Vec::new();
        let first = again.into_iter().next().expect("one asked");
        for say in near.hear(first).expect("skiff answers") {
            freed.extend(far.hear(say).expect("kestrel takes it"));
        }
        assert!(asks_it(&freed), "asked in the turn a take frees: {freed:?}");
    }

    // A worker's word of a file is asked only where the file crosses and
    // its hash is one, so no name it says reaches past the quest to be
    // read beside it (round 7 F137), and none holding nothing is asked.
    #[test]
    fn a_workers_file_is_asked_only_where_it_crosses_under_a_hash() {
        const PLANNED: &str = "plans/PLAN-20261204-CROSSS.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "---\nparent: null\n---\n");
        skiff.write(PLANNED, "# Planned\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        let ledger = kestrel.places.ledgers().read(QUEST).expect("its ledger");
        let key = ledger
            .files
            .keys()
            .find(|key| key.ends_with(PLANNED))
            .cloned()
            .expect("kestrel holds the plan");
        let climbing = key.replace(PLANNED, "plans/../../elsewhere.md");
        let cases = [
            (climbing, holding(b"# Elsewhere\n")),
            (
                key,
                State {
                    hash: Some("NOT-A-HASH".to_owned()),
                    version: Version::default(),
                },
            ),
        ];
        for (key, state) in cases {
            let wants = near
                .hear(Say::Holds {
                    quest: QUEST.to_owned(),
                    files: BTreeMap::from([(key.clone(), state)]),
                })
                .expect("skiff hears what kestrel holds");
            assert!(
                !wants
                    .iter()
                    .any(|say| matches!(say, Say::Want { file, .. } if *file == key)),
                "{key} isn't asked: {wants:?}"
            );
        }
    }

    // #729 round 9 F: only as many of a worker's files as left eight
    // asked at once were asked for, and the rest waited for the worker to
    // say them again, as it does only of a file it writes again: of twenty
    // plans a room wrote, twelve never came home on that link, nor were
    // they waited on. The rest are asked in their turn, as a node's are.
    // And G's, which drove only an honest worker: nothing comes of a
    // second quest it was given only to read, nor of a file sent unasked.
    #[test]
    fn every_file_a_worker_wrote_is_asked_in_its_turn() {
        const READ: &str = "QEST-20261026-IZH11J";
        const UNASKED: &str = "plans/PLAN-20261204-UNASKD.md";
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given to write\n");
        shared(&skiff, READ, "# Given to read\n");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("one quest given to write");
        skiff.places.give("tern", READ).expect("one given to read");
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        talk(&mut near, &mut far);
        assert_eq!(readme(&tern, READ).as_deref(), Some("# Given to read\n"));

        let plans: Vec<String> = (0..20)
            .map(|nth| format!("plans/PLAN-20261204-{nth:06}.md"))
            .collect();
        for plan in &plans {
            tern.write(plan, &format!("# {plan}\n"));
        }
        fs::write(
            tern.places.quests.join(READ).join("README.md"),
            "# Written by its reader\n",
        )
        .expect("written");
        talk(&mut near, &mut far);
        let home = plans
            .iter()
            .filter(|plan| skiff.read(plan).is_some())
            .count();
        assert_eq!(
            (home, near.waiting()),
            (plans.len(), 0),
            "every plan the worker wrote comes home on the one link, none still waited on"
        );
        assert_eq!(
            readme(&skiff, READ).as_deref(),
            Some("# Given to read\n"),
            "and nothing of the quest it was given only to read"
        );

        let unasked = "# Never asked for\n";
        let _ = near.hear(Say::File {
            quest: QUEST.to_owned(),
            file: format!("record/{UNASKED}"),
            state: holding(unasked.as_bytes()),
            body: Some(STANDARD.encode(unasked)),
            mode: None,
        });
        assert_eq!(skiff.read(UNASKED), None, "nor a file it sends unasked");
    }

    // The queue's own bounds, from the council that read it. A file queued
    // is waited on, so a handover doesn't leave while one is still to
    // come. A worker names what is queued, so no more of a quest's are
    // kept than a folder may hold, and the rest wait to be said again.
    // And once the writing is taken back nothing more is asked, nor
    // waited on: each would be refused as it came, and waited on for as
    // long as the link stood.
    #[test]
    fn a_workers_queue_is_waited_on_bounded_and_ends_with_its_writing() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&tern).for_worker();
        let said = |from: usize, many: usize| Say::Holds {
            quest: QUEST.to_owned(),
            files: (from..from + many)
                .map(|nth| {
                    let plan = format!("record/plans/PLAN-20261204-{nth:06}.md");
                    (plan, holding(format!("# {nth}\n").as_bytes()))
                })
                .collect(),
        };
        let wants = near.hear(said(0, 20)).expect("skiff hears twenty");
        assert_eq!(
            (asked(&wants).len(), near.waiting()),
            (ASKED_AT_ONCE, 20),
            "a turn of them is asked, and every one waited on"
        );

        let most = usize::try_from(MOST_FILES).expect("a count of files fits");
        let wants = near.hear(said(20, most + 10)).expect("and many more");
        assert_eq!(
            (asked(&wants).len(), near.waiting()),
            (0, ASKED_AT_ONCE + most),
            "no more are queued than a folder may hold"
        );

        skiff
            .places
            .give("tern", QUEST)
            .expect("given only to read");
        let wants = near.look().expect("skiff looks");
        assert_eq!(
            (asked(&wants).len(), near.waiting()),
            (0, 0),
            "and none is asked or waited on once the writing is taken back"
        );

        // Nor are a few asked with none queued behind them.
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("given to write again");
        let wants = near.hear(said(most + 30, 3)).expect("skiff hears three");
        assert_eq!((asked(&wants).len(), near.waiting()), (3, 3));
        skiff
            .places
            .give("tern", QUEST)
            .expect("given only to read");
        near.look().expect("skiff looks");
        assert_eq!(
            near.waiting(),
            0,
            "nor is one asked with none queued behind it waited on"
        );
    }

    // 259FDF08 4775517a, on council 000013's F14 and F16: a worker asked
    // for one file could send first pieces of it under any number of
    // hashes, each staged as a file of its own until the link was made
    // again, so a room could fill this machine's disk. A first piece
    // under another hash takes the place of what was staged of its file.
    // And what a crossing that ended unfinished left stayed too, so with
    // sixteen files staged, each that no ask awaits goes as the next
    // begins. One this machine asks for now is never turned away: the
    // council on the first cut found an honest worker's files lost for
    // the link by a bound that refused them.
    #[test]
    fn a_workers_pieces_fill_no_more_of_this_disk_than_their_bound() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        let quests = [QUEST, "QEST-20261204-PIECE1", "QEST-20261204-PIECE2"];
        for quest in quests {
            shared(&skiff, quest, "# Given\n");
            skiff
                .places
                .give_to_write("tern", quest)
                .expect("the quest given to write");
        }
        let mut near = skiff.exchange(&tern).for_worker();
        let staged = || {
            fs::read_dir(skiff.places.state.join("pieces").join("tern")).map_or(0, Iterator::count)
        };
        let piece = usize::try_from(PIECE).expect("a piece fits");
        let sent = |near: &mut Exchange, quest: &str, key: &str, (fill, at): (u8, usize)| {
            let body = vec![fill; 2 * piece];
            near.hear(Say::Piece {
                quest: quest.to_owned(),
                file: key.to_owned(),
                state: holding(&body),
                at: u64::try_from(at).expect("fits"),
                len: 2 * PIECE,
                body: STANDARD.encode(&body[at..at + piece]),
                mode: None,
            })
            .expect("skiff hears a piece")
        };
        let first = |near: &mut Exchange, quest: &str, key: &str, fill: u8| {
            sent(near, quest, key, (fill, 0));
        };
        let name = |nth: usize| format!("record/attachments/large-{nth}.bin");
        for quest in quests {
            let files = (0..ASKED_AT_ONCE)
                .map(|nth| (name(nth), holding(&vec![b'0'; 2 * piece])))
                .collect();
            let quest = quest.to_owned();
            near.hear(Say::Holds { quest, files })
                .expect("skiff hears what tern holds");
        }

        for fill in b'0'..b'5' {
            first(&mut near, QUEST, &name(0), fill);
        }
        assert_eq!(
            staged(),
            1,
            "one asked file is staged under one hash at a time"
        );
        sent(&mut near, QUEST, &name(0), (b'4', piece));
        let taken = skiff
            .places
            .quests
            .join(QUEST)
            .join("attachments/large-0.bin");
        assert_eq!(
            fs::read(taken).ok(),
            Some(vec![b'4'; 2 * piece]),
            "and it is the last begun that goes on, and is taken whole"
        );

        for quest in quests {
            for nth in 0..ASKED_AT_ONCE {
                first(&mut near, quest, &name(nth), b'0');
            }
        }
        assert_eq!(
            staged(),
            23,
            "each file asked now is staged, past sixteen as they are"
        );
        let later = Instant::now() + ANSWERED_WITHIN;
        assert!(near.ask_in_turn_at(later).is_empty(), "each ask lapses");
        assert_eq!(staged(), 23, "its pieces kept for a late one to go on from");

        // The worker writes another, which is asked, and begins.
        let before = crate::lines::said().len();
        let quest = QUEST.to_owned();
        let files = BTreeMap::from([(name(8), holding(&vec![b'0'; 2 * piece]))]);
        near.hear(Say::Holds { quest, files })
            .expect("skiff hears what tern holds");
        first(&mut near, QUEST, &name(8), b'0');
        assert_eq!(
            staged(),
            1,
            "with sixteen staged, each that no ask awaits goes as the next begins"
        );
        let said = crate::lines::said()[before..].join("\n");
        assert!(
            said.contains("tern, a worker, had 23 files staged here in pieces"),
            "which is said: {said}"
        );
        let again = near.ask_in_turn_at(Instant::now());
        let from_start = |say: &&Say| matches!(say, Say::Want { at: Some(0), .. });
        assert_eq!(
            again.iter().filter(from_start).count(),
            23,
            "and each lapsed ask whose pieces went is made again from its start: {again:?}"
        );
    }

    // Council on #901: a file whose lapsed ask is put back to wait its
    // turn, by a late first piece that found none free or by the room
    // made for another, is neither asked nor unanswered, so each late
    // piece of it after was said as sent unasked, of a worker that sent
    // only what it was asked for. It is said as what it is.
    #[test]
    fn a_late_piece_of_an_ask_waiting_its_turn_again_isnt_said_as_unasked() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&tern).for_worker();
        let piece = usize::try_from(PIECE).expect("a piece fits");
        let body = vec![b'0'; 2 * piece];
        let name = |nth: usize| format!("record/attachments/late-{nth}.bin");
        let files = (0..2 * ASKED_AT_ONCE)
            .map(|nth| (name(nth), holding(&body)))
            .collect();
        let quest = QUEST.to_owned();
        near.hear(Say::Holds { quest, files })
            .expect("skiff hears what tern holds");
        // The first eight asks lapse, the first of them late-0's, and
        // the other eight take their turns.
        let next = near.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert_eq!(next.len(), ASKED_AT_ONCE, "the rest are asked: {next:?}");
        let sent = |near: &mut Exchange, at: usize| {
            near.hear(Say::Piece {
                quest: QUEST.to_owned(),
                file: name(0),
                state: holding(&body),
                at: u64::try_from(at).expect("fits"),
                len: 2 * PIECE,
                body: STANDARD.encode(&body[at..at + piece]),
                mode: None,
            })
            .expect("skiff hears a piece")
        };
        let before = crate::lines::said().len();
        assert!(sent(&mut near, 0).is_empty(), "no turn free, it waits");
        assert!(sent(&mut near, piece).is_empty(), "its next isn't taken");
        let said = crate::lines::said()[before..].to_vec();
        assert!(
            !said.iter().any(|line| line.contains("unasked")),
            "a piece of a file asked for is never said as unasked: {said:?}"
        );
        assert!(
            said.iter()
                .any(|line| line.contains("late-0.bin") && line.contains("waits its turn")),
            "but as one whose ask waits its turn: {said:?}"
        );
        let again = near.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert!(
            matches!(
                &again[..],
                [Say::Want { file, at: Some(0), .. }] if *file == name(0)
            ),
            "and it is asked again from its start in its turn: {again:?}"
        );
    }

    // #729 round 9 F: a worker's file said again while its ask was out was
    // passed over, so one that changed as it crossed in pieces, whose later
    // pieces then come under another hash and go astray, was never asked
    // again on that link. It is asked again from its start, as a node's
    // is, unless the hash said is the one its pieces cross under. One
    // with nothing staged of what it was isn't: the ask out brings it as
    // it is now, and a second ask would bring a second copy, refused as
    // unasked.
    #[test]
    fn a_workers_file_said_anew_while_asked_is_asked_from_its_start() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&tern).for_worker();
        let key = "record/attachments/large.bin".to_owned();
        let asked_whole = |near: &mut Exchange, body: &[u8]| {
            near.hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: BTreeMap::from([(key.clone(), holding(body))]),
            })
            .expect("skiff hears what tern holds")
            .iter()
            .filter(|say| matches!(say, Say::Want { file, at: Some(0), .. } if *file == key))
            .count()
        };
        let piece = usize::try_from(PIECE).expect("a piece fits");
        let (first, second) = (vec![b'1'; 2 * piece], vec![b'2'; 2 * piece]);
        let staged = |near: &mut Exchange, body: &[u8]| {
            near.hear(Say::Piece {
                quest: QUEST.to_owned(),
                file: key.clone(),
                state: holding(body),
                at: 0,
                len: 2 * PIECE,
                body: STANDARD.encode(&body[..piece]),
                mode: None,
            })
            .expect("its first piece staged");
        };
        assert_eq!(asked_whole(&mut near, &first), 1, "asked as first said");
        staged(&mut near, &first);
        assert_eq!(
            asked_whole(&mut near, &second),
            1,
            "and again from its start, said under another hash as its pieces cross"
        );
        staged(&mut near, &second);
        assert_eq!(
            asked_whole(&mut near, &second),
            0,
            "but it goes on, said under the hash its pieces cross under"
        );

        let small = "record/attachments/small.md";
        let asked_of = |near: &mut Exchange, key: &str, body: &[u8]| {
            let wants = near
                .hear(Say::Holds {
                    quest: QUEST.to_owned(),
                    files: BTreeMap::from([(key.to_owned(), holding(body))]),
                })
                .expect("skiff hears what tern holds");
            asked(&wants).len()
        };
        assert_eq!(asked_of(&mut near, small, b"once\n"), 1, "asked once");
        assert_eq!(
            asked_of(&mut near, small, b"twice\n"),
            0,
            "and not twice, nothing staged of what it was"
        );
        let twice = "twice\n";
        near.hear(Say::File {
            quest: QUEST.to_owned(),
            file: small.to_owned(),
            state: holding(twice.as_bytes()),
            body: Some(STANDARD.encode(twice)),
            mode: None,
        })
        .expect("its answer taken");
        assert_eq!(
            skiff.read("attachments/small.md").as_deref(),
            Some(twice),
            "the ask out brings it as it is now"
        );

        // One whose answer was refused as too large still holds its ask,
        // so one that stays so and keeps changing is asked no oftener
        // than an ask lapses. Said again meanwhile, smaller perhaps, it
        // is asked again as that ask lapses, not left to be said again.
        let grown = "record/attachments/grown.bin";
        assert_eq!(asked_of(&mut near, grown, &first), 1, "one too large asked");
        near.hear(Say::Piece {
            quest: QUEST.to_owned(),
            file: grown.to_owned(),
            state: holding(&first),
            at: 0,
            len: WORKER_LARGEST + 1,
            body: STANDARD.encode(&first[..piece]),
            mode: None,
        })
        .expect("its first piece refused");
        assert_eq!(
            asked_of(&mut near, grown, b"cut down\n"),
            0,
            "not asked at each say while its ask is out, its answer refused"
        );
        let lapsed = near.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        assert_eq!(
            asked(&lapsed),
            [(QUEST, grown)],
            "but again as that ask lapses, as one whose pieces cross on isn't"
        );
    }

    // The council on #729 round 9 F: a lapsed ask said again took its own
    // turn straight back, its key sorting first, so eight files that stay
    // refused and keep changing held every turn of their quest. It waits
    // behind those already waiting and is asked as a turn next frees, once:
    // lapsing again with nothing said of it since, it is asked no more.
    #[test]
    fn a_lapsed_ask_said_again_waits_behind_those_waiting() {
        let skiff = Machine::new("skiff");
        let tern = Machine::new("tern");
        shared(&skiff, QUEST, "# Given\n");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&tern).for_worker();
        let says = |near: &mut Exchange, key: &str, body: &[u8]| {
            let wants = near
                .hear(Say::Holds {
                    quest: QUEST.to_owned(),
                    files: BTreeMap::from([(key.to_owned(), holding(body))]),
                })
                .expect("skiff hears what tern holds");
            asked(&wants).len()
        };
        let first = "record/attachments/a.md";
        assert_eq!(says(&mut near, first, b"one\n"), 1, "asked");
        assert_eq!(says(&mut near, first, b"two\n"), 0, "not again while asked");
        // Fifteen more: seven take the turns left and eight wait.
        let rest = (0..15).map(|n| format!("record/attachments/b{n:02}.md"));
        let taken: usize = rest.map(|key| says(&mut near, &key, b"more\n")).sum();
        assert_eq!(taken, ASKED_AT_ONCE - 1, "the turns left are taken");

        let lapsed = near.ask_in_turn_at(Instant::now() + ANSWERED_WITHIN);
        let lapsed = asked(&lapsed);
        assert_eq!(lapsed.len(), ASKED_AT_ONCE, "those waiting: {lapsed:?}");
        assert!(
            !lapsed.contains(&(QUEST, first)),
            "take their turns ahead of the one said again: {lapsed:?}"
        );
        let next = near
            .hear(Say::File {
                quest: QUEST.to_owned(),
                file: lapsed[0].1.to_owned(),
                state: holding(b"more\n"),
                body: Some(STANDARD.encode("more\n")),
                mode: None,
            })
            .expect("an answer taken");
        assert!(
            asked(&next).contains(&(QUEST, first)),
            "which is asked as a turn frees: {next:?}"
        );
        let later = near.ask_in_turn_at(Instant::now() + 2 * ANSWERED_WITHIN);
        assert!(
            !asked(&later).contains(&(QUEST, first)),
            "and no more once that lapses, not said since: {later:?}"
        );
    }

    // A worker's copy off its hash is asked once again from its start, as
    // any end's is, but a second off it is never told the quest's
    // sessions: the worker names the file, so its words would reach them.
    #[test]
    fn a_workers_copy_off_its_hash_is_asked_once_and_never_told() {
        const PLANNED: &str = "plans/PLAN-20261204-OFFHSH.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "---\nparent: null\n---\n");
        skiff.write(PLANNED, "# Planned\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        kestrel.write(PLANNED, "# Planned on kestrel\n");
        far.look().expect("kestrel looks");
        let ledger = kestrel.places.ledgers().read(QUEST).expect("its ledger");
        let (key, state) = ledger
            .files
            .iter()
            .find(|(key, _)| key.ends_with(PLANNED))
            .map(|(key, entry)| (key.clone(), entry.state()))
            .expect("kestrel holds the plan");
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key))
        };
        let wants = near
            .hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: BTreeMap::from([(key.clone(), state.clone())]),
            })
            .expect("skiff hears it holds the plan");
        assert!(asked(&wants), "skiff asks for it: {wants:?}");
        let off = || Say::File {
            quest: QUEST.to_owned(),
            file: key.clone(),
            state: state.clone(),
            body: Some(STANDARD.encode("# Not what its hash says\n")),
            mode: None,
        };
        let first = near.hear(off()).expect("skiff hears one off its hash");
        assert!(asked(&first), "asked once again from its start: {first:?}");
        let _ = near.hear(off());
        let told = near.findings();
        assert!(told.is_empty(), "and the sessions are never told: {told:?}");
        let again = near
            .hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: BTreeMap::from([(key.clone(), state.clone())]),
            })
            .expect("skiff hears it holds the plan again");
        assert!(!asked(&again), "nor asked again under that hash: {again:?}");
        let piece = vec![1; usize::try_from(PIECE).expect("a size")];
        let late = near
            .hear(Say::Piece {
                quest: QUEST.to_owned(),
                file: key.clone(),
                state: state.clone(),
                at: 0,
                len: 3 * PIECE,
                body: STANDARD.encode(&piece),
                mode: None,
            })
            .expect("skiff hears a late piece under that hash");
        assert!(!asked(&late), "nor by a late piece of it: {late:?}");
    }

    // A copy beside made unreadable, as one may be while its clash is
    // settled, is written over readable as it comes again, so it isn't
    // asked, written and told again on every link.
    #[test]
    fn an_unreadable_copy_beside_is_written_over_readable() {
        use std::os::unix::fs::PermissionsExt;
        const PLANNED: &str = "plans/PLAN-20261204-UNREAD.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "---\nparent: null\n---\n");
        skiff.write(PLANNED, "# Planned\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        skiff.write(PLANNED, "# Planned on skiff\n");
        // As long as the copy coming after it, so the one beside is read.
        kestrel.write(PLANNED, "# Planned on kestrel first\n");
        let mut told = Vec::new();
        for _ in 0..4 {
            talk(&mut near, &mut far);
            told.extend(near.findings());
        }
        assert_eq!(told.len(), 1, "the copy beside is told of: {told:?}");
        let beside = skiff
            .places
            .quests
            .join(QUEST)
            .join(theirs_beside(PLANNED, "kestrel"));
        fs::set_permissions(&beside, fs::Permissions::from_mode(0o200)).expect("unreadable");
        // Root reads past a mode, so only another account sees it unreadable.
        if rustix::process::geteuid().is_root() {
            return;
        }
        assert!(fs::read(&beside).is_err(), "the copy beside is unreadable");
        skiff.write(PLANNED, "# Planned on skiff again\n");
        kestrel.write(PLANNED, "# Planned on kestrel again\n");
        for _ in 0..4 {
            talk(&mut near, &mut far);
            told.extend(near.findings());
        }
        let mode = fs::metadata(&beside)
            .expect("still beside")
            .permissions()
            .mode();
        assert!(mode & 0o400 != 0, "written over readable: {mode:o}");
        assert_eq!(
            skiff.read(&theirs_beside(PLANNED, "kestrel")).as_deref(),
            Some("# Planned on kestrel again\n"),
            "the worker's new copy beside"
        );
        assert_eq!(told.len(), 2, "and told of once more: {told:?}");
    }

    // A copy put beside is the only one of what its end wrote once that
    // end takes this end's copy up, so a later copy written over it lost
    // what nobody had read yet (#729 round 9 E). A later copy keeps the
    // one name only where it begins with the earlier, and so holds all it
    // held; any other goes beside under a name of its own.
    #[test]
    fn a_later_copy_beside_is_never_written_over_an_earlier_it_doesnt_hold() {
        const PLANNED: &str = "plans/PLAN-20261204-LATERC.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "---\nparent: null\n---\n");
        skiff.write(PLANNED, "# Planned\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        let mut told = Vec::new();
        let mut apart = |skiffs: &str, kestrels: &str| {
            skiff.write(PLANNED, skiffs);
            kestrel.write(PLANNED, kestrels);
            for _ in 0..4 {
                talk(&mut near, &mut far);
                told.extend(near.findings());
            }
            told.len()
        };
        let first = theirs_beside(PLANNED, "kestrel");
        let second = format!("{first}.2");

        assert_eq!(apart("# Skiff's first\n", "# Kestrel's first\n"), 1);
        assert_eq!(
            skiff.read(&first).as_deref(),
            Some("# Kestrel's first\n"),
            "the worker's copy is beside skiff's"
        );
        assert_eq!(
            kestrel.read(PLANNED).as_deref(),
            Some("# Skiff's first\n"),
            "and the worker took skiff's up, so what it wrote is beside skiff's alone"
        );

        assert_eq!(apart("# Skiff's second\n", "# Kestrel's second\n"), 2);
        assert_eq!(
            skiff.read(&first).as_deref(),
            Some("# Kestrel's first\n"),
            "a later copy that doesn't hold the first leaves it as it is"
        );
        assert_eq!(
            skiff.read(&second).as_deref(),
            Some("# Kestrel's second\n"),
            "and goes beside under a name of its own"
        );
        assert!(
            kestrel.read(&second).is_none() && kestrel.read(&first).is_none(),
            "neither name crosses back"
        );

        // One that begins with a copy beside holds all it held, so it is
        // written over that one, and one a copy beside begins with adds
        // nothing, so it is neither written nor told.
        let longer = "# Kestrel's second\nand more\n";
        assert_eq!(apart("# Skiff's third\n", longer), 3);
        assert_eq!(
            skiff.read(&second).as_deref(),
            Some(longer),
            "a copy that only adds to one beside takes its name"
        );
        assert_eq!(apart("# Skiff's fourth\n", "# Kestrel's first\n"), 3);
        assert_eq!(apart("# Skiff's fifth\n", "# Kestrel's second\n"), 3);
        assert_eq!(skiff.read(&second).as_deref(), Some(longer), "it stands");
        let third = skiff.read(&format!("{first}.3"));
        assert_eq!(third, None, "and no third name is taken");
    }

    // A worker's copy written apart and put beside this end's is told of
    // once, even naming a place in its home, which the copy beside names
    // as this machine does: told every minute on 3 Dec (WCJQSG 506d277f),
    // as it was compared untranslated and so asked and put beside again.
    #[test]
    fn a_workers_copy_put_beside_naming_its_home_is_told_once() {
        const PLANNED: &str = "plans/PLAN-20261203-WRITES.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let above = skiff.places.quests.join("QEST-20261007-WCJQSG");
        fs::create_dir_all(&above).expect("made");
        fs::write(above.join("README.md"), "---\nparent: null\n---\n").expect("written");
        shared(
            &skiff,
            QUEST,
            "---\nid: QEST-20261013-4UHC5Q\nparent: QEST-20261007-WCJQSG\n---\n",
        );
        skiff.write(PLANNED, "# Planned\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        assert!(near.findings().is_empty(), "nothing written apart yet");

        let at = |machine: &Machine| format!("cwd: {}/src\n", machine.places.home.display());
        skiff.write(PLANNED, "# Planned on skiff\n");
        kestrel.write(PLANNED, &at(&kestrel));
        let mut told = Vec::new();
        for _ in 0..4 {
            talk(&mut near, &mut far);
            told.extend(near.findings());
        }
        assert_eq!(
            skiff.read(&theirs_beside(PLANNED, "kestrel")),
            Some(at(&skiff)),
            "the worker's copy is beside skiff's, naming skiff's home"
        );
        assert_eq!(told.len(), 1, "and told of once: {told:?}");

        // Written apart again, the new copy is put beside and told anew,
        // under a name of its own, the first one holding what it doesn't.
        let (second, third) = (
            format!("{}.2", theirs_beside(PLANNED, "kestrel")),
            format!("{}.3", theirs_beside(PLANNED, "kestrel")),
        );
        skiff.write(PLANNED, "# Planned on skiff again\n");
        kestrel.write(PLANNED, &format!("again {}", at(&kestrel)));
        for _ in 0..4 {
            talk(&mut near, &mut far);
            told.extend(near.findings());
        }
        assert_eq!(
            skiff.read(&second),
            Some(format!("again {}", at(&skiff))),
            "the worker's new copy is beside skiff's"
        );
        assert_eq!(told.len(), 2, "and told of too: {told:?}");

        // One naming skiff's home as it stands, which reads back marked
        // otherwise, isn't asked again while it is beside, nor told again
        // on the next link.
        skiff.write(PLANNED, "# Planned on skiff a third time\n");
        kestrel.write(PLANNED, &format!("third {}", at(&skiff)));
        kestrel.exchange(&skiff).look().expect("kestrel looks");
        let ledger = kestrel.places.ledgers().read(QUEST).expect("its ledger");
        let said: BTreeMap<String, State> = ledger
            .files
            .iter()
            .filter(|(key, _)| key.ends_with(PLANNED))
            .map(|(key, entry)| (key.clone(), entry.state()))
            .collect();
        for _ in 0..4 {
            talk(&mut near, &mut far);
            told.extend(near.findings());
        }
        assert_eq!(
            skiff.read(&third),
            Some(format!("third {}", at(&skiff))),
            "the copy naming skiff's home is beside"
        );
        assert_eq!(told.len(), 3, "and told of once: {told:?}");
        a_copy_beside_is_asked_again_only_once_taken_away(
            (&skiff, &kestrel),
            &mut near,
            (PLANNED, &third),
            &said,
        );
    }

    // WCJQSG 6de3ba73 (2), 17:24Z Fri: a room's Journey line, written while
    // this machine wrote the journey too, landed as JOURNEY.md.from-ROOM
    // in about ten quests, since a worker's copy not built on this end's
    // latest went beside, though both ends only added entries. A worker's
    // journey folds in by entry, its entries added and none of this end's
    // taken out, and a file it only appended to is taken, with no copy.
    #[test]
    fn a_workers_journey_and_appends_fold_in_with_no_copy() {
        const NOTES: &str = "attachments/notes.md";
        const HEADING: &str = "# Journey\n\n";
        let began = "- **2026-12-03**: began\n";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "---\nparent: null\n---\n");
        skiff.write("JOURNEY.md", &format!("{HEADING}{began}"));
        skiff.write(NOTES, "one\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);

        let home = "- **2026-12-04**: written at home\n";
        let room = "- **2026-12-04**: written in the room\n";
        skiff.write("JOURNEY.md", &format!("{HEADING}{home}{began}"));
        // The worker takes out what this end began with, which it may not.
        kestrel.write("JOURNEY.md", &format!("{HEADING}{room}"));
        skiff.write(NOTES, "one\ntwo\n");
        kestrel.write(NOTES, "one\ntwo\nthree\n");
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            skiff.read("JOURNEY.md"),
            Some(format!("{HEADING}{room}{home}{began}")),
            "the worker's entry is added, and none of skiff's taken out"
        );
        assert_eq!(
            skiff.read(&theirs_beside("JOURNEY.md", "kestrel")),
            None,
            "with no copy beside"
        );
        assert_eq!(
            (
                skiff.read(NOTES),
                skiff.read(&theirs_beside(NOTES, "kestrel"))
            ),
            (Some("one\ntwo\nthree\n".to_owned()), None),
            "what the worker only appended to is taken, with no copy"
        );
    }

    // WCJQSG f13e674f, 17:46Z Fri: 24 README copies came from rooms beside
    // their quests on this machine, a worker's README written apart going
    // beside though only each machine's sessions differed. A worker's
    // README differing from this end's only in sessions is merged as a
    // node's is, each machine's sessions standing, with no copy.
    #[test]
    fn a_workers_readme_differing_in_sessions_folds_in_with_no_copy() {
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        let session = |id: &str, machine: &str| {
            format!("  - id: {id}\n    status: active\n    process:\n      hostId: {machine}\n")
        };
        let readme = |sessions: &str| {
            format!("---\nid: {QUEST}\nupdated: 2026-12-03\nsessions:\n{sessions}---\n# A Quest\n")
        };
        shared(&skiff, QUEST, &readme(&session("old", "skiff")));
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);

        skiff.write(
            "README.md",
            &readme(&[session("old", "skiff"), session("here", "skiff")].concat()),
        );
        kestrel.write(
            "README.md",
            &readme(&[session("old", "skiff"), session("room", "kestrel")].concat()),
        );
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        let read = skiff.read("README.md").expect("a README");
        assert!(
            ["id: old", "id: here", "id: room"]
                .iter()
                .all(|id| read.contains(id)),
            "each machine's sessions stand: {read}"
        );
        assert_eq!(
            skiff.read(&theirs_beside("README.md", "kestrel")),
            None,
            "with no copy beside"
        );
    }

    // PUR3W9's rooms, 5 December (90eb4f41, 259FDF08's row): a room kept
    // offering its copy of a file home had laid beside its own, and never
    // took home's. Home says its copy newer by its own count and the
    // worker's, taking nothing the worker says of any other machine, so
    // a worker whose copy holds a count home's lacks, as one that took
    // the file from another of the person's machines does, read home's
    // word as written apart and waited for a settling that had been
    // made. It takes home's, then and as home writes on.
    #[test]
    fn a_worker_holding_another_machines_count_takes_this_ends_copy() {
        const NOTES: &str = "attachments/notes.md";
        let kestrel = Machine::new("kestrel");
        let tern = Machine::new("tern");
        shared(&kestrel, QUEST, "# A Quest\n");
        kestrel.write(NOTES, "kestrel's\n");
        kestrel
            .places
            .give_to_write("tern", QUEST)
            .expect("the quest given to write");
        talked(&kestrel, &tern);
        assert_eq!(
            tern.read(NOTES).as_deref(),
            Some("kestrel's\n"),
            "tern holds the notes as kestrel wrote them"
        );

        // skiff holds the quest too, with notes of its own, and has
        // never heard kestrel's.
        let skiff = Machine::new("skiff");
        shared(&skiff, QUEST, "# A Quest\n");
        skiff.write(NOTES, "skiff's\n");
        skiff
            .places
            .give_to_write("tern", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&tern).for_worker();
        let mut far = tern.exchange(&skiff);
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            skiff.read(&theirs_beside(NOTES, "tern")).as_deref(),
            Some("kestrel's\n"),
            "tern's copy is laid beside skiff's"
        );
        assert_eq!(
            (skiff.read(NOTES).as_deref(), tern.read(NOTES).as_deref()),
            (Some("skiff's\n"), Some("skiff's\n")),
            "skiff's stands, and tern takes it"
        );

        // What skiff writes after reaches tern on the same link: of the
        // notes, and of a README the two held alike under counts apart.
        skiff.write(NOTES, "skiff's again\n");
        skiff.write("README.md", "# A Quest, as skiff has it\n");
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            (tern.read(NOTES), tern.read("README.md")),
            (
                Some("skiff's again\n".to_owned()),
                Some("# A Quest, as skiff has it\n".to_owned())
            ),
            "tern holds each as skiff wrote it since"
        );
        assert!(
            none_beside(&skiff, "README.md", "tern") && none_beside(&tern, NOTES, "skiff"),
            "with no copy more beside on either end"
        );
    }

    /// skiff and a worker `named`, lent [`QUEST`] to write, each holding
    /// `readme` and `journey` of it, with each one's end of their link.
    fn lent(
        named: &'static str,
        readme: &str,
        journey: &str,
    ) -> (Machine, Machine, Exchange, Exchange) {
        let skiff = Machine::new("skiff");
        let worker = Machine::new(named);
        shared(&skiff, QUEST, readme);
        skiff.write("JOURNEY.md", journey);
        skiff
            .places
            .give_to_write(named, QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&worker).for_worker();
        let mut far = worker.exchange(&skiff);
        talk(&mut near, &mut far);
        (skiff, worker, near, far)
    }

    /// A journey of `entries`, under its heading.
    fn journey_of(entries: &[&str]) -> String {
        format!("# Journey\n\n{}", entries.concat())
    }

    /// A journey entry of `day` of December 2026 saying `text`.
    fn entry(day: u8, text: &str) -> String {
        format!("- **2026-12-{day:02}**: {text}\n")
    }

    /// A session `id` of a README's, running on `machine`.
    fn session_of(id: &str, machine: &str) -> String {
        format!("  - id: {id}\n    status: active\n    process:\n      hostId: {machine}\n")
    }

    /// [`QUEST`]'s README, holding `sessions`.
    fn readme_of(sessions: &[String]) -> String {
        let sessions = sessions.concat();
        format!("---\nid: {QUEST}\nupdated: 2026-12-03\nsessions:\n{sessions}---\n# A Quest\n")
    }

    /// What a worker named tern says of a file holding `text`, having
    /// changed it `changes` times.
    fn terns(text: &str, changes: u32) -> State {
        State {
            hash: Some(content(text.as_bytes()).hash),
            version: (0..changes).fold(Version::default(), |version, _| version.changed_on("tern")),
        }
    }

    /// Whether `machine` holds no copy of `path` from `other` beside its own.
    fn none_beside(machine: &Machine, path: &str, other: &str) -> bool {
        machine.read(&theirs_beside(path, other)).is_none()
    }

    // Our council on the fold, 4 December (F2, F10, F17, F24): a worker's
    // journey that added nothing to this end's was dropped in silence, so
    // a room kept its own entries in its own order for good and a wait for
    // the quest to reach it read it behind; a worker that settles its own
    // end too, its name sorting first, kept another order than this end
    // did. This end's copy is said newer, so either worker takes it whole.
    #[test]
    fn a_workers_journey_ends_as_this_ends_whatever_it_adds() {
        let [a, b] = [entry(3, "a"), entry(3, "b")];
        let [h, r] = [entry(4, "h"), entry(4, "r")];
        let home = journey_of(&[&h, &a, &b]);
        // The worker's entries in another order, one of them alone, and
        // one more, with what both ends then hold.
        let written = [
            (journey_of(&[&b, &a]), home.clone()),
            (journey_of(&[&a]), home.clone()),
            (journey_of(&[&r, &a, &b]), journey_of(&[&r, &h, &a, &b])),
        ];
        for worker in ["kestrel", "tern"] {
            for (room, both) in &written {
                let (skiff, far_machine, mut near, mut far) =
                    lent(worker, "# A Quest\n", &journey_of(&[&a, &b]));
                skiff.write("JOURNEY.md", &home);
                far_machine.write("JOURNEY.md", room);
                for _ in 0..4 {
                    talk(&mut near, &mut far);
                }
                assert_eq!(
                    (skiff.read("JOURNEY.md"), far_machine.read("JOURNEY.md")),
                    (Some(both.clone()), Some(both.clone())),
                    "skiff and {worker} hold one journey, {worker} having written {room:?}"
                );
                assert!(
                    none_beside(&skiff, "JOURNEY.md", worker)
                        && none_beside(&far_machine, "JOURNEY.md", "skiff"),
                    "with no copy beside on either end, {worker} having written {room:?}"
                );
            }
        }
    }

    // The same for a README (F5, F14, F20, F26): the first test of it read
    // this end's copy alone, for three ids, with a worker whose end
    // settles too. Whichever way the worker's name sorts, both ends hold
    // one README with each machine's sessions, and a worker whose session
    // began and ended with the link down, so its README adds nothing,
    // takes this end's.
    #[test]
    fn a_workers_readme_ends_as_this_ends_whatever_it_adds() {
        let old = session_of("old", "skiff");
        let here = readme_of(&[old.clone(), session_of("here", "skiff")]);
        for worker in ["kestrel", "tern"] {
            let room = readme_of(&[old.clone(), session_of("room", worker)]);
            for stays in [true, false] {
                let (skiff, far_machine, mut near, mut far) = lent(
                    worker,
                    &readme_of(std::slice::from_ref(&old)),
                    &journey_of(&[]),
                );
                far_machine.write("README.md", &room);
                if !stays {
                    // Said to a link that drops before it is heard, and
                    // its session gone again before the next.
                    far.watch.hear_anything();
                    far.look().expect("the worker looks");
                    far_machine.write("README.md", &readme_of(std::slice::from_ref(&old)));
                }
                skiff.write("README.md", &here);
                for _ in 0..4 {
                    talk(&mut near, &mut far);
                }
                let read = skiff.read("README.md").expect("a README");
                assert_eq!(
                    far_machine.read("README.md").as_deref(),
                    Some(read.as_str()),
                    "{worker} holds the README as skiff does, its session staying: {stays}"
                );
                assert_eq!(
                    ["id: old", "id: here", "id: room"].map(|id| read.matches(id).count()),
                    [1, 1, usize::from(stays)],
                    "with each machine's sessions as that machine has them: {read}"
                );
                assert!(
                    none_beside(&skiff, "README.md", worker)
                        && none_beside(&far_machine, "README.md", "skiff"),
                    "and no copy beside on either end"
                );
            }
        }
    }

    // F1, F11, F16, F23: where this end's copy only went on from the
    // worker's, it was kept and nothing said, so the worker, whose end
    // doesn't settle, held the shorter one for good. This end's is said
    // newer and the worker takes it; the worker's that went on from this
    // end's is taken, as before. F6, F22: a worker's emptied copy begins
    // every file, and was read as one this end had appended to, so what
    // the worker took out came back with no copy and nobody told. It goes
    // beside, as any other file written apart.
    #[test]
    fn a_workers_copy_that_only_begins_this_ends_takes_it_whole() {
        const NOTES: &str = "attachments/notes.md";
        let longer = "one\ntwo\nthree\n";
        // What skiff and the worker each write, and what both then hold.
        // A README that isn't merged settles by the same rule.
        let written = [
            (longer, "one\ntwo\n", longer),
            ("one\ntwo\n", longer, longer),
            ("one\ntwo\n", "", "one\ntwo\n"),
            ("", "one\ntwo\n", ""),
        ];
        for (worker, path) in [("kestrel", NOTES), ("tern", NOTES), ("tern", "README.md")] {
            for (home, room, both) in written {
                let (skiff, far_machine, mut near, mut far) =
                    lent(worker, "# A Quest\n", &journey_of(&[]));
                skiff.write(path, "one\n");
                talk(&mut near, &mut far);
                skiff.write(path, home);
                far_machine.write(path, room);
                for _ in 0..4 {
                    talk(&mut near, &mut far);
                }
                assert_eq!(
                    (
                        skiff.read(path).as_deref(),
                        far_machine.read(path).as_deref()
                    ),
                    (Some(both), Some(both)),
                    "skiff and {worker} hold one {path}, {worker} having written {room:?}"
                );
                let emptied = home.is_empty() || room.is_empty();
                assert_eq!(
                    skiff.read(&theirs_beside(path, worker)).as_deref(),
                    emptied.then_some(room),
                    "only where either copy was emptied is {worker}'s kept beside skiff's"
                );
                // A worker whose name sorts first settles its own end as
                // any node does, and keeps skiff's beside what it wrote.
                assert!(
                    worker == "kestrel" || none_beside(&far_machine, path, "skiff"),
                    "and none beside the worker's, having written {room:?}"
                );
            }
        }
    }

    // Found as the second round's tests were written: a worker holding
    // the copy of this end's it last held, as one is whose own change
    // came to nothing while this end wrote, was asked for it whole and
    // had it put beside, though it holds nothing this end hasn't had. It
    // is only behind, and takes this end's.
    #[test]
    fn a_worker_only_behind_this_ends_copy_has_none_put_beside() {
        const NOTES: &str = "attachments/notes.md";
        let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        skiff.write(NOTES, "one\n");
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert_eq!(tern.read(NOTES).as_deref(), Some("one\n"), "tern holds it");
        // tern writes and takes its words back, said to a link that
        // drops before it is heard, while skiff writes its own.
        tern.write(NOTES, "two\n");
        far.watch.hear_anything();
        far.look().expect("the worker looks");
        tern.write(NOTES, "one\n");
        skiff.write(NOTES, "another\n");
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            (skiff.read(NOTES).as_deref(), tern.read(NOTES).as_deref()),
            (Some("another\n"), Some("another\n")),
            "skiff's stands, and tern takes it"
        );
        assert!(
            none_beside(&skiff, NOTES, "tern"),
            "with no copy of what tern holds, which skiff once did, beside it"
        );

        // Our third round (F2, F13, F18, F26): tern takes skiff's next
        // copy, which skiff never hears it holds, and writes the copy it
        // last said it held over it. That is a change made on skiff's
        // copy, on purpose, and is kept as any written apart is.
        skiff.write(NOTES, "more\n");
        near.watch.hear_anything();
        let mut to_far = near.look().expect("skiff looks");
        for _ in 0..20 {
            let mut to_near = Vec::new();
            for say in to_far.drain(..) {
                to_near.extend(far.hear(say).expect("tern hears"));
            }
            if tern.read(NOTES).as_deref() == Some("more\n") {
                break;
            }
            for say in to_near {
                to_far.extend(near.hear(say).expect("skiff hears"));
            }
        }
        assert_eq!(tern.read(NOTES).as_deref(), Some("more\n"), "tern took it");
        tern.write(NOTES, "another\n");
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            skiff.read(&theirs_beside(NOTES, "tern")).as_deref(),
            Some("another\n"),
            "what tern wrote on skiff's copy is kept, not said over unseen"
        );
    }

    // Our second round on the fold (F1, F10, F15, F22): this end kept
    // which copy of a worker's it stood over for as long as the quest was
    // shared, so a worker that took this end's copy and then wrote those
    // bytes again, on purpose, had them said over each time. Written on
    // this end's copy, they are a change like any other, and taken.
    #[test]
    fn a_copy_stood_over_and_written_again_on_this_ends_is_taken() {
        const NOTES: &str = "attachments/notes.md";
        let (longer, shorter) = ("one\ntwo\nthree\n", "one\ntwo\n");
        for worker in ["kestrel", "tern"] {
            let (skiff, far_machine, mut near, mut far) =
                lent(worker, "# A Quest\n", &journey_of(&[]));
            skiff.write(NOTES, "one\n");
            talk(&mut near, &mut far);
            skiff.write(NOTES, longer);
            far_machine.write(NOTES, shorter);
            for _ in 0..4 {
                talk(&mut near, &mut far);
            }
            assert_eq!(
                far_machine.read(NOTES).as_deref(),
                Some(longer),
                "{worker} takes skiff's copy, which stood over its own"
            );

            far_machine.write(NOTES, shorter);
            for _ in 0..4 {
                talk(&mut near, &mut far);
            }
            assert_eq!(
                (
                    skiff.read(NOTES).as_deref(),
                    far_machine.read(NOTES).as_deref()
                ),
                (Some(shorter), Some(shorter)),
                "what {worker} then wrote on skiff's copy is taken, the same bytes or not"
            );
            assert!(
                none_beside(&skiff, NOTES, worker),
                "with no copy beside skiff's"
            );
        }
    }

    // Our second round (F4, F11, F17, F25): whether a worker's journey
    // added anything was judged by its entries alone, so one holding a
    // line above its first entry, or ending short of a line's end, was
    // read as adding nothing or run into the next entry, and this end's
    // copy then said over it: the worker's text was on neither machine.
    // A journey is merged only where nothing of it would be lost, and
    // goes beside otherwise, as does one written apart from none here.
    #[test]
    fn a_workers_journey_is_merged_only_where_nothing_of_it_is_lost() {
        let [a, b] = [entry(3, "a"), entry(3, "b")];
        let [h, r] = [entry(4, "h"), entry(4, "r")];
        let home = journey_of(&[&h, &a, &b]);
        let noted = format!("# Journey\n\nA note.\n\n{r}{a}{b}");
        let short = format!("{}- **2026-12-04**: r", journey_of(&[&a, &b]));
        // What the worker writes, and whether it is merged.
        let written = [
            (journey_of(&[&r, &a, &b]), true),
            (noted, false),
            (short, false),
        ];
        for (room, merged) in &written {
            let (skiff, tern, mut near, mut far) =
                lent("tern", "# A Quest\n", &journey_of(&[&a, &b]));
            skiff.write("JOURNEY.md", &home);
            tern.write("JOURNEY.md", room);
            for _ in 0..4 {
                talk(&mut near, &mut far);
            }
            let both = if *merged {
                journey_of(&[&r, &h, &a, &b])
            } else {
                home.clone()
            };
            assert_eq!(
                skiff.read("JOURNEY.md").as_deref(),
                Some(both.as_str()),
                "skiff's journey, tern having written {room:?}"
            );
            assert_eq!(
                skiff.read(&theirs_beside("JOURNEY.md", "tern")),
                (!merged).then(|| room.clone()),
                "one not merged is kept beside, whole: {room:?}"
            );
        }

        // skiff's own journey gone, the worker's has nothing to add to.
        let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[&a, &b]));
        fs::remove_file(skiff.places.quests.join(QUEST).join("JOURNEY.md"))
            .expect("skiff's journey removed");
        tern.write("JOURNEY.md", &journey_of(&[&r, &a, &b]));
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        assert_eq!(
            (
                skiff.read("JOURNEY.md"),
                skiff.read(&theirs_beside("JOURNEY.md", "tern"))
            ),
            (None, Some(journey_of(&[&r, &a, &b]))),
            "a journey taken away here isn't written again from a worker's"
        );
    }

    // F3, F13, and the second round's F2, F8, F16, F23: a worker's
    // journey was merged with nothing both ends had held, so an entry this
    // end took out after the worker's copy of it came back with the
    // worker's next entry, from the first fold on. Merged against this
    // end's journey as the worker last held it, the worker adds only what
    // is new, the first time and each time after.
    #[test]
    fn a_workers_journey_brings_back_no_entry_this_end_took_out() {
        let [a, b] = [entry(3, "a"), entry(3, "b")];
        let [h, r, next] = [entry(4, "h"), entry(4, "r"), entry(5, "next")];
        let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[&a, &b]));
        // skiff takes `a` out while tern, still holding it, adds one.
        skiff.write("JOURNEY.md", &journey_of(&[&h, &b]));
        tern.write("JOURNEY.md", &journey_of(&[&r, &a, &b]));
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        let both = Some(journey_of(&[&r, &h, &b]));
        assert_eq!(
            (skiff.read("JOURNEY.md"), tern.read("JOURNEY.md")),
            (both.clone(), both),
            "the worker's entry is added, and what skiff took out stays out"
        );

        // And `h`, which tern has held since, while tern adds one more.
        skiff.write("JOURNEY.md", &journey_of(&[&r, &b]));
        tern.write("JOURNEY.md", &journey_of(&[&next, &r, &h, &b]));
        for _ in 0..4 {
            talk(&mut near, &mut far);
        }
        let both = Some(journey_of(&[&next, &r, &b]));
        assert_eq!(
            (skiff.read("JOURNEY.md"), tern.read("JOURNEY.md")),
            (both.clone(), both),
            "the next is added too, and what skiff took out since stays out"
        );
        assert!(
            none_beside(&skiff, "JOURNEY.md", "tern"),
            "with no copy beside"
        );
    }

    // F18: a worker's journey added its entries to this end's however
    // large the two then were, so a worker sending sixteen mebibytes of
    // new entries at a time grew a file here without end. A merge that
    // would make a file larger than a worker may send goes beside.
    #[test]
    fn a_worker_grows_no_journey_past_the_largest_file_it_may_send() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let mut takes = |text: &str, changes: u32| {
            let (said, body) = (terns(text, changes), Some(text.as_bytes()));
            near.take_file(QUEST, "record/JOURNEY.md", &said, body, None)
                .expect("the worker's journey is heard");
        };
        let large = |text: &str| entry(4, &text.repeat(9 << 20));
        let (small, ours, theirs) = (entry(3, "small"), large("o"), large("t"));

        skiff.write("JOURNEY.md", &journey_of(&[&ours]));
        takes(&journey_of(&[&small]), 1);
        assert_eq!(
            skiff.read("JOURNEY.md"),
            Some(journey_of(&[&ours, &small])),
            "a worker's entry is added to a journey that stays within it"
        );
        takes(&journey_of(&[&theirs]), 2);
        assert_eq!(
            skiff.read("JOURNEY.md").map(|journey| journey.len()),
            Some(journey_of(&[&ours, &small]).len()),
            "one that would grow it past what a worker may send adds nothing"
        );
        assert_eq!(
            skiff
                .read(&theirs_beside("JOURNEY.md", "tern"))
                .map(|journey| journey.len()),
            Some(journey_of(&[&theirs]).len()),
            "and is kept beside"
        );
    }

    // The seat that owns mycelium, 5 December: a worker's file is no
    // larger than sixteen mebibytes and no more than eight are asked of
    // it at once, but nothing bounded what it wrote of a quest in all,
    // so a worker that kept naming new files filled this machine's disk
    // sixteen mebibytes at a time.
    #[test]
    fn a_worker_writes_no_more_of_a_quest_than_its_bound_in_all() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        // What the worker wrote before, a mebibyte under its bound: a
        // file of that length with nothing written, and the ledger's
        // count of it.
        let wrote = (1_u64 << 30) - (1 << 20);
        let big = skiff.places.quests.join(QUEST).join("attachments/big.bin");
        fs::create_dir_all(big.parent().expect("a file has a folder")).expect("made");
        let sized = fs::File::create(big).and_then(|file| file.set_len(wrote));
        sized.expect("a file of that length");
        let ledger = skiff.places.state.join("shared");
        let ledger = ledger.join(format!("{QUEST}.json"));
        let read = fs::read(&ledger).expect("the quest's ledger");
        let mut held: serde_json::Value = serde_json::from_slice(&read).expect("read");
        held["written"] = serde_json::json!({"tern": {"attachments/big.bin": wrote}});
        fs::write(&ledger, held.to_string()).expect("written");
        let before = crate::lines::said().len();
        let mut takes = |name: &str, text: &str| {
            let key = format!("record/attachments/{name}");
            let (said, body) = (terns(text, 1), Some(text.as_bytes()));
            near.take_file(QUEST, &key, &said, body, None)
                .expect("the worker's file is heard");
        };
        let past = "p".repeat(1 << 20);

        takes("small.txt", "small\n");
        takes("past.txt", &past);
        takes("more.txt", &past);

        assert_eq!(
            skiff.read("attachments/small.txt").as_deref(),
            Some("small\n"),
            "a file that leaves the worker within its bound is taken"
        );
        let length = |name: &str| skiff.read(name).map(|text| text.len());
        assert_eq!(
            (
                length("attachments/past.txt"),
                length("attachments/more.txt")
            ),
            (None, None),
            "one that would take it past isn't, nor any after"
        );
        let said = crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains(QUEST) && line.contains("the most a worker may"))
            .count();
        assert_eq!(said, 1, "which the log says once a link");
        let told = near.findings();
        let told: Vec<&str> = told.iter().map(|draft| draft.text.as_str()).collect();
        assert_eq!(
            told.len(),
            1,
            "and the quest's sessions are told once: {told:?}"
        );
        let named = BTreeMap::from([("record/attachments/next.txt".to_owned(), terns("n", 1))]);
        assert_eq!(
            near.written_by_worker(QUEST, &named),
            Vec::new(),
            "and nothing more of the quest is asked of the worker on this link"
        );
    }

    /// The quest's ledger on `skiff`, as the JSON it is kept as.
    fn ledger_kept(skiff: &Machine) -> (PathBuf, serde_json::Value) {
        let ledger = skiff.places.state.join("shared");
        let ledger = ledger.join(format!("{QUEST}.json"));
        let read = fs::read(&ledger).expect("the quest's ledger");
        (ledger, serde_json::from_slice(&read).expect("read"))
    }

    /// Has `skiff`'s ledger of the quest count `written` as what tern
    /// wrote of its record, by path, and its record hold a file of
    /// `held` bytes, nothing written in it, as `attachments/big.bin`.
    fn tern_wrote(skiff: &Machine, held: u64, written: &serde_json::Value) {
        let big = skiff.places.quests.join(QUEST).join("attachments/big.bin");
        fs::create_dir_all(big.parent().expect("a file has a folder")).expect("made");
        let sized = fs::File::create(big).and_then(|file| file.set_len(held));
        sized.expect("a file of that length");
        let (ledger, mut kept) = ledger_kept(skiff);
        kept["written"] = serde_json::json!({"tern": written});
        fs::write(ledger, kept.to_string()).expect("written");
    }

    /// Has `near` take tern's file `name` of the quest's attachments,
    /// holding `text`.
    fn tern_sends(near: &mut Exchange, name: &str, text: &str) {
        let key = format!("record/attachments/{name}");
        let (said, body) = (terns(text, 1), Some(text.as_bytes()));
        near.take_file(QUEST, &key, &said, body, None)
            .expect("the worker's file is heard");
    }

    // Our council on the first cut, 5 December: nothing held that a
    // file taken out of the record makes room, the only way back for an
    // honest worker at its bound, and what was forgotten so was kept
    // nowhere, so every file refused after walked all the worker wrote
    // again.
    #[test]
    fn a_workers_file_taken_out_of_the_record_makes_room() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let most = 1_u64 << 30;
        let wrote = serde_json::json!({
            "attachments/big.bin": most - (1 << 20),
            "attachments/gone.bin": most,
        });
        tern_wrote(&skiff, most - (1 << 20), &wrote);

        tern_sends(&mut near, "fits.txt", &"f".repeat(1 << 19));
        tern_sends(&mut near, "past.txt", &"p".repeat(1 << 20));

        let length = |name: &str| skiff.read(name).map(|text| text.len());
        assert_eq!(
            (
                length("attachments/fits.txt"),
                length("attachments/past.txt")
            ),
            (Some(1 << 19), None),
            "one that fits once a file here no longer is forgotten is taken, one past isn't"
        );
        let (_, kept) = ledger_kept(&skiff);
        let counted = &kept["written"]["tern"];
        assert!(
            counted.get("attachments/gone.bin").is_none()
                && counted.get("attachments/fits.txt").is_some(),
            "and the ledger is kept so: {counted}"
        );
    }

    // Our council on the first cut too: a copy already beside that
    // begins with what the worker sends holds it, so nothing is
    // written, yet it was counted down to the shorter body's length. A
    // worker sent a file's first byte to count sixteen mebibytes as four
    // kibibytes, and so wrote past its bound many times over.
    #[test]
    fn a_copy_beside_counts_as_long_as_it_stands_whatever_the_worker_sends_after() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        skiff.write("attachments/notes.txt", "this machine's own\n");
        near.watch.hear_anything();
        near.look().expect("looks");
        let long = "b".repeat(1 << 16);

        tern_sends(&mut near, "notes.txt", &long);
        tern_sends(&mut near, "notes.txt", "b");

        let beside = theirs_beside("attachments/notes.txt", "tern");
        assert_eq!(
            skiff.read(&beside).map(|text| text.len()),
            Some(1 << 16),
            "the worker's copy stands beside, as long as it was"
        );
        let (_, kept) = ledger_kept(&skiff);
        let counted = kept["written"]["tern"][beside.as_str()].as_u64();
        assert!(
            counted.is_some_and(|counted| counted >= 1 << 16),
            "and counts for as much, not for the shorter body: {counted:?}"
        );
    }

    // Our council on the first cut too: a file counted four kibibytes
    // at least, but the folders its path made counted nothing, so one
    // empty file under a path a thousand folders deep cost a worker
    // four kibibytes of its bound and this disk a thousand folders.
    #[test]
    fn each_folder_a_workers_path_names_counts_toward_its_bound() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let held = (1_u64 << 30) - (16 << 10);
        let wrote = serde_json::json!({"attachments/big.bin": held});
        tern_wrote(&skiff, held, &wrote);

        tern_sends(&mut near, "flat.txt", "f");
        tern_sends(&mut near, "a/b/c/deep.txt", "d");

        let length = |name: &str| skiff.read(name).map(|text| text.len());
        assert_eq!(
            (
                length("attachments/flat.txt"),
                length("attachments/a/b/c/deep.txt")
            ),
            (Some(1), None),
            "a small file in a folder there is taken, one as small down three more isn't"
        );
        assert!(
            !skiff
                .places
                .quests
                .join(QUEST)
                .join("attachments/a")
                .exists(),
            "and no folder of its path is made"
        );
    }

    // Our council on the second cut, 5 December: a quest gone full
    // dropped all that was asked of the worker, which is all a leaving
    // worker is held by, so one at its bound was let go holding the
    // files this machine refused, and they went with it.
    #[test]
    fn a_worker_at_its_bound_is_waited_on_for_what_was_refused() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let most = 1_u64 << 30;
        let wrote = serde_json::json!({"attachments/big.bin": most});
        tern_wrote(&skiff, most, &wrote);

        tern_sends(&mut near, "past.txt", "p");

        assert_eq!(
            skiff.read("attachments/past.txt"),
            None,
            "one past the bound isn't taken"
        );
        let (files, quests) = near.waiting_on();
        assert!(
            files >= 1
                && quests
                    .iter()
                    .any(|quest| quest.contains("past what a worker may write")),
            "and the worker is waited on for it, never let go holding it: {quests:?}"
        );
        let told = near.findings();
        assert!(
            told.iter().all(|draft| !draft.text.contains("past.txt")),
            "the quest's sessions are told nothing in the worker's words"
        );
        let ledgers = skiff.places.ledgers();
        let stopped = near.stop(&ledgers, QUEST, "its share stops");
        stopped.expect("stopped");
        assert_eq!(
            near.waiting_on().0,
            0,
            "and a quest shared no longer is waited on for nothing"
        );
    }

    // The same council: a path this disk can't write made each folder
    // it names before the write of its file failed, and a file never
    // written is never counted, so a worker made folders without number
    // at no cost to its bound.
    #[test]
    fn a_workers_path_too_long_to_write_makes_no_folder() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let record = skiff.places.quests.join(QUEST);

        tern_sends(&mut near, &format!("d1/d2/{}", "x".repeat(250)), "x");
        tern_sends(&mut near, &format!("{}f.txt", "e/".repeat(600)), "x");

        assert!(
            !record.join("attachments/d1").exists() && !record.join("attachments/e").exists(),
            "neither a name nor a path longer than a worker may write makes a folder"
        );
    }

    // Our council on the third cut, 5 December: a file refused for its
    // path's length was asked for, crossed, and dropped with a line in
    // the log, waited on by nothing, so a leaving worker was let go
    // with a file only it held: the loss the cut before closed for a
    // full quest.
    #[test]
    fn a_file_whose_path_is_too_long_is_waited_on_and_never_asked_for() {
        let (_skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let long = format!("record/attachments/{}.txt", "x".repeat(250));
        let named = BTreeMap::from([(long, terns("x", 1))]);

        let asked = near.written_by_worker(QUEST, &named);

        assert_eq!(
            asked,
            Vec::new(),
            "what would be refused once it came is never asked for"
        );
        assert_eq!(
            near.waiting_on().0,
            1,
            "and the worker is waited on for it, never let go holding it"
        );
        let told = near.findings();
        assert_eq!(told.len(), 1, "the quest's sessions are told: {told:?}");
        assert!(
            told.iter().all(|draft| !draft.text.contains("xxxx")),
            "never in the worker's words: {told:?}"
        );
        near.written_by_worker(QUEST, &named);
        assert_eq!(
            (near.findings().len(), near.waiting_on().0),
            (0, 1),
            "said again, it is waited on still, and the sessions told no more"
        );
    }

    // The Mac's round on the fourth cut, 5 December: a path's length was
    // judged before whether the worker was only behind, so a worker
    // holding the copy it last took of a long-named file of this end's,
    // changed here since, was waited on for it and the sessions told the
    // file was on the worker alone, of one that is here and newer. What
    // the worker then writes of it is its own, and waited on as any is.
    #[test]
    fn a_worker_is_held_for_a_long_named_file_only_once_it_writes_it() {
        let notes = format!("attachments/{}.md", "n".repeat(140));
        let (skiff, tern, mut near, mut far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        skiff.write(&notes, "one\n");
        for _ in 0..2 {
            talk(&mut near, &mut far);
        }
        assert_eq!(tern.read(&notes).as_deref(), Some("one\n"), "tern holds it");
        skiff.write(&notes, "another\n");
        near.watch.hear_anything();
        near.look().expect("skiff looks");
        near.findings();
        let named = BTreeMap::from([(format!("record/{notes}"), terns("one\n", 1))]);

        let asked = near.written_by_worker(QUEST, &named);

        assert!(
            !asked.iter().any(|say| matches!(say, Say::Want { .. })),
            "a copy only behind is never asked for: {asked:?}"
        );
        let told = near.findings();
        assert_eq!(
            (near.waiting_on().0, told.len()),
            (0, 0),
            "nor waited on, nor said to be on the worker alone: {told:?}"
        );

        let named = BTreeMap::from([(format!("record/{notes}"), terns("tern's own\n", 2))]);
        let asked = near.written_by_worker(QUEST, &named);
        assert_eq!(
            (asked, near.waiting_on().0, near.findings().len()),
            (Vec::new(), 1, 1),
            "what it writes of it since is waited on, never asked, and told"
        );
    }

    // The same council: the file a full quest waits on was waited on
    // whatever became of the writing, so taking the writing back, which
    // let a held worker go before, let it go no longer.
    #[test]
    fn a_quest_whose_writing_is_taken_back_holds_its_worker_no_longer() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let most = 1_u64 << 30;
        let wrote = serde_json::json!({"attachments/big.bin": most});
        tern_wrote(&skiff, most, &wrote);
        tern_sends(&mut near, "past.txt", "p");
        let long = format!("record/attachments/{}.txt", "x".repeat(250));
        let named = BTreeMap::from([(long, terns("x", 1))]);
        near.written_by_worker(QUEST, &named);
        assert!(
            near.waiting_on().0 >= 1,
            "a worker at its bound is waited on for what was refused"
        );

        skiff
            .places
            .give("tern", QUEST)
            .expect("given to read alone");

        assert_eq!(
            near.waiting_on().0,
            0,
            "one that may write the quest no longer is waited on for nothing it wrote"
        );
    }

    // Stated as #890's limit: only the link whose own look stopped a
    // share forgot what a full quest waits on, so one another link
    // stopped, a person's unshare among them, held its worker still,
    // for files this machine takes of it no longer.
    #[test]
    fn a_full_quest_another_link_stops_holds_its_worker_no_longer() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let most = 1_u64 << 30;
        let wrote = serde_json::json!({"attachments/big.bin": most});
        tern_wrote(&skiff, most, &wrote);
        tern_sends(&mut near, "past.txt", "p");
        let long = format!("record/attachments/{}.txt", "x".repeat(250));
        let named = BTreeMap::from([(long, terns("x", 1))]);
        near.written_by_worker(QUEST, &named);
        assert!(
            near.waiting_on().0 >= 2,
            "a worker at its bound is waited on for what was refused"
        );

        // As another link's look stops it: the ledger goes, and this
        // link hears nothing of it.
        let ledgers = skiff.places.ledgers();
        ledgers.end(QUEST).expect("stopped by another link");
        assert!(
            skiff.places.given_to_write("tern", QUEST),
            "the worker may write it still"
        );

        assert_eq!(
            near.waiting_on().0,
            0,
            "a quest shared here no longer is waited on for nothing of it"
        );
    }

    // Council 000071: whether a ledger is there was asked in a way that
    // answers no for any fault, so a state folder that couldn't be read
    // as a worker left let it go holding the files refused of it.
    #[test]
    fn a_full_quest_whose_ledger_cant_be_told_holds_its_worker_still() {
        use std::os::unix::fs::PermissionsExt;

        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let most = 1_u64 << 30;
        let wrote = serde_json::json!({"attachments/big.bin": most});
        tern_wrote(&skiff, most, &wrote);
        tern_sends(&mut near, "past.txt", "p");
        let long = format!("record/attachments/{}.txt", "x".repeat(250));
        let named = BTreeMap::from([(long, terns("x", 1))]);
        near.written_by_worker(QUEST, &named);
        let waited = near.waiting_on().0;
        assert!(waited >= 2, "waited on for what was refused");

        // Nothing in a folder locked so can be told to be there or not.
        let shared = skiff.places.state.join("shared");
        let lock = |mode: u32| {
            fs::set_permissions(&shared, fs::Permissions::from_mode(mode)).expect("set");
        };
        lock(0o000);
        if fs::read_dir(&shared).is_ok() {
            lock(0o755);
            eprintln!("skipped: a folder locked 0o000 is read here, as it is by root");
            return;
        }
        let unsure = near.waiting_on().0;
        lock(0o755);

        assert_eq!(
            unsure, waited,
            "a ledger that can't be told is not read as a quest shared no longer"
        );
    }

    /// The lines said since `before` of [`QUEST`]'s worker waited on no
    /// longer.
    fn let_go(before: usize) -> Vec<String> {
        let said = crate::lines::said();
        let let_go = said[before..]
            .iter()
            .filter(|line| line.contains(QUEST) && line.contains("waited on no longer"));
        let_go.cloned().collect()
    }

    /// Has tern fill [`QUEST`] with all a worker may write and send one
    /// file past that, which `near` refuses and waits on.
    fn tern_fills(skiff: &Machine, near: &mut Exchange) {
        let most = 1_u64 << 30;
        let wrote = serde_json::json!({"attachments/big.bin": most});
        tern_wrote(skiff, most, &wrote);
        tern_sends(near, "past.txt", "p");
    }

    /// Has tern say `count` files of [`QUEST`] at paths longer than a
    /// worker may write, which `near` refuses and waits on.
    fn tern_names_long(near: &mut Exchange, count: usize) {
        let long = |at: usize| format!("record/attachments/{}{at}.txt", "x".repeat(250));
        let named: BTreeMap<String, State> =
            (0..count).map(|at| (long(at), terns("x", 1))).collect();
        near.written_by_worker(QUEST, &named);
    }

    // Stated as that change's limit, and the one its reader asked for
    // first: a worker let go of a full quest because it is shared here
    // no longer left with what was refused of it and no line in the
    // log, so nothing said those files stayed on it alone. Council
    // 000116: the count is this link's own, so two long names hold it
    // to each; and writing given again to a quest shared no longer
    // lets nothing go.
    #[test]
    fn a_worker_let_go_of_a_full_quest_shared_no_longer_is_said_once() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        tern_fills(&skiff, &mut near);
        tern_names_long(&mut near, 2);
        assert_eq!(near.waiting_on().0, 3, "waited on for what was refused");

        let before = crate::lines::said().len();
        near.look().expect("skiff looks");
        assert_eq!(let_go(before), [""; 0], "shared still, nothing is said");

        // As another link's look stops it.
        let ledgers = skiff.places.ledgers();
        ledgers.end(QUEST).expect("stopped by another link");
        for _ in 0..2 {
            near.look().expect("skiff looks");
        }

        let said = let_go(before);
        assert_eq!(said.len(), 1, "said once, however many looks: {said:?}");
        let whose = said[0].contains("tern") && said[0].contains("3 as this link counts them");
        assert!(
            whose,
            "with the worker and how many it was held for: {said:?}"
        );

        // Shared here again, the worker is waited on again, so its
        // being let go a second time is said a second time.
        share(&skiff, QUEST);
        near.look().expect("skiff looks");
        assert_eq!(near.waiting_on().0, 3, "waited on again");
        assert_eq!(let_go(before).len(), 1, "with nothing more said");
        ledgers.end(QUEST).expect("stopped again");
        near.look().expect("skiff looks");
        assert_eq!(let_go(before).len(), 2, "let go again, said again");

        // A worker whose writing was taken back while the quest was
        // shared was let go then, so the quest's stop lets nothing go.
        share(&skiff, QUEST);
        near.look().expect("skiff looks");
        skiff.places.give("tern", QUEST).expect("taken back");
        near.look().expect("skiff looks");
        assert_eq!(near.waiting_on().0, 0, "waited on no longer");
        ledgers.end(QUEST).expect("stopped a third time");
        near.look().expect("skiff looks");
        assert_eq!(let_go(before).len(), 2, "with nothing said of it");

        // Nor does its writing given again while it is shared no longer.
        let given = skiff.places.give_to_write("tern", QUEST);
        given.expect("given again");
        near.look().expect("skiff looks");
        assert_eq!(let_go(before).len(), 2, "nothing was let go");
    }

    // The same of a quest this link's own look stops, which forgets
    // what it refused of it: its line said the quest shared no longer
    // and nothing of the files its worker was left holding. Council
    // 000116: the line came before the stop's own; and nothing held
    // that a ledger which can't be told to be there or not lets
    // nothing go, as the wait holds it as there.
    #[test]
    fn a_worker_let_go_of_a_quest_this_link_stops_is_said_as_it_stops() {
        use std::os::unix::fs::PermissionsExt;

        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        tern_names_long(&mut near, 1);
        assert_eq!(near.waiting_on().0, 1, "waited on for what was refused");
        let before = crate::lines::said().len();

        let ledgers = skiff.places.ledgers();
        let stopped = near.stop(&ledgers, QUEST, "its share stops");
        stopped.expect("stopped");
        near.look().expect("skiff looks");

        let said = let_go(before);
        assert_eq!(said.len(), 1, "said once, as it stops: {said:?}");
        let whose = said[0].contains("tern") && said[0].contains("1 as this link counts them");
        assert!(
            whose,
            "with the worker and how many it was held for: {said:?}"
        );
        let lines = crate::lines::said();
        let at = |text: &str| lines.iter().rposition(|line| line.contains(text));
        let (stop, told) = (at("its share stops"), at("waited on no longer"));
        assert!(stop.is_some() && stop < told, "after the stop's own line");

        // Shared and refused again, its ledger then in a folder locked
        // so that nothing in it can be told to be there or not.
        share(&skiff, QUEST);
        tern_names_long(&mut near, 1);
        assert_eq!(near.waiting_on().0, 1, "waited on again");
        let shared = skiff.places.state.join("shared");
        let lock = |mode: u32| {
            fs::set_permissions(&shared, fs::Permissions::from_mode(mode)).expect("set");
        };
        lock(0o000);
        if fs::read_dir(&shared).is_ok() {
            lock(0o755);
            eprintln!("skipped: a folder locked 0o000 is read here, as it is by root");
            return;
        }
        drop(near.look());
        lock(0o755);
        assert_eq!(
            let_go(before).len(),
            1,
            "one that can't be told lets nothing go"
        );
        ledgers.end(QUEST).expect("stopped by another link");
        near.look().expect("skiff looks");
        assert_eq!(let_go(before).len(), 2, "and one gone for sure does");
    }

    // Council 000116: a look that stops an ended quest takes it back
    // from every worker in the same act, so where another link's look
    // stopped it this link found its worker writing it no longer and
    // said nothing: the commonest stop, said or not by which link
    // looked first.
    #[test]
    fn a_worker_let_go_as_an_ended_quest_is_taken_back_from_it_is_said() {
        let readme = shared_readme("active");
        let (skiff, _tern, mut near, _far) = lent("tern", &readme, &journey_of(&[]));
        tern_fills(&skiff, &mut near);
        // A second file past a full quest is counted with the first.
        // The wait isn't read before the stop, so what is said of it
        // is by what was found as the files were refused.
        tern_sends(&mut near, "more.txt", "m");
        let before = crate::lines::said().len();

        // It ends here, and another machine's link stops it as its look
        // does one ended at both ends, taking it back from tern.
        skiff.write("README.md", &shared_readme("concluded"));
        let kestrel = Machine::new("kestrel");
        let mut peer = skiff.exchange(&kestrel);
        let done = peer.stops_ended(&skiff.places.ledgers(), QUEST);
        assert!(done.expect("stopped"), "the other link is done with it");
        let places = &skiff.places;
        let stopped = !places.ledgers().shares(QUEST) && !places.given_to_write("tern", QUEST);
        assert!(
            stopped,
            "stopped by the other link, and taken back from tern"
        );

        for _ in 0..2 {
            near.look().expect("skiff looks");
        }
        let said = let_go(before);
        assert_eq!(said.len(), 1, "said once, at this link's look: {said:?}");
        let whose = said[0].contains("tern") && said[0].contains("1 as this link counts them");
        assert!(
            whose,
            "with the worker and how many it was held for: {said:?}"
        );
    }

    // Council 000118: a worker's hand-over is judged by the wait with
    // no look before it, and ends the link, so a quest another link
    // stopped since this link's last look let its worker leave with
    // nothing said. And two the line was said of falsely: a worker
    // that had removed every file refused of the quest, told that 0
    // stay on it; and one whose writing was taken back since the last
    // look, let go then, told as the quest stopped.
    #[test]
    fn a_worker_let_go_is_said_as_its_hand_over_is_judged() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        tern_names_long(&mut near, 1);
        let before = crate::lines::said().len();

        // As another link's look stops it, with no look of this link's
        // before the wait is read.
        let ledgers = skiff.places.ledgers();
        ledgers.end(QUEST).expect("stopped by another link");
        let waits = near.waiting_on().0;

        let said = let_go(before);
        assert_eq!(said.len(), 1, "said as the wait is read: {said:?}");
        let one = said[0].contains("1 as this link counts them");
        assert!(one && waits == 0, "of the one, held no longer: {said:?}");

        // Shared again, the worker says it holds that file no longer,
        // so this link's stop lets it go holding nothing refused.
        share(&skiff, QUEST);
        assert_eq!(near.waiting_on().0, 1, "waited on again");
        let long = format!("record/attachments/{}0.txt", "x".repeat(250));
        let gone = State {
            hash: None,
            ..terns("x", 2)
        };
        near.written_by_worker(QUEST, &BTreeMap::from([(long, gone)]));
        let stopped = near.stop(&ledgers, QUEST, "its share stops");
        stopped.expect("stopped");
        assert_eq!(let_go(before).len(), 1, "nothing is said of no file");

        // Shared and refused again, its writing is taken back with no
        // look since: the worker was let go then, not by the stop.
        share(&skiff, QUEST);
        tern_names_long(&mut near, 1);
        assert_eq!(near.waiting_on().0, 1, "waited on again");
        skiff.places.give("tern", QUEST).expect("taken back");
        let stopped = near.stop(&ledgers, QUEST, "its share stops");
        stopped.expect("stopped");
        assert_eq!(let_go(before).len(), 1, "the stop lets nothing go");
    }

    // The same council: a Mac takes 1,024 bytes of a whole path, the
    // record's own included, so a path of that length under a record
    // made its folders there before the write of its file failed.
    #[test]
    fn a_workers_path_is_short_of_what_any_disk_here_takes() {
        let (skiff, _tern, mut near, _far) = lent("tern", "# A Quest\n", &journey_of(&[]));
        let record = skiff.places.quests.join(QUEST);

        tern_sends(&mut near, &format!("{}f.txt", "e/".repeat(300)), "x");

        assert!(
            !record.join("attachments/e").exists(),
            "a path of some six hundred bytes makes no folder"
        );
    }

    // F18 too: a README's sessions are joined each against every other,
    // so a worker's README of many thousands held the quest's ledger for
    // as long as the worker cared to make it. Where either copy is past
    // 256 KiB, three times the longest README here, they aren't merged,
    // and the worker's goes beside (the second round's F6, F13, F18).
    #[test]
    fn a_workers_readme_is_merged_only_while_it_is_short() {
        let old = session_of("old", "skiff");
        let (skiff, _tern, mut near, _far) = lent(
            "tern",
            &readme_of(std::slice::from_ref(&old)),
            &journey_of(&[]),
        );
        let mut takes = |text: &str, changes: u32| {
            let (said, body) = (terns(text, changes), Some(text.as_bytes()));
            near.take_file(QUEST, README, &said, body, None)
                .expect("the worker's README is heard");
        };
        skiff.write(
            "README.md",
            &readme_of(&[old.clone(), session_of("here", "skiff")]),
        );
        takes(&readme_of(&[old.clone(), session_of("room", "tern")]), 1);
        let short = skiff.read("README.md").expect("a README");
        assert!(
            short.contains("id: room") && none_beside(&skiff, "README.md", "tern"),
            "a worker's short README is merged, with no copy: {short}"
        );

        let many = |machine: &str| {
            let mut sessions = vec![old.clone()];
            sessions.extend((0..5_000).map(|n| session_of(&format!("s{n}"), machine)));
            readme_of(&sessions)
        };
        let (long, ours) = (many("tern"), many("skiff"));
        assert!(long.len() > 1 << 18, "the long README is past the bound");
        takes(&long, 2);
        let first = theirs_beside("README.md", "tern");
        let beside = |name: &str| skiff.read(name).map(|readme| readme.len());
        assert_eq!(
            (skiff.read("README.md"), beside(&first)),
            (Some(short), Some(long.len())),
            "a worker's long README adds nothing to skiff's, and is kept beside it"
        );

        // And a short one against a long one of skiff's own.
        skiff.write("README.md", &ours);
        let room = readme_of(&[old.clone(), session_of("late", "tern")]);
        takes(&room, 3);
        let second = format!("{first}.2");
        assert_eq!(
            (beside("README.md"), beside(&second), beside(&first)),
            (Some(ours.len()), Some(room.len()), Some(long.len())),
            "nor is a short one merged into a long README of skiff's: it goes beside too"
        );
    }

    // A worker's copy naming both its own home and this machine's crosses
    // with only its own marked, so marked again here it doesn't hash as it
    // crossed and a new link asks for it; coming again, it is known beside
    // by its marks named as this machine names them, neither written
    // beside again nor told again (round 7 F134).
    #[test]
    fn a_workers_copy_naming_both_homes_is_told_once_across_links() {
        const PLANNED: &str = "plans/PLAN-20261204-BOTHHM.md";
        let skiff = Machine::new("skiff");
        let kestrel = Machine::new("kestrel");
        shared(&skiff, QUEST, "---\nparent: null\n---\n");
        skiff.write(PLANNED, "# Planned\n");
        skiff
            .places
            .give_to_write("kestrel", QUEST)
            .expect("the quest given to write");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let mut far = kestrel.exchange(&skiff);
        talk(&mut near, &mut far);
        let at = |machine: &Machine| format!("cwd: {}/src\n", machine.places.home.display());
        skiff.write(PLANNED, "# Planned on skiff\n");
        let written = format!("{}{}", at(&kestrel), at(&skiff));
        kestrel.write(PLANNED, &written);
        kestrel.exchange(&skiff).look().expect("kestrel looks");
        let ledger = kestrel.places.ledgers().read(QUEST).expect("its ledger");
        let (file, state) = ledger
            .files
            .iter()
            .find(|(key, _)| key.ends_with(PLANNED))
            .map(|(key, entry)| (key.clone(), entry.state()))
            .expect("kestrel said its copy");
        let mut told = Vec::new();
        for _ in 0..4 {
            talk(&mut near, &mut far);
            told.extend(near.findings());
        }
        let beside = skiff
            .places
            .quests
            .join(QUEST)
            .join(theirs_beside(PLANNED, "kestrel"));
        assert_eq!(
            fs::read_to_string(&beside).ok(),
            Some(format!("{}{}", at(&skiff), at(&skiff))),
            "the worker's copy is beside skiff's, naming skiff's home twice"
        );
        assert_eq!(told.len(), 1, "and told of once: {told:?}");
        let before = fs::metadata(&beside)
            .map(|meta| std::os::unix::fs::MetadataExt::ino(&meta))
            .ok();

        // Skiff's own written again since, so the copy coming is settled
        // apart once more.
        skiff.write(PLANNED, "# Planned on skiff again\n");
        let mut near = skiff.exchange(&kestrel).for_worker();
        let wants = near
            .hear(Say::Holds {
                quest: QUEST.to_owned(),
                files: BTreeMap::from([(file.clone(), state.clone())]),
            })
            .expect("skiff hears it said on a new link");
        assert!(
            wants
                .iter()
                .any(|say| matches!(say, Say::Want { file: asked, .. } if *asked == file)),
            "a new link asks for it: {wants:?}"
        );
        let crossed = super::super::disk::portable(written.as_bytes(), &kestrel.places.home);
        near.hear(Say::File {
            quest: QUEST.to_owned(),
            file,
            state,
            body: Some(STANDARD.encode(&crossed)),
            mode: None,
        })
        .expect("skiff hears the copy");
        let told = near.findings();
        assert!(told.is_empty(), "not told again once it comes: {told:?}");
        let after = fs::metadata(&beside)
            .map(|meta| std::os::unix::fs::MetadataExt::ino(&meta))
            .ok();
        assert_eq!(after, before, "nor written beside again");
    }

    /// Shows the copy of `planned` `kestrel` said in `said`, put beside
    /// `skiff`'s as `beside` over `near`, isn't asked again while it is beside nor told again on a new
    /// link, and is asked again once it is taken away; and that, put back,
    /// the copy coming on another link isn't written beside nor told again.
    fn a_copy_beside_is_asked_again_only_once_taken_away(
        (skiff, kestrel): (&Machine, &Machine),
        near: &mut Exchange,
        (planned, beside): (&str, &str),
        said: &BTreeMap<String, State>,
    ) {
        assert_eq!(said.len(), 1, "kestrel said its copy: {said:?}");
        let holds = || Say::Holds {
            quest: QUEST.to_owned(),
            files: said.clone(),
        };
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if said.contains_key(file)))
        };
        let wants = near.hear(holds()).expect("skiff hears it said again");
        assert!(!asked(&wants), "not asked while beside: {wants:?}");

        let (mut near, mut far) = (
            skiff.exchange(kestrel).for_worker(),
            kestrel.exchange(skiff),
        );
        let mut told = Vec::new();
        for _ in 0..2 {
            talk(&mut near, &mut far);
            told.extend(near.findings());
        }
        assert!(told.is_empty(), "linked anew, not told again: {told:?}");

        let beside_at = skiff.places.quests.join(QUEST).join(beside);
        let beside = fs::read(&beside_at).expect("beside");
        fs::remove_file(&beside_at).expect("the copy beside taken away");
        let wants = near.hear(holds()).expect("skiff hears it said again");
        assert!(asked(&wants), "asked again once taken away: {wants:?}");

        // Put back, skiff's own written again since kestrel took it, and
        // the same copy asked for and coming again on a link that never put
        // it beside, it is known by what the one beside holds: neither
        // written beside again nor told again.
        fs::write(&beside_at, &beside).expect("the copy beside put back");
        skiff.write(planned, "# Planned on skiff a fourth time\n");
        // Its inode as well as its time, since a copy written beside is
        // staged and renamed over it, which a coarse clock may not show.
        let written = |at: &Path| {
            fs::metadata(at)
                .and_then(|meta| Ok((std::os::unix::fs::MetadataExt::ino(&meta), meta.modified()?)))
                .ok()
        };
        let before = written(&beside_at);
        let mut near = skiff.exchange(kestrel).for_worker();
        let wants = near.hear(holds()).expect("skiff hears it said anew");
        assert!(asked(&wants), "a new link asks for it: {wants:?}");
        let (file, state) = said.iter().next().expect("said");
        near.hear(Say::File {
            quest: QUEST.to_owned(),
            file: file.clone(),
            state: state.clone(),
            body: Some(STANDARD.encode(&beside)),
            mode: None,
        })
        .expect("skiff hears the copy");
        let told = near.findings();
        assert!(told.is_empty(), "nor told again once it comes: {told:?}");
        assert_eq!(written(&beside_at), before, "nor written beside again");
    }

    /// heron, asking skiff for its sums on a quest link, and the sums' key.
    fn sums_asked(skiff: &Machine, heron: &Machine) -> (Exchange, Exchange, String) {
        skiff.write("attachments/SHA256SUMS", "aaaa\n");
        share(skiff, QUEST);
        heron.write("README.md", "---\nparent: null\n---\n");
        let (mut near, mut far) = (skiff.exchange(heron), heron.exchange(skiff));
        near.watch.hear_anything();
        let (mut wants, mut held) = (Vec::new(), None);
        for say in near.look().expect("skiff looks") {
            if let Say::Holds { files, .. } = &say {
                held = files
                    .keys()
                    .find(|key| key.ends_with("SHA256SUMS"))
                    .cloned();
            }
            wants.extend(far.hear(say).expect("heron hears"));
        }
        let key = held.expect("skiff says it holds the sums");
        assert!(
            wants
                .iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key)),
            "heron asks for the sums: {wants:?}"
        );
        (near, far, key)
    }

    // #771 round 8 F144: an outbox piece under what isn't a hash let its
    // ask go but kept nothing failed, so the worker's copy was asked again
    // at each of its words, as a whole one off its hash isn't.
    #[test]
    fn an_outbox_piece_under_what_isnt_a_hash_is_asked_no_more() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let key = format!("scratch/{HANDOVER}/outbox/page.html");
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key))
        };
        let (first, _) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert!(asked(&first), "skiff asks for the page: {first:?}");
        let piece = vec![1; usize::try_from(PIECE).expect("a size")];
        let _ = near
            .hear(Say::Piece {
                quest: QUEST.to_owned(),
                file: key.clone(),
                state: State {
                    hash: Some("NOT-A-HASH".to_owned()),
                    version: Version::default(),
                },
                at: 0,
                len: 3 * PIECE,
                body: STANDARD.encode(&piece),
                mode: None,
            })
            .expect("heard");
        let (again, _) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert!(
            !asked(&again),
            "the copy it was asked under isn't asked again: {again:?}"
        );
        let (another, _) = heard_holding(&mut near, &["page.html"], b"another page\n");
        assert!(asked(&another), "another copy is asked: {another:?}");
    }

    // #771 round 8 F145: a file sent bodiless under what isn't a hash, once
    // asked for, was still waited on, though one with a body is passed over.
    #[test]
    fn a_bodiless_file_under_what_isnt_a_hash_is_not_waited_on() {
        let (skiff, heron) = (Machine::new("skiff"), Machine::new("heron"));
        let (_near, mut far, key) = sums_asked(&skiff, &heron);
        // Nothing else asked, what can't be taken is said as the fault.
        let said = far.hear(Say::File {
            quest: QUEST.to_owned(),
            file: key.clone(),
            state: State {
                hash: Some("NOT-A-HASH".to_owned()),
                version: Version::default(),
            },
            body: None,
            mode: None,
        });
        assert!(
            !far.waited_on().contains(&(QUEST, key.as_str())),
            "it isn't waited on: {said:?}"
        );
    }

    // #771 round 8 F146: a quest stopped kept its files' doubts, so shared
    // again on the link, a file doubted before wasn't asked under its hash
    // and its sessions weren't told of a fresh miss.
    #[test]
    fn a_quest_stopped_keeps_no_doubt_of_its_files() {
        let (skiff, heron) = (Machine::new("skiff"), Machine::new("heron"));
        let (_near, mut far, key) = sums_asked(&skiff, &heron);
        for _ in 0..2 {
            // Its miss is said as the fault, nothing else being asked.
            let _ = far.hear(Say::File {
                quest: QUEST.to_owned(),
                file: key.clone(),
                state: holding(b"the sums\n"),
                body: Some(STANDARD.encode(b"other sums\n")),
                mode: None,
            });
        }
        assert!(far.is_untrue(&(QUEST.to_owned(), key.clone()), &holding(b"the sums\n")));
        let file = (QUEST.to_owned(), key.clone());
        assert!(far.told_untrue.contains(&file), "its miss was told");
        let beside = (holding(b"the sums\n").hash, String::new());
        far.beside_as.insert(file, beside);
        let ledgers = heron.places.ledgers();
        far.stop(&ledgers, QUEST, "stopped").expect("stopped");
        let of_it = |(quest, _): &(String, String)| quest == QUEST;
        assert!(!far.untrue.keys().any(of_it), "its doubts go");
        assert!(!far.told_untrue.iter().any(of_it), "and what was told");
        assert!(!far.beside_as.keys().any(of_it), "and what was put beside");
    }

    /// Whether skiff, asking tern, its worker, for an outbox page, asks for
    /// the copy it was asked under again once tern sends `sent` of it.
    /// Either way, the ask is let go and that copy alone kept failed, so
    /// another copy is still asked for.
    fn outbox_asked_again_after(sent: impl FnOnce(String) -> Say) -> bool {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let key = format!("scratch/{HANDOVER}/outbox/page.html");
        let asked = |says: &[Say]| {
            says.iter()
                .any(|say| matches!(say, Say::Want { file, .. } if *file == key))
        };
        let (first, _) = heard_holding(&mut near, &["page.html"], b"a page\n");
        assert!(asked(&first), "skiff asks for the page: {first:?}");
        let _ = near.hear(sent(key.clone())).expect("heard");
        let file = (QUEST.to_owned(), key.clone());
        assert!(!near.gate_wanted.contains_key(&file), "its ask is let go");
        assert_eq!(
            near.outbox_failed.get(&file),
            holding(b"a page\n").hash.as_ref(),
            "the copy it was asked under is kept failed"
        );
        let (again, _) = heard_holding(&mut near, &["page.html"], b"a page\n");
        let (another, _) = heard_holding(&mut near, &["page.html"], b"another page\n");
        assert!(asked(&another), "another copy is asked: {another:?}");
        asked(&again)
    }

    // #776 round F11/F23: an outbox file given up mid-crossing, its next
    // piece off, kept what was staged of it for the rest of the link, as
    // nothing asks for it from its start again.
    #[test]
    fn an_outbox_crossing_given_up_keeps_nothing_staged() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        let key = format!("scratch/{HANDOVER}/outbox/page.html");
        let page = vec![7; usize::try_from(3 * PIECE).expect("a size")];
        let _ = heard_holding(&mut near, &["page.html"], &page);
        let state = holding(&page);
        let hash = state.hash.clone().expect("a hash");
        let piece = |at: u64, body: String| Say::Piece {
            quest: QUEST.to_owned(),
            file: key.clone(),
            state: state.clone(),
            at,
            len: 3 * PIECE,
            body,
            mode: None,
        };
        let first = STANDARD.encode(&page[..usize::try_from(PIECE).expect("a size")]);
        let _ = near.hear(piece(0, first)).expect("heard");
        assert!(
            near.pieces.crossing(QUEST, &key, &hash),
            "its first piece is staged"
        );
        let _ = near
            .hear(piece(PIECE, "%%% not base64 %%%".to_owned()))
            .expect("heard");
        assert!(
            !near.pieces.crossing(QUEST, &key, &hash),
            "what was staged goes"
        );
    }

    // #776 round F9/F14/F18/F21/F22: an outbox push unasked, under what
    // isn't a hash, is said as unasked, once a link, as any unasked push
    // is, not as off its hash once for each file.
    #[test]
    fn an_unasked_outbox_push_under_what_isnt_a_hash_is_said_as_unasked() {
        let (skiff, tern) = given_to_tern();
        outbox_from(&skiff, "tern\n");
        let mut near = skiff.exchange(&tern).for_worker();
        for name in ["one.html", "two.html"] {
            for body in [None, Some("%%% not base64 %%%".to_owned())] {
                let _ = near.hear(Say::File {
                    quest: QUEST.to_owned(),
                    file: format!("scratch/{HANDOVER}/outbox/{name}"),
                    state: State {
                        hash: Some("NOT-A-HASH".to_owned()),
                        version: Version::default(),
                    },
                    body,
                    mode: None,
                });
            }
        }
        let unasked = Refused::Unasked.to_string();
        assert_eq!(
            near.outbox_said.iter().collect::<Vec<_>>(),
            [&(String::new(), String::new(), unasked)],
            "said once, as unasked"
        );
        assert!(near.outbox_failed.is_empty(), "and nothing kept failed");
    }

    // #776 round F1/F4: an outbox file whose body won't decode, whole or
    // in a piece, keeps the copy it was asked under failed.
    #[test]
    fn an_outbox_body_that_wont_decode_is_asked_no_more() {
        let whole = outbox_asked_again_after(|file| Say::File {
            quest: QUEST.to_owned(),
            file,
            state: holding(b"a page\n"),
            body: Some("%%% not base64 %%%".to_owned()),
            mode: None,
        });
        assert!(!whole, "a whole one isn't asked again");
        let piece = outbox_asked_again_after(|file| Say::Piece {
            quest: QUEST.to_owned(),
            file,
            state: holding(b"a page\n"),
            at: 0,
            len: 3 * PIECE,
            body: "%%% not base64 %%%".to_owned(),
            mode: None,
        });
        assert!(!piece, "nor is one in pieces");
    }

    // #776 round F2: an outbox file sent bodiless under what isn't a hash
    // let its ask go, keeping nothing failed, so it was asked again at the
    // worker's next words.
    #[test]
    fn a_bodiless_outbox_file_under_what_isnt_a_hash_is_asked_no_more() {
        let again = outbox_asked_again_after(|file| Say::File {
            quest: QUEST.to_owned(),
            file,
            state: State {
                hash: Some("NOT-A-HASH".to_owned()),
                version: Version::default(),
            },
            body: None,
            mode: None,
        });
        assert!(!again, "it isn't asked again");
    }

    // KP0L6A's ruling 3a85153c: a worker given a quest only to read is
    // sent no attachment past 256 KiB, and a seat that needs the large
    // ones could be sent them only by being given the quest to write,
    // which gives it far more. A mark of `attachments` in `given` gives
    // a reader the quest's attachments whole: what stayed home of them
    // is said at the next look that stands, each is sent when asked,
    // and the scratch, its handover with it, stays home all the same.
    // A share that says nothing of them takes none back, as with
    // writing.
    #[test]
    fn a_reader_given_the_attachments_is_sent_the_large_ones_and_no_handover() {
        const GALLERY: &str = "record/attachments/gallery.png";
        let (skiff, mut near) = read_by_tern(&[("note.md", 6)]);
        let at = skiff.places.record(QUEST).join("attachments");
        fs::create_dir_all(&at).expect("made");
        let sized = |length: u64| {
            let file = fs::File::create(at.join("gallery.png")).expect("made");
            file.set_len(length).expect("sized");
        };
        sized(READER_LARGEST + 1);
        let mark = skiff.places.given_to("tern").join(QUEST);
        let (gallery, note) = (BTreeSet::from([GALLERY.to_owned()]), handed("note.md"));

        let before = crate::lines::said().len();
        let said = holds_said(&mut near);
        assert!(
            !said.contains(GALLERY) && !said.contains(&note),
            "given the quest only to read, it is said neither: {said:?}"
        );
        fs::write(&mark, "attachments\n").expect("marked");
        assert_eq!(
            holds_said(&mut near),
            gallery,
            "given its attachments, it is said the large one that stayed home"
        );
        assert!(
            !sent(&mut near, GALLERY).is_empty() && sent(&mut near, &note).is_empty(),
            "and sent it when asked, and nothing of the handover"
        );
        let said = holds_said(&mut near);
        assert!(said.is_empty(), "and said it at no look after: {said:?}");
        sized(READER_LARGEST + 2);
        assert_eq!(
            holds_said(&mut near),
            gallery,
            "one that changes is said as any file is"
        );

        skiff
            .places
            .offer_to("tern", QUEST, &[])
            .expect("shared again");
        assert_eq!(
            fs::read(&mark).expect("a mark"),
            b"attachments\n",
            "a share that says nothing of them takes none back"
        );
        skiff
            .places
            .give("tern", QUEST)
            .expect("given only to read");
        sized(READER_LARGEST + 3);
        let said = holds_said(&mut near);
        assert!(
            said.is_empty() && sent(&mut near, GALLERY).is_empty(),
            "taken back, it is neither said as it changes nor sent: {said:?}"
        );
        let told = stay_home_said(before);
        assert_eq!(told.len(), 1, "the log says once what stays home: {told:?}");
    }

    /// Writes [`QUEST`]'s attachment `gallery.png` on `skiff`, `past`
    /// bytes over the most a reader is sent, and marks tern as given
    /// the quest's attachments whole where `marked`, as nothing but a
    /// hand does yet. Answers the attachment's key.
    fn gallery(skiff: &Machine, past: u64, marked: bool) -> String {
        let at = skiff.places.record(QUEST).join("attachments");
        fs::create_dir_all(&at).expect("made");
        let file = fs::File::create(at.join("gallery.png")).expect("made");
        file.set_len(READER_LARGEST + past).expect("sized");
        if marked {
            let mark = skiff.places.given_to("tern").join(QUEST);
            fs::write(mark, "attachments\n").expect("marked");
        }
        "record/attachments/gallery.png".to_owned()
    }

    // Council 000099: nothing held that a quest whose attachments were
    // all that stayed home keeps nothing of them once they are given,
    // so the log, which says once what stays home, says it again when
    // they are taken back and one stays home anew.
    #[test]
    fn attachments_that_were_all_that_stayed_home_are_kept_no_longer_once_given() {
        let (skiff, mut near) = read_by_tern(&[]);
        let before = crate::lines::said().len();
        let large = gallery(&skiff, 1, false);
        let said = holds_said(&mut near);
        assert!(!said.contains(&large), "only read, it stays home: {said:?}");
        gallery(&skiff, 1, true);
        let said = holds_said(&mut near);
        assert!(said.contains(&large), "given, it is said: {said:?}");
        assert!(near.home.is_empty(), "and nothing is kept as home");

        skiff.places.give("tern", QUEST).expect("taken back");
        gallery(&skiff, 2, false);
        let said = holds_said(&mut near);
        assert!(!said.contains(&large), "taken back, it stays: {said:?}");
        let told = stay_home_said(before);
        assert_eq!(told.len(), 2, "so the log says it stays again: {told:?}");
    }

    // Council 000099: nothing held that attachments given are let go
    // only once the look that says them stands. A look that failed on
    // a later quest would have lost them to the reader until each next
    // changed, with a wait for it counting them as lacking meanwhile.
    #[test]
    fn attachments_given_are_said_by_a_look_that_stands() {
        const LATER: &str = "QEST-20261013-ZZZZZZ";
        let (skiff, mut near) = read_by_tern(&[("note.md", 6)]);
        let large = gallery(&skiff, 1, false);
        shared(&skiff, LATER, "# Later\n");
        skiff.places.give("tern", LATER).expect("given to read");
        holds_said(&mut near);
        gallery(&skiff, 1, true);
        let ledger = skiff.places.state.join("shared");
        let ledger = ledger.join(format!("{LATER}.json"));
        let kept = fs::read(&ledger).expect("kept");
        fs::write(&ledger, "no ledger\n").expect("spoiled");
        near.watch.hear_anything();
        let failed = near.look();
        fs::write(&ledger, kept).expect("mended");
        assert!(failed.is_err(), "the look fails past the quest given");

        let said = holds_said(&mut near);
        assert!(said.contains(&large), "the next says it: {said:?}");
        let said = holds_said(&mut near);
        assert!(said.is_empty(), "and none after it does: {said:?}");
    }

    // Council 000100: the line that names which kinds stay home was
    // said once and stood when the attachments were taken back, so
    // the log's last word of a large attachment that stayed home again
    // was that the attachments are given whole, and the other way
    // about for a handover's file once they were given.
    #[test]
    fn the_log_says_again_what_stays_home_once_the_attachments_change_hands() {
        let (skiff, mut near) = read_by_tern(&[("note.md", 6)]);
        let large = gallery(&skiff, 1, true);
        let before = crate::lines::said().len();
        holds_said(&mut near);
        skiff.places.give("tern", QUEST).expect("taken back");
        gallery(&skiff, 2, false);
        let said = holds_said(&mut near);
        assert!(!said.contains(&large), "taken back, it stays: {said:?}");
        let told = stay_home_said(before);
        assert!(
            matches!(told.as_slice(), [given, taken]
                if given.contains("its attachments being given it whole")
                    && taken.starts_with("1 of the files")
                    && taken.contains("each attachment of over")),
            "the log says the attachment stays home again: {told:?}"
        );

        gallery(&skiff, 3, true);
        let folder = skiff.places.scratch.join(QUEST).join(HANDOVER);
        fs::write(folder.join("skiff").join("note.md"), "a longer note\n").expect("written");
        let said = holds_said(&mut near);
        assert!(said.contains(&large), "given again, it is said: {said:?}");
        let told = stay_home_said(before);
        assert!(
            matches!(told.as_slice(), [_, _, given]
                if given.starts_with("1 of the files")
                    && given.contains("its scratch, its attachments being given it whole")),
            "and that only the scratch does once they are given: {told:?}"
        );
    }

    // Council 000100: nothing held attachments given and taken back
    // before a look stood to stay home, kept, so that given again they
    // are said: the twin of a writing taken back before a look stood.
    #[test]
    fn attachments_taken_back_before_a_look_stood_stay_home_until_given_again() {
        const LATER: &str = "QEST-20261013-ZZZZZZ";
        let (skiff, mut near) = read_by_tern(&[]);
        let large = gallery(&skiff, 1, false);
        shared(&skiff, LATER, "# Later\n");
        skiff.places.give("tern", LATER).expect("given to read");
        holds_said(&mut near);
        gallery(&skiff, 1, true);
        let ledger = skiff.places.state.join("shared");
        let ledger = ledger.join(format!("{LATER}.json"));
        let kept = fs::read(&ledger).expect("kept");
        fs::write(&ledger, "no ledger\n").expect("spoiled");
        near.watch.hear_anything();
        let failed = near.look();
        fs::write(&ledger, kept).expect("mended");
        assert!(failed.is_err(), "the look fails past the quest given");

        skiff.places.give("tern", QUEST).expect("taken back");
        let said = holds_said(&mut near);
        assert!(!said.contains(&large), "taken back, it stays: {said:?}");
        gallery(&skiff, 1, true);
        let said = holds_said(&mut near);
        assert!(said.contains(&large), "given again, it is said: {said:?}");
    }

    // Council 000100: nothing held that only the one line is the mark,
    // and a hand, the only writer yet, may well leave the line unended
    // or write more beside it.
    #[test]
    fn only_the_one_line_marks_a_reader_as_given_its_attachments() {
        let (skiff, mut near) = read_by_tern(&[]);
        let mark = skiff.places.given_to("tern").join(QUEST);
        let marks = ["attachments", "attachments\nwrite\n", "Attachments\n"];
        for (past, words) in (1..).zip(marks) {
            fs::write(&mark, words).expect("marked");
            let large = gallery(&skiff, past, false);
            let said = holds_said(&mut near);
            assert!(
                !said.contains(&large),
                "marked {words:?}, it is a reader sent none: {said:?}"
            );
        }
        let large = gallery(&skiff, 1, true);
        let said = holds_said(&mut near);
        assert!(said.contains(&large), "the one line gives it: {said:?}");
    }

    // Council 000099: the log's line of what stays home said of a
    // reader given its attachments whole that each large attachment
    // stays home, when none does, and whoever wonders why a seat lacks
    // a file reads that line first.
    #[test]
    fn the_log_names_no_attachment_as_home_from_a_reader_given_them_whole() {
        let (skiff, mut near) = read_by_tern(&[("note.md", 6)]);
        let large = gallery(&skiff, 1, true);
        let before = crate::lines::said().len();
        let said = holds_said(&mut near);
        assert!(said.contains(&large), "it is said the large one: {said:?}");
        let told = stay_home_said(before);
        assert!(
            matches!(told.as_slice(), [line] if line.starts_with("1 of the files")
                && line.contains("its scratch, its attachments being given it whole")
                && !line.contains("each attachment of over")),
            "the log counts and names its scratch alone: {told:?}"
        );
    }

    /// A second quest skiff shares, which no carry names.
    const UNCARRIED: &str = "QEST-20261014-KEEPME";

    /// The key of the file skiff's session left in its own folder of a
    /// quest's handover.
    const LEFT: &str = "scratch/handover/skiff/session.jsonl";

    /// Writes `bytes` at `path` under `machine`'s scratch of quest `id`.
    fn left_in_scratch(machine: &Machine, id: &str, path: &str, bytes: &[u8]) {
        let file = machine.places.scratch.join(id).join(path);
        fs::create_dir_all(file.parent().expect("a folder")).expect("made");
        fs::write(file, bytes).expect("written");
    }

    /// What `machine` holds at `path` under its scratch of quest `id`.
    fn in_scratch(machine: &Machine, id: &str, path: &str) -> Option<Vec<u8>> {
        fs::read(machine.places.scratch.join(id).join(path)).ok()
    }

    /// Skiff and tern, two workers neither of which made the other.
    /// Skiff shares [`QUEST`] and [`UNCARRIED`], each with a README,
    /// notes in a named scratch folder, and a handover holding skiff's
    /// own folder and kestrel's, as the home that carried the quest to
    /// skiff left it. Skiff gave [`QUEST`] to tern, as a carry's share
    /// does; tern holds nothing.
    fn skiff_handing_over() -> (Machine, Machine) {
        let skiff = Machine::new("skiff");
        for id in [QUEST, UNCARRIED] {
            shared(&skiff, id, "# Carried\n");
            left_in_scratch(&skiff, id, "notes/plan.md", b"notes\n");
            left_in_scratch(&skiff, id, "handover/skiff/session.jsonl", b"its talk\n");
            left_in_scratch(&skiff, id, "handover/kestrel/session.jsonl", b"older\n");
            for folder in ["notes", HANDOVER] {
                skiff.places.name_scratch(id, folder).expect("named");
            }
        }
        skiff.places.give("tern", QUEST).expect("given");
        (skiff, Machine::new("tern"))
    }

    /// Each end's part in a link between two workers neither of which
    /// made the other, as the link sets them once both said so.
    fn beside(one: &Machine, two: &Machine) -> (Exchange, Exchange) {
        (
            one.exchange(two).for_sibling(),
            two.exchange(one).for_sibling(),
        )
    }

    /// Passes what each end says to the other as [`talk`] does, and
    /// answers all each said.
    fn talk_heard(one: &mut Exchange, two: &mut Exchange) -> (Vec<Say>, Vec<Say>) {
        one.watch.hear_anything();
        two.watch.hear_anything();
        let mut to_two = one.look().expect("one looks");
        let mut to_one = two.look().expect("two looks");
        let (mut by_one, mut by_two) = (Vec::new(), Vec::new());
        for _ in 0..20 {
            if to_one.is_empty() && to_two.is_empty() {
                return (by_one, by_two);
            }
            by_one.extend(to_two.iter().cloned());
            by_two.extend(to_one.iter().cloned());
            let mut next_two = Vec::new();
            for say in to_two.drain(..) {
                next_two.extend(two.hear(say).expect("two hears"));
            }
            let mut next_one = Vec::new();
            for say in to_one.drain(..) {
                next_one.extend(one.hear(say).expect("one hears"));
            }
            to_one = next_two;
            to_two = next_one;
        }
        panic!("the two ends never stopped talking");
    }

    /// Each quest and file `says` name a file of, however they do.
    fn files_named(says: &[Say]) -> BTreeSet<(String, String)> {
        let mut named = BTreeSet::new();
        for say in says {
            match say {
                Say::Holds { quest, files } => {
                    named.extend(files.keys().map(|file| (quest.clone(), file.clone())));
                }
                Say::Want { quest, file, .. }
                | Say::Piece { quest, file, .. }
                | Say::File { quest, file, .. }
                | Say::Name { quest, file } => {
                    named.insert((quest.clone(), file.clone()));
                }
                Say::Shares { .. } => {}
            }
        }
        named
    }

    /// The shares among `says`, in the order said.
    fn shares_among(says: &[Say]) -> Vec<&Say> {
        let shares = |say: &&Say| matches!(say, Say::Shares { .. });
        says.iter().filter(shares).collect()
    }

    /// A quest's shares as one worker says them to another beside it:
    /// the quest alone, its handover the one scratch folder.
    fn handover_alone(id: &str) -> Say {
        Say::Shares {
            quests: vec![id.to_owned()],
            scratch: BTreeMap::from([(id.to_owned(), BTreeSet::from([HANDOVER.to_owned()]))]),
            clones: BTreeMap::new(),
            ended: BTreeSet::new(),
            above: BTreeSet::new(),
        }
    }

    /// The lines the log was told since `before` that say `tern`'s end
    /// refused something a worker beside it said or asked.
    fn refused_beside(before: usize) -> Vec<String> {
        crate::lines::said()[before..]
            .iter()
            .filter(|line| line.contains("a worker as this machine is"))
            .cloned()
            .collect()
    }

    // Two rooms shared no quest with each other, so a carry from one
    // room to another sent its handover home and out again, and stood
    // still while home's link was down. Between two workers a carry's
    // handover crosses now, and nothing else of that quest or of any
    // other is said either way.
    #[test]
    fn a_carrys_handover_crosses_between_two_workers_and_nothing_else_does() {
        let (skiff, tern) = skiff_handing_over();
        tern.places
            .take_for_a_carry("skiff", QUEST)
            .expect("marked");
        // Of a length with nothing written, as nothing reads what it holds.
        let stray = skiff
            .places
            .scratch
            .join(QUEST)
            .join("handover/skiff/big.tar");
        let sized = fs::File::create(stray).and_then(|file| file.set_len(WORKER_LARGEST + 1));
        sized.expect("a file no carry names, past what a worker is sent");
        let (mut near, mut far) = beside(&skiff, &tern);
        let (by_skiff, by_tern) = talk_heard(&mut near, &mut far);

        assert_eq!(
            in_scratch(&tern, QUEST, "handover/skiff/session.jsonl").as_deref(),
            Some(&b"its talk\n"[..]),
            "what skiff left in its own folder of the handover stands on tern"
        );
        let only = BTreeSet::from([(QUEST.to_owned(), LEFT.to_owned())]);
        assert_eq!(
            files_named(&by_skiff),
            only,
            "skiff names no other file of the quest, not one left there past the size a \
             worker is sent, and none of the quest it gave not"
        );
        assert_eq!(
            shares_among(&by_skiff),
            [&handover_alone(QUEST)],
            "it shares the quest given alone, its handover the one folder, no clone, \
             not as ended nor as a quest above"
        );
        assert_eq!(
            files_named(&by_tern),
            only,
            "tern asks for that file and says it holds it, and names no other"
        );
        assert!(
            shares_among(&by_tern).is_empty(),
            "and shares nothing back: {by_tern:?}"
        );
        assert_eq!(readme(&tern, QUEST), None, "none of its record crosses");
        assert_eq!(
            in_scratch(&tern, QUEST, "notes/plan.md"),
            None,
            "nor its other scratch"
        );
        assert_eq!(
            in_scratch(&tern, QUEST, "handover/kestrel/session.jsonl"),
            None,
            "nor another machine's folder of the handover"
        );
        assert!(
            !tern.places.quests.join(UNCARRIED).exists()
                && !tern.places.scratch.join(UNCARRIED).exists(),
            "nor anything of the quest skiff never gave it"
        );
        let ledger = skiff.places.ledgers().hold(QUEST).expect("held").ledger;
        assert!(
            ledger
                .read
                .get("tern")
                .is_some_and(|read| read.contains_key(LEFT)),
            "what tern says it holds is kept apart at skiff, so a carry's wait for its \
             handover to reach tern ends: {:?}",
            ledger.read
        );
        assert!(
            !ledger.theirs.contains_key("tern"),
            "and tern is no machine a deletion waits on: {:?}",
            ledger.theirs
        );
    }

    // The mark is the taking end's alone to hold, made on the word of
    // the end that made it: a worker that says it gave a quest is
    // believed by no worker beside it. The log says so once a link.
    #[test]
    fn a_worker_takes_nothing_of_a_worker_beside_it_without_the_mark_and_says_so_once() {
        let (skiff, tern) = skiff_handing_over();
        let (mut near, mut far) = beside(&skiff, &tern);
        let before = crate::lines::said().len();
        let (_, by_tern) = talk_heard(&mut near, &mut far);
        left_in_scratch(
            &skiff,
            QUEST,
            "handover/skiff/session.jsonl",
            b"more talk\n",
        );
        let (_, again) = talk_heard(&mut near, &mut far);

        assert!(
            by_tern.is_empty() && again.is_empty(),
            "tern asks nothing of a quest it holds no mark for: {by_tern:?} {again:?}"
        );
        assert!(
            !tern.places.scratch.join(QUEST).exists() && !tern.places.quests.join(QUEST).exists(),
            "and nothing of it stands there"
        );
        assert!(
            !tern.places.ledgers().shares(QUEST),
            "nor is it shared there"
        );
        let refused = refused_beside(before);
        assert!(
            matches!(refused.as_slice(), [line] if line.starts_with("skiff, a worker as this \
                machine is, spoke of QEST-20261013-4UHC5Q") && line.contains("for no carry")),
            "the log says so once, however often skiff speaks of it: {refused:?}"
        );
    }

    // The end that made a room marks the quest as that room admits the
    // carry, which may come after the leaving room spoke of it, and
    // that room says nothing twice: the mark is found at the next look.
    // Taken back, the quest is heard of no longer.
    #[test]
    fn a_mark_made_after_a_worker_beside_spoke_is_found_at_the_next_look() {
        let (skiff, tern) = skiff_handing_over();
        let (mut near, mut far) = beside(&skiff, &tern);
        talk(&mut near, &mut far);
        assert_eq!(
            in_scratch(&tern, QUEST, "handover/skiff/session.jsonl"),
            None,
            "unmarked, nothing of the handover crosses"
        );

        tern.places
            .take_for_a_carry("skiff", QUEST)
            .expect("marked");
        carry(far.look().expect("tern looks"), &mut far, &mut near);
        assert_eq!(
            in_scratch(&tern, QUEST, "handover/skiff/session.jsonl").as_deref(),
            Some(&b"its talk\n"[..]),
            "marked since, tern asks at its next look for what skiff said it holds"
        );

        tern.places.take_back("skiff", QUEST).expect("taken back");
        assert!(
            !tern.places.takes_carry("skiff", QUEST).expect("looked for"),
            "taken back from skiff, the mark is gone"
        );
        left_in_scratch(
            &skiff,
            QUEST,
            "handover/skiff/session.jsonl",
            b"more talk\n",
        );
        talk(&mut near, &mut far);
        assert_eq!(
            in_scratch(&tern, QUEST, "handover/skiff/session.jsonl").as_deref(),
            Some(&b"its talk\n"[..]),
            "so what skiff leaves there after is taken no longer"
        );
    }

    /// What tern asks for on hearing `says` as skiff's.
    fn asked_on_hearing(far: &mut Exchange, says: Vec<Say>) -> BTreeSet<(String, String)> {
        let mut asked = Vec::new();
        for say in says {
            asked.extend(far.hear(say).expect("tern hears"));
        }
        files_named(&asked)
    }

    /// A file's state as an end holding `text` at its first version
    /// says it.
    fn held_as(text: &[u8]) -> State {
        State {
            hash: Some(content(text).hash),
            version: Version::default().changed_on("skiff"),
        }
    }

    // A room is a machine others may administer, so what its end says
    // is held to a carry's handover by the end that hears it too,
    // whatever a room beside it says: nothing outside that room's own
    // folder of a marked quest's handover is asked or written, no
    // deletion is taken, so a handover swept away where it was left
    // stays where it was taken, and no word that the quest ended.
    #[test]
    fn a_worker_hears_only_the_handover_of_a_marked_quest_from_a_worker_beside_it() {
        let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
        tern.places
            .take_for_a_carry("skiff", QUEST)
            .expect("marked");
        let (_, mut far) = beside(&skiff, &tern);
        let both = [QUEST, UNCARRIED].map(str::to_owned);
        let folders = BTreeSet::from(["notes".to_owned(), HANDOVER.to_owned()]);
        let shares = Say::Shares {
            quests: both.to_vec(),
            scratch: both
                .iter()
                .map(|id| (id.clone(), folders.clone()))
                .collect(),
            clones: BTreeMap::new(),
            ended: both.iter().cloned().collect(),
            above: both.iter().cloned().collect(),
        };
        let keys = [
            README,
            "scratch/notes/plan.md",
            "scratch/handover/kestrel/session.jsonl",
            "scratch/handover/tern/session.jsonl",
            LEFT,
        ];
        let held = |id: &str| Say::Holds {
            quest: id.to_owned(),
            files: keys
                .iter()
                .map(|key| ((*key).to_owned(), held_as(b"its talk\n")))
                .collect(),
        };
        let asked = asked_on_hearing(&mut far, vec![shares, held(QUEST), held(UNCARRIED)]);
        assert_eq!(
            asked,
            BTreeSet::from([(QUEST.to_owned(), LEFT.to_owned())]),
            "only skiff's own folder of the marked quest's handover is asked for"
        );
        assert!(
            !tern.places.ended(QUEST) && tern.places.ledgers().shares(QUEST),
            "and the quest is taken up, not as ended"
        );

        let sent = |key: &str| Say::File {
            quest: QUEST.to_owned(),
            file: key.to_owned(),
            state: held_as(b"its talk\n"),
            body: Some(STANDARD.encode(b"its talk\n")),
            mode: None,
        };
        asked_on_hearing(&mut far, keys.iter().map(|key| sent(key)).collect());
        assert_eq!(
            in_scratch(&tern, QUEST, "handover/skiff/session.jsonl").as_deref(),
            Some(&b"its talk\n"[..]),
            "the file asked for is written"
        );
        assert_eq!(readme(&tern, QUEST), None, "a README sent unasked isn't");
        assert!(
            in_scratch(&tern, QUEST, "notes/plan.md").is_none()
                && in_scratch(&tern, QUEST, "handover/kestrel/session.jsonl").is_none()
                && in_scratch(&tern, QUEST, "handover/tern/session.jsonl").is_none(),
            "nor any scratch outside skiff's own folder of the handover"
        );

        let gone = State {
            hash: None,
            version: held_as(b"").version.changed_on("skiff"),
        };
        let swept = Say::Holds {
            quest: QUEST.to_owned(),
            files: BTreeMap::from([(LEFT.to_owned(), gone.clone())]),
        };
        let unsent = Say::File {
            quest: QUEST.to_owned(),
            file: LEFT.to_owned(),
            state: gone,
            body: None,
            mode: None,
        };
        asked_on_hearing(&mut far, vec![swept, unsent]);
        assert_eq!(
            in_scratch(&tern, QUEST, "handover/skiff/session.jsonl").as_deref(),
            Some(&b"its talk\n"[..]),
            "a handover swept away on skiff stays on tern"
        );
    }

    // What a room is asked by a room beside it is held to the same: a
    // file under its own folder of the handover of a quest it gave
    // that room, and no other, whatever the asking room names. The
    // log says the first refused of a quest, once a link.
    #[test]
    fn a_worker_sends_a_worker_beside_it_only_its_handover_of_a_quest_given_to_it() {
        let (skiff, tern) = skiff_handing_over();
        let (mut near, _) = beside(&skiff, &tern);
        near.watch.hear_anything();
        near.look().expect("skiff looks");
        let before = crate::lines::said().len();
        let ask = |id: &str, key: &str| Say::Want {
            quest: id.to_owned(),
            file: key.to_owned(),
            at: None,
        };
        let mut sent = Vec::new();
        for (id, key) in [
            (QUEST, README),
            (QUEST, "scratch/notes/plan.md"),
            (QUEST, "scratch/handover/kestrel/session.jsonl"),
            (UNCARRIED, LEFT),
            (QUEST, LEFT),
        ] {
            sent.extend(near.hear(ask(id, key)).expect("skiff hears"));
        }
        let named = Say::Name {
            quest: QUEST.to_owned(),
            file: "scratch/notes/plan.md".to_owned(),
        };
        sent.extend(near.hear(named).expect("skiff hears"));
        near.watch.hear_anything();
        sent.extend(near.look().expect("skiff looks"));

        assert_eq!(
            files_named(&sent),
            BTreeSet::from([(QUEST.to_owned(), LEFT.to_owned())]),
            "only its own handover of the quest it gave tern is sent, asked by name or not"
        );
        let refused = refused_beside(before);
        let of = |id: &str| {
            let line = format!("tern, a worker as this machine is, asked for a file of {id} ");
            refused
                .iter()
                .filter(|said| said.starts_with(&line))
                .count()
        };
        assert_eq!(
            (of(QUEST), of(UNCARRIED), refused.len()),
            (1, 1, 2),
            "each quest's first refused ask is said, and no other: {refused:?}"
        );

        let left = skiff.places.scratch.join(QUEST).join("handover/skiff");
        fs::remove_file(left.join("session.jsonl")).expect("swept away");
        near.watch.hear_anything();
        let swept = near.look().expect("skiff looks");
        assert!(
            swept.is_empty(),
            "a handover swept away here is said to tern no more: {swept:?}"
        );
    }

    /// Skiff, whose own folder of [`QUEST`]'s handover holds a session
    /// file of `pieces` whole pieces, given to tern, which holds the
    /// mark for it.
    fn large_handed_over(pieces: u64) -> (Machine, Machine) {
        let skiff = Machine::new("skiff");
        shared(&skiff, QUEST, "# Carried\n");
        let large = patterned(pieces, 0);
        left_in_scratch(&skiff, QUEST, "handover/skiff/session.jsonl", &large);
        skiff.places.name_scratch(QUEST, HANDOVER).expect("named");
        skiff.places.give("tern", QUEST).expect("given");
        let tern = Machine::new("tern");
        tern.places
            .take_for_a_carry("skiff", QUEST)
            .expect("marked");
        (skiff, tern)
    }

    /// A link between two workers beside each other made anew: each
    /// end's part in it, and what tern asks on hearing skiff's first
    /// look.
    fn beside_anew(skiff: &Machine, tern: &Machine) -> (Exchange, Exchange, Vec<Say>) {
        let (mut near, mut far) = beside(skiff, tern);
        near.watch.hear_anything();
        far.look().expect("tern looks");
        let mut asks = Vec::new();
        for say in near.look().expect("skiff looks") {
            asks.extend(far.hear(say).expect("tern hears"));
        }
        (near, far, asks)
    }

    /// Where `asks` ask skiff's session file from.
    fn session_asked_from(asks: &[Say]) -> Vec<u64> {
        asks.iter()
            .filter_map(|say| match say {
                Say::Want {
                    file, at: Some(at), ..
                } if file == LEFT => Some(*at),
                _ => None,
            })
            .collect()
    }

    // A link between two rooms drops as any does, and a session's file
    // is the largest a carry leaves: half crossed, it is asked on from
    // where it stopped when the link is made again, as a file crossing
    // in pieces between any two machines is.
    #[test]
    fn a_handover_half_crossed_between_two_workers_is_asked_on_as_their_link_is_made_again() {
        let (skiff, tern) = large_handed_over(6);
        let (mut near, mut far, asks) = beside_anew(&skiff, &tern);
        let crossed = pieces_crossed((&mut near, &mut far), asks, 2);
        assert_eq!(crossed, [0, PIECE], "two pieces cross as the link falls");
        drop((near, far));

        let (mut near, mut far, asks) = beside_anew(&skiff, &tern);
        assert_eq!(
            session_asked_from(&asks),
            [2 * PIECE],
            "made again, the link asks it on from the third piece"
        );
        let crossed = pieces_crossed((&mut near, &mut far), asks, usize::MAX);
        assert_eq!(
            crossed,
            [2, 3, 4, 5].map(|piece| piece * PIECE),
            "only the rest of it crosses"
        );
        assert!(
            in_scratch(&tern, QUEST, "handover/skiff/session.jsonl")
                .is_some_and(|landed| landed == patterned(6, 0)),
            "and it lands whole"
        );
        assert_eq!(
            readme(&tern, QUEST),
            None,
            "with nothing else of the quest beside it"
        );
    }

    // The mark names a machine and a quest and nothing else, so no
    // name a link gives leads a mark out of its folder, and marking
    // again, as an ask answered twice does, is no error.
    #[test]
    fn a_carrys_mark_is_made_only_under_a_machines_and_a_quests_name() {
        let tern = Machine::new("tern");
        let marked = |from: &str, id: &str| tern.places.takes_carry(from, id).expect("looked for");
        assert!(!marked("skiff", QUEST), "unmarked, nothing is taken");
        for _ in 0..2 {
            tern.places
                .take_for_a_carry("skiff", QUEST)
                .expect("marked, and again");
        }
        assert!(
            marked("skiff", QUEST) && !marked("kestrel", QUEST) && !marked("skiff", UNCARRIED),
            "the mark is of that machine and that quest alone"
        );
        for (from, id) in [("../skiff", QUEST), ("skiff", "../state"), ("", QUEST)] {
            let refused = tern.places.take_for_a_carry(from, id);
            assert!(
                refused.is_err_and(|error| error.kind() == io::ErrorKind::InvalidInput)
                    && !marked(from, id),
                "{from:?} and {id:?} name no machine and quest, so no mark is made"
            );
        }
        let folder = tern.places.state.join("siblings/skiff").join(QUEST);
        fs::write(folder.join("given"), "").expect("another's mark beside it");
        tern.places.take_back("skiff", QUEST).expect("taken back");
        assert!(
            !marked("skiff", QUEST) && folder.join("given").exists(),
            "taken back, the carry's mark goes and another's beside it stands"
        );
    }
}
