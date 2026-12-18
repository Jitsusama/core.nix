//! The strictest fence each session here was ever seen to run in, kept
//! across the node's restarts.
//!
//! What a session's process shows of its fence comes and goes: a
//! bubblewrap lives only while a command it fences runs, and a session
//! may switch its fence on after its pi began, which its starting
//! environment never says. So a fence missing from what a process shows
//! proves nothing, and the node keeps the strictest it has seen, which
//! no session lowers of itself: a carry is judged by the strictest of
//! what the session claims, what its process shows now and what was
//! seen before. One seen in the agent fence by mistake is lowered only
//! as its node is asked by an asker it shows unfenced ([`lowered`]).
//!
//! On a machine that tells of its processes by its tools, as a Mac
//! does, nothing read off a process shows a fence, so the fence a held
//! session runs in is told from what the node knew as it started the
//! hold: its holder's process, which the node's own start of it told,
//! and the fence the start was judged in ([`asker::held_fence`]). Those
//! are kept here too ([`Holds`]), in the node's own state beside its
//! carries, and never read from the folder of holds: a Mac keeps that
//! one in its temporary folder, where a fenced command of the node's
//! account may write (a Mac's read of 8 December), and a word of a
//! fence read there would be one an agent could write. That a fenced
//! command can't write the node's state is the harness's profile's to
//! hold, a habit this rests on as the proof of who owns a session
//! there does.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use super::asker::{self, HoldStarted};
use crate::declared::Kind;

mod asked;
mod lowered;

/// The strictest fence each session was seen in, as kept in its file.
pub struct Seen {
    file: PathBuf,
    /// What was seen, or why it can't be told, as when its file couldn't
    /// be read or kept.
    held: Mutex<Result<BTreeMap<String, Kind>, String>>,
}

impl Seen {
    /// What `file` says was seen, nothing where it doesn't exist yet.
    pub fn at(file: PathBuf) -> Self {
        let held = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| unread(&file, &error)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
            Err(error) => Err(unread(&file, &error)),
        };
        Self {
            file,
            held: Mutex::new(held),
        }
    }

    /// Raises each session's strictest fence to what `shown` says where
    /// that is stricter, keeping it in its file; whether any rose. Where
    /// it can't be kept, nothing is told from then on, so a session's
    /// strictest fence is never forgotten unawares.
    pub fn raise(&self, shown: &BTreeMap<String, Kind>) -> bool {
        let mut held = self.lock();
        let Ok(seen) = held.as_mut() else {
            return false;
        };
        let mut rose = false;
        for (session, kind) in shown {
            if *kind > Kind::None && seen.get(session).is_none_or(|was| kind > was) {
                seen.insert(session.clone(), *kind);
                rose = true;
            }
        }
        if rose && let Err(error) = keep(&self.file, seen) {
            *held = Err(format!(
                "{} can't be kept ({error}), so the strictest fence each session was seen in \
                 can't be told",
                self.file.display()
            ));
        }
        rose
    }

    /// The strictest fence `session` was seen in, unfenced where none was.
    ///
    /// # Errors
    ///
    /// Where what was seen can't be told, as when its file can't be read.
    pub fn strictest(&self, session: &str) -> Result<Kind, String> {
        self.lock()
            .as_ref()
            .map(|seen| seen.get(session).copied().unwrap_or(Kind::None))
            .map_err(Clone::clone)
    }

    fn lock(&self) -> MutexGuard<'_, Result<BTreeMap<String, Kind>, String>> {
        // A panic while holding it leaves what was seen as it was before
        // the change that panicked, so carrying on with it is sound.
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn unread(file: &std::path::Path, error: &dyn std::fmt::Display) -> String {
    format!(
        "{} can't be read ({error}), so the strictest fence each session was seen in can't \
         be told",
        file.display()
    )
}

/// Writes `seen` to `file` whole, beside it first and renamed into place,
/// so a reader never finds it half written.
fn keep(file: &std::path::Path, seen: &BTreeMap<String, Kind>) -> io::Result<()> {
    let beside = file.with_extension("json.new");
    fs::write(&beside, serde_json::to_vec(seen)?)?;
    fs::rename(&beside, file)
}

/// The holds this node remembers starting, as kept in its file.
pub struct Holds {
    /// Where they are kept.
    file: PathBuf,
    /// The holds, or why they can't be told, as when the file couldn't
    /// be read or kept.
    held: Mutex<Result<Vec<HoldStarted>, String>>,
}

impl Holds {
    /// What `realm`'s own file beside `file` says was started, as
    /// [`Holds::at`] reads it: one realm's node never reads
    /// another's, though each keeps its state in the machine's one
    /// folder.
    pub fn beside(file: &std::path::Path, realm: &str) -> Self {
        Self::at(file.with_file_name(format!("holders-{realm}.json")))
    }

    /// What `file` says was started, nothing where it doesn't exist
    /// yet.
    pub fn at(file: PathBuf) -> Self {
        let held = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|error| untold(&file, &error)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(untold(&file, &error)),
        };
        Self {
            file,
            held: Mutex::new(held),
        }
    }

    /// Remembers `started` as [`Self::remember_as`] does, by what
    /// `runs` says of each holder.
    #[cfg(test)]
    pub fn remember(
        &self,
        started: HoldStarted,
        runs: impl Fn(&HoldStarted) -> bool,
    ) -> Result<(), String> {
        self.remember_as(started, || runs)
    }

    /// Remembers `started`, a hold this node has just started, and
    /// forgets each hold whose holder is gone by what `listed` tells,
    /// and any kept by the id or the holder's process of `started`,
    /// since a process whose id the machine gave again ended. A hold
    /// kept whose holder is gone is no hold of any line, since no
    /// later process started when its holder did
    /// ([`asker::held_fence`]). `listed` is asked once the holds are
    /// this call's alone to change: so no hold another start
    /// remembers meanwhile is missing from what it saw and forgotten
    /// for it.
    ///
    /// # Errors
    ///
    /// Where the holds can't be told already, or can't be kept, from
    /// when none is told again until the node starts anew: a hold
    /// forgotten unawares would leave its session told a looser fence
    /// where it runs in two.
    fn remember_as<Runs: Fn(&HoldStarted) -> bool>(
        &self,
        started: HoldStarted,
        listed: impl FnOnce() -> Runs,
    ) -> Result<(), String> {
        let mut held = self.lock();
        let mut holds = (*held).clone()?;
        let runs = listed();
        holds.retain(|hold| runs(hold) && hold.holder != started.holder && hold.id != started.id);
        holds.push(started);
        *held = keep_holds(&self.file, &holds)
            .map(|()| holds)
            .map_err(|error| {
                format!(
                    "{} can't be kept ({error}), so the holds this node started can't be told",
                    self.file.display()
                )
            });
        held.as_ref().map(|_| ()).map_err(Clone::clone)
    }

    /// Each hold this node remembers starting.
    ///
    /// # Errors
    ///
    /// Where they can't be told, as when the file can't be read.
    pub fn all(&self) -> Result<Vec<HoldStarted>, String> {
        self.lock().clone()
    }

    /// Remembers `started` as [`Self::remember_as`] does, forgetting the
    /// holds whose holders `processes` lists no more, by their id and
    /// their start both, or by the id alone for a hold remembered
    /// with no start, and none where it lists nothing. It lists
    /// them while it holds the holds, so a start beside this one
    /// waits out one listing.
    ///
    /// # Errors
    ///
    /// As [`Self::remember_as`].
    pub fn remember_among(
        &self,
        started: HoldStarted,
        processes: &asker::Processes,
    ) -> Result<(), String> {
        self.remember_as(started, || {
            let starts = asker::started_now(processes);
            move |hold: &HoldStarted| {
                starts.as_ref().is_none_or(|starts| {
                    match (&hold.started, starts.get(&hold.holder)) {
                        (Some(kept), Some(started)) => kept == started,
                        (None, Some(_)) => true,
                        (_, None) => false,
                    }
                })
            }
        })
    }

    fn lock(&self) -> MutexGuard<'_, Result<Vec<HoldStarted>, String>> {
        // A panic while holding it leaves the holds as they were before
        // the change that panicked, so carrying on with them is sound.
        self.held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn untold(file: &std::path::Path, error: &dyn std::fmt::Display) -> String {
    format!(
        "{} can't be read ({error}), so the holds this node started can't be told",
        file.display()
    )
}

/// Writes `holds` to `file` whole, beside it first and renamed into
/// place, so a reader never finds it half written.
fn keep_holds(file: &std::path::Path, holds: &[HoldStarted]) -> io::Result<()> {
    let beside = file.with_extension("json.new");
    fs::write(&beside, serde_json::to_vec(holds)?)?;
    fs::rename(&beside, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(fences: &[(&str, Kind)]) -> BTreeMap<String, Kind> {
        fences
            .iter()
            .map(|(session, kind)| ((*session).to_owned(), *kind))
            .collect()
    }

    #[test]
    fn a_session_is_judged_by_the_strictest_fence_it_was_seen_in() {
        let dir = tempfile::tempdir().expect("a folder");
        let seen = Seen::at(dir.path().join("fences.json"));
        assert_eq!(seen.strictest("s-one"), Ok(Kind::None), "none seen yet");
        assert!(seen.raise(&shown(&[("s-one", Kind::Strict), ("s-two", Kind::None)])));
        assert!(
            !seen.raise(&shown(&[("s-one", Kind::Fence), ("s-two", Kind::None)])),
            "a looser fence shown later lowers nothing"
        );
        assert_eq!(seen.strictest("s-one"), Ok(Kind::Strict));
        assert!(seen.raise(&shown(&[("s-two", Kind::Fence)])));
        assert_eq!(seen.strictest("s-two"), Ok(Kind::Fence));
    }

    #[test]
    fn what_was_seen_outlasts_the_node() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("fences.json");
        Seen::at(file.clone()).raise(&shown(&[("s-one", Kind::Fence)]));
        assert_eq!(
            Seen::at(file).strictest("s-one"),
            Ok(Kind::Fence),
            "a node started again remembers it"
        );
    }

    #[test]
    fn what_was_seen_that_cant_be_read_tells_nothing() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("fences.json");
        fs::write(&file, "{\"s-one\": \"str").expect("half written");
        let seen = Seen::at(file);
        assert!(
            seen.strictest("s-one")
                .is_err_and(|why| why.contains("can't be read")),
            "never taken for unfenced"
        );
        assert!(
            !seen.raise(&shown(&[("s-one", Kind::Strict)])),
            "nor written over"
        );
    }

    fn hold(id: &str, holder: i32, fence: Kind) -> HoldStarted {
        HoldStarted {
            id: id.to_owned(),
            holder,
            started: Some("Tue Dec 8 10:00:00 2026".to_owned()),
            fence,
        }
    }

    #[test]
    fn a_hold_the_node_started_is_remembered_over_its_restart() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("holders.json");
        let remembered = Holds::at(file.clone());
        assert_eq!(remembered.all(), Ok(Vec::new()), "none started yet");
        let strict = hold("h-one", 41, Kind::Strict);
        assert_eq!(remembered.remember(strict.clone(), |_| true), Ok(()));
        let unfenced = hold("h-two", 52, Kind::None);
        assert_eq!(remembered.remember(unfenced.clone(), |_| true), Ok(()));
        assert_eq!(
            Holds::at(file).all(),
            Ok(vec![strict, unfenced]),
            "a node started anew reads what the last one kept"
        );
    }

    #[test]
    fn a_hold_whose_holder_is_gone_or_was_taken_again_is_forgotten() {
        let dir = tempfile::tempdir().expect("a folder");
        let remembered = Holds::at(dir.path().join("holders.json"));
        for (id, holder) in [("h-gone", 41), ("h-stays", 52), ("h-taken", 63)] {
            assert_eq!(
                remembered.remember(hold(id, holder, Kind::Strict), |_| true),
                Ok(())
            );
        }
        let again = hold("h-new", 63, Kind::None);
        assert_eq!(
            remembered.remember(again.clone(), |hold| hold.holder != 41),
            Ok(())
        );
        assert_eq!(
            remembered.all(),
            Ok(vec![hold("h-stays", 52, Kind::Strict), again]),
            "the one whose holder runs no more goes, and the one whose holder's id a new \
             holder has"
        );
    }

    #[test]
    fn holds_that_cant_be_read_or_kept_are_told_as_a_refusal() {
        let dir = tempfile::tempdir().expect("a folder");
        let file = dir.path().join("holders.json");
        fs::write(&file, "[{").expect("written");
        let unread = Holds::at(file);
        assert!(
            unread.all().is_err_and(|why| why.contains("can't be read")),
            "a file that isn't a list of holds is no empty list"
        );
        assert!(
            unread
                .remember(hold("h-one", 41, Kind::Strict), |_| true)
                .is_err(),
            "and nothing is remembered over it"
        );
        let nowhere = Holds::at(dir.path().join("no-folder").join("holders.json"));
        let kept = nowhere.remember(hold("h-one", 41, Kind::Strict), |_| true);
        assert!(
            kept.is_err_and(|why| why.contains("can't be kept")),
            "a hold that can't be kept is said"
        );
        assert!(
            nowhere.all().is_err(),
            "and none is told from then on, so none is forgotten unawares"
        );
    }
}
