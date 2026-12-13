//! A reclaimer that journals what it takes, apart from the journal's
//! lines and file so neither passes 800 lines.

use super::{Journal, Line};
use crate::band::Band;
use crate::pass::{Outcome, Reclaimer};
use crate::plan::Candidate;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// A reclaimer that journals each candidate as it's taken: a directory
/// is begun first, durably, so a guard that dies with it moved aside
/// knows where to look when it starts again. A file goes in one unlink
/// and needs no beginning. Journalling never stands in the way of
/// reclaiming: a full disk refuses the journal just when a pass matters
/// most, so what can't be written is told of and the pass goes on.
pub struct Journaled<'a, R> {
    pub inner: R,
    pub journal: &'a mut Journal,
    /// The root each candidate's delete is anchored to.
    pub roots: HashMap<crate::plan::Key, PathBuf>,
    /// A wall time, as the step's tick read it, and the same moment on the
    /// monotonic clock. Each line is stamped that far on from it: a pass on
    /// 16 November ran from 20:44 to 23:34, and its lines all saying 20:44
    /// hid what it took at 22:46 from the one reading that hour.
    pub at: f64,
    pub since: std::time::Instant,
    pub band: Band,
}

impl<R> Journaled<'_, R> {
    fn now(&self) -> f64 {
        self.at + self.since.elapsed().as_secs_f64()
    }
}

impl<R: Reclaimer> Reclaimer for Journaled<'_, R> {
    fn reclaim(&mut self, candidate: &Candidate) -> Outcome {
        // A command deletes nothing at its candidate's name, which is
        // its folder and its source's: a folder standing at that name
        // is another offer's, and begun for the command it was handed
        // to a guard started again as a delete left unfinished.
        let directory = !candidate.class.command()
            && fs::symlink_metadata(&candidate.path).is_ok_and(|meta| meta.is_dir());
        if directory && let Some(root) = self.roots.get(&candidate.key()) {
            let begun = self.journal.write(&Line::Begin {
                at: self.now(),
                path: candidate.path.clone(),
                root: root.clone(),
            });
            if let Err(error) = begun {
                say!(
                    "disk-guard: journalling {}: {error}",
                    candidate.path.display()
                );
            }
        }
        let outcome = self.inner.reclaim(candidate);
        let done = self.journal.write(&Line::Action {
            at: self.now(),
            band: self.band,
            path: candidate.path.clone(),
            kind: candidate.class.kind().to_owned(),
            size: candidate.size,
            outcome: outcome.clone(),
        });
        if let Err(error) = done {
            say!(
                "disk-guard: journalling {}: {error}",
                candidate.path.display()
            );
        }
        outcome
    }

    fn stopping(&self) -> bool {
        self.inner.stopping()
    }

    fn waiting(&self) -> bool {
        self.inner.waiting()
    }
}
