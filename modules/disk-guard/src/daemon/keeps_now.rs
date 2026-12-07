//! The keeps judged again as a pass takes each thing. A survey judges
//! them once, and a pass works on what it offered for hours after: a
//! keep a person made meanwhile held nothing until the next survey, so
//! what they had just kept went, or a command ran over it.

use super::Guard;
use super::surveying::{what_a_keep_holds, why_held};
use crate::keeps::{Keeps, Stamp};
use crate::pass::{Outcome, Reclaimer};
use crate::plan::Candidate;
use crate::survey::{Action, Offer};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// A reclaimer that takes nothing a keep holds as the keeps are now.
pub(super) struct KeptNow<R> {
    pub(super) inner: R,
    state: PathBuf,
    declared: BTreeMap<PathBuf, String>,
    /// What a keep would hold of each candidate, by its path: the
    /// folders to judge, and whether it is one of podman's prunes.
    judged: HashMap<PathBuf, (Vec<PathBuf>, bool)>,
    /// The keeps as last read, and the file's stamp then: read again
    /// only once the file has changed, a pass taking thousands of files.
    read: Option<(Option<Stamp>, Keeps)>,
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
                Some((offer.candidate.path.clone(), (folders, podman)))
            })
            .collect();
        KeptNow {
            inner,
            state: guard.state().to_owned(),
            declared: guard.config.keep.clone(),
            judged,
            read: None,
        }
    }

    /// Why `candidate` stays, when a keep holds it now. Keeps that
    /// won't read hold everything a keep could, as a survey that can't
    /// read them offers nothing.
    fn held(&mut self, candidate: &Candidate) -> Option<String> {
        let (folders, podman) = self.judged.get(&candidate.path)?;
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
        folders
            .iter()
            .find_map(|folder| why_held(keeps, folder, *podman))
    }
}

impl<R: Reclaimer> Reclaimer for KeptNow<R> {
    fn reclaim(&mut self, candidate: &Candidate) -> Outcome {
        match self.held(candidate) {
            Some(why) => Outcome::Kept(why),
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
