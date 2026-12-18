//! The quests kept above a quest a worker is given to write or as a
//! session, whose README alone that worker is served: which they
//! are, where their line is kept, and when it is made anew.
//!
//! The person's sessions of a realm have the information each
//! other has, so a session on a worker reads what orchestrates its
//! quest as one on the machine that made the worker does. The
//! READMEs here are walked up their `parent`, whoever wrote each,
//! a worker among them, and the walk ends before a quest that
//! doesn't say it is this realm's, or that a person stopped
//! sharing here and nothing shares since. So a worker names what
//! is above a quest it writes, and is served the README of any
//! quest this machine holds that the walk doesn't end before, by
//! naming it there: a README alone, of which nothing it writes is
//! taken. A quest that names no realm may be the person's own, so
//! no worker is served it by naming it above. What a quest says is
//! asked again at each look, so one that says it no longer is
//! served no longer from that look on, and again as the worker
//! asks for its README, which is sent to no ask heard once the
//! quest says it no longer.
//!
//! A look asks it of each hypha above, and reading each README
//! for it at every look of every link to a worker was a twelfth of
//! what a node's whole looks cost. So that a README said it is the
//! realm's is kept by the stamp the system gives it, as the store
//! keeps a machine's row, with which folder its hypha's was, each
//! asked of the path itself and no link followed, as the reading
//! opens them. It is read again where either is another, where the
//! realm asked of is, and where it was read too soon after its last
//! change to be sure of. One that didn't say so is read at each
//! look, since a README that couldn't be read says the same.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use super::{Exchange, Places, README, is_quest, may_be_machine};
use crate::node::document::says_it_is_of;
use crate::place::recorded_realm;
use crate::store::folders::rows::{Stamp, now};

pub(super) mod words;

/// The name, beside what else stands between this machine and a
/// worker of a quest ([`Places::carry_from`]), of what keeps the
/// quests above that quest as this machine's READMEs named them
/// when it last kept them for that worker ([`Places::keep_above`]),
/// nearest first, one id a line.
pub(super) const ABOVE: &str = "above";

/// How many quests above one are kept so at most, the nearest: a
/// worker is served the README of no more.
const ABOVE_KEPT: usize = 16;

#[cfg(test)]
thread_local! {
    /// How many times this thread's looks have read a hypha's
    /// README to ask whose it says it is, so a test can tell a look
    /// that read one from one that didn't.
    pub(super) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Which folder stands at a path, itself and no link followed: its
/// device, its inode, and its kind with who may read it. Its times
/// say nothing here, since they move as anything is laid in it.
type Which = (i128, u64, u64);

/// What is kept of a hypha's README that said it is a realm's as
/// a look last read it.
struct Said {
    /// Which folder the hypha's was then.
    folder: Which,
    /// The README's stamp then.
    readme: Stamp,
    /// The realm it said it is of.
    realm: String,
}

/// Each README that last said so, by where it is.
static SAID: LazyLock<Mutex<HashMap<PathBuf, Said>>> = LazyLock::new(Mutex::default);

/// What is kept of each README, held only while it is looked up
/// or written, never while a README is read: the looks of several
/// links ask beside each other.
fn said() -> MutexGuard<'static, HashMap<PathBuf, Said>> {
    SAID.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Places {
    /// Whether hypha `quest` says now that it is `realm`'s
    /// ([`says_it_is_of`]), as a look asks it of each hypha kept
    /// above one a worker writes: answered without reading where
    /// its README said so when a look last read it, and it and its
    /// hypha's folder are the ones they were then. One read within
    /// the time another write may bear its stamp is not kept, nor
    /// is one that didn't say so.
    fn says_ours(&self, quest: &str, realm: &str) -> bool {
        let folder = self.quests.join(quest);
        let readme = folder.join("README.md");
        // Asked before the stamps are taken, so a README written
        // after them reads as no longer settled than it is.
        let now = now();
        let stamps = || {
            let folder = rustix::fs::lstat(&folder).ok()?;
            let file = rustix::fs::lstat(&readme).ok()?;
            let which: Which = (
                i128::from(folder.st_dev),
                folder.st_ino,
                u64::from(folder.st_mode),
            );
            Some((which, Stamp::of(&file)))
        };
        let stamps = stamps();
        if let Some((folder, file)) = &stamps {
            let stands =
                |kept: &Said| kept.folder == *folder && kept.readme == *file && kept.realm == realm;
            if said().get(&readme).is_some_and(stands) {
                return true;
            }
        }
        #[cfg(test)]
        READ.set(READ.get() + 1);
        let says = says_it_is_of(&self.quests, quest, realm);
        match stamps {
            Some((folder, file)) if says && !file.fresh(now) => {
                let realm = realm.to_owned();
                let kept = Said {
                    folder,
                    readme: file,
                    realm,
                };
                said().insert(readme, kept);
            }
            _ => {
                said().remove(&readme);
            }
        }
        says
    }

    /// Keeps which quests stand above quest `id` as worker `worker`
    /// is newly given it to write or as a session, for one that holds
    /// this machine's gifts: the README alone of each is served that
    /// worker while the gift stands ([`Self::above_given`]). They
    /// are those this machine's READMEs name now
    /// ([`Self::above_in_realm`]), and are kept again as the worker
    /// writes the quest's README ([`Self::keep_above_anew`]). With
    /// none, nothing kept before is left.
    pub(super) fn keep_above(&self, worker: &str, id: &str) -> io::Result<()> {
        // The gift itself refuses such a name, so no folder is named by it.
        if !(may_be_machine(worker) && is_quest(id)) {
            return Ok(());
        }
        self.write_above(worker, id, &self.above_in_realm(id))
    }

    /// Keeps `above` as what stands above quest `id` for worker
    /// `worker`, or nothing where it names none.
    fn write_above(&self, worker: &str, id: &str, above: &[String]) -> io::Result<()> {
        let pair = self.carry_from(worker, id);
        if above.is_empty() {
            return match fs::remove_file(pair.join(ABOVE)) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            };
        }
        fs::create_dir_all(&pair)?;
        fs::write(pair.join(ABOVE), above.join("\n") + "\n")
    }

    /// The quests above quest `id` whose README a worker that writes
    /// it is served: the READMEs here are walked up their `parent`
    /// ([`Self::above`]), whoever wrote each, to the nearest
    /// [`ABOVE_KEPT`], and the walk ends before the first quest that
    /// doesn't say it is this machine's realm's, by the one realm
    /// its README names and no mark that keeps its documents home
    /// ([`says_it_is_of`]), and before one a person stopped sharing
    /// here that nothing shares since, so a worker's word of what is
    /// above shares none again. Where this machine's state records
    /// no realm, every README ends it.
    fn above_in_realm(&self, id: &str) -> Vec<String> {
        let realm = recorded_realm(&self.state);
        let ledgers = self.ledgers();
        let ours = |quest: &String| {
            let stopped = ledgers.unshared(quest) && !ledgers.shares(quest);
            !stopped && says_it_is_of(&self.quests, quest, &realm)
        };
        let above = self.above(id).into_iter().take(ABOVE_KEPT);
        above.take_while(ours).collect()
    }

    /// Keeps anew which quests stand above quest `id` for worker
    /// `worker`, which is given it to write or as a session, once
    /// that worker sent its README of the quest, by the README
    /// this machine then holds, and says whether the line moved: a
    /// quest the worker began has no README here as it is first
    /// given, and a worker that writes a quest may give it another
    /// quest above. Each quest kept that isn't shared here yet is
    /// shared for its README alone, with every machine a quest
    /// above is ([`Self::share_above`]), so a look serves it. No gift is
    /// held for this: the line is read only while the gift stands
    /// ([`Self::above_given`]), and one written after a gift was
    /// taken back is written over by the next.
    ///
    /// # Errors
    ///
    /// When a quest above can't be shared or the line can't be
    /// written.
    pub(super) fn keep_above_anew(&self, worker: &str, id: &str) -> io::Result<bool> {
        let stands = || self.given_to_write(worker, id) || self.given_a_session(worker, id);
        if !(may_be_machine(worker) && is_quest(id) && stands()) {
            return Ok(false);
        }
        let above = self.above_in_realm(id);
        let kept = fs::read_to_string(self.carry_from(worker, id).join(ABOVE));
        if kept.unwrap_or_default().lines().eq(above.iter()) {
            return Ok(false);
        }
        self.share_above(&above)?;
        self.write_above(worker, id, &above)?;
        Ok(true)
    }

    /// Shares each of `above`, the quests above one shared here,
    /// only for the quests under it where it isn't shared yet: its
    /// README alone crosses, and it stops once no quest names it
    /// above and no gift keeps it ([`Self::kept_above`]).
    ///
    /// # Errors
    ///
    /// When a ledger can't be held or kept.
    pub(super) fn share_above(&self, above: &[String]) -> io::Result<()> {
        let ledgers = self.ledgers();
        for parent in above {
            let new = !ledgers.shares(parent);
            let mut held = ledgers.hold(parent)?;
            held.ledger.above |= new;
            if new {
                ledgers.start_from_stopped(parent, &mut held.ledger, self.has_readme(parent));
            }
            held.keep()?;
        }
        Ok(())
    }

    /// Whether a gift that stands, to any worker, of a quest shared
    /// here still, keeps quest `id` as one above the quest given
    /// ([`Self::above_kept_for`]): such a quest stays shared for
    /// that worker though no README names it above any longer.
    /// Where what was kept can't be listed it is taken to keep the
    /// quest, so a fault of the disk ends no quest's sharing.
    pub(super) fn kept_above(&self, id: &str) -> bool {
        let workers = match fs::read_dir(self.state.join("siblings")) {
            Ok(workers) => workers,
            Err(error) => return error.kind() != io::ErrorKind::NotFound,
        };
        let names = workers.filter_map(|worker| worker.ok()?.file_name().into_string().ok());
        names.into_iter().any(|worker| {
            let Ok(kept) = self.above_kept_for(&worker) else {
                return true;
            };
            kept.iter().any(|above| above == id)
        })
    }

    /// Every quest kept above one that worker `worker` is given to
    /// write or as a session ([`Self::above_given`]), while the quest
    /// given is shared here still: one a person stopped sharing
    /// serves nothing above it, whatever mark stands. Each line is
    /// read as far as the first quest that doesn't say now that it
    /// is this machine's realm's ([`says_it_is_of`]), each quest
    /// asked once, so one marked to keep its documents home, or left
    /// naming another realm or none, is served no longer.
    /// They are found from the folders of what stands between this
    /// machine and the worker ([`Self::carry_from`]), a few, and
    /// never by asking of each of its marks: a worker given many
    /// quests only to read would cost each look of its link a read
    /// of every one.
    ///
    /// # Errors
    ///
    /// When those folders are there and can't be listed.
    pub(super) fn above_kept_for(&self, worker: &str) -> io::Result<BTreeSet<String>> {
        let mut above = BTreeSet::new();
        if !may_be_machine(worker) {
            return Ok(above);
        }
        let pairs = match fs::read_dir(self.state.join("siblings").join(worker)) {
            Ok(pairs) => pairs,
            // A file where a worker's folder would be holds nothing.
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                return Ok(above);
            }
            Err(error) => return Err(error),
        };
        let ledgers = self.ledgers();
        let realm = recorded_realm(&self.state);
        let mut ours = BTreeMap::new();
        for pair in pairs {
            let Ok(id) = pair?.file_name().into_string() else {
                continue;
            };
            let kept = self.above_given(worker, &id);
            if kept.is_empty() || !ledgers.shares(&id) {
                continue;
            }
            for quest in kept {
                let says = || self.says_ours(&quest, &realm);
                if !*ours.entry(quest.clone()).or_insert_with(says) {
                    break;
                }
                above.insert(quest);
            }
        }
        Ok(above)
    }

    /// The quests above quest `id` whose README alone worker
    /// `worker` is served, nearest first: those last kept for it
    /// ([`Self::keep_above`]), while its gift of the quest to write
    /// or as a session stands, each a quest's id, and none where the
    /// gift stands no longer or nothing was kept.
    #[must_use]
    pub fn above_given(&self, worker: &str, id: &str) -> Vec<String> {
        if !(may_be_machine(worker) && is_quest(id)) {
            return Vec::new();
        }
        let kept = fs::read_to_string(self.carry_from(worker, id).join(ABOVE));
        let kept = kept.unwrap_or_default();
        // The mark is read only where something was kept.
        let stands = || self.given_to_write(worker, id) || self.given_a_session(worker, id);
        if kept.is_empty() || !stands() {
            return Vec::new();
        }
        let above = kept.lines().filter(|above| is_quest(above));
        above.take(ABOVE_KEPT).map(str::to_owned).collect()
    }

    /// The quests above quest `id` whose README alone worker
    /// `worker` may be served now by this gift's line, nearest
    /// first: those last kept for it ([`Self::above_given`]) as far
    /// as the first that doesn't say now that it is this machine's
    /// realm's ([`says_it_is_of`]), where a look of its link ends
    /// that line too ([`Self::above_kept_for`]); whether each is
    /// shared here still is its caller's to ask, and a look that
    /// can't list what is kept for the worker serves none of them,
    /// which this doesn't ask. For a wait, which
    /// counts as it begins the README of no quest the link serves
    /// no longer then.
    #[must_use]
    pub fn above_served(&self, worker: &str, id: &str) -> Vec<String> {
        let realm = recorded_realm(&self.state);
        let ours = |quest: &String| says_it_is_of(&self.quests, quest, &realm);
        let kept = self.above_given(worker, id).into_iter();
        kept.take_while(ours).collect()
    }
}

impl Exchange {
    /// Whether the other end, asking for a file of quest `id`, is
    /// served that quest ([`Self::serves`]) as the ask is heard:
    /// one it is served only as a quest above one it writes
    /// ([`Self::above_alone`]) is asked of the READMEs as they
    /// stand now ([`Places::above_kept_for`]), since a README may
    /// leave off saying it is the realm's between two looks, and
    /// what can't be asked is served to no ask.
    pub(super) fn serves_an_ask(&self, id: &str) -> bool {
        let now = || self.places.above_kept_for(&self.other);
        self.serves(id) && (!self.above_alone(id) || now().is_ok_and(|kept| kept.contains(id)))
    }

    /// Keeps anew what stands above quest `id` once file `key` of
    /// it, its README, was taken from the other end, a worker that
    /// writes the quest ([`Places::keep_above_anew`]), so the next
    /// look serves that worker the README of each quest its own
    /// names above, which the log says once a link of each quest. A
    /// line that couldn't be kept is said and stands as it was, to
    /// be tried at the README's next change.
    pub(super) fn readme_taken(&mut self, id: &str, key: &str) {
        if key != README || !self.writes(id) {
            return;
        }
        match self.places.keep_above_anew(&self.other, id) {
            Ok(true) if self.untaken.named_above.insert(id.to_owned()) => said!(
                "{}, a worker, wrote the README of {id}, so the hyphae it names above are \
                 kept anew, and the README alone of each is served it from the next look; \
                 said once on this link of that hypha",
                self.other
            ),
            Ok(_) => {}
            Err(error) => said!(
                "the hyphae above {id} couldn't be kept anew for {}, a worker that wrote \
                 its README, so it is served those kept before: {error}",
                self.other
            ),
        }
    }
}
