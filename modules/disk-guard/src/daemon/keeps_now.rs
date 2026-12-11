//! The keeps judged again as a pass takes each thing. A survey judges
//! them once, and a pass works on what it offered for hours after: a
//! keep a person made meanwhile held nothing until the next survey, so
//! what they had just kept went, or a command ran over it.

use super::Guard;
use super::surveying::{held_where_it_points, what_a_keep_holds, why_held};
use crate::keeps::{Keeps, Stamp};
use crate::pass::{Outcome, Reclaimer};
use crate::plan::{Candidate, Key};
use crate::survey::{Action, Offer};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

/// A reclaimer that takes nothing a keep holds as the keeps are now.
pub(super) struct KeptNow<R> {
    pub(super) inner: R,
    state: PathBuf,
    declared: BTreeMap<PathBuf, String>,
    /// What a keep would hold of each candidate, by its path and
    /// kind: the folders to judge, and whether it is one of podman's
    /// prunes. By the path alone, an entry lying at a command's name
    /// was judged on the command's folder, or the command at the
    /// entry's path, so a keep just made on either held nothing.
    judged: HashMap<Key, (Vec<PathBuf>, bool)>,
    /// The keeps as last read, and the file's stamp then: read again
    /// only once the file has changed, a pass taking thousands of files.
    read: Option<(Option<Stamp>, Keeps)>,
    /// The candidates held here, for the guard to tell from those
    /// its pass tried: a command held never ran.
    held: BTreeSet<Key>,
}

/// Whether a source made `offer`, as a survey judges only those by the
/// keeps. The store's garbage, a profile's generations and what the
/// system daemon is asked for join the offers after, and no keep holds
/// them, a keep being no root of Nix's: judged here, a keep on a
/// folder inside the store held every `nix store gc`, and keeps that
/// wouldn't read held every collection, on a disk that needed them.
fn of_a_source(guard: &Guard, offer: &Offer) -> bool {
    match &offer.action {
        Action::Collect { .. } | Action::Ask { .. } | Action::Expire { .. } => false,
        Action::Run { source, .. } => guard.config.names_command(source),
        _ => true,
    }
}

impl<R> KeptNow<R> {
    /// Over `inner`, for a pass on `offers`. A command is judged on the
    /// folder it was offered to run in and on the one its configuration
    /// names, resolved as the pass reaches it: named through a link
    /// turned since the survey, it would clear where the link points
    /// now, which no survey judged. The name finds that folder only
    /// for an offer of the same kind, a producer's or podman's, as
    /// which keeps hold a command is never told by its name alone.
    pub(super) fn new(inner: R, guard: &Guard, offers: &[Offer]) -> Self {
        let judged = offers
            .iter()
            .filter(|offer| of_a_source(guard, offer))
            .filter_map(|offer| {
                let (folder, podman, _) = what_a_keep_holds(&guard.config, offer)?;
                let mut folders = vec![folder.to_owned()];
                if let Action::Run { source, .. } = &offer.action
                    && let Some((named, of_podman)) = guard.config.runs_on(source)
                    && of_podman == podman
                    && named != folder
                {
                    folders.push(named.to_owned());
                }
                Some((offer.candidate.key(), (folders, podman)))
            })
            .collect();
        KeptNow {
            inner,
            state: guard.state().to_owned(),
            declared: guard.config.keep.clone(),
            judged,
            read: None,
            held: BTreeSet::new(),
        }
    }

    /// The candidates held so far, which are then forgotten.
    pub(super) fn take_held(&mut self) -> BTreeSet<Key> {
        std::mem::take(&mut self.held)
    }

    /// Why `candidate` stays, when a keep holds it now. Keeps that
    /// won't read hold everything a keep could, as a survey that can't
    /// read them offers nothing.
    fn held(&mut self, candidate: &Candidate) -> Option<String> {
        let (folders, podman) = self.judged.get(&candidate.key())?;
        let stamp = crate::keeps::stamp(&self.state);
        if self.read.as_ref().is_none_or(|(read, _)| *read != stamp) {
            match crate::keeps::load(&self.state) {
                Ok(keeps) => {
                    let keeps = crate::keeps::with_declared(keeps, &self.declared, 0.0);
                    self.read = Some((stamp, keeps));
                }
                Err(error) => return Some(format!("the keeps can't be read: {error}")),
            }
        }
        // With nothing kept no folder is resolved, a pass taking
        // thousands of files.
        let (_, keeps) = self.read.as_ref().filter(|(_, keeps)| !keeps.is_empty())?;
        // What was offered is judged as its survey judged it, where it
        // lies too; a command's folder by its name, where it points.
        let (offered, named) = folders.split_first()?;
        why_held(keeps, offered, *podman).or_else(|| {
            named
                .iter()
                .find_map(|folder| held_where_it_points(keeps, folder, *podman))
        })
    }
}

impl<R: Reclaimer> Reclaimer for KeptNow<R> {
    fn reclaim(&mut self, candidate: &Candidate) -> Outcome {
        match self.held(candidate) {
            Some(why) => {
                self.held.insert(candidate.key());
                Outcome::Kept(why)
            }
            None => self.inner.reclaim(candidate),
        }
    }

    fn stopping(&self) -> bool {
        self.inner.stopping()
    }

    fn waiting(&self) -> bool {
        self.inner.waiting()
    }
}
