//! Whether the hold a wake file wakes has lost its holder: the one
//! judge of it, for every reader that says a park ended for want of
//! one.
//!
//! A holder killed where it stands takes away neither its record
//! nor what its session said of the park, so each reader that tells
//! a park judges for itself whether a holder is left to wake it. Two
//! readers that judged apart could say two things of one park; both
//! ask here, and a steer goes by the same reading
//! ([`crate::steer::wake_among`]), so a park is told as ended exactly
//! where a line sent to it would wake nothing. A folder of holds
//! that can't be read ([`super::can_be_read`]) is the one place they
//! part: nothing is said here of a hold in it, since nothing was
//! read of its holder.
//!
//! Each folder is listed as its keeper has it ([`super::kept`]), so
//! a telling kept with what it listed can be asked whether it still
//! stands ([`Listed::stands`]): it does while nothing moved in any
//! folder it judged a park by.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::Held;
use crate::steer;

/// The folders of holds listed for one telling, each read once
/// however many wake files in it are judged: what each held, or
/// none for one that can't be read.
#[derive(Default)]
pub struct Listed(HashMap<PathBuf, Option<Arc<Vec<Held>>>>);

impl Listed {
    /// What is held in `folder`, as this telling lists it: once,
    /// however often it is asked, and none where the folder can't be
    /// read ([`super::can_be_read`]).
    pub fn held(&mut self, folder: &Path) -> Option<&[Held]> {
        if !self.0.contains_key(folder) {
            self.0.insert(folder.to_owned(), read(folder));
        }
        self.0.get(folder)?.as_deref().map(Vec::as_slice)
    }

    /// Whether every folder listed for this telling stands as it
    /// was listed ([`super::kept::stands`]), and can be read or can't
    /// as then: nothing in one moved, so nothing the telling judged
    /// by it did. It lists nothing, and says no of a folder whose
    /// listing was never kept.
    #[must_use]
    pub fn stands(&self) -> bool {
        self.0.iter().all(|(folder, was)| match was {
            Some(was) => super::can_be_read(folder) && super::kept::stands(folder, was),
            None => !super::can_be_read(folder),
        })
    }

    /// The id of the hold `wake` wakes, where that hold has lost its
    /// holder: `wake` is the wake file of a hold in a folder beside
    /// `held` ([`steer::holder_of`]), that folder lists, and no
    /// holder found running there is that hold's
    /// ([`steer::its_holder_among`]). None of any other file, as a
    /// host's wake, nor of a hold whose folder can't be read
    /// ([`super::can_be_read`]): a folder unread says nothing of its
    /// holders, and read as none running it would end every park in
    /// the folder at once.
    pub fn lost<'a>(&mut self, wake: &'a Path, held: &Path) -> Option<&'a str> {
        let (folder, id) = steer::holder_of(wake, held)?;
        let holders = self.held(folder)?;
        (steer::its_holder_among(id, holders).is_none() && super::is_an_id(id)).then_some(id)
    }
}

/// What is held in `folder` now, as its keeper has it; none where
/// the folder can't be read.
fn read(folder: &Path) -> Option<Arc<Vec<Held>>> {
    super::can_be_read(folder).then(|| super::kept::held(folder))
}
